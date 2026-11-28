//! Blood pressure along the arm: the pressure at the heart plus the weight
//! of the blood column (R18b section 3.3).
//!
//! `p(h) = p_heart + ρ g h`, with `h` the depth below the heart and
//! `ρ = 1050.6 kg/m³` (`trudnowski1974`). That is 0.77 mmHg per centimetre;
//! a hand 50 cm below the heart has 39 mmHg more on its arteries and veins
//! alike. Both the arteries' lumen load ([`super::wall`]) and the veins'
//! transmural pressure (the compressible channel, R18b section 6 step 2)
//! take their pressure from here.

/// One millimetre of mercury, in pascals.
pub const MMHG: f64 = 133.322_387_415;

/// Density of whole blood, kg/m³: 1.0506 g/ml (`trudnowski1974`).
pub const BLOOD_DENSITY: f64 = 1050.6;

/// Standard gravity, m/s².
pub const GRAVITY: f64 = 9.806_65;

/// The pressure gradient of the blood column, Pa per metre of depth.
pub fn gradient() -> f64 {
    BLOOD_DENSITY * GRAVITY
}

/// The pressure (Pa) at `depth` metres below the heart (negative above it)
/// when it is `at_heart` Pa at heart level.
pub fn pressure_at_depth(at_heart: f64, depth: f64) -> f64 {
    at_heart + gradient() * depth
}

#[cfg(test)]
mod tests {
    use super::*;

    /// R18b 3.3: 0.77 mmHg per cm, and +39 mmHg for a hand 50 cm below the
    /// heart.
    #[test]
    fn the_blood_column_adds_0_77_mmhg_per_centimetre() {
        let per_cm = gradient() * 0.01 / MMHG;
        assert!((per_cm - 0.77).abs() < 0.005, "{per_cm}");
        let hand = (pressure_at_depth(0.0, 0.5)) / MMHG;
        assert!((hand - 38.6).abs() < 0.1, "{hand}");
        assert!(pressure_at_depth(10.0 * MMHG, -0.1) < 10.0 * MMHG);
    }
}
