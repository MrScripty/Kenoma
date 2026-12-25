//! Hand stage H2 (R18e section 7.3; designed in R22c, built in the hand H2
//! round): the four fingers and the thumb as their own bones, in place of
//! the lumped grasp of stage H1 ([`crate::grasp`]).
//!
//! Each finger has a proximal, a middle and a distal phalanx on three
//! joints: the knuckle (MCP: flexion, then radial–ulnar deviation about an
//! axis carried by the flexion, both through the metacarpal head's centre),
//! the PIP and the DIP (one turn each, about the two-sphere axes of the
//! condyles, with their measured tilts). The thumb's metacarpal turns on the
//! trapezium about two axes that do not meet (the CMC: flexion in the
//! trapezium, then abduction in the metacarpal's base, laid on the bones
//! from `crisco2015`'s mean kinematic axes), carried by a massless link
//! between them, and, since hand H2d, rotates about its own long axis
//! (the ISB's third CMC axis; internal rotation, pronation, positive),
//! carried by a second massless link, so that the thumb can oppose; its
//! proximal phalanx on the MCP (flexion, then abduction) and its distal
//! phalanx on the IP. That is 4 × 4 + 6 = 22 coordinates.
//! Geometry, lengths and axes are the mean of three CT hands
//! (`andreassen2026data`), scaled to the atlas hand by its third
//! metacarpal and laid on the atlas metacarpals by the builder
//! (`arm_builder`'s `hand.rs`); every coordinate is zero with the digit
//! straight and its reference angle is the posture the atlas draws.
//!
//! The long finger flexors and extensors are split into one slip per finger
//! in the proportions of Holzbaur's per-compartment forces, each keeping its
//! muscle's path to the hand; across each finger joint a tendon is held on a
//! pulley (a held cylinder on the joint's axis, [`Surface::Cylinder`] with
//! `held`) whose radius is its measured moment arm there, so that its
//! excursion per radian is that moment arm. The intrinsic muscles are lines
//! to the proximal phalanx (or the thumb's metacarpal), ARMS style, at their
//! cadaver PCSA. Each coordinate has a passive joint moment
//! ([`JointMoment`]): the capsule and ligaments of that joint alone, the
//! extrinsic tendons' passive force coming from the muscles.
//!
//! Like the grasp, the hand is added on demand ([`ArmDefinition::with_hand`])
//! from the definition the builder writes (`ArmDefinition::hand`), so that
//! the default arm is unchanged while H2 is staged. With the hand at its
//! reference pose every long tendon's fibres are as long as before: the
//! tendons' slack lengths take up the change of path beyond the hand's
//! first held point.

use std::sync::Arc;

use nalgebra::{Matrix3, Vector3, Vector6};
use serde::{Deserialize, Serialize};

use biomech::joint::{
    ligament::LigamentBundle, ElementError, ElementKind, ElementLoad, ForceElement, SkeletonState,
};
use biomech::ligament::LigamentLaw;
use biomech::model::Tendon;

use crate::definition::{
    ArmDefinition, BodyDefinition, LandmarkDefinition, MuscleDefinition, PathPartDefinition,
    PointDefinition, Provenance, WrapDefinition,
};
use crate::real_elbow::LigamentDefinition;
use crate::{Arm, ArmError};

pub mod handle;
pub use handle::{
    contact_shares, grip_pose, held_in_hand, FingerGrip, Handle, HandleContacts, HeldInHand,
    PhalanxContact, CONTACT_REACH,
};

/// The four fingers, from the radial side.
pub const FINGERS: [&str; 4] = ["index", "middle", "ring", "little"];

/// The name of a finger's bone body: `index_proximal`, `ring_distal`, ...
pub fn phalanx(finger: &str, bone: &str) -> String {
    format!("{finger}_{bone}")
}

/// The thumb's bodies: the massless links between the CMC's three axes
/// (flexion, then abduction, then, since hand H2d, the metacarpal's axial
/// rotation), the metacarpal and the two phalanges.
pub const THUMB_CMC: &str = "thumb_cmc";
pub const THUMB_CMC_ABDUCTED: &str = "thumb_cmc_abducted";
pub const THUMB_METACARPAL: &str = "thumb_metacarpal";
pub const THUMB_PROXIMAL: &str = "thumb_proximal";
pub const THUMB_DISTAL: &str = "thumb_distal";

