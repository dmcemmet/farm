//! Keeping step with the display.
use crate::STEP;

/// Pictures a second to aim for on a display of `hz`: all of them, or an even share on the very quick ones.
pub fn rate(hz: f32) -> f32 {
    if hz < 24.0 {
        return 60.0;
    }
    hz / (hz / 125.0).ceil()
}

/// The time a picture stands for. The clock is read at a slightly different moment in each one, but the display is
/// regular, so close to a whole number of its turns is taken to be exactly that. Otherwise some pictures would hold
/// no step of the world and others two, and things would jerk along at a full frame rate.
pub fn even(raw: f32, hz: f32) -> f32 {
    let turn = if hz < 24.0 || (hz - 60.0).abs() < 0.7 { STEP } else { 1.0 / hz };
    let k = (raw / turn).round();
    if (1.0..=4.0).contains(&k) && (raw - k * turn).abs() < turn * 0.3 {
        k * turn
    } else {
        raw
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn follows_the_display() {
        assert_eq!(rate(0.0), 60.0);
        assert_eq!(rate(60.0), 60.0);
        assert_eq!(rate(90.0), 90.0);
        assert_eq!(rate(144.0), 72.0);
        assert_eq!(rate(240.0), 120.0);
    }
    #[test]
    fn a_shaky_clock_gives_one_step_to_a_picture() {
        let (mut acc, mut worst) = (0.0f32, 0);
        for i in 0..600 {
            acc += even(1.0 / 59.94 + ((i * 7919) % 13) as f32 * 0.0004 - 0.0024, 59.94);
            let mut n = 0;
            while acc >= STEP - 1e-4 {
                acc -= STEP;
                n += 1
            }
            worst = worst.max((n - 1i32).abs());
        }
        assert_eq!(worst, 0);
        // a real delay is still a delay
        assert_eq!(even(0.13, 60.0), 0.13);
        assert!((even(0.0329, 60.0) - 2.0 * STEP).abs() < 1e-6);
    }
}
