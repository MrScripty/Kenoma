//! Assembling and solving a plane problem, and measuring its answer.
//!
//! The meshes these functions take are made of squares with sides along the
//! axes and of the triangles cut from such squares (as [`Mesh`] builds
//! them), so that a point's parent coordinates follow from its position
//! directly.

use std::collections::HashMap;

use super::mesh::Mesh;
use super::profile::Profile;
use super::shape::Layout;
use super::{Elastic, Kind, PlaneError};

/// The displacement found at every node, and how many unknowns were solved for.
#[derive(Clone, Debug)]
pub struct Solution {
    pub displacement: Vec<[f64; 2]>,
    /// Displacement components left free: neither prescribed nor tied.
    pub unknowns: usize,
    /// The volume change at each node, for the nodally averaged triangle.
    nodal_dilatation: Option<Vec<f64>>,
}

/// One sample point of a cell in the reference shape: its parent
/// coordinates, its weight times the area it stands for, the nodes' weights
/// and their rates of change along x and y.
struct Sample {
    parent: [f64; 2],
    area: f64,
    value: Vec<f64>,
    gradient: Vec<[f64; 2]>,
}

fn samples(
    layout: Layout,
    coords: &[[f64; 2]],
    rule: &[([f64; 2], f64)],
) -> Result<Vec<Sample>, PlaneError> {
    rule.iter()
        .map(|&(parent, weight)| {
            let w = layout.weights(parent);
            let (mut x_xi, mut x_eta, mut y_xi, mut y_eta) = (0.0, 0.0, 0.0, 0.0);
            for (a, p) in coords.iter().enumerate() {
                x_xi += p[0] * w.d_xi[a];
                x_eta += p[0] * w.d_eta[a];
                y_xi += p[1] * w.d_xi[a];
                y_eta += p[1] * w.d_eta[a];
            }
            let det = x_xi * y_eta - x_eta * y_xi;
            if det <= 0.0 || !det.is_finite() {
                return Err(PlaneError::Inverted);
            }
            let gradient = (0..coords.len())
                .map(|a| {
                    [
                        (y_eta * w.d_xi[a] - y_xi * w.d_eta[a]) / det,
                        (-x_eta * w.d_xi[a] + x_xi * w.d_eta[a]) / det,
                    ]
                })
                .collect();
            Ok(Sample {
                parent,
                area: weight * det,
                value: w.value,
                gradient,
            })
        })
        .collect()
}

/// The volume change `∂u_x/∂x + ∂u_y/∂y` at a sample point as a row over
/// the cell's displacement components `(u_x, u_y)` node by node.
fn divergence_row(sample: &Sample) -> Vec<f64> {
    sample.gradient.iter().flat_map(|g| [g[0], g[1]]).collect()
}

/// The strain `(ε_xx, ε_yy, γ_xy)` at a sample point from the cell's
/// displacements.
fn strain(sample: &Sample, u: &[[f64; 2]]) -> [f64; 3] {
    let mut e = [0.0; 3];
    for (g, d) in sample.gradient.iter().zip(u) {
        e[0] += g[0] * d[0];
        e[1] += g[1] * d[1];
        e[2] += g[1] * d[0] + g[0] * d[1];
    }
    e
}

/// The linear functions `1, ξ, η` a nine-node square's volume change is
/// fitted with.
fn linear_basis(parent: [f64; 2]) -> [f64; 3] {
    [1.0, parent[0], parent[1]]
}

/// Inverse of a symmetric positive definite 3 × 3 matrix.
fn invert3(m: [[f64; 3]; 3]) -> Option<[[f64; 3]; 3]> {
    let det = m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1])
        - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
        + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0]);
    if det.abs() < f64::MIN_POSITIVE {
        return None;
    }
    let c = |i: usize, j: usize| {
        let (i1, i2) = ((i + 1) % 3, (i + 2) % 3);
        let (j1, j2) = ((j + 1) % 3, (j + 2) % 3);
        m[i1][j1] * m[i2][j2] - m[i1][j2] * m[i2][j1]
    };
    let mut inv = [[0.0; 3]; 3];
    for (i, row) in inv.iter_mut().enumerate() {
        for (j, value) in row.iter_mut().enumerate() {
            *value = c(j, i) / det;
        }
    }
    Some(inv)
}

