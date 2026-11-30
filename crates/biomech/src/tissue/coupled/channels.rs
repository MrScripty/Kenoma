//! Channels in the tissue that hold something pressing on their walls (a
//! vein: neurovascular round 2, `docs/plans/accurate-arm-baseline/reports/
//! neurovascular-volume-2.md`), as terms of the balance.
//!
//! **The room.** A channel runs between bodies; the faces of the bodies'
//! surfaces that border it are its **wall**. Its room `A` (its
//! cross-section, m²) is measured in the frame of a link that carries it (a
//! bone), from a shape where it is known (`room₀`): minus the wall's
//! movement along its normals then, times their areas then, over the
//! channel's length `L`,
//!
//! ```text
//! A(x) = room₀ − (1/L) Σ_faces (a₀ n₀) · (c̄ − c̄₀),
//! ```
//!
//! with `n₀` each face's normal out of its body (into the channel), `a₀` its
//! area and `c̄` the mean of its corners, all in the link's frame. The
//! corners are points embedded in their bodies' cubes, so `A` is affine in
//! the nodes' positions for a given pose: `A = base + Σ gₙ · Rᵀ(xₙ − o)`
//! (`R`, `o` the link's rotation and origin). A body that moves with the
//! link does not change the room; one that moves onto the channel relative
//! to it closes it.
//!
//! **Large wall motion** (neurovascular round 4). The form is the room's
//! first-order change from the shape it was measured in: it holds while the
//! faces' normals and areas stay near their values then. A face that turns
//! (the elbow's channels at 60° of flexion: NV3 section 3) or slides round
//! the channel moves along its old normal without closing anything, and the
//! linear room runs through nought (to −14 times the vein's free lumen).
//! [`WallChannel::rebased`] measures the channel afresh in the present
//! shape, from its present room along the faces' present normals and
//! areas, so that a motion followed in small parts with a re-base between
//! them sums the volume the walls sweep, part by part: a rigid turn of a
//! closed wall about the channel leaves it its room to second order in each
//! part (`tests/tissue_channel_walls.rs`). A room cannot be negative: below
//! nought the walls have met, and a re-base starts from nought.
//!
//! **The term.** What fills the channel stores `L Φ(A)`, with the pressure it
//! puts on the wall `p = −dΦ/dA` and its slope `dp/dA` from the channel's
//! [`ChannelLaw`]. The force on the wall's nodes is `L p R gₙ` (away from the
//! channel where `p > 0`), and the term's second derivative
//! `−L (dp/dA) (R g)(R g)ᵀ` is positive semi-definite wherever the law's
//! pressure falls as the room grows: the term is a consistent part of the
//! minimisation, Newton's tangent included, not a load held from the last
//! balance. A law that holds nothing (`p = 0` while the channel has room)
//! adds nothing.
//!
//! **The ledger.** The term is a stored energy of the tissue's shape and the
//! carrying link's pose, as contact is, and is booked with the contact
//! ([`super::ledger`]): its change along a step is the work of the wall's
//! motion, the rest of the change with the pose the work of the link.
//! Its push on the carrying link is not passed to the skeleton (a vein's
//! push on its bed is a fraction of a newton, judgement).
//!
//! With no channel set ([`CoupledTissue::set_channels`]) nothing here runs and
//! the solves are those of before, bit for bit.

use std::sync::Arc;

use nalgebra::{Matrix3, Vector3};

use super::{lock, CoupledError, CoupledTissue, Group};
use crate::multibody::Kinematics;
use crate::tissue::newton::Factorisation;
use crate::tissue::solid::{Curvature, SolidError};
use crate::tissue::sparse::BlockMatrix;
use crate::tissue::system::EnergyTerm;

/// What fills a channel, per unit of its length, at a room `room` (m²).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ChannelForce {
    /// Energy stored per unit length, J/m.
    pub energy: f64,
    /// The pressure on the wall, Pa (`−dΦ/dA`; positive pushes the wall
    /// away from the channel).
    pub pressure: f64,
    /// `dp/dA`, Pa/m² (not positive for a law the search can minimise).
    pub slope: f64,
}

/// A channel's contents: its stored energy, pressure and slope at a room.
pub trait ChannelLaw: Send + Sync + std::fmt::Debug {
    fn at(&self, room: f64) -> ChannelForce;
}

/// One face of a channel's wall: its body and, for each of its three
/// corners, the nodes the corner is embedded in with their weights.
#[derive(Clone, Debug, PartialEq)]
pub struct WallFace {
    pub body: usize,
    pub corners: [Vec<(usize, f64)>; 3],
}

