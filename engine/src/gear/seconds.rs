pub const FRAMES: f64 = 60.0;

// The game acts on a time at its first tick at or past it, and on one under 20 ms at the next tick. No time stays 0.
pub fn frames(seconds: f64) -> i32 {
    const FLOAT_NOISE: f64 = 1e-6;
    match seconds {
        0.0 => 0,
        ..0.02 => 1,
        _ => (seconds * FRAMES - FLOAT_NOISE).ceil() as i32,
    }
}
