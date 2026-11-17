//! Steps of the tissue elbow's run that grow where nothing changes
//! (round P3, `docs/plans/accurate-arm-baseline/reports/
//! p1-solver-performance.md`, section P3).
//!
//! A step is a whole number of the run's base steps
//! ([`super::ElbowSettings::time_step`]), taken from a ladder of
//! [`StepControl::LADDER`] multiples, each of which divides the next, so that
//! the steps fall on the base grid and on every multiple of the largest
//! rung: a recording's frames, every ten base steps, are kept where they
//! were.
//!
//! **The error measure.** The skeleton is stepped by velocity Verlet
//! ([`biomech::tissue::motion`]), whose local error in position is of order
//! `h³ q⃛`. Over one step the change of the elbow's acceleration estimates
//! `h q⃛`, so the step's error is estimated as
//!
//! `e = h² |q̈(t + h) − q̈(t)| / 6`,
//!
//! in radians, and kept below [`StepControl::tolerance`]. Since `e` grows as
//! `h³`, a step `r` times longer is predicted to err `r³` times more. After
//! each step the next is one rung longer when that prediction is within half
//! the tolerance, one rung shorter when the step just taken erred by more
//! than the tolerance, and the same otherwise. A step that erred is not
//! taken again: the estimate is made after the step, and a step only one
//! rung longer than one that met the tolerance can err by at most the cube
//! of the rungs' ratio times half the tolerance.
//!
//! The measure covers the skeleton's integration only. The controller is
//! sampled once a step and the fibres' rate is a difference over the step,
//! so a longer step also changes those; the curl's own tolerances decide
//! whether the result is still the claim's.

/// How the steps of [`super::TissueElbow::follow`] are chosen; `None` in
/// [`super::ElbowSettings::step_control`] keeps every step at the base
/// step.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StepControl {
    /// Largest estimated local error of the elbow's angle in one step, in
    /// radians.
    pub tolerance: f64,
    /// Longest step, as a rung of [`Self::LADDER`]: 0 for the base step
    /// alone, up to `LADDER.len() − 1`.
    pub longest: usize,
}

impl StepControl {
    /// The multiples of the base step a step may be: each divides the next.
    pub const LADDER: [usize; 4] = [1, 2, 5, 10];

    /// The estimated local error of a step of `step` seconds over which the
    /// elbow's acceleration went from `before` to `after` (rad/s²).
    pub fn error(step: f64, before: f64, after: f64) -> f64 {
        step * step * (after - before).abs() / 6.0
    }

    /// The rung of the next step after one on rung `rung` that erred by
    /// `error`.
    pub fn next_rung(&self, rung: usize, error: f64) -> usize {
        let longest = self.longest.min(Self::LADDER.len() - 1);
        if !error.is_finite() || error > self.tolerance {
            return rung.saturating_sub(1);
        }
        if rung < longest {
            let ratio = Self::LADDER[rung + 1] as f64 / Self::LADDER[rung] as f64;
            if error * ratio.powi(3) <= 0.5 * self.tolerance {
                return rung + 1;
            }
        }
        rung.min(longest)
    }

    /// The longest rung, at most `rung`, whose step starts at base step
    /// `at` (it falls on the grid of that rung) and ends by base step `end`.
    pub fn fitting_rung(rung: usize, at: usize, end: usize) -> usize {
        (0..=rung.min(Self::LADDER.len() - 1))
            .rev()
            .find(|&r| at.is_multiple_of(Self::LADDER[r]) && at + Self::LADDER[r] <= end)
            .unwrap_or(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_step_grows_one_rung_when_well_within_the_tolerance_and_shrinks_when_beyond_it() {
        let control = StepControl {
            tolerance: 1e-5,
            longest: 3,
        };
        // From one base step to two: 8 times the error must stay within half.
        assert_eq!(control.next_rung(0, 0.6e-6), 1);
        assert_eq!(control.next_rung(0, 0.7e-6), 0);
        // Beyond the tolerance, one rung down; never below the base step.
        assert_eq!(control.next_rung(2, 2e-5), 1);
        assert_eq!(control.next_rung(0, 2e-5), 0);
        // Never beyond the longest rung allowed.
        let short = StepControl {
            longest: 1,
            ..control
        };
        assert_eq!(short.next_rung(1, 0.0), 1);
    }

    #[test]
    fn a_step_falls_on_its_own_grid_and_ends_by_the_end() {
        // Five base steps fit at 10 and at 15; at 12 only one or two do.
        assert_eq!(StepControl::fitting_rung(3, 10, 340), 3);
        assert_eq!(StepControl::fitting_rung(3, 15, 340), 2);
        assert_eq!(StepControl::fitting_rung(3, 12, 340), 1);
        assert_eq!(StepControl::fitting_rung(3, 13, 340), 0);
        // Near the end the step is cut to what is left.
        assert_eq!(StepControl::fitting_rung(3, 336, 340), 1);
    }
}
