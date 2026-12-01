//! Skin as a pre-stretched, fibre-reinforced membrane that carries no
//! compression (soft-tissue round ST3; R25a section 3.7, R39a section 1).
//!
//! Skin is about 1.0–1.95 mm thick on the arm (`neumann2018`) and some 130
//! times stiffer in its plane than the fat beneath it (R25a 2.3), so it is a
//! membrane: it carries load in its plane, in tension. Per unit of reference
//! area a triangle stores
//!
//! ```text
//! W = t₀ [ μ/2 (I₁ − 3) + k₁/(2k₂) (exp(k₂ ⟨E⟩²) − 1) ],
//! I₁ = tr C + 1/det C,   E = κ I₁ + (1 − 3κ) I₄ − 1,   I₄ = nᵀ C n,
//! ```
//!
//! with `C` the triangle's 2 × 2 in-plane right Cauchy–Green tensor, the
//! thickness stretch `λ₃² = 1/det C` (the skin is incompressible), `n` the
//! unit fibre direction in the reference plane and `⟨x⟩ = max(x, 0)`. This is
//! the fibre-reinforced law of Gasser, Ogden & Holzapfel (2006, `gasser2006`) with one
//! dispersed family (the "GOH" law of R25a 3.7): a neo-Hookean matrix of
//! shear modulus `μ`, and collagen fibres whose stiffness rises
//! exponentially once they are drawn taut (the toe and the linear region of
//! skin's stress–strain curve). `κ` is the fibres' dispersion: 0 for aligned
//! fibres, 1/3 for no preferred direction.
//!
//! **Tension field.** Skin wrinkles instead of carrying compression (the
//! cubital skin is folded to 0.45–0.57 of its length in flexion, R14h 7.2).
//! The energy used is the relaxed energy of tension-field theory (`steigmann1990`; Pipkin
//! 1986):
//!
//! ```text
//! W_rel(C) = min over P ⪰ 0 of W(C + P),
//! ```
//!
//! the least energy of a material whose length in every direction is at
//! least the mean surface's: wrinkles let the material be longer than the
//! surface it spans. Three states result ([`MembraneState`]): *taut*
//! (`P = 0`, the stress `∂W/∂C` is positive semi-definite), *wrinkled*
//! (`P = d dᵀ` of rank one, along the direction whose stress would be
//! compressive) and *slack* (`C ⪯ I`: the material is shorter than its
//! natural length in every direction, and stores nothing). The relaxed
//! stress is the stress at the minimiser, which is never compressive; its
//! derivative in the wrinkled state follows from the minimiser's implicit
//! dependence on `C`.
//!
//! **Pre-stretch.** Skin in the body is stretched beyond its unloaded size.
//! A triangle may be built stretched by `λ_f` along its fibres and `λ_x`
//! across them: its reference (stress-free) shape is then the built shape
//! shortened by `1/λ_f` and `1/λ_x` along those directions, and its
//! reference thickness the built one times `λ_f λ_x` (incompressible).

use nalgebra::{Matrix2, Matrix3, SMatrix, SVector, Vector2, Vector3};

use super::material::MaterialError;
use super::solid::{Curvature, SolidError};
use super::sparse::BlockMatrix;
use super::system::EnergyTerm;

