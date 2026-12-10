//! Contact between two deformable bodies against the other body's deformed
//! surface as drawn: its triangles, each vertex carried by the other body's
//! lattice.
//!
//! # Why
//!
//! [`super::surface_contact`] reads the other body B from a smooth surface
//! reconstructed over a radius of 6 to 9 mm. On the atlas's surfaces of the
//! flexors on the front of the upper arm that reconstruction misreads the
//! depth of points inside B by 1 to 4.5 mm where B tapers or curves within
//! its radius (the tapering lower end of the short head of biceps, the upper
//! end of brachialis), and its gradient grows without bound where the
//! normals within the radius nearly cancel (the measurement
//! `measure_how_the_smooth_surfaces_read_each_other` of
//! `biomech_arm/tests/tissue_muscles.rs`). Overlap is judged on the
//! triangles themselves ([`super::overlap`]), so a contact that is to keep
//! it within a millimetre has to read the same triangles.
//!
//! # The distance
//!
//! For a point `x` of body A, `p` is the point of B's deformed surface
//! closest to `x` ([`crate::geometry::bvh::Bvh::closest_point_within`]),
//! and the signed distance is `g = s |x − p|`, with `s` negative where `x`
//! lies inside B. The side is read from the winding number of B's closed
//! deformed surface ([`crate::geometry::winding`]), as the measure of
//! overlap reads it. (It was read from the normal of the closest feature,
//! angle-weighted round a vertex: in the eighth round, settling the arm's
//! nine bodies, points of the lateral head of triceps a cube from the
//! medial head were read as 8 mm inside it.) The normal of the feature `p`
//! lies on (a triangle's own normal inside a triangle, the sum of the two
//! triangles' normals on an edge, the angle-weighted sum round a vertex)
//! gives the direction only for a point on the surface itself. Only points within
//! [`MeshContact::reach`] of B are looked at: a point deeper in B than half
//! B's thickness would be read against B's far side.
//!
//! The distance is continuous wherever the closest point is unique. Its
//! gradient with respect to `x` is the unit vector `s (x − p)/|x − p|`; with
//! respect to the three corners of the triangle `p` lies on it is minus that
//! vector times each corner's barycentric weight (the closest point moves
//! with the triangle; how it slides along the triangle does not change the
//! distance to first order). That gradient changes direction, but not
//! size, where a point inside B crosses from being closest to one triangle
//! to being closest to another: the force on the point keeps its size and
//! turns by the angle between the two triangles. No point can lie inside B
//! and outside it at once, so unlike [`super::surface_contact`] nothing
//! fades.
//!
//! # Energy and forces
//!
//! The energy is that of [`super::contact`] with a pressure `λ` carried by
//! each point (the augmented Lagrangian, as for contact with bone; none
//! gives the plain penalty): `A (p² − λ²) / 2k` with `p = max(0, λ − k g)`,
//! `g` the gap beyond the offset. Its gradient is exact with respect to A's
//! point and B's three corners, carried to the nodes of the lattices by
//! their weights. The stiffness given to the search is the Gauss–Newton part
//! `k A ∇g ∇gᵀ`. Action equals reaction: the force on B's corners sums to
//! minus the force on A's point.
//!
//! # Held planes
//!
//! Against the triangles themselves the force on a point inside B turns
//! where its closest feature changes, so the energy has creases, and a
//! search whose answer lies on a crease cannot bring the force there below
//! the jump (round seven: settling the front muscles crawled with 0.1–0.2 N
//! left after 400 iterations; the triceps stopped with no step down). With
//! [`MeshContact::frozen`] each point is held instead against the plane
//! through the point of B it was closest to when the planes were taken
//! ([`MeshContact::freeze`]): the triangle, the place on it and the
//! direction are fixed, so the gap is linear in the nodes, the energy has
//! no crease, and its Gauss–Newton stiffness is its exact second derivative.
//! Where the planes are taken they give the same energy and forces as the
//! triangles (`tests/tissue_mesh_contact.rs`). The tissue takes them at the
//! start of every solve and again, with the pressures, after each balance
//! ([`super::coupled::CoupledTissue::pair_planes`]), until no point lies
//! deeper in B than the tolerance by B's triangles themselves: the
//! sequence NIKE3D's manual describes for its augmented Lagrangian (an
//! equilibrium is found, the constraint updated, the step repeated;
//! `nike3d-manual-1995`, p. 2-8), with the plane taken again at each
//! repetition. A plane keeps its pressure while the point stays closest to
//! the same triangle; a point whose closest triangle has changed keeps, as
//! well as its new plane, the old one that still carries pressure ([`MeshContact::freeze`]).
//! Held against one face of an edge of B at a time, a point of the long
//! head of biceps in the 2 kg curl was pushed out through one face into the
//! region of the other and back with every update (0.76 and 0.50 mm deep
//! in turn), so that most steps used every update allowed.
//!
//! # Which points press
//!
//! The overlap of two bodies is judged at the vertices of A's surface and
//! at the chord centres of its triangles, the mean of their three deformed
//! vertices ([`super::overlap`]). The point of the lattice at which a
//! triangle's reference centre is embedded ([`ContactSurface::with_triangle_centres`])
//! drifts from that chord as the cubes deform: on the atlas arm, 1.66 mm at
//! the triangle where the measure found the long head of biceps 1.80 mm in
//! brachialis while the contact's own points were 0.52 mm in. The points
//! that press are therefore the vertices and the chord centres
//! ([`SampleSurface::with_chord_centres`]), each centre carried by the 24
//! nodes of its three vertices.
//!
//! # What it does on the atlas arm
//!
//! Measured on 8 mm cubes, relaxed, in the atlas pose
//! (`biomech_arm/tests/tissue_muscles.rs`, `measure_overlap_in_the_atlas_pose`
//! with `TISSUE_CONTACT=mesh`), with the penalty of
//! `biomech_arm::tissue_arm::pair_penalty` (1.25e9 Pa/m) and held planes:
//! the two heads of biceps with brachialis settle in six stages in 70 s,
//! deepest overlap by the independent measure 0.38 mm, and 0.17 mm after
//! the relaxed elbow is turned on to 20° a degree at a time; the three
//! heads of triceps settle to 0.03 mm and turn to 20° with 0.06 mm; all
//! nine bodies with their 20 neighbouring pairs settle in 584 s, deepest
//! overlap 0.30 mm (`TISSUE_TURN=20` with `measure_overlap_in_the_atlas_pose`).
//! Two things had to be got right for that: each pressure is updated from
//! the gap against the plane the point was held by in the balance found
//! ([`MeshContact::held_gaps`]; updated from the gap against the triangles
//! instead, it handed points pressures they had not pushed with, and one
//! degree of turning drove points of the front muscles 8 mm into each
//! other), and the side is read from the winding number (above).