/// A channel and what fills it (the module description).
#[derive(Clone, Debug)]
pub struct WallChannel {
    /// The channel's length, m.
    pub length: f64,
    /// The link whose frame the room is measured in.
    pub link: usize,
    /// `A = base + Σ g · Rᵀ(x − o)`, m².
    base: f64,
    /// Each wall node (body, node) with its coefficient `g`, in the link's
    /// frame, m.
    wall: Vec<(usize, usize, Vector3<f64>)>,
    /// What fills the channel.
    pub law: Arc<dyn ChannelLaw>,
    /// The wall's faces, for a re-base ([`Self::rebased`]).
    faces: Vec<WallFace>,
}

impl WallChannel {
    /// The channel bordered by `faces`, of length `length`, whose room in
    /// the tissue's present shape, with the skeleton in pose `kinematics`,
    /// is `room` (m²), measured in the frame of `link`, and filled as `law`
    /// says.
    pub fn new(
        tissue: &CoupledTissue,
        kinematics: &Kinematics,
        link: usize,
        length: f64,
        room: f64,
        faces: &[WallFace],
        law: Arc<dyn ChannelLaw>,
    ) -> Result<Self, CoupledError> {
        if !(length.is_finite() && length > 0.0) {
            return Err(CoupledError::NoStiffness {
                what: "a channel's length",
                stiffness: length,
            });
        }
        let rotation = *kinematics.rotation(link)?;
        let origin = *kinematics.origin(link)?;
        let count = tissue.bodies.len();
        let mut wall: Vec<(usize, usize, Vector3<f64>)> = Vec::new();
        let mut at_present = 0.0;
        for face in faces {
            let body = tissue
                .bodies
                .get(face.body)
                .ok_or(CoupledError::UnknownBody {
                    body: face.body,
                    count,
                })?;
            let x = tissue.positions(face.body);
            let mut corner = [Vector3::zeros(); 3];
            for (point, nodes) in corner.iter_mut().zip(&face.corners) {
                for &(node, weight) in nodes {
                    let at = x.get(node).ok_or(CoupledError::UnknownNode {
                        body: face.body,
                        node,
                        count: body.solid.node_count(),
                    })?;
                    *point += at * weight;
                }
            }
            // twice the face's area along its normal, in the link's frame
            let cross =
                rotation.transpose() * (corner[1] - corner[0]).cross(&(corner[2] - corner[0]));
            for nodes in &face.corners {
                for &(node, weight) in nodes {
                    let g = -cross * (weight / (6.0 * length));
                    at_present += g.dot(&(rotation.transpose() * (x[node] - origin)));
                    match wall
                        .iter_mut()
                        .find(|(b, n, _)| *b == face.body && *n == node)
                    {
                        Some((_, _, sum)) => *sum += g,
                        None => wall.push((face.body, node, g)),
                    }
                }
            }
        }
        Ok(Self {
            length,
            link,
            base: room - at_present,
            wall,
            law,
            faces: faces.to_vec(),
        })
    }

    /// The same channel measured afresh in the tissue's present shape with
    /// the skeleton in pose `kinematics`: its room now (not below nought:
    /// walls that have met leave none), measured from here along the faces'
    /// present normals and areas (the module's "Large wall motion").
    pub fn rebased(
        &self,
        tissue: &CoupledTissue,
        kinematics: &Kinematics,
    ) -> Result<Self, CoupledError> {
        let room = self.room(tissue, kinematics)?.max(0.0);
        Self::new(
            tissue,
            kinematics,
            self.link,
            self.length,
            room,
            &self.faces,
            Arc::clone(&self.law),
        )
    }

    /// The bodies the wall lies on.
    pub fn bodies(&self) -> Vec<usize> {
        let mut bodies: Vec<usize> = self.wall.iter().map(|(b, _, _)| *b).collect();
        bodies.sort_unstable();
        bodies.dedup();
        bodies
    }

    /// The channel's room (m²) in the tissue's present shape with the
    /// skeleton in pose `kinematics`: affine in the wall's nodes from the
    /// shape it was measured in ([`Self::new`], [`Self::rebased`]). Below
    /// nought the walls have met (the module's "Large wall motion").
    pub fn room(
        &self,
        tissue: &CoupledTissue,
        kinematics: &Kinematics,
    ) -> Result<f64, CoupledError> {
        let rotation = kinematics.rotation(self.link)?;
        let origin = kinematics.origin(self.link)?;
        let mut room = self.base;
        for &(body, node, g) in &self.wall {
            let x = tissue
                .bodies
                .get(body)
                .map(|_| tissue.positions(body))
                .ok_or(CoupledError::UnknownBody {
                    body,
                    count: tissue.bodies.len(),
                })?;
            let at = x.get(node).ok_or(CoupledError::UnknownNode {
                body,
                node,
                count: x.len(),
            })?;
            room += (rotation * g).dot(&(at - origin));
        }
        Ok(room)
    }
}

