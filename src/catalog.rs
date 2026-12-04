pub struct Definition {
    pub id: &'static str,
    pub default: f64,
    pub min: f64,
    pub max: f64,
    pub display: Display,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Display {
    Ranged,
    Percentage,
    Boolean,
}

impl Definition {
    const fn new(id: &'static str, default: f64, min: f64, max: f64, display: Display) -> Self {
        Self {
            id,
            default,
            min,
            max,
            display,
        }
    }
}

// Registry definitions from ALObjects.Attributes, Apothic Attributes 3.1.0 (MIT).
pub const ATTRIBUTES: &[Definition] = &[
    Definition::new("armor_pierce", 0.0, 0.0, 1000.0, Display::Ranged),
    Definition::new("armor_shred", 0.0, 0.0, 2.0, Display::Percentage),
    Definition::new("arrow_damage", 1.0, 0.0, 10.0, Display::Percentage),
    Definition::new("arrow_velocity", 1.0, 0.0, 10.0, Display::Percentage),
    Definition::new("cold_damage", 0.0, 0.0, 1000.0, Display::Ranged),
    Definition::new("crit_chance", 0.05, 0.0, 10.0, Display::Percentage),
    Definition::new("crit_damage", 1.5, 1.0, 100.0, Display::Percentage),
    Definition::new("current_hp_damage", 0.0, 0.0, 1.0, Display::Percentage),
    Definition::new("dodge_chance", 0.0, 0.0, 1.0, Display::Percentage),
    Definition::new("draw_speed", 1.0, 0.0, 4.0, Display::Percentage),
    Definition::new("experience_gained", 1.0, 0.0, 1000.0, Display::Percentage),
    Definition::new("fire_damage", 0.0, 0.0, 1000.0, Display::Ranged),
    Definition::new("ghost_health", 0.0, 0.0, 1000.0, Display::Ranged),
    Definition::new("healing_received", 1.0, 0.0, 1000.0, Display::Percentage),
    Definition::new("life_steal", 0.0, 0.0, 10.0, Display::Percentage),
    Definition::new("overheal", 0.0, 0.0, 10.0, Display::Percentage),
    Definition::new("projectile_damage", 1.0, 0.0, 10.0, Display::Percentage),
    Definition::new("prot_pierce", 0.0, 0.0, 34.0, Display::Ranged),
    Definition::new("prot_shred", 0.0, 0.0, 0.90, Display::Percentage),
    Definition::new("elytra_flight", 0.0, 0.0, 1.0, Display::Boolean),
    Definition::new("cooldown_reduction", 0.0, -10.0, 0.95, Display::Percentage),
];
