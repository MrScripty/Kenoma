//! Tissue round 14: a muscle's surface scaled to a measured size.
//!
//! The atlas man's elbow flexors are not in the proportions measured in
//! living arms: the atlas draws a biceps 2.2 times its brachialis, where
//! ten young adults' MRI gives them equal volumes (`holzbaur2007vol`;
//! report P22, sections 3.4–3.5). `spec.toml` gives such a muscle a volume
//! factor (`size`), the line muscle's peak force follows it through its
//! cross-section (`crate::muscles`), and here its surface is scaled to the
//! same volume. The committed tissue is built so since the owner's ruling
//! of 2026-11-19, after tissue round 16's 2 kg curls on the scaled bodies
//! were met (tissue round 14's had stalled, report
//! `tissue-round14-defaults.md`); the variant `sizes-atlas`
//! (`models/arm/variants.toml`) keeps the atlas sizes.
//!
//! How, and why so:
//!
//! - **Across its own axis only.** The axis is the line from the centre of
//!   the origin to the centre of the insertion. Each vertex moves square to
//!   that axis; nothing moves along it. A muscle's length is set by its
//!   attachments and the joint angles, and in the measurements muscle
//!   length follows the size of the bones (`holzbaur2007vol`: radius length
//!   explains 48 % of its variance), not the muscle's volume. A muscle of
//!   another size at the same length differs in its cross-sections.
//! - **The attachments stay on their measured footprints.** The vertices of
//!   the origin, the insertion and any held area (tissue-spec.toml's
//!   footprints and the contact rule) do not move.
//! - **The belly, not the free tendons.** The scale fades from full where a
//!   section is at least [`BELLY_SHARE`] of the largest (the builder's rule
//!   for the belly, `tissue-report.md`) to none where it is below
//!   [`TENDON_SHARE`] (the free tendons of these surfaces are 2–7 % of the
//!   largest section; P22, section 3.1). Free tendons keep their measured
//!   cross-sections (`tissue-spec.toml`, `[[tendons]]`).
//! - **Off the bone it lies on.** A vertex within [`BONE_BAND`] of a bone's
//!   surface takes less of the scale, none within the contact reach, so
//!   that a muscle lying on bone (brachialis on the front of the humerus,
//!   brachioradialis on its ridge) keeps that face where it is, and grows or
//!   shrinks on its free side, not into the bone or away from it. Each
//!   vertex moves along its own direction from its section's centre.
//!
//! One transverse scale of the belly is found by bisection so that the
//! whole surface encloses the factor times its volume. The overlap this
//! leaves with bones and neighbours is removed afterwards with every other
//! overlap (`crate::tissue_overlap`), which also gives each muscle back the
//! volume found here.

use biomech::geometry::mesh::TriangleMesh;
use nalgebra::Vector3;

use super::section;
use crate::surface::Surface;
use crate::BuildError;

/// Sections at least this share of the largest are belly: full scale.
/// The builder's rule for the belly (`tissue-report.md`; P22 section 3.1).
pub const BELLY_SHARE: f64 = 0.25;

/// Sections below this share of the largest are free tendon: no scale.
/// P22 section 3.1: the free tendons of these surfaces are 2–7 % of the
/// largest section, and 10 % is where an axial MRI slice shows muscle.
pub const TENDON_SHARE: f64 = 0.10;

/// Distance from a bone beyond the contact reach over which a vertex
/// comes to take the full scale, in metres. Chosen: 5 mm, more than the
/// largest transverse move of a scaled belly's face (about 0.3 of a 15 mm
/// radius), so that a face near the bone does not reach it.
pub const BONE_BAND: f64 = 0.005;

/// How far beside a vertex its section is taken, in metres.
const BESIDE: f64 = 1e-6;

/// What scaling did to one surface.
#[derive(Clone, Debug)]
pub struct Scaled {
    pub mesh: TriangleMesh,
    /// The volumes before and after, in cubic metres.
    pub volume_before: f64,
    pub volume_after: f64,
    /// The transverse scale of the belly (the square root of the factor
    /// for a surface that is all belly).
    pub belly_scale: f64,
    /// The largest section before and after, in square metres.
    pub largest_before: f64,
    pub largest_after: f64,
    /// Largest move of a vertex, in metres.
    pub largest_move: f64,
}

