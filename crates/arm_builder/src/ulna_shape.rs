//! Joint round J28 (staged): the atlas ulna's shaft turned into valgus to
//! the measured angle against the elbow's axis, its proximal end kept.
//!
//! J27 found the atlas ulna's diaphysis 84.0° from the flexion axis's
//! medial end (`bottlang2000`'s reading), against 95.5 ± 4.4° on the nine
//! MULTIS donors (sexes equal) and 94.6 ± 3.8° from Bottlang: the carrying
//! angle's shortfall is the atlas ulna's shape. J28 read the whole ulna
//! (`tools/research/j28/ulna_profile.py`): the atlas forearm, the radius
//! included, lies about 12° into varus of the donors' from just below the
//! coronoid, while its notch sits on the trochlea as the donors' do.
//!
//! The rule (constructed; `tools/research/j28/reshape.py` derives its
//! numbers, `[ulna_shape]` of `spec.toml`):
//!
//! - every point of the ulna is turned about one axis through the
//!   capitellum's centre, square to the ulna's diaphysis and the flexion
//!   axis, by a share of the turn that rises smoothly (a quintic
//!   smoothstep) from none above the band to all of it below, the band a
//!   stretch of the proximal shaft below the coronoid; above it the
//!   trochlear notch, the coronoid and the olecranon are untouched, so the
//!   seat and the cartilage map stay;
//! - the radius and the hand turn rigidly by the whole turn, so the distal
//!   radio-ulnar joint and the carpus keep their relations; about the
//!   capitellum's centre, the radial head's dish keeps its place on the
//!   capitellum and the capitellum's centre its place against the forearm's
//!   axis (R52a's measurement, which J25's seat holds);
//! - the humerus stays; every other surface and landmark is carried by the
//!   blend of the bones' moves, as on the mean bones (`crate::mean_bones`).
//!
//! The numbers are given in the builder's world frame of the bones as
//! drawn (before the elbow is seated): the default seat pulled back.

use biomech::geometry::mesh::TriangleMesh;
use biomech::spatial::rotation_about;
use nalgebra::{Matrix3, Vector3};
use serde::Deserialize;

use crate::atlas::Atlas;
use crate::mean_bones::{Kind, MeanBones};
use crate::BuildError;

/// `[ulna_shape]` of `spec.toml`.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UlnaShapeSpec {
    /// Build the arm on the reshaped ulna (staged: off by default; the
    /// variant `measured-ulna` turns it on).
    pub on: bool,
    pub source: String,
    /// The donors' mean angle the shaft is turned to, degrees (b2', J27).
    pub diaphysis_deg: f64,
    /// The turn, degrees (positive into valgus).
    pub turn_deg: f64,
    /// The point the turn is about (the capitellum's centre), m.
    pub pivot_m: [f64; 3],
    /// The turn's axis (unit).
    pub axis: [f64; 3],
    /// The ulna's long axis, pointing distally (unit).
    pub along: [f64; 3],
    /// The band over which the turn rises, measured along `along` from the
    /// pivot, m.
    pub band_m: [f64; 2],
    pub note: String,
}

/// The reshape as a map of points.
#[derive(Clone, Debug)]
pub struct Reshape {
    pivot: Vector3<f64>,
    axis: Vector3<f64>,
    along: Vector3<f64>,
    band: [f64; 2],
    turn: f64,
}

/// The quintic smoothstep: 0 below 0, 1 above 1, with zero first and
/// second derivatives at both ends.
fn smoothstep(x: f64) -> f64 {
    let x = x.clamp(0.0, 1.0);
    x * x * x * (x * (6.0 * x - 15.0) + 10.0)
}

impl Reshape {
    pub fn new(spec: &UlnaShapeSpec) -> Result<Self, BuildError> {
        let axis = Vector3::from(spec.axis);
        let along = Vector3::from(spec.along);
        let unit = |v: &Vector3<f64>| (v.norm() - 1.0).abs() < 1e-5;
        if !unit(&axis) || !unit(&along) || spec.band_m[1] <= spec.band_m[0] {
            return Err(BuildError::Spec(
                "[ulna_shape]: `axis` and `along` must be unit vectors and the band must rise"
                    .into(),
            ));
        }
        Ok(Self {
            pivot: Vector3::from(spec.pivot_m),
            axis,
            along,
            band: spec.band_m,
            turn: spec.turn_deg.to_radians(),
        })
    }

