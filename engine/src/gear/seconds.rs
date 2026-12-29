// A time of the data as `engine::time` counts it. The game acts on one under 20 ms at its next tick: a whole frame. No
// time stays 0.
pub fn units(seconds: f64) -> i32 {
    const TO_A_SECOND: f64 = 6000.0;
    const FLOAT_NOISE: f64 = 1e-4;
    match seconds {
        0.0 => 0,
        ..0.02 => 100,
        _ => (seconds * TO_A_SECOND - FLOAT_NOISE).ceil() as i32,
    }
}
