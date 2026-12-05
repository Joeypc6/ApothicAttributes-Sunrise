# Parity audit: Apothic Attributes

Audited 2026-12-05. Original: Apothic Attributes 3.1.0 for Minecraft Java 26.1.2 (Shadows-of-Fire/Apothic-Attributes at 44d0a83).

**Parity: 6% (4 of 72 rows are Same).**

Same 4, Differs 10, Missing 21, Engine-blocked 12, Untested 25.

Parity is the number of Same rows divided by all rows, rounded to a whole number. A row without test or in-game evidence is Untested and does not count as Same.

Port target: Sunrise Dev 814d486 (2026-12-02). Evidence: unit tests (`cargo test`). In-game evidence counts only from a Windows PC run; tests/ingame.sh passed 13 of 13 on a Linux test machine (2026-12-05), which doesn't count, so those rows are Untested until the PC run.

| Area | Feature | Status | Notes |
|---|---|---|---|
| Attribute | Registration: 21 attributes with Java ids, defaults, ranges | Same | Unit test tests/catalog.rs against ALObjects; mod attributes accepted in summon data in game |
| Attribute | Default attribute rows on vanilla living entities | Untested | src/living_entities.txt registers every row; not compared entity by entity |
| Attribute | armor_pierce | Untested | Unit tests match Java's float math; in game (pierce 10 on armor 20/toughness 8 leaves 95.37037 health) passed on the Linux test machine, which doesn't count as evidence; Windows PC run pending |
| Attribute | armor_shred | Untested | In game: shred 0.5 gives the Java result; passed on the Linux test machine, which doesn't count as evidence; Windows PC run pending |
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
| Attribute | ghost_health | Same | Java registers it and reads it nowhere else; registration covered by tests/catalog.rs |
| Attribute | healing_received | Untested | In game: instant health heals scale as Java (Grievous and Vitality cases); passed on the Linux test machine, which doesn't count as evidence; Windows PC run pending |
| Attribute | life_steal | Engine-blocked | Hit hooks can't heal the attacker ([sunrise#8064](https://github.com/sunrise-org/sunrise/issues/8064)) |
| Attribute | overheal | Engine-blocked | No way to write absorption or raise the maximum absorption ([sunrise#8064](https://github.com/sunrise-org/sunrise/issues/8064)) |
| Attribute | projectile_damage | Untested | src/mechanics.rs scales by the shooter's value; no test |
| Attribute | prot_pierce | Differs | The engine caps protection at 20 points before the mod sees it, so values above 20 differ ([sunrise#8069](https://github.com/sunrise-org/sunrise/issues/8069)) |
| Attribute | prot_shred | Differs | Same cap as prot_pierce ([sunrise#8069](https://github.com/sunrise-org/sunrise/issues/8069)) |
| Attribute | elytra_flight | Engine-blocked | src/modifiers.rs adds +1 elytra_item_flight to gliders (unit-tested), but no hook lets the attribute decide whether an entity can glide (no Sunrise issue filed yet) |
| Attribute | cooldown_reduction | Same | src/cooldowns.rs: AbilityCooldowns/CooldownTracker, apply_cdr rounding and the attachment codec unit-tested against Java; saved, synced, kept on death, pruned on login |
| Combat rule | Armor formula (ALCombatRules.getDamageAfterArmor) | Same | In game: 10 on armor 20/toughness 8 leaves 96.666664 health, bit-exact unit tests against the JDK |
| Combat rule | Negative armor (Negative Armor Factor 0.015) | Untested | In game: armor -16 takes 12.4; passed on the Linux test machine, which doesn't count as evidence; Windows PC run pending |
| Combat rule | Armor-bypassing damage keeps vanilla | Untested | In game: magic damage ignores armor; passed on the Linux test machine, which doesn't count as evidence; Windows PC run pending |
| Combat rule | Protection formula | Differs | Exact below 20 protection points; the engine clamps above ([sunrise#8069](https://github.com/sunrise-org/sunrise/issues/8069)) |
| Combat rule | Trident hit damage (ThrownTridentMixin) | Engine-blocked | No hook on the trident's hit damage ([sunrise#8068](https://github.com/sunrise-org/sunrise/issues/8068)) |
| Combat rule | Mobs pick targets by attribute (NearestAttackableTargetGoalMixin) | Untested | The engine's target search already reads the live follow_range (sunrise-sim target.rs); no test |
| Combat rule | Auxiliary damage tracker and hurt-time reset (AuxDmgTracker) | Engine-blocked | Invulnerable time and last-hurt values aren't reachable ([sunrise#8064](https://github.com/sunrise-org/sunrise/issues/8064)) |
| Combat rule | Piercing arrows ignore dodged entities (MC-9370 fix) | Engine-blocked | No write access to an arrow's ignored-entity list ([sunrise#8066](https://github.com/sunrise-org/sunrise/issues/8066)) |
| Mob effect | Bleeding | Differs | In game: 2 damage every 40 ticks bypassing armor, as Java; the damage source has no attacker ([sunrise#8067](https://github.com/sunrise-org/sunrise/issues/8067)) |
| Mob effect | Detonation | Engine-blocked | Effect ticks can't read or reset fire ticks or spawn particles ([sunrise#8067](https://github.com/sunrise-org/sunrise/issues/8067)) |
| Mob effect | Flying | Engine-blocked | No creative-flight attribute ([sunrise#1197](https://github.com/sunrise-org/sunrise/issues/1197)) |
| Mob effect | Grievous Wounds | Untested | In game: instant health heals 4 x 0.6; passed on the Linux test machine, which doesn't count as evidence; Windows PC run pending |
| Mob effect | Ancient Knowledge | Differs | Effect data gives 3 per level: exact at level I (Java 4*(amp+1)-1), higher levels and the Ancient Knowledge Multiplier differ because effect modifiers are linear data (no Sunrise issue filed yet) |
| Mob effect | Sundering | Untested | In game: level II without Resistance and level I with Resistance match Java; passed on the Linux test machine, which doesn't count as evidence; Windows PC run pending |
| Mob effect | Bursting Vitality | Untested | In game: levels II and V scale heals as Java; passed on the Linux test machine, which doesn't count as evidence; Windows PC run pending |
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
| Data | Damage type: bleeding | Untested | Used by the Bleeding test in game; passed on the Linux test machine, which doesn't count as evidence; Windows PC run pending |
| Data | Damage types: cold, fire, current HP, detonation | Untested | Defined in data/apothic_attributes/damage_type; their sources are engine-blocked |
| Data | Damage-type tags | Untested | Shipped; only bypasses_armor is exercised in game |
| Data | Particle apoth_crit | Missing | Not implemented |
| Data | Sound dodge | Untested | Sound asset is defined; no test |
| Data | Item component bonus_attribute_modifiers | Untested | src/modifiers.rs decodes the vanilla list codec and applies it through item_attribute_modifier; unit tests; not tested in game |
| Data | Item component bonus_stack_attribute_modifiers | Untested | src/modifiers.rs (full and bare-list forms, withModifierAdded); unit tests; not tested in game |
| Data | Registries entity_equipment_slot and entity_slot_group | Missing | Not registered; bonus_stack_attribute_modifiers parses the Java slot-group ids |
| GUI and client | Attributes screen in the inventory (AttributesGui) | Missing | Not implemented |
| GUI and client | Attribute tooltips with modifier sources | Missing | Not implemented |
| GUI and client | Potion tooltips | Untested | src/client.rs: effect descriptions on single-custom-effect potions and in the effect screen (duration folded into the name, advanced id); in a Linux test run the potion's description line didn't appear; effect modifier lines are missing because effect templates aren't readable; unit tests |
| GUI and client | Crit particle packet | Missing | Not implemented |
| GUI and client | Config sync packet | Missing | Not implemented |
| Command | /apoth root command | Untested | src/commands.rs registers /apoth (op level 2); not tested in game |
| Command | Bonus modifier command | Differs | /apoth add_bonus_modifier edits the held item as Java; the generated modifier id uses its own random stream; unit tests; not tested in game |
| Config option | Enable Attributes GUI | Missing | Read from config/apotheosis/apothic_attributes.cfg; the GUI it toggles isn't ported |
| Config option | Enable Potion Tooltips | Untested | Read by the client from config/apotheosis/apothic_attributes.cfg; unit-tested parser |
| Config option | Ancient Knowledge Multiplier | Differs | Read and range-checked; can't change effect modifier amounts (data only) |
| Config option | Hidden Attributes | Missing | Read; the GUI and tooltips that hide them aren't ported |
| Config option | Negative Armor Factor | Untested | Read from the config file at server start and on /reload; unit-tested parser; not tested in game |
| Integration | JEI plugin | Missing | Not implemented |
| Integration | Curios slots | Missing | Not implemented (no Curios on Sunrise) |
| Integration | Attribute and /attribute command use of mod attributes | Engine-blocked | /attribute and item attribute modifiers can't name mod attributes (engine bug) ([sunrise#8072](https://github.com/sunrise-org/sunrise/issues/8072)) |
