//! One shared surface per interface between two labels, from a labelled
//! grid (multi-label surface nets on the voxel faces).
//!
//! Every face between two voxels of different labels becomes a quad on the
//! cell corners, which are shared by every label that meets there. The
//! corners are then smoothed, each kept within its cell: a corner inside an
//! interface moves with all its neighbours, a corner on a junction line
//! (where three or more labels meet) only along that line, and a corner where
//! junction lines meet stays put (Frisken 2022, "SurfaceNets for multi-label
//! segmentations with preservation of sharp boundaries", J. Comput. Graph.
//! Tech. 11(1), as the method; the code is written here). Each quad is split
//! along the diagonal that gives the larger smallest angle, once, for both
//! sides. So the surfaces are
//! gap-free and overlap-free by construction: an interface is one set of
//! triangles, seen from either side, and the triangles are close to
//! right isosceles ones of one size.
//!
//! Before extraction each label is made edge-manifold: where two voxels of a
//! label touch only along an edge, one of the two voxels between them joins
//! the label (or, where those are of a higher kind, one of the two leaves
//! it), so that every label's surface is closed and every edge of it is shared
//! by exactly two of its triangles.

use std::collections::{BTreeMap, HashMap};

use crate::grid::Grid;

/// The shared surfaces of a labelled grid.
#[derive(Clone, Debug)]
pub struct Surfaces {
    /// Every vertex, in the grid's frame.
    pub vertices: Vec<[f64; 3]>,
    /// Triangles per interface `(a, b)` with `a < b`, each facing from `a`
    /// toward `b`.
    pub interfaces: BTreeMap<(u8, u8), Vec<[u32; 3]>>,
    /// Voxels changed to make every label edge-manifold, and edges where it
    /// could not be done.
    pub repaired: usize,
    pub unrepaired: usize,
    /// Vertices free to move, on junction lines, and fixed.
    pub classes: [usize; 3],
}

impl Surfaces {
    /// The closed, outward surface of `label`: its vertices (in the shared
    /// numbering, `global[i]` for local vertex `i`) and triangles.
    pub fn body(&self, label: u8) -> (Vec<[f64; 3]>, Vec<[u32; 3]>, Vec<u32>) {
        let mut local: HashMap<u32, u32> = HashMap::new();
        let mut global = Vec::new();
        let mut triangles = Vec::new();
        for (&(a, b), list) in &self.interfaces {
            let flip = if a == label {
                false
            } else if b == label {
                true
            } else {
                continue;
            };
            for t in list {
                let mut out = [0u32; 3];
                for (slot, &v) in out.iter_mut().zip(t) {
                    *slot = *local.entry(v).or_insert_with(|| {
                        global.push(v);
                        (global.len() - 1) as u32
                    });
                }
                if flip {
                    out.swap(1, 2);
                }
                triangles.push(out);
            }
        }
        let vertices = global.iter().map(|&g| self.vertices[g as usize]).collect();
        (vertices, triangles, global)
    }
}

/// The label of each coarse cell: the most common of the `factor³` voxels
/// it covers. A tie goes to the tied label of the voxel nearest the cell's
/// lowest corner, so that no kind of label gains at its neighbours' expense
/// (with ties to the higher kind, bone and skin grew by 5–40 %).
pub fn coarsen(grid: &Grid, labels: &[u8], factor: usize) -> (Grid, Vec<u8>) {
    let coarse = grid.coarsened(factor);
    let mut out = vec![0u8; coarse.len()];
    let mut counts: Vec<(u8, u16)> = Vec::with_capacity(factor * factor * factor);
    for k in 0..coarse.n[2] {
        for j in 0..coarse.n[1] {
            for i in 0..coarse.n[0] {
                counts.clear();
                for c in 0..factor {
                    for b in 0..factor {
                        for a in 0..factor {
                            let l =
                                labels[grid.index(i * factor + a, j * factor + b, k * factor + c)];
                            match counts.iter_mut().find(|(x, _)| *x == l) {
                                Some(entry) => entry.1 += 1,
                                None => counts.push((l, 1)),
                            }
                        }
                    }
                }
                // The first of the most common, in the order the voxels were
                // met from the lowest corner.
                let most = counts.iter().map(|c| c.1).max().unwrap_or(0);
                let best = counts.iter().find(|c| c.1 == most).map_or(0, |c| c.0);
                out[coarse.index(i, j, k)] = best;
            }
        }
    }
    (coarse, out)
}

