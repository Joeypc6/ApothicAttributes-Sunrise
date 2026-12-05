//! The combat mechanics from `AttributeEvents.java` (Apothic Attributes 3.1.0, MIT):
//! healing received, critical strikes, projectile damage, arrows, and the melee and
//! projectile dodges. One `living_incoming_damage` listener runs the Java listeners
//! that share that event in Java's own order (projDmg HIGHEST, then crit and dodge
//! HIGH), because Sunrise gives a mod one listener per hook; the order between them
//! is preserved here.
//!
//! Documented deviations (each filed in the workspace MISSING-APIS ledger):
//! - The crit roll and the melee dodge roll draw from the level's live random stream
//!   (`HitHost::with_random`), not from the victim's own `Entity.getRandom()` or from
//!   Java's per-tick `computeDodgeSeed`: the victim's stream, its `tickCount` and its
//!   UUID are not reachable at `living_incoming_damage` (a `HitHost` lends no entity
//!   reads and `LivingView` exposes no `tick_count` or `uuid`). The projectile dodge
//!   is exact: its hook host reads the target's tick count and UUID.
//! - The melee dodge range check compares the source position with the victim's feet
//!   (`HurtSource.position` vs `Victim.position`), Java's `distanceToSqr` of entity
//!   positions, and uses the attacker's `entity_interaction_range` for both Java
//!   branches: the engine's exact `Mob.isWithinMeleeAttackRange` needs a `&dyn Host`
//!   that `living_incoming_damage` does not give.
//! - The crit particle payload and the melee dodge smoke are not sent at
//!   `living_incoming_damage`: `HitHost` has no `send_particles`. The projectile dodge
//!   sends its sound and smoke, where the hook host is a `ServerHost`.
//! - `fixMCF9370` (adding the target to a piercing arrow's `piercingIgnoreEntityIds`)
//!   has no public write surface; the listener detects the situation and logs it.

use crate::att::{self, Att};
use crate::rng;
use mod_api::*;
use std::sync::OnceLock;

pub(crate) const HEALING_RECEIVED: &str = "apothic_attributes:healing_received";
pub(crate) const CRIT_CHANCE: &str = "apothic_attributes:crit_chance";
pub(crate) const CRIT_DAMAGE: &str = "apothic_attributes:crit_damage";
pub(crate) const ARROW_DAMAGE: &str = "apothic_attributes:arrow_damage";
pub(crate) const ARROW_VELOCITY: &str = "apothic_attributes:arrow_velocity";
pub(crate) const PROJECTILE_DAMAGE: &str = "apothic_attributes:projectile_damage";
pub(crate) const DODGE_CHANCE: &str = "apothic_attributes:dodge_chance";
pub(crate) const ENTITY_INTERACTION_RANGE: &str = "minecraft:entity_interaction_range";
pub(crate) const DODGE_SOUND: &str = "apothic_attributes:dodge";

/// Java's `arrow.done` persistent flag, as an entity attachment.
pub(crate) static ARROW_DONE: Att<bool> =
    Att::new(|| att::flag_attachment("apothic_attributes:arrow_done"));

/// `ALObjects.Tags.CANNOT_CRITICALLY_STRIKE` (damage-type tag).
pub(crate) static CANNOT_CRIT: OnceLock<TagKey<DamageTypeKey>> = OnceLock::new();

/// `minecraft:large_smoke`, for the projectile dodge's smoke.
pub(crate) static SMOKE_PARTICLE: OnceLock<ParticleKey> = OnceLock::new();

/// Declares the tag and particle keys from `register`.
pub(crate) fn register(r: &mut dyn Registrar) {
    let tag = r.tag_key("apothic_attributes:cannot_critically_strike");
    let _ = CANNOT_CRIT.set(tag.typed::<DamageTypeKey>());
    let _ = SMOKE_PARTICLE.set(r.particle_key("minecraft:large_smoke"));
    ARROW_DONE.register(r);
}