/// The skin's matrix shear modulus `μ`, in pascals: 40 kPa (derived; range
/// 19–60). Three times it is the in-plane modulus across the stiff axis,
/// about 130 kPa in two independent leads (`khatyr2004` E₂, 63 people;
/// `diridollou2000`, 10 men); `hendriks2003`/`hendriks2004`'s dermis values
/// (19–59 kPa) bracket it (R39a 1.2 and table 4, row 8).
pub const SKIN_SHEAR_MODULUS: f64 = 40.0e3;
/// The fibres' stiffness `k₁`, in pascals: 30 kPa (derived; range 5–130).
/// `(E₁ − E₂)/4` for the small-strain anisotropy 1.93 of the wave
/// measurements (`liang2010`, `kirby2022`), not from `lakhani2021`, so that
/// its moduli stay a check (R39a 1.2, B3).
pub const SKIN_FIBRE_K1: f64 = 30.0e3;
/// The fibres' stiffening exponent `k₂`: 7.4 (derived; range 5–10.6), so
/// that the uniaxial fibre tangent reaches the ex vivo 76 MPa at a stretch of
/// 1.3 with `k₁` above (R39a B3; `niannaidh2012`).
pub const SKIN_FIBRE_K2: f64 = 7.4;
/// The fibres' dispersion `κ`: 0.14 (measured ex vivo, range 0.10–0.17;
/// `niannaidh2012b`, back skin of 12 donors).
pub const SKIN_DISPERSION: f64 = 0.14;
/// The skin's pre-stretch along its fibres and across them: 1.08 and 1.05
/// (soft-tissue round ST4; R47a 1.3's middle bracket). The magnitudes are
/// judged (R14h section 4's composite, range 1.02–1.12; no arm excision
/// study by direction exists). The split is turned from ST3's 1.05 / 1.08
/// so that the larger stretch lies along the fibres, as the direction data
/// say: excised skin shrinks more along Langer's lines than across them
/// (Ridge & Wright, 9 % against 5 %, `ridge1966`, second-hand; Langer's
/// ellipses), and on the forearm Langer's lines follow the stiff fibre
/// direction (`lakhani2021`). Judged pending Ridge & Wright's full text.
/// With R39a's constants it holds 28.8 N/m along the fibres and 18.8 N/m
/// across (R47a A); the tension leads span 5.6–130 N/m (`flynn2011`,
/// `flynn2011b`, `diridollou2000`, abstracts). The two other brackets are
/// [`SKIN_PRESTRETCH_LOW`] and [`SKIN_PRESTRETCH_HIGH`].
pub const SKIN_PRESTRETCH: (f64, f64) = (1.08, 1.05);
/// R47a 1.3's low bracket: equibiaxial 1.021, about `flynn2011`'s mean
/// tension (7.7 N/m; lead).
pub const SKIN_PRESTRETCH_LOW: (f64, f64) = (1.021, 1.021);
/// R47a 1.3's high bracket: Ridge & Wright's retraction along and across
/// Langer's lines, 1.10 / 1.05 (35 / 21 N/m; second-hand).
pub const SKIN_PRESTRETCH_HIGH: (f64, f64) = (1.10, 1.05);

/// The pre-stretch bracket named `name` (`low`, `mid`, `high` or
/// `unstretched`), for the measurements' sensitivity runs; `None` for any
/// other name.
pub fn prestretch_bracket(name: &str) -> Option<(f64, f64)> {
    match name {
        "low" => Some(SKIN_PRESTRETCH_LOW),
        "mid" => Some(SKIN_PRESTRETCH),
        "high" => Some(SKIN_PRESTRETCH_HIGH),
        "unstretched" => Some((1.0, 1.0)),
        _ => None,
    }
}

/// The skin's law, apart from its thickness (which varies by site and is
/// held by each triangle).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SkinLaw {
    /// Matrix shear modulus `μ`, in pascals.
    pub shear_modulus: f64,
    /// Fibre stiffness `k₁`, in pascals.
    pub k1: f64,
    /// Fibre stiffening exponent `k₂`.
    pub k2: f64,
    /// Fibre dispersion `κ` (0 aligned, 1/3 isotropic).
    pub dispersion: f64,
}

/// The arm's skin law of R39a: `μ` 40 kPa, `k₁` 30 kPa, `k₂` 7.4, `κ` 0.14.
pub const ARM_SKIN: SkinLaw = SkinLaw {
    shear_modulus: SKIN_SHEAR_MODULUS,
    k1: SKIN_FIBRE_K1,
    k2: SKIN_FIBRE_K2,
    dispersion: SKIN_DISPERSION,
};

