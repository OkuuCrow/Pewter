// The arithmetic behind sliders and steppers, kept apart from the widget so it
// can be tested. range.rs calls this.

/// The limits of a slider or stepper, and how far one step goes.
#[derive(Debug, Clone, Copy)]
pub struct Limits {
    pub min: f32,
    pub max: f32,
    pub step: f32,
}

impl Limits {
    /// The closest allowed value: inside the limits and on a step.
    pub fn snap(self, value: f32) -> f32 {
        if self.step <= 0.0 {
            return value.clamp(self.min, self.max.max(self.min));
        }
        let steps = ((value - self.min) / self.step).round();
        let snapped = self.min + steps * self.step;
        snapped.clamp(self.min, self.max.max(self.min))
    }

    /// Where `value` sits, from 0.0 at the minimum to 1.0 at the maximum.
    pub fn fraction(self, value: f32) -> f32 {
        let span = self.max - self.min;
        if span <= 0.0 {
            return 0.0;
        }
        ((value - self.min) / span).clamp(0.0, 1.0)
    }

    /// The value under the mouse, for a track starting at `left`.
    pub fn value_at(self, x: f32, left: f32, width: f32) -> f32 {
        let fraction = ((x - left) / width.max(1.0)).clamp(0.0, 1.0);
        self.snap(self.min + fraction * (self.max - self.min))
    }

    /// How many steps fit between the limits.
    pub fn step_count(self) -> u32 {
        if self.step <= 0.0 {
            return 0;
        }
        ((self.max - self.min) / self.step).round().max(0.0) as u32
    }
}

#[cfg(test)]
mod tests {
    use super::Limits;

    const TENS: Limits = Limits {
        min: 0.0,
        max: 100.0,
        step: 10.0,
    };

    #[test]
    fn values_land_on_steps_and_stay_inside() {
        assert_eq!(TENS.snap(34.0), 30.0);
        assert_eq!(TENS.snap(36.0), 40.0);
        assert_eq!(TENS.snap(-20.0), 0.0);
        assert_eq!(TENS.snap(120.0), 100.0);
    }

    #[test]
    fn the_mouse_position_picks_a_value() {
        assert_eq!(TENS.value_at(10.0, 10.0, 200.0), 0.0);
        assert_eq!(TENS.value_at(110.0, 10.0, 200.0), 50.0);
        assert_eq!(TENS.value_at(999.0, 10.0, 200.0), 100.0);
    }

    #[test]
    fn empty_limits_do_not_divide_by_zero() {
        let flat = Limits {
            min: 5.0,
            max: 5.0,
            step: 0.0,
        };
        assert_eq!(flat.fraction(5.0), 0.0);
        assert_eq!(flat.snap(9.0), 5.0);
        assert_eq!(flat.step_count(), 0);
    }
}
