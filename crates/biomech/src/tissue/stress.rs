//! The stress inside a body of bricks, recovered for display and checking.
//!
//! Nothing here changes how a body is solved: every quantity is computed
//! afterwards from a shape the solver found, with the same material law.
//!
//! # What the element carries
//!
//! At each of a brick's 2×2×2 Gauss points the shape-changing (isochoric)
//! law gives the first Piola–Kirchhoff stress `P_iso` ([`isochoric_response`]).
//! The volume-changing part is one number per brick: with the mean volume
//! ratio `θ` and `U(θ) = (κ/2)(ln θ)²` ([`super::element`]), its Cauchy stress
//! is `U′(θ) I` with `U′(θ) = κ ln θ / θ` everywhere in the brick. The Cauchy
//! (true) stress at a Gauss point is therefore
//!
//! ```text
//! σ = J⁻¹ P_iso Fᵀ + U′(θ) I,        p = −U′(θ)   (pressure, positive in compression)
//! ```
//!
//! `J⁻¹ P_iso Fᵀ` is traceless: the isochoric part carries no pressure.
//!
//! **Fibre stress.** For a fibre family with energy `w(λ̄)` per unit
//! reference volume (`λ̄` the isochoric fibre stretch, `a = F a₀ / |F a₀|` the
//! fibre direction in the deformed body), the fibres' part of `σ` is
//! `t (a⊗a − I/3)` with the fibre tension `t = λ̄ w′(λ̄) / J`. That tension,
//! in pascals, is what [`FibreStress`] reports, split into the part the
//! fibre law gives at zero activation (passive) and the rest (active). The
//! nominal fibre stress `w′(λ̄)`, force per unit of reference area across
//! the fibres, is reported beside it: it is the quantity a muscle's specific
//! tension is (peak isometric force over physiological cross-section).
//!
//! # Recovery
//!
//! Raw stresses jump from brick to brick. For pictures they are recovered
//! as a continuous field on the nodes (r12c §4.2):
//!
//! - **Pressure**: the bricks' cell-constant pressures averaged to each
//!   node, weighted by the tissue each brick holds. On a uniform lattice that
//!   cancels exactly the checkerboard mode a Q1/P0 brick can carry (Sani et
//!   al. 1981): every interior node touches four bricks of each sign. At a
//!   node with fewer than eight bricks (the boundary) the average stands
//!   half a brick inside, so there the patch is extended inward and a linear
//!   fit to the bricks' centre values is used instead
//!   ([`PressureRecovery::Extended`], the default of [`Recovery::new`]): on a
//!   bent bar with four bricks across it brings the moment of the recovered
//!   stress through a cut from 2.9 % to 0.1 % of the load's (this module's
//!   tests). The difference between a brick's own pressure and the mean of
//!   its corners' recovered pressures is kept as a diagnostic
//!   ([`NodalStress::checkerboard`]).
//! - **The rest of `σ`** (its deviator), the fibre tensions and the fibre
//!   direction: superconvergent patch recovery (Zienkiewicz & Zhu 1992,
//!   `zienkiewicz-zhu-1992`): at each node, a linear polynomial in the
//!   reference coordinates is fitted by least squares to the Gauss-point
//!   values of the bricks around the node, weighted by the tissue each point
//!   stands for, and evaluated at the node. Points whose eighth of the cube
//!   holds less than [`DEFAULT_TISSUE_FLOOR`] of tissue are left out unless
//!   nothing else is there (r12a §6). Every brick has eight Gauss points,
//!   so a node with a single brick still has a fit; the fit at such a node
//!   is an extrapolation. (Sampling at the Gauss points rather than at the
//!   brick centres, which are the superconvergent points of a trilinear
//!   cube, is a choice made for patches at a boundary; judgement.)
//!   [`RecoveryMethod::Average`] gives the plain volume-weighted average
//!   instead, for comparison.
//!
//! The fit is linear in the data, so it is computed once per body as a list
//! of weights for each node ([`Recovery::new`]) and applied to each shape as
//! a sparse sum.
//!
//! # The error indicator
//!
//! The Zienkiewicz–Zhu indicator of brick `e` (`zienkiewicz-zhu-1987`) is
//! `η_e² = Σ_g V_g ‖σ*(X_g) − σ_h(X_g)‖²` over its Gauss points, `σ*` the
//! recovered field interpolated trilinearly from the nodes, `σ_h` the raw
//! stress and `V_g` the tissue volume of the point. It is reported as the
//! root-mean-square stress difference `√(η_e² / V_e)`, in pascals, and as
//! one relative number for the body, `√(Σ η_e²) / √(Σ ∫‖σ*‖²)`. It marks
//! where the lattice is too coarse for the stress; it includes the
//! checkerboard of the raw pressure.
//!
//! # Quantities
//!
//! [`Quantity`] lists what can be drawn, each with its unit and definition.
//! von Mises stress ignores the pressure, which carries most of a nearly
//! incompressible tissue's stress, and knows no fibre direction; it is
//! offered only as a secondary, labelled measure of the deviator's size.

use nalgebra::{Matrix3, Matrix4, SymmetricEigen, Vector3, Vector4};

use super::lattice::EmbeddedPoint;
use super::material::{isochoric_response, FibreLaw, OverStep};
use super::solid::{FibreHistory, Solid, SolidError};

