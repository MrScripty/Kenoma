//! The contact patch test: two blocks on meshes that do not match, pressed
//! together across a flat face by a uniform pressure.
//!
//! The exact answer is known without any computation. With the lower block
//! standing on a frictionless floor, both blocks free to widen sideways and
//! the same material in each, the stress is the same everywhere: `σ_yy = −p`,
//! the other components zero, and the contact pressure is `p` all along the
//! face. A way of testing one surface against another *passes the patch
//! test* when the discrete model reproduces that state exactly, whatever the
//! two meshes; a way that does not pass it makes pressures that are not
//! there (`puso2004eccomas`: mortar passes it "when the element segments are
//! affine").
//!
//! # The readings
//!
//! Contact is tested at *readings*: a place `x` on the face, the length it
//! stands for (times the depth, an area `w`), and the gap there,
//! `g = u_y⁺(x) − u_y⁻(x)`, the upper block's surface less the lower one's,
//! each read by the linear interpolation along its own edges. A reading in
//! overlap (`g < 0`) stores `½ k w g²` (the penalty of
//! `crate::tissue::contact`). The four ways ([`Method`]) differ only in where
//! the readings are:
//!
//! - **one pass, node to segment:** at the nodes of one surface (the
//!   *tested* one), each standing for half of each edge beside it;
//! - **two passes:** at the nodes of both surfaces, each standing for its
//!   own share (as the tissue arm tests both bodies' points);
//! - **Gauss points:** at the two Gauss points of each edge of the tested
//!   surface, each standing for half the edge;
//! - **segments (mortar's integration):** each edge of the tested surface is
//!   cut where a node of the other surface lies on it, and each piece gets
//!   two Gauss points of its own. The gap is then integrated exactly over
//!   every piece where one edge faces one edge, which is how the mortar
//!   method integrates (`puso2004eccomas`, `popp2009`); here with a penalty
//!   in place of its multipliers.

use super::plane::{hold, Elastic, Grid, PlaneError, Triplets};

/// Where contact is read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method {
    /// At the tested surface's nodes.
    OnePass,
    /// At the nodes of both surfaces.
    TwoPass,
    /// At two Gauss points of each edge of the tested surface.
    GaussPoints,
    /// At two Gauss points of each piece where one edge faces one edge.
    Segments,
}

/// Which surface's nodes or edges are tested against the other's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tested {
    /// The upper block's underside.
    Upper,
    /// The lower block's top.
    Lower,
}

/// One place where the gap is read.
#[derive(Clone, Debug, PartialEq)]
pub struct Reading {
    /// Position along the face, in metres.
    pub x: f64,
    /// Area it stands for (length times depth), in square metres.
    pub weight: f64,
    /// `(node, weight)` of the upper surface's interpolation at `x`.
    pub upper: Vec<(usize, f64)>,
    /// `(node, weight)` of the lower surface's interpolation at `x`.
    pub lower: Vec<(usize, f64)>,
}

/// The two blocks: each `width` wide and `height` tall, with `columns`
/// quadrilaterals across (lower, upper) and `rows` up.
#[derive(Clone, Debug, PartialEq)]
pub struct Patch {
    /// Lower block, standing on `y = −height`.
    pub lower: Grid,
    /// Upper block, from `y = 0` up.
    pub upper: Grid,
    /// Material of both.
    pub material: Elastic,
    /// Pressure on the upper block's top, in pascals.
    pub pressure: f64,
    /// Penalty stiffness, in pascals per metre of overlap.
    pub penalty: f64,
}

/// What the pressed blocks show.
#[derive(Clone, Debug, PartialEq)]
pub struct Pressed {
    /// The readings and the pressure each carries, in pascals.
    pub readings: Vec<(Reading, f64)>,
    /// `σ_yy` at the middle of each quadrilateral of the lower block's top
    /// row, `(x, σ_yy)`, pascals.
    pub lower_row: Vec<(f64, f64)>,
    /// The same for the upper block's bottom row.
    pub upper_row: Vec<(f64, f64)>,
    /// Largest `|σ_yy + p|` over every quadrilateral of both blocks, and
    /// largest `|σ_xx|` and `|σ_xy|`, divided by `p`.
    pub largest_error: f64,
    /// Total force carried across the face, in newtons.
    pub carried: f64,
    /// Largest overlap at a reading, in metres (zero if none).
    pub deepest: f64,
    /// Displacement of every unknown: the lower block's nodes, then the
    /// upper block's, `2 n` and `2 n + 1` for node `n`.
    pub displacements: Vec<f64>,
}

/// Linear interpolation weights of the top or bottom edge of `grid`, row
/// `j`, at `x`: the two nodes of the edge that holds `x`.
fn interpolate(grid: &Grid, j: usize, x: f64) -> Vec<(usize, f64)> {
    let n = grid.columns;
    let h = grid.size[0] / n as f64;
    let s = ((x - grid.origin[0]) / h).clamp(0.0, n as f64);
    let i = (s.floor() as usize).min(n - 1);
    let t = s - i as f64;
    let mut out = vec![(grid.node(i, j), 1.0 - t)];
    if t > 0.0 {
        out.push((grid.node(i + 1, j), t));
    }
    out
}

