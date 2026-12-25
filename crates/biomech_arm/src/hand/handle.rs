//! The handle held by the individual fingers (hand stage H2b; R22c section
//! 7 steps 2 and 7): the lumped grasp's handle (H1, [`crate::grasp`]) — a
//! cylinder 48 mm across centred at the `grip` landmark, lying along the
//! knuckles' axis — touched by each phalanx's volar pad instead of by one
//! contact on the lumped fingers.
//!
//! A phalanx's pad is the line from its joint to the next (or to the tip),
//! carried a pad's thickness volar of the bone (the hand definition's
//! `handle_pad`, chosen). [`grip_pose`] puts the fingers at the measured
//! grip posture on a cylinder as wide as the handle (hand H2c, in place of
//! H2b's judged closing of the fingers), [`Handle::fitted`] places the
//! handle where it fits their pads best, and [`Handle::contacts`] gives each
//! phalanx's nearest point to the handle and the handle's outward normal
//! there.
//!
//! [`HandleContacts`] is the contact as a force element: at each phalanx
//! touching the handle, a spring along the handle's normal pushing the
//! phalanx out and the hand in, as far as the pad presses into the handle.
//! The grip law's parameters apply per contact: the friction μ at every one,
//! and the whole hand's measured stiffness (27 N/mm, `dong2013`, the palm
//! and the fingers in series) shared equally among the contacts, which act
//! side by side, so that the hand together keeps the measured stiffness.
//! With the contacts explicit, the friction that holds a load is μ times the
//! fingers' normal forces and the palm's equal reaction, `2 μ Σ n`: the
//! hand's wrap round the handle (H1's 1.22 factor, `welcome2004`) is no
//! longer a factor but the sum of the contacts' forces. Since hand H2d the
//! contacts are damped as H1's handle is, the hand's measured damping shared
//! among them as its stiffness is. Since hand H2e they can carry the
//! handle's friction (μ 0.45) as well ([`HandleContacts::with_friction`]):
//! each pad sticks where it lies at the start of a movement and slides at μ
//! times its normal force.
//!
//! [`FingerGrip`] is the grip law's steering on the phalanges (hand H2d,
//! R22c section 7 step 7): the finger joints' angles at which the contacts
//! together push with the squeeze the law plans, each finger with its
//! measured share of it (hand H2f, `kong2005grip`; every contact equally
//! far before), which the controller is given as the fingers' target in
//! place of H1's one grasp angle. [`held_in_hand`] puts an object in that
//! handle: carried half at the palm and half shared among the phalanges
//! that touch it (as H1 carries it half at the palm and half at the
//! fingers' contact; since hand H2f in the fingers' shares), with the
//! contacts added to the model.

use std::sync::Arc;

use nalgebra::{DMatrix, DVector, Vector3, Vector6};

use biomech::joint::{ElementError, ElementKind, ElementLoad, ForceElement, SkeletonState};
use biomech::model::{Model, Tendon};
use biomech::task::Target;

use super::{phalanx, FINGERS};
use crate::definition::ArmDefinition;
use crate::grasp::{GripPlan, GripReflex, HandleDefinition};
use crate::{Arm, ArmError};

/// How near the handle a phalanx's pad must lie, in the measured grip
/// posture on the fitted handle, to touch it (hand H2c; judgement: half the
/// pad's 6 mm of soft tissue, which a grip presses together).
pub const CONTACT_REACH: f64 = 3e-3;

fn invalid(message: impl Into<String>) -> ArmError {
    ArmError::Hand(message.into())
}

fn vec3(v: &[f64; 3]) -> Vector3<f64> {
    Vector3::new(v[0], v[1], v[2])
}

/// The handle in the reference pose (world), carried by the hand.
#[derive(Clone, Debug, PartialEq)]
pub struct Handle {
    pub centre: Vector3<f64>,
    /// Unit, along the knuckles.
    pub axis: Vector3<f64>,
    /// Unit, from the palm towards the fingers across the handle: the
    /// direction a dynamometer measures the squeeze along.
    pub normal: Vector3<f64>,
    pub radius: f64,
    /// The volar soft tissue between a phalanx's bone line and the handle.
    pub pad: f64,
    pub friction: f64,
    /// The whole hand's contact stiffness, N/m, and damping, N·s/m.
    pub stiffness: f64,
    pub damping: f64,
}

/// One phalanx against the handle in a pose (world).
#[derive(Clone, Debug, PartialEq)]
pub struct PhalanxContact {
    pub body: String,
    /// The pad's point nearest the handle's axis.
    pub point: Vector3<f64>,
    /// The handle's outward normal there.
    pub normal: Vector3<f64>,
    /// How far the pad is off the handle (negative: pressed into it).
    pub gap: f64,
}

/// The three phalanges of each finger, from the knuckle, and the
/// coordinate that turns each.
fn chain(finger: &str) -> [(String, String); 3] {
    [
        (phalanx(finger, "proximal"), format!("{finger}_mcp_flexion")),
        (phalanx(finger, "middle"), format!("{finger}_pip_flexion")),
        (phalanx(finger, "distal"), format!("{finger}_dip_flexion")),
    ]
}

impl Handle {
    /// The handle of an arm assembled with the digits: the grasp's handle
    /// and the knuckles' axis, and the hand's pad.
    pub fn of(arm: &Arm) -> Result<Self, ArmError> {
        let grasp = arm
            .definition
            .grasp
            .as_ref()
            .ok_or_else(|| invalid("the definition has no grasp handle"))?;
        let hand = arm
            .definition
            .hand
            .as_ref()
            .ok_or_else(|| invalid("the definition has no hand"))?;
        let handle = &grasp.handle;
        Ok(Self {
            centre: vec3(&handle.centre),
            axis: vec3(&grasp.joint.axis).normalize(),
            normal: vec3(&handle.normal).normalize(),
            radius: handle.radius,
            pad: hand.handle_pad,
            friction: handle.friction,
            stiffness: handle.stiffness,
            damping: handle.damping,
        })
    }