/// Which part of tension-field theory a triangle is in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MembraneState {
    /// Stretched in every direction it carries stress: the law as written.
    Taut,
    /// Wrinkled along one direction: tension along the other only.
    Wrinkled,
    /// Shorter than its natural length in every direction: no stress.
    Slack,
}

/// The energy per unit reference area and unit thickness at in-plane tensor
/// `c = (C₁₁, C₁₂, C₂₂)`, with its gradient and second derivative in `c`.
#[derive(Clone, Copy, Debug)]
pub struct InPlane {
    pub energy: f64,
    pub gradient: Vector3<f64>,
    pub hessian: Matrix3<f64>,
    pub state: MembraneState,
}

/// `q` with `q · c = nᵀ C n` for a unit direction `n`.
pub fn direction_voigt(n: &Vector2<f64>) -> Vector3<f64> {
    Vector3::new(n[0] * n[0], 2.0 * n[0] * n[1], n[1] * n[1])
}

/// The symmetric tensor whose entries `c` holds as `(C₁₁, C₁₂, C₂₂)`.
fn tensor(c: &Vector3<f64>) -> Matrix2<f64> {
    Matrix2::new(c[0], c[1], c[1], c[2])
}

/// The tensor `∂W/∂C` from the gradient `g = ∂W/∂c` (the off-diagonal
/// entry of `c` stands for both of the tensor's).
fn stress_tensor(g: &Vector3<f64>) -> Matrix2<f64> {
    Matrix2::new(g[0], 0.5 * g[1], 0.5 * g[1], g[2])
}

/// The rank-one tensor `d dᵀ` as `c`.
fn outer_voigt(d: &Vector2<f64>) -> Vector3<f64> {
    Vector3::new(d[0] * d[0], d[0] * d[1], d[1] * d[1])
}

/// `∂(d dᵀ as c)/∂d`, 3 × 2.
fn outer_jacobian(d: &Vector2<f64>) -> SMatrix<f64, 3, 2> {
    SMatrix::<f64, 3, 2>::new(2.0 * d[0], 0.0, d[1], d[0], 0.0, 2.0 * d[1])
}

/// Relative size below which a stress eigenvalue counts as zero.
const STRESS_TOLERANCE: f64 = 1e-12;
/// Iterations allowed to find the wrinkled state's minimiser.
const WRINKLE_ITERATIONS: usize = 60;

impl SkinLaw {
    /// The law as written (no relaxation), per unit thickness: energy,
    /// gradient and second derivative in `c`, with `q` the fibre direction
    /// ([`direction_voigt`]). `None` where `det C ≤ 0`.
    pub fn taut(
        &self,
        c: &Vector3<f64>,
        q: &Vector3<f64>,
    ) -> Option<(f64, Vector3<f64>, Matrix3<f64>)> {
        let d = c[0] * c[2] - c[1] * c[1];
        if d.is_nan() || d <= 0.0 {
            return None;
        }
        let dd = Vector3::new(c[2], -2.0 * c[1], c[0]);
        let mut d2d = Matrix3::zeros();
        d2d[(0, 2)] = 1.0;
        d2d[(2, 0)] = 1.0;
        d2d[(1, 1)] = -2.0;
        // I₁ = tr C + 1/det C.
        let i1 = c[0] + c[2] + 1.0 / d;
        let g1 = Vector3::new(1.0, 0.0, 1.0) - dd / (d * d);
        let h1 = dd * dd.transpose() * (2.0 / (d * d * d)) - d2d / (d * d);
        let half = 0.5 * self.shear_modulus;
        let mut energy = half * (i1 - 3.0);
        let mut gradient = g1 * half;
        let mut hessian = h1 * half;
        let kappa = self.dispersion;
        let e = kappa * i1 + (1.0 - 3.0 * kappa) * q.dot(c) - 1.0;
        if e > 0.0 {
            let ge = g1 * kappa + q * (1.0 - 3.0 * kappa);
            let he = h1 * kappa;
            let exponential = (self.k2 * e * e).exp();
            let f = self.k1 / (2.0 * self.k2) * (exponential - 1.0);
            let f1 = self.k1 * e * exponential;
            let f2 = self.k1 * (1.0 + 2.0 * self.k2 * e * e) * exponential;
            energy += f;
            gradient += ge * f1;
            hessian += he * f1 + ge * ge.transpose() * f2;
        }
        Some((energy, gradient, hessian))
    }