/// How a cell's volume change is formed from its displacements.
enum Dilatation {
    /// At each point, from the displacement there.
    Pointwise,
    /// One mean over the cell: the row giving it.
    Mean(Vec<f64>),
    /// The fit by `1, ξ, η`: rows giving its three coefficients.
    Linear([Vec<f64>; 3]),
    /// Interpolated from the averages at the nodes.
    Nodal,
}

/// The stiffness of one cell, `n × n` over its displacement components
/// node by node, with how its volume change is formed.
fn cell_stiffness(
    kind: Kind,
    coords: &[[f64; 2]],
    material: &Elastic,
) -> Result<(Vec<f64>, Dilatation), PlaneError> {
    let layout = kind.layout();
    let points = samples(layout, coords, &layout.stiffness_rule())?;
    let n = 2 * coords.len();
    let mut k = vec![0.0; n * n];
    let d = material.deviatoric();
    for s in &points {
        for (a, ga) in s.gradient.iter().enumerate() {
            let ba = [[ga[0], 0.0], [0.0, ga[1]], [ga[1], ga[0]]];
            for (b, gb) in s.gradient.iter().enumerate() {
                let bb = [[gb[0], 0.0], [0.0, gb[1]], [gb[1], gb[0]]];
                for i in 0..2 {
                    for j in 0..2 {
                        let mut sum = 0.0;
                        for (p, row) in d.iter().enumerate() {
                            for (q, dpq) in row.iter().enumerate() {
                                sum += ba[p][i] * dpq * bb[q][j];
                            }
                        }
                        k[(2 * a + i) * n + 2 * b + j] += sum * s.area;
                    }
                }
            }
        }
    }
    let kappa = material.bulk_modulus;
    let mut add_outer = |row: &[f64], scale: f64| {
        for (i, ri) in row.iter().enumerate() {
            for (j, rj) in row.iter().enumerate() {
                k[i * n + j] += scale * ri * rj;
            }
        }
    };
    let dilatation = match kind {
        Kind::Q4 | Kind::Q9 | Kind::T3 | Kind::T6 => {
            for s in &points {
                add_outer(&divergence_row(s), kappa * s.area);
            }
            Dilatation::Pointwise
        }
        Kind::Q4Mean => {
            let area: f64 = points.iter().map(|s| s.area).sum();
            let mut mean = vec![0.0; n];
            for s in &points {
                for (m, r) in mean.iter_mut().zip(divergence_row(s)) {
                    *m += r * s.area / area;
                }
            }
            add_outer(&mean, kappa * area);
            Dilatation::Mean(mean)
        }
        Kind::Q9Linear => {
            // Energy ½ κ ∫ (fit)² = ½ κ (G u)ᵀ M⁻¹ (G u), with M = ∫ p pᵀ
            // and G = ∫ p (div row).
            let mut m = [[0.0; 3]; 3];
            let mut g = [vec![0.0; n], vec![0.0; n], vec![0.0; n]];
            for s in &points {
                let p = linear_basis(s.parent);
                let row = divergence_row(s);
                for i in 0..3 {
                    for j in 0..3 {
                        m[i][j] += p[i] * p[j] * s.area;
                    }
                    for (gi, r) in g[i].iter_mut().zip(&row) {
                        *gi += p[i] * r * s.area;
                    }
                }
            }
            let inv = invert3(m).ok_or(PlaneError::Inverted)?;
            for i in 0..3 {
                for j in 0..3 {
                    let scale = kappa * inv[i][j];
                    for (a, ga) in g[i].iter().enumerate() {
                        for (b, gb) in g[j].iter().enumerate() {
                            k[a * n + b] += scale * ga * gb;
                        }
                    }
                }
            }
            let coefficients = [0, 1, 2].map(|i| {
                let mut row = vec![0.0; n];
                for (j, gj) in g.iter().enumerate() {
                    for (r, v) in row.iter_mut().zip(gj) {
                        *r += inv[i][j] * v;
                    }
                }
                row
            });
            Dilatation::Linear(coefficients)
        }
        Kind::T3Nodal => Dilatation::Nodal,
    };
    Ok((k, dilatation))
}

