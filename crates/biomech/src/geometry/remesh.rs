//! Isotropic remeshing: a closed triangle surface rebuilt with triangles of
//! nearly one edge length, kept on the original surface.
//!
//! # Why
//!
//! A surface from an anatomy atlas is drawn for the eye, not for contact. Its
//! triangles are slivers (half the triangles of the atlas muscles have a
//! smallest angle under 10°) and its edges run from a fraction of a
//! millimetre to several centimetres. Contact between bodies is tested at
//! the corners and centres of the triangles ([`crate::tissue::mesh_contact`]),
//! so a neighbour can sink between two corners 40 mm apart unseen; and
//! normals and interpolation over a sliver follow its two close corners.
//!
//! # The method
//!
//! One *iteration*, for a target edge length `L`, runs five passes in order.
//! They are the passes of isotropic remeshing as it is usually stated
//! (Botsch and Kobbelt 2004, `botsch2004`, named as the method; not read for
//! this code, which is held by its own tests):
//!
//! 1. **Split** every edge longer than `4/3 L` at its middle, the new
//!    vertex put on the original surface at once. Repeated until no edge is
//!    that long.
//! 2. **Collapse** every edge shorter than `4/5 L`, merging its two ends at
//!    their middle, unless that would leave a new edge longer than `4/3 L`,
//!    turn a triangle over (its normal turned by more than 60°), join two
//!    parts of the surface that only touch at the edge's ends (the *link
//!    condition*), or leave a vertex with fewer than three neighbours.
//! 3. **Flip** an edge to the other diagonal of its two triangles when that
//!    brings the four corners' numbers of neighbours (valences) nearer to six,
//!    the valence of a mesh of equilateral triangles, and turns neither
//!    triangle over.
//! 4. **Smooth**: each vertex moves towards the mean of its neighbours, but
//!    only along the surface: the part of the move along the vertex's normal
//!    is removed.
//! 5. **Project**: each vertex moved by the smoothing is put back on the
//!    nearest point of the *original* surface ([`Bvh::closest_point`]).
//!
//! The projection is what keeps the shape: whatever the passes do to the
//! triangles, every vertex ends each iteration on the surface it started
//! from, so the new surface lies within the sag of its own triangles (about
//! `L² / 8R` on a surface of radius `R`) of the old one.
//!
//! # Tips
//!
//! Smoothing moves a vertex towards the mean of its neighbours, which rounds
//! off a point such as the end of a tendon. A vertex of the original surface
//! round which its triangles' angles add up to less than 300° (a flat
//! surface has 360°) is a *tip*: it is neither moved nor removed.
//!
//! # Feature loops
//!
//! A *region* is a set of vertices of the original surface, such as the
//! footprint of a muscle on a bone. Its triangles are those with all three
//! corners in the set. When regions are kept ([`Options::keep_regions`]),
//! each triangle carries its region through every pass, and the edges
//! between triangles of different regions form *feature loops*. A feature
//! edge is never flipped or collapsed; a long one is split at its middle,
//! which lies on the original loop. A vertex on a loop is never moved or
//! removed. So each loop stays exactly the original boundary polyline, only
//! with more vertices along it; the price is that its short edges stay
//! short.
//!
//! # Measures
//!
//! [`smallest_angles`], [`edge_lengths`] and [`hausdorff_distance`] report
//! what the remeshing did: the quality of the triangles and how far the new
//! surface lies from the old.

use std::collections::{HashMap, HashSet};

use nalgebra::Vector3;

use super::bvh::{Bvh, BvhError};
use super::mesh::{MeshError, TriangleMesh};

/// Longest edge allowed after a pass, as a multiple of the target length.
const LONG: f64 = 4.0 / 3.0;
/// Shortest edge allowed after a pass, as a multiple of the target length.
const SHORT: f64 = 4.0 / 5.0;
/// Least cosine of the turn of a triangle's normal in a collapse or a flip:
/// 60°.
const LEAST_TURN_COSINE: f64 = 0.5;
/// Valence of an inner vertex of a mesh of equilateral triangles.
const IDEAL_VALENCE: i64 = 6;
/// Passes of splitting in one iteration; each pass splits a set of edges
/// that share no triangle, so a few are needed to split chains of long
/// edges. Far more than any surface here needs.
const SPLIT_PASSES: usize = 40;
/// Most passes of collapsing in one iteration.
const COLLAPSE_PASSES: usize = 5;
/// A vertex of the original surface whose triangles' angles there add up
/// to less than this, in degrees, is a tip (a flat surface has 360°) and is
/// kept where it is: smoothing would otherwise round it off.
const TIP_ANGLE_SUM: f64 = 300.0;
/// Feature degree given to a vertex that must not move.
const CORNER: u32 = 3;
/// Most iterations [`remesh`] accepts.
pub const MOST_ITERATIONS: usize = 50;

