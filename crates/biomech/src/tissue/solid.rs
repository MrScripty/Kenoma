//! A deformable body made of brick elements, and the search for its
//! equilibrium shape.
//!
//! The body's stored energy is the sum over its elements. Equilibrium under
//! held nodes and applied loads is the shape that minimises the total
//! potential `Π(x) = E(x) − Σ load·x`. It is found by Newton's method: at each
//! iteration the energy is replaced by its quadratic approximation, a step is
//! computed by truncated conjugate gradients, and a backtracking line search
//! shortens the step until the potential decreases and no element turns
//! inside out (Nocedal & Wright, *Numerical Optimization*, 2nd ed., chapters 3 and 7).

use nalgebra::{Matrix3, Vector3};

use super::element::{Brick, ElementError, ElementMaterial};
use super::material::{FibreLaw, MaterialError};
use super::sparse::{conjugate_gradient, BlockMatrix, Held};

/// Tissue properties shared by a group of elements.
pub struct Material {
    /// Shear modulus of the ground substance, in pascals.
    pub shear_modulus: f64,
    /// Bulk modulus, in pascals.
    pub bulk_modulus: f64,
    /// Fibre law, for tissues reinforced by fibres.
    pub fibre_law: Option<Box<dyn FibreLaw + Send + Sync>>,
}

/// One brick of a [`Solid`].
#[derive(Clone, Debug)]
pub struct Element {
    /// Corner node indices, ordered by the bits of the corner number (x, then y, then z).
    pub nodes: [usize; 8],
    /// Index into the solid's materials.
    pub material: usize,
    /// Unit fibre direction in the reference shape; ignored when the material has no fibre law.
    pub fibre: Vector3<f64>,
    /// Index into the activation list given when the solid is evaluated.
    pub activation_group: usize,
}

#[derive(Debug, thiserror::Error, PartialEq)]
pub enum SolidError {
    #[error("element {element} refers to node {node}, but the solid has {count} nodes")]
    UnknownNode {
        element: usize,
        node: usize,
        count: usize,
    },
    #[error("element {element} refers to material {material}, which does not exist")]
    UnknownMaterial { element: usize, material: usize },
    #[error("element {element}: fibre direction must have unit length")]
    FibreNotUnit { element: usize },
    #[error("element {element}: {source}")]
    Reference {
        element: usize,
        source: ElementError,
    },
    #[error("material {material}: moduli must be finite and positive")]
    InvalidModulus { material: usize },
    #[error("expected {expected} values but received {found}")]
    WrongLength { expected: usize, found: usize },
    #[error(
        "element {element} refers to activation group {group}, but {count} activations were given"
    )]
    UnknownActivation {
        element: usize,
        group: usize,
        count: usize,
    },
    #[error("element {element}: {source}")]
    Deformation {
        element: usize,
        source: MaterialError,
    },
}

/// A body made of bricks.
pub struct Solid {
    reference: Vec<Vector3<f64>>,
    elements: Vec<Element>,
    bricks: Vec<Brick>,
    materials: Vec<Material>,
}

/// Energy, nodal gradient and deformation measures of a solid in one shape.
#[derive(Clone, Debug)]
pub struct Assembly {
    /// Stored energy, in joules.
    pub energy: f64,
    /// Derivative of the energy with respect to each node position, in newtons.
    pub gradient: Vec<Vector3<f64>>,
    /// Smallest and largest mean volume ratio over the elements.
    pub volume_ratio_range: (f64, f64),
    /// Current volume divided by reference volume for the whole solid.
    pub total_volume_ratio: f64,
}

impl Solid {
    pub fn new(
        reference: Vec<Vector3<f64>>,
        elements: Vec<Element>,
        materials: Vec<Material>,
    ) -> Result<Self, SolidError> {
        for (index, material) in materials.iter().enumerate() {
            let valid = |value: f64| value.is_finite() && value > 0.0;
            if !valid(material.shear_modulus) || !valid(material.bulk_modulus) {
                return Err(SolidError::InvalidModulus { material: index });
            }
        }
        let mut bricks = Vec::with_capacity(elements.len());
        for (index, element) in elements.iter().enumerate() {
            let mut corners = [Vector3::zeros(); 8];
            for (corner, &node) in corners.iter_mut().zip(&element.nodes) {
                *corner = *reference.get(node).ok_or(SolidError::UnknownNode {
                    element: index,
                    node,
                    count: reference.len(),
                })?;
            }
            let material = materials
                .get(element.material)
                .ok_or(SolidError::UnknownMaterial {
                    element: index,
                    material: element.material,
                })?;
            if material.fibre_law.is_some() && (element.fibre.norm() - 1.0).abs() > 1e-9 {
                return Err(SolidError::FibreNotUnit { element: index });
            }
            bricks.push(
                Brick::new(&corners).map_err(|source| SolidError::Reference {
                    element: index,
                    source,
                })?,
            );
        }
        Ok(Self {
            reference,
            elements,
            bricks,
            materials,
        })
    }