/// Joins the pieces into which coarsening broke a label of `which` (a thin
/// tendon of two cells across can lose a cell to the majority): from the
/// label's largest piece, the shortest path of face-neighbouring cells that
/// each hold at least one of the label's voxels is found to every other
/// piece, and those cells join the label. Returns the cells changed.
pub fn bridge_pieces(
    coarse: &Grid,
    cells: &mut [u8],
    fine: &Grid,
    labels: &[u8],
    factor: usize,
    which: &[bool],
) -> usize {
    use std::collections::VecDeque;
    let faces: [[i64; 3]; 6] = [
        [1, 0, 0],
        [-1, 0, 0],
        [0, 1, 0],
        [0, -1, 0],
        [0, 0, 1],
        [0, 0, -1],
    ];
    let neighbour = |at: usize, d: [i64; 3]| {
        let p = coarse.ijk(at);
        let mut q = [0usize; 3];
        for axis in 0..3 {
            let v = p[axis] as i64 + d[axis];
            if v < 0 || v >= coarse.n[axis] as i64 {
                return None;
            }
            q[axis] = v as usize;
        }
        Some(coarse.index(q[0], q[1], q[2]))
    };
    let holds = |at: usize, label: u8| {
        let [i, j, k] = coarse.ijk(at);
        (0..factor).any(|c| {
            (0..factor).any(|b| {
                (0..factor).any(|a| {
                    labels[fine.index(i * factor + a, j * factor + b, k * factor + c)] == label
                })
            })
        })
    };
    let mut changed = 0;
    for (label, _) in which.iter().enumerate().filter(|(_, w)| **w) {
        let label = label as u8;
        // The label's pieces.
        let mut piece = vec![u32::MAX; cells.len()];
        let mut members: Vec<Vec<usize>> = Vec::new();
        let mut queue = VecDeque::new();
        for start in 0..cells.len() {
            if cells[start] != label || piece[start] != u32::MAX {
                continue;
            }
            let id = members.len() as u32;
            piece[start] = id;
            queue.push_back(start);
            let mut list = Vec::new();
            while let Some(at) = queue.pop_front() {
                list.push(at);
                for d in faces {
                    if let Some(next) = neighbour(at, d) {
                        if cells[next] == label && piece[next] == u32::MAX {
                            piece[next] = id;
                            queue.push_back(next);
                        }
                    }
                }
            }
            members.push(list);
        }
        if members.len() < 2 {
            continue;
        }
        let main = (0..members.len())
            .max_by_key(|&p| members[p].len())
            .unwrap_or(0) as u32;
        // Breadth first from the main piece through cells holding the label.
        let mut parent: HashMap<usize, usize> = HashMap::new();
        let mut joined = vec![false; members.len()];
        joined[main as usize] = true;
        for &at in &members[main as usize] {
            queue.push_back(at);
            parent.insert(at, at);
        }
        while let Some(at) = queue.pop_front() {
            for d in faces {
                let Some(next) = neighbour(at, d) else {
                    continue;
                };
                if parent.contains_key(&next) {
                    continue;
                }
                let other = piece[next];
                if other != u32::MAX && !joined[other as usize] {
                    // Reached another piece: the path back joins the label,
                    // and the piece's cells carry the search on.
                    joined[other as usize] = true;
                    parent.insert(next, at);
                    let mut back = at;
                    while cells[back] != label {
                        cells[back] = label;
                        changed += 1;
                        back = parent.get(&back).copied().unwrap_or(back);
                    }
                    for &c in &members[other as usize] {
                        if let std::collections::hash_map::Entry::Vacant(slot) = parent.entry(c) {
                            slot.insert(c);
                            queue.push_back(c);
                        }
                    }
                    continue;
                }
                if other == u32::MAX && holds(next, label) {
                    parent.insert(next, at);
                    queue.push_back(next);
                }
            }
        }
    }
    changed
}