    /// The handle as the grip law reads it (hand H2d): `base`'s (the
    /// lumped grasp's) with this handle's centre and squeeze direction, and
    /// no wrap factor, the contacts being explicit.
    pub fn definition(&self, base: &HandleDefinition) -> HandleDefinition {
        HandleDefinition {
            centre: [self.centre.x, self.centre.y, self.centre.z],
            normal: [self.normal.x, self.normal.y, self.normal.z],
            radius: self.radius,
            friction: self.friction,
            wrap: 1.0,
            stiffness: self.stiffness,
            damping: self.damping,
            ..base.clone()
        }
    }

    /// A phalanx's pad in pose `q`: its two ends (world).
    fn pad_line(
        &self,
        arm: &Arm,
        kinematics: &biomech::multibody::Kinematics,
        body: &str,
    ) -> Result<(Vector3<f64>, Vector3<f64>), ArmError> {
        let found = arm
            .body(body)
            .ok_or_else(|| invalid(format!("no body {body}")))?;
        let start = *kinematics.origin(found.link)?;
        // The next joint's centre, or the tip.
        let (end, axis) = match next(body) {
            Some(child) => {
                let child = arm
                    .body(&child)
                    .ok_or_else(|| invalid(format!("no body {child}")))?;
                let axis = arm
                    .model
                    .skeleton()
                    .joint_axis(kinematics, child.link)?
                    .ok_or_else(|| invalid("a fixed finger joint"))?;
                (*kinematics.origin(child.link)?, axis)
            }
            None => {
                let finger = body.trim_end_matches("_distal");
                let mark = arm
                    .definition
                    .landmarks
                    .iter()
                    .find(|m| m.name == format!("{finger}_tip"))
                    .ok_or_else(|| invalid(format!("no tip on {finger}")))?;
                let axis = arm
                    .model
                    .skeleton()
                    .joint_axis(kinematics, found.link)?
                    .ok_or_else(|| invalid("a fixed finger joint"))?;
                (arm.carried(found, &vec3(&mark.at), kinematics)?, axis)
            }
        };
        let along = (end - start).normalize();
        let volar = axis.cross(&along).normalize() * self.pad;
        Ok((start + volar, end + volar))
    }

    /// Each finger phalanx's nearest point to the handle in pose `q`.
    pub fn contacts(&self, arm: &Arm, q: &DVector<f64>) -> Result<Vec<PhalanxContact>, ArmError> {
        let kinematics = arm.model.skeleton().kinematics(q)?;
        let hand = arm
            .body("hand")
            .ok_or_else(|| invalid("the arm has no hand"))?;
        let centre = arm.carried(hand, &self.centre, &kinematics)?;
        let axis = kinematics.rotation(hand.link)? * self.axis;
        let mut out = Vec::new();
        for finger in FINGERS {
            for (body, _) in chain(finger) {
                let (a, b) = self.pad_line(arm, &kinematics, &body)?;
                let point = nearest_to_line(&a, &b, &centre, &axis);
                let radial = (point - centre) - axis * axis.dot(&(point - centre));
                let distance = radial.norm();
                out.push(PhalanxContact {
                    body,
                    point,
                    normal: radial / distance.max(f64::EPSILON),
                    gap: distance - self.radius,
                });
            }
        }
        Ok(out)
    }
}

/// The pose `q` with every finger at the measured grip posture of the hand
/// definition (hand H2c: flexion of the MCP, PIP and DIP measured gripping
/// cylinders, interpolated to the handle's diameter by the builder), the
/// knuckles undeviated.
pub fn grip_pose(arm: &Arm, q: &DVector<f64>) -> Result<DVector<f64>, ArmError> {
    let posture = arm
        .definition
        .hand
        .as_ref()
        .and_then(|hand| hand.grip_posture.as_ref())
        .ok_or_else(|| invalid("the hand has no measured grip posture"))?;
    let mut q = q.clone();
    for finger in &posture.fingers {
        for (joint, angle) in [
            ("mcp_flexion", finger.mcp_flexion),
            ("mcp_deviation", 0.0),
            ("pip_flexion", finger.pip_flexion),
            ("dip_flexion", finger.dip_flexion),
        ] {
            let name = format!("{}_{joint}", finger.finger);
            let index = arm
                .coordinate(&name)
                .ok_or_else(|| invalid(format!("no coordinate {name}")))?;
            q[index] = angle;
        }
    }
    Ok(q)
}

impl Handle {
    /// The handle placed where it best fits the fingers' pads in pose `q`
    /// (hand H2c): the least squares of the twelve finger phalanges' gaps,
    /// by Gauss–Newton on the handle's place across its axis and its axis's
    /// direction (a power grip holds the handle obliquely across the palm),
    /// with the fitted gaps. The diameter is the handle's and the posture
    /// the measured one, so the gaps the fit leaves are where the model's
    /// finger geometry and the measured posture disagree. The squeeze's
    /// direction stays square to the axis.
    pub fn fitted(&self, arm: &Arm, q: &DVector<f64>) -> Result<(Self, Vec<f64>), ArmError> {
        let gaps = |handle: &Self| -> Result<Vec<f64>, ArmError> {
            Ok(handle.contacts(arm, q)?.iter().map(|c| c.gap).collect())
        };
        // The handle moved by `p`: across its axis along its squeeze and
        // square to it (metres), and turned about those two directions.
        let moved = |handle: &Self, p: &[f64; 4]| -> Self {
            let across = handle.normal.cross(&handle.axis).normalize();
            let turn = nalgebra::Rotation3::from_scaled_axis(handle.normal * p[2] + across * p[3]);
            let mut out = handle.clone();
            out.centre += handle.normal * p[0] + across * p[1];
            out.axis = (turn * handle.axis).normalize();
            let normal = turn * handle.normal;
            out.normal = (normal - out.axis * out.axis.dot(&normal)).normalize();
            out
        };
        let mut handle = self.clone();
        let h = 1e-6;
        for _ in 0..100 {
            let r = gaps(&handle)?;
            let mut jac = nalgebra::DMatrix::zeros(r.len(), 4);
            for k in 0..4 {
                let mut p = [0.0; 4];
                p[k] = h;
                for (i, g) in gaps(&moved(&handle, &p))?.iter().enumerate() {
                    jac[(i, k)] = (g - r[i]) / h;
                }
            }
            let residual = DVector::from_vec(r);
            let normal = jac.transpose() * &jac + nalgebra::DMatrix::identity(4, 4) * 1e-12;
            let step = normal
                .lu()
                .solve(&(-(jac.transpose() * residual)))
                .ok_or_else(|| invalid("the handle's fit is singular"))?;
            // At most 2 mm and 2° a step.
            let largest = (step[0].abs().max(step[1].abs()) / 0.002)
                .max(step[2].abs().max(step[3].abs()) / 2.0_f64.to_radians());
            let scale = (1.0 / largest).min(1.0);
            handle = moved(
                &handle,
                &[step[0], step[1], step[2], step[3]].map(|s| s * scale),
            );
            if step.norm() < 1e-9 {
                break;
            }
        }
        let fitted = gaps(&handle)?;
        Ok((handle, fitted))
    }
}

