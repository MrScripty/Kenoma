//! Which voxels of a grid lie inside a closed surface, or inside a set of
//! hexahedral elements.
//!
//! A surface is voxelised by rays along each of the three axes through the
//! voxel centres: along each ray a centre is inside when an odd number of
//! the surface's crossings lie below it. A voxel is inside when at least two
//! of the three directions say so, which keeps a small hole or a stray
//! sliver of an atlas surface from filling or emptying a whole row.

use nalgebra::{Matrix3, Vector3};

use crate::grid::Grid;

/// The voxels of a sub-box of a grid that a body occupies.
#[derive(Clone, Debug)]
pub struct Mask {
    /// The sub-box's lowest voxel in the grid.
    pub lo: [usize; 3],
    /// Its size in voxels.
    pub n: [usize; 3],
    /// Whether each voxel of the sub-box is inside, in the grid's order.
    pub inside: Vec<bool>,
}

impl Mask {
    pub fn empty() -> Self {
        Self {
            lo: [0; 3],
            n: [0; 3],
            inside: Vec::new(),
        }
    }

    #[inline]
    pub fn local(&self, i: usize, j: usize, k: usize) -> usize {
        i + self.n[0] * (j + self.n[1] * k)
    }

    /// The grid index of every inside voxel.
    pub fn grid_indices<'a>(&'a self, grid: &'a Grid) -> impl Iterator<Item = usize> + 'a {
        (0..self.inside.len())
            .filter(|&local| self.inside[local])
            .map(move |local| {
                let i = local % self.n[0];
                let rest = local / self.n[0];
                let (j, k) = (rest % self.n[1], rest / self.n[1]);
                grid.index(self.lo[0] + i, self.lo[1] + j, self.lo[2] + k)
            })
    }

    pub fn count(&self) -> usize {
        self.inside.iter().filter(|&&x| x).count()
    }
}

/// The sub-box of `grid` whose voxel centres lie within `lo..hi`.
fn sub_box(grid: &Grid, lo: [f64; 3], hi: [f64; 3]) -> Option<([usize; 3], [usize; 3])> {
    let mut first = [0; 3];
    let mut size = [0; 3];
    for axis in 0..3 {
        let (a, b) = grid.span(axis, lo[axis], hi[axis]);
        if b <= a {
            return None;
        }
        first[axis] = a;
        size[axis] = b - a;
    }
    Some((first, size))
}

/// Small offsets of the rays from the voxel centres, in voxels, so that a
/// ray never passes exactly through a vertex or along an edge of a surface
/// drawn on round numbers.
const RAY_OFFSET: [f64; 2] = [1.234_567e-5, 2.345_678_9e-5];

