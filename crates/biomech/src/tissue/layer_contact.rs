//! Frictionless contact between two deformable layers: the joint cartilage
//! of one bone against the joint cartilage of the other.
//!
//! # Why not the other contacts
//!
//! [`super::contact`] keeps a body out of a rigid distance field, and
//! [`super::mesh_contact`] and [`super::surface_contact`] keep one body out
//! of another body's closed surface. Two layers of cartilage are neither:
//! each is a thin sheet bonded to its bone, open at its edges, and the two
//! face each other across a gap of a fraction of a millimetre over the
//! whole joint, sliding by millimetres as the joint turns. Inside and
//! outside are then only defined locally, across the gap, which is what
//! this term reads.
//!
//! # The distance
//!
//! One layer's articular face (the *master*) is a grid of nodes, `rows` by
//! `columns`, each cell a bilinear patch `S(ξ, η) = Σₖ Nₖ(ξ, η) xₖ` of its
//! four corners. A point `x` of the other layer's articular face (a *slave*
//! point, a node with the area of face it stands for) is *paired* with the
//! point of the master face closest to it: its cell, the local coordinates
//! `(ξ, η)` there and the unit normal `n` of the patch there, pointing out
//! of the master layer. While the pairing is held, the gap
//!
//! ```text
//! g = n · (x − Σₖ Nₖ(ξ, η) xₖ) − offset
//! ```
//!
//! is linear in the five nodes, and the point stores the energy
//! `E = ½ k A d²` with `d = max(0, −g)` (the penalty of
//! [`super::contact`]: `k` in pascals per metre of overlap, `A` the point's
//! area). Its gradient and its second derivative `k A ∇d ∇dᵀ` are exact,
//! and the forces on the slave point and on the four master nodes sum to
//! zero: action equals reaction, along `n`, so the contact is
//! frictionless. A point whose closest point lies beyond the master grid's
//! edge, or further than `reach` from it, is not paired and carries
//! nothing.
//!
//! # Pairing again
//!
//! The pairing is the closest-point projection at the shape it was taken
//! in. As the layers slide, the held plane is a first-order account of the
//! master face, so the owner of the term takes the pairing again after each
//! balance and balances again until a balance starts in balance with the
//! pairing it was given: the sequence of [`super::mesh_contact`]'s held
//! planes (an equilibrium is found, the constraint updated, the step
//! repeated).
//!
//! # Pressure
//!
//! The pressure on a paired point is `k d`. With `k` well above the layer's
//! own stiffness per unit area (its confined modulus over its thickness,
//! about 1.3e10 Pa/m for a millimetre of cartilage of E 6 MPa and ν 0.4),
//! the overlap is a small fraction of the layers' compression.

use nalgebra::Vector3;

use super::solid::{Curvature, SolidError};
use super::sparse::BlockMatrix;
use super::system::EnergyTerm;

/// A master face: a grid of nodes in the system's numbering, row by row
/// (`nodes[row * columns + column]`), ordered so that the cross product of
/// the direction of increasing column and the direction of increasing row
/// points out of the master layer, towards the slave layer.
#[derive(Clone, Debug, PartialEq)]
pub struct LayerFace {
    pub nodes: Vec<usize>,
    pub rows: usize,
    pub columns: usize,
}

/// A point of the slave face: a node in the system's numbering, and the
/// reference area of face it stands for, in square metres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LayerPoint {
    pub node: usize,
    pub area: f64,
}

/// Where one slave point is held against the master face: the cell (row,
/// column of its first corner), the local coordinates in it, and the unit
/// outward normal of the face there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pairing {
    pub cell: (usize, usize),
    pub local: [f64; 2],
    pub normal: Vector3<f64>,
}

/// Contact between a slave face and a master face, under a pairing; an
/// [`EnergyTerm`].
#[derive(Clone, Copy, Debug)]
pub struct LayerContact<'a> {
    pub points: &'a [LayerPoint],
    pub face: &'a LayerFace,
    /// One entry per point; `None` for a point that is not paired.
    pub pairing: &'a [Option<Pairing>],
    /// Penalty, in pascals per metre of overlap.
    pub stiffness: f64,
    /// The faces touch when their gap is this, in metres (zero: when they meet).
    pub offset: f64,
}

