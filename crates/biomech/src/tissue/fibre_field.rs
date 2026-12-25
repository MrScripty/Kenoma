//! Fibre directions, and a coordinate along the muscle, from its shape.
//!
//! A potential `u` is found that solves Laplace's equation `∇²u = 0` inside
//! the body, with no flux through the body's surface, the value 0 on the
//! nodes of the origin attachment and 1 on those of the insertion. Its
//! gradient runs from origin to insertion without crossing the surface and
//! without sources or swirls in between, and the fibre direction of each
//! element is that gradient, normalised.
//!
//! The idea is that of Choi & Blemker (2013), *Skeletal muscle fascicle
//! arrangements can be reconstructed using a Laplacian vector field
//! simulation*, PLoS ONE 8(10):e77576: fascicles follow a field that is
//! rotation-free and divergence-free, so it is the gradient of a solution of
//! Laplace's equation, with zero normal gradient on the muscle belly's
//! surface. This module differs from the paper in the condition at the
//! attachments: the paper imposes a uniform flux over each attachment area
//! (inflow at one, the same outflow at the other); here the potential itself
//! is fixed at the attachment nodes. A fixed potential needs no measure of
//! attachment area on the lattice, and makes `u` a coordinate that runs from
//! exactly 0 to exactly 1 along the muscle. Where an attachment is a flat
//! cross-section, as at the end of a straight or evenly bent muscle, the two
//! conditions give the same field. On a broad attachment along the muscle's
//! side they do not: a fixed potential makes every fibre leave the bone
//! square to it. [`FibreField::solve_from`] with [`OriginCondition::Inflow`]
//! imposes the paper's even inflow over the origin instead.
//!
//! The equation is discretised on the lattice's cubes with the same
//! trilinear interpolation the tissue uses, each cube weighted by its filled
//! fraction (with the solid's minimum weight). The no-flux condition needs
//! nothing more: it is what the weighted equations give at the surface.
//!
//! In a cube cut by the surface the gradient is set largely by the values at
//! the corners outside the body, which the weighted equations determine
//! poorly: on a bent tube the direction of a nearly empty cube is up to 30°
//! from the tangent to the centreline, where full cubes are within 2°. A cut
//! cube therefore takes the mean direction of the 27 cubes around it
//! (itself included), each weighted by its filled fraction. On the same
//! tube that brings every cube within 2° (see `tests/tissue_bodies.rs`).
//!
//! A cube whose eight corners all belong to one attachment has a constant
//! potential and so no gradient. It is given the mean direction of the
//! cubes it shares a face with, working inwards from the cubes that have a
//! direction of their own. Such cubes are held rigidly by their attachment,
//! so the choice does not affect the mechanics.
//!
//! # Conduction that prefers a direction
//!
//! [`FibreField::solve_along`] solves `∇·(D ∇u) = 0` instead, with the
//! conductivity `D = I + (k − 1) a aᵀ` of each cube `k` times larger along a
//! given unit direction `a` of that cube than across it, and takes the fibre
//! direction along the flux `D ∇u`. With `k = 1` it is [`FibreField::solve`].
//! A field line of the flux runs `√k` times further along `a` than an
//! isotropic one does to cross the same distance across it: between a broad
//! origin and an aponeurosis that face each other, the isotropic field's
//! fibres cross straight over, and a larger `k` lays them along the muscle.
//! The flux is the sense of "fibre direction" throughout below: the
//! stations weigh each point by the gradient's component along the flux,
//! and the field lines of [`FibreField::line_lengths`] follow the flux.
//!
//! # A coordinate along the muscle
//!
//! The surfaces `u = constant` cut the muscle across its fibres. Their areas
//! come from the identity `∫ |∇u| dV = ∫ A(u) du` over any part of the body
//! (the coarea formula): the area of the cross-sections in the slab between
//! two values of `u` is the integral of `|∇u|` over the slab, divided by the
//! difference of the two values. With a preferred direction the integrand is
//! `∇u · q̂`, `q̂` the unit flux, which gives the area of the cross-sections
//! square to the fibres. [`FibreField::stations`] divides the range
//! 0 to 1 into equal steps and reports, for each slab, its volume, its mean
//! cross-sectional area, and its thickness (volume over area).

use nalgebra::{Matrix3, Vector3};

use super::lattice::{cube_fraction, trilinear_gradients, trilinear_weights, Lattice};
use super::solid::direct_step;
use super::sparse::{conjugate_gradient, BlockMatrix, Held};

/// Small cubes along each edge of a lattice cube when the body is sorted
/// into slabs of the potential: within each small cube the potential is
/// taken as linear, which makes the slab volumes exact for a potential that
/// is linear and second-order accurate otherwise.
const SLAB_SUBDIVISIONS: usize = 2;

/// The solved potential must balance at every free node to this fraction of
/// the lattice spacing (the size of the terms of a node's equation).
const BALANCE_TOLERANCE: f64 = 1e-9;

/// A cube across which the potential changes by less than this (of its
/// whole range, 0 to 1) has no direction of its own. That happens where all
/// eight corners belong to one attachment.
const FLAT_CUBE: f64 = 1e-12;

/// A cube filled to within this of 1 counts as full (not cut by the surface).
const FULL_CUBE: f64 = 1e-9;

/// Relative residual at which the iterative fallback stops.
const ITERATIVE_TOLERANCE: f64 = 1e-13;