/// Gauss points whose eighth of the cube holds less tissue than this share
/// are left out of a node's fit when other points are there: the same floor
/// as the solver's smallest element weight ([`super::solid::DEFAULT_MIN_FILL`]).
pub const DEFAULT_TISSUE_FLOOR: f64 = 0.02;

/// Local coordinates `(±1, ±1, ±1)` of corner (and nearest Gauss point) `n`,
/// by the bits of `n`, as in [`super::element`].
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

/// Smallest reciprocal condition (smallest over largest eigenvalue) of a
/// node's normal matrix for which the linear fit is used; below it the
/// points do not span three dimensions well enough and the node takes the
/// weighted average.
const FIT_CONDITION: f64 = 1e-8;

#[derive(Debug, thiserror::Error, PartialEq)]
pub enum StressError {
    #[error(transparent)]
    Solid(#[from] SolidError),
    #[error("expected {expected} values but received {found}")]
    WrongLength { expected: usize, found: usize },
    #[error("the tissue floor must be at least 0 and below 1")]
    InvalidFloor,
    #[error("point {point} lies in brick {cell}, but the body has {count} bricks")]
    UnknownBrick {
        point: usize,
        cell: usize,
        count: usize,
    },
    #[error("point {point}: its surface normal must be finite and not zero")]
    InvalidNormal { point: usize },
}

/// The fibres' stress at one Gauss point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FibreStress {
    /// Unit fibre direction in the deformed body, `F a₀ / |F a₀|`.
    pub direction: Vector3<f64>,
    /// Isochoric fibre stretch `λ̄`.
    pub stretch: f64,
    /// Active fibre tension (Cauchy), `λ̄ w′_act / J`, in pascals.
    pub active: f64,
    /// Passive fibre tension (Cauchy), `λ̄ w′(λ̄, 0) / J`, in pascals.
    pub passive: f64,
    /// Nominal active fibre stress `w′_act`: force per unit reference area
    /// across the fibres, in pascals.
    pub nominal_active: f64,
    /// Nominal passive fibre stress `w′(λ̄, 0)`, in pascals.
    pub nominal_passive: f64,
}

/// The stress at one Gauss point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PointStress {
    /// Cauchy stress, in pascals; symmetric.
    pub cauchy: Matrix3<f64>,
    /// Volume ratio `J` at the point.
    pub volume_ratio: f64,
    /// The fibres' stress; `None` for a material without fibres.
    pub fibre: Option<FibreStress>,
}

/// The raw stress of one brick.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ElementStress {
    /// At the Gauss points, in the order of the corners they are nearest.
    pub points: [PointStress; 8],
    /// Mean volume ratio `θ`.
    pub volume_ratio: f64,
    /// Pressure `p = −κ ln θ / θ`, one value per brick, in pascals
    /// (positive in compression); for a brick that shares its aggregate's
    /// volume law ([`Solid::with_aggregates`]), the aggregate's, from its
    /// mean volume ratio.
    pub pressure: f64,
}

/// The raw stress of every brick of a body in one shape.
#[derive(Clone, Debug, PartialEq)]
pub struct SampledStress {
    pub elements: Vec<ElementStress>,
}

/// How the deviator and the fibre values are carried to the nodes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecoveryMethod {
    /// Superconvergent patch recovery (the default; see the module description).
    Patch,
    /// The average of the Gauss-point values around the node, weighted by
    /// the tissue each point stands for.
    Average,
}

/// The stress of a body recovered on its nodes.
#[derive(Clone, Debug, PartialEq)]
pub struct NodalStress {
    /// Recovered Cauchy stress at each node, in pascals.
    pub cauchy: Vec<Matrix3<f64>>,
    /// Pressure averaged to each node, in pascals (positive in compression).
    pub pressure: Vec<f64>,
    /// Recovered unit fibre direction (deformed); `None` where no brick
    /// around the node has fibres.
    pub fibre_direction: Vec<Option<Vector3<f64>>>,
    /// Recovered active and passive fibre tensions (Cauchy), in pascals.
    pub fibre_active: Vec<f64>,
    pub fibre_passive: Vec<f64>,
    /// Root-mean-square difference between the recovered and the raw
    /// stress in each brick, `√(η_e² / V_e)`, in pascals.
    pub element_error: Vec<f64>,
    /// The same averaged to each node, weighted by tissue volume, in pascals.
    pub node_error: Vec<f64>,
    /// Each brick's own pressure less the mean of its corners' averaged
    /// pressures, in pascals: the checkerboard part of the raw pressure.
    pub checkerboard: Vec<f64>,
    /// `√(Σ η_e²) / √(Σ ∫‖σ*‖²)` over the body: the error indicator
    /// relative to the size of the recovered stress (0 when that is zero).
    pub relative_error: f64,
}

/// What can be drawn of a body's stress, each value per node in the unit
/// [`Quantity::unit`] gives.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Quantity {
    FibreActive,
    FibrePassive,
    FibreTotal,
    FibreNormal,
    FibreShear,
    Pressure,
    PrincipalMax,
    PrincipalMin,
    VonMises,
    Error,
}

impl Quantity {
    /// Every quantity, in the order a picker should list them; the primary
    /// measures first and von Mises last but one, before the error.
    pub const ALL: [Self; 10] = [
        Self::FibreActive,
        Self::FibrePassive,
        Self::FibreTotal,
        Self::Pressure,
        Self::FibreShear,
        Self::FibreNormal,
        Self::PrincipalMax,
        Self::PrincipalMin,
        Self::VonMises,
        Self::Error,
    ];

