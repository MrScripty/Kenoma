//! The arterial wall as a thin, fibre-reinforced tube (R18b section 3.1).
//!
//! The wall's strain energy per unit reference volume is the GOH law with
//! measured fibre dispersion (`jadidi2021`):
//!
//! ```text
//! W = c/2 (I₁ − 3) + Σᵢ₌₁,₂ k₁/(2k₂) [exp(k₂ Eᵢ²) − 1],   only Eᵢ > 0 counts
//! Eᵢ = A (I₁ − 3) + B (I₄ᵢ − 1) + (1 − 3A − B)(λ_r² − 1)
//! A = 2 κ_op κ_ip,  B = 2 κ_op (1 − 2 κ_ip)
//! ```
//!
//! with the two fibre families at ±α from the circumferential direction, so
//! that both have `I₄ = λ_θ² cos²α + λ_z² sin²α`. The wall is
//! incompressible (`λ_r = 1/(λ_θ λ_z)`) and thin, so it carries membrane
//! stresses only: `σ_θ = λ_θ ∂W/∂λ_θ` and `σ_z = λ_z ∂W/∂λ_z`, with `λ_r`
//! eliminated.
//!
//! A tube of reference mid-wall radius `R` and thickness `H` then balances
//! a lumen pressure `p` by the Laplace law `p = σ_θ h / r`, with
//! `r = R λ_θ` and `h = H λ_r` ([`ThinTube::pressure`]). Its wall carries
//! the axial force `F = 2π r h σ_z`; the blood pressure on the lumen adds
//! `−p π r²` to it, so the force that governs the tube as a rod (its
//! *effective* axial force) is `F − p π r²` ([`ThinTube::effective_axial_force`]):
//! a pressurised tube behaves in bending like one compressed by `p A`
//! (derived; see [`super::rod`]). The lumen area is taken at the mid-wall
//! radius, the thin-wall approximation R18b's arithmetic uses.
//!
//! Units are SI: pascals for `c`, `k₁` and stresses; metres for lengths.

use std::f64::consts::PI;

/// The GOH wall parameters.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GohWall {
    /// Matrix (neo-Hookean) modulus `c`, Pa.
    pub matrix: f64,
    /// Fibre stiffness `k₁`, Pa.
    pub k1: f64,
    /// Fibre exponential `k₂`, dimensionless.
    pub k2: f64,
    /// Fibre angle `α` from the circumferential direction, radians.
    pub fibre_angle: f64,
    /// In-plane dispersion `κ_ip`.
    pub kappa_ip: f64,
    /// Out-of-plane dispersion `κ_op`.
    pub kappa_op: f64,
}

impl GohWall {
    /// `jadidi2021` (full), superficial femoral artery of a healthy
    /// 25-year-old woman: c 15.28 kPa, k₁ 11.59 kPa, k₂ 3.54, α 49°,
    /// κ_ip 0.12, κ_op 0.39 (R18b section 3.1, the youngest healthy donor).
    /// No arm artery has been fitted; R18b's inflation check shows this set
    /// matches the young proximal brachial's distensibility.
    pub fn jadidi2021_young_femoral() -> Self {
        Self {
            matrix: 15.28e3,
            k1: 11.59e3,
            k2: 3.54,
            fibre_angle: 49f64.to_radians(),
            kappa_ip: 0.12,
            kappa_op: 0.39,
        }
    }

    /// The same set with `k₂` replaced (R18b 3.1: the exponent sets the
    /// tangent stiffness at a fixed stress, so it is what calibrates the
    /// distensibility; [`calibrate_k2`]).
    pub fn with_k2(self, k2: f64) -> Self {
        Self { k2, ..self }
    }

    fn a_b(&self) -> (f64, f64) {
        (
            2.0 * self.kappa_op * self.kappa_ip,
            2.0 * self.kappa_op * (1.0 - 2.0 * self.kappa_ip),
        )
    }

