# Parity audit: Apothic Attributes

Audited 2026-12-05. Original: Apothic Attributes 3.1.0 for Minecraft Java 26.1.2 (Shadows-of-Fire/Apothic-Attributes at 44d0a83).

**Parity: 15% (11 of 72 rows are Same).**

Same 11, Differs 8, Missing 32, Engine-blocked 11, Untested 10.

Parity is the number of Same rows divided by all rows, rounded to a whole number. A row without test or in-game evidence is Untested and does not count as Same.

Port target: Sunrise Dev 814d486 (2026-12-02). Evidence: unit tests and tests/ingame.sh (13 of 13 pass on a Linux test machine, 2026-12-05).

| Area | Feature | Status | Notes |
|---|---|---|---|
| Attribute | Registration: 21 attributes with Java ids, defaults, ranges | Same | Unit test tests/catalog.rs against ALObjects; mod attributes accepted in summon data in game |
| Attribute | Default attribute rows on vanilla living entities | Untested | src/living_entities.txt registers every row; not compared entity by entity |
| Attribute | armor_pierce | Same | In game: pierce 10 on armor 20/toughness 8 leaves 95.37037 health, as Java |
| Attribute | armor_shred | Same | In game: shred 0.5 gives the Java result |
| Attribute | arrow_damage | Untested | src/mechanics.rs scales arrow base damage once per arrow; no test |
| Attribute | arrow_velocity | Untested | src/mechanics.rs scales arrow velocity; no test |
| Attribute | cold_damage | Engine-blocked | Hit hooks can't deal a second hit or write entities ([sunrise#8064](https://github.com/sunrise-org/sunrise/issues/8064)) |
| Attribute | crit_chance | Differs | In game: chance 1 crits as Java; the roll uses the level random, not the victim's, and the crit particle isn't sent ([sunrise#8064](https://github.com/sunrise-org/sunrise/issues/8064)) |
| Attribute | crit_damage | Differs | In game: 2.0 doubles the hit; Java's vanilla-crit multiplier is left out (no attacker in the crit hook, [sunrise#8065](https://github.com/sunrise-org/sunrise/issues/8065)) |
| Attribute | current_hp_damage | Engine-blocked | Hit hooks can't deal a second hit ([sunrise#8064](https://github.com/sunrise-org/sunrise/issues/8064)) |
| Attribute | dodge_chance | Differs | Projectile dodge uses Java's seed; melee dodge uses an approximate range and sends no smoke ([sunrise#8064](https://github.com/sunrise-org/sunrise/issues/8064)); no test |
| Attribute | draw_speed | Untested | src/draw_speed.rs adjusts the use tick; no test |
| Attribute | experience_gained | Untested | Mob XP and block XP (src/block_xp.rs, Java int cast unit-tested); not tested in game |
| Attribute | fire_damage | Engine-blocked | Hit hooks can't deal a second hit or set fire ([sunrise#8064](https://github.com/sunrise-org/sunrise/issues/8064)) |
| Attribute | ghost_health | Missing | Not implemented |
| Attribute | healing_received | Same | In game: instant health heals scale as Java (Grievous and Vitality cases) |
| Attribute | life_steal | Engine-blocked | Hit hooks can't heal the attacker ([sunrise#8064](https://github.com/sunrise-org/sunrise/issues/8064)) |
| Attribute | overheal | Engine-blocked | No way to write absorption or raise the maximum absorption ([sunrise#8064](https://github.com/sunrise-org/sunrise/issues/8064)) |
| Attribute | projectile_damage | Untested | src/mechanics.rs scales by the shooter's value; no test |
| Attribute | prot_pierce | Differs | The engine caps protection at 20 points before the mod sees it, so values above 20 differ ([sunrise#8069](https://github.com/sunrise-org/sunrise/issues/8069)) |
| Attribute | prot_shred | Differs | Same cap as prot_pierce ([sunrise#8069](https://github.com/sunrise-org/sunrise/issues/8069)) |
| Attribute | elytra_flight | Missing | Not implemented |
| Attribute | cooldown_reduction | Missing | Not implemented (Java AbilityCooldowns/CooldownTracker) |
| Combat rule | Armor formula (ALCombatRules.getDamageAfterArmor) | Same | In game: 10 on armor 20/toughness 8 leaves 96.666664 health, bit-exact unit tests against the JDK |
| Combat rule | Negative armor (Negative Armor Factor 0.015) | Same | In game: armor -16 takes 12.4 |
| Combat rule | Armor-bypassing damage keeps vanilla | Same | In game: magic damage ignores armor |
| Combat rule | Protection formula | Differs | Exact below 20 protection points; the engine clamps above ([sunrise#8069](https://github.com/sunrise-org/sunrise/issues/8069)) |
| Combat rule | Trident hit damage (ThrownTridentMixin) | Engine-blocked | No hook on the trident's hit damage ([sunrise#8068](https://github.com/sunrise-org/sunrise/issues/8068)) |
| Combat rule | Mobs pick targets by attribute (NearestAttackableTargetGoalMixin) | Missing | Not implemented |
| Combat rule | Auxiliary damage tracker and hurt-time reset (AuxDmgTracker) | Engine-blocked | Invulnerable time and last-hurt values aren't reachable ([sunrise#8064](https://github.com/sunrise-org/sunrise/issues/8064)) |
| Combat rule | Piercing arrows ignore dodged entities (MC-9370 fix) | Engine-blocked | No write access to an arrow's ignored-entity list ([sunrise#8066](https://github.com/sunrise-org/sunrise/issues/8066)) |
| Mob effect | Bleeding | Differs | In game: 2 damage every 40 ticks bypassing armor, as Java; the damage source has no attacker ([sunrise#8067](https://github.com/sunrise-org/sunrise/issues/8067)) |
| Mob effect | Detonation | Engine-blocked | Effect ticks can't read or reset fire ticks or spawn particles ([sunrise#8067](https://github.com/sunrise-org/sunrise/issues/8067)) |
| Mob effect | Flying | Engine-blocked | No creative-flight attribute ([sunrise#1197](https://github.com/sunrise-org/sunrise/issues/1197)) |
| Mob effect | Grievous Wounds | Same | In game: instant health heals 4 x 0.6 |
| Mob effect | Ancient Knowledge | Untested | Effect data scales experience_gained by 4 per level; no test |
| Mob effect | Sundering | Same | In game: level II without Resistance and level I with Resistance match Java |
| Mob effect | Bursting Vitality | Same | In game: levels II and V scale heals as Java |
| Potion | Resistance potions (3) and brewing recipes | Missing | Not implemented |
| Potion | Absorption potions (3) and brewing recipes | Missing | Not implemented |
| Potion | Haste potions (3) and brewing recipes | Missing | Not implemented |
| Potion | Mining Fatigue potions (3) and brewing recipes | Missing | Not implemented |
| Potion | Wither potions (3) and brewing recipes | Missing | Not implemented |
| Potion | Sundering potions (3) and brewing recipes | Missing | Not implemented |
| Potion | Ancient Knowledge potions (3) and brewing recipes | Missing | Not implemented |
| Potion | Bursting Vitality potions (3) and brewing recipes | Missing | Not implemented |
| Potion | Grievous Wounds potions (3) and brewing recipes | Missing | Not implemented |
| Potion | Levitation potions (1) and brewing recipes | Missing | Not implemented |
| Potion | Flying potions (3) and brewing recipes | Missing | Not implemented |
| Data | Damage type: bleeding | Same | Used by the Bleeding test in game |
| Data | Damage types: cold, fire, current HP, detonation | Untested | Defined in data/apothic_attributes/damage_type; their sources are engine-blocked |
| Data | Damage-type tags | Untested | Shipped; only bypasses_armor is exercised in game |
| Data | Particle apoth_crit | Missing | Not implemented |
| Data | Sound dodge | Untested | Sound asset is defined; no test |
| Data | Item component bonus_attribute_modifiers | Missing | Not implemented |
| Data | Item component bonus_stack_attribute_modifiers | Missing | Not implemented |
| Data | Registries entity_equipment_slot and entity_slot_group | Missing | Not implemented |
| GUI and client | Attributes screen in the inventory (AttributesGui) | Missing | Not implemented |
| GUI and client | Attribute tooltips with modifier sources | Missing | Not implemented |
| GUI and client | Potion tooltips | Missing | Not implemented |
| GUI and client | Crit particle packet | Missing | Not implemented |
| GUI and client | Config sync packet | Missing | Not implemented |
| Command | /apoth root command | Missing | Not implemented |
| Command | Bonus modifier command | Missing | Not implemented |
| Config option | Enable Attributes GUI | Missing | No config file |
| Config option | Enable Potion Tooltips | Missing | No config file |
| Config option | Ancient Knowledge Multiplier | Missing | No config file |
| Config option | Hidden Attributes | Missing | No config file |
| Config option | Negative Armor Factor | Differs | Fixed at the Java default 0.015; not configurable |
| Integration | JEI plugin | Missing | Not implemented |
| Integration | Curios slots | Missing | Not implemented (no Curios on Sunrise) |
| Integration | Attribute and /attribute command use of mod attributes | Engine-blocked | /attribute and item attribute modifiers can't name mod attributes (engine bug) ([sunrise#8072](https://github.com/sunrise-org/sunrise/issues/8072)) |