/// Why a fibre field could not be found.
#[derive(Debug, thiserror::Error, PartialEq)]
pub enum FibreFieldError {
    #[error("the origin attachment has no nodes")]
    NoOrigin,
    #[error("the insertion attachment has no nodes")]
    NoInsertion,
    #[error("attachment node {node} does not exist: the lattice has {count} nodes")]
    UnknownNode { node: usize, count: usize },
    #[error("node {node} is in both the origin and the insertion attachment")]
    InBothAttachments { node: usize },
    #[error("the minimum filled fraction must be above 0 and at most 1")]
    InvalidMinFill,
    #[error(
        "the potential could not be solved (unbalanced by {residual}); part of the lattice may be joined to neither attachment"
    )]
    NotSolved { residual: f64 },
    #[error("the potential does not change across cube {cell} or any cube joined to it, so it has no fibre direction")]
    NoDirection { cell: usize },
    #[error("at least one station is needed")]
    NoStations,
    #[error(
        "a unit preferred direction is needed for each of the {cells} cubes; {given} were given"
    )]
    Directions { cells: usize, given: usize },
    #[error("the conduction along the preferred direction must be at least that across it, not {0} times")]
    Ratio(f64),
}

/// `∫ ∇N_aᵀ D ∇N_b` over the unit cube for its eight trilinear shape
/// functions and a constant tensor `D = I + (ratio − 1) a aᵀ`, by the
/// two-point Gauss rule (exact for these integrands).
fn unit_conduction(along: &Vector3<f64>, ratio: f64) -> [[f64; 8]; 8] {
    let mut matrix = [[0.0; 8]; 8];
    let offset = 0.5 / 3.0_f64.sqrt();
    for point in 0..8 {
        let at = |axis: usize| {
            if (point >> axis) & 1 == 1 {
                0.5 + offset
            } else {
                0.5 - offset
            }
        };
        let gradients = trilinear_gradients(&Vector3::new(at(0), at(1), at(2)));
        for a in 0..8 {
            let flux = gradients[a] + along * ((ratio - 1.0) * along.dot(&gradients[a]));
            for b in 0..8 {
                matrix[a][b] += flux.dot(&gradients[b]) / 8.0;
            }
        }
    }
    matrix
}

/// What the field is given on the nodes of the origin.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum OriginCondition {
    /// The potential 0: the field lines then leave the attachment square to
    /// it, whatever the conduction, for the gradient of a constant along a
    /// surface has no part along it.
    #[default]
    Potential,
    /// The same inflow at every node, as Choi & Blemker (2013) impose it
    /// over each attachment: a field line joins the flow that passes along
    /// the attachment from further up, so fibres can leave a bone at a slant.
    /// The potential is scaled to run from 0, its least value, to 1 on the
    /// insertion; the fibres begin over a range of it, so a surface
    /// `u = constant` near the origin carries only a part of the muscle, and
    /// the strength must follow the flow ([`FibreField::bundle_areas`]).
    Inflow,
}

/// The potential along a muscle and the fibre directions it gives.
#[derive(Clone, Debug, PartialEq)]
pub struct FibreField {
    potential: Vec<f64>,
    gradients: Vec<Vector3<f64>>,
    directions: Vec<Vector3<f64>>,
    /// The preferred direction of each cube and how much more the field
    /// conducts along it ([`Self::solve_along`]); `None` for none.
    conduction: Option<(Vec<Vector3<f64>>, f64)>,
    /// The flow from the origin to the insertion, where the field was given
    /// one ([`OriginCondition::Inflow`]) and not a potential at the origin.
    inflow: Option<f64>,
}

/// What [`FibreField::carried_to_ends`] brings to the insertion's set.
#[derive(Clone, Debug, PartialEq)]
pub struct CarriedToEnds {
    /// The amount that reaches each node of the lattice (zero but at the
    /// nodes where the potential is 1).
    pub arrived: Vec<f64>,
    /// The amount held at nodes from which the flux leads nowhere higher.
    pub lost: f64,
}

/// `∫ ∇N_a · ∇N_b` over the unit cube for its eight trilinear shape
/// functions, by the two-point Gauss rule (exact for these integrands).
fn unit_laplacian() -> [[f64; 8]; 8] {
    let mut matrix = [[0.0; 8]; 8];
    let offset = 0.5 / 3.0_f64.sqrt();
    for point in 0..8 {
        let at = |axis: usize| {
            if (point >> axis) & 1 == 1 {
                0.5 + offset
            } else {
                0.5 - offset
            }
        };
        let gradients = trilinear_gradients(&Vector3::new(at(0), at(1), at(2)));
        for a in 0..8 {
            for b in 0..8 {
                matrix[a][b] += gradients[a].dot(&gradients[b]) / 8.0;
            }
        }
    }
    matrix
}

impl FibreField {
    /// Solves for the potential on `lattice` with the value 0 on the nodes
    /// `origin` and 1 on the nodes `insertion`. `min_fill` is the smallest
    /// weight a cube is given; use the solid's
    /// ([`super::solid::DEFAULT_MIN_FILL`]).
    pub fn solve(
        lattice: &Lattice,
        origin: &[usize],
        insertion: &[usize],
        min_fill: f64,
    ) -> Result<Self, FibreFieldError> {
        Self::solve_with(
            lattice,
            origin,
            insertion,
            min_fill,
            None,
            OriginCondition::Potential,
        )
    }