/// How deep a pad closed onto the handle may lie in it (hand round H2u;
/// judged: a hundredth of a millimetre, far below the pad's 6 mm and above
/// the closing's rounding).
pub const CLOSED_TOLERANCE: f64 = 1e-5;

/// The step in which a joint is closed from the open end of its range
/// before the touch is found by bisection (hand round H2u; judged: a
/// degree, finer than any pad's sweep across the handle).
const CLOSING_STEP: f64 = 0.017_453_292_519_943_295;

impl Handle {
    /// One phalanx's pad against the handle in pose `q` (as
    /// [`Handle::contacts`] gives it), and whether it lies on the handle's
    /// far half along the squeeze.
    fn pad_contact(
        &self,
        arm: &Arm,
        q: &DVector<f64>,
        body: &str,
    ) -> Result<(PhalanxContact, bool), ArmError> {
        let kinematics = arm.model.skeleton().kinematics(q)?;
        let hand = arm
            .body("hand")
            .ok_or_else(|| invalid("the arm has no hand"))?;
        let centre = arm.carried(hand, &self.centre, &kinematics)?;
        let rotation = kinematics.rotation(hand.link)?;
        let axis = rotation * self.axis;
        let squeeze = rotation * self.normal;
        let (a, b) = self.pad_line(arm, &kinematics, body)?;
        let point = nearest_to_line(&a, &b, &centre, &axis);
        let radial = (point - centre) - axis * axis.dot(&(point - centre));
        let distance = radial.norm();
        let normal = radial / distance.max(f64::EPSILON);
        let far = normal.dot(&squeeze) > 0.0;
        Ok((
            PhalanxContact {
                body: body.to_string(),
                point,
                normal,
                gap: distance - self.radius,
            },
            far,
        ))
    }

    /// Whether `body`'s pad touches or presses into the handle in pose `q`;
    /// with `far_half` only on the half beyond the axis along the squeeze
    /// (a two-bar dynamometer's moving bar: the near half is the space
    /// between the bars, which holds nothing). Also the pad's gap.
    fn pad_touches(
        &self,
        arm: &Arm,
        q: &DVector<f64>,
        body: &str,
        far_half: bool,
    ) -> Result<(bool, f64), ArmError> {
        let (contact, far) = self.pad_contact(arm, q, body)?;
        Ok((contact.gap <= 0.0 && (far || !far_half), contact.gap))
    }

    /// Hand round H2u: coordinate `coordinate` (a finger joint's flexion)
    /// closed from the open end of its measured range until `body`'s pad
    /// first touches the handle ([`Handle::pad_touches`]), every other
    /// coordinate as in `q`: the angle, or `None` when the pad already
    /// touches with the joint fully open, when no angle in the range brings
    /// it onto the handle, or when it meets the handle more than
    /// [`CLOSED_TOLERANCE`] deep (a two-bar handle's edge).
    pub fn closed_joint(
        &self,
        arm: &Arm,
        q: &DVector<f64>,
        coordinate: usize,
        body: &str,
        far_half: bool,
    ) -> Result<Option<f64>, ArmError> {
        let [low, high] = arm.coordinates[coordinate].range;
        let mut probe = q.clone();
        let mut touches = |angle: f64| -> Result<(bool, f64), ArmError> {
            probe[coordinate] = angle;
            self.pad_touches(arm, &probe, body, far_half)
        };
        if touches(low)?.0 {
            return Ok(None);
        }
        let mut open = low;
        let mut shut = None;
        while open < high {
            let next = (open + CLOSING_STEP).min(high);
            if touches(next)?.0 {
                shut = Some(next);
                break;
            }
            open = next;
        }
        let Some(mut shut) = shut else {
            return Ok(None);
        };
        for _ in 0..60 {
            let middle = 0.5 * (open + shut);
            if touches(middle)?.0 {
                shut = middle;
            } else {
                open = middle;
            }
        }
        let (_, gap) = touches(shut)?;
        Ok((gap >= -CLOSED_TOLERANCE).then_some(shut))
    }

    /// Hand round H2u: finger `finger` in pose `q` with its knuckle at
    /// `mcp` (radians of flexion, undeviated), then its PIP and its DIP
    /// each closed from the open end of its measured range until its
    /// phalanx's pad touches the handle ([`Handle::closed_joint`]): the
    /// finger wrapped round the handle, its middle and distal pads on it.
    /// `None` when the knuckle lies outside its measured range, when the
    /// PIP's or the DIP's range cannot bring its pad onto the handle, or
    /// when the proximal pad then presses into the handle more than
    /// [`CLOSED_TOLERANCE`] (with `far_half`, on the moving bar's half).
    pub fn close_finger(
        &self,
        arm: &Arm,
        q: &DVector<f64>,
        finger: &str,
        mcp: f64,
        far_half: bool,
    ) -> Result<Option<DVector<f64>>, ArmError> {
        let coordinate = |joint: &str| -> Result<usize, ArmError> {
            let name = format!("{finger}_{joint}");
            arm.coordinate(&name)
                .ok_or_else(|| invalid(format!("no coordinate {name}")))
        };
        let knuckle = coordinate("mcp_flexion")?;
        let [low, high] = arm.coordinates[knuckle].range;
        if !(low..=high).contains(&mcp) {
            return Ok(None);
        }
        let mut out = q.clone();
        out[knuckle] = mcp;
        out[coordinate("mcp_deviation")?] = 0.0;
        for (joint, bone) in [("pip_flexion", "middle"), ("dip_flexion", "distal")] {
            let c = coordinate(joint)?;
            match self.closed_joint(arm, &out, c, &phalanx(finger, bone), far_half)? {
                Some(angle) => out[c] = angle,
                None => return Ok(None),
            }
        }
        let (contact, far) = self.pad_contact(arm, &out, &phalanx(finger, "proximal"))?;
        if contact.gap < -CLOSED_TOLERANCE && (far || !far_half) {
            return Ok(None);
        }
        Ok(Some(out))
    }
}