/// The damage types whose factory passes the projectile as `DamageSource.getDirectEntity`
/// (the engine's `names_its_projectile`; not exported to mods, copied from its source).
fn names_its_projectile(damage_type: &str) -> bool {
    matches!(
        damage_type,
        "minecraft:arrow"
            | "minecraft:trident"
            | "minecraft:fireball"
            | "minecraft:unattributed_fireball"
            | "minecraft:wither_skull"
            | "minecraft:mob_projectile"
            | "minecraft:thrown"
            | "minecraft:wind_charge"
            | "minecraft:fireworks"
            | "minecraft:spit"
            | "minecraft:indirect_magic"
    )
}

/// Java's `AttributeEvents.heal`: scale healing by `healing_received`, cancel at <= 0.
pub(crate) fn heal(event: &mut LivingHealEvent<'_>) -> Flow {
    let factor = event
        .healed
        .attribute_value(HEALING_RECEIVED)
        .unwrap_or(1.0);
    event.amount *= factor as f32;
    if event.amount <= 0.0 {
        return Flow::Cancel;
    }
    Flow::Continue
}

/// Java's `AttributeEvents.arrow`: scale a joining arrow's base damage and velocity by
/// the owner's attributes, once per arrow.
pub(crate) fn arrow(host: &mut dyn ServerHost, event: &mut EntityJoinLevelEvent<'_>) -> Flow {
    // Java: `instanceof AbstractArrow` (arrow, spectral arrow, trident).
    if !matches!(
        event.kind,
        "minecraft:arrow" | "minecraft:spectral_arrow" | "minecraft:trident"
    ) {
        return Flow::Continue;
    }
    let subject = event.subject;
    let holder = Holder::Entity(subject.id());
    if ARROW_DONE.get_existing(host, holder).unwrap_or(false) {
        return Flow::Continue;
    }
    let Some(projectile) = host.projectile(subject) else {
        return Flow::Continue;
    };
    let Some(owner) = projectile.owner(host) else {
        return Flow::Continue;
    };
    if let Some(living) = host.living(owner) {
        let base = projectile.base_damage(host).unwrap_or(0.0);
        if let Some(damage) = living.attribute_value(host, ARROW_DAMAGE) {
            projectile.set_base_damage(host, base * damage);
        }
        if let Some(velocity) = living.attribute_value(host, ARROW_VELOCITY) {
            if let Some(delta) = subject.delta_movement(host) {
                let scaled = [delta[0] * velocity, delta[1] * velocity, delta[2] * velocity];
                let _ = subject.set_delta_movement(host, scaled);
            }
        }
    }
    ARROW_DONE.set(host, holder, true);
    Flow::Continue
}

/// Java's three `LivingIncomingDamageEvent` listeners in one call, in Java's own order:
/// projDmg (HIGHEST), then apothCriticalStrike and the melee dodge (both HIGH).
pub(crate) fn incoming_damage(
    level: &mut dyn HitHost,
    event: &mut LivingIncomingDamageEvent<'_>,
) -> Flow {
    projectile_damage(level, event);
    critical_strike(level, event);
    melee_dodge(level, event);
    crate::combat_rules::apply(level, event);
    if event.cancelled {
        Flow::Cancel
    } else {
        Flow::Continue
    }
}

/// Java's `AttributeEvents.projDmg`: a projectile's hit scales by the shooter's
/// `projectile_damage`. Java checks `src.getDirectEntity() instanceof Projectile` and
/// `src.getEntity() instanceof LivingEntity`; the source's `direct` id plus the damage
/// type naming its projectile stand in for the class check, and `direct != causing`
/// keeps a melee hit (where both name the attacker) out.
fn projectile_damage(level: &mut dyn HitHost, event: &mut LivingIncomingDamageEvent<'_>) {
    let source = event.source;
    if source.direct == 0
        || source.direct == source.causing
        || !names_its_projectile(source.damage_type)
    {
        return;
    }
    let Some(shooter) = level.causing() else {
        return;
    };
    if let Some(mult) = shooter.attribute_value(PROJECTILE_DAMAGE) {
        let current = event.container.new_damage();
        let scaled = current * mult as f32;
        let _ = event.container.set_new_damage(scaled);
    }
}