/// The individual digits as the CT and the research give them.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct HandDefinition {
    /// The atlas third metacarpal's length over the CT hands' mean, by
    /// which every CT length is scaled.
    pub scale: f64,
    /// The digits' bodies, each after its parent (the hand or another).
    pub bodies: Vec<BodyDefinition>,
    /// The long tendons that reach the digits.
    pub tendons: Vec<HandTendon>,
    /// The intrinsic muscles, complete but for their tendon slack lengths.
    pub muscles: Vec<HandMuscle>,
    /// The joints' own passive moments, one per coordinate.
    pub passive: Vec<JointMomentDefinition>,
    /// Landmarks on the digits (the tips: `index_tip`, ..., `thumb_tip`),
    /// added with them.
    pub landmarks: Vec<LandmarkDefinition>,
    /// The volar soft tissue between a phalanx's bone line and a handle it
    /// holds, metres ([`handle`], hand H2b; chosen).
    #[serde(default)]
    pub handle_pad: f64,
    /// The fingers' measured posture gripping a cylinder as wide as the
    /// grasp's handle (hand H2c; derived from a published table).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grip_posture: Option<GripPosture>,
    /// The digits' ligaments as bundles between the bones (hand H2d: the
    /// finger MCP collateral ligaments), added as force elements whenever
    /// the digits are present.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ligaments: Vec<LigamentDefinition>,
    pub provenance: Vec<Provenance>,
}

/// The fingers' flexion in a power grip on a cylinder `diameter` across
/// (metres), radians from straight; the knuckles undeviated.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct GripPosture {
    pub diameter: f64,
    pub fingers: Vec<GripFinger>,
    /// Hand round H2u (staged, off by default until validated): the
    /// strength tests solve each finger's posture on the handle under load
    /// (each finger closed until its pads touch the handle, its knuckle
    /// where it reads the most; `biomech_arm` tests, `hand_h2_grip.rs`)
    /// in place of holding the measured posture at every wrist angle.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub under_load: bool,
}

impl GripPosture {
    /// Whether the arm's strength tests solve the fingers' grip posture
    /// under load ([`GripPosture::under_load`]): false without a posture.
    pub fn solved_in(arm: &crate::Arm) -> bool {
        arm.definition
            .hand
            .as_ref()
            .and_then(|hand| hand.grip_posture.as_ref())
            .is_some_and(|posture| posture.under_load)
    }
}

/// One finger's joints in [`GripPosture`].
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct GripFinger {
    pub finger: String,
    pub mcp_flexion: f64,
    pub pip_flexion: f64,
    pub dip_flexion: f64,
    /// Its measured share of the four fingers' summed normal force on the
    /// handle in a maximal power grip (hand H2f; interpolated to the
    /// handle's diameter by the builder), which the grip law's steering
    /// presses it with ([`handle::FingerGrip`]). `None`: equal depths at
    /// every contact, as before hand H2f.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub share: Option<f64>,
}

/// One long tendon to a digit: a muscle of the arm, or a share of one.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct HandTendon {
    /// The muscle this tendon becomes (the same as `from` when it is not
    /// split).
    pub name: String,
    /// The arm's muscle it is taken from.
    pub from: String,
    /// Its share of that muscle's peak force.
    pub share: f64,
    /// The points that replace the muscle's points from its first on the
    /// hand on (reference pose, world).
    pub points: Vec<PointDefinition>,
    /// Pulleys between those points: `after_point` counts in `points`.
    pub wraps: Vec<WrapDefinition>,
    /// The branches of the extensor network it feeds (hand H2b), if any.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub parts: Vec<PathPartDefinition>,
    pub provenance: Vec<Provenance>,
}

/// An intrinsic muscle and the coordinate over whose range its operating
/// length is set.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct HandMuscle {
    pub muscle: MuscleDefinition,
    /// The tendon slack length puts the fibres at their optimal length in
    /// the middle of the path's range of length over this coordinate's
    /// range (the rule of the lumped intrinsic, H1).
    pub sweep: String,
}

/// A joint's own passive moment about one coordinate.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct JointMomentDefinition {
    pub coordinate: String,
    pub law: PassiveLaw,
    /// Other coordinates the law's rest follows (hand H2d: the thumb CMC's
    /// axial rotation coupled to its flexion and abduction, `crisco2015`):
    /// the law is of `q − Σ slope · q_other`, so that its energy, and the
    /// moment it puts on each coupled coordinate (`−slope` times its own),
    /// stay consistent.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub coupled: Vec<Coupling>,
    /// Hand H2q: the law is of one of the thumb CMC's measured angles
    /// ([`CmcAngles`]), not of its own coordinate, and loads the joint's
    /// three coordinates as that angle's slope along each. None of
    /// `coupled` then.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub jcs: Option<JcsArgument>,
    pub source: String,
    pub note: String,
}

/// Which of the thumb CMC's measured angles a law is of ([`CmcAngles`]).
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum JcsAngle {
    Flexion,
    Abduction,
    Rotation,
}

impl JcsAngle {
    fn index(self) -> usize {
        match self {
            JcsAngle::Flexion => 0,
            JcsAngle::Abduction => 1,
            JcsAngle::Rotation => 2,
        }
    }
}

