//! The glenohumeral capsule as one membrane (capsule round C1).
//!
//! The capsule's lines ([`crate::capsule`]) stand for a sheet by a few
//! bands, and since defaults round D1 the one factor that scales their
//! cross-sections asks them for more than the whole sleeve could carry
//! (`reports/defaults-d1.md`, section 3.2). Here the capsule is the sheet
//! itself (`moore2010`: a continuous model matched the measured strains,
//! a model of bands did not): triangles between a ring of nodes on the
//! glenoid's rim (carried by the scapula) and a ring beyond the head's
//! articular margin (carried by the humerus), the nodes between them free.
//! In each pose the free nodes are put where the sheet's energy is least,
//! the sheet sliding without friction on the head's sphere, and the forces
//! the sheet then exerts on its two rings (and the head's contact) are its
//! load on the two bones.
//!
//! # The law
//!
//! Each triangle stores, per unit of its reference area, its thickness
//! times the Veronda–Westmann energy measured for capsule tissue
//! (`rainis2012`, `voycheck2010`), as an incompressible sheet in plane
//! stress: with `C` the triangle's in-plane right Cauchy–Green tensor,
//! `λ₃² = 1/det C`, `Ĩ₁ = tr C + 1/det C` and `Ĩ₂ = det C + tr C/det C`,
//!
//! ```text
//! W = C₁ [e^{C₂(Ĩ₁−3)} − 1] − (C₁C₂/2)(Ĩ₂ − 3)
//! ```
//!
//! stretched uniaxially this is the lines' law exactly. Beyond the stretch
//! to which the coefficients were fitted ([`crate::capsule::FITTED_STRETCH`],
//! `Ĩ₁ − 3 = 0.0616`) the exponential is continued by its second-order
//! Taylor polynomial there, not extrapolated (as the lines' stress goes on
//! at its last slope).
//!
//! A sheet under a millimetre or two thick does not carry compression: it
//! wrinkles. The energy is therefore the **relaxed** one of tension-field
//! theory (Pipkin 1986): with `μ₁ ≥ μ₂` the eigenvalues of `C`,
//! - **taut** (`μ₂ ≥ μ₁^{-1/2}`, both principal stresses tensile): `W(C)`;
//! - **wrinkled** (`μ₁ > 1`, `μ₂ < μ₁^{-1/2}`): the uniaxial energy at
//!   `λ₁ = √μ₁`, the stress across the wrinkles zero (for an incompressible
//!   isotropic sheet the stress across `μ₂` vanishes where `λ₂ = λ₃`);
//! - **slack** (`μ₁ ≤ 1`): nothing.
//!
//! The relaxed energy and its gradient are continuous across the three
//! states.
//!
//! # The balance
//!
//! The free nodes are found by Newton's method with a Levenberg–Marquardt
//! shift and a backtracking line search on the energy. Each triangle's
//! second derivative is its gradient's finite difference made positive
//! semi-definite (a slack sheet has no stiffness, and the shift keeps the
//! system solvable). The head's contact is a penalty on each free node's
//! penetration of the sphere, `½ k A (R − |x − c|)²`, with `A` the node's
//! share of the sheet's reference area.

use std::sync::Mutex;

use biomech::joint::{ElementError, ElementKind, ElementLoad, ForceElement, SkeletonState};
use biomech::multibody::{Kinematics, Multibody};
use biomech::tissue::sparse::{BlockMatrix, Held};
use nalgebra::{DVector, Matrix2, Matrix3, SMatrix, SVector, Vector2, Vector3, Vector6};

use crate::capsule::FITTED_STRETCH;
use crate::definition::{CapsuleMembraneDefinition, MembraneTriangleDefinition};
use crate::{ArmError, Body};

/// A Veronda–Westmann sheet: constants and reference thickness.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SheetLaw {
    /// Pascals.
    pub c1: f64,
    pub c2: f64,
    /// Metres.
    pub thickness: f64,
}

/// `Ĩ₁ − 3` of a uniaxial stretch to [`FITTED_STRETCH`].
pub fn fitted_first_invariant() -> f64 {
    FITTED_STRETCH * FITTED_STRETCH + 2.0 / FITTED_STRETCH - 3.0
}

impl SheetLaw {
    /// `e^{C₂x}` up to the fitted `x`, its second-order Taylor polynomial
    /// beyond; with its derivative in `x`.
    fn growth(&self, x: f64) -> (f64, f64) {
        let fitted = fitted_first_invariant();
        if x <= fitted {
            let g = (self.c2 * x).exp();
            return (g, self.c2 * g);
        }
        let g0 = (self.c2 * fitted).exp();
        let d = x - fitted;
        (
            g0 * (1.0 + self.c2 * d + 0.5 * self.c2 * self.c2 * d * d),
            g0 * (self.c2 + self.c2 * self.c2 * d),
        )
    }

    /// Energy per unit reference volume at invariants `i1`, `i2`, with its
    /// derivatives in them.
    fn in_invariants(&self, i1: f64, i2: f64) -> (f64, f64, f64) {
        let (g, dg) = self.growth(i1 - 3.0);
        (
            self.c1 * (g - 1.0) - 0.5 * self.c1 * self.c2 * (i2 - 3.0),
            self.c1 * dg,
            -0.5 * self.c1 * self.c2,
        )
    }

