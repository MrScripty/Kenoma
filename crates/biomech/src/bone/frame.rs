//! The forearm's two bones as a joined frame in torsion (bone round 2).
//!
//! The beam post-processor ([`super::beam`]) twists the ulna and radius side
//! by side, each about its own centre, sharing the torque by their torsion
//! constants: two tubes in parallel. Real forearm bones are joined only at
//! their ends and by the interosseous membrane, and at both ends by pivots
//! (the proximal and distal radioulnar joints) about which the radius turns
//! in pronation. How they carry a torque about the forearm's axis therefore
//! depends on how they are joined. This module answers that with a small
//! finite-element *frame* (beams joined at points): each bone is a row of
//! Euler–Bernoulli beam elements between its stations, with the stations'
//! cortical area, bending second moments and torsion constant; the joints and
//! the membrane are springs or ties between points of the two bones.
//!
//! The result is the twist at the wrist per unit torque about the segment's
//! axis applied to the radius's distal end (the hand rides on the radius),
//! to compare with the parallel tubes' [`parallel_tubes_twist`]; and, for
//! moments about the axis at the nodes, every node's turn and what each
//! bone carries at each node ([`ForearmFrame::respond`]): its torsion, and
//! the bending moments and the forces across and along it by which the
//! pivots make the two bones share a torque (bone round 4). Those are the
//! elements' end forces, which for beam elements loaded only at their
//! nodes are exact.
//!
//! Simplifications, stated: each element is straight along the segment's
//! axis between its stations (the bone's centre line drifts by a few
//! millimetres over a station spacing of 4 mm, which is ignored inside an
//! element; the joints and springs use the true positions); a tie is a stiff
//! penalty spring ([`PENALTY`] times the stiffest element term); small
//! displacements, linear springs.

use nalgebra::{DMatrix, DVector, Vector3};

use super::beam::{BeamSettings, SectionLoad};
use super::section::{BoneSection, SegmentGeometry};
use super::BoneError;

/// Stiffness of a tie over the largest diagonal term of the frame.
pub const PENALTY: f64 = 1e5;

/// Where the radius's turning about its own axis (pronation) is held: in the
/// model the held pronation joint stands for the pronator and supinator
/// muscles, which act along the radius, not at one point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PronationHold {
    /// At the radius's proximal end (supinator, biceps and pronator teres
    /// near the elbow): the radius alone carries the torque to the elbow.
    Proximal,
    /// At its distal end, tied to the ulna (pronator quadratus): the torque
    /// crosses to the ulna at the wrist.
    Distal,
    /// Where the model's pronation joint is (bone round 3): the radius's
    /// node nearest `position` (m along the segment's axis from its origin)
    /// tied in turn to the ulna's node nearest it. The model holds pronation
    /// by a locked joint between the two bones, and its holding moment acts
    /// there. In the arm the joint centre is at the radial head.
    Joint { position: f64 },
}

/// How the radius and ulna are joined. The ulna is clamped at its proximal
/// end in every case: the humero-ulnar joint holds it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Joining {
    /// Both bones clamped proximally and their distal ends rigidly joined:
    /// the stiffest frame the two bones can make.
    RigidEnds,
    /// The anatomy: the radial head held in place (translations; the
    /// annular ligament and the capitulum), free to turn; the distal
    /// radioulnar joint as a transverse spring between the ulnar head and
    /// the radius; the interosseous membrane's central band as two rods
    /// along their lines; pronation held where `hold` says.
    Anatomical {
        /// DRUJ transverse stiffness, N/m, in each direction square to the
        /// axis (`lamas2023` Table 1: 18–24 N/mm, R18d).
        druj: f64,
        /// IOM central band stiffness, N/m, the whole band, split equally
        /// between its proximal and distal parts (`carrillo2020`: 34–44
        /// N/mm on the linear branch, R18d; zero in the toe region).
        membrane: f64,
        hold: PronationHold,
    },
}

/// The central band's two parts: where each attaches, as a fraction of the
/// bone's length from its proximal end (`shiode2024`, full, R18d section
/// 2.1: proximal part radius 64 % / ulna 44 % of length from distal, distal
/// part 53 % / 29 %).
pub const MEMBRANE: [(f64, f64); 2] = [(0.36, 0.56), (0.47, 0.71)];