/// Hand H2q: a law's argument as one of the thumb CMC's measured angles
/// ([`CmcAngles`]).
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct JcsArgument {
    pub angle: JcsAngle,
    /// The CMC's coordinates: flexion (about the FE axis), abduction
    /// (about the AA axis), axial rotation.
    pub coordinates: [String; 3],
    /// The FE and AA axes in the trapezial frame at the CMC's zero (unit).
    pub fe_axis: [f64; 3],
    pub aa_axis: [f64; 3],
    /// The angle's measured range (radians), where the law reaches the
    /// moment its range was measured at.
    pub range: [f64; 2],
}

impl JcsArgument {
    /// The joint's angles.
    pub fn angles(&self) -> CmcAngles {
        CmcAngles::new(self.fe_axis, self.aa_axis)
    }
}

/// Hand H2q: the thumb CMC's measured angles as functions of its three
/// coordinates. The angles measured on living and cadaver thumbs
/// (`cooney1981`'s postures, `kalshoven2024`'s ranges and stiffness) are
/// Euler angles of the first metacarpal on the trapezium in the joint
/// coordinate system of Grood and Suntay, in `halilaj2013`'s trapezial
/// frame (+X volar, +Y proximal, +Z radial): flexion about the trapezium's
/// Z, then abduction about the floating axis (positive towards +Z, as the
/// model's coordinate), then internal rotation about the metacarpal's Y,
/// zero with the two frames aligned (the model's CMC zero, hand H2c). The
/// model's coordinates turn the metacarpal about `crisco2015`'s kinematic
/// axes instead (flexion about the FE axis, 27° from Z in the X–Z plane and
/// raised 21° proximally, then abduction about the AA axis, then rotation
/// about the metacarpal's long axis, Y at the zero), so the two differ by
/// up to a third of the angle (`cooney1981`'s tip pinch, flexion 28.0°,
/// abduction −18.2°, rotation 18.7°, is the coordinates 40.9°, −34.5°,
/// 14.0°).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CmcAngles {
    fe: Vector3<f64>,
    aa: Vector3<f64>,
}

impl CmcAngles {
    /// The angles of a joint whose FE and AA axes lie along `fe_axis` and
    /// `aa_axis` in the trapezial frame at its zero.
    pub fn new(fe_axis: [f64; 3], aa_axis: [f64; 3]) -> Self {
        Self {
            fe: vec3(&fe_axis).normalize(),
            aa: vec3(&aa_axis).normalize(),
        }
    }

    /// The coordinate `which` (the others at zero) at which the angle of the
    /// same name is `angle` (radians), by bisection over ±π/2; `None` if it
    /// is not reached there.
    pub fn alone(&self, which: JcsAngle, angle: f64) -> Option<f64> {
        let k = which.index();
        let at = |x: f64| {
            let mut q = [0.0; 3];
            q[k] = x;
            self.of(q)[k] - angle
        };
        let (mut low, mut high) = (-std::f64::consts::FRAC_PI_2, std::f64::consts::FRAC_PI_2);
        if at(low) * at(high) > 0.0 {
            return None;
        }
        for _ in 0..80 {
            let mid = 0.5 * (low + high);
            if at(low) * at(mid) <= 0.0 {
                high = mid;
            } else {
                low = mid;
            }
        }
        Some(0.5 * (low + high))
    }

    /// The measured angles (flexion, abduction, internal rotation; radians)
    /// at the coordinates `q` (radians).
    pub fn of(&self, q: [f64; 3]) -> [f64; 3] {
        let turn = |axis: &Vector3<f64>, angle: f64| {
            nalgebra::Rotation3::from_axis_angle(&nalgebra::Unit::new_normalize(*axis), angle)
        };
        let r = turn(&self.fe, q[0]) * turn(&self.aa, q[1]) * turn(&Vector3::y(), q[2]);
        let r = r.matrix();
        // r = Rz(flexion) Rx(−abduction) Ry(rotation).
        [
            (-r[(0, 1)]).atan2(r[(1, 1)]),
            -r[(2, 1)].clamp(-1.0, 1.0).asin(),
            (-r[(2, 0)]).atan2(r[(2, 2)]),
        ]
    }

    /// Each angle's slope along each coordinate at `q`: row the angle,
    /// column the coordinate (central differences).
    pub fn slopes(&self, q: [f64; 3]) -> Matrix3<f64> {
        let h = 1e-6;
        let mut out = Matrix3::zeros();
        for k in 0..3 {
            let (mut up, mut down) = (q, q);
            up[k] += h;
            down[k] -= h;
            let (a, b) = (self.of(up), self.of(down));
            for (i, (x, y)) in a.iter().zip(b).enumerate() {
                out[(i, k)] = (x - y) / (2.0 * h);
            }
        }
        out
    }

    /// The coordinates (radians) at which the angles are `angles`, by
    /// Newton's method from `start`; `None` if it does not converge.
    pub fn coordinates(&self, angles: [f64; 3], start: [f64; 3]) -> Option<[f64; 3]> {
        let mut q = start;
        for _ in 0..60 {
            let now = self.of(q);
            let miss = Vector3::from_fn(|i, _| angles[i] - now[i]);
            if miss.norm() < 1e-12 {
                return Some(q);
            }
            let step = self.slopes(q).lu().solve(&miss)?;
            for (value, by) in q.iter_mut().zip(step.iter()) {
                *value += by;
            }
        }
        None
    }
}