    /// Uniaxial energy per unit reference volume at `μ = λ²`, and its
    /// derivative in `μ`.
    pub fn uniaxial(&self, mu: f64) -> (f64, f64) {
        if mu <= 1.0 {
            return (0.0, 0.0);
        }
        let s = mu.sqrt();
        let i1 = mu + 2.0 / s;
        let i2 = 2.0 * s + 1.0 / mu;
        let (w, w1, w2) = self.in_invariants(i1, i2);
        let di1 = 1.0 - 1.0 / (mu * s);
        let di2 = 1.0 / s - 1.0 / (mu * mu);
        (w, w1 * di1 + w2 * di2)
    }

    /// Nominal (first Piola) stress of a uniaxial stretch `λ`, in pascals:
    /// `dW/dλ`, the lines' law below the fitted stretch.
    pub fn uniaxial_stress(&self, lambda: f64) -> f64 {
        2.0 * lambda * self.uniaxial(lambda * lambda).1
    }

    /// The relaxed energy per unit reference area (J/m²) at the in-plane
    /// tensor `c = (C₁₁, C₁₂, C₂₂)`, with its gradient in `c` (the
    /// off-diagonal entry counted once), and the state.
    pub fn relaxed(&self, c: &Vector3<f64>) -> (f64, Vector3<f64>, SheetState) {
        let tr = c[0] + c[2];
        let det = c[0] * c[2] - c[1] * c[1];
        let half_gap = (0.25 * (c[0] - c[2]).powi(2) + c[1] * c[1]).sqrt();
        let mu1 = 0.5 * tr + half_gap;
        let mu2 = 0.5 * tr - half_gap;
        if mu1 <= 1.0 {
            return (0.0, Vector3::zeros(), SheetState::Slack);
        }
        let t = self.thickness;
        if mu2 >= 1.0 / mu1.sqrt() && det > 0.0 {
            let i1 = tr + 1.0 / det;
            let i2 = det + tr / det;
            let (w, w1, w2) = self.in_invariants(i1, i2);
            let one = Vector3::new(1.0, 0.0, 1.0);
            let ddet = Vector3::new(c[2], -2.0 * c[1], c[0]);
            let di1 = one - ddet / (det * det);
            let di2 = ddet + one / det - ddet * (tr / (det * det));
            return (t * w, (di1 * w1 + di2 * w2) * t, SheetState::Taut);
        }
        // Wrinkled: the uniaxial energy along the larger eigenvalue's
        // direction n, with dμ₁/dc = (n₁², 2 n₁ n₂, n₂²).
        let n = if c[1].abs() > 1e-14 * (c[0].abs() + c[2].abs()) {
            Vector2::new(c[1], mu1 - c[0]).normalize()
        } else if c[0] >= c[2] {
            Vector2::new(1.0, 0.0)
        } else {
            Vector2::new(0.0, 1.0)
        };
        let (w, dw) = self.uniaxial(mu1);
        let dmu = Vector3::new(n[0] * n[0], 2.0 * n[0] * n[1], n[1] * n[1]);
        (t * w, dmu * (t * dw), SheetState::Wrinkled)
    }
}

/// Capsule round C2: a triangle's collagen reinforcement. The tissue's
/// measured law is kept along the fibres and divided by `ratio` across them
/// (`moore2004`, `moore2005`: the tangent modulus along the bands' axis 3.3
/// and 4.8 times that across it):
///
/// ```text
/// W = W_relaxed(C) / ratio + (1 − 1/ratio) · W_uniaxial(a·C·a)
/// ```
///
/// with `a` the fibres' unit direction in the triangle's reference frame and
/// `W_uniaxial` the measured law's uniaxial energy, nought below a fibre
/// stretch of one (fibres carry no compression). Stretched along the fibres
/// with the sheet free across them, the nominal stress is the measured law's
/// exactly; stretched across them, it is that over `ratio`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reinforcement {
    /// The fibres' unit direction in the reference frame `(along, across)`.
    pub direction: Vector2<f64>,
    /// The longitudinal-to-transverse modulus ratio (at least one).
    pub ratio: f64,
}

impl Reinforcement {
    /// The fibre-reinforced energy per unit reference area and its gradient
    /// in `c`, from the isotropic relaxed energy `isotropic` (with its
    /// gradient) and the in-plane tensor `c`.
    fn energy(
        &self,
        law: &SheetLaw,
        c: &Vector3<f64>,
        isotropic: (f64, Vector3<f64>),
    ) -> (f64, Vector3<f64>) {
        let matrix = 1.0 / self.ratio;
        let a = self.direction;
        let mu = a[0] * a[0] * c[0] + 2.0 * a[0] * a[1] * c[1] + a[1] * a[1] * c[2];
        let (w, dw) = law.uniaxial(mu);
        let fibre = (1.0 - matrix) * law.thickness;
        let dmu = Vector3::new(a[0] * a[0], 2.0 * a[0] * a[1], a[1] * a[1]);
        (
            isotropic.0 * matrix + fibre * w,
            isotropic.1 * matrix + dmu * (fibre * dw),
        )
    }
}

/// The state of a triangle of the sheet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SheetState {
    Taut,
    Wrinkled,
    Slack,
}

/// A triangle in its reference shape.
#[derive(Clone, Debug, PartialEq)]
pub struct ReferenceTriangle {
    pub nodes: [usize; 3],
    /// Inverse of the reference edge matrix in the triangle's own frame.
    inverse: Matrix2<f64>,
    /// Reference area, m².
    pub area: f64,
    pub law: SheetLaw,
    /// Capsule round C2: the fibre reinforcement, if any.
    pub reinforcement: Option<Reinforcement>,
}