    /// As [`Self::solve`], with the field conducting `ratio` (at least 1)
    /// times more along `along[cube]` (a unit vector for each cube of the
    /// lattice) than across it; see the module description.
    pub fn solve_along(
        lattice: &Lattice,
        origin: &[usize],
        insertion: &[usize],
        min_fill: f64,
        along: &[Vector3<f64>],
        ratio: f64,
    ) -> Result<Self, FibreFieldError> {
        let condition = OriginCondition::Potential;
        Self::solve_from(
            lattice, origin, insertion, min_fill, along, ratio, condition,
        )
    }

    /// As [`Self::solve_along`], with `condition` on the nodes of the origin.
    pub fn solve_from(
        lattice: &Lattice,
        origin: &[usize],
        insertion: &[usize],
        min_fill: f64,
        along: &[Vector3<f64>],
        ratio: f64,
        condition: OriginCondition,
    ) -> Result<Self, FibreFieldError> {
        let cells = lattice.cells().len();
        if along.len() != cells || along.iter().any(|a| (a.norm() - 1.0).abs() > 1e-9) {
            return Err(FibreFieldError::Directions {
                cells,
                given: along.len(),
            });
        }
        if !(ratio.is_finite() && ratio >= 1.0) {
            return Err(FibreFieldError::Ratio(ratio));
        }
        Self::solve_with(
            lattice,
            origin,
            insertion,
            min_fill,
            Some((along.to_vec(), ratio)),
            condition,
        )
    }

    /// The flux `D ∇u` of cube `cell` for the gradient `gradient`.
    fn flux(&self, cell: usize, gradient: &Vector3<f64>) -> Vector3<f64> {
        flux_of(&self.conduction, cell, gradient)
    }

    fn solve_with(
        lattice: &Lattice,
        origin: &[usize],
        insertion: &[usize],
        min_fill: f64,
        conduction: Option<(Vec<Vector3<f64>>, f64)>,
        condition: OriginCondition,
    ) -> Result<Self, FibreFieldError> {
        let count = lattice.nodes().len();
        if origin.is_empty() {
            return Err(FibreFieldError::NoOrigin);
        }
        if insertion.is_empty() {
            return Err(FibreFieldError::NoInsertion);
        }
        if !(min_fill > 0.0 && min_fill <= 1.0) {
            return Err(FibreFieldError::InvalidMinFill);
        }
        // Only the first coordinate of each node carries the potential; the
        // other two are held so the tissue's block solvers can be used.
        let mut held: Vec<Held> = vec![[false, true, true]; count];
        let mut potential = vec![0.0; count];
        let given_inflow = condition == OriginCondition::Inflow;
        for (nodes, value) in [(insertion, 1.0), (origin, 0.0)] {
            for &node in nodes {
                if node >= count {
                    return Err(FibreFieldError::UnknownNode { node, count });
                }
                if held[node][0] && potential[node] != value {
                    return Err(FibreFieldError::InBothAttachments { node });
                }
                if !given_inflow || value == 1.0 {
                    held[node][0] = true;
                    potential[node] = value;
                }
            }
        }

        let h = lattice.spacing();
        let connectivity: Vec<[usize; 8]> = lattice.cells().iter().map(|cell| cell.nodes).collect();
        let mut matrix = BlockMatrix::for_elements(count, &connectivity);
        let isotropic = unit_laplacian();
        for (index, cell) in lattice.cells().iter().enumerate() {
            let weight = cell.fill.max(min_fill) * h;
            let unit = match &conduction {
                Some((along, ratio)) => unit_conduction(&along[index], *ratio),
                None => isotropic,
            };
            for (a, &row) in cell.nodes.iter().enumerate() {
                for (b, &column) in cell.nodes.iter().enumerate() {
                    matrix.add(row, column, &(Matrix3::identity() * (weight * unit[a][b])));
                }
            }
        }
        // With u = (attachment values) + d, the free part of d solves
        // K d = −K (attachment values).
        let fixed: Vec<Vector3<f64>> = potential
            .iter()
            .map(|&value| Vector3::new(value, 0.0, 0.0))
            .collect();
        let mut rhs: Vec<Vector3<f64>> = matrix.multiply(&fixed).iter().map(|r| -r).collect();
        // The flux runs into the body at the origin, so a unit of inflow is
        // a load of −1 on the potential, shared equally by the nodes. It is
        // in units of the lattice spacing, to keep the balance's scale.
        let mut inflow = vec![0.0; count];
        if given_inflow {
            for &node in origin {
                inflow[node] = h / origin.len() as f64;
                rhs[node].x -= inflow[node];
            }
        }
        let correction = match direct_step(&matrix, &rhs, &held) {
            Some(correction) => correction,
            None => {
                conjugate_gradient(
                    &matrix,
                    &rhs,
                    &held,
                    ITERATIVE_TOLERANCE,
                    50 * count.max(20),
                )
                .0
            }
        };
        for (value, d) in potential.iter_mut().zip(&correction) {
            *value += d.x;
        }
        // The equations of the free nodes must balance.
        let solved: Vec<Vector3<f64>> = potential
            .iter()
            .map(|&value| Vector3::new(value, 0.0, 0.0))
            .collect();
        let residual = matrix
            .multiply(&solved)
            .iter()
            .zip(&held)
            .zip(&inflow)
            .filter(|((_, flags), _)| !flags[0])
            .map(|((r, _), given)| (r.x + given).abs())
            .fold(0.0, f64::max);
        if residual.is_nan() || residual > BALANCE_TOLERANCE * h {
            return Err(FibreFieldError::NotSolved { residual });
        }
        // With an inflow, the potential from its least value, 0, to 1.
        let inflow = given_inflow.then(|| {
            let least = potential.iter().copied().fold(f64::INFINITY, f64::min);
            for value in &mut potential {
                *value = 1.0 - (1.0 - *value) / (1.0 - least);
            }
            h / (1.0 - least)
        });

        let centre = trilinear_gradients(&Vector3::repeat(0.5));
        let mut gradients = Vec::with_capacity(lattice.cells().len());
        let mut found: Vec<Option<Vector3<f64>>> = Vec::with_capacity(lattice.cells().len());
        for (index, cell) in lattice.cells().iter().enumerate() {
            let mut gradient = Vector3::zeros();
            for (node, shape) in cell.nodes.iter().zip(&centre) {
                gradient += shape * (potential[*node] / h);
            }
            found.push(if gradient.norm() * h > FLAT_CUBE {
                flux_of(&conduction, index, &gradient).try_normalize(0.0)
            } else {
                None
            });
            gradients.push(gradient);
        }
        // Cubes without a direction take the mean of their neighbours'.
        loop {
            let missing: Vec<usize> = (0..found.len()).filter(|&c| found[c].is_none()).collect();
            let Some(&first) = missing.first() else {
                break;
            };
            let mut filled = Vec::new();
            for &index in &missing {
                let grid = lattice.cells()[index].index;
                let mut sum = Vector3::zeros();
                for axis in 0..3 {
                    for step in [-1_isize, 1] {
                        let mut neighbour = grid;
                        let Some(moved) = grid[axis].checked_add_signed(step) else {
                            continue;
                        };
                        neighbour[axis] = moved;
                        if let Some(direction) =
                            lattice.cell_at(neighbour).and_then(|cell| found[cell])
                        {
                            sum += direction;
                        }
                    }
                }
                if let Some(direction) = sum.try_normalize(0.0) {
                    filled.push((index, direction));
                }
            }
            if filled.is_empty() {
                return Err(FibreFieldError::NoDirection { cell: first });
            }
            for (index, direction) in filled {
                found[index] = Some(direction);
            }
        }
        let own: Vec<Vector3<f64>> = found.into_iter().flatten().collect();
        // Cut cubes take the fill-weighted mean of the cubes around them.
        let directions = lattice
            .cells()
            .iter()
            .enumerate()
            .map(|(index, cell)| {
                if cell.fill >= 1.0 - FULL_CUBE {
                    return own[index];
                }
                let mut sum = Vector3::zeros();
                for offset in 0..27_usize {
                    let step = [offset % 3, (offset / 3) % 3, offset / 9];
                    let mut neighbour = [0; 3];
                    let mut inside = true;
                    for axis in 0..3 {
                        match (cell.index[axis] + step[axis]).checked_sub(1) {
                            Some(position) => neighbour[axis] = position,
                            None => inside = false,
                        }
                    }
                    if !inside {
                        continue;
                    }
                    if let Some(other) = lattice.cell_at(neighbour) {
                        sum += own[other] * lattice.cells()[other].fill;
                    }
                }
                sum.try_normalize(0.0).unwrap_or(own[index])
            })
            .collect();
        Ok(Self {
            potential,
            gradients,
            directions,
            conduction,
            inflow,
        })
    }