impl JointMomentDefinition {
    /// The law's argument and its slope along each coordinate it reads,
    /// with the coordinates' values from `value` (radians): its own
    /// coordinate less the coupled ones' shares, or (hand H2q) the CMC
    /// angle it is of.
    pub fn argument(&self, value: &dyn Fn(&str) -> f64) -> (f64, Vec<(String, f64)>) {
        if let Some(jcs) = &self.jcs {
            let q = [
                value(&jcs.coordinates[0]),
                value(&jcs.coordinates[1]),
                value(&jcs.coordinates[2]),
            ];
            let angles = jcs.angles();
            let row = jcs.angle.index();
            let slopes = angles.slopes(q);
            return (
                angles.of(q)[row],
                jcs.coordinates
                    .iter()
                    .enumerate()
                    .map(|(k, name)| (name.clone(), slopes[(row, k)]))
                    .collect(),
            );
        }
        let mut slopes = vec![(self.coordinate.clone(), 1.0)];
        let mut argument = value(&self.coordinate);
        for coupling in &self.coupled {
            argument -= coupling.slope * value(&coupling.coordinate);
            slopes.push((coupling.coordinate.clone(), -coupling.slope));
        }
        (argument, slopes)
    }
}

/// One coordinate a joint moment's rest follows ([`JointMomentDefinition`]).
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Coupling {
    pub coordinate: String,
    /// Radians of rest per radian of the coupled coordinate.
    pub slope: f64,
}

/// How a joint's passive moment depends on its coordinate. Positive moments
/// act in the coordinate's positive sense.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum PassiveLaw {
    /// The mean of double-exponential fits, each
    /// τ = A (e^(−B(θ−E)) − 1) − C (e^(D(θ−F)) − 1) N·m with θ the
    /// coordinate in degrees less `shift_deg` (`shi2020`'s form).
    DoubleExponentials { fits: Vec<[f64; 6]>, shift_deg: f64 },
    /// τ = −stiffness (q − rest), and beyond `low` or `high` (radians) a
    /// wall of `wall` N·m/rad more.
    Linear {
        stiffness: f64,
        rest: f64,
        low: f64,
        high: f64,
        wall: f64,
    },
    /// As [`PassiveLaw::Linear`], with a stiffness and a wall of its own on
    /// each side of the rest (hand H2d: the thumb CMC's axial rotation,
    /// whose internal and external stiffness and range were measured
    /// apart, `kalshoven2024`): τ = −below (q − rest) under the rest and
    /// −above (q − rest) over it; beyond `low` a wall of `wall_below` N·m/rad
    /// more, beyond `high` one of `wall_above`.
    TwoSided {
        rest: f64,
        below: f64,
        above: f64,
        low: f64,
        high: f64,
        wall_below: f64,
        wall_above: f64,
    },
}

impl PassiveLaw {
    /// The moment at `q` (radians), N·m.
    pub fn moment(&self, q: f64) -> f64 {
        match self {
            PassiveLaw::DoubleExponentials { fits, shift_deg } => {
                let theta = q.to_degrees() - shift_deg;
                fits.iter()
                    .map(|[a, b, c, d, e, f]| {
                        a * ((-b * (theta - e)).exp() - 1.0) - c * ((d * (theta - f)).exp() - 1.0)
                    })
                    .sum::<f64>()
                    / fits.len().max(1) as f64
            }
            PassiveLaw::Linear {
                stiffness,
                rest,
                low,
                high,
                wall,
            } => -stiffness * (q - rest) - wall * (q - high).max(0.0) + wall * (low - q).max(0.0),
            PassiveLaw::TwoSided {
                rest,
                below,
                above,
                low,
                high,
                wall_below,
                wall_above,
            } => {
                let side = if q < *rest { below } else { above };
                -side * (q - rest) - wall_above * (q - high).max(0.0)
                    + wall_below * (low - q).max(0.0)
            }
        }
    }

    /// The elastic energy at `q`, J, up to a constant: −∫ τ dq.
    pub fn energy(&self, q: f64) -> f64 {
        match self {
            PassiveLaw::DoubleExponentials { fits, shift_deg } => {
                let theta = q.to_degrees() - shift_deg;
                let integral = fits
                    .iter()
                    .map(|[a, b, c, d, e, f]| {
                        -a / b * (-b * (theta - e)).exp()
                            - a * theta
                            - c / d * (d * (theta - f)).exp()
                            + c * theta
                    })
                    .sum::<f64>()
                    / fits.len().max(1) as f64;
                -integral * std::f64::consts::PI / 180.0
            }
            PassiveLaw::Linear {
                stiffness,
                rest,
                low,
                high,
                wall,
            } => {
                0.5 * stiffness * (q - rest).powi(2)
                    + 0.5 * wall * ((q - high).max(0.0).powi(2) + (low - q).max(0.0).powi(2))
            }
            PassiveLaw::TwoSided {
                rest,
                below,
                above,
                low,
                high,
                wall_below,
                wall_above,
            } => {
                let side = if q < *rest { below } else { above };
                0.5 * side * (q - rest).powi(2)
                    + 0.5 * wall_above * (q - high).max(0.0).powi(2)
                    + 0.5 * wall_below * (low - q).max(0.0).powi(2)
            }
        }
    }
}