    /// A short identifier for files and controls.
    pub fn key(self) -> &'static str {
        match self {
            Self::FibreActive => "fibre_active",
            Self::FibrePassive => "fibre_passive",
            Self::FibreTotal => "fibre_total",
            Self::FibreNormal => "fibre_normal",
            Self::FibreShear => "fibre_shear",
            Self::Pressure => "pressure",
            Self::PrincipalMax => "principal_max",
            Self::PrincipalMin => "principal_min",
            Self::VonMises => "von_mises",
            Self::Error => "zz_error",
        }
    }

    /// The name a reader sees.
    pub fn label(self) -> &'static str {
        match self {
            Self::FibreActive => "Fibre stress, active",
            Self::FibrePassive => "Fibre stress, passive",
            Self::FibreTotal => "Fibre stress, active + passive",
            Self::FibreNormal => "Normal stress along the fibres",
            Self::FibreShear => "Shear stress along the fibres",
            Self::Pressure => "Pressure",
            Self::PrincipalMax => "Largest principal stress",
            Self::PrincipalMin => "Smallest principal stress",
            Self::VonMises => "von Mises stress (secondary)",
            Self::Error => "Recovery error (Zienkiewicz–Zhu)",
        }
    }

    /// Always pascals: every quantity is a stress.
    pub fn unit(self) -> &'static str {
        "Pa"
    }

    /// What the number is, in a sentence.
    pub fn definition(self) -> &'static str {
        match self {
            Self::FibreActive => {
                "Cauchy tension carried by the active part of the fibre law, λ̄ w′_act / J; \
                 patch-recovered to the nodes"
            }
            Self::FibrePassive => {
                "Cauchy tension carried by the fibre law at zero activation, λ̄ w′(λ̄, 0) / J \
                 (in tendon, the tendon's fibres); patch-recovered"
            }
            Self::FibreTotal => "Active plus passive fibre tension, λ̄ w′ / J",
            Self::FibreNormal => {
                "a · σ a: the whole Cauchy stress along the deformed fibre direction a, \
                 pressure and ground substance included"
            }
            Self::FibreShear => {
                "|σ a − (a · σ a) a|: the shear the fibres pass to the tissue around them"
            }
            Self::Pressure => {
                "−tr σ / 3 = −κ ln θ / θ, the bricks' pressures averaged to the nodes by \
                 tissue volume; positive in compression"
            }
            Self::PrincipalMax => "Largest eigenvalue of the recovered Cauchy stress",
            Self::PrincipalMin => {
                "Smallest eigenvalue of the recovered Cauchy stress (most compressive)"
            }
            Self::VonMises => {
                "√(3/2 s : s), s the deviator of σ: ignores the pressure and the fibre \
                 direction; a secondary measure of the deviator's size only"
            }
            Self::Error => {
                "√(η_e² / V_e): root-mean-square difference between the recovered and the raw \
                 stress in each brick, averaged to the nodes; marks where the lattice is too \
                 coarse"
            }
        }
    }

    /// Whether the quantity takes both signs, so that a picture should use a
    /// diverging scale centred on zero.
    pub fn signed(self) -> bool {
        matches!(
            self,
            Self::FibreNormal | Self::Pressure | Self::PrincipalMax | Self::PrincipalMin
        )
    }
}

/// The deformation gradient at the Gauss point whose shape-function
/// gradients are `grads`, with the corners at `x`.
fn deformation_gradient(x: &[Vector3<f64>; 8], grads: &[Vector3<f64>; 8]) -> Matrix3<f64> {
    let mut f = Matrix3::zeros();
    for (corner, grad) in x.iter().zip(grads) {
        f += corner * grad.transpose();
    }
    f
}

