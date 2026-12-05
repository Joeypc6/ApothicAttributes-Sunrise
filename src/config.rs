//! `ALConfig`: the Java mod's Placebo file `config/apotheosis/apothic_attributes.cfg`, with its
//! categories, keys, defaults and ranges. It is read when the server is about to start and again on
//! every data reload (Java's `al_config` reload listener); a missing file is written with the
//! defaults.
//!
//! What the port uses: `Negative Armor Factor` (combat rules) and the formula keys, which, as in
//! Java, only matter when changed from their defaults: a changed formula needs Java's EvalEx
//! expression language, which the port doesn't have, so it is logged and the default formula is
//! kept. `Ancient Knowledge Multiplier` is read but can't reach the effect (its modifier amount is
//! data, linear in the level). The GUI keys belong to the attributes screen, which isn't ported.

use std::path::PathBuf;
use std::sync::{Mutex, RwLock};

pub(crate) const FILE: &str = "apotheosis/apothic_attributes.cfg";

pub(crate) const DEFAULT_PROT: &str = "1 - min(0.025 * protPoints, 0.85)";
pub(crate) const DEFAULT_A_VALUE: &str = "if(damage < 20, 10, 10 + (damage - 20) / 2)";
pub(crate) const DEFAULT_ARMOR: &str = "a / (a + armor)";
pub(crate) const DEFAULT_TOUGHNESS: &str = "min(toughness * 0.02, 0.6)";

/// `ALConfig.DEFAULT_BLOCKED_ATTRIBUTES`.
pub(crate) const DEFAULT_HIDDEN: [&str; 10] = [
    "neoforge:nametag_distance",
    "neoforge:creative_flight",
    "apothic_attributes:elytra_flight",
    "apothic_attributes:ghost_health",
    "minecraft:camera_distance",
    "minecraft:explosion_knockback_resistance",
    "minecraft:mining_efficiency",
    "minecraft:movement_efficiency",
    "minecraft:waypoint_receive_range",
    "minecraft:waypoint_transmit_range",
];

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Config {
    pub enable_attributes_gui: bool,
    pub enable_potion_tooltips: bool,
    pub knowledge_multiplier: f32,
    /// The raw `Hidden Attributes` entries (wildcards and negations are resolved by the screen).
    pub hidden_attributes: Vec<String>,
    pub negative_armor_factor: f32,
    /// Formula keys whose value differs from the default (Java's non-empty `Optional<Expression>`).
    pub custom_formulas: Vec<&'static str>,
}

impl Default for Config {
    fn default() -> Self {
        parse("")
    }
}

static CURRENT: RwLock<Option<Config>> = RwLock::new(None);
static PATH: Mutex<Option<PathBuf>> = Mutex::new(None);

/// The loaded config, or the defaults before the first load.
pub(crate) fn negative_armor_factor() -> f32 {
    CURRENT.read().unwrap_or_else(|e| e.into_inner()).as_ref().map_or(0.015, |c| c.negative_armor_factor)
}

/// `ALConfig.load()` at server start, remembering the path for reloads.
pub(crate) fn load(config_dir: &std::path::Path) {
    let path = config_dir.join(FILE);
    *PATH.lock().unwrap_or_else(|e| e.into_inner()) = Some(path);
    reload();
}

/// The reload listener: read the file again (written with the defaults when missing).
pub(crate) fn reload() {
    let Some(path) = PATH.lock().unwrap_or_else(|e| e.into_inner()).clone() else { return };
    let text = match std::fs::read(&path) {
        Ok(bytes) => String::from_utf8_lossy(&bytes).into_owned(),
        Err(_) => {
            if let Some(dir) = path.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            let _ = std::fs::write(&path, default_file());
            default_file()
        }
    };
    let config = parse(&text);
    for key in &config.custom_formulas {
        eprintln!(
            "[apothic_attributes] config \"{key}\" is changed from its default; custom formulas need Java's EvalEx expressions, which this port doesn't have, so the default formula stays in use"
        );
    }
    *CURRENT.write().unwrap_or_else(|e| e.into_inner()) = Some(config);
}

/// A property's value: `X:"Name"=value` (any type letter).
fn value<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    let needle = format!("\"{key}\"=");
    text.lines().find_map(|line| {
        let line = line.trim();
        let rest = line.get(2..)?;
        (line.as_bytes().get(1) == Some(&b':')).then_some(())?;
        rest.strip_prefix(&needle).map(str::trim)
    })
}