/// One node: a station of one bone.
#[derive(Clone)]
struct Node {
    position: Vector3<f64>,
    fraction: f64,
    /// EA, the 2×2 second moments in (e1, e2), and GJ at the node.
    axial: f64,
    bending: [[f64; 2]; 2],
    torsion: f64,
}

/// The twist per unit torque of the parallel tubes, as the beam
/// post-processor integrates it (the trapezoid rule over the stations):
/// `∫ dz / (G Σ J)`, rad per N·m.
pub fn parallel_tubes_twist(
    geometry: &SegmentGeometry,
    settings: &BeamSettings,
) -> Result<f64, BoneError> {
    let g = settings.material.shear;
    let count = geometry.stations.len();
    let mut twist = 0.0;
    for (index, station) in geometry.stations.iter().enumerate() {
        let before = geometry.stations[index.saturating_sub(1)].position;
        let after = geometry.stations[(index + 1).min(count - 1)].position;
        let torsion: f64 = station
            .sections
            .iter()
            .flatten()
            .map(|s| s.torsion_constant(settings.torsion))
            .sum();
        if torsion <= 0.0 {
            return Err(BoneError::Singular);
        }
        twist += 0.5 * (after - before) / (g * torsion);
    }
    Ok(twist)
}

fn node_of(
    geometry: &SegmentGeometry,
    position: f64,
    section: &BoneSection,
    settings: &BeamSettings,
) -> Node {
    let offset = section.centre - geometry.origin;
    let m = section.moment();
    Node {
        position: Vector3::new(offset.dot(&geometry.e1), offset.dot(&geometry.e2), position),
        fraction: section.fraction,
        axial: settings.material.longitudinal * section.cortical_area,
        bending: [
            [
                m[(0, 0)] * settings.material.longitudinal,
                m[(0, 1)] * settings.material.longitudinal,
            ],
            [
                m[(1, 0)] * settings.material.longitudinal,
                m[(1, 1)] * settings.material.longitudinal,
            ],
        ],
        torsion: settings.material.shear * section.torsion_constant(settings.torsion),
    }
}

/// The 12×12 stiffness of a straight element along z between two nodes, in
/// the frame (x, y, z) = (e1, e2, axis); degrees of freedom
/// `[u1, θ1, u2, θ2]`, each three components.
fn element(a: &Node, b: &Node) -> DMatrix<f64> {
    let length = b.position.z - a.position.z;
    let mean = |f: &dyn Fn(&Node) -> f64| 0.5 * (f(a) + f(b));
    let ea = mean(&|n| n.axial);
    let gj = mean(&|n| n.torsion);
    let (ixx, ixy, iyy) = (
        mean(&|n| n.bending[0][0]),
        mean(&|n| n.bending[0][1]),
        mean(&|n| n.bending[1][1]),
    );
    let mut k = DMatrix::zeros(12, 12);
    let l = length;
    // Axial (uz) and torsion (θz).
    for (dof, stiffness) in [(2, ea / l), (5, gj / l)] {
        k[(dof, dof)] += stiffness;
        k[(dof + 6, dof + 6)] += stiffness;
        k[(dof, dof + 6)] -= stiffness;
        k[(dof + 6, dof)] -= stiffness;
    }
    // Bending. The displacement along a unit direction w = (cos, sin) in
    // the section plane and the rotation that goes with it: a rotation about
    // z × w turns the axis toward w. For a general (non-principal) section
    // the two planes couple through Ixy; the curvature energy is
    // ½ κᵀ (E I) κ with κ the curvature vector in (x, y), so the element is
    // the plane element with EI replaced by the 2×2 matrix.
    let plane = [
        [
            12.0 / l.powi(3),
            6.0 / l.powi(2),
            -12.0 / l.powi(3),
            6.0 / l.powi(2),
        ],
        [6.0 / l.powi(2), 4.0 / l, -6.0 / l.powi(2), 2.0 / l],
        [
            -12.0 / l.powi(3),
            -6.0 / l.powi(2),
            12.0 / l.powi(3),
            -6.0 / l.powi(2),
        ],
        [6.0 / l.powi(2), 2.0 / l, -6.0 / l.powi(2), 4.0 / l],
    ];
    // Plane x (displacement ux, slope θy = dux/dz) and plane y
    // (displacement uy, slope −θx = duy/dz).
    let dofs = [[0, 4, 6, 10], [1, 3, 7, 9]];
    let signs = [[1.0, 1.0, 1.0, 1.0], [1.0, -1.0, 1.0, -1.0]];
    let ei = [[ixx, ixy], [ixy, iyy]];
    for p in 0..2 {
        for q in 0..2 {
            for i in 0..4 {
                for j in 0..4 {
                    k[(dofs[p][i], dofs[q][j])] +=
                        ei[p][q] * plane[i][j] * signs[p][i] * signs[q][j];
                }
            }
        }
    }
    k
}

