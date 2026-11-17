//! A column of soft tissue squeezed between two plates until it bows, and
//! four ways of taking Newton's steps from a nearly straight start: the
//! exact stiffness with no repair, the repaired (positive) stiffness, the
//! exact stiffness shifted until it is positive definite, and the exact
//! stiffness with the mass term of a short time step added.
//!
//! The energies, unbalanced forces and both stiffness matrices are the
//! simulator's own (`biomech::tissue::solid`). The browser build of the
//! simulator has no direct solver, and the shifted step needs one, because
//! it is the factorisation that says whether a matrix is positive definite.
//! This lab therefore factorises its small matrices itself, in the order of
//! the nodes, keeping only the band of entries next to the diagonal in
//! which the factors of a lattice's matrix lie.

use biomech::tissue::outer_faces::{outer_faces, triangles};
use biomech::tissue::solid::{Material, Solid, SolidError};
use biomech::tissue::sparse::BlockMatrix;
use nalgebra::Vector3;

use super::{failed_frame, label, line, plot_spec, readout, series, source, Presses};
use crate::labs::Panel;
use crate::view::{Camera, Description, Frame, Item, PlotData, Role, SeriesKind};
use crate::{Lab, LabError};

/// Width and height of the column, in metres.
const SIDE: f64 = 0.012;
const HEIGHT: f64 = 0.048;
/// Bricks across, up and deep.
const BRICKS: [usize; 3] = [3, 12, 3];
/// Shear modulus of relaxed muscle, 5 kPa (source `eby2015`, rounded).
const SHEAR: f64 = 5.0e3;
/// Bulk modulus ÷ shear modulus.
const BULK_RATIO: f64 = 1000.0;
/// The search stops when no free coordinate has more than this unbalanced,
/// in newtons.
const FORCE_TOLERANCE: f64 = 1e-7;
/// Most steps a search may take.
const MOST_STEPS: usize = 200;
/// Sideways bow given to the straight balanced column to start from, at
/// its middle, in metres.
const NUDGE: f64 = 0.0002;
/// The squeeze is reached in steps of at most this much, each balanced
/// straight, before the nudge.
const RAMP_STEP: f64 = 0.025;
/// First shift tried when the exact stiffness fails, in N/m; it is raised
/// fourfold after each failure, and lowered fourfold after each full step,
/// being dropped below a sixteenth of the first.
const FIRST_SHIFT: f64 = 1.0;
const SHIFT_TRIES: usize = 12;
/// Density of muscle, kg/m³, and the time step whose mass term is added.
const DENSITY: f64 = 1060.0;
const TIME_STEP: f64 = 0.005;
/// Shortest step the line search tries, as a power of a half.
const MAX_HALVINGS: usize = 40;
/// Decrease of the potential a step must give, as a fraction of what the
/// slope promises.
const SUFFICIENT_DECREASE: f64 = 1e-4;
/// Below this share of the energy the energy cannot tell steps apart, and
/// a step is judged by the slope along it, which must at least halve.
const ENERGY_RESOLUTION: f64 = 1e-12;

const METHODS: [&str; 4] = [
    "Exact stiffness, no repair",
    "Repaired stiffness",
    "Shifted stiffness",
    "Mass term of a 5 ms step",
];

/// A symmetric matrix of the free coordinates kept as its band about the
/// diagonal, factorised as L D Lᵀ without exchanging rows.
struct Band {
    n: usize,
    width: usize,
    /// Row `i`, column `j` (with `i − width ≤ j ≤ i`) at `i * (width + 1) + j + width − i`.
    entries: Vec<f64>,
}

impl Band {
    fn zeros(n: usize, width: usize) -> Self {
        Self {
            n,
            width,
            entries: vec![0.0; n * (width + 1)],
        }
    }

    fn slot(&self, i: usize, j: usize) -> usize {
        i * (self.width + 1) + j + self.width - i
    }

    fn get(&self, i: usize, j: usize) -> f64 {
        if j > i || i - j > self.width {
            0.0
        } else {
            self.entries[self.slot(i, j)]
        }
    }