/// A joint's passive moment: equal and opposite couples about the joint's
/// axis on the link it turns and on that link's parent, so that it loads
/// that coordinate alone.
#[derive(Clone, Debug)]
pub struct JointMoment {
    name: String,
    coordinate: usize,
    link: usize,
    parent: usize,
    law: PassiveLaw,
    /// The coordinates the rest follows, each free (its index and links) or
    /// held (its fixed angle), with its slope.
    coupled: Vec<(Coupled, f64)>,
    /// Hand H2q: the CMC angle the law is of (which one) and the joint's
    /// three coordinates, in place of the coordinate and `coupled`.
    jcs: Option<(CmcAngles, usize, [Coupled; 3])>,
}

/// A coupled coordinate of a [`JointMoment`].
#[derive(Clone, Copy, Debug)]
enum Coupled {
    Free {
        coordinate: usize,
        link: usize,
        parent: usize,
    },
    Held(f64),
}

impl JointMoment {
    pub fn coordinate(&self) -> usize {
        self.coordinate
    }

    pub fn law(&self) -> &PassiveLaw {
        &self.law
    }

    /// The CMC coordinates' values in pose `q` (hand H2q).
    fn cmc_values(joints: &[Coupled; 3], q: &nalgebra::DVector<f64>) -> [f64; 3] {
        joints.map(|joint| match joint {
            Coupled::Free { coordinate, .. } => q.get(coordinate).copied().unwrap_or(0.0),
            Coupled::Held(angle) => angle,
        })
    }

    /// The law's argument in pose `q`: the coordinate less the coupled
    /// coordinates' share, or (hand H2q) the CMC angle it is of.
    pub fn argument(&self, q: &nalgebra::DVector<f64>) -> f64 {
        if let Some((angles, row, joints)) = &self.jcs {
            return angles.of(Self::cmc_values(joints, q))[*row];
        }
        let own = q.get(self.coordinate).copied().unwrap_or(0.0);
        own - self
            .coupled
            .iter()
            .map(|(coupled, slope)| {
                slope
                    * match coupled {
                        Coupled::Free { coordinate, .. } => {
                            q.get(*coordinate).copied().unwrap_or(0.0)
                        }
                        Coupled::Held(angle) => *angle,
                    }
            })
            .sum::<f64>()
    }
}

/// Equal and opposite couples `moment` about the axis of `link`'s joint, on
/// `link` and on `parent`.
fn couple_about(
    name: &str,
    state: &SkeletonState<'_>,
    forces: &mut [Vector6<f64>],
    link: usize,
    parent: usize,
    moment: f64,
) -> Result<(), ElementError> {
    let axis =
        state
            .skeleton
            .joint_axis(state.kinematics, link)?
            .ok_or(ElementError::UnknownLink {
                element: name.to_string(),
                link,
            })?;
    for (on, sign) in [(link, 1.0), (parent, -1.0)] {
        let local = state.kinematics.rotation(on)?.transpose() * axis * (sign * moment);
        let total = forces.get_mut(on).ok_or(ElementError::UnknownLink {
            element: name.to_string(),
            link: on,
        })?;
        let mut couple = Vector6::zeros();
        couple.fixed_rows_mut::<3>(0).copy_from(&local);
        *total += couple;
    }
    Ok(())
}

impl ForceElement for JointMoment {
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
        let q = self.argument(state.q);
        let moment = self.law.moment(q);
        // Hand H2q: a CMC angle's law loads each of the joint's coordinates
        // as the angle's slope along it, so that the moments stay the
        // energy's slopes.
        if let Some((angles, row, joints)) = &self.jcs {
            let slopes = angles.slopes(Self::cmc_values(joints, state.q));
            for (k, joint) in joints.iter().enumerate() {
                if let Coupled::Free { link, parent, .. } = joint {
                    couple_about(
                        &self.name,
                        state,
                        forces,
                        *link,
                        *parent,
                        moment * slopes[(*row, k)],
                    )?;
                }
            }
            return Ok(ElementLoad {
                energy: self.law.energy(q),
                dissipation: 0.0,
            });
        }
        couple_about(&self.name, state, forces, self.link, self.parent, moment)?;
        // The energy's slope along a coupled coordinate is −slope times the
        // law's: the moment there is −slope times the coordinate's own.
        for (coupled, slope) in &self.coupled {
            if let Coupled::Free { link, parent, .. } = coupled {
                couple_about(&self.name, state, forces, *link, *parent, -slope * moment)?;
            }
        }
        Ok(ElementLoad {
            energy: self.law.energy(q),
            dissipation: 0.0,
        })
    }
}

