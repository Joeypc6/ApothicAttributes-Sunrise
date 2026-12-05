//! Java's `AttributeEvents.blockBreak` (HIGH, `BlockDropsEvent`): a living breaker's
//! `experience_gained` scales the block's dropped experience, `(int) (xp * mult)`.
//!
//! `block_drops` gets a read-only level host with no attribute reads, so the multiplier is
//! read one step earlier in the same break: `break_block` runs for the acting player just
//! before the drops are prepared (`generated/mod_api_generated.rs:2480-2520`), and the value
//! is handed over for that position and player. Mob breakers (a wither breaking ores) keep
//! the default multiplier of 1, which is Java's result unless something modified that mob's
//! `experience_gained` (no public read at `block_drops`; see MISSING-APIS).

use mod_api::*;
use std::sync::Mutex;

const EXPERIENCE_GAINED: &str = "apothic_attributes:experience_gained";

/// The acting player's break: position, UUID and `experience_gained`.
static PENDING: Mutex<Option<([i32; 3], u128, f64)>> = Mutex::new(None);

/// Java's `(int) (double)`: NaN to 0, saturating at the int range.
pub(crate) fn scaled(xp: u32, mult: f64) -> u32 {
    let java = (f64::from(xp) * mult) as i32;
    java.max(0) as u32
}

pub(crate) fn break_block(host: &mut dyn ServerHost, event: &mut BreakBlockEvent<'_>) -> Flow {
    let Some(player) = host.players().acting_player() else {
        return Flow::Continue;
    };
    let entity = player.entity();
    let mult = host
        .living(entity)
        .and_then(|living| living.attribute_value(host, EXPERIENCE_GAINED));
    let uuid = entity.uuid(host);
    if let (Some(mult), Some(uuid)) = (mult, uuid) {
        if let Ok(mut pending) = PENDING.lock() {
            *pending = Some((event.pos, uuid, mult));
        }
    }
    Flow::Continue
}

pub(crate) fn block_drops(event: &mut BlockDropsEvent<'_>) -> Flow {
    let pos = [event.pos.x, event.pos.y, event.pos.z];
    let taken = PENDING.lock().ok().and_then(|mut pending| pending.take());
    if let (Some((at, uuid, mult)), Some(breaker)) = (taken, event.breaker) {
        if at == pos && uuid == breaker {
            event.experience = scaled(event.experience, mult);
        }
    }
    Flow::Continue
}

#[cfg(test)]
mod tests {
    use super::scaled;

    #[test]
    fn java_int_cast() {
        assert_eq!(scaled(7, 1.0), 7);
        assert_eq!(scaled(7, 1.5), 10);
        assert_eq!(scaled(3, 5.0), 15);
        assert_eq!(scaled(7, 0.0), 0);
        assert_eq!(scaled(7, f64::NAN), 0);
    }
}
