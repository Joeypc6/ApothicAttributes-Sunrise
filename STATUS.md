# Status (2026-12-05)

Current version: 3.1.0-alpha.1.

Done: attributes and their mechanics, the effects, both bonus item components, the elytra modifier,
`/apoth add_bonus_modifier`, the config file, ability cooldowns, potion and effect tooltips. Unit tests pass; the
package builds and `check` passes on Sunrise Dev 814d486.

Next: a Windows PC test run (tests/ingame.sh rows and the new features), then the attributes screen and attribute
tooltips, the hidden-attributes list, and the JEI plugin.

Open gaps in Sunrise (see PARITY.md): damage hooks can't write the attacker or victim (#8064), crit hook has no
attacker (#8065), arrow piercing list (#8066), effect ticks (#8067), trident damage (#8068), protection cap (#8069),
/attribute and mod attributes (#8072), creative flight (#1197). Not filed yet: mods can't add potion types; effect
modifier amounts are linear (Ancient Knowledge above level I); no glide hook for elytra_flight;
item_attribute_modifier can't read default components; effect attribute templates aren't readable (tooltip lines).