/// A node's share of area and the row giving its mean volume change, as
/// pairs of a global displacement component and its coefficient.
type NodalRow = (f64, Vec<(usize, f64)>);

/// For the nodally averaged triangle: each node's share of area `V_n`
/// (a third of each triangle round it) and the row over the global
/// displacement components that gives its mean volume change.
fn nodal_rows(mesh: &Mesh) -> Result<Vec<NodalRow>, PlaneError> {
    let mut rows: Vec<(f64, HashMap<usize, f64>)> = vec![(0.0, HashMap::new()); mesh.nodes().len()];
    for cell in mesh.cells() {
        let coords: Vec<[f64; 2]> = cell.iter().map(|&n| mesh.nodes()[n]).collect();
        let points = samples(Layout::Tri3, &coords, &Layout::Tri3.rule(1))?;
        let Some(s) = points.first() else { continue };
        let share = s.area / 3.0;
        let row = divergence_row(s);
        for &node in cell {
            let (volume, entries) = &mut rows[node];
            *volume += share;
            for (local, r) in row.iter().enumerate() {
                let global = 2 * cell[local / 2] + local % 2;
                *entries.entry(global).or_insert(0.0) += share * r;
            }
        }
    }
    Ok(rows
        .into_iter()
        .map(|(volume, entries)| {
            let mut list: Vec<(usize, f64)> = entries
                .into_iter()
                .map(|(dof, value)| (dof, if volume > 0.0 { value / volume } else { 0.0 }))
                .collect();
            list.sort_unstable_by_key(|(dof, _)| *dof);
            (volume, list)
        })
        .collect())
}

/// A displacement component written in the unknowns: `Σ c u_i + constant`.
#[derive(Clone, Debug, Default)]
struct Combination {
    terms: Vec<(usize, f64)>,
    constant: f64,
}

/// Each node's two displacement components in the unknowns: prescribed
/// components are constants, tied nodes the average of their edge's ends,
/// the rest unknowns of their own, numbered node by node.
fn combinations(mesh: &Mesh, prescribed: &[[Option<f64>; 2]]) -> (Vec<Combination>, usize) {
    let count = mesh.nodes().len();
    let tied: HashMap<usize, [usize; 2]> =
        mesh.ties().iter().map(|t| (t.node, t.between)).collect();
    let mut free = 0;
    let mut slots: Vec<Option<Combination>> = vec![None; 2 * count];
    for node in 0..count {
        if tied.contains_key(&node) {
            continue;
        }
        for c in 0..2 {
            let given = prescribed.get(node).and_then(|p| p[c]);
            slots[2 * node + c] = Some(match given {
                Some(value) => Combination {
                    terms: Vec::new(),
                    constant: value,
                },
                None => {
                    free += 1;
                    Combination {
                        terms: vec![(free - 1, 1.0)],
                        constant: 0.0,
                    }
                }
            });
        }
    }
    // Tied nodes, whose ends may themselves be tied: resolve until done
    // (each pass resolves every tie whose ends are known; with 2:1 balance
    // a chain of ties is short).
    let mut pending: Vec<(usize, [usize; 2])> = tied.into_iter().collect();
    pending.sort_unstable();
    while !pending.is_empty() {
        let before = pending.len();
        pending.retain(|&(node, [a, b])| {
            let mut done = true;
            for c in 0..2 {
                let (Some(Some(ca)), Some(Some(cb))) = (slots.get(2 * a + c), slots.get(2 * b + c))
                else {
                    done = false;
                    continue;
                };
                let mut terms: HashMap<usize, f64> = HashMap::new();
                for &(i, v) in ca.terms.iter().chain(&cb.terms) {
                    *terms.entry(i).or_insert(0.0) += 0.5 * v;
                }
                let mut terms: Vec<(usize, f64)> = terms.into_iter().collect();
                terms.sort_unstable_by_key(|(i, _)| *i);
                let combined = Combination {
                    terms,
                    constant: 0.5 * (ca.constant + cb.constant),
                };
                slots[2 * node + c] = Some(combined);
            }
            !done
        });
        if pending.len() == before {
            // A cycle of ties cannot arise from a quadtree; leave the rest fixed.
            break;
        }
    }
    (
        slots.into_iter().map(Option::unwrap_or_default).collect(),
        free,
    )
}

