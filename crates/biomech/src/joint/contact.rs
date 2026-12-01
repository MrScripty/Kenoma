//! Contact between two cartilage-covered joint surfaces as an elastic
//! foundation.
//!
//! The two cartilage layers are replaced by a bed of independent springs.
//! Where the undeformed surfaces would overlap by a depth `d`, the springs
//! are compressed by `d` and push back with the pressure
//!
//! ```text
//! p = S d / h                 (small strain)
//! p = −S ln(1 − d / h)        (large strain)
//! p = A (e^{B d / h} − 1)     (strain-stiffening, exponent B, scale A)
//! S = (1 − ν) E / ((1 + ν)(1 − 2ν))
//! ```
//!
//! with `E` and `ν` Young's modulus and Poisson's ratio of cartilage and `h`
//! the combined thickness of the two layers. `S` is the stiffness of a thin
//! layer that cannot spread sideways. The first two are equations 1 and 2 of
//! Bei & Fregly (2004), the form Rahman, Cil & Stylianou (2018) use for the
//! elbow (registry ids `bei2004`, `rahman2018mcl`). The third (joint round
//! J22, R51a) is a Fung-type law: it stiffens by `e^{B Δx}` over a strain
//! step `Δx`, as cartilage pressed within a second does
//! (`robinson2016cartilage`), and its slope at zero depth is `A B / h`; with
//! `A = S / B` that is the other two laws' `S / h`.
//!
//! One surface of the pair is a smooth analytic surface fixed to one link
//! ([`ArticularSurface`]); the other is a patch of points with areas fixed to
//! another link. The depth of a patch point is minus its **gap**, a smooth
//! function of the point's position relative to the analytic surface that is
//! positive outside it and equals the distance to it close to the surface.
//! The force on a point is `p A ∇gap`, which is exactly minus the gradient
//! of the stored energy `A u(d)` with `u' = p`, so contact is conservative:
//! no energy appears or disappears as the surfaces slide (friction is left
//! out, as in the models cited).
//!
//! A viscous pressure proportional to the speed of approach may be added. It
//! is engaged in proportion to depth up to a small depth, like the contact
//! damping of the multibody models cited, and the total pressure is never
//! negative (the surfaces do not stick).

use nalgebra::{Vector3, Vector6};

use super::flank::Flank;
use super::layers::Layers;
use super::{add_wrench, ElementError, ElementKind, ElementLoad, ForceElement, SkeletonState};

/// A profile `r(s)`: radius as a polynomial of position along an axis.
///
/// `r = Σ cₖ uᵏ` with `u = (s − centre) / half_width`. The polynomial is
/// used for `|u| ≤ 1`. Beyond each end the profile continues:
///
/// - with `ramp` zero, as a straight line with the slope it has there, so
///   radius and slope are continuous but the second derivative drops to zero
///   at the end (a step);
/// - with `ramp` > 0, as a curvature ramp: over a distance `ramp` beyond the
///   end the second derivative falls linearly from its value at the end to
///   zero, and the profile then runs straight on. Radius, slope and second
///   derivative are then all continuous (C²). With `x` the distance past the
///   end and `l = ramp`, `r = r₀ + r₁ x + r₂ (x²/2 − x³/(6 l))` for `x ≤ l`.
#[derive(Clone, Debug, PartialEq)]
pub struct Profile {
    pub centre: f64,
    pub half_width: f64,
    pub coefficients: Vec<f64>,
    /// Length of the curvature ramp beyond each end, in the units of `s`;
    /// zero for the straight continuation.
    pub ramp: f64,
}

impl Profile {
    /// Radius and its first and second derivative with respect to `s`.
    pub fn at(&self, s: f64) -> (f64, f64, f64) {
        let raw = (s - self.centre) / self.half_width;
        let u = raw.clamp(-1.0, 1.0);
        let (mut r, mut d1, mut d2) = (0.0, 0.0, 0.0);
        // Horner's rule carried through two derivatives.
        for &c in self.coefficients.iter().rev() {
            d2 = d2 * u + 2.0 * d1;
            d1 = d1 * u + r;
            r = r * u + c;
        }
        if raw == u {
            (
                r,
                d1 / self.half_width,
                d2 / (self.half_width * self.half_width),
            )
        } else if self.ramp > 0.0 {
            let (r1, r2) = (
                d1 / self.half_width,
                d2 / (self.half_width * self.half_width),
            );
            // Signed distance past the end, and the side (+1 beyond the
            // upper end, −1 beyond the lower one).
            let (x, side) = ((raw - u) * self.half_width, u.signum());
            let l = self.ramp;
            if x.abs() < l {
                (
                    r + r1 * x + r2 * (0.5 * x * x - side * x * x * x / (6.0 * l)),
                    r1 + r2 * (x - side * 0.5 * x * x / l),
                    r2 * (1.0 - side * x / l),
                )
            } else {
                // The ramp's end, then straight on.
                let at = side * l;
                let (r_end, slope_end) = (r + r1 * at + r2 * l * l / 3.0, r1 + side * r2 * 0.5 * l);
                (r_end + slope_end * (x - at), slope_end, 0.0)
            }
        } else {
            (r + d1 * (raw - u), d1 / self.half_width, 0.0)
        }
    }

    /// First and last position along the axis the polynomial is used for.
    pub fn range(&self) -> (f64, f64) {
        (self.centre - self.half_width, self.centre + self.half_width)
    }
}