/// The ties' stiffnesses: [`PENALTY`] times the largest diagonal term among
/// the translations, and among the rotations (their units differ, so each
/// tie is scaled to the terms it competes with).
fn penalties(k: &DMatrix<f64>) -> (f64, f64) {
    let (mut translation, mut rotation) = (0.0_f64, 0.0_f64);
    for i in 0..k.nrows() {
        if i % 6 < 3 {
            translation = translation.max(k[(i, i)]);
        } else {
            rotation = rotation.max(k[(i, i)]);
        }
    }
    (PENALTY * translation, PENALTY * rotation)
}

/// A frame being assembled: its stiffness and its nodes' first degree of
/// freedom.
struct Frame {
    k: DMatrix<f64>,
}

impl Frame {
    /// A spring of `stiffness` on `Σ cᵢ · qᵢ` for coefficient rows on nodes'
    /// six degrees of freedom: `(first dof, 6 coefficients)`.
    fn spring(&mut self, rows: &[(usize, [f64; 6])], stiffness: f64) {
        for (a, ca) in rows {
            for (b, cb) in rows {
                for (i, ci) in ca.iter().enumerate() {
                    for (j, cj) in cb.iter().enumerate() {
                        self.k[(a + i, b + j)] += stiffness * ci * cj;
                    }
                }
            }
        }
    }

    /// The coefficients of the displacement along `d` of the point
    /// `offset` from a node: `d · (u + θ × o) = d · u + (o × d) · θ`.
    fn point(d: &Vector3<f64>, offset: &Vector3<f64>) -> [f64; 6] {
        let r = offset.cross(d);
        [d.x, d.y, d.z, r.x, r.y, r.z]
    }

    /// The point `at` on node `a` held to the same point on node `b` (or to
    /// the ground) along `d`.
    fn tie_point(
        &mut self,
        a: (usize, &Vector3<f64>),
        b: Option<(usize, &Vector3<f64>)>,
        at: &Vector3<f64>,
        d: &Vector3<f64>,
        stiffness: f64,
    ) {
        let mut rows = vec![(a.0, Self::point(d, &(at - a.1)))];
        if let Some((dof, position)) = b {
            rows.push((dof, Self::point(&-d, &(at - position))));
        }
        self.spring(&rows, stiffness);
    }

    /// Node `a`'s rotation about `d` held to node `b`'s (or the ground's).
    fn tie_turn(&mut self, a: usize, b: Option<usize>, d: &Vector3<f64>, stiffness: f64) {
        let mut rows = vec![(a, [0.0, 0.0, 0.0, d.x, d.y, d.z])];
        if let Some(b) = b {
            rows.push((b, [0.0, 0.0, 0.0, -d.x, -d.y, -d.z]));
        }
        self.spring(&rows, stiffness);
    }
}

/// The forearm frame assembled and factorised once, so that each state's
/// torques cost one back-substitution (bone round 3).
pub struct ForearmFrame {
    lu: nalgebra::linalg::LU<f64, nalgebra::Dyn, nalgebra::Dyn>,
    /// For each member (0 ulna, 1 radius), the station index of each node.
    stations: [Vec<usize>; 2],
    /// Each member's nodes, for the elements' end forces.
    members: [Vec<Node>; 2],
    /// The segment's `e1`, `e2` and axis: the frame's x, y and z.
    basis: [Vector3<f64>; 3],
    first: [usize; 2],
    total: usize,
}