impl ReferenceTriangle {
    /// The triangle with corners `corners` in the construction shape,
    /// its reference the construction shape scaled by `scale` along the
    /// projection of `meridian` onto its plane, reinforced by `fibre` (a
    /// direction in the construction shape and the modulus ratio) if given.
    /// `None` if degenerate.
    pub fn new(
        nodes: [usize; 3],
        corners: [Vector3<f64>; 3],
        meridian: &Vector3<f64>,
        scale: f64,
        law: SheetLaw,
        fibre: Option<(Vector3<f64>, f64)>,
    ) -> Option<Self> {
        let e1 = corners[1] - corners[0];
        let e2 = corners[2] - corners[0];
        let normal = e1.cross(&e2).try_normalize(1e-18)?;
        let along = (meridian - normal * normal.dot(meridian)).try_normalize(1e-9)?;
        let across = normal.cross(&along);
        // Reference edges in the frame (along, across), stretched along.
        let edge = |e: &Vector3<f64>| Vector2::new(e.dot(&along) * scale, e.dot(&across));
        let (a, b) = (edge(&e1), edge(&e2));
        let reference = Matrix2::new(a[0], b[0], a[1], b[1]);
        let area = 0.5 * reference.determinant().abs();
        if area <= 0.0 || !area.is_finite() {
            return None;
        }
        // The fibres' direction in the reference frame: the construction
        // direction's components, the along one scaled as the edges are.
        let reinforcement = match fibre {
            Some((direction, ratio)) => Some(Reinforcement {
                direction: Vector2::new(direction.dot(&along) * scale, direction.dot(&across))
                    .try_normalize(1e-12)?,
                ratio: ratio.max(1.0),
            }),
            None => None,
        };
        Some(Self {
            nodes,
            inverse: reference.try_inverse()?,
            area,
            law,
            reinforcement,
        })
    }

    /// The in-plane tensor `c` and the deformation's columns at corners `x`.
    fn tensor(&self, x: &[Vector3<f64>; 3]) -> (Vector3<f64>, [Vector3<f64>; 2]) {
        let b = &self.inverse;
        let e = [x[1] - x[0], x[2] - x[0]];
        let f = [
            e[0] * b[(0, 0)] + e[1] * b[(1, 0)],
            e[0] * b[(0, 1)] + e[1] * b[(1, 1)],
        ];
        (
            Vector3::new(f[0].dot(&f[0]), f[0].dot(&f[1]), f[1].dot(&f[1])),
            f,
        )
    }

    /// Energy (J) and its gradient in the three corners (N).
    pub fn energy(&self, x: &[Vector3<f64>; 3]) -> (f64, SVector<f64, 9>, SheetState) {
        let (c, f) = self.tensor(x);
        let (w, wc, state) = self.law.relaxed(&c);
        let (w, wc) = match &self.reinforcement {
            Some(r) => r.energy(&self.law, &c, (w, wc)),
            None => (w, wc),
        };
        // A small isotropic stiffness in every state (REGULARISATION of the
        // tissue's small-strain shear modulus, St Venant–Kirchhoff in the
        // Green strain): a wrinkled or slack sheet otherwise has directions
        // with no stiffness at all, along which its balance cannot settle.
        let k = REGULARISATION * self.law.thickness * self.law.c1 * self.law.c2;
        let w =
            w + k * (0.25 * (c[0] - 1.0).powi(2) + 0.5 * c[1] * c[1] + 0.25 * (c[2] - 1.0).powi(2));
        let wc = wc + Vector3::new(0.5 * (c[0] - 1.0), c[1], 0.5 * (c[2] - 1.0)) * k;
        // dW/df₁ = 2 w₁₁ f₁ + w₁₂ f₂, dW/df₂ = w₁₂ f₁ + 2 w₂₂ f₂.
        let gf = [
            f[0] * (2.0 * wc[0]) + f[1] * wc[1],
            f[0] * wc[1] + f[1] * (2.0 * wc[2]),
        ];
        let b = &self.inverse;
        // f_a = Σ_j B_ja (x_j − x₀): dW/dx_j = Σ_a B_ja gf_a, dW/dx₀ = −Σ.
        let mut gradient = SVector::<f64, 9>::zeros();
        for j in 0..2 {
            let g = gf[0] * b[(j, 0)] + gf[1] * b[(j, 1)];
            for k in 0..3 {
                gradient[3 * (j + 1) + k] += g[k] * self.area;
                gradient[k] -= g[k] * self.area;
            }
        }
        (w * self.area, gradient, state)
    }

    /// Principal stretches `(λ₁, λ₂)` of the sheet's plane at corners `x`.
    pub fn stretches(&self, x: &[Vector3<f64>; 3]) -> (f64, f64) {
        let (c, _) = self.tensor(x);
        let tr = c[0] + c[2];
        let half_gap = (0.25 * (c[0] - c[2]).powi(2) + c[1] * c[1]).sqrt();
        (
            (0.5 * tr + half_gap).max(0.0).sqrt(),
            (0.5 * tr - half_gap).max(0.0).sqrt(),
        )
    }

    /// The second derivative in the corners: the gradient's central
    /// difference, made symmetric and positive semi-definite.
    fn stiffness(&self, x: &[Vector3<f64>; 3]) -> SMatrix<f64, 9, 9> {
        let h = 1e-7;
        let mut k = SMatrix::<f64, 9, 9>::zeros();
        for column in 0..9 {
            let mut plus = *x;
            let mut minus = *x;
            plus[column / 3][column % 3] += h;
            minus[column / 3][column % 3] -= h;
            let difference = (self.energy(&plus).1 - self.energy(&minus).1) / (2.0 * h);
            k.set_column(column, &difference);
        }
        let symmetric = (k + k.transpose()) * 0.5;
        let eigen = symmetric.symmetric_eigen();
        let clamped = eigen.eigenvalues.map(|v| v.max(0.0));
        eigen.eigenvectors
            * SMatrix::<f64, 9, 9>::from_diagonal(&clamped)
            * eigen.eigenvectors.transpose()
    }
}