/// A surface swept by turning a profile about an axis.
#[derive(Clone, Debug, PartialEq)]
pub struct Revolution {
    /// A point on the axis; positions along the axis are measured from it.
    pub point: Vector3<f64>,
    /// Unit vector along the axis.
    pub axis: Vector3<f64>,
    pub profile: Profile,
    /// An angle-dependent flank beyond one end of the profile (joint round
    /// 8); absent, the surface is the profile turned about the axis.
    pub flank: Option<Flank>,
}

/// A smooth joint surface fixed to a link, bounding a solid.
#[derive(Clone, Debug, PartialEq)]
pub enum ArticularSurface {
    /// A ball: the solid is inside.
    Sphere { centre: Vector3<f64>, radius: f64 },
    /// A flat face: the solid is on the side opposite to the unit `normal`.
    Plane {
        point: Vector3<f64>,
        normal: Vector3<f64>,
    },
    /// A solid of revolution: the solid is inside the profile.
    Revolution(Revolution),
}

impl ArticularSurface {
    /// The gap of `x` (in the surface's frame) and its gradient: positive
    /// outside the solid, and equal to the distance from the surface to
    /// first order in that distance.
    pub fn gap(&self, x: &Vector3<f64>) -> (f64, Vector3<f64>) {
        match self {
            ArticularSurface::Sphere { centre, radius } => {
                let offset = x - centre;
                let distance = offset.norm();
                if distance > 0.0 {
                    (distance - radius, offset / distance)
                } else {
                    (-radius, Vector3::zeros())
                }
            }
            ArticularSurface::Plane { point, normal } => ((x - point).dot(normal), *normal),
            ArticularSurface::Revolution(surface) if surface.flank.is_some() => {
                surface.flanked_gap(x)
            }
            ArticularSurface::Revolution(surface) => {
                let offset = x - surface.point;
                let s = offset.dot(&surface.axis);
                let radial = offset - surface.axis * s;
                let rho = radial.norm();
                let outward = if rho > 0.0 {
                    radial / rho
                } else {
                    Vector3::zeros()
                };
                let (r, slope, curvature) = surface.profile.at(s);
                // Distance to the profile measured square to it, to first
                // order: the radial excess times the cosine of the slope.
                let cosine = 1.0 / (1.0 + slope * slope).sqrt();
                let gap = (rho - r) * cosine;
                let gradient = (outward - surface.axis * slope) * cosine
                    - surface.axis * ((rho - r) * slope * curvature * cosine.powi(3));
                (gap, gradient)
            }
        }
    }
}

/// A point of a contact patch with the area of surface it stands for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PatchPoint {
    /// Position in the frame of the link the patch is fixed to, in metres.
    pub position: Vector3<f64>,
    /// Square metres.
    pub area: f64,
}

impl Revolution {
    /// Points on the part of the surface between two positions along the
    /// axis and two angles about it, moved `offset` metres outward along the
    /// surface normal. Angles are measured from `zero_direction` (a unit
    /// vector square to the axis) by the right-hand rule about the axis.
    /// Positions are in the surface's frame; each point stands for one cell
    /// of a `along × around` grid (midpoint rule).
    pub fn patch(
        &self,
        (s_first, s_last): (f64, f64),
        (angle_first, angle_last): (f64, f64),
        zero_direction: &Vector3<f64>,
        (along, around): (usize, usize),
        offset: f64,
    ) -> Vec<PatchPoint> {
        let side = self.axis.cross(zero_direction);
        let (ds, dangle) = (
            (s_last - s_first) / along as f64,
            (angle_last - angle_first) / around as f64,
        );
        let mut points = Vec::with_capacity(along * around);
        for i in 0..along {
            let s = s_first + (i as f64 + 0.5) * ds;
            for j in 0..around {
                let angle = angle_first + (j as f64 + 0.5) * dangle;
                let outward = zero_direction * angle.cos() + side * angle.sin();
                let (on, normal, stretch) = self.mate_at(s, &outward);
                points.push(PatchPoint {
                    position: on + normal * offset,
                    area: (stretch * ds * dangle).abs(),
                });
            }
        }
        points
    }

    /// The surface point at position `s` along the axis in the direction
    /// `outward` (a unit vector square to the axis), the unit outward normal
    /// there, and the area of surface per unit of `s` and of angle.
    pub fn surface_at(&self, s: f64, outward: &Vector3<f64>) -> (Vector3<f64>, Vector3<f64>, f64) {
        let (r, slope, _) = self.profile.at(s);
        let Some(flank) = &self.flank else {
            let stretch = (1.0 + slope * slope).sqrt();
            let normal = (outward - self.axis * slope) / stretch;
            return (
                self.point + self.axis * s + outward * r,
                normal,
                r * stretch,
            );
        };
        let q = flank.at(s, flank.angle(&self.axis, outward));
        let (r, r_s) = (r + q.q, slope + q.q_s);
        let around = self.axis.cross(outward);
        // ∇(ρ − r(s, θ)) on the surface, and its length.
        let gradient = outward - self.axis * r_s - around * (q.q_theta / r);
        let length = gradient.norm();
        (
            self.point + self.axis * s + outward * r,
            gradient / length,
            r * length,
        )
    }

