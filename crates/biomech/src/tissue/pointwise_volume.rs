//! A body of bricks whose volume-changing energy is charged at every Gauss
//! point instead of once per brick.
//!
//! This is the plain eight-node brick. Its energy per unit reference volume,
//!
//! ```text
//! W = (μ/2)(J^(-2/3) tr(FᵀF) − 3) + (κ/2)(ln J)²
//! ```
//!
//! is sampled at the 2×2×2 Gauss points, volume term included. When the bulk
//! modulus `κ` is much larger than the shear modulus `μ`, every Gauss point
//! must keep its own volume, the eight corners of a brick cannot satisfy that
//! many conditions and still bend, and the body responds far too stiffly:
//! it "locks" (Bower, *Applied Mechanics of Solids*, section 8.6.2).
//!
//! The simulator does not use this element. It is kept so that the effect of
//! the mean volume ratio in [`super::element`] can be measured on the same
//! mesh, with the same material and the same loads.

use nalgebra::{Matrix3, SMatrix, SVector, Vector3};

use super::sparse::{conjugate_gradient, BlockMatrix, Held};

/// Local coordinates `(±1, ±1, ±1)` of corner `n`: bit 0 of `n` for x, bit 1
/// for y, bit 2 for z.
const CORNER_SIGNS: [[f64; 3]; 8] = [
    [-1.0, -1.0, -1.0],
    [1.0, -1.0, -1.0],
    [-1.0, 1.0, -1.0],
    [1.0, 1.0, -1.0],
    [-1.0, -1.0, 1.0],
    [1.0, -1.0, 1.0],
    [-1.0, 1.0, 1.0],
    [1.0, 1.0, 1.0],
];

#[derive(Debug, thiserror::Error, PartialEq)]
pub enum PointwiseError {
    #[error("brick {brick} refers to node {node}, but there are {count} nodes")]
    UnknownNode {
        brick: usize,
        node: usize,
        count: usize,
    },
    #[error("brick {brick}: the reference shape is degenerate or inside-out")]
    DegenerateReference { brick: usize },
    #[error("moduli must be finite and positive")]
    InvalidModulus,
    #[error("expected {expected} values but received {found}")]
    WrongLength { expected: usize, found: usize },
    #[error("brick {brick} is turned inside out: volume ratio {ratio} at a Gauss point")]
    Inverted { brick: usize, ratio: f64 },
}

/// Shape-function gradients and reference volume at one Gauss point.
#[derive(Clone, Debug)]
struct Sample {
    gradients: [Vector3<f64>; 8],
    weight: f64,
}

/// A passive body of bricks with the volume term sampled point by point.
pub struct PointwiseSolid {
    reference: Vec<Vector3<f64>>,
    bricks: Vec<[usize; 8]>,
    samples: Vec<[Sample; 8]>,
    shear_modulus: f64,
    bulk_modulus: f64,
}

/// Energy, nodal gradient and volume of a [`PointwiseSolid`] in one shape.
#[derive(Clone, Debug)]
pub struct PointwiseState {
    /// Stored energy, in joules.
    pub energy: f64,
    /// Derivative of the energy with respect to each node position, in newtons.
    pub gradient: Vec<Vector3<f64>>,
    /// Current volume divided by reference volume for the whole body.
    pub total_volume_ratio: f64,
}

/// Settings for [`PointwiseSolid::equilibrium`].
#[derive(Clone, Copy, Debug)]
pub struct PointwiseOptions {
    /// The search stops when no free coordinate has an unbalanced force above this, in newtons.
    pub force_tolerance: f64,
    pub max_iterations: usize,
    /// Relative residual at which each conjugate-gradient solve stops.
    pub linear_tolerance: f64,
    pub max_linear_iterations: usize,
}