    /// The potential at each node: 0 at the origin, 1 at the insertion.
    pub fn potential(&self) -> &[f64] {
        &self.potential
    }

    /// Gradient of the potential at the centre of each cube, per metre.
    pub fn gradients(&self) -> &[Vector3<f64>] {
        &self.gradients
    }

    /// Unit fibre direction of each cube, pointing from origin to insertion.
    pub fn directions(&self) -> &[Vector3<f64>] {
        &self.directions
    }

    /// The potential at the centre of cube `cell` of the lattice the field
    /// was solved on. Asking for a cube that lattice does not have is a
    /// programming error and panics.
    pub fn potential_at_centre(&self, lattice: &Lattice, cell: usize) -> f64 {
        lattice.cells()[cell]
            .nodes
            .iter()
            .map(|&node| self.potential[node])
            .sum::<f64>()
            / 8.0
    }

    /// The potential at `point` and its gradient there (per metre), from
    /// the trilinear interpolation in the cube that holds it; `None` outside
    /// the lattice.
    fn value_and_slope(
        &self,
        lattice: &Lattice,
        point: &Vector3<f64>,
    ) -> Option<(f64, Vector3<f64>)> {
        let place = lattice.embed(point)?;
        let cell = place.cell;
        let nodes = &lattice.cells()[place.cell].nodes;
        let weights = place.weights();
        let shapes = trilinear_gradients(&place.local);
        let h = lattice.spacing();
        let mut value = 0.0;
        let mut slope = Vector3::zeros();
        for corner in 0..8 {
            let u = self.potential[nodes[corner]];
            value += weights[corner] * u;
            slope += shapes[corner] * (u / h);
        }
        // The direction followed is the flux's, at the gradient's length.
        if self.conduction.is_some() {
            if let Some(unit) = self.flux(cell, &slope).try_normalize(0.0) {
                slope = unit * slope.norm();
            }
        }
        Some((value, slope))
    }

