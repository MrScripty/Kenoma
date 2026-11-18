//! Play of the radial head in its ring (joint round 3, an option).
//!
//! In the living elbow the radial head moves on the ulna as the forearm
//! turns: its centre travels 1.96 ± 0.24 mm from supination to pronation
//! (`baeyens2006`, abstract, n = 3), and the axis of the proximal radius
//! lies 2.4 mm dorsal of the capitellum's centre in supination and 0.7 mm
//! in pronation (`geyer2025`, full). A radius that only turns about a fixed
//! axis on the ulna cannot follow this (R15 section 3). With [`RadialPlay`]
//! the radius may slide on the ulna square to the forearm's axis, held by
//! the proximal radio-ulnar joint (R16 section 2):
//!
//! - a linear spring in each of the two slide directions, at the joint's
//!   measured secant stiffness (`biewener2019`, full: 40 N moves the intact
//!   head 1.5 mm anteriorly, 0.7 mm laterally, 1.6 mm posteriorly, so 25-57
//!   N/mm; derived, as these are whole-joint values, not the ring's);
//! - optionally an oval head ([`OvalHead`]; 23.95 × 21.86 mm in vivo,
//!   `deschrijver2019`, full): the ring and the notch hold the head's rim,
//!   so its centre stands off the ulna's radial notch by the oval's support
//!   in the notch's direction, which changes by up to the difference of the
//!   semi-axes (1.05 mm) as the radius turns. The spring's rest position
//!   moves with it, and the energy's dependence on the turn gives the ring a
//!   torque about the forearm's axis.
//!
//! The slide moves the whole radius, its distal end with it: the distal
//! radio-ulnar joint does not hold it here (a simplification, as for
//! [`crate::real_elbow::ElbowOptions::radius_free`]).

use biomech::joint::{ElementError, ElementKind, ElementLoad, ForceElement, SkeletonState};
use nalgebra::{Vector3, Vector6};

/// The radial head's oval shape in its ring.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OvalHead {
    /// Semi-axes of the head's rim, in metres (long, short).
    pub semi_axes: [f64; 2],
    /// The forearm rotation (the `forearm_pronation` coordinate, radians) in
    /// which the long axis points at the ulna's radial notch.
    pub long_axis_at_notch: f64,
}

impl OvalHead {
    /// The head's support (centre to rim) towards the notch with the
    /// forearm at `rotation` (radians), in metres.
    pub fn support(&self, rotation: f64) -> f64 {
        let [a, b] = self.semi_axes;
        let phi = rotation - self.long_axis_at_notch;
        (a * a * phi.cos().powi(2) + b * b * phi.sin().powi(2)).sqrt()
    }
}

/// The radial head's play on the ulna.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RadialPlay {
    /// Newtons per metre, front to back (dorsal) and sideways (lateral).
    pub stiffness: [f64; 2],
    /// Range of each of the two slides, in metres.
    pub range: f64,
    /// The oval head; `None` for a round one (no rest-position change).
    pub head: Option<OvalHead>,
}

impl RadialPlay {
    /// R16's derived values: 25.6 N/mm front to back (the mean of
    /// biewener2019's anterior 1.5 mm and posterior 1.6 mm under 40 N) and
    /// 57 N/mm sideways (0.7 mm), with deschrijver2019's oval head, its long
    /// axis at the notch in neutral rotation (constructed).
    pub fn r16() -> Self {
        Self {
            stiffness: [40.0 / 1.55e-3, 40.0 / 0.7e-3],
            range: 6e-3,
            head: Some(OvalHead {
                semi_axes: [11.975e-3, 10.93e-3],
                long_axis_at_notch: 0.0,
            }),
        }
    }
}

