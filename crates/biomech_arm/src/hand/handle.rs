//! The handle held by the individual fingers (hand stage H2b; R22c section
//! 7 steps 2 and 7): the lumped grasp's handle (H1, [`crate::grasp`]) — a
//! cylinder 48 mm across centred at the `grip` landmark, lying along the
//! knuckles' axis — touched by each phalanx's volar pad instead of by one
//! contact on the lumped fingers.
//!
//! A phalanx's pad is the line from its joint to the next (or to the tip),
//! carried a pad's thickness volar of the bone (the hand definition's
//! `handle_pad`, chosen). [`Handle::wrap`] closes every finger onto the
//! handle, one joint after the other from the knuckle, each until a phalanx
//! it moves meets the handle; [`Handle::contacts`] gives each phalanx's
//! nearest point to the handle and the handle's outward normal there.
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

    /// The handle where the closing fingers hold it with the most phalanges
    /// (judgement: the hand settles a handle into the fingers), with that
    /// wrapped pose: slid from its centre towards the knuckles, across the
    /// squeeze and the handle's axis, by up to 30 mm in 1 mm steps (the
    /// least slide of the most contacts within 1 mm). H1's handle is
    /// centred on the `grip` landmark, which suits the lumped fingers' one
    /// contact; the individual phalanges reach round it only nearer the
    /// knuckles.
    pub fn settled(&self, arm: &Arm, q: &DVector<f64>) -> Result<(Self, DVector<f64>), ArmError> {
        let grasp = arm
            .definition
            .grasp
            .as_ref()
            .ok_or_else(|| invalid("the definition has no grasp handle"))?;
        let towards = vec3(&grasp.joint_centre) - self.centre;
        let across = self.normal.cross(&self.axis).normalize();
        let distal = if across.dot(&towards) >= 0.0 {
            across
        } else {
            -across
        };
        let mut best: Option<(usize, Self, DVector<f64>)> = None;
        for step in 0..=30 {
            let mut moved = self.clone();
            moved.centre = self.centre + distal * (1e-3 * f64::from(step));
            let wrapped = moved.wrap(arm, q)?;
            let contacts = moved.contacts(arm, &wrapped)?;
            // A handle the open fingers already pass into is not held.
            if contacts.iter().any(|c| c.gap < -1e-4) {
                continue;
            }
            let count = contacts.iter().filter(|c| c.gap < 1e-3).count();
            if best.as_ref().is_none_or(|(most, _, _)| count > *most) {
                best = Some((count, moved, wrapped));
            }
        }
        best.map(|(_, handle, q)| (handle, q))
            .ok_or_else(|| invalid("no handle position"))
    }

    /// The pose `q` with every finger closed onto the handle, as a hand
    /// closes on a cylinder: a finger's three flexion joints turn together,
    /// each in proportion to the range it has left, until a phalanx meets
    /// the handle; that phalanx's joint and those before it then stop, and
    /// the joints beyond it close one at a time from the nearest, each until
    /// a phalanx it moves meets the handle or it reaches the end of its
    /// range (judgement: the closing of grasp simulators; no measured
    /// posture for this handle was read).
    /// The knuckles' sideways deviation is left as `q` has it.
    pub fn wrap(&self, arm: &Arm, q: &DVector<f64>) -> Result<DVector<f64>, ArmError> {
        let mut q = q.clone();
        for finger in FINGERS {
            let links = chain(finger);
            let index: Vec<usize> = links
                .iter()
                .map(|(_, c)| {
                    arm.coordinate(c)
                        .ok_or_else(|| invalid(format!("no coordinate {c}")))
                })
                .collect::<Result<_, _>>()?;
            let high: Vec<f64> = index.iter().map(|&i| arm.coordinates[i].range[1]).collect();
            let rate: Vec<f64> = index
                .iter()
                .zip(&high)
                .map(|(&i, h)| (h - q[i]).max(0.0))
                .collect();
            let gaps = |q: &DVector<f64>| -> Result<Vec<f64>, ArmError> {
                let contacts = self.contacts(arm, q)?;
                links
                    .iter()
                    .map(|(body, _)| {
                        contacts
                            .iter()
                            .find(|c| &c.body == body)
                            .map(|c| c.gap)
                            .ok_or_else(|| invalid(format!("no contact for {body}")))
                    })
                    .collect()
            };
            // Together (from `first` on) until the first contact, then the
            // joint `first` alone.
            let mut together = true;
            let moved = |q: &DVector<f64>, first: usize, by: f64, together: bool| {
                let mut out = q.clone();
                let last = if together { 3 } else { (first + 1).min(3) };
                for k in first..last {
                    out[index[k]] = (q[index[k]] + rate[k] * by).min(high[k]);
                }
                out
            };
            let touching = |gaps: &[f64], first: usize| (first..3).rev().find(|&k| gaps[k] <= 0.0);
            // The first joint still closing: those before it have stopped.
            let mut first = 0;
            let step = 1.0 / 400.0;
            for _ in 0..4000 {
                if first >= 3 {
                    break;
                }
                if together && (first..3).all(|k| q[index[k]] >= high[k]) {
                    break;
                }
                if !together && q[index[first]] >= high[first] {
                    first += 1;
                    continue;
                }
                let trial = moved(&q, first, step, together);
                if touching(&gaps(&trial)?, first).is_none() {
                    q = trial;
                    continue;
                }
                let (mut open, mut shut) = (0.0, step);
                for _ in 0..40 {
                    let middle = 0.5 * (open + shut);
                    if touching(&gaps(&moved(&q, first, middle, together))?, first).is_some() {
                        shut = middle;
                    } else {
                        open = middle;
                    }
                }
                let link =
                    touching(&gaps(&moved(&q, first, shut, together))?, first).unwrap_or(first);
                q = moved(&q, first, open, together);
                first = link + 1;
                together = false;
            }
        }
        Ok(q)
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
    /// `q` (a wrapped pose, [`Handle::wrap`]).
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