/// Where a node is held.
#[derive(Clone, Debug, PartialEq)]
enum Binding {
    /// Fixed to a link at a point in its own coordinates.
    Bound { link: usize, local: Vector3<f64> },
    /// Free; its start blends two link-carried points by `share`.
    Free {
        scapula: Vector3<f64>,
        humerus: Vector3<f64>,
        share: f64,
    },
}

/// Below this stored energy (J) the sheet counts as slack and balanced:
/// the forces it can then exert on its bones move them by too little to
/// matter (a joule's hundred-millionth over a degree is under a
/// micronewton-metre).
pub const SLACK_ENERGY: f64 = 1e-8;

/// The smallest Levenberg–Marquardt shift, as a share of the sheet's
/// largest diagonal stiffness.
const MIN_SHIFT: f64 = 1e-5;

/// The regularising stiffness of every triangle, as a share of its law's
/// small-strain shear modulus `C₁C₂` (constructed: its energy at the
/// sheet's working strains is under a thousandth of the tissue's).
pub const REGULARISATION: f64 = 1e-3;

/// Iterations over which a stalled energy is judged.
const STALL_WINDOW: usize = 20;
/// Largest force left on a free node, N, with which a stalled balance is
/// accepted: over the free nodes' levers of about 25 mm it is a
/// ten-thousandth of a newton-metre per node, and its signs scatter.
pub const STALLED_FORCE: f64 = 2e-2;

/// The force left on a free node at balance, as a share of the largest
/// force the sheet puts on a bone.
pub const RELATIVE_TOLERANCE: f64 = 1e-5;

/// Settings of the balance.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BalanceSettings {
    /// Largest force left on a free node at balance, N.
    pub tolerance: f64,
    pub max_iterations: usize,
    /// Relative fall of the energy over [`STALL_WINDOW`] iterations below
    /// which a balance with under [`STALLED_FORCE`] left on its free nodes
    /// has stalled and is accepted (zero: never).
    pub stall_decrease: f64,
}

impl Default for BalanceSettings {
    fn default() -> Self {
        Self {
            tolerance: 2e-3,
            max_iterations: 600,
            stall_decrease: 1e-3,
        }
    }
}

/// The sheet balanced in one pose.
#[derive(Clone, Debug, PartialEq)]
pub struct Balance {
    pub positions: Vec<Vector3<f64>>,
    /// Stored energy, J.
    pub energy: f64,
    /// Newton iterations taken.
    pub iterations: usize,
    /// Largest force left on a free node, N.
    pub residual: f64,
    /// Deepest penetration of a free node into the head's sphere, m.
    pub penetration: f64,
    /// The spatial force on every link (link coordinates).
    pub link_forces: Vec<Vector6<f64>>,
    /// Number of triangles taut, wrinkled and slack.
    pub states: [usize; 3],
}

/// The capsule membrane on an assembled skeleton.
#[derive(Debug)]
pub struct CapsuleMembrane {
    name: String,
    triangles: Vec<ReferenceTriangle>,
    bindings: Vec<Binding>,
    scapula_link: usize,
    humerus_link: usize,
    head_local: Vector3<f64>,
    head_radius: f64,
    /// Each node's contact spring, N/m (zero for a bound node).
    springs: Vec<f64>,
    link_count: usize,
    settings: BalanceSettings,
    /// The last balance's free nodes, for the next one's start.
    warm: Mutex<Option<Vec<Vector3<f64>>>>,
}

impl Clone for CapsuleMembrane {
    fn clone(&self) -> Self {
        Self {
            name: self.name.clone(),
            triangles: self.triangles.clone(),
            bindings: self.bindings.clone(),
            scapula_link: self.scapula_link,
            humerus_link: self.humerus_link,
            head_local: self.head_local,
            head_radius: self.head_radius,
            springs: self.springs.clone(),
            link_count: self.link_count,
            settings: self.settings,
            warm: Mutex::new(None),
        }
    }
}

/// A triangle definition's law.
fn law_of(triangle: &MembraneTriangleDefinition) -> SheetLaw {
    SheetLaw {
        c1: triangle.c1,
        c2: triangle.c2,
        thickness: triangle.thickness,
    }
}

