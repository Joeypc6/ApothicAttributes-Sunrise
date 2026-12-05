//! `ALCombatRules` (Apothic Attributes 3.1.0, MIT) and the two `LivingEntityMixin`
//! redirects inside `getDamageAfterMagicAbsorb` (Sundering, protection pierce/shred),
//! through the public per-hit reduction modifiers (NeoForge's `DamageContainer.addModifier`).
//!
//! Java overwrites `CombatRules.getDamageAfterAbsorb` / `getDamageAfterMagicAbsorb`; here a
//! `living_incoming_damage` listener captures what those formulas read (the victim's armor,
//! toughness, Resistance and Sundering; the attacker's pierce/shred) and appends modifiers to
//! the hit's container. The engine runs them at its guarded `setReduction` sites:
//! `Reduction::Armor` on every actually-hurt hit (0 taken on `#bypasses_armor`),
//! `Reduction::MobEffects` only when Resistance resisted something, and
//! `Reduction::Enchantments` only when the protection points are above 0 — the same sites the
//! Java mixins replace.
//!
//! The default config leaves every formula expression empty (`readConfigExpression` returns
//! `Optional.empty()` for the default string), so the hard-coded f32 formulas are the Java
//! behaviour and are reproduced here operation for operation.
//!
//! Documented deviations (MISSING-APIS.md, Apothic section):
//! - Armor effectiveness enchantments (Breach): Java calls
//!   `EnchantmentHelper.modifyArmorEffectiveness` on its own effectiveness. Mods can't call it;
//!   the modifier reads the engine's applied change back (vanilla effectiveness after the
//!   enchantments minus before) and adds it. Exact for additive effects (Breach is `add`)
//!   unless the engine clamped its own fraction to 0 or 1.
//! - Protection points: the engine hands the reduction already clamped to 20 points
//!   (`CombatRules.getDamageAfterMagicAbsorb`); AL's formula reads the raw points (cap 34).
//!   Points recovered from the reduction are exact below 20 and read as 20 above it.

use mod_api::*;
use std::cell::Cell;
use std::rc::Rc;
use std::sync::OnceLock;

pub(crate) const ARMOR_PIERCE: &str = "apothic_attributes:armor_pierce";
pub(crate) const ARMOR_SHRED: &str = "apothic_attributes:armor_shred";
pub(crate) const PROT_PIERCE: &str = "apothic_attributes:prot_pierce";
pub(crate) const PROT_SHRED: &str = "apothic_attributes:prot_shred";
const ARMOR: &str = "minecraft:armor";
const ARMOR_TOUGHNESS: &str = "minecraft:armor_toughness";

/// `ALConfig.negativeArmorFactor` default.
pub(crate) const NEGATIVE_ARMOR_FACTOR: f32 = 0.015;

pub(crate) struct Keys {
    bypasses_armor: TagKey<DamageTypeKey>,
    bypasses_effects: TagKey<DamageTypeKey>,
    bypasses_resistance: TagKey<DamageTypeKey>,
    resistance: EffectKey,
    sundering: EffectKey,
}

static KEYS: OnceLock<Keys> = OnceLock::new();

pub(crate) fn register(r: &mut dyn Registrar) {
    let bypasses_armor = r.tag_key("minecraft:bypasses_armor").typed();
    let bypasses_effects = r.tag_key("minecraft:bypasses_effects").typed();
    let bypasses_resistance = r.tag_key("minecraft:bypasses_resistance").typed();
    let resistance = r.effect_key("minecraft:resistance");
    let sundering = r.effect_key("apothic_attributes:sundering");
    let _ = KEYS.set(Keys {
        bypasses_armor,
        bypasses_effects,
        bypasses_resistance,
        resistance,
        sundering,
    });
}

// ---- ALCombatRules, f32 as in Java -------------------------------------------------------