/// What a contact is doing in one shape.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LayerLoad {
    /// Force of the slave face on the master face, in newtons.
    pub force: Vector3<f64>,
    /// Its moment about the world origin, in N·m.
    pub moment: Vector3<f64>,
    /// Sum of the pressing points' areas, in square metres.
    pub area: f64,
    /// Largest pressure, in pascals.
    pub peak_pressure: f64,
    /// Sum of the magnitudes of the point forces, in newtons.
    pub total_pressure_force: f64,
    /// Smallest gap among the paired points (negative where they overlap), in metres.
    pub smallest_gap: f64,
    pub touching: usize,
}

/// Bilinear shape functions of a cell at `(ξ, η)`, for its corners in the
/// order (row, column), (row, column + 1), (row + 1, column), (row + 1,
/// column + 1), and their derivatives along ξ (the column direction) and η
/// (the row direction).
fn shape(local: [f64; 2]) -> ([f64; 4], [f64; 4], [f64; 4]) {
    let [xi, eta] = local;
    (
        [
            (1.0 - xi) * (1.0 - eta),
            xi * (1.0 - eta),
            (1.0 - xi) * eta,
            xi * eta,
        ],
        [-(1.0 - eta), 1.0 - eta, -eta, eta],
        [-(1.0 - xi), -xi, 1.0 - xi, xi],
    )
}

impl LayerFace {
    /// The four corner nodes of the cell whose first corner is at `(row, column)`.
    pub fn corners(&self, (row, column): (usize, usize)) -> [usize; 4] {
        let at = |r: usize, c: usize| self.nodes[r * self.columns + c];
        [
            at(row, column),
            at(row, column + 1),
            at(row + 1, column),
            at(row + 1, column + 1),
        ]
    }

    /// The point of cell `cell` at `local`, and its two tangents (along ξ and η).
    fn point(
        &self,
        x: &[Vector3<f64>],
        cell: (usize, usize),
        local: [f64; 2],
    ) -> (Vector3<f64>, Vector3<f64>, Vector3<f64>) {
        let corners = self.corners(cell).map(|node| x[node]);
        let (n, dxi, deta) = shape(local);
        let mut point = Vector3::zeros();
        let mut along_xi = Vector3::zeros();
        let mut along_eta = Vector3::zeros();
        for k in 0..4 {
            point += corners[k] * n[k];
            along_xi += corners[k] * dxi[k];
            along_eta += corners[k] * deta[k];
        }
        (point, along_xi, along_eta)
    }