/// The body after a finger phalanx, if any.
fn next(body: &str) -> Option<String> {
    for finger in FINGERS {
        if body == phalanx(finger, "proximal") {
            return Some(phalanx(finger, "middle"));
        }
        if body == phalanx(finger, "middle") {
            return Some(phalanx(finger, "distal"));
        }
    }
    None
}

/// The point of the segment `a`–`b` nearest the line through `c` along the
/// unit vector `axis`.
fn nearest_to_line(
    a: &Vector3<f64>,
    b: &Vector3<f64>,
    c: &Vector3<f64>,
    axis: &Vector3<f64>,
) -> Vector3<f64> {
    let flat = |v: Vector3<f64>| v - axis * axis.dot(&v);
    let (p, d) = (flat(a - c), flat(b - a));
    let length = d.norm_squared();
    let s = if length <= f64::EPSILON {
        0.0
    } else {
        (-p.dot(&d) / length).clamp(0.0, 1.0)
    };
    a + (b - a) * s
}

/// A contact's depth into the handle, world point and outward normal.
type Touch = (f64, Vector3<f64>, Vector3<f64>);

/// The handle's contacts with the phalanges as a force element (see the
/// module's notes): one spring per phalanx that touched the handle in the
/// pose it was made in, at that phalanx's pad point, along the handle's
/// normal.
#[derive(Clone, Debug)]
pub struct HandleContacts {
    name: String,
    hand: usize,
    /// In the hand's frame.
    centre: Vector3<f64>,
    axis: Vector3<f64>,
    radius: f64,
    /// Each contact's link and point in that link's frame.
    contacts: Vec<(String, usize, Vector3<f64>)>,
    /// Each contact's stiffness, N/m, and damping, N·s/m: the hand's shared
    /// among them.
    stiffness: f64,
    damping: f64,
    friction: f64,
    /// Hand H2e: where each pad stuck to the handle, in the hand's frame
    /// (`None`: the contacts push along the normal only, as before).
    anchors: Option<Vec<Vector3<f64>>>,
}

impl HandleContacts {
    /// The contacts of the phalanges within `reach` of the handle in pose
    /// `q` (the grip posture, [`grip_pose`], on the handle placed by
    /// [`Handle::fitted`]).
    pub fn new(arm: &Arm, handle: &Handle, q: &DVector<f64>, reach: f64) -> Result<Self, ArmError> {
        let kinematics = arm.model.skeleton().kinematics(q)?;
        let hand = arm
            .body("hand")
            .ok_or_else(|| invalid("the arm has no hand"))?;
        let mut contacts = Vec::new();
        for found in handle.contacts(arm, q)? {
            if found.gap > reach {
                continue;
            }
            let body = arm
                .body(&found.body)
                .ok_or_else(|| invalid(format!("no body {}", found.body)))?;
            let local = kinematics.rotation(body.link)?.transpose()
                * (found.point - kinematics.origin(body.link)?);
            contacts.push((found.body.clone(), body.link, local));
        }
        if contacts.is_empty() {
            return Err(invalid("no phalanx touches the handle"));
        }
        Ok(Self {
            name: "handle on the phalanges".into(),
            hand: hand.link,
            centre: handle.centre - hand.reference_origin,
            axis: handle.axis,
            radius: handle.radius,
            stiffness: handle.stiffness / contacts.len() as f64,
            damping: handle.damping / contacts.len() as f64,
            contacts,
            friction: handle.friction,
            anchors: None,
        })
    }

    /// The contacts with friction (hand H2e): each pad sticks to the
    /// handle where it lies in pose `touching` (the fingers just touching,
    /// [`FingerGrip::closed`] at no squeeze), and is held there by a
    /// tangential spring and damper as stiff as the normal ones (judgement:
    /// no measured tangential stiffness of the finger pads on a handle was
    /// read), up to the friction μ times its normal force, beyond which it
    /// slides at that force (Coulomb). The stuck point is not moved by a
    /// slide (the law has no memory), so it holds for the small slides of a
    /// held grip.
    pub fn with_friction(mut self, arm: &Arm, touching: &DVector<f64>) -> Result<Self, ArmError> {
        let kinematics = arm.model.skeleton().kinematics(touching)?;
        let rotation = kinematics.rotation(self.hand)?.transpose();
        let origin = *kinematics.origin(self.hand)?;
        let anchors = self
            .contacts
            .iter()
            .map(|(_, link, local)| -> Result<Vector3<f64>, ArmError> {
                Ok(rotation * (kinematics.point(*link, local)? - origin))
            })
            .collect::<Result<Vec<_>, _>>()?;
        self.anchors = Some(anchors);
        Ok(self)
    }

    /// Whether the contacts carry friction ([`Self::with_friction`]).
    pub fn has_friction(&self) -> bool {
        self.anchors.is_some()
    }

    /// Each contact's body, link and point in that link's frame.
    pub fn points(&self) -> &[(String, usize, Vector3<f64>)] {
        &self.contacts
    }

    /// Each contact's depth into the handle in pose `q`, metres (negative
    /// off it).
    pub fn depths(&self, arm: &Arm, q: &DVector<f64>) -> Result<Vec<f64>, ArmError> {
        let skeleton = arm.model.skeleton();
        let kinematics = skeleton.kinematics(q)?;
        let state = SkeletonState {
            skeleton,
            q,
            kinematics: &kinematics,
            motion: None,
        };
        Ok(self
            .geometry(&state)
            .map_err(|error| invalid(error.to_string()))?
            .iter()
            .map(|(depth, _, _)| *depth)
            .collect())
    }

    /// The phalanges in contact, in order.
    pub fn bodies(&self) -> Vec<&str> {
        self.contacts
            .iter()
            .map(|(body, _, _)| body.as_str())
            .collect()
    }

