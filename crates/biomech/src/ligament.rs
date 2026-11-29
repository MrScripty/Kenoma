//! Ligaments as passive, tension-only bands between bones.
//!
//! A ligament is slack until it is stretched past its zero-load length, then
//! stiffens gradually through a "toe" region as its crimped collagen fibres
//! straighten, and finally responds linearly. With strain
//! `ε = (l − l₀)/l₀`, stiffness parameter `k` (force per unit strain) and
//! toe parameter `ε_l`, the force is
//!
//! ```text
//! f = 0                    for ε < 0
//! f = k ε² / (4 ε_l)       for 0 ≤ ε ≤ 2 ε_l
//! f = k (ε − ε_l)          for ε > 2 ε_l
//! ```
//!
//! This is the law of Wismans et al. (1980) and Blankevoort et al. (1991) as
//! used for the elbow by Rahman et al. (2018), with `ε_l = 0.03`; see
//! `reference/joints/models.csv`.

/// Force law of one ligament bundle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LigamentLaw {
    /// Length at which the bundle starts to carry load, in metres.
    pub zero_load_length: f64,
    /// Force per unit strain in the linear region, in newtons. A stiffness
    /// quoted in N/m is converted by multiplying by the zero-load length.
    pub stiffness: f64,
    /// Toe parameter `ε_l`: the linear region begins at twice this strain.
    pub toe_strain: f64,
}

/// Force, stiffness and stored energy of a ligament at one length.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LigamentState {
    /// Strain relative to the zero-load length.
    pub strain: f64,
    /// Tension, in newtons.
    pub force: f64,
    /// Change of tension per metre of length, in N/m.
    pub stiffness: f64,
    /// Elastic energy stored, in joules.
    pub energy: f64,
}

impl LigamentLaw {
    /// A law from a stiffness in newtons per metre of elongation.
    pub fn from_linear_stiffness(
        zero_load_length: f64,
        newtons_per_metre: f64,
        toe_strain: f64,
    ) -> Self {
        Self {
            zero_load_length,
            stiffness: newtons_per_metre * zero_load_length,
            toe_strain,
        }
    }

    /// The bundle's state at length `length` (metres).
    pub fn state(&self, length: f64) -> LigamentState {
        let (k, toe, l0) = (self.stiffness, self.toe_strain, self.zero_load_length);
        let strain = (length - l0) / l0;
        let (force, slope, energy_per_length) = if strain <= 0.0 {
            (0.0, 0.0, 0.0)
        } else if strain <= 2.0 * toe {
            (
                k * strain * strain / (4.0 * toe),
                k * strain / (2.0 * toe),
                k * strain.powi(3) / (12.0 * toe),
            )
        } else {
            (
                k * (strain - toe),
                k,
                k * (2.0 / 3.0 * toe * toe + 0.5 * ((strain - toe).powi(2) - toe * toe)),
            )
        };
        LigamentState {
            strain,
            force,
            stiffness: slope / l0,
            energy: energy_per_length * l0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn law() -> LigamentLaw {
        // 36.15 N/mm on a 20 mm bundle (order of the anterior medial collateral bundle).
        LigamentLaw::from_linear_stiffness(0.02, 36_150.0, 0.03)
    }

    #[test]
    fn slack_below_zero_load_length_and_linear_beyond_the_toe() {
        let law = law();
        assert_eq!(law.state(0.019).force, 0.0);
        // In the linear region one extra millimetre adds 36.15 N.
        let (a, b) = (law.state(0.0215), law.state(0.0225));
        assert!((b.force - a.force - 36.15).abs() < 1e-9);
        assert!((a.stiffness - 36_150.0).abs() < 1e-6);
    }

    #[test]
    fn force_and_stiffness_are_continuous_where_the_toe_meets_the_line() {
        let law = law();
        let join = 0.02 * (1.0 + 2.0 * 0.03);
        let (below, above) = (law.state(join - 1e-9), law.state(join + 1e-9));
        assert!((below.force - above.force).abs() < 1e-4);
        assert!((below.stiffness - above.stiffness).abs() < 1e-1);
        // Two nanometres apart at about 43 N: the energies differ by ~1e-7 J.
        assert!((below.energy - above.energy).abs() < 1e-6);
    }

    #[test]
    fn force_is_the_derivative_of_energy_and_stiffness_of_force() {
        let law = law();
        let h = 1e-8;
        for length in [0.0203, 0.0209, 0.0214, 0.023] {
            let force = (law.state(length + h).energy - law.state(length - h).energy) / (2.0 * h);
            let stiffness = (law.state(length + h).force - law.state(length - h).force) / (2.0 * h);
            let state = law.state(length);
            assert!(
                (force - state.force).abs() < 1e-5 * state.force.max(1.0),
                "at {length}"
            );
            assert!(
                (stiffness - state.stiffness).abs() < 1e-4 * state.stiffness.max(1.0),
                "at {length}"
            );
        }
    }
}