/// Pads a grid by one voxel of label 0 on every side.
pub fn padded(grid: &Grid, labels: &[u8]) -> (Grid, Vec<u8>) {
    let n = grid.n.map(|n| n + 2);
    let out_grid = Grid {
        origin: grid.origin.map(|o| o - grid.h),
        h: grid.h,
        n,
    };
    let mut out = vec![0u8; out_grid.len()];
    for k in 0..grid.n[2] {
        for j in 0..grid.n[1] {
            for i in 0..grid.n[0] {
                out[out_grid.index(i + 1, j + 1, k + 1)] = labels[grid.index(i, j, k)];
            }
        }
    }
    (out_grid, out)
}

/// Makes every label edge-manifold (see the module documentation). Labels
/// are ordered by `rank` (lower is stronger), then by number; every change
/// gives a voxel to a stronger label, so the repair ends. Where a label
/// touches itself only along an edge, one of the two voxels between joins it
/// if it is the stronger; otherwise one of its own two voxels joins the
/// stronger of the two between. Returns the voxels changed and the problems
/// left after `passes` (0 when it ended).
pub fn make_manifold(grid: &Grid, labels: &mut [u8], rank: &[u8], passes: usize) -> (usize, usize) {
    let alone: Vec<u8> = (0..=u8::MAX).collect();
    make_manifold_grouped(grid, labels, rank, &alone, passes)
}

/// [`make_manifold`], and also every group of labels that is drawn as one
/// body (`group[l]` names the group of label `l`; tissue round 18: a common
/// tendon and the muscle that carries it, `arm-surfaces.json`'s `joined`):
/// where two voxels of a group touch only along an edge, with the two voxels
/// between outside the group, the same repair is made, so that the group's
/// joined surface is closed as well as each of its labels'.
pub fn make_manifold_grouped(
    grid: &Grid,
    labels: &mut [u8],
    rank: &[u8],
    group: &[u8],
    passes: usize,
) -> (usize, usize) {
    let strength = |l: u8| (rank[l as usize], l);
    let of = |l: u8| group.get(l as usize).copied().unwrap_or(l);
    // Whether `a` and `b` (diagonal) touch only along their edge, with `x`
    // and `y` between: for one label, or for one group.
    let pinched = |a: u8, x: u8, y: u8, b: u8| {
        (a == b && x != a && y != a) || (of(a) == of(b) && of(x) != of(a) && of(y) != of(a))
    };
    let mut changed = 0;
    for _ in 0..passes {
        let mut found = 0;
        for axis in 0..3 {
            let (b, c) = ((axis + 1) % 3, (axis + 2) % 3);
            let mut e = [[0usize; 3]; 2];
            e[0][b] = 1;
            e[1][c] = 1;
            for k in 0..grid.n[2] - e[0][2].max(e[1][2]) {
                for j in 0..grid.n[1] - e[0][1].max(e[1][1]) {
                    for i in 0..grid.n[0] - e[0][0].max(e[1][0]) {
                        let p = [i, j, k];
                        let at = |d: [usize; 3]| grid.index(p[0] + d[0], p[1] + d[1], p[2] + d[2]);
                        let v00 = at([0, 0, 0]);
                        let v10 = at(e[0]);
                        let v01 = at(e[1]);
                        let v11 = at([e[0][0] + e[1][0], e[0][1] + e[1][1], e[0][2] + e[1][2]]);
                        let (l00, l10, l01, l11) =
                            (labels[v00], labels[v10], labels[v01], labels[v11]);
                        let (keep, between, own) = if pinched(l00, l10, l01, l11) {
                            (l00, [v10, v01], v00)
                        } else if pinched(l10, l00, l11, l01) {
                            (l10, [v00, v11], v10)
                        } else {
                            continue;
                        };
                        found += 1;
                        // The weaker of the two between, and the stronger.
                        let (weak, strong) =
                            if strength(labels[between[0]]) >= strength(labels[between[1]]) {
                                (between[0], between[1])
                            } else {
                                (between[1], between[0])
                            };
                        if strength(keep) < strength(labels[weak]) {
                            labels[weak] = keep;
                        } else {
                            labels[own] = labels[strong];
                        }
                        changed += 1;
                    }
                }
            }
        }
        if found == 0 {
            return (changed, 0);
        }
    }
    // What is left after the last pass.
    let mut left = 0;
    for axis in 0..3 {
        let (b, c) = ((axis + 1) % 3, (axis + 2) % 3);
        let mut e = [[0usize; 3]; 2];
        e[0][b] = 1;
        e[1][c] = 1;
        for k in 0..grid.n[2] - e[0][2].max(e[1][2]) {
            for j in 0..grid.n[1] - e[0][1].max(e[1][1]) {
                for i in 0..grid.n[0] - e[0][0].max(e[1][0]) {
                    let p = [i, j, k];
                    let at =
                        |d: [usize; 3]| labels[grid.index(p[0] + d[0], p[1] + d[1], p[2] + d[2])];
                    let (l00, l10, l01, l11) = (
                        at([0, 0, 0]),
                        at(e[0]),
                        at(e[1]),
                        at([e[0][0] + e[1][0], e[0][1] + e[1][1], e[0][2] + e[1][2]]),
                    );
                    if pinched(l00, l10, l01, l11) || pinched(l10, l00, l11, l01) {
                        left += 1;
                    }
                }
            }
        }
    }
    (changed, left)
}