/// How the frame answers a set of moments about the axis
/// ([`ForearmFrame::respond`]).
#[derive(Clone, Debug, PartialEq)]
pub struct FrameResponse {
    /// The rotation about the segment's axis of every node, rad, as
    /// [`ForearmFrame::turns`].
    pub turns: [Vec<f64>; 2],
    /// What each bone carries at each of its nodes, in the segment's frame:
    /// the force and moment the proximal part of that bone exerts on the
    /// part beyond (the convention of [`SectionLoad`]), the moment about
    /// the node (the bone's section centre at that station). At a node the
    /// cut lies just beyond it, so that the loads put on the node itself are
    /// on the proximal side, as the section loads count a station's own
    /// loads (`super::loads`); at the bone's last node the cut lies just
    /// before it. The ties and springs between the bones (the DRUJ, the
    /// membrane, the pronation hold) are not part of either bone: where one
    /// crosses a cut, the two bones' loads there do not add up to the
    /// torque, the spring carrying the rest.
    pub loads: [Vec<SectionLoad>; 2],
}

/// The internal loads of a row of nodes from the frame's solution
/// ([`FrameResponse::loads`]), in the frame's own (x, y, z).
fn member_loads(
    nodes: &[Node],
    first: usize,
    solution: &DVector<f64>,
) -> Vec<(Vector3<f64>, Vector3<f64>)> {
    let ends = |index: usize| -> DVector<f64> {
        let k = element(&nodes[index], &nodes[index + 1]);
        let u = solution.rows(first + 6 * index, 12).into_owned();
        k * u
    };
    let last = nodes.len() - 1;
    (0..nodes.len())
        .map(|node| {
            // K u at an element's ends is what the nodes exert on it: at
            // its proximal end, the bone before the cut on the bone beyond;
            // at its distal end, the reverse of that.
            let (forces, sign, at) = if node < last {
                (ends(node), 1.0, 0)
            } else {
                (ends(node - 1), -1.0, 6)
            };
            (
                Vector3::new(forces[at], forces[at + 1], forces[at + 2]) * sign,
                Vector3::new(forces[at + 3], forces[at + 4], forces[at + 5]) * sign,
            )
        })
        .collect()
}

impl std::fmt::Debug for ForearmFrame {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ForearmFrame")
            .field("stations", &self.stations)
            .field("total", &self.total)
            .finish_non_exhaustive()
    }
}

impl Clone for ForearmFrame {
    fn clone(&self) -> Self {
        Self {
            lu: self.lu.clone(),
            stations: self.stations.clone(),
            members: self.members.clone(),
            basis: self.basis,
            first: self.first,
            total: self.total,
        }
    }
}

impl ForearmFrame {
    /// The frame of `geometry`'s two bones (member 0 the ulna, member 1 the
    /// radius) joined as `joining` says.
    pub fn new(
        geometry: &SegmentGeometry,
        settings: &BeamSettings,
        joining: &Joining,
    ) -> Result<Self, BoneError> {
        let mut stations: [Vec<usize>; 2] = [Vec::new(), Vec::new()];
        let mut members: Vec<Vec<Node>> = vec![Vec::new(), Vec::new()];
        for (member, nodes) in members.iter_mut().enumerate() {
            for (index, station) in geometry.stations.iter().enumerate() {
                if let Some(section) = station.sections.get(member).and_then(Option::as_ref) {
                    stations[member].push(index);
                    nodes.push(node_of(geometry, station.position, section, settings));
                }
            }
        }
        if members.iter().any(|m| m.len() < 2) {
            return Err(BoneError::TooFew);
        }
        let first = [0, 6 * members[0].len()];
        let total = 6 * (members[0].len() + members[1].len());
        let k = assemble(&members, first, total, joining);
        let [ulna, radius]: [Vec<Node>; 2] = members.try_into().map_err(|_| BoneError::TooFew)?;
        Ok(Self {
            lu: k.lu(),
            stations,
            members: [ulna, radius],
            basis: [geometry.e1, geometry.e2, geometry.axis],
            first,
            total,
        })
    }

    /// Station indices at which `member` has a node, proximal first.
    pub fn stations(&self, member: usize) -> &[usize] {
        &self.stations[member]
    }