/// The voxels of `grid` inside the closed surface (`vertices` in the
/// grid's frame, `triangles` indexing them).
pub fn surface_mask(grid: &Grid, vertices: &[[f64; 3]], triangles: &[[u32; 3]]) -> Mask {
    let mut lo = [f64::INFINITY; 3];
    let mut hi = [f64::NEG_INFINITY; 3];
    for v in vertices {
        for axis in 0..3 {
            lo[axis] = lo[axis].min(v[axis]);
            hi[axis] = hi[axis].max(v[axis]);
        }
    }
    let Some((first, n)) = sub_box(grid, lo, hi) else {
        return Mask::empty();
    };
    let len = n[0] * n[1] * n[2];
    let mut votes = vec![0u8; len];
    let h = grid.h;
    for axis in 0..3 {
        let (a, b) = ((axis + 1) % 3, (axis + 2) % 3);
        // Crossings along each ray of this direction, by (a, b) column.
        let mut crossings: Vec<Vec<f64>> = vec![Vec::new(); n[a] * n[b]];
        let ray = |index: usize, which: usize, slot: usize| {
            grid.origin[which] + ((first[which] + index) as f64 + 0.5 + RAY_OFFSET[slot]) * h
        };
        for t in triangles {
            let p = t.map(|i| vertices.get(i as usize).copied().unwrap_or([0.0; 3]));
            let (amin, amax) = (
                p.iter().map(|q| q[a]).fold(f64::INFINITY, f64::min),
                p.iter().map(|q| q[a]).fold(f64::NEG_INFINITY, f64::max),
            );
            let (bmin, bmax) = (
                p.iter().map(|q| q[b]).fold(f64::INFINITY, f64::min),
                p.iter().map(|q| q[b]).fold(f64::NEG_INFINITY, f64::max),
            );
            let ua = ((amin - grid.origin[a]) / h - 0.5)
                .floor()
                .max(first[a] as f64) as usize;
            let va = (((amax - grid.origin[a]) / h - 0.5).ceil() as usize).min(first[a] + n[a] - 1);
            let ub = ((bmin - grid.origin[b]) / h - 0.5)
                .floor()
                .max(first[b] as f64) as usize;
            let vb = (((bmax - grid.origin[b]) / h - 0.5).ceil() as usize).min(first[b] + n[b] - 1);
            if va < ua || vb < ub {
                continue;
            }
            // The triangle's corners in the (a, b) plane, and its plane.
            let (x0, y0) = (p[0][a], p[0][b]);
            let (x1, y1) = (p[1][a], p[1][b]);
            let (x2, y2) = (p[2][a], p[2][b]);
            let det = (x1 - x0) * (y2 - y0) - (x2 - x0) * (y1 - y0);
            if det == 0.0 {
                continue;
            }
            for ia in ua..=va {
                let x = ray(ia - first[a], a, 0);
                for ib in ub..=vb {
                    let y = ray(ib - first[b], b, 1);
                    let l1 = ((x - x0) * (y2 - y0) - (x2 - x0) * (y - y0)) / det;
                    let l2 = ((x1 - x0) * (y - y0) - (x - x0) * (y1 - y0)) / det;
                    let l0 = 1.0 - l1 - l2;
                    if l0 < 0.0 || l1 < 0.0 || l2 < 0.0 {
                        continue;
                    }
                    let along = l0 * p[0][axis] + l1 * p[1][axis] + l2 * p[2][axis];
                    if let Some(list) = crossings.get_mut((ia - first[a]) + n[a] * (ib - first[b]))
                    {
                        list.push(along);
                    }
                }
            }
        }
        for ib in 0..n[b] {
            for ia in 0..n[a] {
                let Some(list) = crossings.get_mut(ia + n[a] * ib) else {
                    continue;
                };
                if list.is_empty() {
                    continue;
                }
                list.sort_by(f64::total_cmp);
                let mut below = 0;
                for t in 0..n[axis] {
                    let centre = grid.origin[axis] + ((first[axis] + t) as f64 + 0.5) * h;
                    while below < list.len() && list[below] < centre {
                        below += 1;
                    }
                    if below % 2 == 1 {
                        let mut ijk = [0; 3];
                        ijk[axis] = t;
                        ijk[a] = ia;
                        ijk[b] = ib;
                        votes[ijk[0] + n[0] * (ijk[1] + n[1] * ijk[2])] += 1;
                    }
                }
            }
        }
    }
    Mask {
        lo: first,
        n,
        inside: votes.into_iter().map(|v| v >= 2).collect(),
    }
}

/// The voxels of `grid` whose centres lie inside any of the trilinear
/// hexahedra `elements` (eight corners each, in tensor order: corner
/// `a + 2b + 4c` at parameters `(a, b, c)`), corners in the grid's frame.
pub fn element_mask(grid: &Grid, nodes: &[[f64; 3]], elements: &[[usize; 8]]) -> Mask {
    let mut lo = [f64::INFINITY; 3];
    let mut hi = [f64::NEG_INFINITY; 3];
    for v in nodes {
        for axis in 0..3 {
            lo[axis] = lo[axis].min(v[axis]);
            hi[axis] = hi[axis].max(v[axis]);
        }
    }
    let Some((first, n)) = sub_box(grid, lo, hi) else {
        return Mask::empty();
    };
    let mut inside = vec![false; n[0] * n[1] * n[2]];
    for element in elements {
        let corners: Vec<Vector3<f64>> = element
            .iter()
            .map(|&i| Vector3::from(nodes.get(i).copied().unwrap_or([0.0; 3])))
            .collect();
        let mut elo = [f64::INFINITY; 3];
        let mut ehi = [f64::NEG_INFINITY; 3];
        for c in &corners {
            for axis in 0..3 {
                elo[axis] = elo[axis].min(c[axis]);
                ehi[axis] = ehi[axis].max(c[axis]);
            }
        }
        let Some((efirst, en)) = sub_box(grid, elo, ehi) else {
            continue;
        };
        for k in efirst[2]..efirst[2] + en[2] {
            for j in efirst[1]..efirst[1] + en[1] {
                for i in efirst[0]..efirst[0] + en[0] {
                    let point = Vector3::from(grid.centre([i, j, k]));
                    if inside_hexahedron(&corners, &point) {
                        let local =
                            (i - first[0]) + n[0] * ((j - first[1]) + n[1] * (k - first[2]));
                        if let Some(slot) = inside.get_mut(local) {
                            *slot = true;
                        }
                    }
                }
            }
        }
    }
    Mask {
        lo: first,
        n,
        inside,
    }
}