use std::collections::HashMap;

use nalgebra::{Matrix3, Vector3};

use super::contact::{ContactPoint, ContactSettings, ContactSurface};
use super::solid::{Curvature, SolidError};
use super::sparse::BlockMatrix;
use super::system::EnergyTerm;
use crate::geometry::mesh::TriangleMesh;
use crate::geometry::winding::WindingTree;

/// Barycentric weights below this count as zero when the side is read: the
/// closest point then lies on an edge or at a vertex.
const ON_FEATURE: f64 = 1e-9;

/// A point this close to the other body's surface, in metres, is read
/// against the normal of its closest feature rather than the winding
/// number, which is not defined on the surface itself.
const ON_SURFACE: f64 = 1e-9;

/// The surface of the body that is pressed on, as the system's nodes carry
/// it, with which triangles meet at each edge and vertex.
#[derive(Clone, Debug)]
pub struct CarriedMesh {
    /// Each vertex: the eight nodes that carry it and their weights (the
    /// area is not used).
    pub vertices: Vec<ContactPoint>,
    /// Triangles, outward by the right-hand rule.
    pub triangles: Vec<[u32; 3]>,
    /// The triangles on each edge, keyed by its two vertices in increasing
    /// order.
    edges: HashMap<(u32, u32), Vec<usize>>,
    /// The triangles round each vertex.
    around: Vec<Vec<usize>>,
}