/// The ring's spring between the radius and the ulna.
#[derive(Clone, Debug)]
pub struct AnnularSpring {
    pub name: String,
    pub radius_link: usize,
    pub ulna_link: usize,
    /// The point of the forearm's axis at the radial head, in each link's
    /// frame (the same world point in the reference pose).
    pub on_radius: Vector3<f64>,
    pub on_ulna: Vector3<f64>,
    /// In the ulna's frame: the forearm's axis, and the two slide
    /// directions (dorsal, lateral), all unit; the lateral one points from
    /// the ulna's radial notch to the head.
    pub axis_in_ulna: Vector3<f64>,
    pub dorsal_in_ulna: Vector3<f64>,
    pub lateral_in_ulna: Vector3<f64>,
    /// A unit vector square to the axis, fixed to the radius, which is
    /// `dorsal_in_ulna` in the reference pose; for the turn.
    pub marker_in_radius: Vector3<f64>,
    /// The forearm rotation of the reference pose (radians), in which the
    /// head is seated.
    pub reference_rotation: f64,
    pub play: RadialPlay,
}

/// What the spring is doing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AnnularState {
    /// The head's displacement on the ulna from its seated position in the
    /// reference pose, square to the forearm's axis, in world axes (m).
    pub displacement: Vector3<f64>,
    /// Where the oval head's shape alone puts it (world axes, m).
    pub rest: Vector3<f64>,
    /// The force on the radius, in newtons (world axes).
    pub force_on_radius: Vector3<f64>,
    /// The ring's torque on the radius about the forearm's axis (N·m).
    pub torque_on_radius: f64,
    /// The forearm rotation (radians).
    pub rotation: f64,
    pub energy: f64,
}

impl AnnularSpring {
    pub fn state(&self, state: &SkeletonState<'_>) -> Result<AnnularState, ElementError> {
        let k = state.kinematics;
        let at_radius = k.point(self.radius_link, &self.on_radius)?;
        let at_ulna = k.point(self.ulna_link, &self.on_ulna)?;
        let ulna = k.rotation(self.ulna_link)?;
        let axis = ulna * self.axis_in_ulna;
        let dorsal = ulna * self.dorsal_in_ulna;
        let lateral = ulna * self.lateral_in_ulna;
        let offset = at_radius - at_ulna;
        let displacement = offset - axis * offset.dot(&axis);
        // The turn of the radius on the ulna about the axis.
        let marker = k.rotation(self.radius_link)? * self.marker_in_radius;
        let turn = axis.cross(&dorsal).dot(&marker).atan2(dorsal.dot(&marker));
        let rotation = self.reference_rotation + turn;
        let (support, slope) = match &self.play.head {
            Some(head) => {
                let h = 1e-6;
                (
                    head.support(rotation) - head.support(self.reference_rotation),
                    (head.support(rotation + h) - head.support(rotation - h)) / (2.0 * h),
                )
            }
            None => (0.0, 0.0),
        };
        let rest = lateral * support;
        let stretch = displacement - rest;
        let [k_dorsal, k_lateral] = self.play.stiffness;
        let (s_dorsal, s_lateral) = (stretch.dot(&dorsal), stretch.dot(&lateral));
        let force_on_radius = -(dorsal * (k_dorsal * s_dorsal) + lateral * (k_lateral * s_lateral));
        // E = ½ k (s - rest(φ))²: dE/dφ = -k s_lateral · d rest/dφ.
        let torque_on_radius = k_lateral * s_lateral * slope;
        Ok(AnnularState {
            displacement,
            rest,
            force_on_radius,
            torque_on_radius,
            rotation,
            energy: 0.5 * (k_dorsal * s_dorsal * s_dorsal + k_lateral * s_lateral * s_lateral),
        })
    }
}

impl ForceElement for AnnularSpring {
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
        // The force through the head's axis point, and the torque as a
        // couple: a pair of opposite forces 1 m apart square to the axis.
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
    fn the_oval_heads_support_changes_by_the_difference_of_its_semi_axes() {
        let head = RadialPlay::r16().head.unwrap_or(OvalHead {
            semi_axes: [0.0; 2],
            long_axis_at_notch: 0.0,
        });
        let at = |deg: f64| head.support(f64::to_radians(deg));
        assert!((at(0.0) - 11.975e-3).abs() < 1e-12);
        assert!((at(90.0) - 10.93e-3).abs() < 1e-12);
        assert!((at(0.0) - at(90.0) - 1.045e-3).abs() < 1e-9);
    }
}