    fn add(&mut self, i: usize, j: usize, value: f64) {
        let (i, j) = if j > i { (j, i) } else { (i, j) };
        debug_assert!(i - j <= self.width, "entry ({i}, {j}) outside the band");
        if i - j <= self.width {
            let slot = self.slot(i, j);
            self.entries[slot] += value;
        }
    }

    fn add_diagonal(&mut self, values: impl Fn(usize) -> f64) {
        for i in 0..self.n {
            self.add(i, i, values(i));
        }
    }

    /// The factors: unit lower triangle `L` in the band (diagonal unused)
    /// and the pivots `D`. `None` when a pivot is zero.
    // The band's row and column numbers are the arithmetic here; iterators
    // over `d` would hide them.
    #[allow(clippy::needless_range_loop)]
    fn factorise(&self) -> Option<Factor> {
        let (n, w) = (self.n, self.width);
        let mut l = Band::zeros(n, w);
        let mut d = vec![0.0; n];
        for j in 0..n {
            let mut pivot = self.get(j, j);
            for k in j.saturating_sub(w)..j {
                let ljk = l.get(j, k);
                pivot -= ljk * ljk * d[k];
            }
            if pivot == 0.0 || !pivot.is_finite() {
                return None;
            }
            d[j] = pivot;
            for i in j + 1..(j + w + 1).min(n) {
                let mut value = self.get(i, j);
                for k in i.saturating_sub(w)..j {
                    value -= l.get(i, k) * l.get(j, k) * d[k];
                }
                let slot = l.slot(i, j);
                l.entries[slot] = value / pivot;
            }
        }
        Some(Factor { l, d })
    }
}

struct Factor {
    l: Band,
    d: Vec<f64>,
}

impl Factor {
    /// Whether every pivot is positive: the matrix is positive definite.
    fn positive(&self) -> bool {
        self.d.iter().all(|&d| d > 0.0)
    }

    fn solve(&self, b: &[f64]) -> Vec<f64> {
        let (n, w) = (self.l.n, self.l.width);
        let mut x = b.to_vec();
        for i in 0..n {
            for k in i.saturating_sub(w)..i {
                x[i] -= self.l.get(i, k) * x[k];
            }
        }
        for (value, d) in x.iter_mut().zip(&self.d) {
            *value /= d;
        }
        for i in (0..n).rev() {
            for k in i + 1..(i + w + 1).min(n) {
                x[i] -= self.l.get(k, i) * x[k];
            }
        }
        x
    }
}

/// The column and the numbering of its free coordinates.
struct Column {
    solid: Solid,
    /// Free coordinate of each node and axis, `None` on the plates.
    free: Vec<[Option<usize>; 3]>,
    count: usize,
    width: usize,
    /// Each free coordinate's share of the mass term, in N/m.
    mass: Vec<f64>,
    surface: Vec<[u32; 3]>,
    middle: Vec<usize>,
}