    /// The share of the turn at `x`: 0 above the band, 1 below it.
    pub fn share(&self, x: &Vector3<f64>) -> f64 {
        let s = (x - self.pivot).dot(&self.along);
        smoothstep((s - self.band[0]) / (self.band[1] - self.band[0]))
    }

    /// Where the reshaped ulna has the ulna's point `x`.
    pub fn ulna(&self, x: &Vector3<f64>) -> Vector3<f64> {
        self.pivot + rotation_about(&self.axis, self.share(x) * self.turn) * (x - self.pivot)
    }

    /// The whole turn, as a rotation and translation (`R x + t`): the
    /// radius's and the hand's move.
    pub fn rigid(&self) -> (Matrix3<f64>, Vector3<f64>) {
        let r = rotation_about(&self.axis, self.turn);
        (r, self.pivot - r * self.pivot)
    }
}

/// The atlas's bones reshaped by `spec`, as a map the builder carries
/// every other surface and landmark through. `atlas` is the atlas as
/// prepared before (the hand seated, the ulna corrected); `fixed` and
/// `hand` are the surfaces of the thorax's and the hand's bones.
pub fn bones(
    atlas: &Atlas,
    spec: &UlnaShapeSpec,
    fixed: Vec<(String, TriangleMesh)>,
    hand: Vec<(String, TriangleMesh)>,
) -> Result<MeanBones, BuildError> {
    let reshape = Reshape::new(spec)?;
    let (r, t) = reshape.rigid();
    let mut maps = Vec::new();
    for (file, kind) in [
        ("FJ3368", "humerus"),
        (crate::ulna_length::ULNA, "ulna"),
        ("FJ3349", "radius"),
    ] {
        let template = atlas.mesh(file)?;
        let mapped: Vec<Vector3<f64>> = template
            .vertices()
            .iter()
            .map(|p| match kind {
                "ulna" => reshape.ulna(p),
                "radius" => r * p + t,
                _ => *p,
            })
            .collect();
        maps.push((file.to_string(), template, mapped));
    }
    let mut notes = vec![format!(
        "Joint round J28 (staged, `[ulna_shape]`): the atlas ulna's shaft turned {:.2}° into valgus \
         about the capitellum's centre, the turn rising smoothly over {:.1}-{:.1} mm below it along \
         the ulna (the proximal shaft below the coronoid; above, the notch, the coronoid and the \
         olecranon untouched), to the nine MULTIS donors' mean angle between the ulna's diaphysis \
         and the flexion axis, {:.2}° (sexes equal; {}); the radius and the hand turned rigidly \
         with it, the humerus kept; every other surface and landmark carried by the bones' blended \
         moves (crate::mean_bones).",
        spec.turn_deg,
        spec.band_m[0] * 1e3,
        spec.band_m[1] * 1e3,
        spec.diaphysis_deg,
        spec.source,
    )];
    notes.push(format!("`[ulna_shape]` note: {}", spec.note));
    MeanBones::from_maps(Kind::Reshaped, maps, fixed, hand, (r, t), notes)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spec() -> UlnaShapeSpec {
        UlnaShapeSpec {
            on: true,
            source: String::new(),
            diaphysis_deg: 95.0,
            turn_deg: 12.0,
            pivot_m: [0.0, 0.0, 0.0],
            axis: [1.0, 0.0, 0.0],
            along: [0.0, -1.0, 0.0],
            band_m: [0.02, 0.05],
            note: String::new(),
        }
    }

    /// Above the band the ulna is untouched; below it, it turns as the
    /// radius does; across it the move is continuous.
    #[test]
    fn the_notch_stays_and_the_shaft_turns_with_the_radius() -> Result<(), BuildError> {
        let reshape = Reshape::new(&spec())?;
        let (r, t) = reshape.rigid();
        let above = Vector3::new(0.0, -0.015, 0.004);
        assert!((reshape.ulna(&above) - above).norm() < 1e-15);
        let below = Vector3::new(0.003, -0.2, -0.01);
        assert!((reshape.ulna(&below) - (r * below + t)).norm() < 1e-15);
        let mut last = reshape.ulna(&Vector3::new(0.0, -0.019, 0.0));
        for i in 1..=40 {
            let x = Vector3::new(0.0, -0.019 - f64::from(i) * 1e-3, 0.0);
            let moved = reshape.ulna(&x);
            assert!((moved - last).norm() < 2e-3, "a jump at {i} mm");
            last = moved;
        }
        // A positive turn about +x carries -y (distal) towards -z, as the
        // turn about u × L carries the shaft towards L.
        assert!(reshape.ulna(&below).z < below.z);
        Ok(())
    }
}
