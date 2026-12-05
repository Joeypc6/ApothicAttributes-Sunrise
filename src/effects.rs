//! Mob effect behaviour from `mob_effect/*.java` (Apothic Attributes 3.1.0, MIT).
//!
//! Grievous Wounds, Bursting Vitality and Ancient Knowledge are attribute-modifier
//! effects, declared in `data/apothic_attributes/sunrise/mob_effect/*.json` (the engine
//! scales each amount by amplifier + 1, as `MobEffect.addAttributeModifier` and
//! Knowledge's `ALConfig.knowledgeMultiplier * (amp + 1)` do). Sundering lives in
//! `combat_rules`. Bleeding ticks here.
//!
//! Documented deviations (MISSING-APIS.md, Apothic section):
//! - Bleeding: Java's damage source carries `entity.getLastAttacker()`; the effect-tick
//!   `hurt` change takes only a damage type and amount, so the hit names no attacker.
//! - Detonation: needs the holder's remaining fire ticks (read + reset), flame
//!   particles and a sound inside the effect tick; none is reachable there.
//! - Flying: `NeoForgeMod.CREATIVE_FLIGHT` has no Sunrise attribute.

use mod_api::*;

pub(crate) const BLEEDING: &str = "apothic_attributes:bleeding";

#[derive(Default)]
pub(crate) struct Bleeding;

/// Attaches the ticking effect Parts from `register`.
pub(crate) fn register(r: &mut dyn Registrar) {
    let bleeding = r.effect_key(BLEEDING);
    if let Err(error) = r.mob_effect_part(&bleeding, Bleeding) {
        eprintln!("apothic_attributes: bleeding Part refused: {error:?}");
    }
}

/// `BleedingEffect.shouldApplyEffectTickThisTick`: `duration % 40 == 0`.
pub(crate) fn bleeding_ticks(duration: i32) -> bool {
    duration % 40 == 0
}

/// `BleedingEffect.applyEffectTick`: `1.0F + amplifier` bleeding damage.
pub(crate) fn bleeding_damage(amplifier: i32) -> f32 {
    1.0 + amplifier as f32
}

#[mod_api::sunrise_part]
impl MobEffectPart for Bleeding {
    fn should_apply_effect_tick_this_tick(
        &self,
        _host: &dyn Host,
        event: &mut ShouldApplyEffectTickThisTickEvent,
    ) {
        event.apply = bleeding_ticks(event.tick_count);
    }

    fn apply_effect_tick(&self, _host: &dyn Host, event: &mut ApplyEffectTickEvent<'_>) {
        event.hurt(BLEEDING, bleeding_damage(event.amplifier));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bleeding_cadence_and_damage_match_java() {
        assert!(bleeding_ticks(400) && bleeding_ticks(40) && bleeding_ticks(0));
        assert!(!bleeding_ticks(399) && !bleeding_ticks(-1) && !bleeding_ticks(1));
        assert_eq!(bleeding_damage(0), 1.0);
        assert_eq!(bleeding_damage(2), 3.0);
    }
}