    /// Each contact's stiffness, N/m.
    pub fn stiffness_each(&self) -> f64 {
        self.stiffness
    }

    /// Each contact's depth into the handle, world point and outward normal.
    fn geometry(&self, state: &SkeletonState<'_>) -> Result<Vec<Touch>, ElementError> {
        let kinematics = state.kinematics;
        let centre = kinematics.point(self.hand, &self.centre)?;
        let axis = kinematics.rotation(self.hand)? * self.axis;
        self.contacts
            .iter()
            .map(|(_, link, local)| {
                let point = kinematics.point(*link, local)?;
                let radial = (point - centre) - axis * axis.dot(&(point - centre));
                let distance = radial.norm();
                Ok((
                    self.radius - distance,
                    point,
                    radial / distance.max(f64::EPSILON),
                ))
            })
            .collect()
    }

    /// How fast each contact presses into the handle in a state, m/s: the
    /// phalanx's pad point's speed towards the handle's axis against the
    /// hand's at the same point (zero at rest).
    fn rates(
        &self,
        state: &SkeletonState<'_>,
        touches: &[Touch],
    ) -> Result<Vec<f64>, ElementError> {
        Ok(self
            .slides(state, touches)?
            .iter()
            .zip(touches)
            .map(|(relative, (_, _, normal))| -normal.dot(relative))
            .collect())
    }

    /// Each pad point's velocity against the handle's at the same point,
    /// m/s (zero at rest).
    fn slides(
        &self,
        state: &SkeletonState<'_>,
        touches: &[Touch],
    ) -> Result<Vec<Vector3<f64>>, ElementError> {
        let Some((_, velocities)) = state.motion else {
            return Ok(vec![Vector3::zeros(); touches.len()]);
        };
        let kinematics = state.kinematics;
        let hand_rotation = kinematics.rotation(self.hand)?.transpose();
        let hand_origin = *kinematics.origin(self.hand)?;
        touches
            .iter()
            .zip(&self.contacts)
            .map(|((_, point, _), (_, link, local))| {
                let on_hand = hand_rotation * (point - hand_origin);
                Ok(velocities.point(*link, local)? - velocities.point(self.hand, &on_hand)?)
            })
            .collect()
    }

    /// Each contact's friction force on its phalanx, world, newtons, for
    /// normal forces `normals`, and whether the pad sticks (zero and
    /// sticking without friction): the stuck pad's tangential spring and
    /// damper, at most μ times the normal force.
    fn frictions(
        &self,
        state: &SkeletonState<'_>,
        touches: &[Touch],
        normals: &[f64],
    ) -> Result<Vec<(Vector3<f64>, bool)>, ElementError> {
        let Some(anchors) = &self.anchors else {
            return Ok(vec![(Vector3::zeros(), true); touches.len()]);
        };
        let slides = self.slides(state, touches)?;
        touches
            .iter()
            .zip(anchors)
            .zip(slides.iter().zip(normals))
            .map(|(((_, point, normal), anchor), (slide, n))| {
                let stuck_at = state.kinematics.point(self.hand, anchor)?;
                let tangent = |v: Vector3<f64>| v - normal * normal.dot(&v);
                let force =
                    -(tangent(point - stuck_at) * self.stiffness + tangent(*slide) * self.damping);
                let limit = self.friction * n;
                Ok(if force.norm() <= limit {
                    (force, true)
                } else {
                    (force * (limit / force.norm()), false)
                })
            })
            .collect()
    }

    /// A contact's normal force at `depth` pressing in at `rate`: the
    /// spring and its damper, never pulling.
    fn force(&self, depth: f64, rate: f64) -> f64 {
        if depth <= 0.0 {
            return 0.0;
        }
        (self.stiffness * depth + self.damping * rate).max(0.0)
    }

    /// Each contact's normal force in a state, newtons.
    pub fn normal_forces(&self, state: &SkeletonState<'_>) -> Result<Vec<f64>, ElementError> {
        let touches = self.geometry(state)?;
        let rates = self.rates(state, &touches)?;
        Ok(touches
            .iter()
            .zip(&rates)
            .map(|((depth, _, _), rate)| self.force(*depth, *rate))
            .collect())
    }

    /// The whole hand's stiffness, N/m: the contacts' together.
    pub fn stiffness(&self) -> f64 {
        self.stiffness * self.contacts.len() as f64
    }

    /// How many times over the contacts' normal forces `normals` hold a
    /// load whose part across the squeeze is `across` and along it
    /// `along`: the friction at the phalanges and the palm's equal
    /// reaction, `2 μ (Σ n − |along| / 2) / across` (the grip law's safety
    /// margin, R19b, with the contacts explicit).
    pub fn contact_margin(&self, normals: &[f64], across: f64, along: f64) -> f64 {
        let total: f64 = normals.iter().sum();
        2.0 * self.friction * (total - along.abs() / 2.0) / across
    }

    /// The fingers' summed normal force that holds such a load at the
    /// edge of slipping: `across / (2 μ) + |along| / 2`.
    pub fn needed_squeeze(&self, across: f64, along: f64) -> f64 {
        across / (2.0 * self.friction) + along.abs() / 2.0
    }
}

impl ForceElement for HandleContacts {
    fn name(&self) -> &str {
        &self.name
    }

    fn kind(&self) -> ElementKind {
        ElementKind::Contact
    }

    /// The fingers must be pressed onto the handle: the controller has to
    /// know that it pushes them open.
    fn counted_by_controller(&self) -> bool {
        true
    }

