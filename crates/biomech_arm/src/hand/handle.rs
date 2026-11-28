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
//! longer a factor but the sum of the contacts' forces.

use nalgebra::{DVector, Vector3, Vector6};

use biomech::joint::{ElementError, ElementKind, ElementLoad, ForceElement, SkeletonState};

use super::{phalanx, FINGERS};
use crate::{Arm, ArmError};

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
    /// The whole hand's contact stiffness, N/m.
    pub stiffness: f64,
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
        })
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
    /// Each contact's stiffness, N/m: the hand's shared among them.
    stiffness: f64,
    friction: f64,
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
            contacts,
            friction: handle.friction,
        })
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

    /// Each contact's normal force in a state, newtons.
    pub fn normal_forces(&self, state: &SkeletonState<'_>) -> Result<Vec<f64>, ElementError> {
        Ok(self
            .geometry(state)?
            .iter()
            .map(|(depth, _, _)| self.stiffness * depth.max(0.0))
            .collect())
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
        for ((depth, point, normal), (_, link, _)) in
            self.geometry(state)?.iter().zip(&self.contacts)
        {
            if *depth <= 0.0 {
                continue;
            }
            let push = normal * (self.stiffness * depth);
            energy += 0.5 * self.stiffness * depth * depth;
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
            dissipation: 0.0,
        })
    }
}