/// One channel as a term of a group's system.
pub(super) struct ChannelTerm<'a> {
    /// Each wall node in the group's numbering with `R g`.
    nodes: Vec<(usize, Vector3<f64>)>,
    origin: Vector3<f64>,
    base: f64,
    length: f64,
    law: &'a dyn ChannelLaw,
}

impl ChannelTerm<'_> {
    fn room(&self, x: &[Vector3<f64>]) -> Result<f64, SolidError> {
        let mut room = self.base;
        for &(node, g) in &self.nodes {
            let at = x.get(node).ok_or(SolidError::WrongLength {
                expected: node + 1,
                found: x.len(),
            })?;
            room += g.dot(&(at - self.origin));
        }
        Ok(room)
    }
}

impl EnergyTerm for ChannelTerm<'_> {
    fn accumulate(
        &self,
        x: &[Vector3<f64>],
        gradient: &mut [Vector3<f64>],
        stiffness: Option<&mut BlockMatrix>,
        _curvature: Curvature,
    ) -> Result<f64, SolidError> {
        if gradient.len() < x.len() {
            return Err(SolidError::WrongLength {
                expected: x.len(),
                found: gradient.len(),
            });
        }
        let state = self.law.at(self.room(x)?);
        if state.pressure == 0.0 && state.slope == 0.0 {
            return Ok(self.length * state.energy);
        }
        // dE/dx = L Φ′(A) g = −L p g
        for &(node, g) in &self.nodes {
            gradient[node] -= g * (self.length * state.pressure);
        }
        if let Some(matrix) = stiffness {
            // d²E/dx² = −L p′(A) g gᵀ (A is affine in x): positive
            // semi-definite while p′ ≤ 0, so the same for either curvature
            let k = -self.length * state.slope.min(0.0);
            if k > 0.0 {
                for &(row, a) in &self.nodes {
                    for &(column, b) in &self.nodes {
                        let block: Matrix3<f64> = a * b.transpose() * k;
                        matrix.add(row, column, &block);
                    }
                }
            }
        }
        Ok(self.length * state.energy)
    }

    fn couplings(&self) -> Vec<[usize; 8]> {
        // Every pair of the nodes lies in one group of two of their fours.
        let fours: Vec<[usize; 4]> = self
            .nodes
            .chunks(4)
            .map(|chunk| {
                let mut four = [chunk[0].0; 4];
                for (slot, (node, _)) in four.iter_mut().zip(chunk) {
                    *slot = *node;
                }
                four
            })
            .collect();
        let mut groups = Vec::new();
        for (index, first) in fours.iter().enumerate() {
            for second in &fours[index..] {
                let mut group = [0; 8];
                group[..4].copy_from_slice(first);
                group[4..].copy_from_slice(second);
                groups.push(group);
            }
        }
        groups
    }
}

/// One channel's state in the tissue's present shape.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ChannelReading {
    /// The room, m².
    pub room: f64,
    /// The pressure on the wall, Pa, and the energy stored, J.
    pub pressure: f64,
    pub energy: f64,
}

impl CoupledTissue {
    /// Sets the channels whose contents press on their walls for the
    /// balances and steps that follow (none: take them off). Every channel's
    /// wall must lie in one group of bodies (bodies joined by contact pairs
    /// or ties): its room is one number of all its faces.
    pub fn set_channels(&mut self, channels: Vec<WallChannel>) -> Result<(), CoupledError> {
        for channel in &channels {
            let bodies = channel.bodies();
            let count = self.bodies.len();
            let mut groups = Vec::new();
            for &body in &bodies {
                let (group, _) = *self
                    .place
                    .get(body)
                    .ok_or(CoupledError::UnknownBody { body, count })?;
                groups.push(group);
            }
            groups.dedup();
            if groups.len() > 1 {
                return Err(CoupledError::ChannelAcrossGroups { bodies });
            }
        }
        self.channels = channels;
        for factorisation in &self.factorisations {
            *lock(factorisation) = Factorisation::default();
        }
        Ok(())
    }

    /// The channels set ([`Self::set_channels`]).
    pub fn channels(&self) -> &[WallChannel] {
        &self.channels
    }

    /// Each channel's room, pressure and stored energy in the present shape
    /// with the skeleton in pose `kinematics`, in the order set.
    pub fn channel_readings(
        &self,
        kinematics: &Kinematics,
    ) -> Result<Vec<ChannelReading>, CoupledError> {
        self.channels
            .iter()
            .map(|channel| {
                let room = channel.room(self, kinematics)?;
                let state = channel.law.at(room);
                Ok(ChannelReading {
                    room,
                    pressure: state.pressure,
                    energy: channel.length * state.energy,
                })
            })
            .collect()
    }

