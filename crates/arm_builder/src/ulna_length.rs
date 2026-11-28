//! The atlas ulna shortened to the measured ulnar variance (joint round 13;
//! research beats the atlas).
//!
//! Read like for like — joint round 11's dome-against-rim rule along each
//! radius's own distal-shaft axis, as radiographs read variance square to
//! the radius — the seated atlas forearm is +2.69 mm ulna-positive where the
//! three CT wrists of `andreassen2026data` read −0.58, −0.86 and −0.87 mm
//! (`tools/research/jr13/forearm_lengths.py`). The bones' lengths do not say
//! which bone is off: the atlas radius and ulna are 237.5 and 255.1 mm long
//! (Martin's maximum length), a ratio of 0.931 against 0.926–0.936 in
//! Japanese, Korean and Thai men, and both about 1 % under a Korean
//! proportion of stature for 172.8 cm; the radial head sits 0.6 mm proximal
//! of the coronoid's tip (0.8–0.9 mm measured, `doornberg2006`). The ulna's
//! distal end does: its central dome reaches its most distal point, where in
//! each CT wrist the styloid stands 1.3–2.9 mm beyond the dome. So the ulna
//! is shortened (`reports/joint-round13.md` section 1), by 3.85 mm, which
//! reaches the three wrists' mean variance. Joint round 13 took 1.70 mm, the
//! most the carpus's lunate-to-ulna joint space allowed with the carpus as
//! carpus round 1 seated it; joint round 15 re-seated the carpus together
//! with the shortened ulna (`tools/research/jr15/joint_reseat.py`), and all
//! 17 joint spaces stay inside the same wrists' CT windows
//! (`reports/joint-round15.md` section 1). The seating file records the
//! shortening it was solved against, and the builder refuses a different one.
//!
//! Joint round 15's weighted fit of every measured relation
//! (`tools/research/jr15/joint_fit.py`) also seats the ulnar head in the
//! radius's sigmoid notch: the atlas's distal radio-ulnar joint stands 2.4 mm
//! open against 0.12–0.28 mm in the CT wrists. [`UlnaLength::seated`] moves
//! the head by `biomech_arm::forearm_paths::ULNAR_HEAD_SEAT` (2.31 mm towards
//! the radius, 0.91 mm volarly, square to the ulna's line) by the same ramp,
//! and the fit chose 3.86 mm of shortening with it.
//!
//! [`UlnaLength`] moves a point of the ulna at s along its line from the
//! olecranon tip to the ulnar styloid tip by −c w(s) along that line: w = 0
//! over the first 30 % of the line (the elbow's joint surfaces and the
//! proximal attachments are untouched, so the seated elbow fits the same
//! notch), w = 1 over the last 25 mm (the head and styloid move rigidly, so
//! the distal radio-ulnar joint keeps its shape), and linear between (the
//! shaft shortened evenly) **(constructed)**. c is
//! [`biomech_arm::forearm_paths::ULNAR_VARIANCE_CORRECTION`], so the
//! forearm's paths and the bone agree. The ulnar styloid tip landmark moves
//! with the bone.
//!
//! The muscles that arise from the ulna go with it where they lie on it: a
//! vertex of such a muscle's surface within the contact reach of the ulna as
//! drawn takes the bone's move in full, one more than [`SOFT_FALLOFF`]
//! beyond it none, linearly between **(constructed)**, so that a muscle's
//! origin stays where it lay on the bone (pronator quadratus's, on the
//! ulna's distal quarter, would otherwise slide 1.5 mm along its muscle). A
//! muscle's volume, and so its strength, is taken from its surface as drawn
//! (`Atlas::mesh_as_drawn`).

use biomech::geometry::mesh::{MeshError, TriangleMesh};
use nalgebra::Vector3;
use serde::Deserialize;

/// Atlas file of the ulna.
pub const ULNA: &str = "FJ3391";