    /// The relaxed (tension-field) law per unit thickness at `c` with fibre
    /// direction `q`: see the module description. `None` where `det C ≤ 0`
    /// or the wrinkled state's minimiser is not found.
    pub fn relaxed(&self, c: &Vector3<f64>, q: &Vector3<f64>) -> Option<InPlane> {
        let (energy, gradient, hessian) = self.taut(c, q)?;
        let scale = self.shear_modulus.max(self.k1);
        let stress = stress_tensor(&gradient);
        let eigen = stress.symmetric_eigen();
        let (low, high) = if eigen.eigenvalues[0] <= eigen.eigenvalues[1] {
            (0, 1)
        } else {
            (1, 0)
        };
        if eigen.eigenvalues[low] >= -STRESS_TOLERANCE * scale {
            return Some(InPlane {
                energy,
                gradient,
                hessian,
                state: MembraneState::Taut,
            });
        }
        // Slack: the material is shorter than its natural length (C = I,
        // where W and its gradient vanish) in every direction.
        let strain = tensor(c).symmetric_eigen();
        if strain.eigenvalues.iter().all(|&value| value <= 1.0) {
            return Some(InPlane {
                energy: 0.0,
                gradient: Vector3::zeros(),
                hessian: Matrix3::zeros(),
                state: MembraneState::Slack,
            });
        }
        let _ = high;
        let wrinkled = self.wrinkle(c, q, eigen.eigenvectors.column(low).into_owned())?;
        Some(wrinkled)
    }

    /// The wrinkled state: the `d` minimising `φ(d) = W(C + d dᵀ)`, started
    /// along `m` (the direction of the compressive stress), with the relaxed
    /// energy, its gradient (the stress there) and its second derivative.
    fn wrinkle(&self, c: &Vector3<f64>, q: &Vector3<f64>, m: Vector2<f64>) -> Option<InPlane> {
        let scale = self.shear_modulus.max(self.k1);
        // First along m alone: h(a) = W(C + a m mᵀ) is convex near its
        // minimum; its slope at a is mᵀ G(C + a m mᵀ) m.
        let mm = outer_voigt(&m);
        let slope = |a: f64| -> Option<f64> {
            let (_, g, _) = self.taut(&(c + mm * a), q)?;
            Some(m.dot(&(stress_tensor(&g) * m)))
        };
        let mut low = 0.0;
        let mut high = 1.0;
        while slope(high)? < 0.0 {
            low = high;
            high *= 2.0;
            if high > 1e6 {
                return None;
            }
        }
        for _ in 0..80 {
            let middle = 0.5 * (low + high);
            if slope(middle)? < 0.0 {
                low = middle;
            } else {
                high = middle;
            }
        }
        let mut d = m * (0.5 * (low + high)).sqrt();
        // Then Newton on d over both directions, with backtracking on φ.
        // φ, its gradient and second derivative in d, and W's gradient and
        // second derivative in c at C + d dᵀ.
        type Probe = (f64, Vector2<f64>, Matrix2<f64>, Vector3<f64>, Matrix3<f64>);
        let phi = |d: &Vector2<f64>| -> Option<Probe> {
            let (w, g, h) = self.taut(&(c + outer_voigt(d)), q)?;
            let j = outer_jacobian(d);
            let gradient = j.transpose() * g;
            let hessian = j.transpose() * h * j + stress_tensor(&g) * 2.0;
            Some((w, gradient, hessian, g, h))
        };
        let mut current = phi(&d)?;
        for _ in 0..WRINKLE_ITERATIONS {
            let (w, gradient, hessian, _, _) = current;
            if gradient.norm() <= 1e-13 * scale * (1.0 + d.norm()) {
                break;
            }
            let step = match hessian.cholesky() {
                Some(factor) => -factor.solve(&gradient),
                None => -gradient / scale,
            };
            let mut length = 1.0;
            let mut accepted = None;
            for _ in 0..40 {
                let trial = d + step * length;
                if let Some(next) = phi(&trial) {
                    if next.0 <= w + 1e-4 * length * gradient.dot(&step) || next.0 <= w {
                        accepted = Some((trial, next));
                        break;
                    }
                }
                length *= 0.5;
            }
            let Some((trial, next)) = accepted else {
                break;
            };
            d = trial;
            current = next;
        }
        let (w, _, hessian_d, g, h) = current;
        // The other stress eigenvalue must be tension, or the state is
        // really slack (handled before) or the search failed.
        let stress = stress_tensor(&g);
        if stress.symmetric_eigen().eigenvalues.max() < -STRESS_TOLERANCE * scale {
            return None;
        }
        // ∂d/∂c = −(∇²φ)⁻¹ Jᵀ H, so the relaxed second derivative is
        // H − H J (∇²φ)⁻¹ Jᵀ H.
        let j = outer_jacobian(&d);
        let inverse = hessian_d.try_inverse()?;
        let hessian = h - h * j * inverse * j.transpose() * h;
        Some(InPlane {
            energy: w,
            gradient: g,
            hessian: (hessian + hessian.transpose()) * 0.5,
            state: MembraneState::Wrinkled,
        })
    }
}