    /// The closest point of the face to `p` with the nodes at `x`, starting
    /// the walk from cell `start`: the pairing, and the signed distance
    /// along its normal. `None` when the closest point lies beyond the
    /// face's edge.
    pub fn project(
        &self,
        x: &[Vector3<f64>],
        p: &Vector3<f64>,
        start: (usize, usize),
    ) -> Option<(Pairing, f64)> {
        if self.rows < 2 || self.columns < 2 {
            return None;
        }
        let (last_row, last_column) = (self.rows - 2, self.columns - 2);
        let mut cell = (start.0.min(last_row), start.1.min(last_column));
        let mut local = [0.5, 0.5];
        // A walk over the cells: in each, a few Gauss–Newton steps of the
        // projection; when the projection leaves the cell, the next cell
        // that way. A walk that comes back to a cell it left settles on the
        // edge between them.
        let mut visited = Vec::new();
        for _ in 0..(self.rows + self.columns) * 2 {
            for _ in 0..8 {
                let (s, a, b) = self.point(x, cell, local);
                let r = p - s;
                let (aa, ab, bb) = (a.dot(&a), a.dot(&b), b.dot(&b));
                let det = aa * bb - ab * ab;
                if det <= 0.0 {
                    return None;
                }
                let (ra, rb) = (r.dot(&a), r.dot(&b));
                let dxi = (bb * ra - ab * rb) / det;
                let deta = (aa * rb - ab * ra) / det;
                local = [local[0] + dxi, local[1] + deta];
                if dxi.abs() < 1e-12 && deta.abs() < 1e-12 {
                    break;
                }
                if !(-0.5..=1.5).contains(&local[0]) || !(-0.5..=1.5).contains(&local[1]) {
                    break;
                }
            }
            let step = |value: f64| {
                if value < -1e-9 {
                    -1i64
                } else if value > 1.0 + 1e-9 {
                    1
                } else {
                    0
                }
            };
            let (dr, dc) = (step(local[1]), step(local[0]));
            if dr == 0 && dc == 0 {
                break;
            }
            let (row, column) = (cell.0 as i64 + dr, cell.1 as i64 + dc);
            let beyond =
                row < 0 || column < 0 || row > last_row as i64 || column > last_column as i64;
            let next = (row.max(0) as usize, column.max(0) as usize);
            if beyond || visited.contains(&next) {
                // Off the face that way, or back to a cell already left:
                // the closest point is on this cell's edge, or beyond the
                // face.
                local = [local[0].clamp(0.0, 1.0), local[1].clamp(0.0, 1.0)];
                if beyond {
                    let (s, a, b) = self.point(x, cell, local);
                    let r = p - s;
                    // Beyond the edge if the point lies past it along the face.
                    let past_xi = (dc < 0 && r.dot(&a) < 0.0) || (dc > 0 && r.dot(&a) > 0.0);
                    let past_eta = (dr < 0 && r.dot(&b) < 0.0) || (dr > 0 && r.dot(&b) > 0.0);
                    if past_xi || past_eta {
                        return None;
                    }
                }
                break;
            }
            visited.push(cell);
            cell = next;
            local = [local[0].clamp(0.0, 1.0), local[1].clamp(0.0, 1.0)];
            local = [
                if dc > 0 {
                    0.0
                } else if dc < 0 {
                    1.0
                } else {
                    local[0]
                },
                if dr > 0 {
                    0.0
                } else if dr < 0 {
                    1.0
                } else {
                    local[1]
                },
            ];
        }
        let (s, _, _) = self.point(x, cell, local);
        let normal = self.smooth_normal(x, cell, local)?;
        Some((
            Pairing {
                cell,
                local,
                normal,
            },
            normal.dot(&(p - s)),
        ))
    }

    /// The face's unit normal at node `(row, column)`: the cross product of
    /// the grid's directions through it (one-sided at the edges).
    fn node_normal(&self, x: &[Vector3<f64>], row: usize, column: usize) -> Vector3<f64> {
        let at = |r: usize, c: usize| x[self.nodes[r * self.columns + c]];
        let (c0, c1) = (column.saturating_sub(1), (column + 1).min(self.columns - 1));
        let (r0, r1) = (row.saturating_sub(1), (row + 1).min(self.rows - 1));
        (at(row, c1) - at(row, c0))
            .cross(&(at(r1, column) - at(r0, column)))
            .try_normalize(0.0)
            .unwrap_or_else(Vector3::zeros)
    }

    /// The normal at `local` in `cell`, interpolated from the nodes'
    /// normals, so that it does not jump from one cell to the next: a point
    /// on the edge between two cells has the same gap read from either.
    fn smooth_normal(
        &self,
        x: &[Vector3<f64>],
        (row, column): (usize, usize),
        local: [f64; 2],
    ) -> Option<Vector3<f64>> {
        let (n, _, _) = shape(local);
        let corners = [
            (row, column),
            (row, column + 1),
            (row + 1, column),
            (row + 1, column + 1),
        ];
        let mut sum = Vector3::zeros();
        for (k, (r, c)) in corners.iter().enumerate() {
            sum += self.node_normal(x, *r, *c) * n[k];
        }
        sum.try_normalize(0.0)
    }