impl CarriedMesh {
    pub fn new(vertices: Vec<ContactPoint>, triangles: Vec<[u32; 3]>) -> Self {
        let mut edges: HashMap<(u32, u32), Vec<usize>> = HashMap::new();
        let mut around = vec![Vec::new(); vertices.len()];
        for (index, triangle) in triangles.iter().enumerate() {
            for corner in 0..3 {
                let (a, b) = (triangle[corner], triangle[(corner + 1) % 3]);
                edges.entry((a.min(b), a.max(b))).or_default().push(index);
                if let Some(list) = around.get_mut(a as usize) {
                    list.push(index);
                }
            }
        }
        Self {
            vertices,
            triangles,
            edges,
            around,
        }
    }

    /// The surface with the system's nodes at `x`, ready for closest-point
    /// queries; `None` where it cannot be built (no triangles).
    fn place(&self, x: &[Vector3<f64>]) -> Option<Placed> {
        let positions: Vec<Vector3<f64>> = self
            .vertices
            .iter()
            .map(|vertex| vertex.position(x))
            .collect();
        let mesh = TriangleMesh::new(positions.clone(), self.triangles.clone()).ok()?;
        let tree = WindingTree::new(&mesh).ok()?;
        let normals = self
            .triangles
            .iter()
            .map(|triangle| {
                let [a, b, c] = triangle.map(|v| positions[v as usize]);
                (b - a)
                    .cross(&(c - a))
                    .try_normalize(0.0)
                    .unwrap_or_else(Vector3::zeros)
            })
            .collect();
        Some(Placed {
            positions,
            normals,
            tree,
        })
    }

    /// The outward normal used to read the side of a point whose closest
    /// point on triangle `triangle` has barycentric weights `weights`; see
    /// the module description.
    fn side_normal(&self, placed: &Placed, triangle: usize, weights: [f64; 3]) -> Vector3<f64> {
        let corners = self.triangles[triangle];
        let on: Vec<usize> = (0..3).filter(|&k| weights[k] > ON_FEATURE).collect();
        match on.as_slice() {
            [a, b] => {
                let (p, q) = (corners[*a], corners[*b]);
                self.edges
                    .get(&(p.min(q), p.max(q)))
                    .map_or(placed.normals[triangle], |faces| {
                        faces.iter().map(|&face| placed.normals[face]).sum()
                    })
            }
            [a] => {
                let vertex = corners[*a];
                self.around
                    .get(vertex as usize)
                    .map_or(placed.normals[triangle], |faces| {
                        faces
                            .iter()
                            .map(|&face| {
                                placed.normals[face]
                                    * corner_angle(&placed.positions, self.triangles[face], vertex)
                            })
                            .sum()
                    })
            }
            _ => placed.normals[triangle],
        }
    }
}

/// The angle of triangle `triangle` at its corner `vertex`.
fn corner_angle(positions: &[Vector3<f64>], triangle: [u32; 3], vertex: u32) -> f64 {
    let Some(at) = triangle.iter().position(|&v| v == vertex) else {
        return 0.0;
    };
    let here = positions[vertex as usize];
    let u = positions[triangle[(at + 1) % 3] as usize] - here;
    let v = positions[triangle[(at + 2) % 3] as usize] - here;
    u.angle(&v)
}

/// A point of the surface of the body that presses: the nodes that carry
/// it with their weights, and the area it stands for.
#[derive(Clone, Debug, PartialEq)]
pub struct SamplePoint {
    pub nodes: Vec<(usize, f64)>,
    /// Reference area of surface the point stands for, in square metres.
    pub area: f64,
}

impl SamplePoint {
    /// Where the point is when the system's nodes are at `x`.
    pub fn position(&self, x: &[Vector3<f64>]) -> Vector3<f64> {
        self.nodes
            .iter()
            .map(|(node, weight)| x[*node] * *weight)
            .sum()
    }
}

/// The points of one body that press on another.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct SampleSurface {
    pub points: Vec<SamplePoint>,
}

