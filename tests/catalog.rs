#[path = "../src/catalog.rs"]
mod catalog;

#[test]
fn java_3_1_0_attribute_bounds_and_defaults() {
    let definitions = catalog::ATTRIBUTES;
    assert_eq!(definitions.len(), 21);
    let lookup = |id| {
        definitions
            .iter()
            .find(|definition| definition.id == id)
            .unwrap()
    };
    assert_eq!(lookup("crit_chance").default, 0.05);
    assert_eq!(lookup("prot_shred").max, 0.90);
    assert_eq!(lookup("cooldown_reduction").min, -10.0);
    assert_eq!(lookup("cooldown_reduction").max, 0.95);
    assert_eq!(lookup("healing_received").default, 1.0);
    assert_eq!(lookup("experience_gained").default, 1.0);
    assert_eq!(lookup("crit_chance").display, catalog::Display::Percentage);
    assert_eq!(lookup("elytra_flight").display, catalog::Display::Boolean);
    for definition in definitions {
        assert!((definition.min..=definition.max).contains(&definition.default));
    }
}