    /// The cell whose centre is nearest `p`.
    pub fn nearest_cell(&self, x: &[Vector3<f64>], p: &Vector3<f64>) -> (usize, usize) {
        let mut best = ((0, 0), f64::INFINITY);
        for row in 0..self.rows.saturating_sub(1) {
            for column in 0..self.columns.saturating_sub(1) {
                let centre = self
                    .corners((row, column))
                    .iter()
                    .map(|&node| x[node])
                    .sum::<Vector3<f64>>()
                    / 4.0;
                let distance = (centre - p).norm_squared();
                if distance < best.1 {
                    best = ((row, column), distance);
                }
            }
        }
        best.0
    }
}

/// Pairs every point of `points` with the master face `face` with the nodes
/// at `x`: from its last pairing in `previous` when there is one, else
/// from the nearest cell. A point further than `reach` from the face, on
/// either side, is not paired.
pub fn pair(
    face: &LayerFace,
    points: &[LayerPoint],
    x: &[Vector3<f64>],
    previous: Option<&[Option<Pairing>]>,
    reach: f64,
) -> Vec<Option<Pairing>> {
    points
        .iter()
        .enumerate()
        .map(|(index, point)| {
            let p = x[point.node];
            let start = previous
                .and_then(|list| list.get(index).copied().flatten())
                .map_or_else(|| face.nearest_cell(x, &p), |pairing| pairing.cell);
            let found = face.project(x, &p, start).or_else(|| {
                // The walk from the last cell may have been cut off by the
                // face's edge where the face is curved; try from the nearest.
                let nearest = face.nearest_cell(x, &p);
                (nearest != start)
                    .then(|| face.project(x, &p, nearest))
                    .flatten()
            });
            found
                .filter(|(_, gap)| gap.abs() <= reach)
                .map(|(pairing, _)| pairing)
        })
        .collect()
}

/// How far a new pairing moves the overlap of any point, with the nodes at
/// `x`, in metres: for each point that overlaps under either pairing, the
/// change in its overlap (all of it, where only one pairing holds it). The
/// owner of the term balances again only when this exceeds its tolerance
/// (see the module description).
pub fn pairing_change(
    contact: &LayerContact<'_>,
    fresh: &[Option<Pairing>],
    x: &[Vector3<f64>],
) -> f64 {
    let again = LayerContact {
        pairing: fresh,
        ..*contact
    };
    let overlap =
        |term: &LayerContact<'_>, index: usize| term.gap(x, index).map(|(gap, ..)| (-gap).max(0.0));
    (0..contact.points.len())
        .map(
            |index| match (overlap(contact, index), overlap(&again, index)) {
                (Some(a), Some(b)) => (a - b).abs(),
                (Some(a), None) | (None, Some(a)) => a,
                (None, None) => 0.0,
            },
        )
        .fold(0.0, f64::max)
}

/// A new pairing whose overlaps differ from the last by less than this is
/// taken as the same, in metres (chosen: a nanometre, a thousandth of the
/// overlap under a pressure of 1 MPa at the penalty of 10¹² Pa/m).
pub const PAIRING_TOLERANCE: f64 = 1e-9;

/// A point's gap, the normal, and the five nodes with the coefficients of
/// the gap's derivative (`∂g/∂x_node = c n`).
type GapReading = (f64, Vector3<f64>, [(usize, f64); 5]);

