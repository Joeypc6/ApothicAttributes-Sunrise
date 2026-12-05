#!/bin/bash
# In-game test of Apothic Attributes on Sunrise Dev 814d486, through a running game's control socket.
# Usage: SUNRISE_CONTROL=<control socket> CTL=<sunrise-ctl or ctl.py> bash tests/ingame.sh
# Each case damages its own NoAI husk (husks don't burn) and compares the health left with the
# Java 3.1.0 result (f32), which differs from vanilla's in every case below.
export MSYS_NO_PATHCONV=1
[ -n "$SUNRISE_CONTROL" ] || { echo "set SUNRISE_CONTROL to the game's control file" >&2; exit 2; }
CTL=${CTL:-sunrise-ctl}
c() { "$CTL" "$@"; }
cmd() { c command "$*" >/dev/null; }
# A command's integer result (`data get`/`attribute get` with a scale), as the control socket returns it.
result() { c command "$*" | python3 -c "import json,sys; d=json.load(sys.stdin); d=d.get('result',d) if isinstance(d,dict) else d; print(d if isinstance(d,(int,float)) else d.get('result','nan') if isinstance(d,dict) else 'nan')"; }
num() { python3 -c "import re,sys; m=re.findall(r'-?\d+(?:\.\d+)?(?:E-?\d+)?', sys.argv[1]); print(m[-1] if m else 'nan')" "$1"; }
pass=0; fail=0
near() { if python3 -c "import sys; sys.exit(0 if abs(float('$2')-float('$3'))<=${4:-0.0002} else 1)" 2>/dev/null; then
  pass=$((pass+1)); echo "PASS $1 ($2)"; else fail=$((fail+1)); echo "FAIL $1: got $2, want $3"; fi; }