/// How many quads use an edge, the interface of the first, and whether
/// all are of that interface.
type EdgeUse = (u32, (u8, u8), bool);

/// Builds the shared surfaces of a padded labelled grid (label 0 on every
/// face), smoothing with `rounds` Taubin rounds, each vertex kept within
/// `clamp` of a cell of its corner along each axis.
pub fn extract(grid: &Grid, labels: &[u8], rounds: usize, clamp: f64) -> Surfaces {
    let corners = [grid.n[0] + 1, grid.n[1] + 1, grid.n[2] + 1];
    let corner_index = |i: usize, j: usize, k: usize| i + corners[0] * (j + corners[1] * k);
    let mut vertex_of: HashMap<usize, u32> = HashMap::new();
    let mut positions: Vec<[f64; 3]> = Vec::new();
    let mut vertex = |i: usize, j: usize, k: usize| -> u32 {
        *vertex_of.entry(corner_index(i, j, k)).or_insert_with(|| {
            positions.push([
                grid.origin[0] + i as f64 * grid.h,
                grid.origin[1] + j as f64 * grid.h,
                grid.origin[2] + k as f64 * grid.h,
            ]);
            (positions.len() - 1) as u32
        })
    };
    // Quads, each with its interface and facing from the lower label.
    let mut quads: Vec<([u32; 4], (u8, u8))> = Vec::new();
    for k in 0..grid.n[2] {
        for j in 0..grid.n[1] {
            for i in 0..grid.n[0] {
                let here = labels[grid.index(i, j, k)];
                for axis in 0..3 {
                    let mut q = [i, j, k];
                    q[axis] += 1;
                    if q[axis] >= grid.n[axis] {
                        continue;
                    }
                    let there = labels[grid.index(q[0], q[1], q[2])];
                    if here == there {
                        continue;
                    }
                    // The face at the plane q[axis], its corners counter-
                    // clockwise seen along +axis.
                    let (b, c) = ((axis + 1) % 3, (axis + 2) % 3);
                    let mut corner = |db: usize, dc: usize| {
                        let mut p = [i, j, k];
                        p[axis] += 1;
                        p[b] += db;
                        p[c] += dc;
                        vertex(p[0], p[1], p[2])
                    };
                    let mut quad = [corner(0, 0), corner(1, 0), corner(1, 1), corner(0, 1)];
                    // The face looks from `here` toward `there`.
                    if here > there {
                        quad.reverse();
                    }
                    quads.push((quad, (here.min(there), here.max(there))));
                }
            }
        }
    }
    let count = positions.len();
    // Edges: how many quads use each, and whether all are of one interface.
    let mut edges: HashMap<(u32, u32), EdgeUse> = HashMap::new();
    for (quad, key) in &quads {
        for s in 0..4 {
            let (a, b) = (quad[s], quad[(s + 1) % 4]);
            let entry = edges.entry((a.min(b), a.max(b))).or_insert((0, *key, true));
            entry.0 += 1;
            if entry.1 != *key {
                entry.2 = false;
            }
        }
    }
    let mut neighbours: Vec<Vec<u32>> = vec![Vec::new(); count];
    let mut junction: Vec<Vec<u32>> = vec![Vec::new(); count];
    for (&(a, b), &(uses, _, same)) in &edges {
        neighbours[a as usize].push(b);
        neighbours[b as usize].push(a);
        if uses != 2 || !same {
            junction[a as usize].push(b);
            junction[b as usize].push(a);
        }
    }
    // The map's order changes from run to run; the sums of the smoothing
    // must not, or the build would not be reproducible bit for bit.
    for list in neighbours.iter_mut().chain(junction.iter_mut()) {
        list.sort_unstable();
    }
    // 0 free, 1 on a junction line, 2 fixed.
    let class: Vec<u8> = (0..count)
        .map(|v| match junction[v].len() {
            0 => 0,
            2 => 1,
            _ => 2,
        })
        .collect();
    let mut classes = [0usize; 3];
    for &c in &class {
        classes[c as usize] += 1;
    }
    let reach = clamp * grid.h;
    let home: Vec<[f64; 3]> = positions.clone();
    let mut next = positions.clone();
    for _ in 0..rounds {
        for factor in [0.5, -0.53] {
            for v in 0..count {
                let list = match class[v] {
                    0 => &neighbours[v],
                    1 => &junction[v],
                    _ => {
                        next[v] = positions[v];
                        continue;
                    }
                };
                let mut mean = [0.0; 3];
                for &u in list {
                    for axis in 0..3 {
                        mean[axis] += positions[u as usize][axis] / list.len() as f64;
                    }
                }
                for axis in 0..3 {
                    let moved = positions[v][axis] + factor * (mean[axis] - positions[v][axis]);
                    next[v][axis] = moved.clamp(home[v][axis] - reach, home[v][axis] + reach);
                }
            }
            std::mem::swap(&mut positions, &mut next);
        }
    }
    let mut interfaces: BTreeMap<(u8, u8), Vec<[u32; 3]>> = BTreeMap::new();
    // The smallest angle of a triangle, in radians.
    let smallest = |t: [u32; 3]| {
        let p = t.map(|v| positions[v as usize]);
        let side = |a: [f64; 3], b: [f64; 3]| [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let angle = |u: [f64; 3], v: [f64; 3]| {
            let dot = u[0] * v[0] + u[1] * v[1] + u[2] * v[2];
            let nu = (u[0] * u[0] + u[1] * u[1] + u[2] * u[2]).sqrt();
            let nv = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
            if nu * nv == 0.0 {
                0.0
            } else {
                (dot / (nu * nv)).clamp(-1.0, 1.0).acos()
            }
        };
        let a = angle(side(p[0], p[1]), side(p[0], p[2]));
        let b = angle(side(p[1], p[2]), side(p[1], p[0]));
        a.min(b).min(std::f64::consts::PI - a - b)
    };
    for (quad, key) in quads {
        let [a, b, c, d] = quad;
        let list = interfaces.entry(key).or_default();
        // The diagonal whose two triangles have the larger smallest angle.
        let along_ac = smallest([a, b, c]).min(smallest([a, c, d]));
        let along_bd = smallest([a, b, d]).min(smallest([b, c, d]));
        if along_ac >= along_bd {
            list.push([a, b, c]);
            list.push([a, c, d]);
        } else {
            list.push([a, b, d]);
            list.push([b, c, d]);
        }
    }
    Surfaces {
        vertices: positions,
        interfaces,
        repaired: 0,
        unrepaired: 0,
        classes,
    }
}

/// Measures of how even a surface's triangles are.
#[derive(Clone, Copy, Debug, Default)]
pub struct Quality {
    pub triangles: usize,
    pub vertices: usize,
    pub mean_edge: f64,
    /// Coefficient of variation of the edge lengths.
    pub edge_cv: f64,
    pub shortest_edge: f64,
    pub longest_edge: f64,
    /// The smallest angle of any triangle, its 5th percentile and the mean
    /// of each triangle's smallest angle, in degrees.
    pub min_angle: f64,
    pub min_angle_p5: f64,
    pub min_angle_mean: f64,
    /// Shares of triangles whose smallest angle is under 20° and under 5°.
    pub below_20: f64,
    pub below_5: f64,
    /// The largest and 95th percentile of the radius ratio R / 2r (1 for an
    /// equilateral triangle).
    pub radius_ratio_max: f64,
    pub radius_ratio_p95: f64,
    /// The ratio of the largest to the smallest triangle area (degenerate
    /// triangles left out) and the area's coefficient of variation.
    pub area_cv: f64,
}

pub fn quality(vertices: &[[f64; 3]], triangles: &[[u32; 3]]) -> Quality {
    let mut edges = Vec::new();
    let mut angles = Vec::new();
    let mut ratios = Vec::new();
    let mut areas = Vec::new();
    let length =
        |a: [f64; 3], b: [f64; 3]| (0..3).map(|x| (a[x] - b[x]).powi(2)).sum::<f64>().sqrt();
    let mut seen = std::collections::HashSet::new();
    for t in triangles {
        let p = t.map(|i| vertices[i as usize]);
        let l = [length(p[1], p[2]), length(p[2], p[0]), length(p[0], p[1])];
        for s in 0..3 {
            let (a, b) = (t[(s + 1) % 3], t[(s + 2) % 3]);
            if seen.insert((a.min(b), a.max(b))) {
                edges.push(l[s]);
            }
        }
        let s = 0.5 * (l[0] + l[1] + l[2]);
        let area = (s * (s - l[0]) * (s - l[1]) * (s - l[2])).max(0.0).sqrt();
        areas.push(area);
        let angle = |a: f64, b: f64, c: f64| {
            ((b * b + c * c - a * a) / (2.0 * b * c))
                .clamp(-1.0, 1.0)
                .acos()
                .to_degrees()
        };
        let smallest = angle(l[0], l[1], l[2])
            .min(angle(l[1], l[2], l[0]))
            .min(angle(l[2], l[0], l[1]));
        angles.push(if smallest.is_finite() { smallest } else { 0.0 });
        let ratio = if area > 0.0 {
            let circum = l[0] * l[1] * l[2] / (4.0 * area);
            let inradius = area / s;
            circum / (2.0 * inradius)
        } else {
            f64::INFINITY
        };
        ratios.push(ratio);
    }
    let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len().max(1) as f64;
    let cv = |v: &[f64]| {
        let m = mean(v);
        (v.iter().map(|x| (x - m).powi(2)).sum::<f64>() / v.len().max(1) as f64).sqrt() / m
    };
    let percentile = |v: &mut Vec<f64>, p: f64| {
        v.sort_by(f64::total_cmp);
        v.get(((v.len() as f64 - 1.0) * p).round() as usize)
            .copied()
            .unwrap_or(f64::NAN)
    };
    let mut sorted_angles = angles.clone();
    let mut sorted_ratios = ratios.clone();
    Quality {
        triangles: triangles.len(),
        vertices: vertices.len(),
        mean_edge: mean(&edges),
        edge_cv: cv(&edges),
        shortest_edge: edges.iter().copied().fold(f64::INFINITY, f64::min),
        longest_edge: edges.iter().copied().fold(0.0, f64::max),
        min_angle: angles.iter().copied().fold(f64::INFINITY, f64::min),
        min_angle_p5: percentile(&mut sorted_angles, 0.05),
        min_angle_mean: mean(&angles),
        below_20: angles.iter().filter(|&&a| a < 20.0).count() as f64 / angles.len().max(1) as f64,
        below_5: angles.iter().filter(|&&a| a < 5.0).count() as f64 / angles.len().max(1) as f64,
        radius_ratio_max: ratios.iter().copied().fold(0.0, f64::max),
        radius_ratio_p95: percentile(&mut sorted_ratios, 0.95),
        area_cv: cv(&areas),
    }
}

/// Whether every edge of `triangles` is used by exactly two of them, in
/// opposite directions.
pub fn closed_and_oriented(triangles: &[[u32; 3]]) -> bool {
    let mut directed: HashMap<(u32, u32), i32> = HashMap::new();
    for t in triangles {
        for s in 0..3 {
            let (a, b) = (t[s], t[(s + 1) % 3]);
            *directed.entry((a, b)).or_default() += 1;
        }
    }
    directed
        .iter()
        .all(|(&(a, b), &n)| n == 1 && directed.get(&(b, a)) == Some(&1))
}

/// The volume a closed outward surface encloses.
pub fn enclosed_volume(vertices: &[[f64; 3]], triangles: &[[u32; 3]]) -> f64 {
    triangles
        .iter()
        .map(|t| {
            let [a, b, c] = t.map(|i| vertices[i as usize]);
            (a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0])
                + a[2] * (b[0] * c[1] - b[1] * c[0]))
                / 6.0
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A padded grid of three labels: two blocks side by side and a third
    /// across the top of both, so that a junction line runs between them.
    fn three_blocks() -> (Grid, Vec<u8>) {
        let grid = Grid {
            origin: [0.0; 3],
            h: 1.0,
            n: [8, 6, 6],
        };
        let mut labels = vec![0u8; grid.len()];
        for k in 1..5 {
            for j in 1..5 {
                for i in 1..7 {
                    labels[grid.index(i, j, k)] = if k == 4 {
                        3
                    } else if i < 4 {
                        1
                    } else {
                        2
                    };
                }
            }
        }
        (grid, labels)
    }

    #[test]
    fn every_label_gets_a_closed_surface_sharing_its_interfaces() {
        let (grid, labels) = three_blocks();
        let surfaces = extract(&grid, &labels, 8, 0.45);
        for label in 1..=3u8 {
            let (v, t, _) = surfaces.body(label);
            assert!(closed_and_oriented(&t), "label {label}");
            let voxels = labels.iter().filter(|&&l| l == label).count() as f64;
            let volume = enclosed_volume(&v, &t);
            assert!(
                (volume / voxels - 1.0).abs() < 0.35,
                "label {label}: {volume} against {voxels}"
            );
        }
        // The volumes of the three add up to the outer surface's.
        let total: f64 = (1..=3u8)
            .map(|l| {
                let (v, t, _) = surfaces.body(l);
                enclosed_volume(&v, &t)
            })
            .sum();
        let outer: f64 = {
            let mut all = Vec::new();
            for (&(a, _), list) in &surfaces.interfaces {
                if a == 0 {
                    all.extend(list.iter().map(|t| [t[0], t[2], t[1]]));
                }
            }
            enclosed_volume(&surfaces.vertices, &all)
        };
        assert!(
            (total - outer).abs() < 1e-9 * outer,
            "{total} against {outer}"
        );
        // The interface between 1 and 2 is one set of triangles.
        assert!(surfaces.interfaces.contains_key(&(1, 2)));
        assert!(surfaces.classes[1] > 0 && surfaces.classes[2] > 0);
    }

    #[test]
    fn a_tendon_broken_by_coarsening_is_joined_again() {
        let fine = Grid {
            origin: [0.0; 3],
            h: 1.0,
            n: [6, 2, 2],
        };
        let mut labels = vec![1u8; fine.len()];
        // The middle cell is the other label but for one voxel.
        for k in 0..2 {
            for j in 0..2 {
                for i in 2..4 {
                    labels[fine.index(i, j, k)] = 2;
                }
            }
        }
        labels[fine.index(2, 0, 0)] = 1;
        let (coarse, mut cells) = coarsen(&fine, &labels, 2);
        assert_eq!(cells, vec![1, 2, 1]);
        let changed = bridge_pieces(
            &coarse,
            &mut cells,
            &fine,
            &labels,
            2,
            &[false, true, false],
        );
        assert_eq!((changed, cells), (1, vec![1, 1, 1]));
    }

    #[test]
    fn an_edge_touching_pair_is_joined() {
        let grid = Grid {
            origin: [0.0; 3],
            h: 1.0,
            n: [5, 5, 4],
        };
        let mut labels = vec![0u8; grid.len()];
        for k in 1..3 {
            labels[grid.index(1, 1, k)] = 1;
            labels[grid.index(2, 2, k)] = 1;
            labels[grid.index(2, 1, k)] = 2;
        }
        let rank = [7u8, 3, 3];
        let (changed, left) = make_manifold(&grid, &mut labels, &rank, 10);
        assert!(changed > 0 && left == 0);
        let surfaces = extract(&grid, &labels, 0, 0.45);
        for label in 1..=2u8 {
            let (_, t, _) = surfaces.body(label);
            if !t.is_empty() {
                assert!(closed_and_oriented(&t), "label {label}");
            }
        }
    }

    #[test]
    fn a_tendon_and_its_muscle_drawn_as_one_body_are_closed_together() {
        // A muscle (1) and its common tendon (2), drawn as one body, touch
        // only along an edge, with two other muscles (3, 4) in the voxels
        // between: each label alone is closed, their union is not until the
        // grouped repair joins them.
        let grid = Grid {
            origin: [0.0; 3],
            h: 1.0,
            n: [5, 5, 4],
        };
        let mut labels = vec![0u8; grid.len()];
        for k in 1..3 {
            labels[grid.index(1, 1, k)] = 1;
            labels[grid.index(2, 2, k)] = 2;
            labels[grid.index(2, 1, k)] = 3;
            labels[grid.index(1, 2, k)] = 4;
        }
        let rank = [7u8, 3, 3, 3, 3];
        let union = |labels: &[u8]| -> Vec<[u32; 3]> {
            let surfaces = extract(&grid, labels, 0, 0.45);
            let inside = |l: u8| l == 1 || l == 2;
            let mut triangles = Vec::new();
            for (&(a, b), list) in &surfaces.interfaces {
                match (inside(a), inside(b)) {
                    (true, false) => triangles.extend(list.iter().copied()),
                    (false, true) => triangles.extend(list.iter().map(|t| [t[0], t[2], t[1]])),
                    _ => {}
                }
            }
            triangles
        };
        let mut alone = labels.clone();
        make_manifold(&grid, &mut alone, &rank, 10);
        assert!(!closed_and_oriented(&union(&alone)));
        let mut group: Vec<u8> = (0..=u8::MAX).collect();
        group[2] = 1;
        let (changed, left) = make_manifold_grouped(&grid, &mut labels, &rank, &group, 10);
        assert!(changed > 0 && left == 0);
        assert!(closed_and_oriented(&union(&labels)));
        let surfaces = extract(&grid, &labels, 0, 0.45);
        for label in 1..=4u8 {
            let (_, t, _) = surfaces.body(label);
            if !t.is_empty() {
                assert!(closed_and_oriented(&t), "label {label}");
            }
        }
    }

    #[test]
    fn an_even_grid_of_right_triangles_measures_as_such() {
        let vertices = vec![
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [1.0, 1.0, 0.0],
            [0.0, 1.0, 0.0],
        ];
        let q = quality(&vertices, &[[0, 1, 2], [0, 2, 3]]);
        assert!((q.min_angle - 45.0).abs() < 1e-9);
        // R = √2 / 2, r = 1 / (2 + √2): R / 2r = (1 + √2) / 2.
        assert!((q.radius_ratio_max - (1.0 + 2f64.sqrt()) / 2.0).abs() < 1e-12);
        assert!(q.edge_cv > 0.0);
    }
}