    fn apply(
        &self,
        state: &SkeletonState<'_>,
        forces: &mut [Vector6<f64>],
    ) -> Result<ElementLoad, ElementError> {
        let mut energy = 0.0;
        let mut dissipation = 0.0;
        let touches = self.geometry(state)?;
        let rates = self.rates(state, &touches)?;
        let normals: Vec<f64> = touches
            .iter()
            .zip(&rates)
            .map(|((depth, _, _), rate)| self.force(*depth, *rate))
            .collect();
        let frictions = self.frictions(state, &touches, &normals)?;
        let slides = self.slides(state, &touches)?;
        for ((((depth, point, normal), (_, link, _)), rate), ((friction, stuck), slide)) in touches
            .iter()
            .zip(&self.contacts)
            .zip(&rates)
            .zip(frictions.iter().zip(&slides))
        {
            if *depth <= 0.0 {
                continue;
            }
            let force = self.force(*depth, *rate);
            energy += 0.5 * self.stiffness * depth * depth;
            if force > 0.0 {
                dissipation += (force - self.stiffness * depth) * rate;
            }
            // The friction's spring stores energy while the pad sticks
            // (approximately: its damper's part is counted with it); a
            // sliding pad's friction dissipates.
            if *stuck {
                let along = friction.norm();
                energy += 0.5 * along * along / self.stiffness.max(f64::EPSILON);
            } else {
                dissipation -= friction.dot(slide);
            }
            let push = normal * force + friction;
            for (on, along) in [(*link, push), (self.hand, -push)] {
                let applied = state.kinematics.force_on_link(on, &along, point)?;
                let total = forces.get_mut(on).ok_or(ElementError::UnknownLink {
                    element: self.name.clone(),
                    link: on,
                })?;
                *total += applied;
            }
        }
        Ok(ElementLoad {
            energy,
            dissipation,
        })
    }
}

/// Each contact's finger, among [`FINGERS`].
fn finger_of(body: &str) -> Result<&'static str, ArmError> {
    FINGERS
        .iter()
        .copied()
        .find(|finger| chain(finger).iter().any(|(name, _)| name == body))
        .ok_or_else(|| invalid(format!("{body} is not a finger phalanx")))
}

/// Each finger's measured share of a power grip (hand H2f; the hand
/// definition's grip posture, `share`, from `kong2005grip`), renormalised
/// over the fingers that touch the handle: `(finger, share)` in the order
/// of [`FINGERS`]. `None` when the definition has no shares.
fn finger_shares(
    arm: &Arm,
    contacts: &HandleContacts,
) -> Result<Option<Vec<(&'static str, f64)>>, ArmError> {
    let Some(fingers) = arm
        .definition
        .hand
        .as_ref()
        .and_then(|hand| hand.grip_posture.as_ref())
        .map(|posture| posture.fingers.as_slice())
    else {
        return Ok(None);
    };
    if fingers.is_empty() || fingers.iter().any(|f| f.share.is_none()) {
        return Ok(None);
    }
    let touching: Vec<&str> = contacts
        .points()
        .iter()
        .map(|(body, _, _)| finger_of(body))
        .collect::<Result<_, _>>()?;
    let mut out = Vec::new();
    for finger in FINGERS {
        if touching.contains(&finger) {
            let share = fingers
                .iter()
                .find(|f| f.finger == finger)
                .and_then(|f| f.share)
                .ok_or_else(|| invalid(format!("no grip share for the {finger} finger")))?;
            out.push((finger, share));
        }
    }
    let total: f64 = out.iter().map(|(_, s)| s).sum();
    if total <= 0.0 {
        return Err(invalid("the grip shares sum to nothing"));
    }
    Ok(Some(out.into_iter().map(|(f, s)| (f, s / total)).collect()))
}

/// Each contact's share of the fingers' squeeze (hand H2f), summing to 1:
/// its finger's measured share ([`finger_shares`]) split equally among the
/// finger's phalanges that touch (judgement: the measured phalanx shares are
/// pooled over the fingers, see [`FingerGrip`]); equal shares when the
/// definition has none. [`held_in_hand`] shares the object's finger half so.
pub fn contact_shares(arm: &Arm, contacts: &HandleContacts) -> Result<Vec<f64>, ArmError> {
    let count = contacts.points().len();
    let Some(shares) = finger_shares(arm, contacts)? else {
        return Ok(vec![1.0 / count as f64; count]);
    };
    let fingers: Vec<&str> = contacts
        .points()
        .iter()
        .map(|(body, _, _)| finger_of(body))
        .collect::<Result<_, _>>()?;
    fingers
        .iter()
        .map(|finger| {
            let share = shares
                .iter()
                .find(|(f, _)| f == finger)
                .map(|(_, s)| *s)
                .ok_or_else(|| invalid(format!("no grip share for the {finger} finger")))?;
            let on = fingers.iter().filter(|f| *f == finger).count() as f64;
            Ok(share / on)
        })
        .collect()
}

/// The grip law's steering on the phalanges (hand H2d; see the module's
/// notes): the flexion of each touching phalanx's own joint (the MCP, PIP or
/// DIP), all the other coordinates as in the grip posture, at which the
/// contacts together push with the squeeze the law plans.
///
/// Since hand H2f each finger pushes with its measured share of the squeeze
/// (`kong2005grip`, [`finger_shares`]; the lead's decision), where hand H2d
/// pressed every contact equally far, which gave the little finger a quarter
/// of the squeeze against a measured eighth. Within a finger the phalanges
/// close by least change from the pose before (judgement), so the finger's
/// force falls on its phalanges as its geometry gives. Pressing each phalanx
/// in the same table's phalanx shares (pooled over the fingers) was tried:
/// the middle finger's distal pad cannot press its share beyond a squeeze of
/// about 45 N by its own joint, its pad line turning past the handle. With
/// no shares in the definition, every contact presses equally far.
///
/// From the pose in which every contact just touches, the angles are found
/// by Newton's method on a table of squeezes ([`SQUEEZE_STEP`] apart up to
/// [`SQUEEZE_TABLE`]), each from the last, and steered between by cubic
/// Hermite interpolation, so that the angles, their rates and their
/// accelerations are continuous. Hand H2d's straight line through no depth
/// and 1 mm missed the 8.5 kg curl's 155 N by a fifth.
#[derive(Clone, Debug)]
pub struct FingerGrip {
    coordinates: Vec<usize>,
    /// Each contact's finger's share of the squeeze over its touching
    /// phalanges ([`contact_shares`]).
    shares: Vec<f64>,
    /// The steered angles at squeezes `SQUEEZE_STEP` apart from none, and
    /// their slopes (radians per newton) there.
    angles: Vec<Vec<f64>>,
    slopes: Vec<Vec<f64>>,
}

/// The spacing of [`FingerGrip`]'s table of squeezes, newtons.
pub const SQUEEZE_STEP: f64 = 10.0;
/// The largest squeeze in [`FingerGrip`]'s table, newtons (beyond it the
/// last interval's cubic is extended): the curl's planned squeeze reaches
/// about 160 N, and the fingers can hold about 300 N.
pub const SQUEEZE_TABLE: f64 = 300.0;

