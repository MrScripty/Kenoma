//! Cortical bone as a material, and the strains it is measured to reach.
//!
//! Values from `morgan-bone-2018` Table 1 (full text), human femoral
//! cortical bone, as R18f section 1.1 assembles them. No equivalent tests
//! of humeral, radial or ulnar cortex were found, so these femoral values are
//! the best-informed composite (R18f, judgement).

/// Elastic constants and yield strains of cortical bone. Strains are
/// dimensionless (0.0067 is 0.67 %).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CorticalBone {
    /// Young's modulus along the shaft, pascals.
    pub longitudinal: f64,
    /// Young's modulus across the shaft, pascals. Beam theory does not use
    /// it; it is kept for the elastic bone of a later round.
    pub transverse: f64,
    /// Shear modulus, pascals: torsion and shear force.
    pub shear: f64,
    /// Tensile yield strain along the shaft (0.2 % offset).
    pub tensile_yield: f64,
    /// Compressive yield strain along the shaft.
    pub compressive_yield: f64,
    /// Shear yield strain.
    pub shear_yield: f64,
}

impl CorticalBone {
    /// The central values: E 17.9 GPa along the shaft (Reilly & Burstein
    /// 1975, 17.9 ± 3.9 GPa), 10.1 GPa across it, G 3.3 GPa (the lower of
    /// the two printed, 3.3 and 6.07 GPa); yield at 0.67 % in tension and
    /// 0.98 % in compression, 0.87 % in shear.
    pub const fn central() -> Self {
        Self {
            longitudinal: 17.9e9,
            transverse: 10.1e9,
            shear: 3.3e9,
            tensile_yield: 0.0067,
            compressive_yield: 0.0098,
            shear_yield: 0.0087,
        }
    }

    /// The soft end of R18f's composite range: E 14 GPa along the shaft,
    /// 5.6 GPa across it, G 3.3 GPa.
    pub const fn soft() -> Self {
        Self {
            longitudinal: 14.0e9,
            transverse: 5.6e9,
            ..Self::central()
        }
    }

    /// The stiff end: E 22 GPa along the shaft, 12 GPa across it, G 6.07 GPa.
    pub const fn stiff() -> Self {
        Self {
            longitudinal: 22.0e9,
            transverse: 12.0e9,
            shear: 6.07e9,
            ..Self::central()
        }
    }
}

/// The highest strain measured in a living human bone in vigorous activity:
/// about 2000 microstrain at the tibial midshaft in zigzag running
/// (`burr1996`, abstract), and 1345–3146 microstrain compressive at the
/// distal radius in push-ups and falls (`foldhazy2005`, abstract). A strain
/// above it in an ordinary task means the estimate, not the bone, is wrong.
pub const IN_VIVO_CEILING: f64 = 2000e-6;