/// Whether `point` lies in the trilinear hexahedron with `corners` (tensor
/// order), found by inverting its map with Newton's method.
fn inside_hexahedron(corners: &[Vector3<f64>], point: &Vector3<f64>) -> bool {
    let mut xi = Vector3::new(0.5, 0.5, 0.5);
    for _ in 0..30 {
        let mut x = Vector3::zeros();
        let mut jacobian = Matrix3::zeros();
        for (index, corner) in corners.iter().enumerate().take(8) {
            let bits = [index & 1, (index >> 1) & 1, (index >> 2) & 1];
            let factor = |axis: usize| {
                if bits[axis] == 1 {
                    xi[axis]
                } else {
                    1.0 - xi[axis]
                }
            };
            let sign = |axis: usize| if bits[axis] == 1 { 1.0 } else { -1.0 };
            let (f0, f1, f2) = (factor(0), factor(1), factor(2));
            x += corner * (f0 * f1 * f2);
            let derivative = Vector3::new(sign(0) * f1 * f2, f0 * sign(1) * f2, f0 * f1 * sign(2));
            jacobian += corner * derivative.transpose();
        }
        let residual = point - x;
        let Some(inverse) = jacobian.try_inverse() else {
            return false;
        };
        let step = inverse * residual;
        xi += step;
        if step.norm() < 1e-10 {
            break;
        }
        if xi.iter().any(|v| v.abs() > 10.0) {
            return false;
        }
    }
    xi.iter().all(|&v| (-1e-9..=1.0 + 1e-9).contains(&v))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A closed, outward triangulated sphere of `radius` about `centre`.
    pub(crate) fn sphere(centre: [f64; 3], radius: f64) -> (Vec<[f64; 3]>, Vec<[u32; 3]>) {
        let (rings, segments) = (24usize, 48usize);
        let mut vertices = vec![[centre[0], centre[1], centre[2] + radius]];
        for r in 1..rings {
            let theta = std::f64::consts::PI * r as f64 / rings as f64;
            for s in 0..segments {
                let phi = 2.0 * std::f64::consts::PI * s as f64 / segments as f64;
                vertices.push([
                    centre[0] + radius * theta.sin() * phi.cos(),
                    centre[1] + radius * theta.sin() * phi.sin(),
                    centre[2] + radius * theta.cos(),
                ]);
            }
        }
        vertices.push([centre[0], centre[1], centre[2] - radius]);
        let bottom = (vertices.len() - 1) as u32;
        let ring = |r: usize, s: usize| (1 + (r - 1) * segments + s % segments) as u32;
        let mut triangles = Vec::new();
        for s in 0..segments {
            triangles.push([0, ring(1, s), ring(1, s + 1)]);
            triangles.push([bottom, ring(rings - 1, s + 1), ring(rings - 1, s)]);
        }
        for r in 1..rings - 1 {
            for s in 0..segments {
                triangles.push([ring(r, s), ring(r + 1, s), ring(r + 1, s + 1)]);
                triangles.push([ring(r, s), ring(r + 1, s + 1), ring(r, s + 1)]);
            }
        }
        (vertices, triangles)
    }

    #[test]
    fn a_sphere_fills_its_volume() {
        let grid = Grid {
            origin: [-12.0; 3],
            h: 0.5,
            n: [48; 3],
        };
        let (v, t) = sphere([0.3, -0.2, 0.1], 10.0);
        let mask = surface_mask(&grid, &v, &t);
        let volume = mask.count() as f64 * 0.125;
        let exact = 4.0 / 3.0 * std::f64::consts::PI * 1000.0;
        assert!(
            (volume / exact - 1.0).abs() < 0.01,
            "{volume} against {exact}"
        );
    }

    #[test]
    fn a_hexahedron_holds_the_centres_inside_it() {
        let grid = Grid {
            origin: [0.0; 3],
            h: 1.0,
            n: [10; 3],
        };
        // A box from (2, 2, 2) to (6, 5, 4), slightly sheared.
        let mut nodes = Vec::new();
        for c in 0..2 {
            for b in 0..2 {
                for a in 0..2 {
                    nodes.push([
                        2.0 + 4.0 * a as f64 + 0.2 * c as f64,
                        2.0 + 3.0 * b as f64,
                        2.0 + 2.0 * c as f64,
                    ]);
                }
            }
        }
        let mask = element_mask(&grid, &nodes, &[[0, 1, 2, 3, 4, 5, 6, 7]]);
        assert_eq!(mask.count(), 4 * 3 * 2);
    }
}