/// Why a surface could not be remeshed.
#[derive(Debug, thiserror::Error, PartialEq)]
pub enum RemeshError {
    #[error("the target edge length must be a positive finite number, not {0}")]
    InvalidTarget(f64),
    #[error("at most {MOST_ITERATIONS} iterations are allowed, not {0}")]
    TooManyIterations(usize),
    #[error("the surface must be closed, with every edge shared by two triangles")]
    NotClosed,
    #[error("region {region} names vertex {vertex}, but the surface has {count} vertices")]
    RegionVertex {
        region: usize,
        vertex: u32,
        count: usize,
    },
    #[error("at most 255 regions are allowed")]
    TooManyRegions,
    #[error(transparent)]
    Mesh(#[from] MeshError),
    #[error(transparent)]
    Bvh(#[from] BvhError),
}

/// What one remeshing does.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Options {
    /// The target edge length `L`, in the mesh's unit.
    pub target_edge: f64,
    /// Whether the boundaries of the regions are kept as feature loops.
    pub keep_regions: bool,
}

/// A surface being remeshed: its present triangles, the original surface
/// they are kept on, and each triangle's region.
#[derive(Clone, Debug)]
pub struct Remesher {
    options: Options,
    original: Bvh,
    positions: Vec<Vector3<f64>>,
    triangles: Vec<[u32; 3]>,
    /// Region of each triangle: 0 for none, `k + 1` for region `k`.
    region: Vec<u8>,
    /// Vertices kept where they are: the tips of the original surface.
    pinned: Vec<bool>,
}

/// Region of each triangle of `mesh`: 0 for none, `k + 1` for the first
/// region `k` that holds all three of its corners.
pub fn triangle_regions(mesh: &TriangleMesh, regions: &[Vec<u32>]) -> Result<Vec<u8>, RemeshError> {
    if regions.len() > 255 {
        return Err(RemeshError::TooManyRegions);
    }
    let count = mesh.vertices().len();
    for (index, region) in regions.iter().enumerate() {
        if let Some(&vertex) = region.iter().find(|&&v| v as usize >= count) {
            return Err(RemeshError::RegionVertex {
                region: index,
                vertex,
                count,
            });
        }
    }
    let sets: Vec<HashSet<u32>> = regions
        .iter()
        .map(|region| region.iter().copied().collect())
        .collect();
    Ok(mesh
        .triangles()
        .iter()
        .map(|corners| {
            sets.iter()
                .position(|set| corners.iter().all(|corner| set.contains(corner)))
                .map_or(0, |index| (index + 1) as u8)
        })
        .collect())
}

/// Whether each vertex of `mesh` is a tip ([`TIP_ANGLE_SUM`]).
fn tips(mesh: &TriangleMesh) -> Vec<bool> {
    let mut sums = vec![0.0; mesh.vertices().len()];
    for (t, corners) in mesh.triangles().iter().enumerate() {
        let p = mesh.triangle(t);
        for i in 0..3 {
            let u = p[(i + 1) % 3] - p[i];
            let w = p[(i + 2) % 3] - p[i];
            let (nu, nw) = (u.norm(), w.norm());
            if nu > 0.0 && nw > 0.0 {
                sums[corners[i] as usize] += (u.dot(&w) / (nu * nw)).clamp(-1.0, 1.0).acos();
            }
        }
    }
    sums.iter()
        .map(|sum| sum.to_degrees() < TIP_ANGLE_SUM)
        .collect()
}

fn key(a: u32, b: u32) -> (u32, u32) {
    if a < b {
        (a, b)
    } else {
        (b, a)
    }
}

/// The triangles on each edge, by the edge's two corners in increasing order.
type EdgeMap = HashMap<(u32, u32), Vec<usize>>;

/// The triangles on each edge, as an ordered list of edges and a lookup.
fn edge_triangles(triangles: &[[u32; 3]]) -> (Vec<(u32, u32)>, EdgeMap) {
    let mut map: HashMap<(u32, u32), Vec<usize>> = HashMap::new();
    for (index, corners) in triangles.iter().enumerate() {
        for side in 0..3 {
            map.entry(key(corners[side], corners[(side + 1) % 3]))
                .or_default()
                .push(index);
        }
    }
    let mut edges: Vec<(u32, u32)> = map.keys().copied().collect();
    edges.sort_unstable();
    (edges, map)
}

fn normal_of(p: &[Vector3<f64>], corners: &[u32; 3]) -> Vector3<f64> {
    let [a, b, c] = corners.map(|i| p[i as usize]);
    (b - a).cross(&(c - a))
}

/// The corner of `corners` that is neither `a` nor `b`.
fn opposite(corners: &[u32; 3], a: u32, b: u32) -> u32 {
    corners
        .iter()
        .copied()
        .find(|&c| c != a && c != b)
        .unwrap_or(a)
}

impl Remesher {
    /// Starts remeshing `mesh`, which must be closed. `regions` are sets of
    /// its vertices (see the module description).
    pub fn new(
        mesh: &TriangleMesh,
        regions: &[Vec<u32>],
        options: Options,
    ) -> Result<Self, RemeshError> {
        if !(options.target_edge.is_finite() && options.target_edge > 0.0) {
            return Err(RemeshError::InvalidTarget(options.target_edge));
        }
        if !mesh.topology().is_closed() {
            return Err(RemeshError::NotClosed);
        }
        let labels = triangle_regions(mesh, regions)?;
        let region = if options.keep_regions {
            labels
        } else {
            vec![0; mesh.triangles().len()]
        };
        let positions = mesh.vertices().to_vec();
        let triangles = mesh.triangles().to_vec();
        Ok(Self {
            options,
            original: Bvh::build(mesh)?,
            positions,
            triangles,
            region,
            pinned: tips(mesh),
        })
    }