/// Solves for the displacement of the slice of thickness `thickness` (m)
/// with the displacement components `prescribed` where given (one entry per
/// node) and the forces `loads` (N, one per node) applied.
pub fn solve(
    mesh: &Mesh,
    material: &Elastic,
    thickness: f64,
    prescribed: &[[Option<f64>; 2]],
    loads: &[[f64; 2]],
) -> Result<Solution, PlaneError> {
    let count = mesh.nodes().len();
    for (list, length) in [(prescribed.len(), count), (loads.len(), count)] {
        if list != length {
            return Err(PlaneError::Length {
                expected: 1,
                nodes: length,
                received: list,
            });
        }
    }
    let (dofs, free) = combinations(mesh, prescribed);
    let kind = mesh.kind();
    let mut blocks: Vec<(Vec<usize>, Vec<f64>)> = Vec::with_capacity(mesh.cells().len());
    for cell in mesh.cells() {
        let coords: Vec<[f64; 2]> = cell.iter().map(|&n| mesh.nodes()[n]).collect();
        let (k, _) = cell_stiffness(kind, &coords, material)?;
        let global: Vec<usize> = cell.iter().flat_map(|&n| [2 * n, 2 * n + 1]).collect();
        blocks.push((global, k.into_iter().map(|v| v * thickness).collect()));
    }
    if kind == Kind::T3Nodal {
        for (volume, row) in nodal_rows(mesh)? {
            let global: Vec<usize> = row.iter().map(|(d, _)| *d).collect();
            let n = global.len();
            let mut k = vec![0.0; n * n];
            for (i, (_, ri)) in row.iter().enumerate() {
                for (j, (_, rj)) in row.iter().enumerate() {
                    k[i * n + j] = material.bulk_modulus * volume * thickness * ri * rj;
                }
            }
            blocks.push((global, k));
        }
    }
    let mut first: Vec<usize> = (0..free).collect();
    for (global, _) in &blocks {
        for &gi in global {
            for &gj in global {
                for &(a, _) in &dofs[gi].terms {
                    for &(b, _) in &dofs[gj].terms {
                        if a >= b {
                            first[a] = first[a].min(b);
                        }
                    }
                }
            }
        }
    }
    let mut matrix = Profile::new(first);
    let mut rhs = vec![0.0; free];
    for (global, k) in &blocks {
        let n = global.len();
        for (i, &gi) in global.iter().enumerate() {
            let di = &dofs[gi];
            let mut known = 0.0;
            for (j, &gj) in global.iter().enumerate() {
                let kij = k[i * n + j];
                let dj = &dofs[gj];
                known += kij * dj.constant;
                for &(a, ca) in &di.terms {
                    for &(b, cb) in &dj.terms {
                        if a >= b {
                            matrix.add(a, b, ca * kij * cb);
                        }
                    }
                }
            }
            for &(a, ca) in &di.terms {
                rhs[a] -= ca * known;
            }
        }
    }
    for (node, load) in loads.iter().enumerate() {
        for (c, value) in load.iter().enumerate() {
            for &(a, ca) in &dofs[2 * node + c].terms {
                rhs[a] += ca * value;
            }
        }
    }
    matrix.factorise().map_err(PlaneError::NotHeld)?;
    let u = matrix.solve(&rhs);
    let value = |d: &Combination| {
        d.constant
            + d.terms
                .iter()
                .map(|&(i, c)| c * u.get(i).copied().unwrap_or(0.0))
                .sum::<f64>()
    };
    let displacement: Vec<[f64; 2]> = (0..count)
        .map(|n| [value(&dofs[2 * n]), value(&dofs[2 * n + 1])])
        .collect();
    let nodal_dilatation = if kind == Kind::T3Nodal {
        Some(
            nodal_rows(mesh)?
                .into_iter()
                .map(|(_, row)| {
                    row.iter()
                        .map(|&(d, r)| r * displacement[d / 2][d % 2])
                        .sum()
                })
                .collect(),
        )
    } else {
        None
    };
    Ok(Solution {
        displacement,
        unknowns: free,
        nodal_dilatation,
    })
}