    /// Each cube's share of the cross-section of the station that holds its
    /// centre: the gradient's component along the flux times the tissue the
    /// cube holds (the measure of [`Self::stations`], taken at the cube's
    /// centre), over the sum of those of the station's cubes, divided by
    /// the number of stations that hold any. The shares sum to one. Where
    /// every station carries the same force, as the belly law makes it
    /// ([`super::belly`]), a cube's share is the part of that force its
    /// fibres carry, averaged over the stations.
    pub fn crossing_shares(&self, lattice: &Lattice, stations: &Stations) -> Vec<f64> {
        let h = lattice.spacing();
        let cube = h.powi(3);
        let weights: Vec<(usize, f64)> = (0..lattice.cells().len())
            .map(|cell| {
                let gradient = self.gradients[cell];
                let normal = match self.conduction {
                    Some(_) => self
                        .flux(cell, &gradient)
                        .try_normalize(0.0)
                        .map_or(0.0, |unit| gradient.dot(&unit)),
                    None => gradient.norm(),
                };
                let station = stations.station_of(self.potential_at_centre(lattice, cell));
                (station, lattice.cells()[cell].fill * cube * normal.max(0.0))
            })
            .collect();
        let mut sums = vec![0.0; stations.count()];
        for &(station, weight) in &weights {
            sums[station] += weight;
        }
        let held = sums.iter().filter(|&&sum| sum > 0.0).count().max(1) as f64;
        weights
            .iter()
            .map(|&(station, weight)| {
                if sums[station] > 0.0 {
                    weight / sums[station] / held
                } else {
                    0.0
                }
            })
            .collect()
    }

    /// For each cube, the cross-section that carries the whole muscle at the
    /// cube's own density of fibres: `Φ / |q|`, with `q = D ∇u` the flux at
    /// the cube's centre and `Φ` the flow from the origin to the insertion.
    ///
    /// A bundle of field lines carries one flow along its whole length, for
    /// the flux has no sources (`∇·q = 0`). A stress `F |q| / Φ` along the
    /// fibres therefore gives each bundle one force along its whole length,
    /// and every surface `u = constant` the force `F`. The mean cross-section
    /// of a slab ([`Stations::area`]) gives the second and not the first: a
    /// bundle that narrows or widens more than the slab does gets a force
    /// that changes along it, which only shear between bundles can balance.
    ///
    /// `Φ` is the inflow where the field was given one, and otherwise the
    /// field's own energy, `∫ ∇u · q dV`, since `u` rises by 1.
    /// A cut cube, whose gradient the corners outside the body set, takes
    /// the mean of `|q|` over the 27 cubes around it that have a gradient,
    /// weighted by their fill, as its direction does. A cube with no
    /// gradient, all of it in an attachment, has an infinite cross-section.
    pub fn bundle_areas(&self, lattice: &Lattice) -> Vec<f64> {
        let h = lattice.spacing();
        let isotropic = unit_laplacian();
        let mut flow = 0.0;
        let own: Vec<f64> = lattice
            .cells()
            .iter()
            .enumerate()
            .map(|(index, cell)| {
                let unit = match &self.conduction {
                    Some((along, ratio)) => unit_conduction(&along[index], *ratio),
                    None => isotropic,
                };
                let values = cell.nodes.map(|node| self.potential[node]);
                for (row, a) in unit.iter().zip(&values) {
                    for (coupling, b) in row.iter().zip(&values) {
                        flow += cell.fill * h * a * coupling * b;
                    }
                }
                let gradient = self.gradients[index];
                if gradient.norm() * h > FLAT_CUBE {
                    self.flux(index, &gradient).norm()
                } else {
                    0.0
                }
            })
            .collect();
        let flow = self.inflow.unwrap_or(flow);
        lattice
            .cells()
            .iter()
            .enumerate()
            .map(|(index, cell)| {
                if own[index] <= 0.0 {
                    return f64::INFINITY;
                }
                if cell.fill >= 1.0 - FULL_CUBE {
                    return flow / own[index];
                }
                let (mut sum, mut weight) = (0.0, 0.0);
                for offset in 0..27_usize {
                    let step = [offset % 3, (offset / 3) % 3, offset / 9];
                    let around: Option<Vec<usize>> = (0..3)
                        .map(|axis| (cell.index[axis] + step[axis]).checked_sub(1))
                        .collect();
                    let Some(other) = around
                        .and_then(|around| <[usize; 3]>::try_from(around).ok())
                        .and_then(|around| lattice.cell_at(around))
                    else {
                        continue;
                    };
                    if own[other] > 0.0 {
                        sum += own[other] * lattice.cells()[other].fill;
                        weight += lattice.cells()[other].fill;
                    }
                }
                if sum > 0.0 {
                    flow * weight / sum
                } else {
                    flow / own[index]
                }
            })
            .collect()
    }