/// How closely [`FingerGrip`]'s table meets its targets: a contact's depth,
/// metres, and a finger's force, newtons.
const DEPTH_TOLERANCE: f64 = 1e-9;
const FORCE_TOLERANCE: f64 = 1e-4;

impl FingerGrip {
    /// The steering for `contacts` on `arm`, from the grip posture `q`.
    pub fn new(arm: &Arm, contacts: &HandleContacts, q: &DVector<f64>) -> Result<Self, ArmError> {
        let mut coordinates = Vec::new();
        for (body, _, _) in contacts.points() {
            let coordinate = FINGERS
                .iter()
                .flat_map(|finger| chain(finger))
                .find(|(name, _)| name == body)
                .map(|(_, coordinate)| coordinate)
                .ok_or_else(|| invalid(format!("{body} is not a finger phalanx")))?;
            let index = arm
                .coordinate(&coordinate)
                .ok_or_else(|| invalid(format!("{coordinate} is held")))?;
            if coordinates.contains(&index) {
                return Err(invalid(format!("two contacts on {body}")));
            }
            coordinates.push(index);
        }
        let shares = contact_shares(arm, contacts)?;
        let fingers: Vec<&str> = contacts
            .points()
            .iter()
            .map(|(body, _, _)| finger_of(body))
            .collect::<Result<_, _>>()?;
        let n = coordinates.len();
        let each = contacts.stiffness_each();
        // The residuals at `pose` for a squeeze: each contact's depth less
        // its share's, with no finger shares; each finger's force less its
        // share's otherwise (`None`: the contacts just touching).
        let groups = finger_shares(arm, contacts)?;
        let residual = |pose: &DVector<f64>, squeeze: Option<f64>| -> Result<Vec<f64>, ArmError> {
            let depths = contacts.depths(arm, pose)?;
            Ok(match (&groups, squeeze) {
                (Some(groups), Some(squeeze)) => groups
                    .iter()
                    .map(|(finger, share)| {
                        let pushed: f64 = depths
                            .iter()
                            .zip(&fingers)
                            .filter(|(_, f)| *f == finger)
                            .map(|(d, _)| each * d.max(0.0))
                            .sum();
                        pushed - share * squeeze
                    })
                    .collect(),
                (_, squeeze) => {
                    let squeeze = squeeze.unwrap_or(0.0);
                    depths
                        .iter()
                        .zip(&shares)
                        .map(|(d, s)| d - s * squeeze / each)
                        .collect()
                }
            })
        };
        // Newton's method, least change where the residuals are fewer than
        // the coordinates (the minimum-norm step).
        let solve = |from: &DVector<f64>, squeeze: Option<f64>| -> Result<DVector<f64>, ArmError> {
            let tolerance = match (&groups, squeeze) {
                (Some(_), Some(_)) => FORCE_TOLERANCE,
                _ => DEPTH_TOLERANCE,
            };
            let mut pose = from.clone();
            let mut worst = f64::INFINITY;
            for _ in 0..50 {
                let miss = residual(&pose, squeeze)?;
                worst = miss.iter().fold(0.0, |w: f64, m| w.max(m.abs()));
                if worst < tolerance {
                    return Ok(pose);
                }
                let h = 1e-7;
                let mut jac = DMatrix::zeros(miss.len(), n);
                for (k, &c) in coordinates.iter().enumerate() {
                    let mut moved = pose.clone();
                    moved[c] += h;
                    for (i, r) in residual(&moved, squeeze)?.iter().enumerate() {
                        jac[(i, k)] = (r - miss[i]) / h;
                    }
                }
                let wanted = -DVector::from_vec(miss);
                let step = if jac.nrows() == n {
                    jac.lu().solve(&wanted)
                } else {
                    (&jac * jac.transpose())
                        .lu()
                        .solve(&wanted)
                        .map(|y| jac.transpose() * y)
                }
                .ok_or_else(|| invalid("the fingers cannot press the handle as shared"))?;
                for (k, &c) in coordinates.iter().enumerate() {
                    pose[c] += step[k];
                }
            }
            Err(invalid(format!(
                "the fingers' pressing did not converge ({worst:.3e} off)"
            )))
        };
        let nodes = (SQUEEZE_TABLE / SQUEEZE_STEP).round() as usize;
        let mut angles = Vec::with_capacity(nodes + 1);
        let mut pose = solve(q, None)?;
        angles.push(coordinates.iter().map(|&c| pose[c]).collect::<Vec<f64>>());
        for k in 1..=nodes {
            let squeeze = k as f64 * SQUEEZE_STEP;
            pose = solve(&pose, Some(squeeze))
                .map_err(|error| invalid(format!("at a squeeze of {squeeze:.0} N: {error}")))?;
            angles.push(coordinates.iter().map(|&c| pose[c]).collect::<Vec<f64>>());
        }
        // Slopes by central differences (one-sided at the ends).
        let slopes = (0..=nodes)
            .map(|k| {
                let (a, b) = (k.saturating_sub(1), (k + 1).min(nodes));
                (0..n)
                    .map(|i| (angles[b][i] - angles[a][i]) / ((b - a) as f64 * SQUEEZE_STEP))
                    .collect()
            })
            .collect();
        Ok(Self {
            coordinates,
            shares,
            angles,
            slopes,
        })
    }

    /// Each contact's share of the squeeze ([`contact_shares`]), in the
    /// contacts' order.
    pub fn shares(&self) -> &[f64] {
        &self.shares
    }

    /// The steered coordinates, in the contacts' order.
    pub fn coordinates(&self) -> &[usize] {
        &self.coordinates
    }