/// Java's `AttributeEvents.apothCriticalStrike`: the attacker's `crit_chance`/`crit_damage`
/// loop over the incoming damage. The attacker's own random stream is unreachable here, so
/// the roll draws from the level's live stream (documented deviation); the crit particle
/// payload has no send route at this hook, so it is not sent.
fn critical_strike(level: &mut dyn HitHost, event: &mut LivingIncomingDamageEvent<'_>) {
    if event.cancelled {
        return;
    }
    let Some(attacker) = level.causing() else {
        return;
    };
    if let Some(tag) = CANNOT_CRIT.get() {
        if level.tags().damage_type_in_tag(event.source.damage_type, *tag) == Some(true) {
            return;
        }
    }
    // Java: `double critChance`, `float critDmg`, `float damage`.
    let mut chance = attacker.attribute_value(CRIT_CHANCE).unwrap_or(0.0);
    let mut dmg = attacker.attribute_value(CRIT_DAMAGE).unwrap_or(1.0) as f32;
    let base = event.container.new_damage();
    let mut damage = base;
    level.with_random(|rand| {
        while f64::from(rand.next_float()) <= chance && dmg > 1.0 {
            chance -= 1.0;
            damage += base * (dmg - 1.0);
            dmg *= 0.85;
        }
    });
    let _ = event.container.set_new_damage(damage);
}

/// Java's `AttributeEvents.dodge` (melee branch): the direct entity is the attacker (a
/// player or a mob), the victim's `dodge_chance` decides, and a dodge cancels the hit.
/// Java's `distanceToSqr` of entity positions becomes the source position versus the
/// victim's position, and the attacker's `entity_interaction_range` stands in for both
/// `isWithinMeleeAttackRange` branches (documented deviations); the victim's stream is
/// unreachable, so the roll draws from the level's live stream, and the smoke has no send
/// route at this hook.
fn melee_dodge(level: &mut dyn HitHost, event: &mut LivingIncomingDamageEvent<'_>) {
    if event.cancelled {
        return;
    }
    let source = event.source;
    // Java: `getDirectEntity() instanceof Player` / `instanceof Mob` — the direct entity
    // is the attacker only for a melee hit; a projectile hit names the projectile, and
    // magic damage names none.
    if source.direct == 0 || source.direct != source.causing {
        return;
    }
    let Some(victim) = level.victim() else {
        return;
    };
    let chance = victim.attribute_value(DODGE_CHANCE).unwrap_or(0.0);
    if chance <= 0.0 {
        return;
    }
    let Some(attacker) = level.causing() else {
        return;
    };
    let range = attacker
        .attribute_value(ENTITY_INTERACTION_RANGE)
        .unwrap_or(3.0);
    let Some(from) = source.position else {
        return;
    };
    let to = event.victim.position;
    let dx = from[0] - to[0];
    let dy = from[1] - to[1];
    let dz = from[2] - to[2];
    if dx * dx + dy * dy + dz * dz > range * range {
        return;
    }
    let dodged = level
        .with_random(|rand| rand.next_float() as f64 <= chance)
        .unwrap_or(false);
    if !dodged {
        return;
    }
    on_dodge_sound(level, to);
    event.cancelled = true;
}

/// Java's `onDodge` sound half: `playSound(null, target, DODGE, NEUTRAL, 1, 0.7F +
/// target.getRandom().nextFloat() * 0.3F)`. The pitch roll uses the victim's stream, which
/// the level's live stream stands in for here (documented deviation).
fn on_dodge_sound(level: &mut dyn HitHost, at: [f64; 3]) {
    let pitch = level
        .with_random(|rand| 0.7f32 + rand.next_float() * 0.3)
        .unwrap_or(0.7);
    level.play_sound_at(DODGE_SOUND, at, SoundSource::Neutral, 1.0, pitch);
}