/// The forces on the nodes of the cell edges that lie on the line `x = at`
/// from a traction `traction(y)` (force per unit area, N/m², as `(t_x, t_y)`)
/// over a slice of thickness `thickness`, each edge integrated with the
/// weights of its own nodes (the consistent nodal forces).
pub fn edge_loads(
    mesh: &Mesh,
    at: f64,
    thickness: f64,
    traction: impl Fn(f64) -> [f64; 2],
) -> Vec<[f64; 2]> {
    let mut loads = vec![[0.0; 2]; mesh.nodes().len()];
    let tolerance = 1e-9 * (1.0 + at.abs());
    let line = super::shape::gauss_legendre(3);
    for cell in mesh.cells() {
        for edge in mesh.kind().layout().edges() {
            let nodes: Vec<usize> = edge.iter().filter_map(|&l| cell.get(l).copied()).collect();
            let points: Vec<[f64; 2]> = nodes.iter().map(|&n| mesh.nodes()[n]).collect();
            if points.iter().any(|p| (p[0] - at).abs() > tolerance) {
                continue;
            }
            let (Some(start), Some(end)) = (points.first(), points.last()) else {
                continue;
            };
            let half = 0.5 * (end[1] - start[1]).abs();
            for &(s, w) in &line {
                let y = 0.5 * (start[1] + end[1]) + 0.5 * s * (end[1] - start[1]);
                let t = traction(y);
                let weights: Vec<f64> = if nodes.len() == 2 {
                    vec![0.5 * (1.0 - s), 0.5 * (1.0 + s)]
                } else {
                    [-1.0, 0.0, 1.0]
                        .iter()
                        .map(|&a| super::shape::quadratic(a, s).0)
                        .collect()
                };
                for (&node, n) in nodes.iter().zip(weights) {
                    for c in 0..2 {
                        loads[node][c] += n * t[c] * w * half * thickness;
                    }
                }
            }
        }
    }
    loads
}