/// The raw stress of every brick of `solid` in shape `x` with activations
/// `activations` (one per activation group, as for [`Solid::assemble`]).
/// With `history`, the fibre laws are evaluated over the time step it
/// describes, as the solver evaluated them for the shape it found
/// ([`Solid::assemble_over_step`]); without it, with the fibres held still.
pub fn sample(
    solid: &Solid,
    x: &[Vector3<f64>],
    activations: &[f64],
    history: Option<&FibreHistory>,
) -> Result<SampledStress, StressError> {
    if x.len() != solid.node_count() {
        return Err(StressError::WrongLength {
            expected: solid.node_count(),
            found: x.len(),
        });
    }
    if let Some(history) = history {
        if history.stretches().len() != solid.elements().len() {
            return Err(StressError::WrongLength {
                expected: solid.elements().len(),
                found: history.stretches().len(),
            });
        }
    }
    let mut raw = Vec::with_capacity(solid.elements().len());
    for (index, element) in solid.elements().iter().enumerate() {
        let (brick, material) = solid.brick_and_material(index);
        let (gradients, weights) = brick.gauss_points();
        let shares = solid.point_shares(index);
        let corners = element.nodes.map(|node| x[node]);
        let law = match &material.fibre_law {
            Some(law) => {
                let activation = *activations.get(element.activation_group).ok_or(
                    SolidError::UnknownActivation {
                        element: index,
                        group: element.activation_group,
                        count: activations.len(),
                    },
                )?;
                Some((law.as_ref() as &dyn FibreLaw, activation))
            }
            None => None,
        };
        let deformation = |source| SolidError::Deformation {
            element: index,
            source,
        };
        let mut isochoric = [(Matrix3::zeros(), 1.0, None); 8];
        let (mut current, mut reference) = (0.0, 0.0);
        for g in 0..8 {
            let f = deformation_gradient(&corners, &gradients[g]);
            let over_step = match (law, history) {
                (Some((law, _)), Some(history)) => Some(OverStep {
                    law,
                    previous_stretch: history.stretches()[index][g],
                    time_step: history.time_step(),
                }),
                _ => None,
            };
            let stepped: Option<(&dyn FibreLaw, f64)> = match (&over_step, law) {
                (Some(stepped), Some((_, activation))) => Some((stepped, activation)),
                (None, Some(pair)) => Some(pair),
                _ => None,
            };
            let point = isochoric_response(
                &f,
                material.shear_modulus,
                stepped.map(|(law, activation)| (&element.fibre, law, activation)),
            )
            .map_err(deformation)?;
            let j = point.volume_ratio;
            let cauchy = point.stress * f.transpose() / j;
            let fibre = stepped.map(|(law, activation)| {
                let stretch = point.fibre_stretch;
                let total = law.response(stretch, activation).stress;
                let passive = law.response(stretch, 0.0).stress;
                let along = f * element.fibre;
                FibreStress {
                    direction: along.try_normalize(0.0).unwrap_or(element.fibre),
                    stretch,
                    active: stretch * (total - passive) / j,
                    passive: stretch * passive / j,
                    nominal_active: total - passive,
                    nominal_passive: passive,
                }
            });
            let weight = weights[g] * shares[g];
            current += weight * j;
            reference += weight;
            isochoric[g] = (cauchy, j, fibre);
        }
        raw.push((
            isochoric,
            current / reference,
            reference,
            material.bulk_modulus,
        ));
    }
    // A brick that shares its aggregate's volume law carries the
    // aggregate's pressure ([`Solid::with_aggregates`]): `U'(θ_A)` with
    // `θ_A` its bricks' tissue-weighted mean volume ratio.
    let derivative = |index: usize| -> f64 {
        let (_, theta, _, bulk) = raw[index];
        let Some(group) = solid.volume_group_of(index) else {
            return bulk * theta.ln() / theta;
        };
        let (mut current, mut reference) = (0.0, 0.0);
        for &member in group {
            let volume = solid.weight(member) * raw[member].2;
            reference += volume;
            current += volume * raw[member].1;
        }
        let theta = current / reference;
        bulk * theta.ln() / theta
    };
    let elements = (0..raw.len())
        .map(|index| {
            let derivative = derivative(index);
            let (isochoric, theta, _, _) = raw[index];
            let points = isochoric.map(|(cauchy, volume_ratio, fibre)| PointStress {
                cauchy: symmetric(&(cauchy + Matrix3::identity() * derivative)),
                volume_ratio,
                fibre,
            });
            ElementStress {
                points,
                volume_ratio: theta,
                pressure: -derivative,
            }
        })
        .collect();
    Ok(SampledStress { elements })
}

/// The symmetric part of `m`: Cauchy stress is symmetric for these laws,
/// and this removes the rounding of `P Fᵀ`.
fn symmetric(m: &Matrix3<f64>) -> Matrix3<f64> {
    (m + m.transpose()) * 0.5
}

/// The recovery operators of one body: computed once from its reference
/// shape, applied to any number of shapes ([`Self::recover`]).
#[derive(Clone, Debug)]
pub struct Recovery {
    /// For each node, the weights of the Gauss-point values (`8 e + g`)
    /// whose sum is the recovered value there.
    node_weights: Vec<Vec<(u32, f64)>>,
    /// For each node, the weights of the bricks' pressures.
    pressure_weights: Vec<Vec<(u32, f64)>>,
    /// Corners of each brick.
    elements: Vec<[usize; 8]>,
    /// Tissue volume of each Gauss point of each brick, in cubic metres.
    point_volumes: Vec<[f64; 8]>,
    /// For each node, the bricks around it with their tissue volumes.
    node_bricks: Vec<Vec<(u32, f64)>>,
    /// Whether each Gauss point of each brick holds at least the floor's
    /// share of tissue (all of a brick's points when none does).
    kept: Vec<[bool; 8]>,
    /// Reference centre of each brick.
    centres: Vec<Vector3<f64>>,
    /// Reference positions of the nodes.
    reference: Vec<Vector3<f64>>,
}

/// How the bricks' pressures are carried to the nodes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PressureRecovery {
    /// The tissue-weighted average of the bricks around each node (the
    /// default, r12c §4.2). At a node of the body's boundary that average
    /// stands half a brick inside: a pressure that changes across the
    /// boundary bricks is shown as its value there.
    Average,
    /// As `Average` at the nodes with eight bricks around them; at the
    /// others (the boundary, and wherever bricks are missing), a linear fit
    /// by least squares to the pressures at the centres of the bricks that
    /// share a node with the node's own bricks, the patch extended inward
    /// (r12c §4.2), evaluated at the node.
    Extended,
}

impl Recovery {
    /// The operators of `solid` with patch recovery, the pressure patch
    /// extended inward at the boundary ([`PressureRecovery::Extended`]) and
    /// the default floor: the recovery the pictures use.
    pub fn new(solid: &Solid) -> Result<Self, StressError> {
        Ok(
            Self::with(solid, RecoveryMethod::Patch, DEFAULT_TISSUE_FLOOR)?
                .with_pressure(PressureRecovery::Extended),
        )
    }

