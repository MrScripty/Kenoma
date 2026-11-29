//! What a rod says about the stress across a tendon.
//!
//! A rod describes a slender body by its centre line and a cross-section
//! that keeps its shape. At each place along it the rod knows only the
//! section's resultants: the axial force `N`, the shear forces, the bending
//! moments and the torque. Beam theory turns the axial force and a bending
//! moment `M` back into a stress across the section,
//!
//! ```text
//! σ(y) = N / A + M y / I
//! ```
//!
//! with `A` the section's area, `I` its area moment of inertia about the
//! bending axis and `y` measured from the section's centroid
//! ([`beam_stress`]). The recovery is consistent: integrated back over the
//! section, this stress gives `N` and `M` again ([`resultants`]). It is the
//! stress of a homogeneous bar far from where its loads enter; near them,
//! and further in fibre-reinforced material, the stress across the section
//! is not linear in `y`, and a rod cannot say what it is.

/// Beam-theory stress at height `y` (metres, from the centroid) in a
/// homogeneous section of area `area` (m²) and area moment of inertia
/// `inertia` (m⁴) that carries axial force `axial_force` (N) and bending
/// moment `moment` (N·m): `N/A + M y/I`, in pascals.
pub fn beam_stress(axial_force: f64, moment: f64, area: f64, inertia: f64, y: f64) -> f64 {
    axial_force / area + moment * y / inertia
}

/// Area (m²) and area moment of inertia about the centroid (m⁴) of a
/// rectangle `width` wide and `height` high, bent about the axis along its
/// width: `w h` and `w h³ / 12`.
pub fn rectangle(width: f64, height: f64) -> (f64, f64) {
    (width * height, width * height.powi(3) / 12.0)
}

/// Axial force and bending moment of a stress sampled across a section:
/// each sample is `(y, σ, area)`, the height of its centre from the
/// reference line, its stress and the area it stands for. Returns
/// `(Σ σ a, Σ σ y a)`.
pub fn resultants(samples: &[(f64, f64, f64)]) -> (f64, f64) {
    samples
        .iter()
        .fold((0.0, 0.0), |(n, m), &(y, sigma, area)| {
            (n + sigma * area, m + sigma * y * area)
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_beam_stress_integrates_back_to_its_resultants() {
        let (width, height) = (0.004, 0.006);
        let (area, inertia) = rectangle(width, height);
        let (n, m) = (120.0, 0.05);
        // Midpoint samples give the force exactly and the moment short by
        // the factor 1 − 1/n², the midpoint rule's error for y² on n strips.
        let strips = 12;
        let samples: Vec<(f64, f64, f64)> = (0..strips)
            .map(|k| {
                let y = -0.5 * height + height * (k as f64 + 0.5) / strips as f64;
                (y, beam_stress(n, m, area, inertia, y), area / strips as f64)
            })
            .collect();
        let (n2, m2) = resultants(&samples);
        assert!((n2 - n).abs() <= 1e-12 * n);
        let short = 1.0 - 1.0 / (strips * strips) as f64;
        assert!((m2 - m * short).abs() <= 1e-12 * m);
    }
}