/// The cell holding `point` and the point's parent coordinates in it.
fn locate(mesh: &Mesh, point: [f64; 2]) -> Option<(usize, [f64; 2])> {
    let slack = 1e-9;
    for (index, cell) in mesh.cells().iter().enumerate() {
        let layout = mesh.kind().layout();
        let corners: Vec<[f64; 2]> = cell
            .iter()
            .take(if layout.is_square() { 4 } else { 3 })
            .map(|&n| mesh.nodes()[n])
            .collect();
        if layout.is_square() {
            let (x0, x1) = (corners[0][0], corners[1][0]);
            let (y0, y1) = (corners[0][1], corners[3][1]);
            let s = 2.0 * (point[0] - x0) / (x1 - x0) - 1.0;
            let t = 2.0 * (point[1] - y0) / (y1 - y0) - 1.0;
            if s.abs() <= 1.0 + slack && t.abs() <= 1.0 + slack {
                return Some((index, [s, t]));
            }
        } else {
            let (a, b, c) = (corners[0], corners[1], corners[2]);
            let det = (b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1]);
            let (dx, dy) = (point[0] - a[0], point[1] - a[1]);
            let s = (dx * (c[1] - a[1]) - (c[0] - a[0]) * dy) / det;
            let t = ((b[0] - a[0]) * dy - dx * (b[1] - a[1])) / det;
            if s >= -slack && t >= -slack && s + t <= 1.0 + slack {
                return Some((index, [s, t]));
            }
        }
    }
    None
}

/// The displacement at `point`, interpolated in the cell that holds it.
pub fn displacement_at(mesh: &Mesh, solution: &Solution, point: [f64; 2]) -> Option<[f64; 2]> {
    let (index, parent) = locate(mesh, point)?;
    let cell = mesh.cells().get(index)?;
    let w = mesh.kind().layout().weights(parent);
    let mut u = [0.0; 2];
    for (n, &node) in w.value.iter().zip(cell) {
        let d = solution.displacement.get(node)?;
        u[0] += n * d[0];
        u[1] += n * d[1];
    }
    Some(u)
}

/// The error of a solution in the energy norm against an exact strain
/// field: per cell, and in total beside the exact field's own norm.
#[derive(Clone, Debug)]
pub struct EnergyError {
    /// `‖e‖²` of each cell, in joules (twice the energy of the error).
    pub per_cell: Vec<f64>,
    /// `‖e‖` over the body, in √J.
    pub error: f64,
    /// `‖ε‖` of the exact field over the body, in √J.
    pub exact: f64,
}

impl EnergyError {
    pub fn relative(&self) -> f64 {
        self.error / self.exact
    }
}

/// `‖v‖² = t ∫ 2μ |dev v|² + κ (tr v)²` for a strain `v` with its volume
/// change `trace` given separately.
fn energy_density(material: &Elastic, v: [f64; 3], trace: f64) -> f64 {
    let sum = v[0] + v[1];
    let dev = v[0] * v[0] + v[1] * v[1] + 0.5 * v[2] * v[2] - sum * sum / 3.0;
    2.0 * material.shear_modulus * dev + material.bulk_modulus * trace * trace
}