    /// Carries an amount from each cube (`amounts`, one for each cube of
    /// `lattice`) along the field's flux to the nodes where the potential is
    /// 1 (the insertion's set), and returns what reaches each node, with
    /// what found no way on. A cube's amount is shared equally among those of
    /// its corners from which the insertion's set can be reached. Each node,
    /// taken in order of rising potential, passes what it holds to the
    /// nodes it shares a cube with whose potential is higher and from which
    /// the insertion's set can be reached, in proportion to the flux the
    /// solved field sends to each: the coupling of the two in the
    /// discretised equation (each cube weighted by its filled fraction, no
    /// less than `min_fill`, as the field was solved) times the rise of the
    /// potential between them; where every such coupling is negative (with
    /// conduction along a direction the discretised equation need not keep
    /// its off-diagonal terms of one sign), in proportion to the rise alone.
    /// A node at 1 keeps what reaches it. This is the field's flux followed
    /// node to node, as surface water is routed over a grid of heights; the
    /// corners outside the body of a cut cube can be higher than all their
    /// neighbours (the potential overshoots there) and would hold what
    /// reached them, so they are passed by. With the field of
    /// [`super::internal_tendon`], where the fibres through each cube end.
    pub fn carried_to_ends(
        &self,
        lattice: &Lattice,
        min_fill: f64,
        amounts: &[f64],
    ) -> CarriedToEnds {
        let count = lattice.nodes().len();
        let h = lattice.spacing();
        let isotropic = unit_laplacian();
        let mut links: Vec<Vec<(usize, f64)>> = vec![Vec::new(); count];
        for (index, cell) in lattice.cells().iter().enumerate() {
            let weight = cell.fill.max(min_fill) * h;
            let unit = match &self.conduction {
                Some((along, ratio)) => unit_conduction(&along[index], *ratio),
                None => isotropic,
            };
            for (a, &from) in cell.nodes.iter().enumerate() {
                for (b, &to) in cell.nodes.iter().enumerate() {
                    if a != b {
                        links[from].push((to, -weight * unit[a][b]));
                    }
                }
            }
        }
        for list in &mut links {
            list.sort_by_key(|&(to, _)| to);
            let mut merged: Vec<(usize, f64)> = Vec::with_capacity(list.len());
            for &(to, coupling) in list.iter() {
                match merged.last_mut() {
                    Some(last) if last.0 == to => last.1 += coupling,
                    _ => merged.push((to, coupling)),
                }
            }
            *list = merged;
        }
        let potential = &self.potential;
        let mut order: Vec<usize> = (0..count).collect();
        order.sort_by(|&a, &b| potential[a].total_cmp(&potential[b]).then(a.cmp(&b)));
        // From which nodes the insertion's set can be reached by rising.
        let mut reaches = vec![false; count];
        for &node in order.iter().rev() {
            let u = potential[node];
            reaches[node] = u >= 1.0
                || links[node]
                    .iter()
                    .any(|&(to, _)| potential[to] > u && reaches[to]);
        }
        let mut held = vec![0.0; count];
        let mut lost = 0.0;
        for (cell, &amount) in lattice.cells().iter().zip(amounts) {
            let open = cell.nodes.iter().filter(|&&node| reaches[node]).count();
            if open == 0 {
                lost += amount;
                continue;
            }
            for &node in cell.nodes.iter().filter(|&&node| reaches[node]) {
                held[node] += amount / open as f64;
            }
        }
        let mut arrived = vec![0.0; count];
        for &node in &order {
            let here = held[node];
            if here == 0.0 {
                continue;
            }
            let u = potential[node];
            if u >= 1.0 {
                arrived[node] += here;
                continue;
            }
            let onward = || {
                links[node]
                    .iter()
                    .filter(|&&(to, _)| potential[to] > u && reaches[to])
            };
            let mut flows: Vec<(usize, f64)> = onward()
                .map(|&(to, coupling)| (to, coupling * (potential[to] - u)))
                .filter(|&(_, flow)| flow > 0.0)
                .collect();
            if flows.is_empty() {
                flows = onward().map(|&(to, _)| (to, potential[to] - u)).collect();
            }
            let total: f64 = flows.iter().map(|&(_, flow)| flow).sum();
            if total > 0.0 {
                for (to, flow) in flows {
                    held[to] += here * flow / total;
                }
            } else {
                lost += here;
            }
        }
        CarriedToEnds { arrived, lost }
    }