    /// The operators of `solid` by `method`, leaving out of each fit the
    /// Gauss points whose eighth of the cube holds less than `floor` of
    /// tissue (unless nothing else is there).
    pub fn with(solid: &Solid, method: RecoveryMethod, floor: f64) -> Result<Self, StressError> {
        if !(0.0..1.0).contains(&floor) {
            return Err(StressError::InvalidFloor);
        }
        let reference = solid.reference();
        let count = solid.node_count();
        let elements: Vec<[usize; 8]> = solid.elements().iter().map(|e| e.nodes).collect();
        let mut node_bricks: Vec<Vec<(u32, f64)>> = vec![Vec::new(); count];
        let mut point_volumes = Vec::with_capacity(elements.len());
        let mut point_places = Vec::with_capacity(elements.len());
        let mut point_tissue = Vec::with_capacity(elements.len());
        let mut centres = Vec::with_capacity(elements.len());
        let gauss = 1.0 / 3.0_f64.sqrt();
        for (index, element) in solid.elements().iter().enumerate() {
            let (brick, _) = solid.brick_and_material(index);
            let (_, weights) = brick.gauss_points();
            let shares = solid.point_shares(index);
            let volumes: [f64; 8] = std::array::from_fn(|g| weights[g] * shares[g] * element.fill);
            let tissue: [f64; 8] = std::array::from_fn(|g| shares[g] * element.fill);
            let places: [Vector3<f64>; 8] = std::array::from_fn(|g| {
                let xi = CORNER_SIGNS[g].map(|s| s * gauss);
                shape_values(&xi)
                    .iter()
                    .zip(&element.nodes)
                    .map(|(n, &node)| reference[node] * *n)
                    .sum()
            });
            let volume: f64 = volumes.iter().sum();
            for &node in &element.nodes {
                node_bricks[node].push((index as u32, volume));
            }
            point_volumes.push(volumes);
            point_places.push(places);
            point_tissue.push(tissue);
            centres.push(
                element
                    .nodes
                    .iter()
                    .map(|&n| reference[n])
                    .sum::<Vector3<f64>>()
                    / 8.0,
            );
        }
        let mut node_weights = Vec::with_capacity(count);
        let mut pressure_weights = Vec::with_capacity(count);
        for (node, bricks) in node_bricks.iter().enumerate() {
            let total: f64 = bricks.iter().map(|(_, v)| v).sum();
            pressure_weights.push(if total > 0.0 {
                bricks.iter().map(|&(e, v)| (e, v / total)).collect()
            } else {
                let share = 1.0 / bricks.len().max(1) as f64;
                bricks.iter().map(|&(e, _)| (e, share)).collect()
            });
            // The points of the patch: those with enough tissue, or all.
            let all = || {
                bricks
                    .iter()
                    .flat_map(|&(e, _)| (0..8).map(move |g| (e as usize, g)))
            };
            let mut points: Vec<(usize, usize)> = all()
                .filter(|&(e, g)| point_tissue[e][g] >= floor && point_volumes[e][g] > 0.0)
                .collect();
            if points.is_empty() {
                points = all().collect();
            }
            let weight_of = |e: usize, g: usize| point_volumes[e][g].max(f64::MIN_POSITIVE);
            let average = |points: &[(usize, usize)]| -> Vec<(u32, f64)> {
                let total: f64 = points.iter().map(|&(e, g)| weight_of(e, g)).sum();
                points
                    .iter()
                    .map(|&(e, g)| ((8 * e + g) as u32, weight_of(e, g) / total))
                    .collect()
            };
            let weights = match method {
                RecoveryMethod::Average => average(&points),
                RecoveryMethod::Patch => {
                    let centre = reference[node];
                    // Scale the coordinates by the patch's size so that the
                    // normal matrix is well scaled.
                    let size = points
                        .iter()
                        .map(|&(e, g)| (point_places[e][g] - centre).amax())
                        .fold(0.0, f64::max)
                        .max(f64::MIN_POSITIVE);
                    let basis = |e: usize, g: usize| {
                        let d = (point_places[e][g] - centre) / size;
                        Vector4::new(1.0, d.x, d.y, d.z)
                    };
                    let mut normal = Matrix4::zeros();
                    for &(e, g) in &points {
                        let b = basis(e, g);
                        normal += b * b.transpose() * weight_of(e, g);
                    }
                    let eigen = normal.symmetric_eigen();
                    let largest = eigen.eigenvalues.amax();
                    let smallest = eigen
                        .eigenvalues
                        .iter()
                        .copied()
                        .fold(f64::INFINITY, f64::min);
                    match normal.try_inverse() {
                        Some(inverse) if largest > 0.0 && smallest > FIT_CONDITION * largest => {
                            // Value at the node: the constant term of the fit,
                            // e₁ᵀ M⁻¹ Σ wᵢ bᵢ vᵢ.
                            let row = inverse.row(0).transpose();
                            points
                                .iter()
                                .map(|&(e, g)| {
                                    ((8 * e + g) as u32, row.dot(&basis(e, g)) * weight_of(e, g))
                                })
                                .collect()
                        }
                        _ => average(&points),
                    }
                }
            };
            node_weights.push(weights);
        }
        Ok(Self {
            node_weights,
            pressure_weights,
            elements,
            point_volumes,
            node_bricks,
            kept: point_tissue
                .iter()
                .map(|tissue| {
                    let kept = tissue.map(|t| t >= floor);
                    if kept.iter().any(|&k| k) {
                        kept
                    } else {
                        [true; 8]
                    }
                })
                .collect(),
            centres,
            reference: reference.to_vec(),
        })
    }