    /// Where a mate of the surface is built at position `s` in the
    /// direction `outward`: [`Revolution::surface_at`], unless the flank
    /// asks its mates to clear it over a range of turns
    /// ([`Flank::mate_turns`]); then the surface point at the turn (1°
    /// steps) where the flank stands furthest out, turned back to
    /// `outward`, with its normal turned back likewise.
    pub fn mate_at(&self, s: f64, outward: &Vector3<f64>) -> (Vector3<f64>, Vector3<f64>, f64) {
        let Some([low, high]) = self.flank.as_ref().and_then(|flank| flank.mate_turns) else {
            return self.surface_at(s, outward);
        };
        let steps = ((high - low).to_degrees().ceil() as usize).max(1);
        let turned = |turn: f64| {
            nalgebra::Rotation3::from_axis_angle(&nalgebra::Unit::new_normalize(self.axis), turn)
        };
        let (mut best, mut best_turn) = (f64::NEG_INFINITY, 0.0);
        for k in 0..=steps {
            let turn = low + (high - low) * k as f64 / steps as f64;
            let (on, _, _) = self.surface_at(s, &(turned(turn) * outward));
            let radius = (on - self.point - self.axis * s).norm();
            if radius > best {
                (best, best_turn) = (radius, turn);
            }
        }
        let back = turned(-best_turn);
        let (_, normal, stretch) = self.surface_at(s, &(turned(best_turn) * outward));
        (
            self.point + self.axis * s + outward * best,
            back * normal,
            stretch,
        )
    }

    /// [`ArticularSurface::gap`] of a flanked surface: `(ρ − r(s, θ)) / N`
    /// with `N = √(1 + r_s² + (r_θ / r)²)`, the first-order distance, and
    /// its exact gradient.
    fn flanked_gap(&self, x: &Vector3<f64>) -> (f64, Vector3<f64>) {
        let Some(flank) = &self.flank else {
            unreachable!("flanked_gap is called for flanked surfaces only");
        };
        let offset = x - self.point;
        let s = offset.dot(&self.axis);
        let radial = offset - self.axis * s;
        let rho = radial.norm();
        if rho <= 0.0 {
            return (-self.profile.at(s).0, Vector3::zeros());
        }
        let outward = radial / rho;
        let around = self.axis.cross(&outward);
        let (p, p_s, p_ss) = self.profile.at(s);
        let q = flank.at(s, flank.angle(&self.axis, &outward));
        let (r, r_s, r_ss) = (p + q.q, p_s + q.q_s, p_ss + q.q_ss);
        let (r_t, r_tt, r_st) = (q.q_theta, q.q_theta_theta, q.q_s_theta);
        let n2 = 1.0 + r_s * r_s + (r_t / r).powi(2);
        let n = n2.sqrt();
        let f = rho - r;
        let grad_f = outward - self.axis * r_s - around * (r_t / rho);
        // ∂(N²)/∂s and ∂(N²)/∂θ.
        let n2_s =
            2.0 * r_s * r_ss + 2.0 * r_t * r_st / (r * r) - 2.0 * r_t * r_t * r_s / r.powi(3);
        let n2_t = 2.0 * r_s * r_st + 2.0 * r_t * r_tt / (r * r) - 2.0 * r_t.powi(3) / r.powi(3);
        let grad_n = (self.axis * n2_s + around * (n2_t / rho)) / (2.0 * n);
        (f / n, grad_f / n - grad_n * (f / n2))
    }
}

/// Points on the cap of a sphere within `half_angle` of the unit vector
/// `pole` seen from the centre. `rings` rings of equal width in polar angle,
/// each with `per_ring` points. Each point stands for its cell's exact area.
pub fn sphere_cap_patch(
    centre: &Vector3<f64>,
    radius: f64,
    pole: &Vector3<f64>,
    half_angle: f64,
    (rings, per_ring): (usize, usize),
) -> Vec<PatchPoint> {
    let helper = if pole.x.abs() < 0.9 {
        Vector3::x()
    } else {
        Vector3::y()
    };
    let first = pole.cross(&helper).normalize();
    let second = pole.cross(&first);
    let dpolar = half_angle / rings as f64;
    let dazimuth = std::f64::consts::TAU / per_ring as f64;
    let mut points = Vec::with_capacity(rings * per_ring);
    for i in 0..rings {
        let (from, to) = (i as f64 * dpolar, (i as f64 + 1.0) * dpolar);
        let polar = 0.5 * (from + to);
        // Exact area of the ring between the two polar angles, shared equally.
        let area = radius * radius * (from.cos() - to.cos()) * dazimuth;
        for j in 0..per_ring {
            let azimuth = (j as f64 + 0.5) * dazimuth;
            let direction =
                pole * polar.cos() + (first * azimuth.cos() + second * azimuth.sin()) * polar.sin();
            points.push(PatchPoint {
                position: centre + direction * radius,
                area,
            });
        }
    }
    points
}

/// Which pressure law is used.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FoundationLaw {
    /// Pressure proportional to depth.
    SmallStrain,
    /// Pressure rising without bound as depth approaches the thickness.
    LargeStrain,
    /// `p = A (e^{B x} − 1)` with `x = d / h` (joint round J22, R51a).
    /// `stiffening` is the exponent `B`, dimensionless and positive; `scale`
    /// is `A`, in pascals. The foundation's own modulus does not enter: with
    /// `A = S / B` ([`FoundationLaw::exponential_matching`]) the slope at
    /// zero depth is exactly the small-strain law's.
    Exponential { stiffening: f64, scale: f64 },
}

impl FoundationLaw {
    /// The strain-stiffening law with exponent `stiffening` whose slope at
    /// zero depth is that of the small-strain law of a layer with confined
    /// modulus `confined_modulus` (Pa): `A = S / B`.
    pub fn exponential_matching(stiffening: f64, confined_modulus: f64) -> Self {
        Self::Exponential {
            stiffening,
            scale: confined_modulus / stiffening,
        }
    }
}

