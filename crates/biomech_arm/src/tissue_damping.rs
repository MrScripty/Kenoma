//! The muscle bodies' own damping and the tissue's energy ledger (round
//! P9), both off unless named: `damping=voigt` or `damping=voigt:η` and
//! `ledger` in a list such as the measurements' `TISSUE_PATH`.
//!
//! **The damping** is the Kelvin–Voigt law on the shape-changing part of
//! the deformation, in the rate of Green strain
//! ([`biomech::tissue::viscosity`]; r13b, `docs/plans/accurate-arm-baseline/
//! reports/r13b-tissue-damping-energy.md`, sections 3.1, 4.1 and 5). Its
//! viscosity per region:
//!
//! - **Muscle**: η, by default [`MUSCLE_VISCOSITY`] = 20 Pa·s (round P14;
//!   R14c, `docs/plans/accurate-arm-baseline/reports/
//!   r14c-rate-dependent-tissue.md` sections 4 and 6.2). R14c's composite
//!   loss tangent at 13–15 Hz is 0.32 (range 16–30 Pa·s): the arm's own
//!   Myoton biceps (Mooney, Warner and Stokes 2013, `mooney2013` proposed;
//!   14.8 Hz, decrement 1.06) less wave radiation into the tissue gives
//!   tan δ 0.30 (η 16–21 Pa·s), and the composite power law α = 0.20 gives
//!   20 Pa·s; thigh MR elastography gives 24–29 (`klatt2009ismrm`
//!   proposed). With μ = 5.23 kPa (`eby2015`) that is ζ = 0.16 at 13.4 Hz
//!   (`pain2002`). R14c shows that the Myoton probe's mass does not bias
//!   the decrement, which is why round P9 had set the arm value aside and
//!   used 25 Pa·s (ζ 0.20, the middle of r13b's 21–31).
//!   `damping=tendon` damps the tendon regions only (below), for use with
//!   the muscle's Prony matrix ([`crate::tissue_viscoelastic`]).
//! - **Tendon** (origin, insertion and internal): its measured loss tangent,
//!   [`TENDON_LOSS_TANGENT`] = 0.045 (sheep plantaris tendon to 11 Hz,
//!   Ker 1981, `ker1981`; r13b 3.1(b)), on its own ground
//!   substance's shear modulus at the same 13.4 Hz:
//!   η = tan δ · μ_tendon / ω. The law damps the matrix's shape change;
//!   the tendon's fibres, far stiffer, are left elastic (r13b section 5).
//! - **Fat** has no body in the arm yet; when it has, its loss tangent is
//!   [`FAT_LOSS_TANGENT`] (`geerligs2010`, 0.34–0.38), used the same way.

use biomech::tissue::coupled::CoupledError;
use biomech::tissue::regions::Region;
use biomech::tissue::viscosity::{viscosity_for_loss_tangent, DampingOptions};

use crate::tissue_arm::TissueArm;
use crate::tissue_viscoelastic::{give_viscoelasticity, Viscoelasticity};

/// Shear viscosity of relaxed muscle, Pa·s (R14c section 6.2, stage 1;
/// see the module description).
pub const MUSCLE_VISCOSITY: f64 = 20.0;

/// The frequency the viscosities are tuned at, Hz: the forearm's soft
/// tissue wobble (`pain2002`, 13.4 ± 2.2 Hz).
pub const TUNING_FREQUENCY: f64 = 13.4;

/// Loss tangent of tendon in the band (Ker 1981, 7 % of the energy lost per
/// cycle to 11 Hz; r13b 3.1(b)).
pub const TENDON_LOSS_TANGENT: f64 = 0.045;

/// Loss tangent of subcutaneous fat (`geerligs2010`: phase angle about 21°,
/// relaxation exponent 0.21; r13b 3.1(d)), for fat bodies once built.
pub const FAT_LOSS_TANGENT: f64 = 0.36;

/// The tissue's damping and the energy ledger, as named.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TissueDamping {
    /// The muscle's Kelvin–Voigt viscosity, Pa·s; `None`: undamped. With
    /// `damping=tendon`, zero: the tendon regions alone are damped.
    pub voigt: Option<f64>,
    /// The rate-dependent stiffness of round P14 (`matrix=prony`,
    /// `matrix-anisotropic[:r]`, `tendon=prony`, `tendon-slow`).
    pub viscoelastic: Viscoelasticity,
    /// Keep the energy ledger.
    pub ledger: bool,
    /// How the viscous term is stepped: `voigt-rate=backward`,
    /// `voigt-geometric=off` (round P9's diagnosis; off by default).
    pub options: DampingOptions,
}