    /// The channels whose walls lie in `group`, as terms in pose
    /// `kinematics`.
    pub(super) fn group_channels<'a>(
        &'a self,
        group: &Group,
        kinematics: &Kinematics,
    ) -> Result<Vec<ChannelTerm<'a>>, CoupledError> {
        let mut terms = Vec::new();
        for channel in &self.channels {
            let rotation = kinematics.rotation(channel.link)?;
            let origin = *kinematics.origin(channel.link)?;
            let mut nodes = Vec::with_capacity(channel.wall.len());
            for &(body, node, g) in &channel.wall {
                let Some(slot) = group.bodies.iter().position(|&b| b == body) else {
                    continue;
                };
                nodes.push((group.offsets[slot] + node, rotation * g));
            }
            if nodes.is_empty() {
                continue;
            }
            terms.push(ChannelTerm {
                nodes,
                origin,
                base: channel.base,
                length: channel.length,
                law: channel.law.as_ref(),
            });
        }
        Ok(terms)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A channel that holds `stiffness (free − A)` once closed below `free`.
    #[derive(Debug)]
    struct Spring {
        free: f64,
        stiffness: f64,
    }

    impl ChannelLaw for Spring {
        fn at(&self, room: f64) -> ChannelForce {
            if room >= self.free {
                return ChannelForce::default();
            }
            let closed = self.free - room;
            ChannelForce {
                energy: 0.5 * self.stiffness * closed * closed,
                pressure: self.stiffness * closed,
                slope: -self.stiffness,
            }
        }
    }

    /// The term's gradient is the derivative of its energy and its matrix
    /// the derivative of its gradient (by central differences), and an open
    /// channel adds nothing.
    #[test]
    fn a_channels_force_and_stiffness_are_its_energys_derivatives() -> Result<(), SolidError> {
        let law = Spring {
            free: 2.0e-6,
            stiffness: 4.0e9,
        };
        let term = ChannelTerm {
            nodes: vec![
                (0, Vector3::new(0.0, -4e-5, 1e-5)),
                (2, Vector3::new(3e-5, 2e-5, -1e-5)),
            ],
            origin: Vector3::new(1e-3, 0.0, 0.0),
            base: 1.9e-6,
            length: 5e-3,
            law: &law,
        };
        let x = vec![
            Vector3::new(1e-3, 2e-3, -1e-3),
            Vector3::new(9.0, 9.0, 9.0),
            Vector3::new(-2e-3, 1e-3, 3e-3),
        ];
        let energy = |x: &[Vector3<f64>]| -> Result<f64, SolidError> {
            let mut g = vec![Vector3::zeros(); x.len()];
            term.accumulate(x, &mut g, None, Curvature::Exact)
        };
        let mut gradient = vec![Vector3::zeros(); 3];
        let e0 = term.accumulate(&x, &mut gradient, None, Curvature::Exact)?;
        assert!(e0 > 0.0, "the channel is closed below its free room");
        let h = 1e-7;
        for node in 0..3 {
            for axis in 0..3 {
                let (mut up, mut down) = (x.clone(), x.clone());
                up[node][axis] += h;
                down[node][axis] -= h;
                let numeric = (energy(&up)? - energy(&down)?) / (2.0 * h);
                assert!(
                    (numeric - gradient[node][axis]).abs()
                        < 1e-6 * gradient[node][axis].abs().max(1e-9),
                    "{node} {axis}: {numeric} against {}",
                    gradient[node][axis]
                );
            }
        }
        // the matrix: −L p′ g gᵀ, against the gradient's change
        let block = |a: Vector3<f64>, b: Vector3<f64>| a * b.transpose() * (5e-3 * 4.0e9);
        let mut up = x.clone();
        up[2].x += h;
        let mut g_up = vec![Vector3::zeros(); 3];
        term.accumulate(&up, &mut g_up, None, Curvature::Exact)?;
        let column = (g_up[0] - gradient[0]) / h;
        let expected = block(term.nodes[0].1, term.nodes[1].1)
            .column(0)
            .into_owned();
        assert!(
            (column - expected).norm() < 1e-6 * expected.norm(),
            "{column} against {expected}"
        );
        // open: nothing
        let open = ChannelTerm {
            base: 2.5e-6,
            ..term
        };
        let mut g = vec![Vector3::zeros(); 3];
        assert_eq!(open.accumulate(&x, &mut g, None, Curvature::Exact)?, 0.0);
        assert!(g.iter().all(|v| *v == Vector3::zeros()));
        Ok(())
    }
}