/// `e^z − 1 − z`, without the cancellation of the plain form at small `z`.
fn exp_less_line(z: f64) -> f64 {
    if z.abs() < 1e-3 {
        // The series to z⁵: the next term is below 1e-18 of z² here.
        z * z * (0.5 + z * (1.0 / 6.0 + z * (1.0 / 24.0 + z / 120.0)))
    } else {
        z.exp_m1() - z
    }
}

/// The cartilage between two joint surfaces.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Foundation {
    /// Young's modulus of cartilage, in pascals.
    pub youngs_modulus: f64,
    pub poisson_ratio: f64,
    /// Combined thickness of the two layers, in metres.
    pub thickness: f64,
    pub law: FoundationLaw,
}

impl Foundation {
    /// Fraction of the thickness beyond which the large-strain and
    /// strain-stiffening laws are continued as straight lines, to keep them
    /// finite.
    const LARGE_STRAIN_LIMIT: f64 = 0.9;

    /// Stiffness `S` of a thin layer that cannot spread sideways, in pascals.
    pub fn confined_modulus(&self) -> f64 {
        let nu = self.poisson_ratio;
        (1.0 - nu) * self.youngs_modulus / ((1.0 + nu) * (1.0 - 2.0 * nu))
    }

    /// Pressure (Pa) and stored energy per unit area (J/m²) at overlap
    /// `depth` (metres); both zero when the surfaces are apart.
    pub fn pressure(&self, depth: f64) -> (f64, f64) {
        if depth <= 0.0 {
            return (0.0, 0.0);
        }
        let (s, h) = (self.confined_modulus(), self.thickness);
        match self.law {
            FoundationLaw::SmallStrain => (s * depth / h, 0.5 * s * depth * depth / h),
            FoundationLaw::LargeStrain => {
                let limit = Self::LARGE_STRAIN_LIMIT;
                let energy = |x: f64| s * h * ((1.0 - x) * (1.0 - x).ln() + x);
                let x = depth / h;
                if x <= limit {
                    (-s * (1.0 - x).ln(), energy(x))
                } else {
                    let (at_limit, slope) = (-s * (1.0 - limit).ln(), s / (1.0 - limit));
                    let beyond = x - limit;
                    (
                        at_limit + slope * beyond,
                        energy(limit) + h * (at_limit * beyond + 0.5 * slope * beyond * beyond),
                    )
                }
            }
            FoundationLaw::Exponential { .. } => {
                let (pressure, energy, _) = self.pressure_at(depth, h);
                (pressure, energy)
            }
        }
    }

    /// Pressure (Pa), energy per unit area per unit thickness (Pa) and slope
    /// of the pressure against the strain `x` (Pa) of the strain-stiffening
    /// law with exponent `b` and scale `a` (Pa), continued as a straight line past
    /// [`Foundation::LARGE_STRAIN_LIMIT`] so that a trial step far past the
    /// thickness stays finite (the law has no meaning there: the layers
    /// would be gone).
    fn exponential(a: f64, b: f64, x: f64) -> (f64, f64, f64) {
        let core = |x: f64| {
            let z = b * x;
            (a * z.exp_m1(), a * exp_less_line(z) / b, a * b * z.exp())
        };
        let limit = Self::LARGE_STRAIN_LIMIT;
        if x <= limit {
            core(x)
        } else {
            let (at_limit, energy, slope) = core(limit);
            let beyond = x - limit;
            (
                at_limit + slope * beyond,
                energy + at_limit * beyond + 0.5 * slope * beyond * beyond,
                slope,
            )
        }
    }
}

impl Foundation {
    /// [`Foundation::pressure`] at the combined `thickness` (metres) instead
    /// of the foundation's own, with the derivative of the stored energy per
    /// unit area with respect to that thickness (J/m³), for cartilage whose
    /// thickness varies ([`Layers`]).
    pub fn pressure_at(&self, depth: f64, thickness: f64) -> (f64, f64, f64) {
        if depth <= 0.0 {
            return (0.0, 0.0, 0.0);
        }
        let (s, h) = (self.confined_modulus(), thickness);
        let x = depth / h;
        match self.law {
            FoundationLaw::SmallStrain => (s * x, 0.5 * s * depth * x, -0.5 * s * x * x),
            FoundationLaw::LargeStrain => {
                let limit = Self::LARGE_STRAIN_LIMIT;
                if x <= limit {
                    let log = (1.0 - x).ln();
                    (-s * log, s * h * ((1.0 - x) * log + x), s * (log + x))
                } else {
                    // u = h (e + a b + k b² / 2), b = x − limit.
                    let (at_limit, slope) = (-s * (1.0 - limit).ln(), s / (1.0 - limit));
                    let e = s * ((1.0 - limit) * (1.0 - limit).ln() + limit);
                    let b = x - limit;
                    let per = e + at_limit * b + 0.5 * slope * b * b;
                    (
                        at_limit + slope * b,
                        h * per,
                        per - (at_limit + slope * b) * x,
                    )
                }
            }
            FoundationLaw::Exponential { stiffening, scale } => {
                // u = h e(x); at fixed depth ∂x/∂h = −x/h, so
                // ∂u/∂h = e − x p.
                let (pressure, per, _) = Self::exponential(scale, stiffening, x);
                (pressure, h * per, per - pressure * x)
            }
        }
    }

    /// Slope of the pressure against depth, in Pa/m, at overlap `depth` and
    /// combined `thickness` (metres): the law's exact tangent stiffness per
    /// unit area; zero when the surfaces are apart.
    pub fn stiffness_at(&self, depth: f64, thickness: f64) -> f64 {
        if depth <= 0.0 {
            return 0.0;
        }
        let (s, h) = (self.confined_modulus(), thickness);
        let x = depth / h;
        let per_strain = match self.law {
            FoundationLaw::SmallStrain => s,
            FoundationLaw::LargeStrain => s / (1.0 - x.min(Self::LARGE_STRAIN_LIMIT)),
            FoundationLaw::Exponential { stiffening, scale } => {
                Self::exponential(scale, stiffening, x).2
            }
        };
        per_strain / h
    }
}

