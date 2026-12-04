/// The Java tick adjustment in AttributeEvents.drawSpeed. A full point left
/// after the loop still uses both half-point checks, so it fires twice on even ticks.
pub fn duration_offset(speed: f64, tick: i32) -> i32 {
    let delta = speed - 1.0;
    if delta == 0.0 {
        return 0;
    }
    let sign = if delta < 0.0 { 1 } else { -1 };
    let mut remaining = delta.abs();
    let mut ticks = 0;
    while remaining > 1.0 {
        ticks += 1;
        remaining -= 1.0;
    }
    if remaining > 0.5 {
        ticks += i32::from(tick % 2 == 0);
        remaining -= 0.5;
    }
    let interval = (1.0 / remaining.min(1.0)).floor() as i32;
    ticks += i32::from(tick % interval == 0);
    sign * ticks
}