impl CapsuleMembrane {
    /// The membrane of `definition` on the assembled `bodies` of a skeleton
    /// of `link_count` links.
    pub fn new(
        definition: &CapsuleMembraneDefinition,
        bodies: &[Body],
        link_count: usize,
    ) -> Result<Self, ArmError> {
        let body = |name: &str| {
            bodies
                .iter()
                .find(|b| b.name == name)
                .ok_or_else(|| ArmError::UnknownBody {
                    owner: "capsule membrane".into(),
                    body: name.into(),
                })
        };
        let (scapula, humerus) = (body("scapula")?, body("humerus")?);
        let local = |b: &Body, at: &[f64; 3]| Vector3::from(*at) - b.reference_origin;
        let mut bindings = Vec::with_capacity(definition.nodes.len());
        for node in &definition.nodes {
            bindings.push(match node.bound.as_deref() {
                Some(name) => {
                    let b = body(name)?;
                    let at = if name == "humerus" {
                        &node.on_humerus
                    } else {
                        &node.on_scapula
                    };
                    Binding::Bound {
                        link: b.link,
                        local: local(b, at),
                    }
                }
                None => Binding::Free {
                    scapula: local(scapula, &node.on_scapula),
                    humerus: local(humerus, &node.on_humerus),
                    share: node.share,
                },
            });
        }
        let reference: Vec<Vector3<f64>> = definition
            .nodes
            .iter()
            .map(|n| Vector3::from(n.reference))
            .collect();
        let mut triangles = Vec::with_capacity(definition.triangles.len());
        let mut areas = vec![0.0; reference.len()];
        for (index, t) in definition.triangles.iter().enumerate() {
            if t.nodes.iter().any(|&n| n >= reference.len()) {
                return Err(ArmError::Girdle(format!(
                    "capsule membrane triangle {index} names a node beyond the {}",
                    reference.len()
                )));
            }
            let corners = t.nodes.map(|n| reference[n]);
            let triangle = ReferenceTriangle::new(
                t.nodes,
                corners,
                &Vector3::from(t.meridian),
                t.meridian_scale,
                law_of(t),
                t.fibre
                    .as_ref()
                    .map(|f| (Vector3::from(f.direction), f.transverse_ratio)),
            )
            .ok_or_else(|| {
                ArmError::Girdle(format!("capsule membrane triangle {index} is degenerate"))
            })?;
            for &n in &t.nodes {
                areas[n] += triangle.area / 3.0;
            }
            triangles.push(triangle);
        }
        let springs = bindings
            .iter()
            .zip(&areas)
            .map(|(binding, area)| match binding {
                Binding::Free { .. } => definition.contact_stiffness * area,
                Binding::Bound { .. } => 0.0,
            })
            .collect();
        Ok(Self {
            name: "capsule_membrane".into(),
            triangles,
            bindings,
            scapula_link: scapula.link,
            humerus_link: humerus.link,
            head_local: local(humerus, &definition.head_centre),
            head_radius: definition.head_radius,
            springs,
            link_count,
            settings: BalanceSettings::default(),
            warm: Mutex::new(None),
        })
    }

    /// The same membrane balanced with `settings`.
    pub fn with_settings(mut self, settings: BalanceSettings) -> Self {
        self.settings = settings;
        self
    }

    pub fn triangles(&self) -> &[ReferenceTriangle] {
        &self.triangles
    }

    pub fn node_count(&self) -> usize {
        self.bindings.len()
    }

    /// Whether node `node` is fixed to a bone.
    pub fn is_bound(&self, node: usize) -> bool {
        matches!(self.bindings.get(node), Some(Binding::Bound { .. }))
    }

    /// The head's centre in pose `kinematics`.
    fn head(&self, kinematics: &Kinematics) -> Result<Vector3<f64>, ArmError> {
        Ok(kinematics.point(self.humerus_link, &self.head_local)?)
    }

    /// Bound nodes where their bones put them; free nodes at the blend of
    /// their two carried places, pushed out of the head's sphere.
    pub fn start(&self, kinematics: &Kinematics) -> Result<Vec<Vector3<f64>>, ArmError> {
        let head = self.head(kinematics)?;
        self.bindings
            .iter()
            .map(|binding| match binding {
                Binding::Bound { link, local } => Ok(kinematics.point(*link, local)?),
                Binding::Free {
                    scapula,
                    humerus,
                    share,
                } => {
                    let s = kinematics.point(self.scapula_link, scapula)?;
                    let h = kinematics.point(self.humerus_link, humerus)?;
                    let x = s * (1.0 - share) + h * *share;
                    let r = x - head;
                    let outer = self.head_radius + 2e-4;
                    Ok(if r.norm() < outer {
                        head + r.try_normalize(1e-12).unwrap_or(Vector3::x()) * outer
                    } else {
                        x
                    })
                }
            })
            .collect()
    }

    /// Energy, gradient and (optionally) the stiffness of the sheet with its
    /// nodes at `x` and the head's centre at `head`.
    fn assemble(
        &self,
        x: &[Vector3<f64>],
        head: &Vector3<f64>,
        matrix: Option<&mut BlockMatrix>,
    ) -> (f64, Vec<Vector3<f64>>, [usize; 3], f64, f64) {
        let mut energy = 0.0;
        let mut gradient = vec![Vector3::zeros(); x.len()];
        let mut states = [0; 3];
        let mut matrix = matrix;
        if let Some(m) = matrix.as_deref_mut() {
            m.clear();
        }
        for triangle in &self.triangles {
            let corners = triangle.nodes.map(|n| x[n]);
            let (e, g, state) = triangle.energy(&corners);
            states[match state {
                SheetState::Taut => 0,
                SheetState::Wrinkled => 1,
                SheetState::Slack => 2,
            }] += 1;
            energy += e;
            for (corner, &node) in triangle.nodes.iter().enumerate() {
                gradient[node] += g.fixed_rows::<3>(3 * corner).into_owned();
            }
            if let Some(m) = matrix.as_deref_mut() {
                let k = triangle.stiffness(&corners);
                for (a, &row) in triangle.nodes.iter().enumerate() {
                    for (b, &column) in triangle.nodes.iter().enumerate() {
                        let block: Matrix3<f64> = k.fixed_view::<3, 3>(3 * a, 3 * b).into_owned();
                        m.add(row, column, &block);
                    }
                }
            }
        }
        let sheet_scale = matrix.as_deref().map_or(0.0, |m| m.largest_diagonal());
        let mut penetration = 0.0_f64;
        for (node, (p, spring)) in x.iter().zip(&self.springs).enumerate() {
            if *spring == 0.0 {
                continue;
            }
            let r = p - head;
            let distance = r.norm();
            let depth = self.head_radius - distance;
            if depth <= 0.0 || distance == 0.0 {
                continue;
            }
            penetration = penetration.max(depth);
            let n = r / distance;
            energy += 0.5 * spring * depth * depth;
            gradient[node] -= n * (spring * depth);
            if let Some(m) = matrix.as_deref_mut() {
                m.add(node, node, &(n * n.transpose() * *spring));
            }
        }
        (energy, gradient, states, penetration, sheet_scale)
    }