    /// The surface as it is now.
    pub fn mesh(&self) -> Result<TriangleMesh, RemeshError> {
        Ok(TriangleMesh::new(
            self.positions.clone(),
            self.triangles.clone(),
        )?)
    }

    /// Region of each present triangle (0 for none), when regions are kept;
    /// all 0 otherwise.
    pub fn regions(&self) -> &[u8] {
        &self.region
    }

    /// Runs one iteration of the five passes.
    pub fn iterate(&mut self) {
        self.split();
        // Each pass collapses edges that share no vertex's neighbourhood,
        // so a few passes are needed to remove runs of short edges.
        for _ in 0..COLLAPSE_PASSES {
            let collapsed = self.collapse();
            self.compact();
            if collapsed == 0 {
                break;
            }
        }
        self.flip();
        self.smooth_and_project();
    }

    fn on_surface(&self, p: &Vector3<f64>) -> Vector3<f64> {
        self.original.closest_point(p).point
    }

    fn is_feature(&self, map: &EdgeMap, a: u32, b: u32) -> bool {
        map.get(&key(a, b))
            .is_some_and(|t| t.len() == 2 && self.region[t[0]] != self.region[t[1]])
    }

    /// Number of feature edges at each vertex.
    fn feature_degree(&self, edges: &[(u32, u32)], map: &EdgeMap) -> Vec<u32> {
        let mut degree = vec![0u32; self.positions.len()];
        for &(a, b) in edges {
            if self.is_feature(map, a, b) {
                degree[a as usize] += 1;
                degree[b as usize] += 1;
            }
        }
        for (degree, &pinned) in degree.iter_mut().zip(&self.pinned) {
            if pinned {
                *degree = CORNER;
            }
        }
        degree
    }