impl Patch {
    /// Two blocks `width × height` over `columns = (lower, upper)`
    /// quadrilaterals across and `rows` up.
    pub fn new(
        width: f64,
        height: f64,
        columns: (usize, usize),
        rows: usize,
        material: Elastic,
        pressure: f64,
        penalty: f64,
    ) -> Result<Self, PlaneError> {
        let lower = Grid::new([0.0, -height], [width, height], columns.0, rows, 0)?;
        let upper = Grid::new(
            [0.0, 0.0],
            [width, height],
            columns.1,
            rows,
            lower.node_count(),
        )?;
        if !(pressure > 0.0) || !(penalty > 0.0) {
            return Err(PlaneError::Invalid(
                "pressure and penalty must be positive".into(),
            ));
        }
        Ok(Self {
            lower,
            upper,
            material: material.validated()?,
            pressure,
            penalty,
        })
    }

    /// The readings of `method`, testing `tested` against the other face.
    pub fn readings(&self, method: Method, tested: Tested) -> Vec<Reading> {
        let t = self.material.thickness;
        let (lower_j, upper_j) = (self.lower.rows, 0);
        let side = |which: Tested| match which {
            Tested::Upper => (&self.upper, upper_j),
            Tested::Lower => (&self.lower, lower_j),
        };
        let reading = |x: f64, weight: f64| Reading {
            x,
            weight,
            upper: interpolate(&self.upper, upper_j, x),
            lower: interpolate(&self.lower, lower_j, x),
        };
        let nodes_of = |which: Tested| -> Vec<Reading> {
            let (g, _) = side(which);
            let h = g.size[0] / g.columns as f64;
            (0..=g.columns)
                .map(|i| {
                    let share = if i == 0 || i == g.columns { h / 2.0 } else { h };
                    reading(g.origin[0] + h * i as f64, share * t)
                })
                .collect()
        };
        let gauss = 0.5 / 3.0_f64.sqrt();
        let pieces = |a: f64, b: f64, out: &mut Vec<Reading>| {
            let (mid, half) = (0.5 * (a + b), b - a);
            for s in [-gauss, gauss] {
                out.push(reading(mid + s * half, 0.5 * half * t));
            }
        };
        match method {
            Method::OnePass => nodes_of(tested),
            Method::TwoPass => {
                let mut all = nodes_of(Tested::Upper);
                all.extend(nodes_of(Tested::Lower));
                all
            }
            Method::GaussPoints | Method::Segments => {
                let (g, _) = side(tested);
                let other = match tested {
                    Tested::Upper => &self.lower,
                    Tested::Lower => &self.upper,
                };
                let h = g.size[0] / g.columns as f64;
                let ho = other.size[0] / other.columns as f64;
                let mut out = Vec::new();
                for i in 0..g.columns {
                    let (a, b) = (g.origin[0] + h * i as f64, g.origin[0] + h * (i + 1) as f64);
                    if method == Method::GaussPoints {
                        pieces(a, b, &mut out);
                        continue;
                    }
                    let mut cuts = vec![a];
                    for k in 1..other.columns {
                        let x = other.origin[0] + ho * k as f64;
                        if x > a + 1e-12 * h && x < b - 1e-12 * h {
                            cuts.push(x);
                        }
                    }
                    cuts.push(b);
                    for w in cuts.windows(2) {
                        if let [lo, hi] = *w {
                            pieces(lo, hi, &mut out);
                        }
                    }
                }
                out
            }
        }
    }