    /// For each cube, the length of the field line through its centre
    /// between the potentials `from` and `to` (`from < to`), in metres:
    /// the length of the fibre path that passes there, counted over the part
    /// of the body those two values bound (the belly, given the potentials
    /// at which [`super::regions::Regions`] puts its ends).
    ///
    /// The line is followed both ways from the cube's centre along the
    /// gradient of the interpolated potential (the field the fibre
    /// directions are taken from), by the midpoint rule in steps of a
    /// quarter of the lattice spacing, until the potential reaches `from`
    /// and `to`; the last step is cut where it crosses the value. Where the
    /// line leaves the lattice, stops gaining potential, or takes more steps
    /// than any line through the lattice could need, the rest of it is taken
    /// as long as the stations make that range of the potential
    /// ([`Stations::length_between`]). A cube with no gradient (all its
    /// corners in one attachment) gets the stations' length between `from`
    /// and `to`.
    pub fn line_lengths(
        &self,
        lattice: &Lattice,
        stations: &Stations,
        from: f64,
        to: f64,
    ) -> Vec<f64> {
        let h = lattice.spacing();
        let step = 0.25 * h;
        let [nx, ny, nz] = lattice.cells_per_axis();
        let diagonal = h * ((nx * nx + ny * ny + nz * nz) as f64).sqrt();
        let limit = (4.0 * diagonal / step) as usize + 8;
        let unit = |slope: Vector3<f64>| slope.try_normalize(1e-12 / h);
        // Length from the start to where the potential reaches `goal`,
        // following the gradient up (`sense` 1) or down (−1).
        let follow = |start: Vector3<f64>, value: f64, goal: f64, sense: f64| {
            let reached = |u: f64| (u - goal) * sense >= 0.0;
            if reached(value) {
                return 0.0;
            }
            let (mut at, mut u, mut length) = (start, value, 0.0);
            for _ in 0..limit {
                let Some(next) = self
                    .value_and_slope(lattice, &at)
                    .and_then(|(_, slope)| unit(slope))
                    .map(|direction| at + direction * (0.5 * sense * step))
                    .and_then(|middle| self.value_and_slope(lattice, &middle))
                    .and_then(|(_, slope)| unit(slope))
                    .map(|direction| at + direction * (sense * step))
                else {
                    break;
                };
                let Some((next_u, _)) = self.value_and_slope(lattice, &next) else {
                    break;
                };
                if (next_u - u) * sense <= 0.0 {
                    break;
                }
                if reached(next_u) {
                    return length + step * (goal - u) / (next_u - u);
                }
                (at, u, length) = (next, next_u, length + step);
            }
            // A line followed back to where the inflow enters ends there.
            if self.inflow.is_some() && sense < 0.0 {
                return length;
            }
            length + stations.length_between(u.min(goal), u.max(goal))
        };
        (0..lattice.cells().len())
            .map(|cell| {
                if self.gradients[cell].norm() * h <= FLAT_CUBE {
                    return stations.length_between(from, to);
                }
                let centre = lattice.cell_corner(cell) + Vector3::repeat(0.5 * h);
                let value = self.potential_at_centre(lattice, cell);
                // Up to the far end, less any part beyond the near end when
                // the centre itself lies outside the range.
                if value < from {
                    follow(centre, value, to, 1.0) - follow(centre, value, from, 1.0)
                } else if value > to {
                    follow(centre, value, from, -1.0) - follow(centre, value, to, -1.0)
                } else {
                    follow(centre, value, to, 1.0) + follow(centre, value, from, -1.0)
                }
            })
            .collect()
    }

    /// For each cube, the straight line between the two ends of the field
    /// line through its centre: from where the line leaves the origin's set
    /// (or the inflow) to where it meets the insertion's, in metres. The
    /// line is followed as in [`Self::line_lengths`], each way as far as it
    /// gains potential inside the body. `None` where the field has no
    /// gradient or the line has no extent.
    ///
    /// A field line bows where the body widens or its ends face away from
    /// each other; the fascicles of a relaxed muscle are nearly straight.
    /// The direction of this vector gives a cube the straight fibre between
    /// the same two ends.
    pub fn chords(&self, lattice: &Lattice) -> Vec<Option<Vector3<f64>>> {
        let h = lattice.spacing();
        let step = 0.25 * h;
        let [nx, ny, nz] = lattice.cells_per_axis();
        let diagonal = h * ((nx * nx + ny * ny + nz * nz) as f64).sqrt();
        let limit = (4.0 * diagonal / step) as usize + 8;
        let along = |at: &Vector3<f64>| {
            self.value_and_slope(lattice, at)
                .and_then(|(_, slope)| slope.try_normalize(1e-12 / h))
        };
        let end = |start: Vector3<f64>, value: f64, sense: f64| {
            let (mut at, mut u) = (start, value);
            for _ in 0..limit {
                let Some(next) = along(&at)
                    .and_then(|direction| along(&(at + direction * (0.5 * sense * step))))
                    .map(|direction| at + direction * (sense * step))
                else {
                    break;
                };
                match self.value_and_slope(lattice, &next) {
                    Some((next_u, _)) if (next_u - u) * sense > 0.0 => (at, u) = (next, next_u),
                    _ => break,
                }
            }
            at
        };
        (0..lattice.cells().len())
            .map(|cell| {
                if self.gradients[cell].norm() * h <= FLAT_CUBE {
                    return None;
                }
                let centre = lattice.cell_corner(cell) + Vector3::repeat(0.5 * h);
                let value = self.potential_at_centre(lattice, cell);
                let chord = end(centre, value, 1.0) - end(centre, value, -1.0);
                (chord.norm() > step).then_some(chord)
            })
            .collect()
    }