    fn split(&mut self) {
        let high = LONG * self.options.target_edge;
        for _ in 0..SPLIT_PASSES {
            let (edges, map) = edge_triangles(&self.triangles);
            let mut long: Vec<(f64, (u32, u32))> = edges
                .iter()
                .map(|&(a, b)| {
                    (
                        (self.positions[a as usize] - self.positions[b as usize]).norm(),
                        (a, b),
                    )
                })
                .filter(|(length, _)| *length > high)
                .collect();
            if long.is_empty() {
                return;
            }
            long.sort_by(|x, y| y.0.total_cmp(&x.0).then(x.1.cmp(&y.1)));
            let mut touched = vec![false; self.triangles.len()];
            for (_, (a, b)) in long {
                let Some(sides) = map.get(&(a, b)) else {
                    continue;
                };
                if sides.len() != 2 || sides.iter().any(|&t| touched[t]) {
                    continue;
                }
                let feature = self.region[sides[0]] != self.region[sides[1]];
                let middle = (self.positions[a as usize] + self.positions[b as usize]) / 2.0;
                // A feature edge lies along one edge of the original loop,
                // so its middle is already on the loop.
                let placed = if feature {
                    middle
                } else {
                    self.on_surface(&middle)
                };
                let m = self.positions.len() as u32;
                self.positions.push(placed);
                self.pinned.push(false);
                for &t in sides {
                    touched[t] = true;
                    let corners = self.triangles[t];
                    // Turn the triangle so that the edge runs from its
                    // first corner to its second.
                    let start = (0..3)
                        .find(|&i| key(corners[i], corners[(i + 1) % 3]) == (a, b))
                        .unwrap_or(0);
                    let (p, q, r) = (
                        corners[start],
                        corners[(start + 1) % 3],
                        corners[(start + 2) % 3],
                    );
                    self.triangles[t] = [p, m, r];
                    self.triangles.push([m, q, r]);
                    self.region.push(self.region[t]);
                    touched.push(true);
                }
            }
        }
    }

    /// Collapses short edges; returns how many.
    fn collapse(&mut self) -> usize {
        let low = SHORT * self.options.target_edge;
        let high = LONG * self.options.target_edge;
        let (edges, map) = edge_triangles(&self.triangles);
        let degree = self.feature_degree(&edges, &map);
        let mut incident: Vec<Vec<usize>> = vec![Vec::new(); self.positions.len()];
        for (t, corners) in self.triangles.iter().enumerate() {
            for &c in corners {
                incident[c as usize].push(t);
            }
        }
        let mut alive = vec![true; self.triangles.len()];
        let mut locked = vec![false; self.positions.len()];
        let mut collapsed = 0;
        let mut short: Vec<(f64, (u32, u32))> = edges
            .iter()
            .map(|&(a, b)| {
                (
                    (self.positions[a as usize] - self.positions[b as usize]).norm(),
                    (a, b),
                )
            })
            .filter(|(length, _)| *length < low)
            .collect();
        short.sort_by(|x, y| x.0.total_cmp(&y.0).then(x.1.cmp(&y.1)));
        for (_, (a, b)) in short {
            if locked[a as usize] || locked[b as usize] {
                continue;
            }
            let shared: Vec<usize> = incident[a as usize]
                .iter()
                .copied()
                .filter(|&t| alive[t] && self.triangles[t].contains(&b))
                .collect();
            if shared.len() != 2 {
                continue;
            }
            let feature_edge = self.region[shared[0]] != self.region[shared[1]];
            let (fa, fb) = (degree[a as usize], degree[b as usize]);
            // Which vertex survives (`keep`), which goes (`gone`), and where
            // the survivor ends.
            let middle = (self.positions[a as usize] + self.positions[b as usize]) / 2.0;
            let (keep, gone, at) = match (fa, fb, feature_edge) {
                (0, 0, _) => (b, a, self.on_surface(&middle)),
                (0, _, false) => (b, a, self.positions[b as usize]),
                (_, 0, false) => (a, b, self.positions[a as usize]),
                // A vertex on a loop never moves or goes, so a loop is
                // never shortened.
                _ => continue,
            };
            // Link condition: the two ends share exactly the two opposite
            // corners as neighbours.
            let ring = |v: u32| -> HashSet<u32> {
                incident[v as usize]
                    .iter()
                    .filter(|&&t| alive[t])
                    .flat_map(|&t| self.triangles[t])
                    .filter(|&c| c != v)
                    .collect()
            };
            let (ring_a, ring_b) = (ring(a), ring(b));
            let common: Vec<u32> = ring_a.intersection(&ring_b).copied().collect();
            let opposites: Vec<u32> = shared
                .iter()
                .map(|&t| opposite(&self.triangles[t], a, b))
                .collect();
            if common.len() != 2 || !opposites.iter().all(|o| common.contains(o)) {
                continue;
            }
            if opposites.iter().any(|&o| ring(o).len() < 4) {
                continue;
            }
            // The triangles that stay, with `gone` replaced by `keep` at `at`.
            let mut acceptable = true;
            let mut moved = Vec::new();
            for &t in incident[a as usize]
                .iter()
                .chain(incident[b as usize].iter())
            {
                if !alive[t] || shared.contains(&t) || moved.contains(&t) {
                    continue;
                }
                moved.push(t);
                let before = self.triangles[t];
                let after = before.map(|c| if c == gone { keep } else { c });
                let place = |c: u32| {
                    if c == keep {
                        at
                    } else {
                        self.positions[c as usize]
                    }
                };
                let [pa, pb, pc] = after.map(place);
                let n0 = normal_of(&self.positions, &before);
                let n1 = (pb - pa).cross(&(pc - pa));
                if n1.norm() <= 1e-12 * n0.norm().max(f64::MIN_POSITIVE)
                    || n0.normalize().dot(&n1.normalize()) < LEAST_TURN_COSINE
                {
                    acceptable = false;
                    break;
                }
                if after
                    .iter()
                    .any(|&c| c != keep && (place(c) - at).norm() > high)
                {
                    acceptable = false;
                    break;
                }
            }
            if !acceptable {
                continue;
            }
            self.positions[keep as usize] = at;
            collapsed += 1;
            for &t in &shared {
                alive[t] = false;
            }
            let gone_triangles = std::mem::take(&mut incident[gone as usize]);
            for t in gone_triangles {
                if !alive[t] {
                    continue;
                }
                for corner in &mut self.triangles[t] {
                    if *corner == gone {
                        *corner = keep;
                    }
                }
                incident[keep as usize].push(t);
            }
            locked[gone as usize] = true;
            for v in ring_a.iter().chain(ring_b.iter()).chain([keep].iter()) {
                locked[*v as usize] = true;
            }
        }
        let mut kept_triangles = Vec::new();
        let mut kept_regions = Vec::new();
        for (t, corners) in self.triangles.iter().enumerate() {
            if alive[t] {
                kept_triangles.push(*corners);
                kept_regions.push(self.region[t]);
            }
        }
        self.triangles = kept_triangles;
        self.region = kept_regions;
        collapsed
    }