    /// The pattern of the sheet's stiffness.
    fn pattern(&self) -> BlockMatrix {
        let elements: Vec<[usize; 3]> = self.triangles.iter().map(|t| t.nodes).collect();
        BlockMatrix::for_elements(self.bindings.len(), &elements)
    }

    fn held(&self) -> Vec<Held> {
        self.bindings
            .iter()
            .map(|b| match b {
                Binding::Bound { .. } => [true; 3],
                Binding::Free { .. } => [false; 3],
            })
            .collect()
    }

    /// Balances the sheet in pose `kinematics`, from `start` (the free
    /// nodes' places; bound nodes are put where their bones carry them) or
    /// from [`Self::start`].
    pub fn balance(
        &self,
        kinematics: &Kinematics,
        start: Option<&[Vector3<f64>]>,
    ) -> Result<Balance, ArmError> {
        let mut x = self.start(kinematics)?;
        if let Some(previous) = start {
            if previous.len() == x.len() {
                for (node, binding) in self.bindings.iter().enumerate() {
                    if matches!(binding, Binding::Free { .. }) {
                        x[node] = previous[node];
                    }
                }
            }
        }
        let head = self.head(kinematics)?;
        let held = self.held();
        let mut matrix = self.pattern();
        let free_force = |g: &[Vector3<f64>]| -> f64 {
            g.iter()
                .zip(&held)
                .filter(|(_, h)| !h[0])
                .map(|(v, _)| v.amax())
                .fold(0.0, f64::max)
        };
        let dot_free = |a: &[Vector3<f64>], b: &[Vector3<f64>]| -> f64 {
            a.iter()
                .zip(b)
                .zip(&held)
                .filter(|(_, h)| !h[0])
                .map(|((u, v), _)| u.dot(v))
                .sum()
        };
        let mut shift = 1e-3;
        let mut history = [f64::INFINITY; STALL_WINDOW];
        let mut iterations = 0;
        let (mut energy, mut gradient, mut states, mut penetration, _) =
            self.assemble(&x, &head, None);
        let mut residual = free_force(&gradient);
        #[cfg(not(target_arch = "wasm32"))]
        let mut solver: Option<biomech::tissue::direct::DirectSolver> = None;
        // Balanced when the force left on every free node is a small share
        // of the largest the sheet puts on a bone (or below the absolute
        // tolerance), or when the sheet is slack.
        let bound_force = |g: &[Vector3<f64>]| -> f64 {
            g.iter()
                .zip(&held)
                .filter(|(_, h)| h[0])
                .map(|(v, _)| v.norm())
                .fold(0.0, f64::max)
        };
        let tolerance = |g: &[Vector3<f64>]| -> f64 {
            self.settings
                .tolerance
                .max(RELATIVE_TOLERANCE * bound_force(g))
        };
        while residual > tolerance(&gradient) && energy > SLACK_ENERGY {
            // Stalled on the energy: where the sheet is wrinkled or slack
            // its free nodes have next to no stiffness, and the force left
            // on them flickers as triangles change state while the energy
            // no longer falls. A balance whose energy has stopped falling and
            // whose free nodes carry under STALLED_FORCE is accepted.
            if iterations >= STALL_WINDOW
                && residual < STALLED_FORCE
                && history[(iterations - STALL_WINDOW) % STALL_WINDOW] - energy
                    <= self.settings.stall_decrease * energy.abs()
            {
                break;
            }
            if iterations >= self.settings.max_iterations {
                // Out of iterations with the force left on every free node
                // under STALLED_FORCE: accepted, as a stalled balance is.
                if residual < STALLED_FORCE && self.settings.stall_decrease > 0.0 {
                    break;
                }
                return Err(ArmError::Girdle(format!(
                    "the capsule membrane did not balance in {iterations} iterations: {residual:.2e} N \
                     left on a free node"
                )));
            }
            history[iterations % STALL_WINDOW] = energy;
            iterations += 1;
            let (.., sheet_scale) = self.assemble(&x, &head, Some(&mut matrix));
            // The shift is measured against the sheet's stiffness, not the
            // contact's springs: a slack or wrinkled sheet has mechanisms,
            // and a step along them is as long as the shift lets it be.
            let scale = sheet_scale.max(1e-3);
            let rhs: Vec<Vector3<f64>> = gradient.iter().map(|g| -g).collect();
            let mut accepted = false;
            for _ in 0..12 {
                let mut shifted = matrix.clone();
                shifted.add_to_diagonal(shift * scale);
                #[cfg(not(target_arch = "wasm32"))]
                let step = {
                    if solver.is_none() {
                        solver = biomech::tissue::direct::DirectSolver::analyse(&shifted, &held);
                    }
                    solver.as_ref().and_then(|s| s.solve(&shifted, &rhs))
                };
                #[cfg(target_arch = "wasm32")]
                let step = Some(
                    biomech::tissue::sparse::conjugate_gradient(&shifted, &rhs, &held, 1e-10, 5000)
                        .0,
                );
                let Some(mut step) = step else {
                    shift *= 10.0;
                    continue;
                };
                for (s, h) in step.iter_mut().zip(&held) {
                    if h[0] {
                        *s = Vector3::zeros();
                    }
                }
                let slope = dot_free(&gradient, &step);
                let mut t = 1.0;
                for _ in 0..30 {
                    let trial: Vec<Vector3<f64>> =
                        x.iter().zip(&step).map(|(p, s)| p + s * t).collect();
                    let (e, g, st, pen, _) = self.assemble(&trial, &head, None);
                    let r = free_force(&g);
                    let armijo = e <= energy + 1e-4 * t * slope.min(0.0) + 1e-15 * energy.abs();
                    if armijo || r < 0.5 * residual {
                        x = trial;
                        energy = e;
                        gradient = g;
                        states = st;
                        penetration = pen;
                        residual = r;
                        accepted = true;
                        break;
                    }
                    t *= 0.5;
                }
                if accepted {
                    shift = (shift / 3.0).max(MIN_SHIFT);
                    break;
                }
                shift *= 10.0;
            }
            if !accepted {
                return Err(ArmError::Girdle(format!(
                    "the capsule membrane's balance stalled after {iterations} iterations: \
                     {residual:.2e} N left on a free node"
                )));
            }
        }
        // The sheet's pull on its bones: minus the energy's gradient at the
        // bound nodes, and the head's contact through the sphere's centre.
        let mut link_forces = vec![Vector6::zeros(); self.link_count];
        let mut on_head = Vector3::zeros();
        for (node, binding) in self.bindings.iter().enumerate() {
            match binding {
                Binding::Bound { link, .. } => {
                    link_forces[*link] +=
                        kinematics.force_on_link(*link, &(-gradient[node]), &x[node])?;
                }
                Binding::Free { .. } => {
                    let r = x[node] - head;
                    let distance = r.norm();
                    let depth = self.head_radius - distance;
                    if depth > 0.0 && distance > 0.0 {
                        on_head -= r / distance * (self.springs[node] * depth);
                    }
                }
            }
        }
        link_forces[self.humerus_link] +=
            kinematics.force_on_link(self.humerus_link, &on_head, &head)?;
        Ok(Balance {
            positions: x,
            energy,
            iterations,
            residual,
            penetration,
            link_forces,
            states,
        })
    }

