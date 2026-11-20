//! The distal radio-ulnar joint's laxity (joint round 14).
//!
//! Joint round 13 pivoted the radial head's play on the distal radio-ulnar
//! joint (DRUJ) as a perfect pin. The living and cadaver joint is lax: with
//! the ulna held, the radius translates dorsally and palmarly on it by a few
//! millimetres under tens of newtons, least in neutral rotation, and the
//! joint stiffens towards both ends of the arc (`reports/joint-round14.md`
//! section 3):
//!
//! - `orbay2021` (10 cadavers, intact controls; abstract and quoted text):
//!   dorsal-palmar stiffness 4.38 ± 0.55 N/mm in neutral, 5.62 ± 0.37 in
//!   supination, 5.68 ± 0.47 in pronation — the only study read with all
//!   three positions and a stiffness;
//! - `kitamura2011` (10 fresh-frozen, 20 N, 60° each way) and
//!   `maniglio2019druj` (8, ±15 N): the same pattern, pronation and
//!   supination 1.17–1.31 times neutral (computed here);
//! - in vivo, careful methods give 5.5–6.5 mm of total travel in neutral
//!   (`mukohara2021`, `giddins2022`), 3–3.5 mm each way.
//!
//! Across the joint (radius towards or away from the ulna) the ulnar head
//! seats in the sigmoid notch; the only load-displacement read is
//! `lamas2023`'s osteotomised control (secant 17.7 N/mm at 25 N, full),
//! a lower bound for an intact joint **(judgement)**.
//!
//! [`DrujSpring`] holds a point of the radius at the joint centre (the
//! forearm axis's point at the ulnar head) to the same point of the ulna by
//! a linear spring square to the forearm's axis: dorsal-palmar at
//! [`DrujLaxity::dorsal`] interpolated linearly in the forearm's rotation
//! between neutral and 60° each way (constant beyond), across at
//! [`DrujLaxity::across`]. The energy ½ k(φ) s² gives the radius the matching
//! small torque about the axis.

use biomech::joint::{ElementError, ElementKind, ElementLoad, ForceElement, SkeletonState};
use nalgebra::{Vector3, Vector6};

/// The DRUJ's measured laxity, N/m.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DrujLaxity {
    /// Dorsal-palmar stiffness in supination (60°), neutral and pronation
    /// (60°).
    pub dorsal: [f64; 3],
    /// Stiffness across the joint (radius towards or from the ulna).
    pub across: f64,
    /// Each slide's range, metres (not reached under the tests' loads).
    pub range: f64,
}

/// The best-informed composite (section 3 of the round's report): the
/// means of `orbay2021`'s ten intact cadaver joints, the only study read
/// with all three positions; across, `lamas2023`'s control at 25 N.
pub const DRUJ_MEASURED: DrujLaxity = DrujLaxity {
    dorsal: [5.62e3, 4.38e3, 5.68e3],
    across: 17.7e3,
    range: 8e-3,
};

/// Rotation (radians) at which [`DrujLaxity::dorsal`]'s end values hold.
const END_ROTATION: f64 = std::f64::consts::FRAC_PI_3;

impl DrujLaxity {
    /// Dorsal-palmar stiffness and its slope with the forearm at `rotation`
    /// (the `forearm_pronation` coordinate's anatomical angle, radians,
    /// positive in pronation), N/m and N/m per radian.
    pub fn dorsal_at(&self, rotation: f64) -> (f64, f64) {
        let [sup, neutral, pron] = self.dorsal;
        let end = if rotation >= 0.0 { pron } else { sup };
        if rotation.abs() >= END_ROTATION {
            return (end, 0.0);
        }
        let slope = (end - neutral) / END_ROTATION * rotation.signum();
        (
            neutral + (end - neutral) * rotation.abs() / END_ROTATION,
            slope,
        )
    }
}

/// The spring at the DRUJ between the radius and the ulna.
#[derive(Clone, Debug)]
pub struct DrujSpring {
    pub name: String,
    pub radius_link: usize,
    pub ulna_link: usize,
    /// The joint centre on each bone, in its link frame (metres).
    pub on_radius: Vector3<f64>,
    pub on_ulna: Vector3<f64>,
    /// In the ulna's frame: the forearm's axis and the dorsal and lateral
    /// directions square to it (unit).
    pub axis_in_ulna: Vector3<f64>,
    pub dorsal_in_ulna: Vector3<f64>,
    pub lateral_in_ulna: Vector3<f64>,
    /// A unit vector fixed to the radius, `dorsal_in_ulna` in the reference
    /// pose, for the turn.
    pub marker_in_radius: Vector3<f64>,
    /// The anatomical forearm rotation of the reference pose (radians,
    /// positive in pronation).
    pub reference_rotation: f64,
    pub laxity: DrujLaxity,
}

