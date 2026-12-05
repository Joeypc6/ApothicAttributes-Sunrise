# Apothic Attributes for Sunrise

![Apothic Attributes icon](icon.png)

Work in progress against Apothic Attributes 3.1.0 for Minecraft Java Edition 26.1.2.
The Sunrise package targets 26.3 with the public SDK at
`814d486a73389a36d02a4e5b1e04e43edd13a439` (Dev 2026-12-02).

The port registers the 21 Java attributes with their original IDs, defaults,
ranges, sync flags, and display types, and installs them on the vanilla living
entity types. Working mechanics: Apothic's armor and protection formulas with
armor and protection pierce and shred (bit-exact with Java's float math),
Sundering, critical strikes, projectile damage, arrow damage and velocity
(tridents included), dodge, healing received, experience gained (mob kills and
block breaking), draw speed, Bleeding, and the Grievous Wounds, Bursting
Vitality and Ancient Knowledge modifiers. It also has the
`bonus_attribute_modifiers` and `bonus_stack_attribute_modifiers` item
components, `/apoth add_bonus_modifier`, Java's config file
(`config/apotheosis/apothic_attributes.cfg`, reloaded with `/reload`), ability
cooldowns scaled by `cooldown_reduction`, and effect descriptions in potion and
effect tooltips. `tests/ingame.sh` checks the mechanics in a running game.

Missing Sunrise APIs block life steal, overheal, fire, cold and current-health
damage, Detonation, Flying, trident hit damage, and the vanilla-crit damage
rule. Still to do: the attributes screen, attribute tooltips, the 35 potions
(Sunrise mods can't add potion types yet), and the JEI plugin.

**Parity: 6%** (4 of 72 features the same as Java). Most working features wait
for a Windows PC test run; see [PARITY.md](PARITY.md) for each row and the known
issues, and [CHANGELOG.md](CHANGELOG.md).

![A Sundering II potion tooltip in the inventory](docs/images/potion.png)

A Sundering potion. The effect names come from the port's own language file;
the effect description line Java adds under the name doesn't show in game yet.

Run `cargo sunrise-mod build` to create `target/sunrise-mod/apothic_attributes.smod`.
The upstream Java mod requires Placebo 10.0.0 or later. This native
implementation uses Sunrise registry and hook APIs for the behavior present here.

The MIT source baseline is [Shadows-of-Fire/Apothic-Attributes at 44d0a83](https://github.com/Shadows-of-Fire/Apothic-Attributes/tree/44d0a8316fcb7965c26e8ff7eda341830ca63023).
The upstream [asset license](https://github.com/Shadows-of-Fire/Apothic-Attributes/blob/44d0a8316fcb7965c26e8ff7eda341830ca63023/LICENSE_ASSETS)
reserves all rights. This package contains no upstream textures or other media.