impl LayerContact<'_> {
    /// The gap of point `index` under its pairing, and the nodes and
    /// coefficients of its derivative (`∂g/∂x_node = c n`).
    fn gap(&self, x: &[Vector3<f64>], index: usize) -> Option<GapReading> {
        let pairing = self.pairing.get(index).copied().flatten()?;
        let point = self.points.get(index)?;
        let corners = self.face.corners(pairing.cell);
        let (n, _, _) = shape(pairing.local);
        let mut surface = Vector3::zeros();
        for k in 0..4 {
            surface += x[corners[k]] * n[k];
        }
        let gap = pairing.normal.dot(&(x[point.node] - surface)) - self.offset;
        Some((
            gap,
            pairing.normal,
            [
                (point.node, 1.0),
                (corners[0], -n[0]),
                (corners[1], -n[1]),
                (corners[2], -n[2]),
                (corners[3], -n[3]),
            ],
        ))
    }

    /// The forces of the contact with the nodes at `x`.
    pub fn load(&self, x: &[Vector3<f64>]) -> LayerLoad {
        let mut load = LayerLoad {
            smallest_gap: f64::INFINITY,
            ..LayerLoad::default()
        };
        for (index, point) in self.points.iter().enumerate() {
            let Some((gap, normal, members)) = self.gap(x, index) else {
                continue;
            };
            load.smallest_gap = load.smallest_gap.min(gap);
            if gap >= 0.0 {
                continue;
            }
            let pressure = -self.stiffness * gap;
            let force = normal * (pressure * point.area);
            // The slave point is pushed along n; the master face the other
            // way, at the point it is paired with.
            let at: Vector3<f64> = members.iter().skip(1).map(|(node, c)| x[*node] * -*c).sum();
            load.force -= force;
            load.moment -= at.cross(&force);
            load.area += point.area;
            load.peak_pressure = load.peak_pressure.max(pressure);
            load.total_pressure_force += force.norm();
            load.touching += 1;
        }
        load
    }
}