/// The error of `solution` against the exact strain `exact(x, y)` =
/// `(ε_xx, ε_yy, γ_xy)`, in the energy norm of the element: the
/// shape-changing part from the cell's strain, the volume change as the
/// element forms it (mean, linear fit or nodal average where it does).
pub fn energy_error(
    mesh: &Mesh,
    material: &Elastic,
    thickness: f64,
    solution: &Solution,
    exact: impl Fn([f64; 2]) -> [f64; 3],
) -> Result<EnergyError, PlaneError> {
    let kind = mesh.kind();
    let layout = kind.layout();
    let rule = layout.rule(if layout.is_square() { 7 } else { 4 });
    let mut per_cell = Vec::with_capacity(mesh.cells().len());
    let (mut error, mut norm) = (0.0, 0.0);
    for cell in mesh.cells() {
        let coords: Vec<[f64; 2]> = cell.iter().map(|&n| mesh.nodes()[n]).collect();
        let u: Vec<[f64; 2]> = cell.iter().map(|&n| solution.displacement[n]).collect();
        let flat: Vec<f64> = u.iter().flat_map(|d| [d[0], d[1]]).collect();
        let (_, dilatation) = cell_stiffness(kind, &coords, material)?;
        let dot = |row: &[f64]| row.iter().zip(&flat).map(|(r, v)| r * v).sum::<f64>();
        let mut cell_error = 0.0;
        for s in samples(layout, &coords, &rule)? {
            let at = s.value.iter().zip(&coords).fold([0.0; 2], |acc, (n, p)| {
                [acc[0] + n * p[0], acc[1] + n * p[1]]
            });
            let e = strain(&s, &u);
            let trace = match &dilatation {
                Dilatation::Pointwise => e[0] + e[1],
                Dilatation::Mean(row) => dot(row),
                Dilatation::Linear(rows) => {
                    let p = linear_basis(s.parent);
                    (0..3).map(|i| p[i] * dot(&rows[i])).sum()
                }
                Dilatation::Nodal => match &solution.nodal_dilatation {
                    Some(theta) => s
                        .value
                        .iter()
                        .zip(cell)
                        .map(|(n, &node)| n * theta[node])
                        .sum(),
                    None => e[0] + e[1],
                },
            };
            let x = exact(at);
            let difference = [e[0] - x[0], e[1] - x[1], e[2] - x[2]];
            cell_error += energy_density(material, difference, trace - (x[0] + x[1])) * s.area;
            norm += energy_density(material, x, x[0] + x[1]) * s.area * thickness;
        }
        per_cell.push(cell_error * thickness);
        error += cell_error * thickness;
    }
    Ok(EnergyError {
        per_cell,
        error: error.sqrt(),
        exact: norm.sqrt(),
    })
}

/// The pressure of each cell, `−κ` times its volume change averaged over
/// the cell, in pascals, with the volume change as the element forms it.
pub fn cell_pressures(
    mesh: &Mesh,
    material: &Elastic,
    solution: &Solution,
) -> Result<Vec<f64>, PlaneError> {
    let kind = mesh.kind();
    let layout = kind.layout();
    let rule = layout.stiffness_rule();
    let mut pressures = Vec::with_capacity(mesh.cells().len());
    for cell in mesh.cells() {
        let coords: Vec<[f64; 2]> = cell.iter().map(|&n| mesh.nodes()[n]).collect();
        let u: Vec<[f64; 2]> = cell.iter().map(|&n| solution.displacement[n]).collect();
        let flat: Vec<f64> = u.iter().flat_map(|d| [d[0], d[1]]).collect();
        let (_, dilatation) = cell_stiffness(kind, &coords, material)?;
        let dot = |row: &[f64]| row.iter().zip(&flat).map(|(r, v)| r * v).sum::<f64>();
        let (mut sum, mut area) = (0.0, 0.0);
        for s in samples(layout, &coords, &rule)? {
            let e = strain(&s, &u);
            let trace = match &dilatation {
                Dilatation::Pointwise => e[0] + e[1],
                Dilatation::Mean(row) => dot(row),
                Dilatation::Linear(rows) => {
                    let p = linear_basis(s.parent);
                    (0..3).map(|i| p[i] * dot(&rows[i])).sum()
                }
                Dilatation::Nodal => match &solution.nodal_dilatation {
                    Some(theta) => s
                        .value
                        .iter()
                        .zip(cell)
                        .map(|(n, &node)| n * theta[node])
                        .sum(),
                    None => e[0] + e[1],
                },
            };
            sum += trace * s.area;
            area += s.area;
        }
        pressures.push(-material.bulk_modulus * sum / area);
    }
    Ok(pressures)
}

/// The centre of each cell: the mean of its corners.
pub fn cell_centres(mesh: &Mesh) -> Vec<[f64; 2]> {
    let corners = if mesh.kind().layout().is_square() {
        4
    } else {
        3
    };
    mesh.cells()
        .iter()
        .map(|cell| {
            let mut c = [0.0; 2];
            for &n in cell.iter().take(corners) {
                c[0] += mesh.nodes()[n][0] / corners as f64;
                c[1] += mesh.nodes()[n][1] / corners as f64;
            }
            c
        })
        .collect()
}