    /// The rotation about the segment's axis of every node (rad), for
    /// moments about the axis applied at the nodes: `moments[member][node]`,
    /// N·m, in the order of [`Self::stations`]. Returns the same shape.
    pub fn turns(&self, moments: &[Vec<f64>; 2]) -> Result<[Vec<f64>; 2], BoneError> {
        Ok(self.respond(moments)?.turns)
    }

    /// The frame's answer to moments about the axis at the nodes, as
    /// [`Self::turns`] takes them: every node's turn, and what each bone
    /// carries at each node (bone round 4).
    pub fn respond(&self, moments: &[Vec<f64>; 2]) -> Result<FrameResponse, BoneError> {
        let mut load = DVector::zeros(self.total);
        for member in 0..2 {
            if moments[member].len() != self.stations[member].len() {
                return Err(BoneError::WrongLength {
                    expected: self.stations[member].len(),
                    found: moments[member].len(),
                });
            }
            for (node, moment) in moments[member].iter().enumerate() {
                load[self.first[member] + 6 * node + 5] = *moment;
            }
        }
        let solution = self.lu.solve(&load).ok_or(BoneError::Singular)?;
        let turn = |member: usize| -> Vec<f64> {
            (0..self.stations[member].len())
                .map(|node| solution[self.first[member] + 6 * node + 5])
                .collect()
        };
        let [e1, e2, axis] = self.basis;
        let to_segment = |v: &Vector3<f64>| e1 * v.x + e2 * v.y + axis * v.z;
        let carried = |member: usize| -> Vec<SectionLoad> {
            member_loads(&self.members[member], self.first[member], &solution)
                .iter()
                .map(|(force, moment)| SectionLoad {
                    force: to_segment(force),
                    moment: to_segment(moment),
                })
                .collect()
        };
        Ok(FrameResponse {
            turns: [turn(0), turn(1)],
            loads: [carried(0), carried(1)],
        })
    }
}

/// The twist about the segment's axis at the radius's distal end per unit
/// torque about the axis applied there, rad per N·m. Member 0 of
/// `geometry` is the ulna, member 1 the radius.
pub fn forearm_twist(
    geometry: &SegmentGeometry,
    settings: &BeamSettings,
    joining: &Joining,
) -> Result<f64, BoneError> {
    let frame = ForearmFrame::new(geometry, settings, joining)?;
    let mut moments = [
        vec![0.0; frame.stations(0).len()],
        vec![0.0; frame.stations(1).len()],
    ];
    if let Some(last) = moments[1].last_mut() {
        *last = 1.0;
    }
    let turns = frame.turns(&moments)?;
    turns[1].last().copied().ok_or(BoneError::TooFew)
}

