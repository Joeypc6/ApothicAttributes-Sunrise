# Changelog

## 3.1.0-alpha.1 (2026-12-05)

For Sunrise Dev `814d486`. Parity audit 6% (4 of 72 rows Same; most working features wait for a Windows PC
test run, see PARITY.md).

- The 21 Apothic attributes with their Java ids, defaults and ranges, on every vanilla living entity.
- Apothic's armor and protection formulas, armor and protection pierce and shred, critical strikes, dodge,
  projectile and arrow damage, arrow velocity, draw speed, healing received and experience gained.
- Bleeding, Grievous Wounds, Sundering, Bursting Vitality and Ancient Knowledge.
- The `bonus_attribute_modifiers` and `bonus_stack_attribute_modifiers` item components, the elytra flight modifier
  on gliders and the reach fix for items with attack damage.
- `/apoth add_bonus_modifier`.
- `config/apotheosis/apothic_attributes.cfg` with Java's options, read at server start and on `/reload`.
- Ability cooldowns (`AbilityCooldowns`), scaled by `cooldown_reduction`, saved with the player.
- Effect descriptions in potion tooltips and in the inventory's effect tooltips.
- English names and descriptions for the seven effects, written for this port.