    /// Strain energy per unit reference volume (Pa) at circumferential
    /// stretch `lt` and axial stretch `lz`.
    pub fn energy(&self, lt: f64, lz: f64) -> f64 {
        let lr = 1.0 / (lt * lz);
        let i1 = lt * lt + lz * lz + lr * lr;
        let e = self.fibre_strain(lt, lz);
        let fibres = if e > 0.0 {
            self.k1 / self.k2 * ((self.k2 * e * e).exp() - 1.0)
        } else {
            0.0
        };
        0.5 * self.matrix * (i1 - 3.0) + fibres
    }

    fn fibre_strain(&self, lt: f64, lz: f64) -> f64 {
        let (a, b) = self.a_b();
        let lr = 1.0 / (lt * lz);
        let i1 = lt * lt + lz * lz + lr * lr;
        let (c, s) = (self.fibre_angle.cos(), self.fibre_angle.sin());
        let i4 = lt * lt * c * c + lz * lz * s * s;
        a * (i1 - 3.0) + b * (i4 - 1.0) + (1.0 - 3.0 * a - b) * (lr * lr - 1.0)
    }

    /// Membrane Cauchy stresses `(σ_θ, σ_z)` in Pa.
    pub fn stresses(&self, lt: f64, lz: f64) -> (f64, f64) {
        let (a, b) = self.a_b();
        let lr2 = 1.0 / (lt * lz).powi(2);
        let (c, s) = (self.fibre_angle.cos(), self.fibre_angle.sin());
        // derivatives of I₁, I₄ and λ_r² with λ_r = 1/(λ_θ λ_z) eliminated
        let di1_dt = 2.0 * lt - 2.0 * lr2 / lt;
        let di1_dz = 2.0 * lz - 2.0 * lr2 / lz;
        let dlr2_dt = -2.0 * lr2 / lt;
        let dlr2_dz = -2.0 * lr2 / lz;
        let de_dt = a * di1_dt + b * 2.0 * lt * c * c + (1.0 - 3.0 * a - b) * dlr2_dt;
        let de_dz = a * di1_dz + b * 2.0 * lz * s * s + (1.0 - 3.0 * a - b) * dlr2_dz;
        let e = self.fibre_strain(lt, lz);
        let df_de = if e > 0.0 {
            2.0 * self.k1 * e * (self.k2 * e * e).exp()
        } else {
            0.0
        };
        let dw_dt = 0.5 * self.matrix * di1_dt + df_de * de_dt;
        let dw_dz = 0.5 * self.matrix * di1_dz + df_de * de_dz;
        (lt * dw_dt, lz * dw_dz)
    }
}

/// A thin-walled tube of the wall law, in its stress-free reference state.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThinTube {
    pub wall: GohWall,
    /// Reference (unloaded) mid-wall radius `R`, m.
    pub radius: f64,
    /// Reference wall thickness `H`, m.
    pub thickness: f64,
}

/// The tube's state at a lumen pressure and an axial stretch.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TubeState {
    /// Circumferential stretch `λ_θ`.
    pub circumferential_stretch: f64,
    /// Deformed mid-wall radius `r`, m.
    pub radius: f64,
    /// Deformed wall thickness `h`, m.
    pub thickness: f64,
    /// Hoop stress `σ_θ`, Pa.
    pub hoop_stress: f64,
    /// Axial stress `σ_z`, Pa.
    pub axial_stress: f64,
}

#[derive(Debug, thiserror::Error, PartialEq)]
pub enum WallError {
    #[error("no circumferential stretch in [{lo}, {hi}] balances a pressure of {pressure} Pa")]
    NoInflation { pressure: f64, lo: f64, hi: f64 },
    #[error("no k2 in [{lo}, {hi}] gives the distensibility {target} per Pa")]
    NoCalibration { target: f64, lo: f64, hi: f64 },
}

/// Bracket of circumferential stretches searched by the inflation.
const STRETCH_LO: f64 = 0.5;
const STRETCH_HI: f64 = 4.0;