/// One triangle of skin on three nodes.
#[derive(Clone, Debug, PartialEq)]
pub struct SkinTriangle {
    /// The nodes at its corners.
    pub nodes: [usize; 3],
    /// Inverse of the reference edge matrix in the triangle's own frame,
    /// whose first axis is the fibre direction: `F = [e₁ e₂] B`.
    pub inverse: Matrix2<f64>,
    /// Reference area, in square metres.
    pub area: f64,
    /// Reference thickness `t₀`, in metres.
    pub thickness: f64,
}

impl SkinTriangle {
    /// The triangle on `nodes` built at `corners` (metres) with built
    /// thickness `thickness` (the thickness measured in the body), its
    /// fibres along the projection of `fibre` onto its plane, and built
    /// stretched by `prestretch = (λ_f, λ_x)` along and across its fibres.
    /// `None` for a degenerate triangle or a fibre square to its plane.
    pub fn new(
        corners: [Vector3<f64>; 3],
        nodes: [usize; 3],
        fibre: &Vector3<f64>,
        prestretch: (f64, f64),
        thickness: f64,
    ) -> Option<Self> {
        let e1 = corners[1] - corners[0];
        let e2 = corners[2] - corners[0];
        let normal = e1.cross(&e2).try_normalize(1e-18)?;
        let u = (fibre - normal * normal.dot(fibre)).try_normalize(1e-6)?;
        let v = normal.cross(&u);
        let (along, across) = prestretch;
        if !(along > 0.0 && across > 0.0 && thickness > 0.0) {
            return None;
        }
        // Built edges in the (fibre, cross) frame, then shortened to the
        // reference shape.
        let reference = Matrix2::new(
            e1.dot(&u) / along,
            e2.dot(&u) / along,
            e1.dot(&v) / across,
            e2.dot(&v) / across,
        );
        let area = 0.5 * reference.determinant().abs();
        if area <= 0.0 || !area.is_finite() {
            return None;
        }
        Some(Self {
            nodes,
            inverse: reference.try_inverse()?,
            area,
            thickness: thickness * along * across,
        })
    }