    /// Drops vertices no triangle uses and numbers the rest in order.
    fn compact(&mut self) {
        let mut new_index = vec![u32::MAX; self.positions.len()];
        let mut positions = Vec::new();
        let mut pinned = Vec::new();
        for corners in &mut self.triangles {
            for corner in corners.iter_mut() {
                let slot = &mut new_index[*corner as usize];
                if *slot == u32::MAX {
                    *slot = positions.len() as u32;
                    positions.push(self.positions[*corner as usize]);
                    pinned.push(self.pinned[*corner as usize]);
                }
                *corner = *slot;
            }
        }
        self.positions = positions;
        self.pinned = pinned;
    }

    fn flip(&mut self) {
        let (edges, map) = edge_triangles(&self.triangles);
        let mut valence = vec![0i64; self.positions.len()];
        let mut present: HashSet<(u32, u32)> = HashSet::new();
        for &(a, b) in &edges {
            valence[a as usize] += 1;
            valence[b as usize] += 1;
            present.insert((a, b));
        }
        let mut locked = vec![false; self.triangles.len()];
        for &(a, b) in &edges {
            let Some(sides) = map.get(&(a, b)) else {
                continue;
            };
            let &[t0, t1] = sides.as_slice() else {
                continue;
            };
            if locked[t0] || locked[t1] || self.region[t0] != self.region[t1] {
                continue;
            }
            // Orient so that t0 runs a → b.
            let (t0, t1) = {
                let c0 = self.triangles[t0];
                let forward = (0..3).any(|i| c0[i] == a && c0[(i + 1) % 3] == b);
                if forward {
                    (t0, t1)
                } else {
                    (t1, t0)
                }
            };
            let c = opposite(&self.triangles[t0], a, b);
            let d = opposite(&self.triangles[t1], a, b);
            if c == d || present.contains(&key(c, d)) {
                continue;
            }
            let deviation =
                |v: [i64; 4]| -> i64 { v.iter().map(|x| (x - IDEAL_VALENCE).pow(2)).sum() };
            let (va, vb, vc, vd) = (
                valence[a as usize],
                valence[b as usize],
                valence[c as usize],
                valence[d as usize],
            );
            if va <= 3 || vb <= 3 {
                continue;
            }
            if deviation([va - 1, vb - 1, vc + 1, vd + 1]) >= deviation([va, vb, vc, vd]) {
                continue;
            }
            let new0 = [a, d, c];
            let new1 = [d, b, c];
            let reference = normal_of(&self.positions, &self.triangles[t0])
                + normal_of(&self.positions, &self.triangles[t1]);
            let reference = match reference.try_normalize(0.0) {
                Some(n) => n,
                None => continue,
            };
            let ok = [new0, new1].iter().all(|t| {
                normal_of(&self.positions, t)
                    .try_normalize(1e-300)
                    .is_some_and(|n| n.dot(&reference) >= LEAST_TURN_COSINE)
            });
            if !ok {
                continue;
            }
            self.triangles[t0] = new0;
            self.triangles[t1] = new1;
            locked[t0] = true;
            locked[t1] = true;
            valence[a as usize] -= 1;
            valence[b as usize] -= 1;
            valence[c as usize] += 1;
            valence[d as usize] += 1;
            present.remove(&(a, b));
            present.insert(key(c, d));
        }
    }

