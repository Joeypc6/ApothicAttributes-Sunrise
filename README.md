# Apothic Attributes for Sunrise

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
Vitality and Ancient Knowledge modifiers. `tests/ingame.sh` checks them in a
running game.

Missing Sunrise APIs block life steal, overheal, fire, cold and current-health
damage, Detonation, Flying, trident hit damage, and the vanilla-crit damage
rule. The workspace `MISSING-APIS.md` lists each one. Client UI, config,
commands and item bonus modifiers are still to do.

Run `cargo sunrise-mod build` to create `target/sunrise-mod/apothic_attributes.smod`.
The upstream Java mod requires Placebo 10.0.0 or later. This native
implementation uses Sunrise registry and hook APIs for the behavior present here.

The MIT source baseline is [Shadows-of-Fire/Apothic-Attributes at 44d0a83](https://github.com/Shadows-of-Fire/Apothic-Attributes/tree/44d0a8316fcb7965c26e8ff7eda341830ca63023).
The upstream [asset license](https://github.com/Shadows-of-Fire/Apothic-Attributes/blob/44d0a8316fcb7965c26e8ff7eda341830ca63023/LICENSE_ASSETS)
reserves all rights. This package contains no upstream textures or other media.