X=${X:-300}; Y=${Y:-100}; Z=${Z:-300}
# husk TAG ARMOR TOUGHNESS: a NoAI husk with 100 health at its own spot.
n=0
husk() { n=$((n+4)); cmd "summon husk $((X+n)) $((Y+1)) $Z {NoAI:1b,PersistenceRequired:1b,Silent:1b,Tags:[\"$1\"],Health:100f,attributes:[{id:\"minecraft:max_health\",base:100},{id:\"minecraft:armor\",base:$2},{id:\"minecraft:armor_toughness\",base:$3}]}"; c wait 2 >/dev/null; }
# Health and attribute values to 1e-4 (the scaled result is floored, so compare within 1e-4).
# hit TAG ATTRS...: one 10-damage melee attack by a zombie (attack_damage 10, AI on) carrying the given
# Apothic attributes (crit_chance 0 unless given) on the NoAI villager TAG. The /damage command lends no
# attacker to the hit, and /attribute or item modifiers can't name mod attributes on Dev 814d486, so a
# real mob attack with summon data is the only route. The zombie is removed as soon as the first hit lands.
hit() { local tag=$1; shift; local list="" a cc=0 i
  for a in "$@"; do [ "${a%%=*}" = crit_chance ] && cc=${a#*=} || list="$list{id:\"apothic_attributes:${a%%=*}\",base:${a#*=}},"; done
  list="$list{id:\"apothic_attributes:crit_chance\",base:$cc},{id:\"minecraft:attack_damage\",base:10}"
  cmd "summon zombie $((X+n)) $((Y+1)) $((Z+2)) {Silent:1b,PersistenceRequired:1b,Tags:[\"atk\"],attributes:[$list]}"
  for i in $(seq 60); do c wait 2 >/dev/null; python3 -c "import sys; sys.exit(0 if float('$(hp $tag)')<100 else 1)" 2>/dev/null && break; done
  cmd "kill @e[tag=atk]"; c wait 2 >/dev/null; }
# villager TAG ARMOR TOUGHNESS: a NoAI villager with 100 health (zombies attack villagers).
villager() { n=$((n+4)); cmd "summon villager $((X+n)) $((Y+1)) $Z {NoAI:1b,Silent:1b,Tags:[\"$1\"],Health:100f,attributes:[{id:\"minecraft:max_health\",base:100},{id:\"minecraft:armor\",base:$2},{id:\"minecraft:armor_toughness\",base:$3}]}"; c wait 2 >/dev/null; }
hp() { python3 -c "print(int('$(result "data get entity @e[tag=$1,limit=1] Health 10000")')/10000)" 2>/dev/null || echo nan; }
attr() { python3 -c "print(int('$(result "attribute $1 $2 get 10000")')/10000)" 2>/dev/null || echo nan; }

echo "== setup"
c wait-ready >/dev/null
for k in "time set midnight" "gamerule advance_time false" "weather clear" "difficulty easy" "gamemode creative"; do cmd "$k"; done
cmd "forceload add $((X-8)) $((Z-8)) $((X+40)) $((Z+8))"
cmd "fill $((X-2)) $Y $((Z-2)) $((X+40)) $Y $((Z+2)) minecraft:stone"
cmd "tp @s $X $((Y+1)) $((Z-4))"
c wait 20 >/dev/null

echo "== armor formula (ALCombatRules.getDamageAfterArmor): 10 on armor 20 / toughness 8"
husk a1 20 8; cmd "damage @e[tag=a1,limit=1] 10 minecraft:mob_attack"; c wait 2 >/dev/null
near "AL armor: 10*10/30 taken (vanilla takes 3.0)" "$(hp a1)" 96.666664

echo "== the same hit with a zombie attacker (control for the attacker cases)"
villager a0 20 8; hit a0
near "AL armor with an attacker: 10*10/30" "$(hp a0)" 96.666664

echo "== armor pierce 10 (bypass 0.16 from toughness 8)"
villager a2 20 8; hit a2 armor_pierce=10
near "pierce: armor 11.6, 4.6296 taken" "$(hp a2)" 95.37037

echo "== armor shred 0.5 (bypass 0.16)"
villager a3 20 8; hit a3 armor_shred=0.5
near "shred: armor 11.6, 4.6296 taken" "$(hp a3)" 95.37037

echo "== negative armor (pierce past 0): amount + 0.015 * -armor * amount"
villager a4 4 0; hit a4 armor_pierce=20
near "armor -16: 12.4 taken" "$(hp a4)" 87.6

echo "== bypasses_armor keeps vanilla (no AL armor)"
husk a5 20 8; cmd "damage @e[tag=a5,limit=1] 10 minecraft:magic"; c wait 2 >/dev/null
near "magic ignores armor: 10 taken" "$(hp a5)" 90

echo "== Sundering II without Resistance: +40% after armor"
husk s1 0 0; cmd "effect give @e[tag=s1,limit=1] apothic_attributes:sundering infinite 1"; c wait 2 >/dev/null
cmd "damage @e[tag=s1,limit=1] 10 minecraft:mob_attack"; c wait 2 >/dev/null
near "sundering II: 14 taken" "$(hp s1)" 86

echo "== Sundering I with Resistance I: 10*20/25 + 10*0.2"
husk s2 0 0; cmd "effect give @e[tag=s2,limit=1] apothic_attributes:sundering infinite 0"
cmd "effect give @e[tag=s2,limit=1] minecraft:resistance infinite 0"; c wait 2 >/dev/null
cmd "damage @e[tag=s2,limit=1] 10 minecraft:mob_attack"; c wait 2 >/dev/null
near "sundering+resistance: 10 taken (vanilla 8)" "$(hp s2)" 90

echo "== critical strike: crit_chance 1, crit_damage 2"
villager c1 0 0; hit c1 crit_chance=1 crit_damage=2
near "one crit doubles 10 to 20" "$(hp c1)" 80

echo "== effects as attribute modifiers, through real heals (instant health I heals 4)"
pig() { cmd "summon pig $((X+30)) $((Y+1)) $((Z+$2)) {NoAI:1b,Tags:[\"$1\"],Health:2f,attributes:[{id:\"minecraft:max_health\",base:100}]}"; c wait 2 >/dev/null; }
pig g1 3; cmd "effect give @e[tag=g1,limit=1] apothic_attributes:grievous infinite 0"; c wait 2 >/dev/null
cmd "effect give @e[tag=g1,limit=1] minecraft:instant_health 1 0"; c wait 3 >/dev/null
near "Grievous Wounds I: 4 x 0.6" "$(hp g1)" 4.4
pig v2 6; cmd "effect give @e[tag=v2,limit=1] apothic_attributes:vitality infinite 1"; c wait 2 >/dev/null
cmd "effect give @e[tag=v2,limit=1] minecraft:instant_health 1 0"; c wait 3 >/dev/null
near "Bursting Vitality II: 4 x 1.4" "$(hp v2)" 7.6

echo "== healing received (Vitality V doubles a heal)"
cmd "summon pig $((X+30)) $((Y+1)) $Z {NoAI:1b,Tags:[\"h1\"],Health:2f,attributes:[{id:\"minecraft:max_health\",base:100}]}"; c wait 2 >/dev/null
cmd "effect give @e[tag=h1,limit=1] apothic_attributes:vitality infinite 4"; c wait 2 >/dev/null
cmd "effect give @e[tag=h1,limit=1] minecraft:instant_health 1 0"; c wait 3 >/dev/null
near "instant health 4 x 2.0: 2 + 8" "$(hp h1)" 10

echo "== Bleeding II: 2 damage every 40 ticks (100 ticks: at 80 and 40)"
husk b1 20 8; cmd "effect give @e[tag=b1,limit=1] apothic_attributes:bleeding 5 1"; c wait 120 >/dev/null
near "bleeding: two hits of 2, armor bypassed" "$(hp b1)" 96

cmd "kill @e[type=!player]"
echo "== result: $pass passed, $fail failed"