/// `surface` scaled so that it encloses `factor` times its volume, with the
/// vertices marked in `fixed` unmoved; `bone_distance` is each vertex's
/// distance from the nearest bone (negative inside one) and `reach` the
/// contact reach; `origin` and `insertion` are the centres of the muscle's
/// two ends.
pub fn scaled(
    surface: &Surface,
    fixed: &[bool],
    bone_distance: &[f64],
    reach: f64,
    origin: &Vector3<f64>,
    insertion: &Vector3<f64>,
    factor: f64,
) -> Result<Scaled, BuildError> {
    if !(factor.is_finite() && factor > 0.0) {
        return Err(BuildError::Spec(format!(
            "a size factor must be a positive number, not {factor}"
        )));
    }
    let mesh = &surface.mesh;
    let axis = (insertion - origin)
        .try_normalize(1e-9)
        .ok_or_else(|| BuildError::Spec("a scaled muscle's two ends coincide".into()))?;
    let level = |p: &Vector3<f64>| (p - origin).dot(&axis);
    let across = |v: Vector3<f64>| v - axis * v.dot(&axis);

    // Each vertex's section on the unscaled surface: its area and centre.
    // The plane is put a micrometre beside the vertex, so that it does not
    // pass exactly through the vertex's own ring of a sliced surface.
    let sections: Vec<Option<(f64, Vector3<f64>)>> = mesh
        .vertices()
        .iter()
        .map(|p| {
            section(mesh, origin, &axis, level(p) + BESIDE)
                .or_else(|| section(mesh, origin, &axis, level(p) - BESIDE))
        })
        .collect();
    let largest = largest_section(mesh, origin, &axis);
    if largest <= 0.0 {
        return Err(BuildError::Spec(
            "a scaled muscle has no cross-section".into(),
        ));
    }
    // Per vertex: the share of the scale it takes and the centre of its
    // section, which it is scaled about.
    let mut plan: Vec<Option<(f64, Vector3<f64>)>> = Vec::with_capacity(mesh.vertices().len());
    for (v, section) in sections.iter().enumerate() {
        let Some((area, centre)) = section.as_ref().filter(|_| !fixed[v]) else {
            plan.push(None);
            continue;
        };
        let share = smoothstep((area / largest - TENDON_SHARE) / (BELLY_SHARE - TENDON_SHARE))
            * smoothstep((bone_distance[v] - reach) / BONE_BAND);
        plan.push((share > 0.0).then_some((share, *centre)));
    }
    let place = |scale: f64| -> Vec<Vector3<f64>> {
        mesh.vertices()
            .iter()
            .zip(&plan)
            .map(|(p, step)| match step {
                Some((share, about)) => p + across(p - about) * ((scale - 1.0) * share),
                None => *p,
            })
            .collect()
    };
    let volume_of = |positions: Vec<Vector3<f64>>| -> Result<(f64, TriangleMesh), BuildError> {
        let built = TriangleMesh::new(positions, mesh.triangles().to_vec())
            .map_err(|error| BuildError::Atlas(format!("a scaled muscle: {error}")))?;
        Ok((built.signed_volume().abs(), built))
    };
    let before = mesh.signed_volume().abs();
    let want = before * factor;
    // The volume rises with the scale; bracket it and bisect.
    let (mut low, mut high) = (0.2_f64, 3.0_f64);
    let (low_volume, _) = volume_of(place(low))?;
    let (high_volume, _) = volume_of(place(high))?;
    if !(low_volume < want && want < high_volume) {
        return Err(BuildError::Spec(format!(
            "a size factor of {factor} lies outside what scaling the belly from 0.2 to 3 times \
             reaches ({:.3} to {:.3})",
            low_volume / before,
            high_volume / before
        )));
    }
    for _ in 0..80 {
        let middle = 0.5 * (low + high);
        if volume_of(place(middle))?.0 < want {
            low = middle;
        } else {
            high = middle;
        }
    }
    let belly_scale = 0.5 * (low + high);
    let positions = place(belly_scale);
    let largest_move = positions
        .iter()
        .zip(mesh.vertices())
        .map(|(a, b)| (a - b).norm())
        .fold(0.0, f64::max);
    let (volume_after, built) = volume_of(positions)?;
    let largest_after = largest_section(&built, origin, &axis);
    Ok(Scaled {
        mesh: built,
        volume_before: before,
        volume_after,
        belly_scale,
        largest_before: largest,
        largest_after,
        largest_move,
    })
}

/// The largest section square to `axis`, sampled every half millimetre
/// over the surface's extent, in square metres.
fn largest_section(mesh: &TriangleMesh, origin: &Vector3<f64>, axis: &Vector3<f64>) -> f64 {
    let (low, high) = mesh
        .vertices()
        .iter()
        .map(|p| (p - origin).dot(axis))
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), h| {
            (a.min(h), b.max(h))
        });
    let steps = ((high - low) / 0.0005).ceil().max(1.0) as usize;
    (0..=steps)
        .filter_map(|k| {
            section(
                mesh,
                origin,
                axis,
                low + (high - low) * k as f64 / steps as f64,
            )
        })
        .map(|(area, _)| area)
        .fold(0.0, f64::max)
}