/// The work of the loads on the displacement found, `Σ f · u`, in joules:
/// for a body held still where it is held, twice its stored energy.
pub fn work(solution: &Solution, loads: &[[f64; 2]]) -> f64 {
    solution
        .displacement
        .iter()
        .zip(loads)
        .map(|(u, f)| u[0] * f[0] + u[1] * f[1])
        .sum()
}

#[cfg(test)]
mod tests {
    use super::super::mesh::Mesh;
    use super::*;

    /// Every element, given the displacement of a uniform strain on its
    /// boundary, reproduces it inside exactly (the patch test), with the
    /// error zero.
    #[test]
    fn every_element_passes_the_patch_test() -> Result<(), PlaneError> {
        let material = Elastic::new(1.0, 50.0)?;
        let strain_of = |p: [f64; 2]| [1e-3 * p[0] + 2e-3 * p[1], -0.5e-3 * p[0] + 0.7e-3 * p[1]];
        for kind in Kind::ALL {
            let mesh = Mesh::rectangle(kind, [0.0, 0.0], [3.0, 2.0], [3, 2], |_| true)?;
            let prescribed: Vec<[Option<f64>; 2]> = mesh
                .nodes()
                .iter()
                .map(|p| {
                    let on_edge =
                        p[0] < 1e-9 || p[0] > 3.0 - 1e-9 || p[1] < 1e-9 || p[1] > 2.0 - 1e-9;
                    let u = strain_of(*p);
                    if on_edge {
                        [Some(u[0]), Some(u[1])]
                    } else {
                        [None, None]
                    }
                })
                .collect();
            let loads = vec![[0.0; 2]; mesh.nodes().len()];
            let solution = solve(&mesh, &material, 1.0, &prescribed, &loads)?;
            for (p, u) in mesh.nodes().iter().zip(&solution.displacement) {
                let exact = strain_of(*p);
                assert!(
                    (u[0] - exact[0]).abs() < 1e-12 && (u[1] - exact[1]).abs() < 1e-12,
                    "{kind:?}"
                );
            }
            let error = energy_error(&mesh, &material, 1.0, &solution, |_| [1e-3, 0.7e-3, 1.5e-3])?;
            assert!(error.relative() < 1e-9, "{kind:?}: {}", error.relative());
        }
        Ok(())
    }

    #[test]
    fn a_refined_mesh_passes_the_patch_test_across_its_ties() -> Result<(), PlaneError> {
        let material = Elastic::new(1.0, 20.0)?;
        let mesh = Mesh::quadtree(
            Kind::Q4Mean,
            [0.0, 0.0],
            [4.0, 2.0],
            [4, 2],
            2,
            |_| true,
            |c| if c[0] < 1.0 && c[1] < 1.0 { 2 } else { 0 },
        )?;
        assert!(!mesh.ties().is_empty());
        let field = |p: [f64; 2]| [0.01 * p[1], 0.02 * p[0] - 0.01 * p[1]];
        let prescribed: Vec<[Option<f64>; 2]> = mesh
            .nodes()
            .iter()
            .map(|p| {
                let on_edge = p[0] < 1e-9 || p[0] > 4.0 - 1e-9 || p[1] < 1e-9 || p[1] > 2.0 - 1e-9;
                let u = field(*p);
                if on_edge {
                    [Some(u[0]), Some(u[1])]
                } else {
                    [None, None]
                }
            })
            .collect();
        let loads = vec![[0.0; 2]; mesh.nodes().len()];
        let solution = solve(&mesh, &material, 1.0, &prescribed, &loads)?;
        for (p, u) in mesh.nodes().iter().zip(&solution.displacement) {
            let exact = field(*p);
            assert!((u[0] - exact[0]).abs() < 1e-12 && (u[1] - exact[1]).abs() < 1e-12);
        }
        Ok(())
    }
}