fn invalid(message: impl Into<String>) -> ArmError {
    ArmError::Hand(message.into())
}

fn vec3(v: &[f64; 3]) -> Vector3<f64> {
    Vector3::new(v[0], v[1], v[2])
}

fn array(v: &Vector3<f64>) -> [f64; 3] {
    [v.x, v.y, v.z]
}

fn matrix(m: &[[f64; 3]; 3]) -> Matrix3<f64> {
    Matrix3::from_fn(|row, column| m[row][column])
}

fn shifted(mass: f64, offset: &Vector3<f64>) -> Matrix3<f64> {
    (Matrix3::identity() * offset.norm_squared() - offset * offset.transpose()) * mass
}

/// The length of a muscle's path in pose `q`.
fn path_length(arm: &Arm, muscle: &str, q: &nalgebra::DVector<f64>) -> Result<f64, ArmError> {
    let unit = arm
        .muscle(muscle)
        .and_then(|index| arm.model.muscles().get(index))
        .ok_or_else(|| invalid(format!("no muscle {muscle}")))?;
    unit.path
        .state(arm.model.skeleton(), q)
        .map(|state| state.length)
        .map_err(|source| ArmError::Path {
            muscle: muscle.into(),
            source,
        })
}

/// Whether an arm definition has the individual digits added.
pub fn has_digits(definition: &ArmDefinition) -> bool {
    definition
        .bodies
        .iter()
        .any(|body| body.name == phalanx(FINGERS[0], "proximal"))
}