    /// Presses the blocks together with the readings of `method`.
    pub fn press(&self, method: Method, tested: Tested) -> Result<Pressed, PlaneError> {
        let size = 2 * (self.lower.node_count() + self.upper.node_count());
        let mut base = Triplets::new(size);
        self.lower.assemble(&self.material, &mut base)?;
        self.upper.assemble(&self.material, &mut base)?;
        let mut load = vec![0.0; size];
        let width = self.upper.size[0];
        for (n, f) in self
            .upper
            .top_pressure(self.pressure, self.material.thickness, 0.0, width)
        {
            load[2 * n + 1] += f;
        }
        // Floor under the lower block; both left edges held sideways (the
        // line of symmetry of a block twice as wide).
        let mut held = Vec::new();
        for i in 0..=self.lower.columns {
            held.push(2 * self.lower.node(i, 0) + 1);
        }
        for j in 0..=self.lower.rows {
            held.push(2 * self.lower.node(0, j));
        }
        for j in 0..=self.upper.rows {
            held.push(2 * self.upper.node(0, j));
        }
        let readings = self.readings(method, tested);
        let coefficients: Vec<Vec<(usize, f64)>> = readings
            .iter()
            .map(|r| {
                let mut c: Vec<(usize, f64)> =
                    r.upper.iter().map(|&(n, w)| (2 * n + 1, w)).collect();
                c.extend(r.lower.iter().map(|&(n, w)| (2 * n + 1, -w)));
                c
            })
            .collect();
        let gap = |u: &[f64], c: &[(usize, f64)]| c.iter().map(|&(d, w)| w * u[d]).sum::<f64>();

        // Every reading pressed to begin with; then readings that pull are
        // let go and readings in overlap taken back, until none changes.
        let mut active = vec![true; readings.len()];
        let mut u = vec![0.0; size];
        for _ in 0..50 {
            let mut matrix = base.clone();
            for (c, (r, &on)) in coefficients.iter().zip(readings.iter().zip(&active)) {
                if on {
                    matrix.add_outer(c, self.penalty * r.weight);
                }
            }
            hold(&mut matrix, &held);
            let mut rhs = load.clone();
            for &d in &held {
                rhs[d] = 0.0;
            }
            matrix.factor()?.solve(&mut rhs);
            u = rhs;
            let next: Vec<bool> = coefficients.iter().map(|c| gap(&u, c) < 0.0).collect();
            if next == active {
                break;
            }
            active = next;
        }

        let mut deepest: f64 = 0.0;
        let mut carried = 0.0;
        let pressed: Vec<(Reading, f64)> = readings
            .into_iter()
            .zip(&coefficients)
            .map(|(r, c)| {
                let g = gap(&u, c);
                deepest = deepest.max(-g);
                let p = self.penalty * (-g).max(0.0);
                carried += p * r.weight;
                (r, p)
            })
            .collect();
        let row = |g: &Grid, j: usize| -> Result<Vec<(f64, f64)>, PlaneError> {
            (0..g.columns)
                .map(|i| {
                    let s = g.stress_at_centre(&self.material, &u, i, j)?;
                    Ok((
                        g.position(i, j)[0] + 0.5 * g.size[0] / g.columns as f64,
                        s[1],
                    ))
                })
                .collect()
        };
        let mut largest: f64 = 0.0;
        for g in [&self.lower, &self.upper] {
            for i in 0..g.columns {
                for j in 0..g.rows {
                    let s = g.stress_at_centre(&self.material, &u, i, j)?;
                    largest = largest
                        .max((s[1] + self.pressure).abs())
                        .max(s[0].abs())
                        .max(s[2].abs());
                }
            }
        }
        Ok(Pressed {
            readings: pressed,
            lower_row: row(&self.lower, self.lower.rows - 1)?,
            upper_row: row(&self.upper, 0)?,
            largest_error: largest / self.pressure,
            carried,
            deepest,
            displacements: u,
        })
    }
}

/// Nodal forces that a uniform contact pressure `pressure` gives the nodes
/// of one surface through `readings`: each reading passes `pressure · w`
/// to the nodes that interpolate it, by their weights. `side` picks the
/// upper (`true`) or lower interpolation. Returns `(node, force)` in node
/// order. The forces always add up to `pressure × Σ w`, because the
/// weights of each reading add up to one (proved:
/// `Kenoma.Interfaces.segment_forces_sum`).
pub fn nodal_forces(readings: &[Reading], pressure: f64, upper: bool) -> Vec<(usize, f64)> {
    let mut forces: Vec<(usize, f64)> = Vec::new();
    for r in readings {
        let weights = if upper { &r.upper } else { &r.lower };
        for &(n, w) in weights {
            match forces.iter_mut().find(|(m, _)| *m == n) {
                Some((_, f)) => *f += pressure * r.weight * w,
                None => forces.push((n, pressure * r.weight * w)),
            }
        }
    }
    forces.sort_by_key(|(n, _)| *n);
    forces
}

#[cfg(test)]
mod tests {
    use super::super::plane::PlaneState;
    use super::*;

    fn patch(columns: (usize, usize)) -> Result<Patch, PlaneError> {
        let material = Elastic {
            young: 1.0e4,
            poisson: 0.3,
            thickness: 0.01,
            state: PlaneState::Strain,
        };
        Patch::new(0.04, 0.01, columns, 2, material, 1000.0, 1.0e8)
    }

    #[test]
    fn matching_meshes_pass_every_way() -> Result<(), PlaneError> {
        let p = patch((4, 4))?;
        for m in [
            Method::OnePass,
            Method::TwoPass,
            Method::GaussPoints,
            Method::Segments,
        ] {
            assert!(p.press(m, Tested::Upper)?.largest_error < 1e-9, "{m:?}");
        }
        Ok(())
    }

    #[test]
    fn segments_pass_on_meshes_that_do_not_match() -> Result<(), PlaneError> {
        let p = patch((3, 5))?;
        for t in [Tested::Upper, Tested::Lower] {
            assert!(p.press(Method::Segments, t)?.largest_error < 1e-9);
        }
        Ok(())
    }
}