/// A string list: `S:"Name" <` then one entry per line until `>`.
fn list(text: &str, key: &str) -> Option<Vec<String>> {
    let head = format!("\"{key}\" <");
    let mut lines = text.lines().map(str::trim);
    lines.find(|l| l.len() > 2 && l.as_bytes()[1] == b':' && l[2..].starts_with(&head))?;
    Some(lines.take_while(|l| *l != ">").filter(|l| !l.is_empty()).map(str::to_owned).collect())
}

fn boolean(text: &str, key: &str, default: bool) -> bool {
    match value(text, key) {
        Some("true") => true,
        Some("false") => false,
        _ => default,
    }
}

/// `Configuration.getFloat`: out-of-range values clamp; an unreadable value keeps the default.
fn float(text: &str, key: &str, default: f32, min: f32, max: f32) -> f32 {
    match value(text, key).and_then(|v| v.parse::<f64>().ok()) {
        Some(v) if v < f64::from(min) => min,
        Some(v) if v > f64::from(max) => max,
        Some(v) => v as f32,
        None => default,
    }
}

pub(crate) fn parse(text: &str) -> Config {
    let mut custom_formulas = Vec::new();
    for (key, default) in [
        ("Protection Formula", DEFAULT_PROT),
        ("A-Value Formula", DEFAULT_A_VALUE),
        ("Armor Formula", DEFAULT_ARMOR),
        ("Armor Toughness Formula", DEFAULT_TOUGHNESS),
    ] {
        if value(text, key).is_some_and(|v| v != default) {
            custom_formulas.push(key);
        }
    }
    Config {
        enable_attributes_gui: boolean(text, "Enable Attributes GUI", true),
        enable_potion_tooltips: boolean(text, "Enable Potion Tooltips", true),
        knowledge_multiplier: float(text, "Ancient Knowledge Multiplier", 4.0, 1.0, 1024.0),
        hidden_attributes: list(text, "Hidden Attributes").unwrap_or_else(|| DEFAULT_HIDDEN.iter().map(|s| (*s).to_owned()).collect()),
        negative_armor_factor: float(text, "Negative Armor Factor", 0.015, 0.0, 1.0),
        custom_formulas,
    }
}

fn comment(out: &mut String, text: &str) {
    for line in text.lines() {
        out.push_str("    # ");
        out.push_str(line);
        out.push('\n');
    }
}