    /// The in-plane tensor `c` at node positions `x` (with `offset` added
    /// to every node number), and the triangle's `F` columns.
    fn deformation(
        &self,
        x: &[Vector3<f64>],
        offset: usize,
    ) -> ([Vector3<f64>; 2], Vector3<f64>, [Vector3<f64>; 2]) {
        let p0 = x[self.nodes[0] + offset];
        let e = [
            x[self.nodes[1] + offset] - p0,
            x[self.nodes[2] + offset] - p0,
        ];
        let b = &self.inverse;
        let f = [
            e[0] * b[(0, 0)] + e[1] * b[(1, 0)],
            e[0] * b[(0, 1)] + e[1] * b[(1, 1)],
        ];
        let c = Vector3::new(f[0].dot(&f[0]), f[0].dot(&f[1]), f[1].dot(&f[1]));
        (f, c, e)
    }
}

/// One triangle's energy and its derivatives in its three corners'
/// positions (stacked), with its state.
#[derive(Clone, Debug)]
pub struct SkinResponse {
    pub energy: f64,
    pub gradient: SVector<f64, 9>,
    pub hessian: SMatrix<f64, 9, 9>,
    pub state: MembraneState,
}

/// The fibre direction in every triangle's own frame: its first axis.
const ALONG_FRAME: Vector3<f64> = Vector3::new(1.0, 0.0, 0.0);

/// A sheet of skin: its law and triangles, numbered in one body's nodes.
#[derive(Clone, Debug, PartialEq)]
pub struct SkinSheet {
    pub law: SkinLaw,
    pub triangles: Vec<SkinTriangle>,
}

impl SkinSheet {
    /// One triangle's response at node positions `x` (body's numbering plus
    /// `offset`).
    pub fn triangle(
        &self,
        triangle: &SkinTriangle,
        x: &[Vector3<f64>],
        offset: usize,
    ) -> Option<SkinResponse> {
        let (f, c, _) = triangle.deformation(x, offset);
        let law = self.law.relaxed(&c, &ALONG_FRAME)?;
        let (wc, wcc) = (law.gradient, law.hessian);
        let mut j = SMatrix::<f64, 3, 6>::zeros();
        for k in 0..3 {
            j[(0, k)] = 2.0 * f[0][k];
            j[(1, k)] = f[1][k];
            j[(1, 3 + k)] = f[0][k];
            j[(2, 3 + k)] = 2.0 * f[1][k];
        }
        let gradient_f = j.transpose() * wc;
        let mut hessian_f = j.transpose() * wcc * j;
        let identity = Matrix3::<f64>::identity();
        let mut add_block = |row: usize, column: usize, block: Matrix3<f64>| {
            let mut view = hessian_f.fixed_view_mut::<3, 3>(3 * row, 3 * column);
            view += block;
        };
        add_block(0, 0, identity * (2.0 * wc[0]));
        add_block(0, 1, identity * wc[1]);
        add_block(1, 0, identity * wc[1]);
        add_block(1, 1, identity * (2.0 * wc[2]));
        let b = &triangle.inverse;
        let mut map = SMatrix::<f64, 6, 9>::zeros();
        for a in 0..2 {
            for jj in 0..2 {
                let share = b[(jj, a)];
                for k in 0..3 {
                    map[(3 * a + k, 3 * (jj + 1) + k)] += share;
                    map[(3 * a + k, k)] -= share;
                }
            }
        }
        let scale = triangle.area * triangle.thickness;
        Some(SkinResponse {
            energy: law.energy * scale,
            gradient: map.transpose() * gradient_f * scale,
            hessian: map.transpose() * hessian_f * map * scale,
            state: law.state,
        })
    }

    /// The sheet's energy at `x` (its own numbering), in joules.
    pub fn energy(&self, x: &[Vector3<f64>]) -> Option<f64> {
        self.triangles
            .iter()
            .map(|t| self.triangle(t, x, 0).map(|r| r.energy))
            .sum()
    }