/// The frame's stiffness: the elements, then the joints.
fn assemble(
    members: &[Vec<Node>],
    first: [usize; 2],
    total: usize,
    joining: &Joining,
) -> DMatrix<f64> {
    let mut frame = Frame {
        k: DMatrix::zeros(total, total),
    };
    for (member, nodes) in members.iter().enumerate() {
        for (index, pair) in nodes.windows(2).enumerate() {
            let k = element(&pair[0], &pair[1]);
            let at = first[member] + 6 * index;
            for i in 0..12 {
                for j in 0..12 {
                    frame.k[(at + i, at + j)] += k[(i, j)];
                }
            }
        }
    }
    let (big_t, big_r) = penalties(&frame.k);
    let dof = |member: usize, index: usize| first[member] + 6 * index;
    let (ulna, radius) = (&members[0], &members[1]);
    let (u0, un) = (0, ulna.len() - 1);
    let (r0, rn) = (0, radius.len() - 1);
    let axes = [Vector3::x(), Vector3::y(), Vector3::z()];
    // The ulna clamped at the elbow.
    for d in &axes {
        frame.tie_point(
            (dof(0, u0), &ulna[u0].position),
            None,
            &ulna[u0].position,
            d,
            big_t,
        );
        frame.tie_turn(dof(0, u0), None, d, big_r);
    }
    match *joining {
        Joining::RigidEnds => {
            for d in &axes {
                frame.tie_point(
                    (dof(1, r0), &radius[r0].position),
                    None,
                    &radius[r0].position,
                    d,
                    big_t,
                );
                frame.tie_turn(dof(1, r0), None, d, big_r);
                frame.tie_point(
                    (dof(1, rn), &radius[rn].position),
                    Some((dof(0, un), &ulna[un].position)),
                    &radius[rn].position,
                    d,
                    big_t,
                );
                frame.tie_turn(dof(1, rn), Some(dof(0, un)), d, big_r);
            }
        }
        Joining::Anatomical {
            druj,
            membrane,
            hold,
        } => {
            // The radial head: held in place, free to turn.
            for d in &axes {
                frame.tie_point(
                    (dof(1, r0), &radius[r0].position),
                    None,
                    &radius[r0].position,
                    d,
                    big_t,
                );
            }
            // The DRUJ: the ulnar head (the ulna's last node) against the
            // radius's notch, square to the axis.
            for d in &axes[..2] {
                frame.tie_point(
                    (dof(0, un), &ulna[un].position),
                    Some((dof(1, rn), &radius[rn].position)),
                    &ulna[un].position,
                    d,
                    druj,
                );
            }
            // The membrane's two parts along their lines.
            if membrane > 0.0 {
                let nearest = |nodes: &[Node], fraction: f64| {
                    nodes
                        .iter()
                        .enumerate()
                        .min_by(|a, b| {
                            (a.1.fraction - fraction)
                                .abs()
                                .total_cmp(&(b.1.fraction - fraction).abs())
                        })
                        .map_or(0, |(i, _)| i)
                };
                for (on_radius, on_ulna) in MEMBRANE {
                    let (i, j) = (nearest(radius, on_radius), nearest(ulna, on_ulna));
                    let line = ulna[j].position - radius[i].position;
                    let Some(d) = line.try_normalize(1e-9) else {
                        continue;
                    };
                    let rows = [
                        (dof(1, i), Frame::point(&-d, &Vector3::zeros())),
                        (dof(0, j), Frame::point(&d, &Vector3::zeros())),
                    ];
                    frame.spring(&rows, 0.5 * membrane);
                }
            }
            match hold {
                PronationHold::Proximal => frame.tie_turn(dof(1, r0), None, &Vector3::z(), big_r),
                PronationHold::Distal => {
                    frame.tie_turn(dof(1, rn), Some(dof(0, un)), &Vector3::z(), big_r)
                }
                PronationHold::Joint { position } => {
                    let nearest = |nodes: &[Node]| {
                        nodes
                            .iter()
                            .enumerate()
                            .min_by(|a, b| {
                                (a.1.position.z - position)
                                    .abs()
                                    .total_cmp(&(b.1.position.z - position).abs())
                            })
                            .map_or(0, |(i, _)| i)
                    };
                    frame.tie_turn(
                        dof(1, nearest(radius)),
                        Some(dof(0, nearest(ulna))),
                        &Vector3::z(),
                        big_r,
                    );
                }
            }
        }
    }
    frame.k
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node(z: f64, x: f64, ei: f64, gj: f64) -> Node {
        Node {
            position: Vector3::new(x, 0.0, z),
            fraction: 0.0,
            axial: 1e6,
            bending: [[ei, 0.0], [0.0, ei]],
            torsion: gj,
        }
    }

    #[test]
    fn an_element_bends_and_twists_as_the_textbook_says() -> Result<(), BoneError> {
        // A cantilever of one element, clamped at a, loaded at b: tip
        // deflection P L³ / (3 EI), tip slope P L² / (2 EI), twist T L / GJ.
        let (l, ei, gj) = (0.3, 20.0, 9.0);
        let k = element(&node(0.0, 0.0, ei, gj), &node(l, 0.0, ei, gj));
        let free = DMatrix::from_fn(6, 6, |i, j| k[(6 + i, 6 + j)]);
        let lu = free.lu();
        for (force_dof, along, slope_dof, sign) in [(0, 0, 4, 1.0), (1, 1, 3, -1.0)] {
            let mut load = DVector::zeros(6);
            load[force_dof] = 1.0;
            let u = lu.solve(&load).ok_or(BoneError::Singular)?;
            assert!((u[along] - l.powi(3) / (3.0 * ei)).abs() < 1e-12);
            assert!((sign * u[slope_dof] - l.powi(2) / (2.0 * ei)).abs() < 1e-12);
        }
        let mut torque = DVector::zeros(6);
        torque[5] = 1.0;
        let u = lu.solve(&torque).ok_or(BoneError::Singular)?;
        assert!((u[5] - l / gj).abs() < 1e-12);
        Ok(())
    }

    #[test]
    fn two_bars_joined_at_both_ends_twist_as_a_frame() -> Result<(), BoneError> {
        // Two equal bars 2a apart, clamped at z = 0 and joined by a rigid
        // plate at z = L: twisting the plate by φ moves each bar's end a φ
        // sideways with its slope held, so the frame's stiffness is the two
        // bars' torsion plus their bending, 2 GJ/L + 2 · 12 EI a² / L³.
        let (l, a, ei, gj, n) = (0.25, 0.012, 15.0, 4.0, 40);
        let bar = |x: f64| -> Vec<Node> {
            (0..=n)
                .map(|k| node(l * f64::from(k) / f64::from(n), x, ei, gj))
                .collect()
        };
        let members = [bar(-a), bar(a)];
        let per = 6 * (n as usize + 1);
        let mut frame = Frame {
            k: DMatrix::zeros(2 * per, 2 * per),
        };
        for (m, nodes) in members.iter().enumerate() {
            for (index, pair) in nodes.windows(2).enumerate() {
                let k = element(&pair[0], &pair[1]);
                for i in 0..12 {
                    for j in 0..12 {
                        frame.k[(m * per + 6 * index + i, m * per + 6 * index + j)] += k[(i, j)];
                    }
                }
            }
        }
        let (big_t, big_r) = penalties(&frame.k);
        let last = 6 * n as usize;
        for d in [Vector3::x(), Vector3::y(), Vector3::z()] {
            for (m, nodes) in members.iter().enumerate() {
                let p = nodes[0].position;
                frame.tie_point((m * per, &p), None, &p, &d, big_t);
                frame.tie_turn(m * per, None, &d, big_r);
            }
            let (pa, pb) = (
                members[1][n as usize].position,
                members[0][n as usize].position,
            );
            frame.tie_point((per + last, &pa), Some((last, &pb)), &pa, &d, big_t);
            frame.tie_turn(per + last, Some(last), &d, big_r);
        }
        let mut load = DVector::zeros(2 * per);
        load[per + last + 5] = 1.0;
        let u = frame
            .k
            .clone()
            .lu()
            .solve(&load)
            .ok_or(BoneError::Singular)?;
        let want = 1.0 / (2.0 * gj / l + 24.0 * ei * a * a / l.powi(3));
        let found = u[per + last + 5];
        assert!((found / want - 1.0).abs() < 1e-3, "{found} against {want}");
        Ok(())
    }

    #[test]
    fn two_tubes_joined_at_both_ends_bend_as_guided_beams() -> Result<(), BoneError> {
        // Two equal round tubes 2a apart (member 0 at x = −a, member 1 at
        // x = +a), clamped at their first station and joined rigidly at
        // their last: the segment's own path, from meshes to strains. A
        // torque T about the axis on member 1's last node turns the joined
        // ends by φ = T / (2 GJ/L + 24 EI a²/L³). Each tube then twists by
        // φ, carrying GJ φ / L, and its end moves a φ sideways with its
        // slope held: a guided cantilever, whose shear is 12 EI a φ / L³
        // and whose bending moment runs straight from 6 EI a φ / L² at the
        // root to minus that at the end, through zero half-way. At the root
        // the largest bending strain is that moment times the reach over
        // EI, 6 a φ r / L². As parallel tubes the same torque bends neither.
        use super::super::beam::tests::cylinder;
        use super::super::beam::{joined_station_strain, station_strain};
        use super::super::material::CorticalBone;
        use super::super::section::{station_fractions, Member, Torsion, Wall};
        let (r, wall, length, a, torque) = (0.006, 0.002, 0.25, 0.012, 2.0);
        let member = |x: f64| -> Result<Member, BoneError> {
            Ok(Member {
                mesh: cylinder(r, length, x)?,
                wall: Wall::uniform(wall, wall),
            })
        };
        let geometry = SegmentGeometry::new(
            &[member(-a)?, member(a)?],
            &Vector3::z(),
            &station_fractions(40),
        )?;
        let settings = BeamSettings {
            material: CorticalBone::central(),
            torsion: Torsion::Polar,
        };
        let frame = ForearmFrame::new(&geometry, &settings, &Joining::RigidEnds)?;
        let count = geometry.stations.len();
        assert_eq!(frame.stations(0).len(), count);
        assert_eq!(frame.stations(1).len(), count);
        let mut moments = [vec![0.0; count], vec![0.0; count]];
        moments[1][count - 1] = torque;
        let response = frame.respond(&moments)?;

        let section = geometry.stations[0].sections[0]
            .clone()
            .ok_or(BoneError::Singular)?;
        let ei = settings.material.longitudinal * section.moment()[(1, 1)];
        let gj = settings.material.shear * section.torsion_constant(settings.torsion);
        let span = geometry.stations[count - 1].position - geometry.stations[0].position;
        let phi = torque / (2.0 * gj / span + 24.0 * ei * a * a / span.powi(3));
        let (twist, shear, root) = (
            gj * phi / span,
            12.0 * ei * a * phi / span.powi(3),
            6.0 * ei * a * phi / span.powi(2),
        );
        let close = |found: f64, want: f64| (found - want).abs() <= 2e-4 * want.abs();
        assert!(close(response.turns[1][count - 1], phi));
        let middle = count / 2;
        for (member, side) in [(0, -1.0), (1, 1.0)] {
            for (node, load) in response.loads[member].iter().enumerate() {
                // What the bone before the cut exerts on the bone beyond:
                // the torque's share against the turn, the shear against the
                // end's sideways move (+y for the tube at +a).
                assert!(
                    close(load.moment.z, -twist),
                    "{member} {node}: {}",
                    load.moment.z
                );
                assert!(close(load.force.y, -side * shear), "{member} {node}");
                assert!(load.force.x.abs() < 1e-6 * shear && load.force.z.abs() < 1e-6 * shear);
                assert!(load.moment.y.abs() < 1e-6 * root);
            }
            let bending = |node: usize| response.loads[member][node].moment.x;
            assert!(close(bending(0).abs(), root), "{}", bending(0));
            assert!(close(bending(count - 1), -bending(0)));
            assert!(bending(middle).abs() < 1e-6 * root);
        }

        // The strains at the root: the section's load is the torque alone.
        let station = &geometry.stations[0];
        let load = SectionLoad {
            force: Vector3::zeros(),
            moment: -Vector3::z() * torque,
        };
        let own: Vec<Option<SectionLoad>> = response.loads.iter().map(|l| Some(l[0])).collect();
        let joined = joined_station_strain(&geometry, station, &load, &own, &settings)?;
        let tubes = station_strain(&geometry, station, &load, &settings)?;
        let reach = section
            .outline
            .iter()
            .map(|p| p.y.abs())
            .fold(0.0, f64::max);
        let strain = 6.0 * a * phi * reach / span.powi(2);
        let g = settings.material.shear;
        let torsion_shear = |t: f64| t * section.reach() / (g * section.moment().trace());
        let force_shear = 2.0 * shear / (g * section.cortical_area);
        for (joined, tubes) in joined.members.iter().zip(&tubes.members) {
            let (joined, tubes) = (
                joined.ok_or(BoneError::Singular)?,
                tubes.ok_or(BoneError::Singular)?,
            );
            assert!(
                close(joined.tension, strain),
                "{} against {strain}",
                joined.tension
            );
            assert!(close(joined.compression, -strain));
            assert!(tubes.tension.abs() < 1e-12 && tubes.compression.abs() < 1e-12);
            // Each tube's shear: the frame's GJ φ / L in torsion and the
            // shear force's 2 V / (G A_c), against the tubes' half of T.
            assert!(close(joined.shear, torsion_shear(twist) + force_shear));
            assert!(close(tubes.shear, torsion_shear(0.5 * torque)));
        }
        // The shared bending and twist rate are the tubes'.
        assert_eq!(joined.curvature, tubes.curvature);
        assert_eq!(joined.twist_rate, tubes.twist_rate);
        Ok(())
    }
}