impl ArmDefinition {
    /// The same arm with the individual fingers and thumb added (see the
    /// module's notes). The lumped grasp is not added with it: H2 replaces
    /// H1.
    pub fn with_hand(self) -> Result<Self, ArmError> {
        let hand = self
            .hand
            .clone()
            .ok_or_else(|| invalid("the definition has no hand"))?;
        if has_digits(&self) || self.bodies.iter().any(|b| b.name == crate::grasp::FINGERS) {
            return Err(invalid(
                "the digits or the lumped grasp have been added already",
            ));
        }
        let before = Arm::assemble_as_drawn(self.clone(), Tendon::Rigid)?;
        let mut arm = self;
        // The digits leave the hand: the hand keeps the rest of the segment.
        let parts: Vec<&BodyDefinition> = hand.bodies.iter().collect();
        let palm = arm
            .bodies
            .iter_mut()
            .find(|body| body.name == "hand")
            .ok_or_else(|| invalid("the definition has no hand"))?;
        let (whole, centre) = (palm.mass, vec3(&palm.centre_of_mass));
        let moved: f64 = parts.iter().map(|part| part.mass).sum();
        let rest = whole - moved;
        if rest <= 0.0 {
            return Err(invalid("the digits are heavier than the hand"));
        }
        let first_moment: Vector3<f64> = parts
            .iter()
            .map(|part| vec3(&part.centre_of_mass) * part.mass)
            .sum();
        let rest_centre = (centre * whole - first_moment) / rest;
        let mut rest_inertia = matrix(&palm.inertia) - shifted(rest, &(rest_centre - centre));
        for part in &parts {
            rest_inertia -=
                matrix(&part.inertia) + shifted(part.mass, &(vec3(&part.centre_of_mass) - centre));
        }
        if rest_inertia.symmetric_eigenvalues().min() <= 0.0 {
            return Err(invalid("the hand less the digits has no positive inertia"));
        }
        palm.mass = rest;
        palm.centre_of_mass = array(&rest_centre);
        palm.inertia = [0, 1, 2].map(|r| [0, 1, 2].map(|c| rest_inertia[(r, c)]));
        let drawn: Vec<String> = parts.iter().flat_map(|p| p.meshes.clone()).collect();
        palm.meshes.retain(|mesh| !drawn.contains(mesh));
        arm.bodies.extend(hand.bodies.iter().cloned());
        arm.landmarks.extend(hand.landmarks.iter().cloned());

        // The long tendons: each source muscle's points from its first on
        // the hand give way to each tendon's.
        let mut sources: Vec<String> = Vec::new();
        for tendon in &hand.tendons {
            if !sources.contains(&tendon.from) {
                sources.push(tendon.from.clone());
            }
        }
        let mut new_muscles = Vec::new();
        for from in &sources {
            let source = arm
                .muscles
                .iter()
                .find(|m| &m.name == from)
                .cloned()
                .ok_or_else(|| invalid(format!("no muscle {from}")))?;
            let kept = source
                .points
                .iter()
                .position(|point| point.body == "hand")
                .ok_or_else(|| invalid(format!("{from} does not reach the hand")))?;
            if source.wraps.iter().any(|wrap| wrap.after_point >= kept) {
                return Err(invalid(format!(
                    "{from} wraps beyond its first point on the hand"
                )));
            }
            let shares: f64 = hand
                .tendons
                .iter()
                .filter(|t| &t.from == from)
                .map(|t| t.share)
                .sum();
            if (shares - 1.0).abs() > 1e-9 {
                return Err(invalid(format!(
                    "the shares of {from} sum to {shares}, not 1"
                )));
            }
            for tendon in hand.tendons.iter().filter(|t| &t.from == from) {
                let mut muscle = source.clone();
                muscle.name = tendon.name.clone();
                muscle.peak_force = source.peak_force * tendon.share;
                muscle.points.truncate(kept);
                muscle.points.extend(tendon.points.iter().cloned());
                muscle
                    .wraps
                    .extend(tendon.wraps.iter().map(|wrap| WrapDefinition {
                        after_point: wrap.after_point + kept,
                        ..wrap.clone()
                    }));
                muscle.parts = tendon.parts.clone();
                muscle.provenance.extend(tendon.provenance.iter().cloned());
                new_muscles.push((from.clone(), muscle));
            }
            arm.muscles.retain(|m| &m.name != from);
        }
        arm.muscles
            .extend(new_muscles.iter().map(|(_, muscle)| muscle.clone()));
        arm.muscles
            .extend(hand.muscles.iter().map(|m| m.muscle.clone()));

        // A part counted relative to the reference pose (an origin riding
        // on a tendon) adds nothing there.
        let first = Arm::assemble_as_drawn(arm.clone(), Tendon::Rigid)?;
        let q_first = first.reference_pose();
        let mut moved = false;
        for muscle in &mut arm.muscles {
            for part in muscle.parts.iter_mut().filter(|part| part.relative) {
                let path = crate::path_on(&muscle.name, &part.points, &part.wraps, &first.bodies)?;
                let length = path
                    .state(first.model.skeleton(), &q_first)
                    .map_err(|source| ArmError::Path {
                        muscle: muscle.name.clone(),
                        source,
                    })?
                    .length;
                part.offset = -part.share * length;
                moved = true;
            }
        }
        // Each long tendon keeps its fibres' length in the reference pose:
        // its slack length takes up the change of path.
        let after = if moved {
            Arm::assemble_as_drawn(arm.clone(), Tendon::Rigid)?
        } else {
            first
        };
        let (q_before, mut q_after) = (before.reference_pose(), after.reference_pose());
        for (from, muscle) in &new_muscles {
            let change = path_length(&after, &muscle.name, &q_after)?
                - path_length(&before, from, &q_before)?;
            let found = arm
                .muscles
                .iter_mut()
                .find(|m| m.name == muscle.name)
                .ok_or_else(|| invalid(format!("no muscle {}", muscle.name)))?;
            found.tendon_slack_length += change;
            if found.tendon_slack_length <= 0.0 {
                return Err(invalid(format!(
                    "{}'s tendon would be shorter than nothing",
                    muscle.name
                )));
            }
        }
        // The intrinsic muscles: fibres at their optimal length in the
        // middle of the path's range of length over the named coordinate.
        for intrinsic in &hand.muscles {
            let index = after
                .coordinate(&intrinsic.sweep)
                .ok_or_else(|| invalid(format!("no coordinate {}", intrinsic.sweep)))?;
            let [low, high] = after.coordinates[index].range;
            let reference = q_after[index];
            let (mut shortest, mut longest) = (f64::INFINITY, 0.0_f64);
            for step in 0..=40 {
                q_after[index] = low + (high - low) * f64::from(step) / 40.0;
                let length = path_length(&after, &intrinsic.muscle.name, &q_after)?;
                (shortest, longest) = (shortest.min(length), longest.max(length));
            }
            q_after[index] = reference;
            let fibre = intrinsic.muscle.optimal_fibre_length * intrinsic.muscle.pennation.cos();
            let slack = (shortest + longest) / 2.0 - fibre;
            if slack <= 0.0 {
                return Err(invalid(format!(
                    "{}'s path is shorter than its fibres",
                    intrinsic.muscle.name
                )));
            }
            if let Some(found) = arm
                .muscles
                .iter_mut()
                .find(|m| m.name == intrinsic.muscle.name)
            {
                found.tendon_slack_length = slack;
            }
        }
        Ok(arm)
    }
}