    /// The membrane tension (N/m) of each triangle at `x`: the larger and
    /// smaller principal Cauchy stress times the present thickness, and the
    /// state.
    pub fn tensions(&self, x: &[Vector3<f64>]) -> Vec<Option<(f64, f64, MembraneState)>> {
        self.triangles
            .iter()
            .map(|t| {
                let (_, c, _) = t.deformation(x, 0);
                let law = self.law.relaxed(&c, &ALONG_FRAME)?;
                // Second Piola–Kirchhoff S = 2 ∂W/∂C (per unit reference
                // thickness); the membrane force per present length is
                // t₀ F S Fᵀ / (λ₁λ₂), whose eigenvalues are those of
                // t₀ S C / det(F) in the plane.
                let s = stress_tensor(&law.gradient) * 2.0;
                let cc = tensor(&c);
                let jacobian = cc.determinant().sqrt();
                let m = s * cc * (t.thickness / jacobian);
                let trace = m.trace();
                let det = m.determinant();
                let disc = (0.25 * trace * trace - det).max(0.0).sqrt();
                Some((0.5 * trace + disc, 0.5 * trace - disc, law.state))
            })
            .collect()
    }

    /// The reference area of the sheet, in square metres.
    pub fn area(&self) -> f64 {
        self.triangles.iter().map(|t| t.area).sum()
    }

    /// The sheet as a term of a system in which its first node is `offset`.
    pub fn term(&self, offset: usize) -> SkinTerm<'_> {
        SkinTerm {
            sheet: self,
            offset,
        }
    }

    /// Adds the sheet's energy at `x` to `gradient` and `stiffness`, its
    /// nodes numbered from `offset`.
    pub fn accumulate(
        &self,
        x: &[Vector3<f64>],
        offset: usize,
        gradient: &mut [Vector3<f64>],
        mut stiffness: Option<&mut BlockMatrix>,
        curvature: Curvature,
    ) -> Result<f64, SolidError> {
        let mut energy = 0.0;
        for (index, triangle) in self.triangles.iter().enumerate() {
            if let Some(&node) = triangle
                .nodes
                .iter()
                .find(|&&node| node + offset >= x.len())
            {
                return Err(SolidError::WrongLength {
                    expected: node + offset + 1,
                    found: x.len(),
                });
            }
            let response = self
                .triangle(triangle, x, offset)
                .ok_or(SolidError::Deformation {
                    element: index,
                    source: MaterialError::Inverted(0.0),
                })?;
            energy += response.energy;
            for corner in 0..3 {
                gradient[triangle.nodes[corner] + offset] +=
                    response.gradient.fixed_rows::<3>(3 * corner).into_owned();
            }
            let Some(matrix) = stiffness.as_deref_mut() else {
                continue;
            };
            let hessian = match curvature {
                Curvature::Exact => response.hessian,
                Curvature::Positive => {
                    let eigen = response.hessian.symmetric_eigen();
                    let clamped = eigen.eigenvalues.map(|value| value.max(0.0));
                    eigen.eigenvectors
                        * SMatrix::<f64, 9, 9>::from_diagonal(&clamped)
                        * eigen.eigenvectors.transpose()
                }
            };
            for a in 0..3 {
                for b in 0..3 {
                    let block: Matrix3<f64> = hessian.fixed_view::<3, 3>(3 * a, 3 * b).into_owned();
                    matrix.add(
                        triangle.nodes[a] + offset,
                        triangle.nodes[b] + offset,
                        &block,
                    );
                }
            }
        }
        Ok(energy)
    }
}

/// A [`SkinSheet`] in a system's numbering of nodes.
pub struct SkinTerm<'a> {
    pub sheet: &'a SkinSheet,
    pub offset: usize,
}

impl EnergyTerm for SkinTerm<'_> {
    fn accumulate(
        &self,
        x: &[Vector3<f64>],
        gradient: &mut [Vector3<f64>],
        stiffness: Option<&mut BlockMatrix>,
        curvature: Curvature,
    ) -> Result<f64, SolidError> {
        self.sheet
            .accumulate(x, self.offset, gradient, stiffness, curvature)
    }

    fn couplings(&self) -> Vec<[usize; 8]> {
        self.sheet
            .triangles
            .iter()
            .map(|t| {
                let n = t.nodes.map(|node| node + self.offset);
                [n[0], n[1], n[2], n[0], n[1], n[2], n[0], n[1]]
            })
            .collect()
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests;