/// Where the shaft's shortening starts, as a fraction of the line from the
/// olecranon tip to the styloid tip (as `tools/research/jr13/ulna_correction.py`).
const RAMP_START: f64 = 0.30;
/// The distal length moved rigidly, metres.
const HEAD: f64 = 25e-3;
/// How far beyond the contact reach a muscle's surface still follows the
/// bone, metres (constructed).
pub const SOFT_FALLOFF: f64 = 10e-3;

/// `[ulna]` in the specification.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UlnaSpec {
    /// Shorten the ulna to the measured ulnar variance.
    pub correct_variance: bool,
    pub note: String,
}

/// The ulna's shortening, in the world frame, metres.
#[derive(Clone, Debug)]
pub struct UlnaLength {
    olecranon: Vector3<f64>,
    along: Vector3<f64>,
    ramp: (f64, f64),
    shortening: f64,
    /// The ulnar head's move into the radius's sigmoid notch (joint round
    /// 15), world, metres, by the same ramp.
    seat: Vector3<f64>,
    /// The ulna's surface points as drawn, for the muscles' distance to it.
    bone: Vec<Vector3<f64>>,
    /// Surfaces of the muscles that arise from the ulna.
    soft: std::collections::BTreeSet<String>,
    /// Within this distance of the bone a muscle's vertex follows it in full.
    reach: f64,
}

impl UlnaLength {
    /// From the olecranon and ulnar styloid tips as drawn (world, metres)
    /// and the shortening (metres). No muscle follows until
    /// [`Self::carrying`] names them.
    pub fn new(olecranon: Vector3<f64>, styloid: Vector3<f64>, shortening: f64) -> Self {
        let line = styloid - olecranon;
        let length = line.norm();
        Self {
            olecranon,
            along: line / length,
            ramp: (RAMP_START * length, length - HEAD),
            shortening,
            seat: Vector3::zeros(),
            bone: Vec::new(),
            soft: Default::default(),
            reach: 0.0,
        }
    }

    /// The same shortening, carrying the surfaces `soft` (the muscles that
    /// arise from the ulna) where they lie within `reach` of `bone`, the
    /// ulna's surface as drawn (world, metres).
    pub fn carrying(
        mut self,
        bone: &TriangleMesh,
        soft: impl IntoIterator<Item = String>,
        reach: f64,
    ) -> Self {
        self.bone = bone.vertices().to_vec();
        self.soft = soft.into_iter().collect();
        self.reach = reach;
        self
    }

    /// Whether the surface `file` follows the bone.
    pub fn carries(&self, file: &str) -> bool {
        file == ULNA || self.soft.contains(file)
    }

    /// The same correction with the ulnar head also moved by `seat` (world,
    /// metres) by the same ramp: seated in the radius's sigmoid notch
    /// (`biomech_arm::forearm_paths::ULNAR_HEAD_SEAT`, joint round 15).
    pub fn seated(mut self, seat: Vector3<f64>) -> Self {
        self.seat = seat;
        self
    }

    /// The ulnar head's seat, world, metres.
    pub fn seat(&self) -> Vector3<f64> {
        self.seat
    }

    /// The shortening, metres.
    pub fn shortening(&self) -> f64 {
        self.shortening
    }

    /// Where the corrected ulna puts the point `x` of the ulna as drawn.
    pub fn place(&self, x: &Vector3<f64>) -> Vector3<f64> {
        let s = (x - self.olecranon).dot(&self.along);
        let (start, end) = self.ramp;
        let w = ((s - start) / (end - start)).clamp(0.0, 1.0);
        if w == 0.0 {
            *x
        } else {
            x + (self.seat - self.along * self.shortening) * w
        }
    }

