#[path = "../src/draw_speed.rs"]
mod draw_speed;

#[test]
fn matches_java_use_tick_quantization() {
    use draw_speed::duration_offset;

    assert_eq!(duration_offset(1.0, 10), 0);
    assert_eq!(duration_offset(0.0, 10), 2);
    assert_eq!(duration_offset(0.0, 11), 0);
    assert_eq!(duration_offset(1.5, 10), -1);
    assert_eq!(duration_offset(1.5, 11), 0);
    assert_eq!(duration_offset(1.75, 12), -2);
    assert_eq!(duration_offset(1.75, 14), -1);
    assert_eq!(duration_offset(4.0, 12), -4);
    assert_eq!(duration_offset(4.0, 13), -2);
}