impl SampleSurface {
    /// The points of a [`ContactSurface`] as they are.
    pub fn from_contact(surface: &ContactSurface) -> Self {
        Self {
            points: surface
                .points
                .iter()
                .map(|point| SamplePoint {
                    nodes: point.nodes.iter().copied().zip(point.weights).collect(),
                    area: point.area,
                })
                .collect(),
        }
    }

    /// The vertices of a surface (`vertices`, as [`ContactSurface::new`]
    /// carries them, at `reference` in the reference shape) that `active`
    /// flags, and the centre of each triangle whose three vertices are
    /// flagged, taken as the mean of its three deformed vertices: the chord
    /// centre, where the measure of overlap ([`super::overlap`]) samples a
    /// triangle, not the point of the lattice the triangle's reference
    /// centre was embedded at, which drifts from the chord as the cubes
    /// deform (1.66 mm on the atlas arm, the module description). The
    /// areas are shared as [`ContactSurface::with_triangle_centres`] shares
    /// them: a centre takes half its triangle's area and the three vertices
    /// the rest.
    pub fn with_chord_centres(
        vertices: &ContactSurface,
        reference: &[Vector3<f64>],
        triangles: &[[u32; 3]],
        active: &[bool],
    ) -> Self {
        let mut points = Self::from_contact(vertices).points;
        let flagged = |vertex: u32| active.get(vertex as usize).copied() == Some(true);
        let mut centres = Vec::new();
        for corners in triangles {
            let [a, b, c] = corners.map(|corner| corner as usize);
            let (Some(pa), Some(pb), Some(pc)) =
                (reference.get(a), reference.get(b), reference.get(c))
            else {
                continue;
            };
            if a >= points.len() || b >= points.len() || c >= points.len() {
                continue;
            }
            let area = 0.5 * (pb - pa).cross(&(pc - pa)).norm();
            for corner in [a, b, c] {
                points[corner].area -= area / 6.0;
            }
            if !corners.iter().all(|&corner| flagged(corner)) {
                continue;
            }
            let mut nodes: HashMap<usize, f64> = HashMap::new();
            for corner in [a, b, c] {
                for (node, weight) in &points[corner].nodes {
                    *nodes.entry(*node).or_insert(0.0) += weight / 3.0;
                }
            }
            let mut nodes: Vec<(usize, f64)> = nodes.into_iter().collect();
            nodes.sort_unstable_by_key(|(node, _)| *node);
            centres.push(SamplePoint {
                nodes,
                area: 0.5 * area,
            });
        }
        // Each vertex as its flag says.
        let mut kept: Vec<SamplePoint> = points
            .into_iter()
            .enumerate()
            .filter(|(vertex, _)| active.get(*vertex).copied() == Some(true))
            .map(|(_, point)| point)
            .collect();
        kept.extend(centres);
        Self { points: kept }
    }
}

/// The other body's surface in one shape.
struct Placed {
    positions: Vec<Vector3<f64>>,
    normals: Vec<Vector3<f64>>,
    tree: WindingTree,
}

/// Penalty contact between the surface points of one body and the deformed
/// triangles of another; see the module description. An [`EnergyTerm`].
#[derive(Clone, Copy, Debug)]
pub struct MeshContact<'a> {
    pub surface: &'a SampleSurface,
    pub other: &'a CarriedMesh,
    pub settings: ContactSettings,
    /// Points further than this from the other body's surface, on either
    /// side, are not looked at, in metres.
    pub reach: f64,
    /// Contact pressure carried by each point of `surface` (or, when planes
    /// are held, by each held plane), in pascals: the multipliers of the
    /// augmented Lagrangian, as for contact with bone
    /// ([`super::contact::Augmented`]). One beyond the end of the list is
    /// zero; with none at all the contact is the plain penalty.
    pub multipliers: &'a [f64],
    /// When set, the points of `surface` are held against these planes
    /// instead of B's triangles ([`Self::freeze`]): each through the point
    /// of B's surface a point was closest to when it was taken, with the
    /// triangle, the barycentric place on it and the direction fixed, so
    /// that the gap is linear in the nodes. A point may be held by two (the
    /// faces either side of an edge of B); a point without a plane is not
    /// looked at. See the module description.
    pub frozen: Option<&'a [HeldPlane]>,
}