    /// The same operators with the pressures carried to the nodes by
    /// `pressure`.
    pub fn with_pressure(mut self, pressure: PressureRecovery) -> Self {
        if pressure == PressureRecovery::Average {
            return self;
        }
        let volume_of = |e: u32| -> f64 {
            self.point_volumes[e as usize]
                .iter()
                .sum::<f64>()
                .max(f64::MIN_POSITIVE)
        };
        let mut weights = self.pressure_weights.clone();
        for (node, bricks) in self.node_bricks.iter().enumerate() {
            if bricks.len() >= 8 {
                continue;
            }
            let mut patch: Vec<u32> = Vec::new();
            for &(e, _) in bricks {
                for &corner in &self.elements[e as usize] {
                    for &(other, _) in &self.node_bricks[corner] {
                        if !patch.contains(&other) {
                            patch.push(other);
                        }
                    }
                }
            }
            let centre = self.reference[node];
            let size = patch
                .iter()
                .map(|&e| (self.centres[e as usize] - centre).amax())
                .fold(0.0, f64::max)
                .max(f64::MIN_POSITIVE);
            let basis = |e: u32| {
                let d = (self.centres[e as usize] - centre) / size;
                Vector4::new(1.0, d.x, d.y, d.z)
            };
            let mut normal = Matrix4::zeros();
            for &e in &patch {
                let b = basis(e);
                normal += b * b.transpose() * volume_of(e);
            }
            let eigen = normal.symmetric_eigen();
            let largest = eigen.eigenvalues.amax();
            let smallest = eigen
                .eigenvalues
                .iter()
                .copied()
                .fold(f64::INFINITY, f64::min);
            if let Some(inverse) = normal
                .try_inverse()
                .filter(|_| largest > 0.0 && smallest > FIT_CONDITION * largest)
            {
                let row = inverse.row(0).transpose();
                weights[node] = patch
                    .iter()
                    .map(|&e| (e, row.dot(&basis(e)) * volume_of(e)))
                    .collect();
            }
        }
        self.pressure_weights = weights;
        self
    }

    pub fn node_count(&self) -> usize {
        self.node_weights.len()
    }

    /// Whether Gauss point `g` of brick `element` holds enough tissue to be
    /// counted (at least the floor's share, or the brick has no such
    /// point): the points the fits and the error indicator use, and those
    /// summaries of a body's stress should use.
    pub fn counts(&self, element: usize, g: usize) -> bool {
        self.kept
            .get(element)
            .and_then(|points| points.get(g))
            .copied()
            .unwrap_or(false)
    }

    /// Carries Gauss-point values (`values[8 e + g]`) to the nodes.
    pub fn recover_points(&self, values: &[f64]) -> Vec<f64> {
        self.node_weights
            .iter()
            .map(|weights| {
                weights
                    .iter()
                    .map(|&(point, w)| w * values.get(point as usize).copied().unwrap_or(0.0))
                    .sum()
            })
            .collect()
    }

    /// Carries one value per brick to the nodes by the tissue-weighted
    /// average.
    pub fn average_bricks(&self, values: &[f64]) -> Vec<f64> {
        self.pressure_weights
            .iter()
            .map(|weights| {
                weights
                    .iter()
                    .map(|&(e, w)| w * values.get(e as usize).copied().unwrap_or(0.0))
                    .sum()
            })
            .collect()
    }