/// Two joint surfaces pressed together through cartilage.
#[derive(Clone, Debug)]
pub struct ContactPair {
    pub name: String,
    /// The link the analytic surface is fixed to.
    pub surface_link: usize,
    /// The analytic surface, in that link's frame.
    pub surface: ArticularSurface,
    /// The link the patch is fixed to.
    pub patch_link: usize,
    pub points: Vec<PatchPoint>,
    pub foundation: Foundation,
    /// Viscous pressure per unit speed of approach when fully engaged, in
    /// Pa·s/m; zero for none.
    pub damping: f64,
    /// Depth at which the viscous pressure is fully engaged, in metres.
    pub damping_depth: f64,
    /// Layers of varying thickness (joint round 8); absent, the
    /// foundation's one combined thickness acts everywhere.
    pub layers: Option<Layers>,
}

/// What a contact pair is doing in one state.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ContactState {
    /// Resultant force on the link that carries the analytic surface, in
    /// world coordinates, in newtons. The patch's link feels the opposite.
    pub force_on_surface: Vector3<f64>,
    /// Moment of that force about the world origin, in N·m.
    pub moment_on_surface: Vector3<f64>,
    /// Sum of the magnitudes of the point forces, in newtons. It exceeds the
    /// magnitude of the resultant where pressures on a curved surface oppose
    /// one another.
    pub total_pressure_force: f64,
    /// Area of the patch in contact, in m².
    pub area: f64,
    /// Largest pressure, in pascals.
    pub peak_pressure: f64,
    /// Largest overlap of the undeformed surfaces, in metres.
    pub peak_depth: f64,
    /// Largest overlap over the combined cartilage thickness at the same
    /// point, `d/h`: the share the pressure law is written in, whose
    /// validity is bounded (joint round J23). With layers the thickness is
    /// each point's own, so this need not be at the deepest point.
    pub peak_overlap_share: f64,
    /// Smallest gap over the patch, in metres (negative in contact).
    pub smallest_gap: f64,
    /// Elastic energy stored, in joules.
    pub energy: f64,
    /// Power turned into heat by the viscous pressure, in watts.
    pub dissipation: f64,
}

impl ContactPair {
    /// The pair's state in `state`.
    pub fn state(&self, state: &SkeletonState<'_>) -> Result<ContactState, ElementError> {
        let kinematics = state.kinematics;
        let (surface_rotation, surface_origin) = (
            kinematics.rotation(self.surface_link)?,
            kinematics.origin(self.surface_link)?,
        );
        let (patch_rotation, patch_origin) = (
            kinematics.rotation(self.patch_link)?,
            kinematics.origin(self.patch_link)?,
        );
        let to_surface = surface_rotation.transpose();
        let damped = self.damping > 0.0 && self.damping_depth > 0.0;
        let mut found = ContactState {
            force_on_surface: Vector3::zeros(),
            moment_on_surface: Vector3::zeros(),
            total_pressure_force: 0.0,
            area: 0.0,
            peak_pressure: 0.0,
            peak_depth: 0.0,
            peak_overlap_share: 0.0,
            smallest_gap: f64::INFINITY,
            energy: 0.0,
            dissipation: 0.0,
        };
        for (index, point) in self.points.iter().enumerate() {
            // A point that stands for no surface (outside a patch's outline)
            // takes no part.
            if point.area == 0.0 {
                continue;
            }
            let world = patch_origin + patch_rotation * point.position;
            let local = to_surface * (world - surface_origin);
            let (gap, gradient) = self.surface.gap(&local);
            found.smallest_gap = found.smallest_gap.min(gap);
            let depth = -gap;
            if depth <= 0.0 {
                continue;
            }
            let (elastic, energy, gradient, thickness) = match &self.layers {
                None => {
                    let (elastic, energy) = self.foundation.pressure(depth);
                    (elastic, energy, gradient, self.foundation.thickness)
                }
                Some(layers) => {
                    let (surface_layer, layer_gradient) = layers.surface.at(&local);
                    let thickness = layers.patch[index] + surface_layer;
                    let (elastic, energy, per_thickness) =
                        self.foundation.pressure_at(depth, thickness);
                    // −∇(u) / p: the force's line, with the energy's change
                    // as the point moves over thicker or thinner cartilage.
                    let line = if elastic > 0.0 {
                        gradient - layer_gradient * (per_thickness / elastic)
                    } else {
                        gradient
                    };
                    (elastic, energy, line, thickness)
                }
            };
            let outward = surface_rotation * gradient;
            let mut pressure = elastic;
            if let (true, Some((_, velocities))) = (damped, state.motion) {
                let relative = velocities.point(self.patch_link, &point.position)?
                    - velocities.point(self.surface_link, &local)?;
                let approach = -outward.dot(&relative);
                let engaged = (depth / self.damping_depth).min(1.0);
                pressure = (elastic + self.damping * engaged * approach).max(0.0);
                found.dissipation += (pressure - elastic) * point.area * approach;
            }
            // The cartilage pushes the patch point out of the surface, and
            // the surface the opposite way, along one line through the point.
            let on_surface = -outward * (pressure * point.area);
            found.force_on_surface += on_surface;
            found.moment_on_surface += world.cross(&on_surface);
            found.total_pressure_force += pressure * point.area * outward.norm();
            found.area += point.area;
            found.peak_pressure = found.peak_pressure.max(pressure);
            found.peak_depth = found.peak_depth.max(depth);
            found.peak_overlap_share = found.peak_overlap_share.max(depth / thickness);
            found.energy += energy * point.area;
        }
        Ok(found)
    }
}