    /// The joint forces the balanced sheet exerts in pose `q` (positive
    /// turns a coordinate up), with the balance.
    pub fn joint_forces(
        &self,
        skeleton: &Multibody,
        q: &DVector<f64>,
        start: Option<&[Vector3<f64>]>,
    ) -> Result<(DVector<f64>, Balance), ArmError> {
        let kinematics = skeleton.kinematics(q)?;
        let balance = self.balance(&kinematics, start)?;
        let forces = skeleton.generalized_force(q, &balance.link_forces)?;
        Ok((forces, balance))
    }

    /// Largest principal Green–Lagrange strain of each triangle in a
    /// balance.
    pub fn strains(&self, balance: &Balance) -> Vec<f64> {
        self.triangles
            .iter()
            .map(|t| {
                let (l1, _) = t.stretches(&t.nodes.map(|n| balance.positions[n]));
                0.5 * (l1 * l1 - 1.0)
            })
            .collect()
    }
}

impl ForceElement for CapsuleMembrane {
    fn name(&self) -> &str {
        &self.name
    }

    fn kind(&self) -> ElementKind {
        ElementKind::Ligament
    }

    fn apply(
        &self,
        state: &SkeletonState<'_>,
        forces: &mut [Vector6<f64>],
    ) -> Result<ElementLoad, ElementError> {
        let fail = |error: ArmError| ElementError::Tissue {
            element: self.name.clone(),
            message: error.to_string(),
        };
        let warm = self.warm.lock().ok().and_then(|w| w.clone());
        let balance = match self.balance(state.kinematics, warm.as_deref()) {
            Ok(found) => found,
            // A start from the last pose can lie far from a new one; start
            // again from the bones.
            Err(_) => self.balance(state.kinematics, None).map_err(fail)?,
        };
        for (total, f) in forces.iter_mut().zip(&balance.link_forces) {
            *total += f;
        }
        if let Ok(mut w) = self.warm.lock() {
            *w = Some(balance.positions.clone());
        }
        Ok(ElementLoad {
            energy: balance.energy,
            dissipation: 0.0,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::capsule::veronda_westmann;

    const AB: SheetLaw = SheetLaw {
        c1: 0.36e6,
        c2: 4.6,
        thickness: 1.8e-3,
    };

    #[test]
    fn stretched_uniaxially_the_sheet_follows_the_lines_law() {
        // Below the fitted stretch the lines' tension over a unit area is
        // the sheet's nominal stress (a strip free across its width).
        for lambda in [1.01, 1.05, 1.10, 1.149] {
            let (line, _) = veronda_westmann(AB.c1, AB.c2, 1.0, 1.0, lambda);
            let sheet = AB.uniaxial_stress(lambda);
            assert!(
                (line - sheet).abs() < 1e-9 * line.abs().max(1.0),
                "λ {lambda}: line {line}, sheet {sheet}"
            );
        }
    }

    #[test]
    fn a_strip_stretched_in_its_plane_wrinkles_across_and_carries_the_uniaxial_tension() {
        // A unit square stretched by λ along x and left at 1 across: an
        // incompressible strip would narrow to λ^-1/2, so across it is
        // wrinkled and the energy is the uniaxial one.
        let lambda: f64 = 1.08;
        let c = Vector3::new(lambda * lambda, 0.0, 1.0);
        let (w, _, state) = AB.relaxed(&c);
        assert_eq!(state, SheetState::Taut);
        let narrow = 1.0 / lambda.sqrt();
        let c = Vector3::new(lambda * lambda, 0.0, 0.9 * narrow * narrow);
        let (wrinkled, _, state) = AB.relaxed(&c);
        assert_eq!(state, SheetState::Wrinkled);
        let (uniaxial, _) = AB.uniaxial(lambda * lambda);
        assert!((wrinkled - AB.thickness * uniaxial).abs() < 1e-12);
        // Held at full width it stores more than when free to narrow.
        assert!(w > wrinkled, "{w} {wrinkled}");
        // Shortened every way it is slack.
        let (slack, g, state) = AB.relaxed(&Vector3::new(0.9, 0.01, 0.8));
        assert_eq!(state, SheetState::Slack);
        assert_eq!(slack, 0.0);
        assert_eq!(g, Vector3::zeros());
    }

    #[test]
    fn the_triangles_gradient_is_the_derivative_of_its_energy() -> Result<(), &'static str> {
        let corners = [
            Vector3::new(0.0, 0.0, 0.0),
            Vector3::new(0.004, 0.0, 0.0005),
            Vector3::new(0.001, 0.0035, 0.0),
        ];
        let triangle = ReferenceTriangle::new([0, 1, 2], corners, &Vector3::x(), 0.97, AB, None)
            .ok_or("degenerate")?;
        let reinforced = ReferenceTriangle::new(
            [0, 1, 2],
            corners,
            &Vector3::x(),
            0.97,
            AB,
            Some((Vector3::new(1.0, 0.4, 0.1), 4.8)),
        )
        .ok_or("degenerate")?;
        // Deformed: stretched, sheared and turned out of its plane; and a
        // wrinkled shape.
        for deformed in [
            [
                Vector3::new(0.0, 0.0, 0.0),
                Vector3::new(0.0046, 0.0002, 0.0007),
                Vector3::new(0.0012, 0.0036, 0.0003),
            ],
            [
                Vector3::new(0.0, 0.0, 0.0),
                Vector3::new(0.0044, 0.0, 0.0005),
                Vector3::new(0.001, 0.0028, 0.0),
            ],
        ] {
            for t in [&triangle, &reinforced] {
                let (_, gradient, _) = t.energy(&deformed);
                let h = 1e-9;
                for k in 0..9 {
                    let mut plus = deformed;
                    let mut minus = deformed;
                    plus[k / 3][k % 3] += h;
                    minus[k / 3][k % 3] -= h;
                    let numeric = (t.energy(&plus).0 - t.energy(&minus).0) / (2.0 * h);
                    assert!(
                        (numeric - gradient[k]).abs() < 1e-6 * gradient.amax().max(1e-3),
                        "component {k}: analytic {}, numeric {numeric}",
                        gradient[k]
                    );
                }
            }
        }
        Ok(())
    }

    #[test]
    fn a_reinforced_strip_carries_the_measured_law_along_its_fibres_and_a_share_across(
    ) -> Result<(), &'static str> {
        // A unit right triangle with its fibres along x, stretched by λ
        // along x and free (wrinkled) across: the measured nominal stress;
        // stretched along y with x free: that over the ratio.
        let ratio = 3.3;
        let corners = [Vector3::zeros(), Vector3::x(), Vector3::y()];
        let triangle = ReferenceTriangle::new(
            [0, 1, 2],
            corners,
            &Vector3::x(),
            1.0,
            AB,
            Some((Vector3::x(), ratio)),
        )
        .ok_or("degenerate")?;
        for lambda in [1.02_f64, 1.06, 1.10] {
            let narrow = 0.9 / lambda.sqrt();
            let energy = |l: f64, across: bool| -> f64 {
                let (sx, sy) = if across { (narrow, l) } else { (l, narrow) };
                let x = [
                    Vector3::zeros(),
                    Vector3::new(sx, 0.0, 0.0),
                    Vector3::new(0.0, sy, 0.0),
                ];
                triangle.energy(&x).0 / triangle.area
            };
            let h = 1e-7;
            let along = (energy(lambda + h, false) - energy(lambda - h, false)) / (2.0 * h);
            let across = (energy(lambda + h, true) - energy(lambda - h, true)) / (2.0 * h);
            // Less the regularisation's share (a thousandth of the shear
            // modulus): compared within a per cent.
            let measured = AB.thickness * AB.uniaxial_stress(lambda);
            assert!(
                (along - measured).abs() < 0.01 * measured,
                "λ {lambda}: along {along}, measured {measured}"
            );
            assert!(
                (across - measured / ratio).abs() < 0.01 * measured / ratio + 1e-3 * measured,
                "λ {lambda}: across {across}, expected {}",
                measured / ratio
            );
        }
        Ok(())
    }

    #[test]
    fn beyond_the_fitted_stretch_the_growth_is_continued_smoothly() {
        let x = fitted_first_invariant();
        let below = AB.growth(x - 1e-9);
        let above = AB.growth(x + 1e-9);
        assert!((below.0 - above.0).abs() < 1e-7);
        assert!((below.1 - above.1).abs() < 1e-6);
    }
}