/// Outcome of [`PointwiseSolid::equilibrium`].
#[derive(Clone, Copy, Debug)]
pub struct PointwiseReport {
    pub converged: bool,
    pub iterations: usize,
    /// Largest unbalanced force on a free coordinate, in newtons.
    pub residual: f64,
    /// Stored energy at the final shape, in joules.
    pub energy: f64,
}

/// Energy density, first Piola–Kirchhoff stress and stiffness `∂P/∂F` at one
/// point, with `F` flattened row by row. `None` when `det F` is not positive.
fn point_response(
    f: &Matrix3<f64>,
    shear_modulus: f64,
    bulk_modulus: f64,
) -> Option<(f64, Matrix3<f64>, SMatrix<f64, 9, 9>, f64)> {
    let j = f.determinant();
    if j.is_nan() || j <= 0.0 {
        return None;
    }
    let h = f.try_inverse()?.transpose();
    let scale = j.powf(-2.0 / 3.0);
    let trace = f.norm_squared();
    let log_j = j.ln();
    let energy = 0.5 * shear_modulus * (scale * trace - 3.0) + 0.5 * bulk_modulus * log_j * log_j;
    let shear = shear_modulus * scale;
    let stress = (f - h * (trace / 3.0)) * shear + h * (bulk_modulus * log_j);
    let mut stiffness = SMatrix::<f64, 9, 9>::zeros();
    for i in 0..3 {
        for jj in 0..3 {
            for k in 0..3 {
                for l in 0..3 {
                    let identity = if i == k && jj == l { 1.0 } else { 0.0 };
                    let swapped = h[(i, l)] * h[(k, jj)];
                    let paired = h[(i, jj)] * h[(k, l)];
                    stiffness[(3 * i + jj, 3 * k + l)] = shear
                        * (identity
                            - 2.0 / 3.0 * (f[(i, jj)] * h[(k, l)] + f[(k, l)] * h[(i, jj)])
                            + 2.0 / 9.0 * trace * paired
                            + trace / 3.0 * swapped)
                        + bulk_modulus * (paired - log_j * swapped);
                }
            }
        }
    }
    Some((energy, stress, stiffness, j))
}

impl PointwiseSolid {
    /// A body with the given reference node positions and bricks. Each brick
    /// lists its corner nodes by the bits of the corner number (x, then y,
    /// then z), as [`super::solid::Element::nodes`] does.
    pub fn new(
        reference: Vec<Vector3<f64>>,
        bricks: Vec<[usize; 8]>,
        shear_modulus: f64,
        bulk_modulus: f64,
    ) -> Result<Self, PointwiseError> {
        let valid = |value: f64| value.is_finite() && value > 0.0;
        if !valid(shear_modulus) || !valid(bulk_modulus) {
            return Err(PointwiseError::InvalidModulus);
        }
        let gauss = 1.0 / 3.0_f64.sqrt();
        let mut samples = Vec::with_capacity(bricks.len());
        for (index, brick) in bricks.iter().enumerate() {
            let mut corners = [Vector3::zeros(); 8];
            for (corner, &node) in corners.iter_mut().zip(brick) {
                *corner = *reference.get(node).ok_or(PointwiseError::UnknownNode {
                    brick: index,
                    node,
                    count: reference.len(),
                })?;
            }
            let mut brick_samples = Vec::with_capacity(8);
            for point in &CORNER_SIGNS {
                let xi = [point[0] * gauss, point[1] * gauss, point[2] * gauss];
                let mut local = [Vector3::zeros(); 8];
                let mut jacobian = Matrix3::zeros();
                for (a, sign) in CORNER_SIGNS.iter().enumerate() {
                    let factor = [
                        1.0 + sign[0] * xi[0],
                        1.0 + sign[1] * xi[1],
                        1.0 + sign[2] * xi[2],
                    ];
                    local[a] = Vector3::new(
                        sign[0] * factor[1] * factor[2],
                        factor[0] * sign[1] * factor[2],
                        factor[0] * factor[1] * sign[2],
                    ) / 8.0;
                    jacobian += corners[a] * local[a].transpose();
                }
                let determinant = jacobian.determinant();
                let inverse = jacobian
                    .try_inverse()
                    .filter(|_| determinant.is_finite() && determinant > 0.0)
                    .ok_or(PointwiseError::DegenerateReference { brick: index })?;
                brick_samples.push(Sample {
                    gradients: local.map(|gradient| inverse.transpose() * gradient),
                    weight: determinant,
                });
            }
            let brick_samples: [Sample; 8] = brick_samples
                .try_into()
                .map_err(|_| PointwiseError::DegenerateReference { brick: index })?;
            samples.push(brick_samples);
        }
        Ok(Self {
            reference,
            bricks,
            samples,
            shear_modulus,
            bulk_modulus,
        })
    }