/// A plane one point of A is held against: the point's index in `surface`
/// and the plane.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HeldPlane {
    pub point: usize,
    pub plane: FrozenPlane,
}

/// One reading of a point against B: the index of its multiplier (the
/// point's, or its held plane's), the point, its gap beyond the offset, the
/// unit gradient of the gap with respect to the point, and the triangle of
/// B and the barycentric place on it the gap is read against.
pub(super) type Reading = (usize, usize, f64, Vector3<f64>, usize, [f64; 3]);

/// Where one point of A was held against B when the planes were taken: the
/// triangle of B and the barycentric place on it closest to the point, and
/// the unit direction of the signed distance there (outward from B).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FrozenPlane {
    pub triangle: usize,
    pub weights: [f64; 3],
    pub normal: Vector3<f64>,
}

/// One of A's points that B pushes on: the pressure on it, and the
/// gradient of the gap with respect to every node it depends on.
struct Hit {
    /// The point of A, by its index in `surface`.
    point: usize,
    /// Contact pressure, `max(0, λ − k g)`, in pascals.
    pressure: f64,
    /// Gradient of the gap with respect to A's point.
    normal: Vector3<f64>,
    nodes: Vec<(usize, Vector3<f64>)>,
}

/// What A's points do to B.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MeshLoad {
    /// Total force A's surface points exert on B, in newtons.
    pub force: Vector3<f64>,
    /// Deepest penetration beyond the offset, in metres.
    pub deepest: f64,
    pub touching: usize,
}