/// Java's `AttributeEvents.dodge` (projectile branch): a projectile's target dodges by its
/// `dodge_chance` — no distance check. This hook's host reads the target's tick count and
/// UUID, so the dodge roll is exact (`computeDodgeSeed` + `LegacyRandomSource`); the pitch
/// roll's victim stream is not reachable here, so it draws from the level's stream
/// (documented deviation). `fixMCF9370` has no public write surface, so its branch only
/// logs.
pub(crate) fn projectile_impact(
    host: &mut dyn ServerHost,
    event: &mut ProjectileImpactEvent<'_>,
) -> Flow {
    if event.cancelled {
        return Flow::Continue;
    }
    let Some(target_id) = event.entity else {
        return Flow::Continue;
    };
    let Some(target) = host.entity(target_id) else {
        return Flow::Continue;
    };
    let Some(living) = host.living(target) else {
        return Flow::Continue;
    };
    let chance = living.attribute_value(host, DODGE_CHANCE).unwrap_or(0.0);
    if chance <= 0.0 {
        return Flow::Continue;
    }
    // Java's isDodging: seed = computeDodgeSeed(target) — tick count + UUID.hashCode —
    // then LegacyRandomSource(seed).nextFloat() <= dodge chance.
    let dodged = match (target.tick_count(host), target.uuid(host)) {
        (Some(tick), Some(uuid)) => {
            rng::dodge_float(rng::compute_dodge_seed(tick, uuid)) as f64 <= chance
        }
        // Neither readable: fall back to the level stream rather than skipping the dodge.
        _ => host
            .level(event.dimension)
            .and_then(|level| level.with_random(host, |rand| rand.next_float() as f64 <= chance))
            .unwrap_or(false),
    };
    if !dodged {
        return Flow::Continue;
    }
    // Java's onDodge: the sound plays at the target, and the smoke spreads from the
    // target's feet by its bounding box (width/4 in, height/8 up).
    let at = target.position(host).unwrap_or(event.at);
    let (width, height) = target
        .bounding_box(host)
        .map(|bb| (bb[1][0] - bb[0][0], bb[1][1] - bb[0][1]))
        .unwrap_or((0.6, 1.8));
    let Some(level) = host.level(event.dimension) else {
        return Flow::Continue;
    };
    let pitch = level
        .with_random(host, |rand| 0.7f32 + rand.next_float() * 0.3)
        .unwrap_or(0.7);
    level.play_sound(host, DODGE_SOUND, at, SoundSource::Neutral, 1.0, pitch, None);
    if let Some(smoke) = SMOKE_PARTICLE.get() {
        level.send_particles(
            host,
            &ParticleOptions::simple(*smoke),
            None,
            [at[0] - width / 4.0, at[1], at[2] - width / 4.0],
            [-width / 4.0, height / 8.0, -width / 4.0],
            0.0,
            6,
        );
    }
    event.cancelled = true;
    // fixMCF9370 (LOWEST, receiveCancelled): a cancelled hit on a piercing arrow should
    // add the target to the arrow's piercingIgnoreEntityIds. No public write surface
    // exists for that set, so the situation is detected and logged only.
    if let Some(projectile) = host
        .entity(event.projectile)
        .and_then(|proj| host.projectile(proj))
    {
        if projectile.pierce_level(host).is_ok_and(|pierce| pierce > 0) {
            eprintln!(
                "[apothic_attributes] fixMCF9370: cancelled piercing arrow {} on entity {}; no write surface for piercingIgnoreEntityIds",
                event.projectile, target_id
            );
        }
    }
    Flow::Cancel
}