    pub fn node_count(&self) -> usize {
        self.reference.len()
    }

    /// Node positions in the reference (unstressed) shape.
    pub fn reference(&self) -> &[Vector3<f64>] {
        &self.reference
    }

    /// Reference volume of the body, in cubic metres.
    pub fn reference_volume(&self) -> f64 {
        self.samples
            .iter()
            .flat_map(|brick| brick.iter().map(|sample| sample.weight))
            .sum()
    }

    /// A zero matrix with the body's coupling pattern.
    pub fn stiffness_pattern(&self) -> BlockMatrix {
        BlockMatrix::for_elements(self.reference.len(), &self.bricks)
    }

    /// Evaluates the body in shape `x`. When `stiffness` is given it is
    /// overwritten with the second derivative of the energy.
    pub fn assemble(
        &self,
        x: &[Vector3<f64>],
        mut stiffness: Option<&mut BlockMatrix>,
    ) -> Result<PointwiseState, PointwiseError> {
        if x.len() != self.reference.len() {
            return Err(PointwiseError::WrongLength {
                expected: self.reference.len(),
                found: x.len(),
            });
        }
        if let Some(matrix) = stiffness.as_deref_mut() {
            matrix.clear();
        }
        let mut energy = 0.0;
        let mut gradient = vec![Vector3::zeros(); x.len()];
        let (mut current_volume, mut reference_volume) = (0.0, 0.0);
        for (index, (brick, samples)) in self.bricks.iter().zip(&self.samples).enumerate() {
            let corners = brick.map(|node| x[node]);
            let mut local_gradient = SVector::<f64, 24>::zeros();
            let mut local_hessian = SMatrix::<f64, 24, 24>::zeros();
            for sample in samples {
                let mut f = Matrix3::zeros();
                for (corner, grad) in corners.iter().zip(&sample.gradients) {
                    f += corner * grad.transpose();
                }
                let Some((density, stress, tangent, j)) =
                    point_response(&f, self.shear_modulus, self.bulk_modulus)
                else {
                    return Err(PointwiseError::Inverted {
                        brick: index,
                        ratio: f.determinant(),
                    });
                };
                energy += sample.weight * density;
                current_volume += sample.weight * j;
                reference_volume += sample.weight;
                for (a, grad_a) in sample.gradients.iter().enumerate() {
                    let force = stress * grad_a;
                    for i in 0..3 {
                        local_gradient[3 * a + i] += sample.weight * force[i];
                    }
                    if stiffness.is_none() {
                        continue;
                    }
                    for (b, grad_b) in sample.gradients.iter().enumerate() {
                        for i in 0..3 {
                            for k in 0..3 {
                                let mut value = 0.0;
                                for jj in 0..3 {
                                    for l in 0..3 {
                                        value += tangent[(3 * i + jj, 3 * k + l)]
                                            * grad_a[jj]
                                            * grad_b[l];
                                    }
                                }
                                local_hessian[(3 * a + i, 3 * b + k)] += sample.weight * value;
                            }
                        }
                    }
                }
            }
            for (a, &node) in brick.iter().enumerate() {
                gradient[node] += local_gradient.fixed_rows::<3>(3 * a);
            }
            if let Some(matrix) = stiffness.as_deref_mut() {
                for (a, &row) in brick.iter().enumerate() {
                    for (b, &column) in brick.iter().enumerate() {
                        let block: Matrix3<f64> =
                            local_hessian.fixed_view::<3, 3>(3 * a, 3 * b).into_owned();
                        matrix.add(row, column, &block);
                    }
                }
            }
        }
        Ok(PointwiseState {
            energy,
            gradient,
            total_volume_ratio: current_volume / reference_volume,
        })
    }