/// 0 below 0, 1 above 1, and a smooth cubic between.
fn smoothstep(x: f64) -> f64 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A closed box from (0,0,0) to (1, 1, 10) cm along z, cut in slices so
    /// that every level has vertices.
    fn bar() -> Result<TriangleMesh, BuildError> {
        let mut vertices = Vec::new();
        let mut triangles = Vec::new();
        let slices = 20;
        let ring = [(0.0, 0.0), (0.01, 0.0), (0.01, 0.01), (0.0, 0.01)];
        for k in 0..=slices {
            let z = 0.1 * f64::from(k) / f64::from(slices);
            for (x, y) in ring {
                vertices.push(Vector3::new(x, y, z));
            }
        }
        for k in 0..slices {
            for side in 0..4u32 {
                let a = 4 * k + side;
                let b = 4 * k + (side + 1) % 4;
                let (c, d) = (a + 4, b + 4);
                // The corners listed from different starts on alternate
                // sides, so that the corner alone on its side of a plane is
                // at every place in the list, above and below it.
                if side % 2 == 0 {
                    triangles.push([a, b, d]);
                    triangles.push([a, d, c]);
                } else {
                    triangles.push([d, a, b]);
                    triangles.push([c, a, d]);
                }
            }
        }
        let top = 4 * slices;
        triangles.push([0, 2, 1]);
        triangles.push([0, 3, 2]);
        triangles.push([top, top + 1, top + 2]);
        triangles.push([top, top + 2, top + 3]);
        TriangleMesh::new(vertices, triangles).map_err(|e| BuildError::Atlas(e.to_string()))
    }

    #[test]
    fn a_section_of_the_bar_is_its_square() -> Result<(), BuildError> {
        let mesh = bar()?;
        let (area, centre) = section(&mesh, &Vector3::zeros(), &Vector3::z(), 0.0525)
            .ok_or_else(|| BuildError::Spec("the plane misses the bar".into()))?;
        println!("section {} cm², centre {centre:?}", area * 1e4);
        assert!((area - 1e-4).abs() < 1e-12, "{area}");
        // The same plane seen from the other end: every triangle's corners
        // change sides.
        let (area, _) = section(&mesh, &Vector3::new(0.0, 0.0, 0.1), &-Vector3::z(), 0.0475)
            .ok_or_else(|| BuildError::Spec("the plane misses the bar".into()))?;
        assert!(
            (area - 1e-4).abs() < 1e-12,
            "seen from the other end: {area}"
        );
        Ok(())
    }

    #[test]
    fn a_free_bar_takes_the_factor_across_its_axis_only() -> Result<(), BuildError> {
        let surface = Surface::new(bar()?);
        let fixed = vec![false; surface.mesh.vertices().len()];
        let ends = (
            Vector3::new(0.005, 0.005, 0.0),
            Vector3::new(0.005, 0.005, 0.1),
        );
        let far = vec![1.0; fixed.len()];
        let found = scaled(&surface, &fixed, &far, 0.002, &ends.0, &ends.1, 1.67)?;
        assert!((found.volume_after / found.volume_before - 1.67).abs() < 1e-9);
        // All belly: the transverse scale is the square root of the factor,
        // and no vertex moves along the axis.
        assert!((found.belly_scale - 1.67_f64.sqrt()).abs() < 1e-6);
        for (a, b) in found.mesh.vertices().iter().zip(surface.mesh.vertices()) {
            assert!((a.z - b.z).abs() < 1e-15);
        }
        Ok(())
    }

    #[test]
    fn a_face_on_bone_stays_and_the_free_side_grows() -> Result<(), BuildError> {
        let surface = Surface::new(bar()?);
        // A bone along the face x = 0, as under a fleshy origin; its middle
        // third bound.
        let distance: Vec<f64> = surface.mesh.vertices().iter().map(|p| p.x).collect();
        let fixed: Vec<bool> = surface
            .mesh
            .vertices()
            .iter()
            .map(|p| p.x == 0.0 && (0.033..0.067).contains(&p.z))
            .collect();
        let ends = (
            Vector3::new(0.005, 0.005, 0.0),
            Vector3::new(0.005, 0.005, 0.1),
        );
        let found = scaled(&surface, &fixed, &distance, 0.002, &ends.0, &ends.1, 1.5)?;
        assert!((found.volume_after / found.volume_before - 1.5).abs() < 1e-9);
        for (a, b) in found.mesh.vertices().iter().zip(surface.mesh.vertices()) {
            if b.x == 0.0 {
                // On the bone: unmoved.
                assert_eq!(a, b);
            } else {
                // The free face moves away from the bone.
                assert!(a.x > b.x);
            }
        }
        Ok(())
    }
}
