# Apothic Attributes for Sunrise

Work in progress against Apothic Attributes 3.1.0 for Minecraft Java Edition 26.1.2.
The Sunrise package targets 26.3 with the public SDK at
`ba1f24e4ad41246b558230aa665539dc768b1287`, the same pin as Apothic Spawners 2.0.1.

The first native pass registers the 21 Java attributes with their original IDs,
defaults, ranges, sync flags, and display types. It installs their default
values on the vanilla living entity types in the pinned build and applies the
Experience Gained attribute to mob XP drops credited to a player. Draw Speed
adjusts the player use timer for vanilla bows, crossbows, and tridents. The
seven effect definitions currently supply registry IDs, categories, and
particle colors.

Java parity is pending for effect behavior and potion brewing, combat and
healing, block XP, projectile behavior, cooldowns, additional modded living
entity types, configuration, and client UI. The pinned `living_heal` hook
provides an entity ID and a loop context without a live attribute reader.
The custom effect tick API queues damage with a type and amount, while Java
Bleeding supplies its holder's last attacker to the damage source.

Run `cargo sunrise-mod build` to create `target/sunrise-mod/apothic_attributes.smod`.
The upstream Java mod requires Placebo 10.0.0 or later. This native
implementation uses Sunrise registry and hook APIs for the behavior present here.

The MIT source baseline is [Shadows-of-Fire/Apothic-Attributes at 44d0a83](https://github.com/Shadows-of-Fire/Apothic-Attributes/tree/44d0a8316fcb7965c26e8ff7eda341830ca63023).
The upstream [asset license](https://github.com/Shadows-of-Fire/Apothic-Attributes/blob/44d0a8316fcb7965c26e8ff7eda341830ca63023/LICENSE_ASSETS)
reserves all rights. This package contains no upstream textures or other media.