    /// Moves the free coordinates of `x` to the equilibrium shape by Newton's
    /// method with a backtracking line search, as [`super::solid::equilibrium`]
    /// does for the simulator's own element.
    ///
    /// Coordinates flagged in `held` keep the values they have in `x` on
    /// entry. `loads` are constant forces applied to the nodes, in newtons.
    pub fn equilibrium(
        &self,
        x: &mut [Vector3<f64>],
        held: &[Held],
        loads: &[Vector3<f64>],
        options: &PointwiseOptions,
    ) -> Result<PointwiseReport, PointwiseError> {
        let count = self.node_count();
        for length in [x.len(), held.len(), loads.len()] {
            if length != count {
                return Err(PointwiseError::WrongLength {
                    expected: count,
                    found: length,
                });
            }
        }
        let potential = |energy: f64, shape: &[Vector3<f64>]| -> f64 {
            energy
                - shape
                    .iter()
                    .zip(loads)
                    .map(|(p, load)| p.dot(load))
                    .sum::<f64>()
        };
        let mut stiffness = self.stiffness_pattern();
        let mut state = self.assemble(x, Some(&mut stiffness))?;
        for iteration in 0..=options.max_iterations {
            let mut largest: f64 = 0.0;
            let residual: Vec<Vector3<f64>> = state
                .gradient
                .iter()
                .zip(loads)
                .zip(held)
                .map(|((g, load), flags)| {
                    let mut r = g - load;
                    for axis in 0..3 {
                        if flags[axis] {
                            r[axis] = 0.0;
                        } else {
                            largest = largest.max(r[axis].abs());
                        }
                    }
                    r
                })
                .collect();
            let report = |converged: bool| PointwiseReport {
                converged,
                iterations: iteration,
                residual: largest,
                energy: state.energy,
            };
            if largest <= options.force_tolerance || iteration == options.max_iterations {
                return Ok(report(largest <= options.force_tolerance));
            }
            let downhill: Vec<Vector3<f64>> = residual.iter().map(|r| -r).collect();
            let mut step = direct_step(&stiffness, &downhill, held).unwrap_or_else(|| {
                conjugate_gradient(
                    &stiffness,
                    &downhill,
                    held,
                    options.linear_tolerance,
                    options.max_linear_iterations,
                )
                .0
            });
            let mut slope: f64 = residual.iter().zip(&step).map(|(r, d)| r.dot(d)).sum();
            if slope.is_nan() || slope >= 0.0 {
                // Not a descent direction: fall back to steepest descent.
                step = downhill;
                slope = -residual.iter().map(Vector3::norm_squared).sum::<f64>();
            }
            let start = potential(state.energy, x);
            let noise = 8.0 * f64::EPSILON * start.abs().max(state.energy.abs());
            let mut scale = 1.0;
            let mut accepted = None;
            for _ in 0..40 {
                let trial: Vec<Vector3<f64>> =
                    x.iter().zip(&step).map(|(p, d)| p + d * scale).collect();
                match self.assemble(&trial, None) {
                    Ok(candidate)
                        if potential(candidate.energy, &trial)
                            <= start + 1e-4 * scale * slope + noise =>
                    {
                        accepted = Some(trial);
                        break;
                    }
                    Ok(_) | Err(PointwiseError::Inverted { .. }) => scale *= 0.5,
                    Err(error) => return Err(error),
                }
            }
            let Some(next) = accepted else {
                return Ok(report(false));
            };
            x.copy_from_slice(&next);
            state = self.assemble(x, Some(&mut stiffness))?;
        }
        Ok(PointwiseReport {
            converged: false,
            iterations: options.max_iterations,
            residual: f64::NAN,
            energy: state.energy,
        })
    }
}