impl MeshContact<'_> {
    /// The signed distance of `point` from the other body's surface with its
    /// nodes at `x`, negative inside; `None` beyond the reach.
    pub fn distance(&self, x: &[Vector3<f64>], point: &Vector3<f64>) -> Option<f64> {
        let placed = self.other.place(x)?;
        self.signed(&placed, point).map(|(value, ..)| value)
    }

    /// The signed distance at `point`, its unit gradient, and the triangle
    /// and barycentric weights of the closest point.
    fn signed(
        &self,
        placed: &Placed,
        point: &Vector3<f64>,
    ) -> Option<(f64, Vector3<f64>, usize, [f64; 3])> {
        let found = placed.tree.bvh().closest_point_within(point, self.reach)?;
        let side = self
            .other
            .side_normal(placed, found.triangle, found.barycentric);
        let offset = point - found.point;
        // The side from the winding number of the closed surface; the
        // normal of the closest feature serves only where the point lies on
        // the surface.
        let inside = if found.distance > ON_SURFACE {
            placed.tree.inside(point)
        } else {
            offset.dot(&side) < 0.0
        };
        let sign = if inside { -1.0 } else { 1.0 };
        let direction = offset.try_normalize(1e-12).map_or_else(
            || side.try_normalize(0.0).unwrap_or_else(Vector3::zeros),
            |unit| unit * sign,
        );
        Some((
            sign * found.distance,
            direction,
            found.triangle,
            found.barycentric,
        ))
    }

    /// The signed gap (beyond `offset`) of every point of A within the
    /// reach of B, with the point's index, the unit gradient with respect to
    /// the point, and the triangle and barycentric weights of the closest
    /// point.
    pub(super) fn readings(
        &self,
        x: &[Vector3<f64>],
        offset: f64,
        use_frozen: bool,
    ) -> Result<Vec<Reading>, SolidError> {
        let largest = self
            .surface
            .points
            .iter()
            .flat_map(|point| point.nodes.iter().map(|(node, _)| *node))
            .chain(self.other.vertices.iter().flat_map(|vertex| vertex.nodes))
            .max()
            .map_or(0, |node| node + 1);
        if x.len() < largest {
            return Err(SolidError::WrongLength {
                expected: largest,
                found: x.len(),
            });
        }
        if let (Some(frozen), true) = (self.frozen, use_frozen) {
            // The gap against each held plane: linear in the nodes.
            return Ok(frozen
                .iter()
                .enumerate()
                .filter_map(|(index, held)| {
                    let point = self.surface.points.get(held.point)?;
                    let plane = &held.plane;
                    let corners = self.other.triangles.get(plane.triangle)?;
                    let on: Vector3<f64> = corners
                        .iter()
                        .zip(plane.weights)
                        .map(|(&corner, share)| {
                            self.other
                                .vertices
                                .get(corner as usize)
                                .map_or_else(Vector3::zeros, |vertex| vertex.position(x) * share)
                        })
                        .sum();
                    let gap = plane.normal.dot(&(point.position(x) - on));
                    Some((
                        index,
                        held.point,
                        gap + offset,
                        plane.normal,
                        plane.triangle,
                        plane.weights,
                    ))
                })
                .collect());
        }
        let Some(placed) = self.other.place(x) else {
            return Ok(Vec::new());
        };
        let read = |(index, point): (usize, &SamplePoint)| {
            self.signed(&placed, &point.position(x))
                .map(|(value, normal, triangle, weights)| {
                    (index, index, value + offset, normal, triangle, weights)
                })
        };
        // Lane GPU8: each point's closest place on B is found apart from
        // the others (on several threads with the `parallel` feature), and
        // the readings kept in the points' order: the same list either way.
        #[cfg(feature = "parallel")]
        let readings = {
            use rayon::prelude::*;
            self.surface
                .points
                .par_iter()
                .enumerate()
                .with_min_len(READINGS_PER_TASK)
                .filter_map(read)
                .collect()
        };
        #[cfg(not(feature = "parallel"))]
        let readings = self
            .surface
            .points
            .iter()
            .enumerate()
            .filter_map(read)
            .collect();
        Ok(readings)
    }

    fn hits(&self, x: &[Vector3<f64>], offset: f64) -> Result<Vec<Hit>, SolidError> {
        let readings = self.readings(x, offset, true)?;
        // Each reading's hit is made apart from the others (on several
        // threads with the `parallel` feature), in the order of the
        // readings.
        #[cfg(feature = "parallel")]
        let hits = {
            use rayon::prelude::*;
            readings
                .into_par_iter()
                .with_min_len(READINGS_PER_TASK)
                .filter_map(|reading| self.hit(reading))
                .collect()
        };
        #[cfg(not(feature = "parallel"))]
        let hits = readings
            .into_iter()
            .filter_map(|reading| self.hit(reading))
            .collect();
        Ok(hits)
    }

    /// The hit a reading makes, if its point presses.
    fn hit(&self, (index, at, gap, normal, triangle, weights): Reading) -> Option<Hit> {
        let k = self.settings.stiffness;
        {
            let multiplier = self.multipliers.get(index).copied().unwrap_or(0.0);
            let pressure = super::contact::contact_pressure(multiplier, k, gap);
            if pressure <= 0.0 {
                return None;
            }
            Some(Hit {
                point: at,
                pressure,
                normal,
                nodes: self.slopes(at, normal, triangle, weights),
            })
        }
    }

    /// The gradient of the gap of point `at` of A read against the plane
    /// through the place `weights` on B's triangle `triangle`, with unit
    /// direction `normal`: by node, in increasing order of the nodes. Each
    /// node's slope is summed from zero in the order of A's nodes, then
    /// B's corners and their nodes. For held planes it depends on the plane
    /// alone, so the CUDA back end makes it once per system (lane GPU4).
    pub(super) fn slopes(
        &self,
        at: usize,
        normal: Vector3<f64>,
        triangle: usize,
        weights: [f64; 3],
    ) -> Vec<(usize, Vector3<f64>)> {
        let point = &self.surface.points[at];
        let mut nodes: HashMap<usize, Vector3<f64>> = HashMap::new();
        for (node, weight) in &point.nodes {
            *nodes.entry(*node).or_insert_with(Vector3::zeros) += normal * *weight;
        }
        for (corner, share) in self.other.triangles[triangle].iter().zip(weights) {
            let carried = &self.other.vertices[*corner as usize];
            for (node, weight) in carried.nodes.iter().zip(&carried.weights) {
                *nodes.entry(*node).or_insert_with(Vector3::zeros) -= normal * (share * weight);
            }
        }
        let mut nodes: Vec<(usize, Vector3<f64>)> = nodes.into_iter().collect();
        nodes.sort_unstable_by_key(|(node, _)| *node);
        nodes
    }

    /// The signed gap of each point of A beyond the offset (negative where
    /// it penetrates), against B's surface itself whether or not planes are
    /// held; `None` for a point beyond the reach.
    pub fn gaps(&self, x: &[Vector3<f64>]) -> Result<Vec<Option<f64>>, SolidError> {
        let mut gaps = vec![None; self.surface.points.len()];
        for (_, point, gap, ..) in self.readings(x, self.settings.offset, false)? {
            gaps[point] = Some(gap);
        }
        Ok(gaps)
    }

    /// The gap beyond the offset of each multiplier's reading as the
    /// contact reads it now: of each held plane when planes are held
    /// ([`Self::frozen`]), else of each point against B's surface; `None`
    /// where nothing is read. The pressure pushed with in a balance is that
    /// of this gap.
    pub fn held_gaps(&self, x: &[Vector3<f64>]) -> Result<Vec<Option<f64>>, SolidError> {
        let count = self
            .frozen
            .map_or(self.surface.points.len(), |frozen| frozen.len());
        let mut gaps = vec![None; count];
        for (index, _, gap, ..) in self.readings(x, self.settings.offset, true)? {
            if let Some(entry) = gaps.get_mut(index) {
                *entry = Some(gap);
            }
        }
        Ok(gaps)
    }

    /// The planes to hold the points of A against in shape `x`
    /// ([`Self::frozen`]), with the pressure each carries, given the
    /// pressure `pressures[i]` each plane now held carries (as updated after
    /// a balance). Each point within the reach of B is held against the
    /// plane through its closest point of B, with the pressure of the plane
    /// it already has on the same triangle (none otherwise); and, besides,
    /// against the one of its present planes on another triangle that
    /// carries the most pressure, if any does. A point inside B near an
    /// edge is then held against both faces: held against one at a time it
    /// is pushed out through one face into the region of the other, and
    /// back, with each update (a construction).
    pub fn freeze(
        &self,
        x: &[Vector3<f64>],
        pressures: &[f64],
    ) -> Result<(Vec<HeldPlane>, Vec<f64>), SolidError> {
        let readings = self.readings(x, 0.0, false)?;
        Ok(self.freeze_read(&readings, pressures))
    }

    /// [`Self::gaps`] in shape `x`, with the readings of B's surface it was
    /// read from, for [`Self::freeze_read`] in the same shape (lane GPU8: a
    /// pressure update reads the surface once for both).
    pub fn gaps_read(
        &self,
        x: &[Vector3<f64>],
    ) -> Result<(Vec<Option<f64>>, Vec<Reading>), SolidError> {
        let readings = self.readings(x, self.settings.offset, false)?;
        let mut gaps = vec![None; self.surface.points.len()];
        for (_, point, gap, ..) in &readings {
            gaps[*point] = Some(*gap);
        }
        Ok((gaps, readings))
    }

    /// [`Self::freeze`] from readings of B's surface in the shape (their
    /// gaps are not read, so any offset serves): the same planes and
    /// pressures.
    pub fn freeze_read(
        &self,
        readings: &[Reading],
        pressures: &[f64],
    ) -> (Vec<HeldPlane>, Vec<f64>) {
        let mut present: Vec<Vec<(FrozenPlane, f64)>> = vec![Vec::new(); self.surface.points.len()];
        if let Some(frozen) = self.frozen {
            for (held, pressure) in frozen.iter().zip(pressures) {
                if let Some(list) = present.get_mut(held.point) {
                    list.push((held.plane, *pressure));
                }
            }
        }
        let (mut planes, mut carried) = (Vec::new(), Vec::new());
        for &(_, point, _, normal, triangle, weights) in readings {
            let list = &present[point];
            let same = list
                .iter()
                .find(|(plane, _)| plane.triangle == triangle)
                .map_or(0.0, |(_, pressure)| *pressure);
            planes.push(HeldPlane {
                point,
                plane: FrozenPlane {
                    triangle,
                    weights,
                    normal,
                },
            });
            carried.push(same);
            if let Some((plane, pressure)) = list
                .iter()
                .filter(|(plane, pressure)| plane.triangle != triangle && *pressure > 0.0)
                .max_by(|a, b| a.1.total_cmp(&b.1))
            {
                planes.push(HeldPlane {
                    point,
                    plane: *plane,
                });
                carried.push(*pressure);
            }
        }
        (planes, carried)
    }

    /// The penalty stiffness, in pascals per metre.
    pub fn stiffness(&self) -> f64 {
        self.settings.stiffness
    }

    /// The force A's points exert on B in shape `x`, and how deep they are.
    pub fn load(&self, x: &[Vector3<f64>]) -> Result<MeshLoad, SolidError> {
        let mut load = MeshLoad {
            force: Vector3::zeros(),
            deepest: 0.0,
            touching: 0,
        };
        for hit in self.hits(x, self.settings.offset)? {
            load.force -= hit.normal * (hit.pressure * self.surface.points[hit.point].area);
            load.touching += 1;
        }
        // How deep, against B's surface itself.
        load.deepest = self
            .readings(x, self.settings.offset, false)?
            .iter()
            .map(|reading| -reading.2)
            .fold(0.0, f64::max);
        Ok(load)
    }

    /// Deepest penetration of any of A's points into B, ignoring the
    /// offset, in metres.
    pub fn deepest_penetration(&self, x: &[Vector3<f64>]) -> Result<f64, SolidError> {
        Ok(self
            .readings(x, 0.0, false)?
            .iter()
            .map(|reading| -reading.2)
            .fold(0.0, f64::max))
    }
}

