//! A ligament bundle as a force element: a band along a path between bone
//! points whose tension follows a [`LigamentLaw`].
//!
//! The path is the same kind of path a muscle uses, so a bundle may pass
//! around a wrapping surface where the anatomy needs one. A tension `T` in
//! the bundle pulls its attachment points towards each other; by virtual
//! work the joint forces are `T` times the path's moment arms, exactly as
//! for a muscle.
//!
//! A dashpot may act in parallel with the elastic law, as the multibody
//! elbow models of Rahman et al. (2018) and Terzini et al. (2017) use. It is
//! engaged in proportion to how far the bundle is into its toe region, so
//! that the tension is continuous where the bundle goes slack, and the
//! tension is never negative (a ligament cannot push).

use nalgebra::{Vector3, Vector6};

use super::{ElementError, ElementKind, ElementLoad, ForceElement, SkeletonState};
use crate::ligament::LigamentLaw;
use crate::path::MusclePath;

/// One bundle of a ligament.
#[derive(Clone, Debug)]
pub struct LigamentBundle {
    pub name: String,
    pub path: MusclePath,
    pub law: LigamentLaw,
    /// Dashpot in parallel with the elastic law, in N·s/m; zero for none.
    pub damping: f64,
}

/// What a bundle is doing in one state.
#[derive(Clone, Debug)]
pub struct BundleState {
    /// Path length, in metres.
    pub length: f64,
    /// Rate of lengthening, in metres per second (zero at rest).
    pub lengthening_rate: f64,
    /// Strain relative to the zero-load length.
    pub strain: f64,
    /// Tension from the elastic law alone, in newtons.
    pub elastic_force: f64,
    /// Tension applied to the bones, in newtons.
    pub tension: f64,
    /// Elastic energy stored, in joules.
    pub energy: f64,
    /// Power turned into heat by the dashpot, in watts.
    pub dissipation: f64,
    /// The bundle as a polyline in world coordinates.
    pub points: Vec<Vector3<f64>>,
}

impl LigamentBundle {
    /// The bundle's state and the spatial force on every link per unit tension.
    fn evaluate(
        &self,
        state: &SkeletonState<'_>,
    ) -> Result<(BundleState, Vec<Vector6<f64>>), ElementError> {
        let wrap = |source| ElementError::Path {
            element: self.name.clone(),
            source,
        };
        let pull = self
            .path
            .unit_tension_forces(state.skeleton, state.kinematics)
            .map_err(wrap)?;
        let elastic = self.law.state(pull.length);
        let lengthening_rate = match state.motion {
            Some((qd, _)) if self.damping > 0.0 => {
                let moment_arms = state.skeleton.generalized_force(state.q, &pull.forces)?;
                -moment_arms.dot(qd)
            }
            _ => 0.0,
        };
        // The dashpot engages with the fibres: fully once the bundle is past its toe.
        let engaged = (elastic.strain / (2.0 * self.law.toe_strain)).clamp(0.0, 1.0);
        let tension = (elastic.force + self.damping * engaged * lengthening_rate).max(0.0);
        Ok((
            BundleState {
                length: pull.length,
                lengthening_rate,
                strain: elastic.strain,
                elastic_force: elastic.force,
                tension,
                energy: elastic.energy,
                dissipation: (tension - elastic.force) * lengthening_rate,
                points: pull.points,
            },
            pull.forces,
        ))
    }

    /// The bundle's state in `state`.
    pub fn state(&self, state: &SkeletonState<'_>) -> Result<BundleState, ElementError> {
        Ok(self.evaluate(state)?.0)
    }
}

impl ForceElement for LigamentBundle {
    fn name(&self) -> &str {
        &self.name
    }

    fn kind(&self) -> ElementKind {
        ElementKind::Ligament
    }

    fn apply(
        &self,
        state: &SkeletonState<'_>,
        forces: &mut [Vector6<f64>],
    ) -> Result<ElementLoad, ElementError> {
        let (bundle, unit) = self.evaluate(state)?;
        if bundle.tension > 0.0 {
            for (total, per_unit) in forces.iter_mut().zip(&unit) {
                *total += per_unit * bundle.tension;
            }
        }
        Ok(ElementLoad {
            energy: bundle.energy,
            dissipation: bundle.dissipation,
        })
    }
}