/// The step that solves `K d = b` by direct factorisation, when the build has
/// a direct solver and `K` is positive definite on the free coordinates.
#[cfg(not(target_arch = "wasm32"))]
fn direct_step(
    matrix: &BlockMatrix,
    rhs: &[Vector3<f64>],
    held: &[Held],
) -> Option<Vec<Vector3<f64>>> {
    super::direct::solve(matrix, rhs, held)
}

/// The browser build has no direct solver; conjugate gradients are used.
#[cfg(target_arch = "wasm32")]
fn direct_step(
    _matrix: &BlockMatrix,
    _rhs: &[Vector3<f64>],
    _held: &[Held],
) -> Option<Vec<Vector3<f64>>> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spatial::rotation_about;
    use crate::tissue::solid::{equilibrium, Material, NewtonOptions, Solid};

    const SHEAR: f64 = 1.0e4;

    /// The geometry of a block of the simulator's bricks, and the same block
    /// with the volume term sampled point by point.
    fn pair(size: Vector3<f64>, divisions: [usize; 3], bulk: f64) -> (Solid, PointwiseSolid) {
        let material = Material {
            shear_modulus: SHEAR,
            bulk_modulus: bulk,
            fibre_law: None,
        };
        let averaged = match Solid::block(Vector3::zeros(), size, divisions, material, Vector3::z())
        {
            Ok(solid) => solid,
            Err(error) => panic!("{error}"),
        };
        let pointwise = match PointwiseSolid::new(
            averaged.reference().to_vec(),
            averaged.elements().iter().map(|e| e.nodes).collect(),
            SHEAR,
            bulk,
        ) {
            Ok(solid) => solid,
            Err(error) => panic!("{error}"),
        };
        (averaged, pointwise)
    }

    fn state(solid: &PointwiseSolid, x: &[Vector3<f64>]) -> PointwiseState {
        match solid.assemble(x, None) {
            Ok(state) => state,
            Err(error) => panic!("{error}"),
        }
    }

    /// A deformed shape that differs from brick to brick.
    fn wavy(reference: &[Vector3<f64>]) -> Vec<Vector3<f64>> {
        let gradient = Matrix3::new(1.1, 0.06, -0.04, 0.02, 0.93, 0.08, -0.05, 0.03, 1.04);
        reference
            .iter()
            .enumerate()
            .map(|(n, p)| {
                let n = n as f64;
                gradient * p
                    + Vector3::new((1.7 * n).sin(), (2.3 * n).cos(), (0.9 * n).sin()) * 3e-4
            })
            .collect()
    }

    #[test]
    fn gradient_is_the_derivative_of_energy() {
        let (_, solid) = pair(Vector3::new(0.02, 0.01, 0.015), [2, 1, 1], 1.0e6);
        let x = wavy(solid.reference());
        let exact = state(&solid, &x).gradient;
        let scale = exact.iter().map(Vector3::norm).fold(0.0, f64::max);
        let step = 1e-8;
        for node in 0..x.len() {
            for axis in 0..3 {
                let (mut plus, mut minus) = (x.clone(), x.clone());
                plus[node][axis] += step;
                minus[node][axis] -= step;
                let numeric =
                    (state(&solid, &plus).energy - state(&solid, &minus).energy) / (2.0 * step);
                assert!(
                    (numeric - exact[node][axis]).abs() < 1e-5 * scale,
                    "node {node} axis {axis}: numeric {numeric}, exact {}",
                    exact[node][axis]
                );
            }
        }
    }

    #[test]
    fn stiffness_is_the_derivative_of_the_gradient() {
        let (_, solid) = pair(Vector3::new(0.02, 0.01, 0.015), [2, 1, 1], 1.0e6);
        let x = wavy(solid.reference());
        let mut stiffness = solid.stiffness_pattern();
        if let Err(error) = solid.assemble(&x, Some(&mut stiffness)) {
            panic!("{error}");
        }
        let step = 1e-8;
        for node in 0..x.len() {
            for axis in 0..3 {
                let mut direction = vec![Vector3::zeros(); x.len()];
                direction[node][axis] = 1.0;
                let column = stiffness.multiply(&direction);
                let (mut plus, mut minus) = (x.clone(), x.clone());
                plus[node][axis] += step;
                minus[node][axis] -= step;
                let (plus, minus) = (state(&solid, &plus), state(&solid, &minus));
                let scale = column.iter().map(Vector3::norm).fold(0.0, f64::max);
                for (row, exact) in column.iter().enumerate() {
                    let numeric = (plus.gradient[row] - minus.gradient[row]) / (2.0 * step);
                    assert!(
                        (numeric - exact).norm() < 1e-5 * scale,
                        "row {row}, column {node}/{axis}: numeric {numeric:?}, exact {exact:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn rigid_motion_stores_no_energy_and_needs_no_force() {
        let (_, solid) = pair(Vector3::new(0.02, 0.01, 0.015), [2, 1, 1], 1.0e7);
        let rotation = rotation_about(&Vector3::new(0.0, 0.6, 0.8), 0.9);
        let x: Vec<Vector3<f64>> = solid
            .reference()
            .iter()
            .map(|p| rotation * p + Vector3::new(0.3, -0.1, 0.2))
            .collect();
        let moved = state(&solid, &x);
        assert!(moved.energy.abs() < 1e-12);
        assert!(moved.gradient.iter().all(|g| g.norm() < 1e-9));
        assert!((moved.total_volume_ratio - 1.0).abs() < 1e-12);
    }

    #[test]
    fn a_uniform_deformation_stores_the_same_energy_as_the_averaged_brick() {
        // When every Gauss point has the same volume ratio, the mean is that
        // ratio and the two elements are the same.
        let (averaged, pointwise) = pair(Vector3::new(0.02, 0.01, 0.015), [2, 2, 1], 1.0e7);
        let gradient = Matrix3::new(1.15, 0.08, -0.03, 0.02, 0.9, 0.06, -0.04, 0.05, 1.07);
        let x: Vec<Vector3<f64>> = pointwise.reference().iter().map(|p| gradient * p).collect();
        let expected = match averaged.assemble(&x, &[], None) {
            Ok(state) => state,
            Err(error) => panic!("{error}"),
        };
        let found = state(&pointwise, &x);
        assert!((found.energy - expected.energy).abs() < 1e-10 * expected.energy);
        assert!((found.total_volume_ratio - gradient.determinant()).abs() < 1e-12);
        for (a, b) in found.gradient.iter().zip(&expected.gradient) {
            assert!((a - b).norm() < 1e-9 * (1.0 + b.norm()));
        }
    }

    #[test]
    fn inverted_shapes_and_bad_input_are_typed_errors() {
        let (_, solid) = pair(Vector3::new(0.02, 0.01, 0.015), [1, 1, 1], 1.0e6);
        let flipped: Vec<Vector3<f64>> = solid
            .reference()
            .iter()
            .map(|p| Vector3::new(-p.x, p.y, p.z))
            .collect();
        assert!(matches!(
            solid.assemble(&flipped, None),
            Err(PointwiseError::Inverted { brick: 0, .. })
        ));
        assert_eq!(
            solid.assemble(&flipped[..4], None).err(),
            Some(PointwiseError::WrongLength {
                expected: 8,
                found: 4
            })
        );
        assert_eq!(
            PointwiseSolid::new(
                solid.reference().to_vec(),
                vec![[0, 1, 2, 3, 4, 5, 6, 9]],
                1.0,
                1.0
            )
            .err(),
            Some(PointwiseError::UnknownNode {
                brick: 0,
                node: 9,
                count: 8
            })
        );
        assert_eq!(
            PointwiseSolid::new(Vec::new(), Vec::new(), 0.0, 1.0).err(),
            Some(PointwiseError::InvalidModulus)
        );
    }

    /// Tip deflection of a clamped bar under a sideways end load, for the
    /// simulator's brick and for the pointwise brick, each divided by the
    /// deflection `F L³ / (3 E I)` of beam theory with `E = 9κμ/(3κ + μ)`.
    fn bending_ratios(bulk: f64) -> (f64, f64) {
        let (width, length) = (0.01, 0.1);
        let divisions = [2, 2, 20];
        let (averaged, pointwise) = pair(Vector3::new(width, width, length), divisions, bulk);
        let count = averaged.node_count();
        let layer = |k: usize| -> Vec<usize> { (0..9).map(|n| n + 9 * k).collect() };
        let mut held = vec![[false; 3]; count];
        for node in layer(0) {
            held[node] = [true; 3];
        }
        let tip = layer(20);
        let force = 1.5e-4;
        let mut loads = vec![Vector3::zeros(); count];
        for &node in &tip {
            loads[node].x = force / tip.len() as f64;
        }
        let deflection = |x: &[Vector3<f64>]| -> f64 {
            tip.iter()
                .map(|&n| x[n].x - averaged.reference()[n].x)
                .sum::<f64>()
                / tip.len() as f64
        };
        let mut x = averaged.reference().to_vec();
        let options = NewtonOptions {
            force_tolerance: 1e-10,
            max_iterations: 60,
            linear_tolerance: 1e-10,
            max_linear_iterations: 20_000,
        };
        match equilibrium(&averaged, &mut x, &held, &loads, &[], &options) {
            Ok(report) => assert!(report.converged, "{report:?}"),
            Err(error) => panic!("{error}"),
        }
        let mut y = pointwise.reference().to_vec();
        let options = PointwiseOptions {
            force_tolerance: 1e-10,
            max_iterations: 60,
            linear_tolerance: 1e-10,
            max_linear_iterations: 20_000,
        };
        match pointwise.equilibrium(&mut y, &held, &loads, &options) {
            Ok(report) => assert!(report.converged, "{report:?}"),
            Err(error) => panic!("{error}"),
        }
        let young = 9.0 * bulk * SHEAR / (3.0 * bulk + SHEAR);
        let beam = force * length.powi(3) / (3.0 * young * width.powi(4) / 12.0);
        (deflection(&x) / beam, deflection(&y) / beam)
    }

    #[test]
    fn a_compressible_bar_bends_nearly_alike_with_either_brick() {
        // With the bulk modulus equal to the shear modulus nothing forces the
        // volume to stay. Both bricks come within about a tenth of beam
        // theory (measured: 0.984 averaged, 0.899 pointwise).
        let (averaged, pointwise) = bending_ratios(SHEAR);
        assert!((0.95..1.02).contains(&averaged), "averaged {averaged}");
        assert!((0.87..1.02).contains(&pointwise), "pointwise {pointwise}");
    }

    #[test]
    fn a_nearly_incompressible_bar_locks_without_the_mean_volume_ratio() {
        // With the bulk modulus a thousand times the shear modulus the
        // pointwise brick bends about a third as far as it should; the
        // simulator's brick still comes within a twentieth (measured: 0.952
        // averaged, 0.354 pointwise).
        let (averaged, pointwise) = bending_ratios(1.0e3 * SHEAR);
        assert!((0.9..1.02).contains(&averaged), "averaged {averaged}");
        assert!((0.25..0.45).contains(&pointwise), "pointwise {pointwise}");
    }
}