    /// A rectangular block divided into equal bricks, with one material and
    /// one fibre direction throughout. Node `(i, j, k)` has index
    /// `i + (nx + 1)(j + (ny + 1) k)`.
    pub fn block(
        origin: Vector3<f64>,
        size: Vector3<f64>,
        divisions: [usize; 3],
        material: Material,
        fibre: Vector3<f64>,
    ) -> Result<Self, SolidError> {
        let [nx, ny, nz] = divisions;
        let index = |i: usize, j: usize, k: usize| i + (nx + 1) * (j + (ny + 1) * k);
        let mut reference = Vec::with_capacity((nx + 1) * (ny + 1) * (nz + 1));
        for k in 0..=nz {
            for j in 0..=ny {
                for i in 0..=nx {
                    reference.push(
                        origin
                            + Vector3::new(
                                size.x * i as f64 / nx.max(1) as f64,
                                size.y * j as f64 / ny.max(1) as f64,
                                size.z * k as f64 / nz.max(1) as f64,
                            ),
                    );
                }
            }
        }
        let mut elements = Vec::with_capacity(nx * ny * nz);
        for k in 0..nz {
            for j in 0..ny {
                for i in 0..nx {
                    let mut nodes = [0; 8];
                    for (corner, node) in nodes.iter_mut().enumerate() {
                        *node = index(
                            i + (corner & 1),
                            j + ((corner >> 1) & 1),
                            k + ((corner >> 2) & 1),
                        );
                    }
                    elements.push(Element {
                        nodes,
                        material: 0,
                        fibre,
                        activation_group: 0,
                    });
                }
            }
        }
        Self::new(reference, elements, vec![material])
    }

    pub fn node_count(&self) -> usize {
        self.reference.len()
    }

    /// Node positions in the reference (unstressed) shape.
    pub fn reference(&self) -> &[Vector3<f64>] {
        &self.reference
    }

    pub fn elements(&self) -> &[Element] {
        &self.elements
    }

    /// A zero matrix with the solid's coupling pattern.
    pub fn stiffness_pattern(&self) -> BlockMatrix {
        let connectivity: Vec<[usize; 8]> = self.elements.iter().map(|e| e.nodes).collect();
        BlockMatrix::for_elements(self.reference.len(), &connectivity)
    }

    /// Reference volume of the solid, in cubic metres.
    pub fn reference_volume(&self) -> f64 {
        self.bricks.iter().map(Brick::reference_volume).sum()
    }

    /// Evaluates the solid in shape `x`. When `stiffness` is given it is
    /// overwritten with the second derivative of the energy.
    pub fn assemble(
        &self,
        x: &[Vector3<f64>],
        activations: &[f64],
        stiffness: Option<&mut BlockMatrix>,
    ) -> Result<Assembly, SolidError> {
        self.assemble_as(x, activations, stiffness, false)
    }

    /// As [`Self::assemble`], but each element's contribution to `stiffness`
    /// has its negative curvature removed (its negative eigenvalues set to
    /// zero), so the assembled matrix is positive semi-definite. Newton steps
    /// computed with it always point downhill; the definiteness fix of Teran,
    /// Sifakis, Irving & Fedkiw (2005), *Robust quasistatic finite elements
    /// and flesh simulation*.
    pub fn assemble_positive(
        &self,
        x: &[Vector3<f64>],
        activations: &[f64],
        stiffness: &mut BlockMatrix,
    ) -> Result<Assembly, SolidError> {
        self.assemble_as(x, activations, Some(stiffness), true)
    }