    /// The surface `file` (world, metres) with the ulna shortened: the ulna
    /// moved by [`Self::place`], a muscle that arises from it by the share
    /// its distance from the bone gives, anything else unchanged.
    pub fn mesh(&self, file: &str, mesh: &TriangleMesh) -> Result<TriangleMesh, MeshError> {
        if file == ULNA {
            return TriangleMesh::new(
                mesh.vertices().iter().map(|x| self.place(x)).collect(),
                mesh.triangles().to_vec(),
            );
        }
        if !self.soft.contains(file) {
            return Ok(mesh.clone());
        }
        let moved = mesh
            .vertices()
            .iter()
            .map(|x| {
                let moved = self.place(x);
                if moved == *x {
                    return *x;
                }
                let d = self
                    .bone
                    .iter()
                    .map(|b| (b - x).norm_squared())
                    .fold(f64::INFINITY, f64::min)
                    .sqrt();
                let share = (1.0 - (d - self.reach) / SOFT_FALLOFF).clamp(0.0, 1.0);
                if share == 0.0 {
                    *x
                } else {
                    x + (moved - x) * share
                }
            })
            .collect();
        TriangleMesh::new(moved, mesh.triangles().to_vec())
    }

    /// The ulna's surface as the model has it, as an OBJ file in the atlas's
    /// own axes and millimetres (joint round 14): the atlas file `atlas`
    /// (`FJ3391.obj`) line for line, every vertex moved by [`Self::place`]
    /// and the face lines kept, so that the laboratories and the desktop
    /// draw the bone the model uses (`biomech_arm::bone_surfaces`).
    pub fn obj(&self, atlas: &str) -> Result<String, String> {
        let to_world = crate::atlas::to_world_axes() * 1e-3;
        let to_atlas = to_world.transpose() * 1e6;
        let mut out = String::from(DRAWN_HEADER);
        for line in atlas.lines() {
            // Faces keep their vertex numbers only: the atlas's normals no
            // longer fit a moved surface, and are left out with them.
            if let Some(rest) = line.strip_prefix("f ") {
                out.push('f');
                for corner in rest.split_whitespace() {
                    out.push(' ');
                    out.push_str(corner.split('/').next().unwrap_or(corner));
                }
                out.push('\n');
                continue;
            }
            let Some(rest) = line.strip_prefix("v ") else {
                continue;
            };
            let values: Vec<f64> = rest
                .split_whitespace()
                .map(str::parse)
                .collect::<Result<_, _>>()
                .map_err(|error| format!("{ULNA}.obj: {error} in `{line}`"))?;
            let [x, y, z] = values[..] else {
                return Err(format!("{ULNA}.obj: `{line}` is not a vertex"));
            };
            let placed = to_atlas * self.place(&(to_world * Vector3::new(x, y, z)));
            out.push_str(&format!(
                "v {:.6} {:.6} {:.6}\n",
                placed.x, placed.y, placed.z
            ));
        }
        Ok(out)
    }
}

/// Where [`UlnaLength::obj`] is written, under `models/arm/`.
pub const DRAWN: &str = "bones/ulna.obj";

const DRAWN_HEADER: &str = "\
# The right ulna as the arm model has it. Written by `cargo run -p arm_builder`; do not edit.
# From BodyParts3D 4.0 (IS-A archive, 99 % reduction) FJ3391.obj (FMA23467), (c) The Database
# Center for Life Science, CC BY 4.0 (https://creativecommons.org/licenses/by/4.0/; source id
# `bodyparts3d-2009`). Changed: the ulna shortened towards the measured ulnar variance
# (crates/arm_builder/src/ulna_length.rs; reports/joint-round13.md and joint-round14.md). Atlas axes (x to the body's left, y to its back, z up), millimetres; the
# atlas file's vertices and faces in its order (its normals left out).
";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_elbow_end_stays_and_the_head_moves_by_the_shortening() {
        let olecranon = Vector3::new(0.0, 1.0, 0.0);
        let styloid = Vector3::new(0.0, 0.75, 0.0);
        let ulna = UlnaLength::new(olecranon, styloid, 3.5e-3);
        let notch = Vector3::new(0.01, 0.98, 0.0);
        assert_eq!(ulna.place(&notch), notch);
        let head = ulna.place(&Vector3::new(0.0, 0.76, 0.0));
        assert!((head - Vector3::new(0.0, 0.7635, 0.0)).norm() < 1e-12);
        // Mid-shaft moves part of the way, along the line.
        let mid = ulna.place(&Vector3::new(0.0, 0.85, 0.0));
        assert!(mid.y > 0.85 && mid.y < 0.8535 && mid.x == 0.0);
    }
}