impl TissueDamping {
    /// The options named in a list such as the measurements' `TISSUE_PATH`:
    /// `damping=voigt` ([`MUSCLE_VISCOSITY`]) or `damping=voigt:η` (η in
    /// Pa·s), and `ledger`. Returns them and the items that are neither.
    pub fn from_items<'a>(
        items: impl IntoIterator<Item = &'a str>,
    ) -> Result<(Self, Vec<&'a str>), String> {
        let mut options = Self::default();
        let mut others = Vec::new();
        for item in items {
            if options.viscoelastic.read(item)? {
                continue;
            }
            match item.split_once('=') {
                None if item == "ledger" => options.ledger = true,
                Some(("voigt-rate", "backward")) => options.options.backward_rate = true,
                Some(("voigt-geometric", "off")) => options.options.geometric_stiffness = false,
                Some(("damping", law)) => {
                    let viscosity = match law.split_once(':') {
                        None if law == "voigt" => MUSCLE_VISCOSITY,
                        None if law == "tendon" => 0.0,
                        Some(("voigt", value)) => value
                            .parse()
                            .map_err(|_| format!("{item}: the viscosity is not a number"))?,
                        _ => return Err(format!("{item}: not a known damping law")),
                    };
                    if !(viscosity.is_finite() && viscosity >= 0.0) {
                        return Err(format!("{item}: the viscosity must not be negative"));
                    }
                    options.voigt = Some(viscosity);
                }
                _ => others.push(item),
            }
        }
        Ok((options, others))
    }

    /// Whether anything is named.
    pub fn any(&self) -> bool {
        self.voigt.is_some()
            || self.ledger
            || self.options != DampingOptions::default()
            || self.viscoelastic.any()
    }
}

/// Gives the bodies of `bodies` the damping `options` names, by region
/// (see the module description), and starts the ledger when asked.
pub fn give_damping(bodies: &mut TissueArm, options: &TissueDamping) -> Result<(), CoupledError> {
    if let Some(muscle) = options.voigt {
        for index in 0..bodies.bodies.len() {
            let Some(body) = bodies.tissue.body(index) else {
                continue;
            };
            let solid = &body.solid;
            let viscosities: Vec<f64> = bodies.bodies[index]
                .regions
                .iter()
                .enumerate()
                .map(|(element, region)| match region {
                    Region::Muscle => muscle,
                    Region::OriginTendon | Region::InsertionTendon | Region::InternalTendon => {
                        let shear = solid
                            .material_of(element)
                            .map_or(0.0, |material| material.shear_modulus);
                        viscosity_for_loss_tangent(TENDON_LOSS_TANGENT, shear, TUNING_FREQUENCY)
                    }
                })
                .collect();
            bodies.tissue.set_viscosities(index, Some(&viscosities))?;
        }
    }
    give_viscoelasticity(bodies, &options.viscoelastic)?;
    if options.ledger {
        bodies.tissue.ledger = Some(Vec::new());
    }
    bodies.tissue.damping = options.options;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_items_are_read_and_the_others_passed_on() {
        let (options, others) =
            match TissueDamping::from_items(["gravity", "damping=voigt:21", "ledger", "nd"]) {
                Ok(found) => found,
                Err(error) => panic!("{error}"),
            };
        assert_eq!(
            options,
            TissueDamping {
                voigt: Some(21.0),
                viscoelastic: Viscoelasticity::default(),
                ledger: true,
                options: DampingOptions::default(),
            }
        );
        assert_eq!(others, vec!["gravity", "nd"]);
        let (options, _) = match TissueDamping::from_items(["damping=voigt"]) {
            Ok(found) => found,
            Err(error) => panic!("{error}"),
        };
        assert_eq!(options.voigt, Some(MUSCLE_VISCOSITY));
        assert!(TissueDamping::from_items(["damping=rayleigh"]).is_err());
        assert!(TissueDamping::from_items(["damping=voigt:-1"]).is_err());
    }
}