    /// The steered angles at a squeeze of `squeeze` newtons, with their
    /// first and second derivatives by the squeeze (cubic Hermite on the
    /// table; at no squeeze or less, the angles at none, unchanging).
    pub fn angles_at(&self, squeeze: f64) -> Vec<(f64, f64, f64)> {
        let last = self.angles.len() - 1;
        let s = squeeze.max(0.0) / SQUEEZE_STEP;
        let j = (s.floor() as usize).min(last - 1);
        let u = s - j as f64;
        let h = SQUEEZE_STEP;
        let basis = [
            2.0 * u.powi(3) - 3.0 * u * u + 1.0,
            u.powi(3) - 2.0 * u * u + u,
            -2.0 * u.powi(3) + 3.0 * u * u,
            u.powi(3) - u * u,
        ];
        let first = [
            6.0 * u * u - 6.0 * u,
            3.0 * u * u - 4.0 * u + 1.0,
            -6.0 * u * u + 6.0 * u,
            3.0 * u * u - 2.0 * u,
        ];
        let second = [
            12.0 * u - 6.0,
            6.0 * u - 4.0,
            -12.0 * u + 6.0,
            6.0 * u - 2.0,
        ];
        (0..self.coordinates.len())
            .map(|i| {
                if squeeze <= 0.0 {
                    return (self.angles[0][i], 0.0, 0.0);
                }
                let values = [
                    self.angles[j][i],
                    h * self.slopes[j][i],
                    self.angles[j + 1][i],
                    h * self.slopes[j + 1][i],
                ];
                let dot = |w: &[f64; 4]| -> f64 { w.iter().zip(&values).map(|(a, b)| a * b).sum() };
                (dot(&basis), dot(&first) / h, dot(&second) / (h * h))
            })
            .collect()
    }

    /// `q` with the fingers closed on the handle to squeeze it with
    /// `squeeze` newtons.
    pub fn closed(&self, q: &DVector<f64>, squeeze: f64) -> DVector<f64> {
        let mut out = q.clone();
        for (&c, (angle, _, _)) in self.coordinates.iter().zip(self.angles_at(squeeze)) {
            out[c] = angle;
        }
        out
    }

    /// Sets the fingers' coordinates of `target` to the angles, speeds and
    /// accelerations at which the contacts push with the squeeze `plan`
    /// wants at `time` ([`GripPlan::wanted_with_rates`]), as
    /// [`GripPlan::steer`] does for H1's grasp coordinate.
    pub fn steer(
        &self,
        plan: &GripPlan,
        target: &mut Target,
        time: f64,
        reflex: Option<&GripReflex>,
    ) -> Result<(), ArmError> {
        let (n, dn, ddn) = plan.wanted_with_rates(time, reflex);
        for (&c, (angle, slope, curve)) in self.coordinates.iter().zip(self.angles_at(n)) {
            for (vector, value) in [
                (&mut target.q, angle),
                (&mut target.qd, slope * dn),
                (&mut target.qdd, curve * dn * dn + slope * ddn),
            ] {
                let slot = vector
                    .get_mut(c)
                    .ok_or_else(|| invalid("the target has no finger coordinate"))?;
                *slot = value;
            }
        }
        Ok(())
    }
}

/// An object held in the phalanges' handle ([`held_in_hand`]).
#[derive(Clone)]
pub struct HeldInHand {
    /// The arm, with the object's mass and the handle's contacts.
    pub arm: Arm,
    /// The handle where it fits the grip posture's pads.
    pub handle: Handle,
    pub contacts: HandleContacts,
    pub grip: FingerGrip,
    /// The grip posture the contacts were found in (the definition's
    /// reference pose otherwise).
    pub posture: DVector<f64>,
    /// The arm's model before the contacts were added.
    bare: Model,
}

impl HeldInHand {
    /// The contacts given friction (hand H2e, [`HandleContacts::with_friction`]),
    /// the pads stuck where they lie in pose `settled` (the start of a
    /// movement, the grip already pressed: judgement, the pads having
    /// settled on the handle as the grip formed), in the arm's model too.
    pub fn with_friction_at(mut self, settled: &DVector<f64>) -> Result<Self, ArmError> {
        self.contacts = self.contacts.with_friction(&self.arm, settled)?;
        self.arm.model = self.bare.clone().with_elements(vec![
            Arc::new(self.contacts.clone()) as Arc<dyn ForceElement>
        ]);
        Ok(self)
    }
}

/// `definition`, which has the digits ([`ArmDefinition::with_hand`]),
/// holding an object of `mass` kilograms in the handle (hand H2d; see the
/// module's notes): the fingers at the measured grip posture ([`grip_pose`])
/// on the handle fitted to their pads ([`Handle::fitted`]); the phalanges
/// within [`CONTACT_REACH`] of it touch it; the object carried half at the
/// palm's contact (the handle's surface on the palm's side) and half shared
/// among those phalanges' contact points as the squeeze is (hand H2f,
/// [`contact_shares`]; judgement: the object bears where the fingers press
/// it; equally before); and the contacts, which the controller counts,
/// added to the model.
pub fn held_in_hand(
    definition: ArmDefinition,
    mass: f64,
    tendon: Tendon,
) -> Result<HeldInHand, ArmError> {
    // The object is placed on the arm as the atlas draws it, which is where
    // the definition's own points are.
    let bare = Arm::assemble_as_drawn(definition.clone(), tendon)?;
    let posture = grip_pose(&bare, &bare.reference_pose())?;
    let (handle, _) = Handle::of(&bare)?.fitted(&bare, &posture)?;
    let found = HandleContacts::new(&bare, &handle, &posture, CONTACT_REACH)?;
    // The contact points in the reference pose (world), where the
    // definition's masses are placed.
    let reference = bare.model.skeleton().kinematics(&bare.reference_pose())?;
    let mut loaded = definition;
    let palm = handle.centre - handle.normal * handle.radius;
    loaded = loaded.carrying_at("hand", &palm, mass / 2.0)?;
    let shares = contact_shares(&bare, &found)?;
    for ((body, link, local), share) in found.points().iter().zip(&shares) {
        let at = reference.point(*link, local)?;
        loaded = loaded.carrying_at(body, &at, mass / 2.0 * share)?;
    }
    let mut arm = Arm::assemble(loaded, tendon)?;
    let contacts = HandleContacts::new(&arm, &handle, &posture, CONTACT_REACH)?;
    let grip = FingerGrip::new(&arm, &contacts, &posture)?;
    let bare = arm.model.clone();
    arm.model = arm
        .model
        .clone()
        .with_elements(vec![Arc::new(contacts.clone()) as Arc<dyn ForceElement>]);
    Ok(HeldInHand {
        arm,
        handle,
        contacts,
        grip,
        posture,
        bare,
    })
}