    /// Sorts the body into `count` slabs of equal steps of the potential,
    /// from the origin to the insertion; see the module description.
    /// `lattice` must be the one the field was solved on.
    pub fn stations(&self, lattice: &Lattice, count: usize) -> Result<Stations, FibreFieldError> {
        if count == 0 {
            return Err(FibreFieldError::NoStations);
        }
        let h = lattice.spacing();
        let edge = h / SLAB_SUBDIVISIONS as f64;
        let step = 1.0 / count as f64;
        let mut volume = vec![0.0; count];
        let mut flux = vec![0.0; count];
        let mut moment = vec![Vector3::zeros(); count];
        for (index, cell) in lattice.cells().iter().enumerate() {
            let corner = lattice.cell_corner(index);
            let values = cell.nodes.map(|node| self.potential[node]);
            for sub in 0..SLAB_SUBDIVISIONS.pow(3) {
                let local = Vector3::new(
                    ((sub % SLAB_SUBDIVISIONS) as f64 + 0.5) / SLAB_SUBDIVISIONS as f64,
                    (((sub / SLAB_SUBDIVISIONS) % SLAB_SUBDIVISIONS) as f64 + 0.5)
                        / SLAB_SUBDIVISIONS as f64,
                    ((sub / (SLAB_SUBDIVISIONS * SLAB_SUBDIVISIONS)) as f64 + 0.5)
                        / SLAB_SUBDIVISIONS as f64,
                );
                let weights = trilinear_weights(&local);
                let shapes = trilinear_gradients(&local);
                let mut centre_value = 0.0;
                let mut gradient = Vector3::zeros();
                for corner_index in 0..8 {
                    centre_value += weights[corner_index] * values[corner_index];
                    gradient += shapes[corner_index] * (values[corner_index] / h);
                }
                // The gradient's component along the fibres (the flux).
                let normal = match self.conduction {
                    Some(_) => self
                        .flux(index, &gradient)
                        .try_normalize(0.0)
                        .map_or(0.0, |unit| gradient.dot(&unit)),
                    None => gradient.norm(),
                };
                // Across the small cube the potential is centre value +
                // gradient · offset, the offset running over ± edge/2.
                let across = gradient * edge;
                let reach = 0.5 * (across.x.abs() + across.y.abs() + across.z.abs());
                let below = |value: f64| cube_fraction(&across, value - centre_value);
                let slab_of =
                    |value: f64| ((value / step).floor().max(0.0) as usize).min(count - 1);
                let amount = cell.fill * edge.powi(3);
                let position = corner + local * h;
                for slab in slab_of(centre_value - reach)..=slab_of(centre_value + reach) {
                    // The end slabs take whatever lies beyond 0 and 1.
                    let low = if slab == 0 {
                        0.0
                    } else {
                        below(slab as f64 * step)
                    };
                    let high = if slab == count - 1 {
                        1.0
                    } else {
                        below((slab + 1) as f64 * step)
                    };
                    let part = amount * (high - low);
                    volume[slab] += part;
                    flux[slab] += part * normal;
                    moment[slab] += position * part;
                }
            }
        }
        let area: Vec<f64> = flux.iter().map(|f| f / step).collect();
        let thickness = volume
            .iter()
            .zip(&area)
            .map(|(v, a)| if *a > 0.0 { v / a } else { 0.0 })
            .collect();
        let centroid = moment
            .iter()
            .zip(&volume)
            .map(|(m, v)| if *v > 0.0 { m / *v } else { Vector3::zeros() })
            .collect();
        Ok(Stations {
            volume,
            area,
            thickness,
            centroid,
        })
    }
}

/// The flux `D ∇u` of cube `cell` under `conduction`: the gradient itself
/// without one.
fn flux_of(
    conduction: &Option<(Vec<Vector3<f64>>, f64)>,
    cell: usize,
    gradient: &Vector3<f64>,
) -> Vector3<f64> {
    match conduction {
        Some((along, ratio)) => {
            let a = along[cell];
            gradient + a * ((ratio - 1.0) * a.dot(gradient))
        }
        None => *gradient,
    }
}

/// The body sorted into slabs of equal steps of the potential, in order
/// from the origin (potential 0) to the insertion (potential 1).
#[derive(Clone, Debug, PartialEq)]
pub struct Stations {
    /// Volume of the body in each slab, in cubic metres.
    pub volume: Vec<f64>,
    /// Mean area of the cross-sections `u = constant` in each slab, in
    /// square metres.
    pub area: Vec<f64>,
    /// Volume over area: the mean distance between the slab's two faces,
    /// which is the slab's length along the muscle, in metres.
    pub thickness: Vec<f64>,
    /// Centre of volume of each slab (the origin for an empty slab).
    pub centroid: Vec<Vector3<f64>>,
}

impl Stations {
    pub fn count(&self) -> usize {
        self.area.len()
    }

    /// The slab that holds potential `value`.
    pub fn station_of(&self, value: f64) -> usize {
        let count = self.count();
        ((value * count as f64).floor().max(0.0) as usize).min(count.saturating_sub(1))
    }

    /// Length of the muscle from origin to insertion along its fibres: the
    /// sum of the slabs' thicknesses, in metres.
    pub fn length(&self) -> f64 {
        self.thickness.iter().sum()
    }

    /// Length along the fibres between the potentials `low` and `high`
    /// (`low ≤ high`, both in 0 to 1), in metres: the slabs' thicknesses,
    /// a slab cut by either value counting in proportion to the part of its
    /// range of the potential that lies between them.
    pub fn length_between(&self, low: f64, high: f64) -> f64 {
        let count = self.count() as f64;
        self.thickness
            .iter()
            .enumerate()
            .map(|(slab, thickness)| {
                let (start, end) = (slab as f64 / count, (slab + 1) as f64 / count);
                let overlap = (end.min(high) - start.max(low)).max(0.0);
                thickness * overlap * count
            })
            .sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cube_laplacian_is_symmetric_and_blind_to_a_constant() {
        let unit = unit_laplacian();
        // A potential equal to x has gradient energy ∫|∇u|² = 1 on the unit cube.
        let mut energy = 0.0;
        for (a, row) in unit.iter().enumerate() {
            assert!(row.iter().sum::<f64>().abs() < 1e-15);
            for (b, entry) in row.iter().enumerate() {
                assert!((entry - unit[b][a]).abs() < 1e-15);
                energy += f64::from((a & 1) as u8) * entry * f64::from((b & 1) as u8);
            }
        }
        assert!((energy - 1.0).abs() < 1e-15);
    }
}