/// The file Java writes for a fresh install (`cfg.save()`), category by category.
pub(crate) fn default_file() -> String {
    let mut o = String::from("# Configuration file\n\n");
    o.push_str("combat_rules {\n");
    let formula = |o: &mut String, key: &str, default: &str, about: &str| {
        comment(o, about);
        comment(o, &format!("Default: {default}"));
        o.push_str(&format!("    S:\"{key}\"={default}\n\n"));
    };
    formula(&mut o, "A-Value Formula", DEFAULT_A_VALUE, "The a-value formula, which computes an intermediate used in the armor formula.\nArguments:\n    'damage' - The damage of the incoming attack.\nOutput:\n    The a-value, which will be supplied as an argument to the armor formula.\nReference:\n    See https://github.com/ezylang/EvalEx#usage-examples for how to write expressions.");
    formula(&mut o, "Armor Formula", DEFAULT_ARMOR, "The armor damage reduction formula.\nComputed after Armor Pierce and Armor Shred are applied.\nArguments:\n    'a' - The a-value computed by the a-value formula.\n    'damage' - The damage of the incoming attack.\n    'armor' - The armor value of the user after reductions.\n    'toughness' - The armor toughness value of the user.\nOutput:\n    The percentage of damage taken after armor has been applied, from 0 (no damage taken) to 1 (full damage taken).\nReference:\n    See https://github.com/ezylang/EvalEx#usage-examples for how to write expressions.\nNote:\n    The vanilla formula is: 1 - min(max(armor - damage / (2 + toughness / 4), armor / 5), 20) / 25");
    formula(&mut o, "Armor Toughness Formula", DEFAULT_TOUGHNESS, "The armor toughness formula.\nThis is used to determine how armor toughness impacts enemy Armor Pierce / Armor Shred.\nArguments:\n    'damage' - The damage of the incoming attack.\n    'armor' - The armor value of the user after reductions.\n    'toughness' - The armor toughness value of the user.\nOutput:\n    The percentage by which enemy armor pierce/shred will be reduced, from 0 (no change) to 1 (preventing it completely).\nReference:\n    See https://github.com/ezylang/EvalEx#usage-examples for how to write expressions.");
    comment(&mut o, "The factor by which negative armor values will increase incoming damage.\nEach point of negative armor will increase incoming damage by this factor.\nA value of 0.015 means that 1 point of negative armor will increase incoming damage by 1.5%.\nNote:\n    Negative armor is typically only encountered when the attacker has more armor pen than the defender has armor.\nDefault: 0.015; Range: [0.0 ~ 1.0]");
    o.push_str("    S:\"Negative Armor Factor\"=0.015\n\n");
    formula(&mut o, "Protection Formula", DEFAULT_PROT, "The protection damage reduction formula.\nComputed after Prot Pierce and Prot Shred are applied.\nArguments:\n    'protPoints' - The number of protection points the user has after reductions.\nOutput:\n    The percentage of damage taken after protection has been applied, from 0 (no damage taken) to 1 (full damage taken).\nReference:\n    See https://github.com/ezylang/EvalEx#usage-examples for how to write expressions.");
    o.push_str("}\n\n\neffects {\n");
    comment(&mut o, "The value (per-level) of the Experience Gained attribute modifier provided by Ancient Knowledge.\nSynced.\nDefault: 4.0; Range: [1.0 ~ 1024.0]");
    o.push_str("    S:\"Ancient Knowledge Multiplier\"=4.0\n}\n\n\ngeneral {\n");
    comment(&mut o, "If the Attributes GUI is available.\nClient-authoritative.\nDefault: true");
    o.push_str("    B:\"Enable Attributes GUI\"=true\n\n");
    comment(&mut o, "If description tooltips will be added to potion items.\nClient-authoritative.\nDefault: true");
    o.push_str("    B:\"Enable Potion Tooltips\"=true\n\n");
    comment(&mut o, "A list of attributes that will be hidden from the Attributes GUI. Client-authoritative.\nThis is useful for attributes that are not meant to be visible to players, such as those used by Apothic Attributes itself.\nThis config supports the following input formats:\n    - Identifier strings, such as minecraft:generic.max_health, used to block specific attributes.\n    - Namespaced wildcards, such as apothic_attributes:*, used to block all attributes in a namespace.\n    - Negation entries, such as !apothic_attributes:elytra_flight, which will un-block a specific attribute that would otherwise be blocked by a wildcard.\nNote:\n    The list is processed in order. Place negation entries at the end of the list to ensure they take precedence.");
    o.push_str("    S:\"Hidden Attributes\" <\n");
    for entry in DEFAULT_HIDDEN {
        o.push_str(&format!("        {entry}\n"));
    }
    o.push_str("     >\n}\n\n\n");
    o
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_default_file_reads_back_as_the_java_defaults() {
        let c = parse(&default_file());
        assert_eq!(c, parse(""));
        assert!(c.enable_attributes_gui && c.enable_potion_tooltips);
        assert_eq!((c.knowledge_multiplier, c.negative_armor_factor), (4.0, 0.015));
        assert_eq!(c.hidden_attributes, DEFAULT_HIDDEN);
        assert!(c.custom_formulas.is_empty());
    }

    #[test]
    fn values_clamp_and_changed_formulas_are_noticed() {
        let c = parse("    S:\"Negative Armor Factor\"=2\n    S:\"Ancient Knowledge Multiplier\"=0.5\n    B:\"Enable Attributes GUI\"=false\n    S:\"Armor Formula\"=a / (a + armor * 2)\n    S:\"Hidden Attributes\" <\n        apothic_attributes:*\n        !apothic_attributes:crit_chance\n     >\n");
        assert_eq!((c.negative_armor_factor, c.knowledge_multiplier), (1.0, 1.0));
        assert!(!c.enable_attributes_gui);
        assert_eq!(c.custom_formulas, ["Armor Formula"]);
        assert_eq!(c.hidden_attributes, ["apothic_attributes:*", "!apothic_attributes:crit_chance"]);
        assert_eq!(parse("S:\"Negative Armor Factor\"=nope").negative_armor_factor, 0.015);
    }
}