impl EnergyTerm for LayerContact<'_> {
    fn accumulate(
        &self,
        x: &[Vector3<f64>],
        gradient: &mut [Vector3<f64>],
        mut stiffness: Option<&mut BlockMatrix>,
        _curvature: Curvature,
    ) -> Result<f64, SolidError> {
        let mut energy = 0.0;
        for (index, point) in self.points.iter().enumerate() {
            let Some((gap, normal, members)) = self.gap(x, index) else {
                continue;
            };
            if gap >= 0.0 {
                continue;
            }
            let k = self.stiffness * point.area;
            energy += 0.5 * k * gap * gap;
            // E = ½ k g² for g < 0: ∂E/∂x = k g ∂g/∂x.
            for &(node, c) in &members {
                gradient[node] += normal * (k * gap * c);
            }
            if let Some(matrix) = stiffness.as_deref_mut() {
                let block = normal * normal.transpose() * k;
                for &(row, a) in &members {
                    for &(column, b) in &members {
                        matrix.add(row, column, &(block * (a * b)));
                    }
                }
            }
        }
        Ok(energy)
    }

    // No couplings are declared: the pairs change from one pairing to the
    // next, and a pattern declared from them would change with the same
    // number of blocks, which the direct solver's kept analysis cannot tell
    // from its own (`newton::minimise_reusing`). The contact's blocks fall
    // outside the bodies' pattern, where every change is seen.
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A master face of 4 × 5 nodes on the plane z = 0 (spacing 1 mm),
    /// gently bent, and slave points above it.
    fn scene() -> (Vec<Vector3<f64>>, LayerFace, Vec<LayerPoint>) {
        let mut x = Vec::new();
        let (rows, columns) = (4, 5);
        for row in 0..rows {
            for column in 0..columns {
                let (u, v) = (column as f64 * 1e-3, row as f64 * 1e-3);
                x.push(Vector3::new(u, v, 0.02 * (u * u + v * v) / 1e-3));
            }
        }
        let face = LayerFace {
            nodes: (0..rows * columns).collect(),
            rows,
            columns,
        };
        let mut points = Vec::new();
        for (u, v, z) in [
            (1.3e-3, 1.7e-3, -0.05e-3),
            (2.6e-3, 0.4e-3, 0.02e-3),
            (3.2e-3, 2.2e-3, -0.08e-3),
        ] {
            points.push(LayerPoint {
                node: x.len(),
                area: 0.8e-6,
            });
            x.push(Vector3::new(u, v, z));
        }
        (x, face, points)
    }

    #[test]
    fn a_point_projects_to_its_closest_point_on_the_face() {
        let (x, face, points) = scene();
        let pairing = pair(&face, &points, &x, None, 1e-3);
        for (point, found) in points.iter().zip(&pairing) {
            let Some(found) = found else {
                panic!("not paired");
            };
            let (s, a, b) = face.point(&x, found.cell, found.local);
            let r = x[point.node] - s;
            // The offset is square to the face.
            assert!(r.dot(&a).abs() < 1e-12 && r.dot(&b).abs() < 1e-12, "{r}");
            assert!(found.normal.z > 0.95);
        }
        // A point beyond the edge is not paired.
        let mut far = x.clone();
        far[points[0].node] = Vector3::new(-0.5e-3, 1.0e-3, 0.0);
        assert!(pair(&face, &points, &far, None, 1e-3)[0].is_none());
    }

    #[test]
    fn the_forces_are_the_derivative_of_the_energy_and_sum_to_zero() {
        let (x, face, points) = scene();
        let pairing = pair(&face, &points, &x, None, 1e-3);
        let contact = LayerContact {
            points: &points,
            face: &face,
            pairing: &pairing,
            stiffness: 1e12,
            offset: 0.0,
        };
        let mut gradient = vec![Vector3::zeros(); x.len()];
        let energy = match contact.accumulate(&x, &mut gradient, None, Curvature::Exact) {
            Ok(energy) => energy,
            Err(error) => panic!("{error}"),
        };
        assert!(energy > 0.0);
        let total: Vector3<f64> = gradient.iter().sum();
        assert!(total.norm() < 1e-9 * gradient.iter().map(|g| g.norm()).fold(0.0, f64::max));
        let h = 1e-9;
        for node in 0..x.len() {
            for axis in 0..3 {
                let (mut plus, mut minus) = (x.clone(), x.clone());
                plus[node][axis] += h;
                minus[node][axis] -= h;
                let mut scratch = vec![Vector3::zeros(); x.len()];
                let above = contact
                    .accumulate(&plus, &mut scratch, None, Curvature::Exact)
                    .unwrap_or(f64::NAN);
                let below = contact
                    .accumulate(&minus, &mut scratch, None, Curvature::Exact)
                    .unwrap_or(f64::NAN);
                let numeric = (above - below) / (2.0 * h);
                assert!(
                    (numeric - gradient[node][axis]).abs()
                        < 1e-6 * (1.0 + gradient[node][axis].abs()),
                    "node {node}, axis {axis}: {numeric} against {}",
                    gradient[node][axis]
                );
            }
        }
        // The load agrees with the forces on the master nodes.
        let load = contact.load(&x);
        let on_master: Vector3<f64> = face.nodes.iter().map(|&node| -gradient[node]).sum();
        assert!((load.force - on_master).norm() < 1e-9 * load.force.norm());
        assert_eq!(load.touching, 3);
        let deepest = (0..points.len())
            .filter_map(|index| contact.gap(&x, index))
            .map(|(gap, ..)| -gap)
            .fold(0.0, f64::max);
        assert!((load.peak_pressure - 1e12 * deepest).abs() < 1e-6 * load.peak_pressure);
    }

    /// Two layers of cartilage 1 mm thick (E 6 MPa, ν 0.4), each bonded to
    /// a rigid backing over its deep face: a flat one below, and above one
    /// bent to a ball of radius 20 mm, pressed `approach` beyond first
    /// touch. Each 10 mm square, `across` bricks each way and `through`
    /// through its thickness. Returns the force between them and the
    /// largest pressure.
    fn pressed_layers(across: usize, through: usize, approach: f64) -> (f64, f64) {
        use crate::tissue::newton::minimise;
        use crate::tissue::solid::{Material, NewtonOptions, Solid};
        use crate::tissue::system::System;
        let (side, thick, radius, gap) = (10e-3, 1e-3, 20e-3, 0.02e-3);
        let material = || Material {
            shear_modulus: 6e6 / 2.8,
            bulk_modulus: 6e6 / 0.6,
            fibre_law: None,
        };
        let block = |z: f64| {
            Solid::block(
                Vector3::new(-0.5 * side, -0.5 * side, z),
                Vector3::new(side, side, thick),
                [across, across, through],
                material(),
                Vector3::x(),
            )
        };
        let (Ok(lower), Ok(upper)) = (block(-thick), block(gap)) else {
            panic!("no blocks");
        };
        // The upper layer bent so that its lower face is a ball.
        let bend = |p: &Vector3<f64>| {
            Vector3::new(p.x, p.y, p.z + (p.x * p.x + p.y * p.y) / (2.0 * radius))
        };
        let upper_reference: Vec<Vector3<f64>> = upper.reference().iter().map(bend).collect();
        let Ok(upper) = Solid::new(upper_reference, upper.elements().to_vec(), vec![material()])
        else {
            panic!("no upper layer");
        };
        let per_face = (across + 1) * (across + 1);
        let offset = lower.node_count();
        let mut x: Vec<Vector3<f64>> = lower.reference().to_vec();
        x.extend_from_slice(upper.reference());
        let mut held = vec![[false; 3]; x.len()];
        for node in 0..per_face {
            held[node] = [true; 3];
            let top = offset + through * per_face + node;
            held[top] = [true; 3];
            x[top].z -= approach + gap;
        }
        let face = LayerFace {
            nodes: (0..per_face).map(|n| through * per_face + n).collect(),
            rows: across + 1,
            columns: across + 1,
        };
        let cell = side / across as f64;
        let points: Vec<LayerPoint> = (0..per_face)
            .map(|n| {
                let (i, j) = (n % (across + 1), n / (across + 1));
                let edge = |k: usize| if k == 0 || k == across { 0.5 } else { 1.0 };
                LayerPoint {
                    node: offset + n,
                    area: cell * cell * edge(i) * edge(j),
                }
            })
            .collect();
        let options = NewtonOptions {
            force_tolerance: 1e-7,
            max_iterations: 200,
            linear_tolerance: 1e-12,
            max_linear_iterations: 20_000,
        };
        let loads = vec![Vector3::zeros(); x.len()];
        let mut pairing = pair(&face, &points, &x, None, 2e-3);
        for _ in 0..12 {
            let contact = LayerContact {
                points: &points,
                face: &face,
                pairing: &pairing,
                stiffness: 1e12,
                offset: 0.0,
            };
            let mut system = System::new();
            system.add_body(&lower, &[0.0], None);
            system.add_body(&upper, &[0.0], None);
            system.add_term(&contact);
            let report = match minimise(&system, &mut x, &held, &loads, &options) {
                Ok(report) => report,
                Err(error) => panic!("{error}"),
            };
            assert!(report.converged, "{report:?}");
            let fresh = pair(&face, &points, &x, Some(&pairing), 2e-3);
            let change = pairing_change(&contact, &fresh, &x);
            if change < PAIRING_TOLERANCE {
                let load = contact.load(&x);
                return (load.force.norm(), load.peak_pressure);
            }
            pairing = fresh;
        }
        panic!("the pairing did not settle");
    }

    #[test]
    fn two_bricks_through_a_layer_carry_nearly_what_four_do() {
        // The thin-layer limit (an elastic foundation of the two layers in
        // series, confined modulus M over 2 mm): F = π M R d² / (2 h).
        let approach = 0.15e-3;
        let confined = 6e6 * 0.6 / (1.4 * 0.2);
        let foundation = std::f64::consts::PI * confined * 20e-3 * approach * approach / 2e-3;
        let found: Vec<(usize, f64, f64)> = [1, 2, 4]
            .iter()
            .map(|&through| {
                let (force, peak) = pressed_layers(20, through, approach);
                (through, force, peak)
            })
            .collect();
        for (through, force, peak) in &found {
            println!(
                "{through} through: {force:.2} N, peak {:.2} MPa (thin-layer foundation {foundation:.2} N)",
                peak * 1e-6
            );
        }
        let four = found[2].1;
        // Two through within 5 % of four (measured: 7.92 against 7.79 N,
        // 1.7 %); one through stiffer (8.57 N, 10 %).
        assert!((found[1].1 / four - 1.0).abs() < 0.05, "{found:?}");
        assert!(found[0].1 > found[1].1, "{found:?}");
        // Bulging at the edge of the patch makes the layers softer than
        // the confined foundation.
        assert!(four < foundation, "{four} against {foundation}");
    }
}