/// The link a coordinate turns and that link's parent, in an arm assembled
/// with the digits; `None` when the coordinate is held.
fn link_pair(arm: &Arm, name: &str) -> Result<Option<(usize, usize, usize)>, ArmError> {
    let Some(coordinate) = arm.coordinate(name) else {
        return Ok(None);
    };
    let skeleton = arm.model.skeleton();
    let body = arm
        .definition
        .bodies
        .iter()
        .find(|body| body.joints.iter().any(|j| j.coordinate == name))
        .ok_or_else(|| invalid(format!("no body turns about {name}")))?;
    let step = body
        .joints
        .iter()
        .position(|j| j.coordinate == name)
        .unwrap_or(0);
    let link_of = |link: &str| {
        skeleton
            .link_index(link)
            .ok_or_else(|| invalid(format!("no link {link}")))
    };
    let link = if step + 1 == body.joints.len() {
        link_of(&body.name)?
    } else {
        link_of(&format!("{}:{name}", body.name))?
    };
    let parent = if step == 0 {
        let parent = body.parent.clone().unwrap_or_default();
        arm.body(&parent)
            .map(|found| found.link)
            .ok_or_else(|| invalid(format!("no body {parent}")))?
    } else {
        link_of(&format!(
            "{}:{}",
            body.name,
            body.joints[step - 1].coordinate
        ))?
    };
    if skeleton.coordinate_of(link) != Some(coordinate) {
        return Err(invalid(format!(
            "the link of {name} does not carry its coordinate"
        )));
    }
    Ok(Some((coordinate, link, parent)))
}

/// The joints' passive moments and the digits' ligaments of an arm
/// assembled with the digits.
pub(crate) fn passive_elements(arm: &Arm) -> Result<Vec<Arc<dyn ForceElement>>, ArmError> {
    let Some(hand) = arm.definition.hand.as_ref() else {
        return Ok(Vec::new());
    };
    if !has_digits(&arm.definition) {
        return Ok(Vec::new());
    }
    let mut out: Vec<Arc<dyn ForceElement>> = Vec::new();
    for passive in &hand.passive {
        // A coordinate held (`ArmDefinition::holding`) has no moment.
        let Some((coordinate, link, parent)) = link_pair(arm, &passive.coordinate)? else {
            continue;
        };
        let joint_of = |name: &str| -> Result<Coupled, ArmError> {
            Ok(match link_pair(arm, name)? {
                Some((coordinate, link, parent)) => Coupled::Free {
                    coordinate,
                    link,
                    parent,
                },
                // Held at its reference angle.
                None => Coupled::Held(
                    hand.bodies
                        .iter()
                        .flat_map(|body| &body.joints)
                        .find(|joint| joint.coordinate == name)
                        .map(|joint| joint.reference_angle)
                        .ok_or_else(|| invalid(format!("no coordinate {name}")))?,
                ),
            })
        };
        let mut coupled = Vec::new();
        for coupling in &passive.coupled {
            coupled.push((joint_of(&coupling.coordinate)?, coupling.slope));
        }
        let jcs = match &passive.jcs {
            None => None,
            Some(_) if !coupled.is_empty() => {
                return Err(invalid(format!(
                    "{}: a law of a CMC angle cannot be coupled as well",
                    passive.coordinate
                )))
            }
            Some(jcs) => Some((
                jcs.angles(),
                jcs.angle.index(),
                [
                    joint_of(&jcs.coordinates[0])?,
                    joint_of(&jcs.coordinates[1])?,
                    joint_of(&jcs.coordinates[2])?,
                ],
            )),
        };
        out.push(Arc::new(JointMoment {
            name: format!("{} capsule", passive.coordinate),
            coordinate,
            link,
            parent,
            law: passive.law.clone(),
            coupled,
            jcs,
        }));
    }
    for ligament in &hand.ligaments {
        let path = crate::path_on(
            &ligament.name,
            &ligament.points,
            &ligament.wraps,
            &arm.bodies,
        )?;
        out.push(Arc::new(LigamentBundle {
            name: ligament.name.clone(),
            path,
            law: LigamentLaw::from_linear_stiffness(
                ligament.zero_load_length,
                ligament.stiffness,
                ligament.toe_strain,
            ),
            damping: ligament.damping,
        }));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_passive_law_is_the_negative_slope_of_its_energy() {
        let laws = [
            PassiveLaw::DoubleExponentials {
                fits: vec![
                    [0.001, 0.097, 0.100, 0.032, 19.23, 75.34],
                    [0.006, 0.077, 0.016, 0.081, 17.33, 60.25],
                ],
                shift_deg: 3.0,
            },
            PassiveLaw::Linear {
                stiffness: 0.029,
                rest: 0.4,
                low: -0.2,
                high: 1.6,
                wall: 0.3,
            },
            PassiveLaw::TwoSided {
                rest: 0.1,
                below: 0.66,
                above: 0.44,
                low: -0.43, // off the 0.05 grid: the walls are kinks
                high: 0.67,
                wall_below: 5.2,
                wall_above: 4.0,
            },
        ];
        for law in &laws {
            for step in -10..=40 {
                let q = f64::from(step) * 0.05;
                let h = 1e-6;
                let slope = (law.energy(q + h) - law.energy(q - h)) / (2.0 * h);
                assert!(
                    (slope + law.moment(q)).abs() < 1e-6,
                    "{law:?} at {q}: {slope} against {}",
                    law.moment(q)
                );
            }
        }
    }
}
