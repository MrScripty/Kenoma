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
//! - optionally an eccentric head ([`HeadCentre`], joint round 4): the
//!   head's centre lies about 1 mm off the forearm's rotation axis, so it
//!   orbits the axis as the forearm turns. Over the 157° arc
//!   (`matsuki2010`) an offset e gives a travel of 2 e sin(78.5°) with no
//!   stretch of the ring; 1.96 mm (`baeyens2006`) needs e = 1.00 mm and
//!   1.17 mm (`kim2011`) 0.60 mm (R17 section 2.2, derived). The ring
//!   follows the head round its orbit (the travel is kinematic, R17); only
//!   the radial notch, a bony wall, holds the head's rim sideways, so the
//!   spring's sideways rest takes up the orbit's sideways part.
//!
//! The slide moves the whole radius, its distal end with it: the distal
//! radio-ulnar joint does not hold it here (a simplification, as for
//! [`crate::real_elbow::ElbowOptions::radius_free`]).
//!
//! In the seated elbow the play is part of the definition
//! ([`crate::real_elbow::ElbowDefinition::radial_play`], joint round 4, on
//! by the owner's approval); `ElbowOptions::rigid_radius` leaves it out.

use biomech::joint::{ElementError, ElementKind, ElementLoad, ForceElement, SkeletonState};
use nalgebra::{Vector3, Vector6};
use serde::{Deserialize, Serialize};

/// The radial head's oval shape in its ring.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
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

/// Where the radial head's centre lies off the forearm's rotation axis.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct HeadCentre {
    /// Distance of the head's centre from the axis, in metres.
    pub offset: f64,
    /// The forearm rotation (the `forearm_pronation` coordinate, radians) in
    /// which the centre lies lateral of the axis, away from the radial notch.
    pub lateral_at: f64,
}

impl HeadCentre {
    /// The head's centre from the forearm's axis with the forearm at
    /// `rotation` (radians), square to `axis`: it lies along `lateral` at
    /// `lateral_at` and turns towards `axis × lateral` as the rotation
    /// grows. `axis` and `lateral` are the play's own unit directions
    /// ([`slide_directions`]).
    pub fn from_axis(
        &self,
        rotation: f64,
        axis: &Vector3<f64>,
        lateral: &Vector3<f64>,
    ) -> Vector3<f64> {
        let t = rotation - self.lateral_at;
        (lateral * t.cos() + axis.cross(lateral) * t.sin()) * self.offset
    }
}

/// The play's two slide directions square to the forearm's `axis`: dorsal
/// (the elbow's `anterior` turned back and made square to the axis) and
/// lateral (square to both, on the side of the elbow's `lateral`, so from
/// the ulna's radial notch towards the head). The one owner of the frame
/// the play's spring, its head's centre and the seated forearm axis's
/// proximal point are written in (joint round J24).
pub fn slide_directions(
    axis: &Vector3<f64>,
    anterior: &Vector3<f64>,
    lateral: &Vector3<f64>,
) -> (Vector3<f64>, Vector3<f64>) {
    let back = -anterior;
    let dorsal = (back - axis * back.dot(axis)).normalize();
    let across = axis.cross(&dorsal);
    let across = if across.dot(lateral) < 0.0 {
        -across
    } else {
        across
    };
    (dorsal, across)
}