impl ForceElement for ContactPair {
    fn name(&self) -> &str {
        &self.name
    }

    fn kind(&self) -> ElementKind {
        ElementKind::Contact
    }

    fn apply(
        &self,
        state: &SkeletonState<'_>,
        forces: &mut [Vector6<f64>],
    ) -> Result<ElementLoad, ElementError> {
        let found = self.state(state)?;
        if found.area > 0.0 {
            add_wrench(
                state.kinematics,
                self.surface_link,
                &found.force_on_surface,
                &found.moment_on_surface,
                forces,
            )?;
            add_wrench(
                state.kinematics,
                self.patch_link,
                &(-found.force_on_surface),
                &(-found.moment_on_surface),
                forces,
            )?;
        }
        Ok(ElementLoad {
            energy: found.energy,
            dissipation: found.dissipation,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::PI;

    fn spool() -> Revolution {
        // A pulley: radius 8 mm in a groove at s = 0 rising to both sides.
        Revolution {
            point: Vector3::new(0.01, -0.02, 0.03),
            axis: Vector3::new(0.2, -0.1, 1.0).normalize(),
            profile: Profile {
                centre: 0.001,
                half_width: 0.012,
                coefficients: vec![0.008, 0.0005, 0.004, -0.0003, -0.001],
                ramp: 0.0,
            },
            flank: None,
        }
    }

    #[test]
    fn profile_derivatives_match_finite_differences() {
        let profile = spool().profile;
        let h = 1e-6;
        for s in [-0.009, -0.002, 0.0, 0.004, 0.0125] {
            let (_, slope, curvature) = profile.at(s);
            let (before, slope_before, _) = profile.at(s - h);
            let (after, slope_after, _) = profile.at(s + h);
            assert!(((after - before) / (2.0 * h) - slope).abs() < 1e-8);
            assert!(((slope_after - slope_before) / (2.0 * h) - curvature).abs() < 1e-5);
        }
        // Beyond its ends the profile runs straight on.
        let (end, slope, _) = profile.at(0.013);
        let (beyond, slope_beyond, curvature) = profile.at(0.02);
        assert!((beyond - (end + slope * 0.007)).abs() < 1e-15);
        assert_eq!((slope_beyond, curvature), (slope, 0.0));
    }

    #[test]
    fn a_curvature_ramp_continues_the_profile_smoothly_to_the_second_derivative() {
        let plain = spool().profile;
        let profile = Profile {
            ramp: 0.0015,
            ..plain.clone()
        };
        let (low, high) = profile.range();
        let h = 1e-7;
        for end in [low, high] {
            // C² at the end: the ramp meets the polynomial.
            let inside = profile.at(end - (end - plain.centre).signum() * 1e-12);
            let outside = profile.at(end + (end - plain.centre).signum() * 1e-12);
            assert!((inside.0 - outside.0).abs() < 1e-12);
            assert!((inside.1 - outside.1).abs() < 1e-10);
            assert!((inside.2 - outside.2).abs() < 1e-6 * inside.2.abs().max(1.0));
            let side = (end - plain.centre).signum();
            // Off the ramp's end, where the second derivative has a corner.
            for x in [0.0003, 0.0011, 0.0014, 0.0016, 0.0021, 0.004] {
                let s = end + side * x;
                let (_, slope, curvature) = profile.at(s);
                let (before, slope_before, _) = profile.at(s - h);
                let (after, slope_after, _) = profile.at(s + h);
                assert!(((after - before) / (2.0 * h) - slope).abs() < 1e-8, "{s}");
                let numeric = (slope_after - slope_before) / (2.0 * h);
                assert!(
                    (numeric - curvature).abs() < 1e-5 * curvature.abs().max(1.0),
                    "{s}: {numeric} against {curvature}"
                );
            }
            // The second derivative falls linearly to zero over the ramp.
            let (_, _, k0) = profile.at(end);
            let (_, _, k_half) = profile.at(end + side * 0.00075);
            assert!((k_half - 0.5 * k0).abs() < 1e-9 * k0.abs().max(1.0));
            assert_eq!(profile.at(end + side * 0.002).2, 0.0);
        }
        // Inside the range the profile is unchanged.
        for s in [-0.009, 0.0, 0.0125] {
            assert_eq!(profile.at(s), plain.at(s));
        }
    }

    #[test]
    fn the_gap_gradient_is_the_derivative_of_the_gap() {
        let surfaces = [
            ArticularSurface::Sphere {
                centre: Vector3::new(0.01, 0.0, -0.02),
                radius: 0.011,
            },
            ArticularSurface::Plane {
                point: Vector3::new(0.0, 0.01, 0.0),
                normal: Vector3::new(0.3, 1.0, -0.2).normalize(),
            },
            ArticularSurface::Revolution(spool()),
        ];
        let h = 1e-7;
        for surface in &surfaces {
            for x in [
                Vector3::new(0.019, -0.016, 0.034),
                Vector3::new(0.004, -0.012, 0.026),
                Vector3::new(0.012, -0.03, 0.038),
            ] {
                let (_, gradient) = surface.gap(&x);
                for axis in 0..3 {
                    let mut step = Vector3::zeros();
                    step[axis] = h;
                    let numeric =
                        (surface.gap(&(x + step)).0 - surface.gap(&(x - step)).0) / (2.0 * h);
                    assert!(
                        (numeric - gradient[axis]).abs() < 1e-6,
                        "{surface:?} at {x:?}: {numeric} against {}",
                        gradient[axis]
                    );
                }
            }
        }
    }

    #[test]
    fn the_gap_of_a_solid_of_revolution_is_the_distance_to_it_near_the_surface() {
        // A cone has straight sides, so the first-order distance is exact.
        let cone = Revolution {
            point: Vector3::zeros(),
            axis: Vector3::z(),
            profile: Profile {
                centre: 0.0,
                half_width: 0.01,
                coefficients: vec![0.01, 0.004],
                ramp: 0.0,
            },
            flank: None,
        };
        let surface = ArticularSurface::Revolution(cone.clone());
        let patch = cone.patch((-0.005, 0.005), (0.0, 1.0), &Vector3::x(), (4, 3), 0.0007);
        for point in &patch {
            let (gap, gradient) = surface.gap(&point.position);
            assert!((gap - 0.0007).abs() < 1e-12, "{gap}");
            assert!((gradient.norm() - 1.0).abs() < 1e-9);
        }
        // The patch's areas add up to the area of the piece of cone.
        let slant = (1.0_f64 + 0.4 * 0.4).sqrt();
        let exact = 0.01 * slant * 0.01 * 1.0;
        let area: f64 = patch.iter().map(|point| point.area).sum();
        assert!((area - exact).abs() < 1e-12 * exact.max(1.0));
    }

    #[test]
    fn large_strain_pressure_is_the_derivative_of_its_energy_and_meets_small_strain() {
        let mut foundation = Foundation {
            youngs_modulus: 0.7e6,
            poisson_ratio: 0.495,
            thickness: 1.87e-3,
            law: FoundationLaw::LargeStrain,
        };
        // S = (1 − ν)E / ((1 + ν)(1 − 2ν)).
        assert!((foundation.confined_modulus() - 0.505 * 0.7e6 / (1.495 * 0.01)).abs() < 1e-3);
        let h = 1e-9;
        for depth in [1e-5, 4e-4, 1.2e-3, 1.68e-3, 1.75e-3] {
            let (pressure, _) = foundation.pressure(depth);
            let numeric =
                (foundation.pressure(depth + h).1 - foundation.pressure(depth - h).1) / (2.0 * h);
            assert!(
                (numeric - pressure).abs() < 1e-6 * pressure,
                "depth {depth}: {numeric} against {pressure}"
            );
        }
        let shallow = 1e-6;
        let large = foundation.pressure(shallow).0;
        foundation.law = FoundationLaw::SmallStrain;
        let small = foundation.pressure(shallow).0;
        assert!((large - small).abs() < 1e-3 * small);
        assert_eq!(foundation.pressure(-1e-4), (0.0, 0.0));
    }

    fn flanked() -> Revolution {
        let mut surface = spool();
        let (_, end) = surface.profile.range();
        let side = surface.axis.cross(&Vector3::x()).normalize();
        surface.flank = Some(Flank {
            zero_direction: side.cross(&surface.axis),
            start: end,
            side: 1.0,
            length: 0.006,
            mate_turns: None,
            coefficients: vec![
                vec![0.001, -0.0004, 0.0007, 0.0002],
                vec![-0.0005, 0.0003, -0.0002, 0.0001],
            ]
            .into_iter()
            .map(|mut row| {
                row.push(0.0);
                row
            })
            .collect(),
        });
        surface
    }

    #[test]
    fn a_flanked_surface_has_an_exact_gap_gradient_and_its_patch_lies_at_the_offset() {
        let surface = flanked();
        let (_, end) = surface.profile.range();
        let whole = ArticularSurface::Revolution(surface.clone());
        let side = surface.axis.cross(&Vector3::x()).normalize();
        let zero = side.cross(&surface.axis);
        let h = 1e-8;
        for s in [end - 0.002, end + 0.001, end + 0.004, end + 0.008] {
            for angle in [-2.6, -0.7, 0.4, 2.2] {
                for out in [-0.0006, 0.0, 0.0011] {
                    let outward = zero * f64::cos(angle) + side * f64::sin(angle);
                    let (on, normal, _) = surface.surface_at(s, &outward);
                    let x = on + normal * out;
                    let (gap, gradient) = whole.gap(&x);
                    assert!(
                        (gap - out).abs() < 1e-2 * out.abs() + 1e-12,
                        "{s} {angle}: {gap} {out}"
                    );
                    for k in 0..3 {
                        let mut step = Vector3::zeros();
                        step[k] = h;
                        let numeric =
                            (whole.gap(&(x + step)).0 - whole.gap(&(x - step)).0) / (2.0 * h);
                        assert!(
                            (numeric - gradient[k]).abs() < 1e-6,
                            "{s} {angle} {out}: {numeric} {}",
                            gradient[k]
                        );
                    }
                }
            }
        }
        // Inside the profile's range the flank changes nothing.
        let plain = ArticularSurface::Revolution(spool());
        let x = surface.point + surface.axis * (end - 0.003) + zero * 0.0091;
        let (a, b) = (plain.gap(&x), whole.gap(&x));
        assert!((a.0 - b.0).abs() < 1e-15 && (a.1 - b.1).norm() < 1e-12);
    }

    #[test]
    fn the_layered_pressure_is_the_derivative_of_its_energy_in_depth_and_thickness() {
        for law in [
            FoundationLaw::SmallStrain,
            FoundationLaw::LargeStrain,
            FoundationLaw::exponential_matching(9.0, 12.857e6),
        ] {
            let foundation = Foundation {
                youngs_modulus: 6.0e6,
                poisson_ratio: 0.4,
                thickness: 1.87e-3,
                law,
            };
            // The foundation's own thickness gives the plain law.
            let (p, u) = foundation.pressure(4e-4);
            let (pl, ul, _) = foundation.pressure_at(4e-4, 1.87e-3);
            assert!((p - pl).abs() < 1e-9 * p && (u - ul).abs() < 1e-9 * u);
            let h = 1e-10;
            for (depth, thickness) in [(1e-4, 1.5e-3), (6e-4, 1.1e-3), (1.2e-3, 1.3e-3)] {
                let (pressure, _, per_thickness) = foundation.pressure_at(depth, thickness);
                let by_depth = (foundation.pressure_at(depth + h, thickness).1
                    - foundation.pressure_at(depth - h, thickness).1)
                    / (2.0 * h);
                let by_thickness = (foundation.pressure_at(depth, thickness + h).1
                    - foundation.pressure_at(depth, thickness - h).1)
                    / (2.0 * h);
                assert!(
                    (by_depth - pressure).abs() < 1e-5 * pressure,
                    "{law:?} {depth}"
                );
                assert!(
                    (by_thickness - per_thickness).abs() < 1e-5 * per_thickness.abs(),
                    "{law:?} {depth} {thickness}: {by_thickness} {per_thickness}"
                );
            }
        }
    }

    #[test]
    fn the_stiffening_law_is_its_energys_derivative_meets_small_strain_and_has_an_exact_tangent() {
        let mut foundation = Foundation {
            youngs_modulus: 6.0e6,
            poisson_ratio: 0.4,
            thickness: 1.87e-3,
            law: FoundationLaw::SmallStrain,
        };
        let (s, h) = (foundation.confined_modulus(), foundation.thickness);
        let stiffening = FoundationLaw::exponential_matching(9.0, s);
        foundation.law = stiffening;
        // A = S / B = 1.43 MPa: 2.09, 7.21 and 19.83 MPa at 10, 20 and 30 %
        // of the thickness (R51a's table printed 2.11 and 7.80 at 10 and
        // 20 %, a slip of its arithmetic; its 30 % value and its overlaps
        // at 3.70 and 10.1 MPa agree with these).
        for (x, expected) in [(0.10, 2.085e6), (0.20, 7.214e6), (0.30, 19.83e6)] {
            let p = foundation.pressure(x * h).0;
            assert!((p - expected).abs() < 0.01e6, "{x}: {p}");
        }
        // It stiffens e^{9 × 0.2} = 6.05 times from 10 to 30 %.
        let ratio = foundation.stiffness_at(0.3 * h, h) / foundation.stiffness_at(0.1 * h, h);
        assert!((ratio - (1.8_f64).exp()).abs() < 1e-9, "{ratio}");
        let step = 1e-10;
        // Below the limit, at it, and on the straight continuation beyond.
        for depth in [1e-7, 2e-5, 3e-4, 5.6e-4, 0.9 * h, 1.2 * h] {
            let (pressure, _) = foundation.pressure(depth);
            let by_depth = (foundation.pressure(depth + step).1
                - foundation.pressure(depth - step).1)
                / (2.0 * step);
            assert!(
                (by_depth - pressure).abs() < 1e-5 * pressure,
                "depth {depth}: {by_depth} against {pressure}"
            );
            let tangent = foundation.stiffness_at(depth, h);
            let numeric = (foundation.pressure(depth + step).0
                - foundation.pressure(depth - step).0)
                / (2.0 * step);
            assert!(
                (numeric - tangent).abs() < 1e-5 * tangent,
                "depth {depth}: {numeric} against {tangent}"
            );
        }
        // The slope at zero depth is the small-strain law's, S / h, exactly.
        assert!((foundation.stiffness_at(1e-300, h) - s / h).abs() < 1e-12 * s / h);
        let shallow = 1e-7;
        let stiffened = foundation.pressure(shallow);
        foundation.law = FoundationLaw::SmallStrain;
        let small = foundation.pressure(shallow);
        assert!((stiffened.0 - small.0).abs() < 1e-3 * small.0);
        assert!((stiffened.1 - small.1).abs() < 1e-3 * small.1);
        assert_eq!(
            Foundation {
                law: stiffening,
                ..foundation
            }
            .pressure(-1e-4),
            (0.0, 0.0)
        );
        // A calibrated scale (a refit to a rig) multiplies the pressure and
        // leaves the shape alone.
        let half = Foundation {
            law: FoundationLaw::Exponential {
                stiffening: 9.0,
                scale: 0.5 * s / 9.0,
            },
            ..foundation
        };
        let full = Foundation {
            law: stiffening,
            ..foundation
        };
        assert!((2.0 * half.pressure(0.2 * h).0 - full.pressure(0.2 * h).0).abs() < 1e-6);
    }

    #[test]
    fn a_sphere_cap_patch_has_the_area_of_the_cap() {
        let patch = sphere_cap_patch(
            &Vector3::new(0.1, 0.2, 0.3),
            0.011,
            &Vector3::new(1.0, 2.0, -1.0).normalize(),
            1.1,
            (7, 12),
        );
        let area: f64 = patch.iter().map(|point| point.area).sum();
        let exact = 2.0 * PI * 0.011 * 0.011 * (1.0 - 1.1_f64.cos());
        assert!((area - exact).abs() < 1e-12);
        for point in &patch {
            let offset = point.position - Vector3::new(0.1, 0.2, 0.3);
            assert!((offset.norm() - 0.011).abs() < 1e-15);
        }
    }
}