    /// The recovered stress of a body whose raw stress is `sampled`.
    pub fn recover(&self, sampled: &SampledStress) -> Result<NodalStress, StressError> {
        if sampled.elements.len() != self.elements.len() {
            return Err(StressError::WrongLength {
                expected: self.elements.len(),
                found: sampled.elements.len(),
            });
        }
        let points = || sampled.elements.iter().flat_map(|e| e.points.iter());
        // The deviator, component by component (six of them).
        let pressures: Vec<f64> = sampled.elements.iter().map(|e| e.pressure).collect();
        let pressure = self.average_bricks(&pressures);
        let components = [(0, 0), (1, 1), (2, 2), (0, 1), (0, 2), (1, 2)];
        let mut deviator = vec![Matrix3::zeros(); self.node_count()];
        for (i, j) in components {
            let values: Vec<f64> = sampled
                .elements
                .iter()
                .flat_map(|e| {
                    e.points
                        .iter()
                        .map(move |p| p.cauchy[(i, j)] + if i == j { e.pressure } else { 0.0 })
                })
                .collect();
            for (node, value) in self.recover_points(&values).into_iter().enumerate() {
                deviator[node][(i, j)] = value;
                deviator[node][(j, i)] = value;
            }
        }
        let cauchy: Vec<Matrix3<f64>> = deviator
            .iter()
            .zip(&pressure)
            .map(|(s, p)| s - Matrix3::identity() * *p)
            .collect();
        let fibre_values = |pick: fn(&FibreStress) -> f64| -> Vec<f64> {
            points()
                .map(|p| p.fibre.as_ref().map_or(0.0, pick))
                .collect()
        };
        let fibre_active = self.recover_points(&fibre_values(|f| f.active));
        let fibre_passive = self.recover_points(&fibre_values(|f| f.passive));
        // Fibre direction: the tissue-weighted mean of the points' directions
        // around the node, each turned to agree with the first (a fibre has
        // no sign), normalised.
        let fibre_direction: Vec<Option<Vector3<f64>>> = self
            .node_bricks
            .iter()
            .map(|bricks| {
                let mut sum = Vector3::zeros();
                let mut first: Option<Vector3<f64>> = None;
                for &(e, _) in bricks {
                    let e = e as usize;
                    for (g, point) in sampled.elements[e].points.iter().enumerate() {
                        let Some(fibre) = &point.fibre else {
                            continue;
                        };
                        let reference = *first.get_or_insert(fibre.direction);
                        let sign = if fibre.direction.dot(&reference) < 0.0 {
                            -1.0
                        } else {
                            1.0
                        };
                        sum += fibre.direction * (sign * self.point_volumes[e][g].max(1e-30));
                    }
                }
                sum.try_normalize(0.0)
            })
            .collect();
        // The error indicator.
        let gauss = 1.0 / 3.0_f64.sqrt();
        let shapes: [[f64; 8]; 8] =
            std::array::from_fn(|g| shape_values(&CORNER_SIGNS[g].map(|s| s * gauss)));
        let mut element_error = Vec::with_capacity(self.elements.len());
        let mut checkerboard = Vec::with_capacity(self.elements.len());
        let (mut error_sum, mut size_sum) = (0.0, 0.0);
        for (((element, stress), volumes), kept) in self
            .elements
            .iter()
            .zip(&sampled.elements)
            .zip(&self.point_volumes)
            .zip(&self.kept)
        {
            let mut squared = 0.0;
            let mut volume = 0.0;
            // Points left out of the fits are left out here too: an eighth
            // of a cube with almost no tissue in it has a stress that stands
            // for nothing.
            for g in (0..8).filter(|&g| kept[g]) {
                let recovered: Matrix3<f64> = element
                    .iter()
                    .zip(&shapes[g])
                    .map(|(&node, n)| cauchy[node] * *n)
                    .sum();
                let difference = recovered - stress.points[g].cauchy;
                squared += volumes[g] * difference.norm_squared();
                size_sum += volumes[g] * recovered.norm_squared();
                volume += volumes[g];
            }
            error_sum += squared;
            element_error.push(if volume > 0.0 {
                (squared / volume).sqrt()
            } else {
                0.0
            });
            let corners = element.iter().map(|&node| pressure[node]).sum::<f64>() / 8.0;
            checkerboard.push(stress.pressure - corners);
        }
        let node_error = self.average_bricks(&element_error);
        Ok(NodalStress {
            cauchy,
            pressure,
            fibre_direction,
            fibre_active,
            fibre_passive,
            element_error,
            node_error,
            checkerboard,
            relative_error: if size_sum > 0.0 {
                (error_sum / size_sum).sqrt()
            } else {
                0.0
            },
        })
    }
}

/// Trilinear shape functions at local coordinates `xi` (−1 to 1), in the
/// order of the corners.
fn shape_values(xi: &[f64; 3]) -> [f64; 8] {
    std::array::from_fn(|a| {
        let s = CORNER_SIGNS[a];
        (1.0 + s[0] * xi[0]) * (1.0 + s[1] * xi[1]) * (1.0 + s[2] * xi[2]) / 8.0
    })
}

/// Principal stresses of `sigma`, from largest to smallest, with their unit
/// directions.
pub fn principal(sigma: &Matrix3<f64>) -> [(f64, Vector3<f64>); 3] {
    let eigen = SymmetricEigen::new(*sigma);
    let mut pairs: [(f64, Vector3<f64>); 3] = std::array::from_fn(|k| {
        (
            eigen.eigenvalues[k],
            eigen.eigenvectors.column(k).into_owned(),
        )
    });
    pairs.sort_by(|a, b| b.0.total_cmp(&a.0));
    pairs
}

/// `√(3/2 s : s)`, `s` the deviator of `sigma`.
pub fn von_mises(sigma: &Matrix3<f64>) -> f64 {
    let deviator = sigma - Matrix3::identity() * (sigma.trace() / 3.0);
    (1.5 * deviator.norm_squared()).sqrt()
}

impl NodalStress {
    pub fn node_count(&self) -> usize {
        self.cauchy.len()
    }

    /// `quantity` at node `node`, in pascals ([`Quantity::unit`]). Fibre
    /// quantities are zero where there are no fibres.
    pub fn value(&self, quantity: Quantity, node: usize) -> f64 {
        let sigma = &self.cauchy[node];
        let along =
            |f: &dyn Fn(&Vector3<f64>) -> f64| self.fibre_direction[node].as_ref().map_or(0.0, f);
        match quantity {
            Quantity::FibreActive => self.fibre_active[node],
            Quantity::FibrePassive => self.fibre_passive[node],
            Quantity::FibreTotal => self.fibre_active[node] + self.fibre_passive[node],
            Quantity::FibreNormal => along(&|a| a.dot(&(sigma * a))),
            Quantity::FibreShear => along(&|a| {
                let traction = sigma * a;
                (traction - a * a.dot(&traction)).norm()
            }),
            Quantity::Pressure => self.pressure[node],
            Quantity::PrincipalMax => principal(sigma)[0].0,
            Quantity::PrincipalMin => principal(sigma)[2].0,
            Quantity::VonMises => von_mises(sigma),
            Quantity::Error => self.node_error[node],
        }
    }