/// The radial head's play on the ulna.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct RadialPlay {
    /// Newtons per metre, front to back (dorsal) and sideways (lateral).
    pub stiffness: [f64; 2],
    /// Range of each of the two slides, in metres.
    pub range: f64,
    /// The oval head; `None` for a round one (no rest-position change).
    pub head: Option<OvalHead>,
    /// The head's centre off the axis; `None` for a centre on the axis
    /// (joint round 3).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub centre: Option<HeadCentre>,
    /// A dashpot in parallel with the ring, in N·s/m, on the head's speed
    /// square to the forearm's axis relative to the ulna (joint round 5: the
    /// annular ligament damped as the elbow's other ligaments are, after
    /// `rahman2018mcl`); `None` for none. It acts only in motion.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub damping: Option<f64>,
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
            centre: None,
            damping: None,
        }
    }

    /// Joint round 4 (R17; approved by the owner): R16's ring, the oval's
    /// long axis pointing at the notch at +33.46° of pronation
    /// (`deschrijver2019`, full, 27 adults by CT: 33.46 ± 13.91°, so it lies
    /// 33° from the notch in neutral), and the head's centre 1.0 mm off the
    /// axis (derived from `baeyens2006`'s 1.96 mm over `matsuki2010`'s 157°
    /// arc), lateral of it in neutral rotation (constructed: the axis runs
    /// between the head's centre and the radio-ulnar joint, `tay2010`,
    /// abstract, which gives no pose). The arm builder writes the same
    /// values into the seated definition from `[seated.radial_play]`.
    pub fn r17() -> Self {
        Self {
            head: Some(OvalHead {
                semi_axes: [11.975e-3, 10.93e-3],
                long_axis_at_notch: 33.46_f64.to_radians(),
            }),
            centre: Some(HeadCentre {
                offset: 1.0e-3,
                lateral_at: 0.0,
            }),
            ..Self::r16()
        }
    }

    /// Joint round 16, the seated default: [`Self::r17`] with the head's
    /// centre re-fitted on the seated distal radio-ulnar joint by one
    /// weighted fit of every measured elbow and forearm rig
    /// (`tools/research/jr16/rig_fit.py`, `reports/joint-round16.md`
    /// section 4): 1.12 mm off the axis (the top of its measured range:
    /// `baeyens2006`'s 1.96 + 0.24 mm of travel over `matsuki2010`'s arc;
    /// `kim2011`'s 1.17 mm gives 0.60), lateral of it at 15° of supination
    /// (fitted, ± 18° for one unit of misfit; R17 had constructed neutral,
    /// as no source gives the pose). The fit is flat: R17's values lie
    /// within one unit of its least misfit. The ring is unchanged: its own
    /// rig, Biewener's, reads 1.50 / 0.70 / 1.60 mm on the seated joint.
    pub fn jr16() -> Self {
        Self {
            centre: Some(HeadCentre {
                offset: 1.12e-3,
                lateral_at: (-15.0_f64).to_radians(),
            }),
            ..Self::r17()
        }
    }

    /// Joint round 17, the seated default: [`Self::jr16`] with the pose in
    /// which the head's centre lies straight lateral of the axis re-fitted
    /// on the re-fitted forearm axis, with the distal radio-ulnar joint's
    /// contact and the olecranon's stop, by joint round 16's grid and scan
    /// (`tools/research/jr17/out_rig_grid.txt`, `reports/joint-round17.md`
    /// section 4): 25° of supination, the least misfit (44.19 against 45.95
    /// at 15°, where Smithson's rig reads 70.9 %, just outside its band).
    /// The offset stays at 1.12 mm, the grid's least at every pose.
    pub fn jr17() -> Self {
        Self {
            centre: Some(HeadCentre {
                offset: 1.12e-3,
                lateral_at: (-25.0_f64).to_radians(),
            }),
            ..Self::r17()
        }
    }

    /// Joint round J24, the seated default: [`Self::r17`]'s ring and oval
    /// with the head's centre where the forearm's measured axis passes it:
    /// the axis runs 0.0 mm radial and 0.4 mm posterior of the radial
    /// head's centre (`oki2019`, abstract, 10 living forearms by 4-D CT),
    /// so the centre lies 0.4 mm anterior of it, taken in neutral rotation
    /// (judged), that is lateral at −90°. Joint rounds 4-17 had 1.0-1.12 mm,
    /// derived from the head's travel as if it were all orbit and then
    /// fitted to the rigs; the measured axis leaves room for at most about
    /// 0.5 mm (`vanloon2025`: 0.51 mm between the head-to-fovea line and
    /// the helical axis). From J24 the seated forearm axis's proximal point
    /// is put this offset from the fitted head centre, so the bone's own
    /// head orbits as the play's reading says (before, the orbit was in the
    /// reading only).
    pub fn j24() -> Self {
        Self {
            centre: Some(HeadCentre {
                offset: 0.4e-3,
                lateral_at: (-90.0_f64).to_radians(),
            }),
            ..Self::r17()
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
    /// The ring's stiffness by the sense of the head's travel, when the
    /// forearm's fibres are built apart from it (joint round 12,
    /// [`crate::forearm_paths::RingNet`]): N/m, `[[dorsal −, dorsal +],
    /// [lateral −, lateral +]]`. `None` uses `play.stiffness` both ways.
    pub signed: Option<[[f64; 2]; 2]>,
}

/// What the spring is doing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AnnularState {
    /// The head's displacement on the ulna from its seated position in the
    /// reference pose, square to the forearm's axis, in world axes (m).
    pub displacement: Vector3<f64>,
    /// Where the oval head's shape alone puts it (world axes, m).
    pub rest: Vector3<f64>,
    /// The head centre's displacement on the ulna from its place in the
    /// reference pose, square to the forearm's axis (world axes, m): the
    /// head's travel. With the centre on the axis it is `displacement`.
    pub head_centre: Vector3<f64>,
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
        // The head's centre off the axis: a vector fixed to the radius,
        // which turns from `lateral` towards `axis × lateral` as the
        // rotation grows (the sense of `turn`).
        let (rest, slope, head_centre) = match &self.play.centre {
            Some(centre) => {
                let at = |phi: f64| centre.from_axis(phi, &axis, &lateral);
                let (now, then) = (at(rotation), at(self.reference_rotation));
                // The notch holds the rim sideways: the axis stands off the
                // notch by the oval's support less the centre's sideways
                // offset, each from its place in the reference pose.
                let sideways = now.dot(&lateral) - then.dot(&lateral);
                let t = rotation - centre.lateral_at;
                (
                    lateral * (support - sideways),
                    slope + centre.offset * t.sin(),
                    displacement + now - then,
                )
            }
            None => (lateral * support, slope, displacement),
        };
        let stretch = displacement - rest;
        let (s_dorsal, s_lateral) = (stretch.dot(&dorsal), stretch.dot(&lateral));
        // Each slide's stiffness for the sense it is stretched in: the energy
        // ½ k(s) s² stays continuous with its first derivative at s = 0.
        let [k_dorsal, k_lateral] = match &self.signed {
            None => self.play.stiffness,
            Some([[dorsal_minus, dorsal_plus], [lateral_minus, lateral_plus]]) => [
                if s_dorsal > 0.0 {
                    *dorsal_plus
                } else {
                    *dorsal_minus
                },
                if s_lateral > 0.0 {
                    *lateral_plus
                } else {
                    *lateral_minus
                },
            ],
        };
        let force_on_radius = -(dorsal * (k_dorsal * s_dorsal) + lateral * (k_lateral * s_lateral));
        // E = ½ k (s - rest(φ))²: dE/dφ = -k s_lateral · d rest/dφ.
        let torque_on_radius = k_lateral * s_lateral * slope;
        Ok(AnnularState {
            displacement,
            rest,
            head_centre,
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
        // The dashpot: the head's speed square to the axis, relative to the
        // point of the ulna it passes over.
        let mut dissipation = 0.0;
        let mut force_on_radius = found.force_on_radius;
        if let (Some(c), Some((_, velocities))) = (self.play.damping, state.motion) {
            let on_ulna_now =
                k.rotation(self.ulna_link)?.transpose() * (at - k.origin(self.ulna_link)?);
            let relative = velocities.point(self.radius_link, &self.on_radius)?
                - velocities.point(self.ulna_link, &on_ulna_now)?;
            let across = relative - axis * relative.dot(&axis);
            force_on_radius -= across * c;
            dissipation = c * across.norm_squared();
        }
        let on_radius = k.force_on_link(self.radius_link, &force_on_radius, &at)?
            + couple(self.radius_link, found.torque_on_radius)?;
        let on_ulna = k.force_on_link(self.ulna_link, &(-force_on_radius), &at)?
            + couple(self.ulna_link, -found.torque_on_radius)?;
        *forces
            .get_mut(self.radius_link)
            .ok_or_else(|| unknown(self.radius_link))? += on_radius;
        *forces
            .get_mut(self.ulna_link)
            .ok_or_else(|| unknown(self.ulna_link))? += on_ulna;
        Ok(ElementLoad {
            energy: found.energy,
            dissipation,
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

    #[test]
    fn an_offset_centre_orbits_by_the_chord_of_its_arc() {
        // R17 section 2.2: 2 e sin(arc/2), with 1.0 mm over 157° = 1.96 mm.
        let e = RadialPlay::r17().centre.map_or(0.0, |c| c.offset);
        let chord = 2.0 * e * (157.0_f64.to_radians() / 2.0).sin();
        assert!((chord - 1.96e-3).abs() < 0.01e-3);
    }

    #[test]
    fn the_play_reads_back_from_json() -> Result<(), serde_json::Error> {
        let play = RadialPlay::r17();
        let back: RadialPlay = serde_json::from_str(&serde_json::to_string(&play)?)?;
        assert_eq!(back, play);
        let round3: RadialPlay = serde_json::from_str(&serde_json::to_string(&RadialPlay::r16())?)?;
        assert_eq!(round3.centre, None);
        Ok(())
    }
}
