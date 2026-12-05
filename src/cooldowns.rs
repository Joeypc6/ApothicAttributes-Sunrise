//! `AbilityCooldowns` and `CooldownTracker`: per-entity cooldown timestamps keyed by id, scaled by
//! `cooldown_reduction`, in the `apothic_attributes:cooldowns` attachment (saved, synced, kept on
//! death), pruned when a player logs in. Java exposes this for other mods (Apotheosis affixes); the
//! attachment and its codec are the same, so a dependent port reads the same data.

use std::collections::HashMap;

use mod_api::*;

use crate::att::{Att, java};

pub(crate) const COOLDOWN_REDUCTION: &str = "apothic_attributes:cooldown_reduction";

/// `CooldownTracker.MAX_COOLDOWN_TICKS`: 4 hours.
pub(crate) const MAX_COOLDOWN_TICKS: i64 = 20 * 60 * 60 * 4;

/// `CooldownTracker`: id to the game time it last fired.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CooldownTracker {
    entries: HashMap<String, i64>,
}

impl CooldownTracker {
    /// `isOnCooldown`: fired less than `ticks` ago (inclusive of the last tick).
    pub fn is_on_cooldown(&self, id: &str, ticks: i32, game_time: i64) -> bool {
        self.entries.get(id).is_some_and(|last| last + i64::from(ticks) >= game_time)
    }
    /// `startCooldown`.
    pub fn start(&mut self, id: &str, game_time: i64) {
        self.entries.insert(id.to_owned(), game_time);
    }
    /// `clear`.
    pub fn clear(&mut self, id: &str) {
        self.entries.remove(id);
    }
    /// `getRemaining`: ticks left, 0 when not on cooldown.
    pub fn remaining(&self, id: &str, ticks: i32, game_time: i64) -> i64 {
        self.entries.get(id).map_or(0, |last| (last + i64::from(ticks) - game_time).max(0))
    }
    /// `prune`: drops entries older than [`MAX_COOLDOWN_TICKS`]; whether any went.
    pub fn prune(&mut self, game_time: i64) -> bool {
        let before = self.entries.len();
        self.entries.retain(|_, last| *last + MAX_COOLDOWN_TICKS >= game_time);
        self.entries.len() != before
    }
}

/// `AbilityCooldowns.applyCDR`: `round(base * (1 - cdr))`, at least 1; a base of 0 or less is kept.
pub fn apply_cdr(base: i32, cdr: f64) -> i32 {
    if base <= 0 {
        return base;
    }
    let scaled = f64::from(base) * (1.0 - cdr);
    // Java's `(int) Math.round(double)`: floor(x + 0.5) as a long, then narrowed.
    if scaled < 1.0 { 1 } else { (scaled + 0.5).floor() as i64 as i32 }
}

/// `CooldownTracker.CODEC`: `{entries: {<id>: <long>}}`.
fn encode(t: &CooldownTracker) -> Compound {
    let entries: Compound = t.entries.iter().map(|(k, v)| (java(k), Tag::Long(*v))).collect();
    [(java("entries"), Tag::Compound(entries))].into()
}

fn decode(c: &Compound) -> CooldownTracker {
    let mut t = CooldownTracker::default();
    if let Some(Tag::Compound(entries)) = c.get(&java("entries")) {
        for (k, v) in entries.iter() {
            if let (Ok(id), Tag::Long(time)) = (k.to_string(), v) {
                t.entries.insert(id, *time);
            }
        }
    }
    t
}

pub(crate) static COOLDOWNS: Att<CooldownTracker> = Att::new(|| {
    AttachmentDescriptor::new("apothic_attributes:cooldowns", CooldownTracker::default)
        .serialize(AttachmentCodec { encode: |t, _| Ok(Some(encode(t))), decode: |c, _| Ok(decode(c)) })
        .sync(AttachmentSyncCodec::new(|t, _, _| Ok(Some(encode(t))), |c, _| Ok(decode(c))))
        .copy_on_death()
});

fn game_time(host: &dyn Host, entity: EntityRef) -> i64 {
    entity.level(host).and_then(|l| l.game_time(host)).unwrap_or(0)
}