    /// `quantity` at every node.
    pub fn values(&self, quantity: Quantity) -> Vec<f64> {
        (0..self.node_count())
            .map(|node| self.value(quantity, node))
            .collect()
    }
}

/// Values given at the nodes of `solid`, at points embedded in its bricks
/// (a body's surface, [`super::lattice::EmbeddedSurface::points`]):
/// trilinear interpolation over the brick that holds each point. The
/// bricks must be the lattice's cells, in its order, as
/// [`super::lattice::Lattice::solid`] makes them.
pub fn at_points(
    solid: &Solid,
    nodal: &[f64],
    points: &[EmbeddedPoint],
) -> Result<Vec<f64>, StressError> {
    if nodal.len() != solid.node_count() {
        return Err(StressError::WrongLength {
            expected: solid.node_count(),
            found: nodal.len(),
        });
    }
    let elements = solid.elements();
    points
        .iter()
        .enumerate()
        .map(|(index, point)| {
            let element = elements.get(point.cell).ok_or(StressError::UnknownBrick {
                point: index,
                cell: point.cell,
                count: elements.len(),
            })?;
            Ok(element
                .nodes
                .iter()
                .zip(point.weights())
                .map(|(&node, w)| nodal[node] * w)
                .sum())
        })
        .collect()
}

/// The stress at a point of a body's surface whose normal traction is
/// known, read with that traction imposed ([`with_known_normal_traction`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SurfaceStress {
    /// Cauchy stress with its pressure set so that the traction normal to
    /// the surface is the known one, in pascals. Its normal traction is an
    /// input, not a result; its components in the surface (the stress along
    /// a wall, the fibres' stress in a surface layer) are read.
    pub cauchy: Matrix3<f64>,
    /// The pressure that gives the known normal traction, in pascals
    /// (positive in compression).
    pub pressure: f64,
    /// The pressure as recovered, for comparison, in pascals.
    pub recovered_pressure: f64,
}

/// The recovered stress `recovered` at a surface point of unit outward
/// normal `normal` (any length; it is normalised), with its pressure
/// replaced so that the surface's normal traction is the known one: a
/// pressure `pressing` pushing on the surface (pascals, positive pushing
/// in; zero on a free surface, the vein's pressure on its channel's wall,
/// a contact's pressure where it is in contact).
///
/// With `s` the recovered stress's deviator, `σ = s − p I` and
/// `n·σn = −pressing` give `p = s_nn + pressing`. This is the boundary part
/// of the constrained patch recoveries (`wiberg1994-spre`,
/// `rodenas2007-sprc`, `nadal2013-cgfem`) in its simplest form, after
/// R34a (`reports/r34a-traction-recovery.md`, section 4 rank 2 and section
/// 6 step 4): at a cut surface the recovered pressure is spoiled by the
/// ties and the cube-wise volume law while the deviator is not, so the
/// stress in the surface converges this way where the recovered stress does
/// not. It is right only where the normal traction is known (not under
/// friction or an unresolved contact).
pub fn with_known_normal_traction(
    recovered: &Matrix3<f64>,
    normal: &Vector3<f64>,
    pressing: f64,
) -> Option<SurfaceStress> {
    let n = normal
        .try_normalize(0.0)
        .filter(|n| n.iter().all(|v| v.is_finite()))?;
    let recovered_pressure = -recovered.trace() / 3.0;
    let deviator = recovered + Matrix3::identity() * recovered_pressure;
    let pressure = n.dot(&(deviator * n)) + pressing;
    Some(SurfaceStress {
        cauchy: deviator - Matrix3::identity() * pressure,
        pressure,
        recovered_pressure,
    })
}

/// [`with_known_normal_traction`] at points embedded in the bricks of
/// `solid` (a body's surface, [`super::lattice::EmbeddedSurface::points`]):
/// the recovered stress `nodal` interpolated trilinearly over the brick
/// holding each point, with the deformed outward normal `normals[i]` and
/// the known pressure `pressing[i]` of each. The bricks must be the
/// lattice's cells, in its order, as for [`at_points`].
pub fn on_surface(
    solid: &Solid,
    nodal: &NodalStress,
    points: &[EmbeddedPoint],
    normals: &[Vector3<f64>],
    pressing: &[f64],
) -> Result<Vec<SurfaceStress>, StressError> {
    if nodal.cauchy.len() != solid.node_count() {
        return Err(StressError::WrongLength {
            expected: solid.node_count(),
            found: nodal.cauchy.len(),
        });
    }
    for length in [normals.len(), pressing.len()] {
        if length != points.len() {
            return Err(StressError::WrongLength {
                expected: points.len(),
                found: length,
            });
        }
    }
    let elements = solid.elements();
    points
        .iter()
        .enumerate()
        .map(|(index, point)| {
            let element = elements.get(point.cell).ok_or(StressError::UnknownBrick {
                point: index,
                cell: point.cell,
                count: elements.len(),
            })?;
            let recovered: Matrix3<f64> = element
                .nodes
                .iter()
                .zip(point.weights())
                .map(|(&node, w)| nodal.cauchy[node] * w)
                .sum();
            with_known_normal_traction(&recovered, &normals[index], pressing[index])
                .ok_or(StressError::InvalidNormal { point: index })
        })
        .collect()
}

#[cfg(test)]
#[path = "stress_tests.rs"]
mod tests;