impl Column {
    fn new() -> Result<Self, SolidError> {
        let material = Material {
            shear_modulus: SHEAR,
            bulk_modulus: BULK_RATIO * SHEAR,
            fibre_law: None,
        };
        let origin = Vector3::new(-0.5 * SIDE, 0.0, -0.5 * SIDE);
        let solid = Solid::block(
            origin,
            Vector3::new(SIDE, HEIGHT, SIDE),
            BRICKS,
            material,
            Vector3::y(),
        )?;
        let mut free = vec![[None; 3]; solid.node_count()];
        let mut count = 0;
        // Layer by layer up the column, so that the coordinates a brick
        // ties together are never far apart in the numbering.
        let mut order: Vec<usize> = (0..solid.node_count()).collect();
        let reference = solid.reference();
        order.sort_by(|&a, &b| {
            let key = |n: usize| (reference[n].y, reference[n].z, reference[n].x);
            key(a)
                .partial_cmp(&key(b))
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        for node in order {
            let p = reference[node];
            if p.y > 1e-9 && p.y < HEIGHT - 1e-9 {
                for slot in &mut free[node] {
                    *slot = Some(count);
                    count += 1;
                }
            }
        }
        // Coordinates are numbered with the nodes, so the farthest a brick
        // reaches is one layer up, one row over and one node along.
        let width = 3 * (1 + (BRICKS[0] + 1) * (1 + (BRICKS[2] + 1))) + 2;
        let volumes = solid.lumped_volumes();
        let mut mass = vec![0.0; count];
        for (node, slots) in free.iter().enumerate() {
            for slot in slots.iter().flatten() {
                mass[*slot] = DENSITY * volumes[node] / (TIME_STEP * TIME_STEP);
            }
        }
        let bricks: Vec<[usize; 8]> = solid.elements().iter().map(|e| e.nodes).collect();
        let surface = triangles(&outer_faces(&bricks))
            .into_iter()
            .map(|t| t.map(|n| n as u32))
            .collect();
        let middle = (0..solid.node_count())
            .filter(|&n| (solid.reference()[n].y - 0.5 * HEIGHT).abs() < 1e-9)
            .collect();
        Ok(Self {
            solid,
            free,
            count,
            width,
            mass,
            surface,
            middle,
        })
    }

    /// Energy, gradient on the free coordinates and, when asked, the
    /// stiffness (`positive` for the repaired one) as a band.
    fn evaluate(
        &self,
        x: &[Vector3<f64>],
        stiffness: Option<bool>,
    ) -> Result<(f64, Vec<f64>, Option<Band>), SolidError> {
        let mut matrix: Option<BlockMatrix> = stiffness.map(|_| self.solid.stiffness_pattern());
        let state = match (stiffness, matrix.as_mut()) {
            (Some(true), Some(m)) => self.solid.assemble_positive(x, &[0.0], m)?,
            (_, m) => self.solid.assemble(x, &[0.0], m)?,
        };
        let mut gradient = vec![0.0; self.count];
        for (node, slots) in self.free.iter().enumerate() {
            for (axis, slot) in slots.iter().enumerate() {
                if let Some(slot) = slot {
                    gradient[*slot] = state.gradient[node][axis];
                }
            }
        }
        let band = matrix.map(|m| {
            let mut band = Band::zeros(self.count, self.width);
            for (row, column, block) in m.blocks() {
                for a in 0..3 {
                    for b in 0..3 {
                        if let (Some(i), Some(j)) = (self.free[row][a], self.free[column][b]) {
                            if j <= i {
                                band.add(i, j, block[(a, b)]);
                            }
                        }
                    }
                }
            }
            band
        });
        Ok((state.energy, gradient, band))
    }

    fn moved(&self, x: &[Vector3<f64>], step: &[f64], fraction: f64) -> Vec<Vector3<f64>> {
        let mut y = x.to_vec();
        for (node, slots) in self.free.iter().enumerate() {
            for (axis, slot) in slots.iter().enumerate() {
                if let Some(slot) = slot {
                    y[node][axis] += fraction * step[*slot];
                }
            }
        }
        y
    }

    /// Mean sideways (x) displacement of the middle layer, in metres.
    fn bow(&self, x: &[Vector3<f64>]) -> f64 {
        let reference = self.solid.reference();
        self.middle
            .iter()
            .map(|&n| x[n].x - reference[n].x)
            .sum::<f64>()
            / self.middle.len().max(1) as f64
    }
}

fn largest(values: &[f64]) -> f64 {
    values.iter().fold(0.0, |m: f64, v| m.max(v.abs()))
}

fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

/// One search, step by step.
struct Search {
    x: Vec<Vector3<f64>>,
    residuals: Vec<f64>,
    factorisations: usize,
    shift: f64,
    /// Whether the exact stiffness factorised as positive definite at the
    /// shape the last step started from.
    exact_positive: bool,
    failed: Option<String>,
}

pub(crate) struct NewtonShiftLab {
    panel: Panel,
    presses: Presses,
    column: Column,
    straight: Vec<Vector3<f64>>,
    /// Whether the exact stiffness of the straight balance is positive definite.
    straight_stable: bool,
    search: Search,
    /// The residuals of the searches already run at this squeeze, by method.
    runs: [Vec<f64>; 4],
}

impl NewtonShiftLab {
    pub(crate) fn new() -> Result<Self, LabError> {
        let panel = Panel::new()
            .range("squeeze", "Squeeze", "%", (5.0, 35.0, 1.0), 25.0, true)
            .choice("method", "Each step uses", &METHODS, 1);
        let column = Column::new().map_err(model)?;
        let x = column.solid.reference().to_vec();
        let mut lab = Self {
            panel,
            presses: Presses::every(0.5),
            column,
            straight: x.clone(),
            straight_stable: true,
            search: Search {
                x,
                residuals: Vec::new(),
                factorisations: 0,
                shift: 0.0,
                exact_positive: true,
                failed: None,
            },
            runs: Default::default(),
        };
        lab.squeeze()?;
        lab.restart()?;
        Ok(lab)
    }

    fn method(&self) -> usize {
        (self.panel.get("method").round() as usize).min(METHODS.len() - 1)
    }

    /// Balances the straight column at the squeeze set, in steps.
    fn squeeze(&mut self) -> Result<(), LabError> {
        let target = 0.01 * self.panel.get("squeeze");
        let column = &self.column;
        let reference = column.solid.reference();
        let mut x = reference.to_vec();
        let parts = (target / RAMP_STEP).ceil().max(1.0) as usize;
        let mut last = 0.0;
        for part in 1..=parts {
            let squeeze = target * part as f64 / parts as f64;
            // Every height shortens in proportion as a start, and the
            // column widens to keep its volume, except where it is glued.
            let along = (1.0 - squeeze) / (1.0 - last);
            let across = along.sqrt().recip();
            for (p, r) in x.iter_mut().zip(reference) {
                p.y *= along;
                if r.y > 1e-9 && r.y < HEIGHT - 1e-9 {
                    p.x *= across;
                    p.z *= across;
                }
            }
            last = squeeze;
            let mut balanced = false;
            for _ in 0..60 {
                let (_, gradient, band) = column.evaluate(&x, Some(false)).map_err(model)?;
                if largest(&gradient) < 1e-2 * FORCE_TOLERANCE {
                    balanced = true;
                    break;
                }
                let factor = band.and_then(|b| b.factorise()).ok_or_else(|| {
                    LabError::Model("the straight column's stiffness has a zero pivot".into())
                })?;
                let step: Vec<f64> = factor.solve(&gradient).iter().map(|v| -v).collect();
                x = full_or_halved(column, &x, &step)?;
            }
            if !balanced {
                return Err(LabError::Model(
                    "the straight column could not be balanced at this squeeze".into(),
                ));
            }
        }
        let (_, _, band) = column.evaluate(&x, Some(false)).map_err(model)?;
        self.straight_stable = band
            .and_then(|b| b.factorise())
            .is_some_and(|f| f.positive());
        self.straight = x;
        self.runs = Default::default();
        Ok(())
    }

    /// Starts the search from the straight column given a small bow.
    fn restart(&mut self) -> Result<(), LabError> {
        self.presses.clear();
        let mut x = self.straight.clone();
        for (p, r) in x.iter_mut().zip(self.column.solid.reference()) {
            let s = r.y / HEIGHT;
            p.x += NUDGE * 0.5 * (1.0 - (2.0 * std::f64::consts::PI * s).cos());
        }
        let (_, gradient, _) = self.column.evaluate(&x, None).map_err(model)?;
        self.search = Search {
            x,
            residuals: vec![largest(&gradient)],
            factorisations: 0,
            shift: 0.0,
            exact_positive: true,
            failed: None,
        };
        self.runs[self.method()] = self.search.residuals.clone();
        Ok(())
    }

    fn balanced(&self) -> bool {
        self.search
            .residuals
            .last()
            .is_some_and(|&r| r <= FORCE_TOLERANCE)
    }

    fn steps(&self) -> usize {
        self.search.residuals.len().saturating_sub(1)
    }

    /// One step of the chosen method.
    fn step(&mut self) -> Result<(), LabError> {
        let method = self.method();
        let column = &self.column;
        let search = &mut self.search;
        let (energy, gradient, band) = column.evaluate(&search.x, Some(false)).map_err(model)?;
        let exact = band.ok_or_else(|| LabError::Model("no stiffness".into()))?;
        let factor = exact.factorise();
        search.factorisations += 1;
        search.exact_positive = factor.as_ref().is_some_and(Factor::positive);
        let repaired = |search: &mut Search| -> Result<Factor, LabError> {
            let (_, _, band) = column.evaluate(&search.x, Some(true)).map_err(model)?;
            search.factorisations += 1;
            band.and_then(|b| b.factorise())
                .filter(Factor::positive)
                .ok_or_else(|| LabError::Model("the repaired stiffness did not factorise".into()))
        };
        let chosen = match method {
            0 => factor
                .ok_or_else(|| LabError::Model("the exact stiffness has a zero pivot".into()))?,
            1 => repaired(search)?,
            2 => {
                let mut found = factor
                    .filter(|_| search.shift == 0.0)
                    .filter(Factor::positive);
                let mut shift = search.shift;
                let mut tries = 0;
                while found.is_none() && tries < SHIFT_TRIES {
                    shift = if shift == 0.0 {
                        FIRST_SHIFT
                    } else if tries == 0 {
                        shift
                    } else {
                        4.0 * shift
                    };
                    let mut shifted = Band {
                        n: exact.n,
                        width: exact.width,
                        entries: exact.entries.clone(),
                    };
                    shifted.add_diagonal(|_| shift);
                    search.factorisations += 1;
                    found = shifted.factorise().filter(Factor::positive);
                    tries += 1;
                }
                search.shift = if found.is_some() { shift } else { 0.0 };
                match found {
                    Some(f) => f,
                    None => repaired(search)?,
                }
            }
            _ => {
                let mut massed = Band {
                    n: exact.n,
                    width: exact.width,
                    entries: exact.entries.clone(),
                };
                massed.add_diagonal(|i| column.mass[i]);
                search.factorisations += 1;
                match massed.factorise().filter(Factor::positive) {
                    Some(f) => f,
                    None => repaired(search)?,
                }
            }
        };
        let step: Vec<f64> = chosen.solve(&gradient).iter().map(|v| -v).collect();
        let (x, fraction) = if method == 0 {
            // No repair and no test of the energy: the step is taken as
            // Newton's method gives it, halved only if a brick would turn
            // inside out.
            (full_or_halved(column, &search.x, &step)?, 1.0)
        } else {
            line_search(column, &search.x, energy, &gradient, &step)?
        };
        if method == 2 && fraction == 1.0 {
            search.shift /= 4.0;
            if search.shift < FIRST_SHIFT / 16.0 {
                search.shift = 0.0;
            }
        }
        search.x = x;
        let (_, gradient, _) = column.evaluate(&search.x, None).map_err(model)?;
        search.residuals.push(largest(&gradient));
        self.runs[method] = search.residuals.clone();
        Ok(())
    }
}

fn model(error: SolidError) -> LabError {
    LabError::Model(error.to_string())
}

/// The full step, or the longest of its halvings that turns no brick inside out.
fn full_or_halved(
    column: &Column,
    x: &[Vector3<f64>],
    step: &[f64],
) -> Result<Vec<Vector3<f64>>, LabError> {
    let mut fraction = 1.0;
    for _ in 0..MAX_HALVINGS {
        let y = column.moved(x, step, fraction);
        if column.evaluate(&y, None).is_ok() {
            return Ok(y);
        }
        fraction *= 0.5;
    }
    Err(LabError::Model(
        "every halving of the step turns a brick inside out".into(),
    ))
}

/// Backtracking along `step` until the energy has fallen enough.
fn line_search(
    column: &Column,
    x: &[Vector3<f64>],
    energy: f64,
    gradient: &[f64],
    step: &[f64],
) -> Result<(Vec<Vector3<f64>>, f64), LabError> {
    let slope = dot(gradient, step);
    if slope >= 0.0 {
        return Err(LabError::Model("the step does not point downhill".into()));
    }
    let mut fraction = 1.0;
    for _ in 0..MAX_HALVINGS {
        let y = column.moved(x, step, fraction);
        if let Ok((trial, trial_gradient, _)) = column.evaluate(&y, None) {
            let promised = fraction * slope;
            let unresolved = promised.abs() < ENERGY_RESOLUTION * energy.abs();
            let fell = trial <= energy + SUFFICIENT_DECREASE * promised;
            let flatter = dot(&trial_gradient, step).abs() <= 0.5 * slope.abs();
            if fell || (unresolved && flatter) {
                return Ok((y, fraction));
            }
        }
        fraction *= 0.5;
    }
    Err(LabError::Model(
        "no shortened step lowers the energy".into(),
    ))
}

impl Lab for NewtonShiftLab {
    fn describe(&self) -> Description {
        Description {
            name: "newton-shift".into(),
            title: "Steps near a saddle".into(),
            summary: "A column of relaxed muscle tissue 48 mm tall and 12 mm square, \
                      between two plates it is glued to, squeezed by the share set. The \
                      straight squeezed column is balanced first; the search then starts \
                      from it bent sideways by 0.2 mm at its middle. Each press of Step is \
                      one step of Newton's method, made with the stiffness chosen: the exact \
                      one as it is, the repaired one in which each brick's downward \
                      curvatures are set to zero, the exact one with a shift added to its \
                      diagonal until it factorises, or the exact one with the mass term of a \
                      5 ms time step added. The plot keeps each method's search at this \
                      squeeze. The matrices are factorised by the laboratory, as the \
                      desktop's direct solver would do. Left out: the column has no weight \
                      and no fibre force, and the time step's mass term is added to the \
                      stiffness only, not to the forces."
                .into(),
            controls: self.panel.controls(),
            plots: vec![plot_spec(
                "residual",
                "Largest unbalanced force after each step",
                "steps taken",
                "force in newtons, as a power of ten",
            )],
            sources: vec![
                source(
                    "teran2005-quasistatic",
                    "The repaired stiffness: each element's negative curvatures clamped to \
                     zero, which changes the steps towards a minimum and not the minimum \
                     itself (sections 3 and 5).",
                ),
                source(
                    "longva2023-pitfalls",
                    "A repaired stiffness differs from the true one even near a minimum, so \
                     Newton's fast convergence is lost (section 4.1).",
                ),
                source(
                    "eby2015",
                    "Shear modulus of relaxed biceps muscle, 5.2 kPa (Table 1), rounded to \
                     5 kPa.",
                ),
            ],
            camera: Camera {
                target: [0.004, 0.024, 0.0],
                extent: [0.07, 0.075],
                azimuth: 20.0,
                elevation: 12.0,
            },
            frame_seconds: self.presses.frame_seconds(),
        }
    }

    fn set(&mut self, control: &str, value: f64) -> Result<(), LabError> {
        let squeeze = self.panel.get("squeeze");
        if self.panel.set(control, value)? {
            if (self.panel.get("squeeze") - squeeze).abs() > 1e-12 {
                self.squeeze()?;
            }
            self.restart()?;
        }
        Ok(())
    }

    fn reset(&mut self) {
        let _ = self.restart();
    }

    fn advance(&mut self, seconds: f64) -> Result<(), LabError> {
        let room = MOST_STEPS.saturating_sub(self.steps()) as u32;
        for _ in 0..self.presses.take(seconds, room) {
            if self.balanced() || self.search.failed.is_some() {
                break;
            }
            if let Err(error) = self.step() {
                self.search.failed = Some(error.to_string());
            }
        }
        Ok(())
    }

    fn frame(&self) -> Frame {
        let column = &self.column;
        let x = &self.search.x;
        let Some(&residual) = self.search.residuals.last() else {
            return failed_frame(self.presses.time(), &LabError::Model("no search".into()));
        };
        let bow = column.bow(x);
        let squeeze = self.panel.get("squeeze");
        let top = HEIGHT * (1.0 - 0.01 * squeeze);
        let mut scene = vec![Item::Mesh {
            vertices: x.iter().map(|p| [p.x, p.y, p.z]).collect(),
            triangles: column.surface.clone(),
            role: Role::Muscle,
        }];
        for (y, side) in [(0.0, -1.0), (top, 1.0)] {
            scene.push(Item::Box {
                center: [0.0, y + side * 0.0015, 0.0],
                half_extents: [0.012, 0.0015, 0.012],
                axes: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
                role: Role::Bone,
            });
        }
        // A ruler across the middle, numbered in millimetres of bow.
        let middle = 0.5 * top;
        scene.push(Item::Ruler {
            from: [-0.006, middle - 0.004, 0.5 * SIDE],
            to: [0.024, middle - 0.004, 0.5 * SIDE],
            ticks: 15,
            major: 5,
            value_from: -6.0,
            value_to: 24.0,
            unit: "mm".into(),
        });
        scene.push(line(
            vec![[0.0, 0.0, 0.5 * SIDE], [0.0, top, 0.5 * SIDE]],
            Role::Reference,
        ));
        scene.push(label(
            [0.022, middle + 0.006, 0.5 * SIDE],
            format!(
                "bow {:.2} mm",
                if bow.abs() < 5e-6 { 0.0 } else { 1000.0 * bow }
            ),
        ));
        scene.push(label(
            [0.018, top + 0.008, 0.0],
            format!("squeezed {squeeze:.0} %"),
        ));
        let steps = self.steps();
        let balanced = self.balanced();
        let notice = if let Some(reason) = &self.search.failed {
            format!("The search stopped: {reason}.")
        } else if balanced {
            let shape = if bow.abs() < 1e-5 {
                if self.straight_stable {
                    "straight, a stable balance"
                } else {
                    "straight: a balance, but a saddle, where the exact stiffness is not positive definite"
                }
            } else {
                "bowed sideways"
            };
            format!(
                "Balanced after {steps} step{}: {shape}.",
                if steps == 1 { "" } else { "s" }
            )
        } else if steps >= MOST_STEPS {
            format!("Not balanced in {MOST_STEPS} steps.")
        } else {
            String::new()
        };
        let power = |r: f64| r.max(1e-16).log10();
        let curves = self
            .runs
            .iter()
            .zip(METHODS)
            .filter(|(run, _)| !run.is_empty())
            .map(|(run, name)| {
                series(
                    name,
                    run.iter()
                        .enumerate()
                        .map(|(i, &r)| [i as f64, power(r)])
                        .collect(),
                    SeriesKind::Model,
                )
            })
            .collect();
        Frame {
            time: self.presses.time(),
            readouts: vec![
                readout("Steps taken", steps as f64, ""),
                readout("Largest unbalanced force", residual, "N"),
                readout(
                    "Factorisations tried",
                    self.search.factorisations as f64,
                    "",
                ),
                readout("Shift in use", self.search.shift, "N/m"),
                readout(
                    "Exact stiffness positive definite where the last step began",
                    if self.search.exact_positive { 1.0 } else { 0.0 },
                    "",
                ),
                readout(
                    "Straight balance is stable",
                    if self.straight_stable { 1.0 } else { 0.0 },
                    "",
                ),
                readout("Bow at the middle", 1000.0 * bow, "mm"),
            ],
            scene,
            plots: vec![PlotData {
                name: "residual".into(),
                series: curves,
                cursor: Some([steps as f64, power(residual)]),
            }],
            notice,
        }
    }
}