    fn assemble_as(
        &self,
        x: &[Vector3<f64>],
        activations: &[f64],
        mut stiffness: Option<&mut BlockMatrix>,
        positive: bool,
    ) -> Result<Assembly, SolidError> {
        if x.len() != self.reference.len() {
            return Err(SolidError::WrongLength {
                expected: self.reference.len(),
                found: x.len(),
            });
        }
        if let Some(matrix) = stiffness.as_deref_mut() {
            matrix.clear();
        }
        let mut energy = 0.0;
        let mut gradient = vec![Vector3::zeros(); x.len()];
        let mut range = (f64::INFINITY, f64::NEG_INFINITY);
        let (mut current_volume, mut reference_volume) = (0.0, 0.0);
        for (index, (element, brick)) in self.elements.iter().zip(&self.bricks).enumerate() {
            let material = &self.materials[element.material];
            let fibre = match &material.fibre_law {
                Some(law) => {
                    let activation = *activations.get(element.activation_group).ok_or(
                        SolidError::UnknownActivation {
                            element: index,
                            group: element.activation_group,
                            count: activations.len(),
                        },
                    )?;
                    Some((element.fibre, law.as_ref() as &dyn FibreLaw, activation))
                }
                None => None,
            };
            let properties = ElementMaterial {
                shear_modulus: material.shear_modulus,
                bulk_modulus: material.bulk_modulus,
                fibre,
            };
            let mut corners = [Vector3::zeros(); 8];
            for (corner, &node) in corners.iter_mut().zip(&element.nodes) {
                *corner = x[node];
            }
            let response = brick.evaluate(&corners, &properties).map_err(|source| {
                SolidError::Deformation {
                    element: index,
                    source,
                }
            })?;
            energy += response.energy;
            range = (
                range.0.min(response.volume_ratio),
                range.1.max(response.volume_ratio),
            );
            reference_volume += brick.reference_volume();
            current_volume += brick.reference_volume() * response.volume_ratio;
            for (a, &node) in element.nodes.iter().enumerate() {
                gradient[node] += response.gradient.fixed_rows::<3>(3 * a);
            }
            if let Some(matrix) = stiffness.as_deref_mut() {
                let hessian = if positive {
                    let eigen = response.hessian.symmetric_eigen();
                    let clamped = eigen.eigenvalues.map(|value| value.max(0.0));
                    eigen.eigenvectors
                        * nalgebra::SMatrix::<f64, 24, 24>::from_diagonal(&clamped)
                        * eigen.eigenvectors.transpose()
                } else {
                    response.hessian
                };
                for (a, &row) in element.nodes.iter().enumerate() {
                    for (b, &column) in element.nodes.iter().enumerate() {
                        let block: Matrix3<f64> =
                            hessian.fixed_view::<3, 3>(3 * a, 3 * b).into_owned();
                        matrix.add(row, column, &block);
                    }
                }
            }
        }
        Ok(Assembly {
            energy,
            gradient,
            volume_ratio_range: range,
            total_volume_ratio: current_volume / reference_volume,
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

/// Settings for [`equilibrium`].
#[derive(Clone, Copy, Debug)]
pub struct NewtonOptions {
    /// The search stops when no free coordinate has an unbalanced force above this, in newtons.
    pub force_tolerance: f64,
    pub max_iterations: usize,
    /// Relative residual at which each linear solve stops.
    pub linear_tolerance: f64,
    pub max_linear_iterations: usize,
}

/// Outcome of [`equilibrium`].
#[derive(Clone, Copy, Debug)]
pub struct NewtonReport {
    pub converged: bool,
    pub iterations: usize,
    /// Largest unbalanced force on a free coordinate, in newtons.
    pub residual: f64,
    /// Stored energy at the final shape, in joules.
    pub energy: f64,
    pub linear_iterations: usize,
    /// Iterations whose step had to be computed with the positive stiffness
    /// because the exact one had negative curvature.
    pub positive_steps: usize,
}

fn free_residual(
    gradient: &[Vector3<f64>],
    loads: &[Vector3<f64>],
    held: &[Held],
) -> (Vec<Vector3<f64>>, f64) {
    let mut largest: f64 = 0.0;
    let residual = gradient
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
    (residual, largest)
}

/// Moves the free coordinates of `x` to the equilibrium shape.
///
/// Coordinates flagged in `held` keep the values they have in `x` on entry.
/// `loads` are constant forces applied to the nodes, in newtons. The shape
/// given on entry must be valid (no element inside out).
pub fn equilibrium(
    solid: &Solid,
    x: &mut [Vector3<f64>],
    held: &[Held],
    loads: &[Vector3<f64>],
    activations: &[f64],
    options: &NewtonOptions,
) -> Result<NewtonReport, SolidError> {
    let count = solid.node_count();
    for length in [x.len(), held.len(), loads.len()] {
        if length != count {
            return Err(SolidError::WrongLength {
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
    let mut stiffness = solid.stiffness_pattern();
    let mut positive_stiffness = solid.stiffness_pattern();
    let mut linear_iterations = 0;
    let mut positive_steps = 0;
    let mut state = solid.assemble(x, activations, Some(&mut stiffness))?;
    for iteration in 0..=options.max_iterations {
        let (residual, largest) = free_residual(&state.gradient, loads, held);
        if largest <= options.force_tolerance || iteration == options.max_iterations {
            return Ok(NewtonReport {
                converged: largest <= options.force_tolerance,
                iterations: iteration,
                residual: largest,
                energy: state.energy,
                linear_iterations,
                positive_steps,
            });
        }
        let downhill: Vec<Vector3<f64>> = residual.iter().map(|r| -r).collect();
        // Newton step: solve with the exact stiffness when it is positive
        // definite. Away from equilibrium it may not be; then use the
        // positive stiffness, which always gives a downhill direction.
        let mut step = match direct_step(&stiffness, &downhill, held) {
            Some(step) => step,
            None => {
                let (first, report) = conjugate_gradient(
                    &stiffness,
                    &downhill,
                    held,
                    options.linear_tolerance,
                    options.max_linear_iterations,
                );
                linear_iterations += report.iterations;
                if report.truncated || cfg!(not(target_arch = "wasm32")) {
                    positive_steps += 1;
                    solid.assemble_positive(x, activations, &mut positive_stiffness)?;
                    // A whisker of extra diagonal keeps the factorisation
                    // defined when the projection leaves zero eigenvalues.
                    positive_stiffness
                        .add_to_diagonal(1e-9 * positive_stiffness.largest_diagonal());
                    match direct_step(&positive_stiffness, &downhill, held) {
                        Some(step) => step,
                        None => {
                            let (second, report) = conjugate_gradient(
                                &positive_stiffness,
                                &downhill,
                                held,
                                options.linear_tolerance,
                                options.max_linear_iterations,
                            );
                            linear_iterations += report.iterations;
                            second
                        }
                    }
                } else {
                    first
                }
            }
        };
        let mut slope: f64 = residual.iter().zip(&step).map(|(r, d)| r.dot(d)).sum();
        if slope.is_nan() || slope >= 0.0 {
            // Not a descent direction: fall back to steepest descent.
            step = downhill;
            slope = -residual.iter().map(Vector3::norm_squared).sum::<f64>();
        }
        // Backtracking line search on the total potential.
        let start = potential(state.energy, x);
        // Close to equilibrium the decrease in potential falls below what
        // floating-point arithmetic can resolve; allow for that rounding.
        let noise = 8.0 * f64::EPSILON * start.abs().max(state.energy.abs());
        let mut scale = 1.0;
        let mut accepted = None;
        for _ in 0..40 {
            let trial: Vec<Vector3<f64>> =
                x.iter().zip(&step).map(|(p, d)| p + d * scale).collect();
            match solid.assemble(&trial, activations, None) {
                Ok(candidate)
                    if potential(candidate.energy, &trial)
                        <= start + 1e-4 * scale * slope + noise =>
                {
                    accepted = Some(trial);
                    break;
                }
                Ok(_) | Err(SolidError::Deformation { .. }) => scale *= 0.5,
                Err(error) => return Err(error),
            }
        }
        let Some(next) = accepted else {
            // No acceptable step: report the current, unconverged state.
            return Ok(NewtonReport {
                converged: false,
                iterations: iteration,
                residual: largest,
                energy: state.energy,
                linear_iterations,
                positive_steps,
            });
        };
        x.copy_from_slice(&next);
        state = solid.assemble(x, activations, Some(&mut stiffness))?;
    }
    // The loop always returns from inside; this value is never produced.
    Ok(NewtonReport {
        converged: false,
        iterations: options.max_iterations,
        residual: f64::NAN,
        energy: state.energy,
        linear_iterations,
        positive_steps,
    })
}