/// `ALCombatRules.getProtDamageReduction` (default formula).
pub(crate) fn prot_damage_reduction(prot_points: f32) -> f32 {
    1.0 - (0.025_f32 * prot_points).min(0.85)
}

/// `ALCombatRules.getDamageAfterProtection` with the attacker's shred and pierce.
pub(crate) fn damage_after_protection(amount: f32, mut prot_points: f32, attacker: Option<(f32, f32)>) -> f32 {
    if let Some((shred, pierce)) = attacker {
        if shred > 0.001 {
            prot_points *= 1.0 - shred;
        }
        if pierce > 0.001 {
            prot_points -= pierce;
        }
    }
    if prot_points <= 0.0 {
        return amount;
    }
    amount * prot_damage_reduction(prot_points)
}

/// `ALCombatRules.getAValue` (default formula).
pub(crate) fn a_value(damage: f32) -> f32 {
    if damage < 20.0 { 10.0 } else { 10.0 + (damage - 20.0) / 2.0 }
}

/// `ALCombatRules.getArmorDamageReduction` (default formula).
pub(crate) fn armor_damage_reduction(damage: f32, armor: f32) -> f32 {
    let a = a_value(damage);
    a / (a + armor)
}

/// `ALCombatRules.getBypassResistance` (default formula).
pub(crate) fn bypass_resistance(toughness: f32) -> f32 {
    (toughness * 0.02_f32).min(0.6)
}

/// `ALCombatRules.getDamageAfterArmor`. `effectiveness_delta` is what the weapon's
/// armor-effectiveness enchantments add (0 without a weapon or such enchantments).
pub(crate) fn damage_after_armor(
    amount: f32,
    mut armor: f32,
    toughness: f32,
    attacker: Option<(f32, f32)>,
    effectiveness_delta: Option<f32>,
) -> f32 {
    if let Some((shred, pierce)) = attacker {
        let bypass = bypass_resistance(toughness);
        let mut shred = shred;
        if shred > 0.001 {
            shred *= 1.0 - bypass;
            armor *= 1.0 - shred;
        }
        let mut pierce = pierce;
        if pierce > 0.001 {
            pierce *= 1.0 - bypass;
            armor -= pierce;
        }
    }
    if armor <= 0.0 {
        return amount + (NEGATIVE_ARMOR_FACTOR * -armor * amount);
    }
    let mut reduction = armor_damage_reduction(amount, armor);
    if let Some(delta) = effectiveness_delta {
        let effectiveness = (1.0 - reduction + delta).clamp(0.0, 1.0);
        reduction = 1.0 - effectiveness;
    }
    amount * reduction
}

/// Vanilla `CombatRules.getDamageAfterAbsorb`'s fraction before enchantments
/// (`clamp(armor - damage / (2 + toughness / 4), armor * 0.2, 20) / 25`).
pub(crate) fn vanilla_armor_fraction(damage: f32, armor: f32, toughness: f32) -> f32 {
    let t = 2.0 + toughness / 4.0;
    java_clamp(armor - damage / t, armor * 0.2, 20.0) / 25.0
}

/// `Mth.clamp(float, float, float)`: `value < min ? min : Math.min(value, max)`.
pub(crate) fn java_clamp(value: f32, min: f32, max: f32) -> f32 {
    if value < min { min } else { java_min(value, max) }
}

/// `Math.min(float, float)` (NaN wins, -0 < +0).
fn java_min(a: f32, b: f32) -> f32 {
    if a.is_nan() {
        a
    } else if a == 0.0 && b == 0.0 && a.is_sign_negative() {
        a
    } else if a <= b {
        a
    } else {
        b
    }
}

/// The engine's applied armor-effectiveness change, read back from its reduction: `None`
/// when nothing changed it (no weapon enchantment) or when it can't be read (clamped).
pub(crate) fn effectiveness_delta(entered: f32, taken: f32, armor: f32, toughness: f32) -> Option<f32> {
    if entered <= 0.0 || armor <= 0.0 {
        return None;
    }
    let applied = taken / entered;
    let base = vanilla_armor_fraction(entered, armor, toughness);
    let delta = applied - base;
    (delta.abs() > 1.0e-5).then_some(delta)
}