    fn smooth_and_project(&mut self) {
        let (edges, map) = edge_triangles(&self.triangles);
        let degree = self.feature_degree(&edges, &map);
        let mut neighbours: Vec<Vec<u32>> = vec![Vec::new(); self.positions.len()];
        for &(a, b) in &edges {
            neighbours[a as usize].push(b);
            neighbours[b as usize].push(a);
        }
        let normals = TriangleMesh::new(self.positions.clone(), self.triangles.clone())
            .map(|mesh| mesh.vertex_normals())
            .unwrap_or_else(|_| vec![Vector3::zeros(); self.positions.len()]);
        let mut moved = self.positions.clone();
        for (v, target) in moved.iter_mut().enumerate() {
            let p = self.positions[v];
            *target = match degree[v] {
                0 => {
                    let list = &neighbours[v];
                    if list.is_empty() {
                        continue;
                    }
                    let mean = list
                        .iter()
                        .map(|&n| self.positions[n as usize])
                        .sum::<Vector3<f64>>()
                        / list.len() as f64;
                    let step = mean - p;
                    let n = normals[v];
                    self.on_surface(&(p + step - n * n.dot(&step)))
                }
                _ => p,
            };
        }
        self.positions = moved;
    }
}

/// Remeshes `mesh` for `iterations` iterations and returns the surface
/// after each, the first being `mesh` itself, with each surface's triangle
/// regions (all 0 when regions are not kept).
pub fn remesh(
    mesh: &TriangleMesh,
    regions: &[Vec<u32>],
    options: Options,
    iterations: usize,
) -> Result<Vec<(TriangleMesh, Vec<u8>)>, RemeshError> {
    if iterations > MOST_ITERATIONS {
        return Err(RemeshError::TooManyIterations(iterations));
    }
    let mut remesher = Remesher::new(mesh, regions, options)?;
    let mut surfaces = vec![(remesher.mesh()?, remesher.regions().to_vec())];
    for _ in 0..iterations {
        remesher.iterate();
        surfaces.push((remesher.mesh()?, remesher.regions().to_vec()));
    }
    Ok(surfaces)
}

/// The smallest interior angle of each triangle, in degrees. A triangle of
/// no area has 0.
pub fn smallest_angles(mesh: &TriangleMesh) -> Vec<f64> {
    (0..mesh.triangles().len())
        .map(|t| {
            let p = mesh.triangle(t);
            (0..3)
                .map(|i| {
                    let u = p[(i + 1) % 3] - p[i];
                    let w = p[(i + 2) % 3] - p[i];
                    let (nu, nw) = (u.norm(), w.norm());
                    if nu == 0.0 || nw == 0.0 {
                        0.0
                    } else {
                        (u.dot(&w) / (nu * nw)).clamp(-1.0, 1.0).acos().to_degrees()
                    }
                })
                .fold(f64::INFINITY, f64::min)
        })
        .collect()
}

/// The length of every distinct edge, in increasing order.
pub fn edge_lengths(mesh: &TriangleMesh) -> Vec<f64> {
    let (edges, _) = edge_triangles(mesh.triangles());
    let p = mesh.vertices();
    let mut lengths: Vec<f64> = edges
        .iter()
        .map(|&(a, b)| (p[a as usize] - p[b as usize]).norm())
        .collect();
    lengths.sort_by(f64::total_cmp);
    lengths
}

/// The value below which a share `fraction` (0 to 1) of the sorted
/// `values` lie: the nearest-rank percentile. Empty input gives NaN.
pub fn percentile(sorted: &[f64], fraction: f64) -> f64 {
    if sorted.is_empty() {
        return f64::NAN;
    }
    let rank = (fraction.clamp(0.0, 1.0) * sorted.len() as f64).ceil() as usize;
    sorted[rank.clamp(1, sorted.len()) - 1]
}

/// The two-sided Hausdorff distance between two surfaces, sampled: the
/// greatest distance from any vertex or triangle centre of either surface
/// to the other surface. Between the samples it can be a little larger.
pub fn hausdorff_distance(a: &TriangleMesh, b: &TriangleMesh) -> Result<f64, RemeshError> {
    let one_way = |from: &TriangleMesh, to: &TriangleMesh| -> Result<f64, RemeshError> {
        let tree = Bvh::build(to)?;
        let centres = (0..from.triangles().len()).map(|t| {
            let [p, q, r] = from.triangle(t);
            (p + q + r) / 3.0
        });
        Ok(from
            .vertices()
            .iter()
            .copied()
            .chain(centres)
            .map(|point| tree.closest_point(&point).distance)
            .fold(0.0, f64::max))
    };
    Ok(one_way(a, b)?.max(one_way(b, a)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A cube of side 2 cut into `n × n` squares a face, each two triangles.
    fn cube(n: usize) -> Result<TriangleMesh, MeshError> {
        let mut vertices = Vec::new();
        let mut triangles = Vec::new();
        let mut index: HashMap<[i64; 3], u32> = HashMap::new();
        let mut at = |p: [i64; 3], vertices: &mut Vec<Vector3<f64>>| -> u32 {
            *index.entry(p).or_insert_with(|| {
                vertices.push(
                    Vector3::new(p[0] as f64, p[1] as f64, p[2] as f64) * 2.0 / n as f64
                        - Vector3::repeat(1.0),
                );
                (vertices.len() - 1) as u32
            })
        };
        let m = n as i64;
        for axis in 0..3 {
            for side in [0, m] {
                for i in 0..m {
                    for j in 0..m {
                        let corner = |di: i64, dj: i64| {
                            let mut p = [0i64; 3];
                            p[axis] = side;
                            p[(axis + 1) % 3] = i + di;
                            p[(axis + 2) % 3] = j + dj;
                            p
                        };
                        let q = [corner(0, 0), corner(1, 0), corner(1, 1), corner(0, 1)]
                            .map(|p| at(p, &mut vertices));
                        if side == m {
                            triangles.push([q[0], q[1], q[2]]);
                            triangles.push([q[0], q[2], q[3]]);
                        } else {
                            triangles.push([q[0], q[2], q[1]]);
                            triangles.push([q[0], q[3], q[2]]);
                        }
                    }
                }
            }
        }
        TriangleMesh::new(vertices, triangles)
    }

    #[test]
    fn remeshing_a_cube_keeps_it_closed_and_on_its_faces() -> Result<(), RemeshError> {
        let original = cube(4)?;
        assert!(original.topology().is_closed_and_oriented());
        let options = Options {
            target_edge: 0.3,
            keep_regions: false,
        };
        let surfaces = remesh(&original, &[], options, 5)?;
        let (last, _) = surfaces.last().ok_or(RemeshError::NotClosed)?;
        assert!(last.topology().is_closed_and_oriented());
        assert!(last.triangles().len() > original.triangles().len());
        for v in last.vertices() {
            let largest = v.x.abs().max(v.y.abs()).max(v.z.abs());
            assert!((largest - 1.0).abs() < 1e-9, "a vertex left the cube");
        }
        Ok(())
    }
}
