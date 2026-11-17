//! A cross-section as a radius that varies round a centre.
//!
//! A section that every ray from its centre leaves exactly once (a
//! **star-shaped** section) is fixed by its radius `r(θ)` in each direction.
//! A Fourier series with `K` harmonics writes that radius as
//!
//! ```text
//! r(θ) = a₀ + Σₖ₌₁ᴷ (aₖ cos kθ + bₖ sin kθ)
//! ```
//!
//! `a₀` is the mean radius; harmonic 1 moves the outline sideways; harmonic
//! 2 squeezes a circle into an oval; higher harmonics add lobes and
//! flattening. The enclosed area is `½∫₀^{2π} r² dθ`, and because the
//! cosines and sines of different orders integrate against one another to
//! zero over a whole turn,
//!
//! ```text
//! A = π a₀² + (π/2) Σₖ (aₖ² + bₖ²)
//! ```
//!
//! (proved in `proofs/Kenoma/Shape.lean`, `fourier_section_area`).
//!
//! Fitting to `N` radii at the equally spaced angles `θⱼ = 2πj/N` is a
//! least-squares problem whose answer, for `2K < N`, is the discrete
//! Fourier transform itself: the sampled cosines and sines are orthogonal,
//! so `a₀` is the mean of the radii and `aₖ`, `bₖ` are `2/N` times their sums
//! weighted by `cos kθⱼ` and `sin kθⱼ`.

use std::f64::consts::PI;

use super::ShapeError;

/// A star-shaped cross-section given by the Fourier coefficients of its
/// radius about its centre.
#[derive(Clone, Debug, PartialEq)]
pub struct FourierSection {
    /// Mean radius `a₀`, in metres.
    pub mean: f64,
    /// `aₖ` for `k = 1, 2, …`, in metres.
    pub cosines: Vec<f64>,
    /// `bₖ` for `k = 1, 2, …`, in metres; as many as [`Self::cosines`].
    pub sines: Vec<f64>,
}

impl FourierSection {
    /// A circle of radius `radius`.
    pub fn circle(radius: f64) -> Self {
        Self {
            mean: radius,
            cosines: Vec::new(),
            sines: Vec::new(),
        }
    }

    /// The section from its coefficients in the order
    /// `[a₀, a₁, b₁, a₂, b₂, …]`; a missing last `bₖ` counts as zero.
    pub fn from_coefficients(coefficients: &[f64]) -> Self {
        let mean = coefficients.first().copied().unwrap_or(0.0);
        let rest = coefficients.get(1..).unwrap_or(&[]);
        let cosines = rest.iter().step_by(2).copied().collect::<Vec<_>>();
        let mut sines: Vec<f64> = rest.iter().skip(1).step_by(2).copied().collect();
        sines.resize(cosines.len(), 0.0);
        Self {
            mean,
            cosines,
            sines,
        }
    }

    /// The coefficients in the order `[a₀, a₁, b₁, a₂, b₂, …]`: `2K + 1`
    /// numbers for `K` harmonics.
    pub fn coefficients(&self) -> Vec<f64> {
        let mut all = Vec::with_capacity(1 + 2 * self.harmonics());
        all.push(self.mean);
        for (a, b) in self.cosines.iter().zip(&self.sines) {
            all.push(*a);
            all.push(*b);
        }
        all
    }

    /// The number of harmonics `K`.
    pub fn harmonics(&self) -> usize {
        self.cosines.len()
    }

    /// The radius at angle `theta`, in metres.
    pub fn radius(&self, theta: f64) -> f64 {
        let mut r = self.mean;
        for (index, (a, b)) in self.cosines.iter().zip(&self.sines).enumerate() {
            let k = (index + 1) as f64;
            r += a * (k * theta).cos() + b * (k * theta).sin();
        }
        r
    }

    /// The enclosed area `π a₀² + (π/2) Σ (aₖ² + bₖ²)`, in square metres.
    /// It is the area of the outline only where the radius stays positive
    /// all round, as it does for a fitted star-shaped section.
    pub fn area(&self) -> f64 {
        let harmonics: f64 = self
            .cosines
            .iter()
            .zip(&self.sines)
            .map(|(a, b)| a * a + b * b)
            .sum();
        PI * self.mean * self.mean + 0.5 * PI * harmonics
    }

    /// The least-squares fit with `harmonics` harmonics to `radii` taken at
    /// the equally spaced angles `2πj/N`, `j = 0 … N − 1`. Needs
    /// `N > 2 harmonics`.
    pub fn fit(radii: &[f64], harmonics: usize) -> Result<Self, ShapeError> {
        let n = radii.len();
        if n <= 2 * harmonics || n == 0 {
            return Err(ShapeError::TooFewRays { rays: n, harmonics });
        }
        if radii.iter().any(|r| !r.is_finite()) {
            return Err(ShapeError::NotFinite("a radius"));
        }
        let count = n as f64;
        let mean = radii.iter().sum::<f64>() / count;
        let mut cosines = Vec::with_capacity(harmonics);
        let mut sines = Vec::with_capacity(harmonics);
        for k in 1..=harmonics {
            let (mut a, mut b) = (0.0, 0.0);
            for (j, r) in radii.iter().enumerate() {
                let theta = 2.0 * PI * (k * j) as f64 / count;
                a += r * theta.cos();
                b += r * theta.sin();
            }
            // A harmonic of exactly half the sample count is sampled as a
            // pure alternation and counts once, not twice.
            let weight = if 2 * k == n { 1.0 } else { 2.0 };
            cosines.push(weight * a / count);
            sines.push(weight * b / count);
        }
        Ok(Self {
            mean,
            cosines,
            sines,
        })
    }
}

/// The angle of ray `j` of `rays` equally spaced rays.
pub fn ray_angle(j: usize, rays: usize) -> f64 {
    2.0 * PI * j as f64 / rays.max(1) as f64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_fit_recovers_a_series_exactly() -> Result<(), ShapeError> {
        let truth = FourierSection {
            mean: 0.012,
            cosines: vec![0.0005, 0.003, -0.0004],
            sines: vec![0.0002, 0.0, 0.0001],
        };
        let radii: Vec<f64> = (0..72).map(|j| truth.radius(ray_angle(j, 72))).collect();
        let fitted = FourierSection::fit(&radii, 3)?;
        for (a, b) in fitted.coefficients().iter().zip(truth.coefficients()) {
            assert!((a - b).abs() < 1e-15, "{a} against {b}");
        }
        Ok(())
    }

    #[test]
    fn too_few_rays_are_refused() {
        assert!(FourierSection::fit(&[1.0; 8], 4).is_err());
        assert!(FourierSection::fit(&[1.0; 9], 4).is_ok());
    }
}