fn cdr(host: &dyn Host, entity: EntityRef) -> f64 {
    host.living(entity).and_then(|l| l.attribute_value(host, COOLDOWN_REDUCTION)).unwrap_or(0.0)
}

fn tracker(host: &mut dyn Host, entity: EntityRef) -> CooldownTracker {
    COOLDOWNS.get_existing(host, Holder::Entity(entity.id())).unwrap_or_default()
}

/// `AbilityCooldowns.isOnCooldown`.
pub fn is_on_cooldown(host: &mut dyn Host, entity: EntityRef, id: &str, base: i32) -> bool {
    let ticks = apply_cdr(base, cdr(host, entity));
    let now = game_time(host, entity);
    tracker(host, entity).is_on_cooldown(id, ticks, now)
}

/// `AbilityCooldowns.startCooldown`.
pub fn start_cooldown(host: &mut dyn Host, entity: EntityRef, id: &str) {
    let now = game_time(host, entity);
    let mut t = tracker(host, entity);
    t.start(id, now);
    COOLDOWNS.set(host, Holder::Entity(entity.id()), t);
}

/// `AbilityCooldowns.getRemaining`.
pub fn remaining(host: &mut dyn Host, entity: EntityRef, id: &str, base: i32) -> i64 {
    let ticks = apply_cdr(base, cdr(host, entity));
    let now = game_time(host, entity);
    tracker(host, entity).remaining(id, ticks, now)
}

/// `AbilityCooldowns.clear`.
pub fn clear(host: &mut dyn Host, entity: EntityRef, id: &str) {
    let mut t = tracker(host, entity);
    t.clear(id);
    COOLDOWNS.set(host, Holder::Entity(entity.id()), t);
}

/// `ApothicAttributes.pruneCooldowns` (PlayerLoggedInEvent).
pub(crate) fn prune_on_login(host: &mut dyn ServerHost, player: u128) {
    let Some(entity) = host.player(player).map(|p| p.entity()) else { return };
    let now = game_time(host, entity);
    let Some(mut t) = COOLDOWNS.get_existing(host, Holder::Entity(entity.id())) else { return };
    if t.prune(now) {
        COOLDOWNS.set(host, Holder::Entity(entity.id()), t);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cdr_rounds_like_java_and_never_drops_below_one() {
        assert_eq!(apply_cdr(100, 0.0), 100);
        assert_eq!(apply_cdr(100, 0.25), 75);
        assert_eq!(apply_cdr(5, 0.5), 3, "2.5 rounds half up");
        assert_eq!(apply_cdr(3, 0.5), 2, "1.5 rounds half up");
        assert_eq!(apply_cdr(10, 0.99), 1);
        assert_eq!(apply_cdr(10, 2.0), 1, "a negative result is still 1");
        assert_eq!(apply_cdr(0, 0.5), 0);
        assert_eq!(apply_cdr(-4, 0.5), -4);
        assert_eq!(apply_cdr(10, -0.5), 15, "negative reduction lengthens");
    }

    #[test]
    fn tracker_matches_java() {
        let mut t = CooldownTracker::default();
        assert!(!t.is_on_cooldown("a:b", 20, 100));
        assert_eq!(t.remaining("a:b", 20, 100), 0);
        t.start("a:b", 100);
        assert!(t.is_on_cooldown("a:b", 20, 120), "lastApplied + ticks >= gameTime");
        assert!(!t.is_on_cooldown("a:b", 20, 121));
        assert_eq!(t.remaining("a:b", 20, 105), 15);
        assert_eq!(t.remaining("a:b", 20, 200), 0);
        assert!(!t.prune(100 + MAX_COOLDOWN_TICKS));
        assert!(t.prune(101 + MAX_COOLDOWN_TICKS));
        assert_eq!(t, CooldownTracker::default());
        t.start("a:b", 7);
        t.clear("a:b");
        assert_eq!(t, CooldownTracker::default());
    }

    #[test]
    fn codec_round_trips_the_java_layout() {
        let mut t = CooldownTracker::default();
        t.start("apotheosis:affix/x", 1234);
        let c = encode(&t);
        assert!(matches!(c.get(&java("entries")), Some(Tag::Compound(_))));
        assert_eq!(decode(&c), t);
    }
}