/// Protection points recovered from the engine's clamped reduction
/// (`taken = local * min(points, 20) / 25`); vanilla points are whole numbers.
pub(crate) fn recover_prot_points(local: f32, taken: f32) -> f32 {
    if local <= 0.0 {
        return 0.0;
    }
    let points = taken / local * 25.0;
    let whole = points.round();
    if (points - whole).abs() < 1.0e-3 { whole } else { points }
}

/// The Sundering redirect: `Math.max(value + damage * level * 0.2F, 0)` where `value` is
/// Resistance's `damage * (25 - resist) / 25`.
pub(crate) fn sundered(damage: f32, remainder: i32, sundering_level: i32) -> f32 {
    let mut value = (damage * remainder as f32) / 25.0;
    if sundering_level > 0 {
        value += damage * sundering_level as f32 * 0.2;
    }
    value.max(0.0)
}

// ---- the listener ---------------------------------------------------------------------

/// Appends the combat-rule modifiers to an incoming hit that is going through.
pub(crate) fn apply(level: &mut dyn HitHost, event: &mut LivingIncomingDamageEvent<'_>) {
    if event.cancelled {
        return;
    }
    let Some(keys) = KEYS.get() else {
        return;
    };
    let kind = event.source.damage_type;
    let in_tag = |level: &dyn HitHost, tag: TagKey<DamageTypeKey>| level.tags().damage_type_in_tag(kind, tag) == Some(true);
    let bypasses_armor = in_tag(level, keys.bypasses_armor);
    let bypasses_effects = in_tag(level, keys.bypasses_effects);
    let bypasses_resistance = in_tag(level, keys.bypasses_resistance);

    let attacker = level.causing().map(|a| {
        let v = |id| a.attribute_value(id).unwrap_or(0.0) as f32;
        ((v(ARMOR_SHRED), v(ARMOR_PIERCE)), (v(PROT_SHRED), v(PROT_PIERCE)))
    });
    let Some(victim) = level.victim() else {
        return;
    };
    // The engine's `armor::values`: the computed armor floored to an int, toughness as is.
    let armor = victim.attribute_value(ARMOR).unwrap_or(0.0).floor() as i32 as f32;
    let toughness = victim.attribute_value(ARMOR_TOUGHNESS).unwrap_or(0.0) as f32;
    let resistance = victim.effect(keys.resistance).map(|e| e.amplifier);
    let sundering = victim.effect(keys.sundering).map_or(0, |e| e.amplifier.wrapping_add(1));

    let armor_attacker = attacker.map(|a| a.0);
    let prot_attacker = attacker.map(|a| a.1);
    // Sundering rides the Resistance site when the engine runs it; otherwise (no Resistance,
    // so the engine skips `Reduction::MobEffects`) it is added after armor, where Java's
    // forced branch adds it with a 25/25 remainder.
    let magic_runs = !bypasses_effects && !bypasses_resistance;
    let sunder_after_armor = magic_runs && resistance.is_none() && sundering > 0;

    event.container.add_reduction_modifier(Reduction::Armor, move |view, taken| {
        let entered = view.new_damage();
        let mut after = entered - taken;
        if !bypasses_armor {
            let delta = effectiveness_delta(entered, taken, armor, toughness);
            after = damage_after_armor(entered, armor, toughness, armor_attacker, delta);
        }
        if sunder_after_armor {
            after = sundered(after, 25, sundering);
        }
        entered - after
    });

    // The engine's protection step measures against its own local damage (vanilla's
    // Resistance result), which differs from the live damage once Sundering rode the
    // Resistance site; the MobEffects modifier hands that local to the Enchantments one.
    let engine_local: Rc<Cell<Option<f32>>> = Rc::new(Cell::new(None));
    if magic_runs && let Some(amp) = resistance {
        let remainder = 25i32.wrapping_sub(amp.wrapping_add(1).wrapping_mul(5));
        let engine_local = Rc::clone(&engine_local);
        event.container.add_reduction_modifier(Reduction::MobEffects, move |view, _taken| {
            let damage = view.new_damage();
            engine_local.set(Some(((damage * remainder as f32) / 25.0).max(0.0)));
            damage - sundered(damage, remainder, sundering)
        });
    }

    event.container.add_reduction_modifier(Reduction::Enchantments, move |view, taken| {
        let local = view.new_damage();
        // Vanilla's protected damage, then its points from the engine's own local.
        let vanilla_after = local - taken;
        let engine = engine_local.get().unwrap_or(local);
        let points = recover_prot_points(engine, engine - vanilla_after);
        local - damage_after_protection(local, points, prot_attacker)
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    // Expected bits from the Java 3.1.0 formulas run on JDK 22 (float arithmetic).
    #[test]
    fn armor_matches_java() {
        let cases: [(f32, f32, f32, Option<(f32, f32)>, u32); 6] = [
            (10.0, 20.0, 8.0, None, 1079334230),
            (30.0, 20.0, 8.0, None, 1095612124),
            (7.5, 15.0, 0.0, Some((0.25, 3.0)), 1082360257),
            (12.0, 4.0, 2.0, Some((0.0, 10.0)), 1095770308),
            (25.0, 30.0, 12.0, Some((0.5, 0.0)), 1092666766),
            (5.0, 0.0, 0.0, None, 1084227584),
        ];
        for (amount, armor, toughness, attacker, bits) in cases {
            let got = damage_after_armor(amount, armor, toughness, attacker, None);
            assert_eq!(got.to_bits(), bits, "{amount} {armor} {toughness} {attacker:?}");
        }
        let breach = damage_after_armor(10.0, 20.0, 8.0, None, Some(-0.45));
        assert_eq!(breach.to_bits(), 1090169515);
    }

    #[test]
    fn protection_matches_java() {
        let cases: [(f32, f32, Option<(f32, f32)>, u32); 4] = [
            (10.0, 16.0, None, 1086324736),
            (10.0, 34.0, None, 1069547518),
            (9.5, 12.0, Some((0.5, 2.0)), 1091095757),
            (4.0, 3.0, Some((0.0, 5.0)), 1082130432),
        ];
        for (amount, points, attacker, bits) in cases {
            assert_eq!(damage_after_protection(amount, points, attacker).to_bits(), bits);
        }
    }

    #[test]
    fn sundering_matches_java() {
        assert_eq!(sundered(10.0, 25, 2).to_bits(), 1096810496);
        assert_eq!(sundered(7.3, 15, 1).to_bits(), 1085989192);
        assert_eq!(sundered(3.0, -5, 0).to_bits(), 0);
    }

    #[test]
    fn vanilla_fraction_and_readback() {
        let f = vanilla_armor_fraction(10.0, 20.0, 8.0);
        assert_eq!(f.to_bits(), 1060320051);
        // No enchantment: the engine took exactly the vanilla fraction, so no delta.
        let taken = 10.0 - 10.0 * (1.0 - f);
        assert_eq!(effectiveness_delta(10.0, taken, 20.0, 8.0), None);
        // Breach IV (-0.6): delta reads back.
        let taken = 10.0 - 10.0 * (1.0 - (f - 0.6));
        let d = effectiveness_delta(10.0, taken, 20.0, 8.0).unwrap();
        assert!((d + 0.6).abs() < 1.0e-5);
        // Protection 16 points on 10 damage: 6.4 left.
        assert_eq!(recover_prot_points(10.0, 10.0 - 10.0 * (1.0 - 16.0 / 25.0)), 16.0);
    }
}