/// Readings given to one task when their hits are made on several threads.
#[cfg(feature = "parallel")]
const READINGS_PER_TASK: usize = 32;

impl EnergyTerm for MeshContact<'_> {
    fn device_contact(&self) -> Option<super::system::DeviceContact<'_>> {
        self.frozen
            .map(|planes| super::system::DeviceContact::Mesh {
                contact: self,
                planes,
            })
    }

    fn accumulate(
        &self,
        x: &[Vector3<f64>],
        gradient: &mut [Vector3<f64>],
        mut stiffness: Option<&mut BlockMatrix>,
        _curvature: Curvature,
    ) -> Result<f64, SolidError> {
        // With multipliers the energy of a point is `A (p² − λ²) / 2k`, its
        // pressure `p = max(0, λ − k g)` (as for contact with bone); without,
        // `½ k A g²` where it penetrates.
        let k = self.settings.stiffness;
        let area_of = |index: usize| {
            let point = match self.frozen {
                Some(frozen) => frozen.get(index).map(|held| held.point),
                None => Some(index),
            };
            point
                .and_then(|point| self.surface.points.get(point))
                .map_or(0.0, |point| point.area)
        };
        let mut energy: f64 = self
            .multipliers
            .iter()
            .enumerate()
            .map(|(index, multiplier)| -0.5 * area_of(index) * multiplier * multiplier / k)
            .sum();
        for hit in self.hits(x, self.settings.offset)? {
            let area = self.surface.points[hit.point].area;
            energy += 0.5 * area * hit.pressure * hit.pressure / k;
            for (node, slope) in &hit.nodes {
                gradient[*node] -= slope * (hit.pressure * area);
            }
            if let Some(matrix) = stiffness.as_deref_mut() {
                let scale = k * area;
                for (row, row_slope) in &hit.nodes {
                    for (column, column_slope) in &hit.nodes {
                        let block: Matrix3<f64> = row_slope * column_slope.transpose() * scale;
                        matrix.add(*row, *column, &block);
                    }
                }
            }
        }
        Ok(energy)
    }
}