/// What the DRUJ spring is doing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DrujState {
    /// The radius's displacement on the ulna at the joint, square to the
    /// axis (world, m): dorsal and lateral parts.
    pub dorsal: f64,
    pub lateral: f64,
    pub force_on_radius: Vector3<f64>,
    pub torque_on_radius: f64,
    pub rotation: f64,
    pub energy: f64,
}

impl DrujSpring {
    pub fn state(&self, state: &SkeletonState<'_>) -> Result<DrujState, ElementError> {
        let k = state.kinematics;
        let ulna = k.rotation(self.ulna_link)?;
        let axis = ulna * self.axis_in_ulna;
        let dorsal = ulna * self.dorsal_in_ulna;
        let lateral = ulna * self.lateral_in_ulna;
        let offset =
            k.point(self.radius_link, &self.on_radius)? - k.point(self.ulna_link, &self.on_ulna)?;
        let marker = k.rotation(self.radius_link)? * self.marker_in_radius;
        let turn = axis.cross(&dorsal).dot(&marker).atan2(dorsal.dot(&marker));
        let rotation = self.reference_rotation + turn;
        let (s_dorsal, s_lateral) = (offset.dot(&dorsal), offset.dot(&lateral));
        let (k_dorsal, slope) = self.laxity.dorsal_at(rotation);
        let k_across = self.laxity.across;
        Ok(DrujState {
            dorsal: s_dorsal,
            lateral: s_lateral,
            force_on_radius: -(dorsal * (k_dorsal * s_dorsal) + lateral * (k_across * s_lateral)),
            // E = ½ k(φ) s²: the torque is −dE/dφ.
            torque_on_radius: -0.5 * slope * s_dorsal * s_dorsal,
            rotation,
            energy: 0.5 * (k_dorsal * s_dorsal * s_dorsal + k_across * s_lateral * s_lateral),
        })
    }
}

impl ForceElement for DrujSpring {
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
        let found = self.state(state)?;
        let k = state.kinematics;
        let at = k.point(self.radius_link, &self.on_radius)?;
        let axis = k.rotation(self.ulna_link)? * self.axis_in_ulna;
        let unknown = |link: usize| ElementError::UnknownLink {
            element: self.name.clone(),
            link,
        };
        // The torque about the axis as a couple, as `AnnularSpring` does.
        let (u, v) = {
            let helper = if axis.x.abs() < 0.9 {
                Vector3::x()
            } else {
                Vector3::y()
            };
            let u = axis.cross(&helper).normalize();
            (u, axis.cross(&u))
        };
        let couple = |link: usize, torque: f64| -> Result<Vector6<f64>, ElementError> {
            Ok(k.force_on_link(link, &(v * torque), &(at + u * 0.5))?
                + k.force_on_link(link, &(-v * torque), &(at - u * 0.5))?)
        };
        let on_radius = k.force_on_link(self.radius_link, &found.force_on_radius, &at)?
            + couple(self.radius_link, found.torque_on_radius)?;
        let on_ulna = k.force_on_link(self.ulna_link, &(-found.force_on_radius), &at)?
            + couple(self.ulna_link, -found.torque_on_radius)?;
        *forces
            .get_mut(self.radius_link)
            .ok_or_else(|| unknown(self.radius_link))? += on_radius;
        *forces
            .get_mut(self.ulna_link)
            .ok_or_else(|| unknown(self.ulna_link))? += on_ulna;
        Ok(ElementLoad {
            energy: found.energy,
            dissipation: 0.0,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_joint_is_least_stiff_in_neutral_and_continuous() {
        let lax = DRUJ_MEASURED;
        assert_eq!(lax.dorsal_at(0.0).0, 4.38e3);
        assert!((lax.dorsal_at(END_ROTATION).0 - 5.68e3).abs() < 1e-9);
        assert!((lax.dorsal_at(-END_ROTATION).0 - 5.62e3).abs() < 1e-9);
        assert_eq!(lax.dorsal_at(1.5).0, 5.68e3);
        // The slope matches the stiffness's change.
        let h = 1e-6;
        let (_, slope) = lax.dorsal_at(0.3);
        let numeric = (lax.dorsal_at(0.3 + h).0 - lax.dorsal_at(0.3 - h).0) / (2.0 * h);
        assert!((slope - numeric).abs() < 1e-3);
        // Pronation and supination stiffen it by 1.28-1.30 (orbay2021).
        let ratio = lax.dorsal[2] / lax.dorsal[1];
        assert!(ratio > 1.25 && ratio < 1.35);
    }
}