fn bisect(mut lo: f64, mut hi: f64, f: impl Fn(f64) -> f64) -> f64 {
    // f(lo) < 0 <= f(hi); 200 halvings reach the last bit
    for _ in 0..200 {
        let mid = 0.5 * (lo + hi);
        if f(mid) < 0.0 {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    0.5 * (lo + hi)
}

/// The smallest stretch in `[lo, hi]` at which `f` reaches zero from below,
/// found by scanning in 400 steps and then bisecting.
fn first_root(lo: f64, hi: f64, f: impl Fn(f64) -> f64) -> Option<f64> {
    let steps = 400;
    let mut a = lo;
    if f(a) >= 0.0 {
        return None;
    }
    for k in 1..=steps {
        let b = lo + (hi - lo) * k as f64 / steps as f64;
        if f(b) >= 0.0 {
            return Some(bisect(a, b, &f));
        }
        a = b;
    }
    None
}

impl ThinTube {
    /// The lumen pressure (Pa) that balances the hoop stress at stretches
    /// `lt`, `lz`: `p = σ_θ H / (R λ_θ² λ_z)`.
    pub fn pressure(&self, lt: f64, lz: f64) -> f64 {
        self.wall.stresses(lt, lz).0 * self.thickness / (self.radius * lt * lt * lz)
    }

    /// Inflates the tube to `pressure` (Pa) at axial stretch `lz`: the
    /// first circumferential stretch at which the wall balances it.
    pub fn inflate(&self, pressure: f64, lz: f64) -> Result<TubeState, WallError> {
        let lt = first_root(STRETCH_LO, STRETCH_HI, |lt| {
            self.pressure(lt, lz) - pressure
        })
        .ok_or(WallError::NoInflation {
            pressure,
            lo: STRETCH_LO,
            hi: STRETCH_HI,
        })?;
        let (hoop_stress, axial_stress) = self.wall.stresses(lt, lz);
        Ok(TubeState {
            circumferential_stretch: lt,
            radius: self.radius * lt,
            thickness: self.thickness / (lt * lz),
            hoop_stress,
            axial_stress,
        })
    }

    /// Distensibility `d ln A / dp` (per Pa) at `pressure` and `lz`.
    pub fn distensibility(&self, pressure: f64, lz: f64) -> Result<f64, WallError> {
        let lt = self.inflate(pressure, lz)?.circumferential_stretch;
        let d = 1e-6 * lt;
        let dp_dlt = (self.pressure(lt + d, lz) - self.pressure(lt - d, lz)) / (2.0 * d);
        Ok(2.0 / lt / dp_dlt)
    }

    /// The axial force the wall carries, `2π r h σ_z` (N).
    pub fn wall_axial_force(&self, pressure: f64, lz: f64) -> Result<f64, WallError> {
        let s = self.inflate(pressure, lz)?;
        Ok(2.0 * PI * s.radius * s.thickness * s.axial_stress)
    }

    /// The effective axial force of the pressurised tube, the wall's force
    /// less the pressure on the lumen: `2π r h σ_z − p π r²` (N). Positive
    /// is tension.
    pub fn effective_axial_force(&self, pressure: f64, lz: f64) -> Result<f64, WallError> {
        let s = self.inflate(pressure, lz)?;
        Ok(
            2.0 * PI * s.radius * s.thickness * s.axial_stress
                - pressure * PI * s.radius * s.radius,
        )
    }

    /// Bending stiffness `E_z I` (N·m²) at `pressure` and `lz`: the wall's
    /// tangent axial modulus `λ_z ∂σ_z/∂λ_z` at the inflated hoop stretch,
    /// times the thin annulus's `I = π r³ h`. *Derived*: a beam reading of
    /// the membrane, which holds while the cross-section stays round.
    pub fn bending_stiffness(&self, pressure: f64, lz: f64) -> Result<f64, WallError> {
        let s = self.inflate(pressure, lz)?;
        let lt = s.circumferential_stretch;
        let d = 1e-6 * lz;
        let modulus =
            lz * (self.wall.stresses(lt, lz + d).1 - self.wall.stresses(lt, lz - d).1) / (2.0 * d);
        Ok(modulus * PI * s.radius.powi(3) * s.thickness)
    }

    /// The tube of `wall` whose state at `pressure` and axial stretch `lz`
    /// has mid-wall radius `radius` and hoop stress `hoop_stress`: R18b's
    /// way of placing a fitted wall on a measured artery (its section 3.1,
    /// "the wall-to-radius ratio is chosen so that mean pressure gives the
    /// Laplace hoop stress").
    pub fn matching(
        wall: GohWall,
        pressure: f64,
        lz: f64,
        radius: f64,
        hoop_stress: f64,
    ) -> Result<Self, WallError> {
        let lt = first_root(STRETCH_LO, STRETCH_HI, |lt| {
            wall.stresses(lt, lz).0 - hoop_stress
        })
        .ok_or(WallError::NoInflation {
            pressure,
            lo: STRETCH_LO,
            hi: STRETCH_HI,
        })?;
        let reference_radius = radius / lt;
        // p = σ_θ H / (R λ_θ² λ_z)
        let thickness = pressure * reference_radius * lt * lt * lz / hoop_stress;
        Ok(Self {
            wall,
            radius: reference_radius,
            thickness,
        })
    }
}

/// The `k₂` (with `k₁` kept) at which a tube matched as in
/// [`ThinTube::matching`] has distensibility `target` (per Pa) at
/// `pressure` and `lz`: R18b section 3.1's calibration toward the distal
/// brachial. Bisects `ln k₂` over `[0.1, 10⁴]`.
pub fn calibrate_k2(
    wall: GohWall,
    pressure: f64,
    lz: f64,
    radius: f64,
    hoop_stress: f64,
    target: f64,
) -> Result<f64, WallError> {
    let (lo, hi) = (0.1f64, 1e4f64);
    let gap = |k2: f64| -> f64 {
        ThinTube::matching(wall.with_k2(k2), pressure, lz, radius, hoop_stress)
            .and_then(|t| t.distensibility(pressure, lz))
            .map_or(f64::NAN, |d| target - d)
    };
    let (g_lo, g_hi) = (gap(lo), gap(hi));
    if !(g_lo < 0.0 && g_hi >= 0.0) {
        return Err(WallError::NoCalibration { target, lo, hi });
    }
    let log_k2 = bisect(lo.ln(), hi.ln(), |x| gap(x.exp()));
    Ok(log_k2.exp())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vessel::hydrostatic::MMHG;

    /// R18b's nominal brachial pressure, 120/80 mmHg: mean 93.3 mmHg.
    fn mean_pressure() -> f64 {
        (80.0 + 40.0 / 3.0) * MMHG
    }

    #[test]
    fn analytic_stresses_match_the_energy_s_derivatives() -> Result<(), WallError> {
        let wall = GohWall::jadidi2021_young_femoral();
        for &(lt, lz) in &[(1.3, 1.2), (1.5, 1.1), (1.05, 1.4), (0.95, 1.0)] {
            let d = 1e-6;
            let st = lt * (wall.energy(lt + d, lz) - wall.energy(lt - d, lz)) / (2.0 * d);
            let sz = lz * (wall.energy(lt, lz + d) - wall.energy(lt, lz - d)) / (2.0 * d);
            let (at, az) = wall.stresses(lt, lz);
            assert!((st - at).abs() <= 1e-5 * at.abs().max(1.0), "{st} {at}");
            assert!((sz - az).abs() <= 1e-5 * az.abs().max(1.0), "{sz} {az}");
        }
        Ok(())
    }

    /// R18b section 3.1 (`tools/research/r18b/r18b_arithmetic.py`,
    /// section 4): the young femoral set inflated at the brachial's mean
    /// pressure with the wall chosen for its 62 kPa Laplace hoop stress
    /// stretches 1.49 round at λ_z 1.2 (1.25 at 1.5) and has a
    /// distensibility of 35.1 (35.8) ×10⁻³/kPa, against 40.7 measured in
    /// the young proximal brachial (`bjarnegard2010`, abstract).
    #[test]
    fn the_young_femoral_wall_reproduces_r18b_s_inflation() -> Result<(), WallError> {
        let wall = GohWall::jadidi2021_young_femoral();
        for &(lz, lt_r18b, dc_r18b) in &[(1.2, 1.49, 35.1), (1.5, 1.25, 35.8)] {
            let tube = ThinTube::matching(wall, mean_pressure(), lz, 2.0e-3, 62e3)?;
            let s = tube.inflate(mean_pressure(), lz)?;
            assert!((s.circumferential_stretch - lt_r18b).abs() < 0.005, "{s:?}");
            assert!((s.hoop_stress - 62e3).abs() < 1.0);
            let dc = tube.distensibility(mean_pressure(), lz)? * 1e3 * 1e3; // 1e-3 per kPa
            assert!((dc - dc_r18b).abs() < 0.05 * dc_r18b, "{dc}");
        }
        Ok(())
    }

    /// R18b section 3.1: matching the distal brachial's 15 ×10⁻³/kPa
    /// (`bjarnegard2010`, abstract, "roughly 10–20") with k₁ kept needs
    /// k₂ ≈ 17.7.
    #[test]
    fn k2_calibrated_to_the_distal_brachial_is_r18b_s() -> Result<(), WallError> {
        let wall = GohWall::jadidi2021_young_femoral();
        let k2 = calibrate_k2(wall, mean_pressure(), 1.2, 2.0e-3, 62e3, 15e-6)?;
        assert!((k2 - 17.7).abs() < 0.05 * 17.7, "{k2}");
        Ok(())
    }

    #[test]
    fn inflation_balances_the_pressure_by_the_laplace_law() -> Result<(), WallError> {
        let tube = ThinTube::matching(
            GohWall::jadidi2021_young_femoral(),
            mean_pressure(),
            1.2,
            2.0e-3,
            62e3,
        )?;
        for p_mmhg in [20.0, 60.0, 93.3, 140.0] {
            let p = p_mmhg * MMHG;
            let s = tube.inflate(p, 1.2)?;
            assert!((s.hoop_stress * s.thickness / s.radius - p).abs() < 1e-6 * p);
        }
        Ok(())
    }

    /// The pressure on the lumen lowers the axial force that keeps the tube
    /// taut by `p π r²`: at the mean pressure the tube that is taut at its
    /// in-situ stretch goes slack at a stretch above 1, where the wall alone
    /// would still pull.
    #[test]
    fn lumen_pressure_takes_p_a_off_the_axial_force() -> Result<(), WallError> {
        let p = mean_pressure();
        let tube = ThinTube::matching(GohWall::jadidi2021_young_femoral(), p, 1.2, 2.0e-3, 62e3)?;
        let s = tube.inflate(p, 1.2)?;
        let wall = tube.wall_axial_force(p, 1.2)?;
        let eff = tube.effective_axial_force(p, 1.2)?;
        assert!((wall - eff - p * PI * s.radius * s.radius).abs() < 1e-12);
        // slack point under pressure: effective force zero
        let slack = bisect(1.0, 1.6, |lz| {
            tube.effective_axial_force(p, lz).unwrap_or(f64::NAN)
        });
        assert!(tube.wall_axial_force(p, slack)? > 0.0);
        assert!(slack > 1.0 && slack < 1.6, "{slack}");
        Ok(())
    }

    #[test]
    fn bending_stiffness_is_positive_and_rises_with_stretch() -> Result<(), WallError> {
        let p = mean_pressure();
        let tube = ThinTube::matching(GohWall::jadidi2021_young_femoral(), p, 1.2, 2.0e-3, 62e3)?;
        let a = tube.bending_stiffness(p, 1.1)?;
        let b = tube.bending_stiffness(p, 1.3)?;
        assert!(a > 0.0 && b > a, "{a} {b}");
        Ok(())
    }
}
