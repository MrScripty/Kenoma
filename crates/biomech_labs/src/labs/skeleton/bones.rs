//! The arm bones drawn by the skeleton labs.
//!
//! The surfaces are the right humerus, radius and ulna of the BodyParts3D
//! atlas (see `crates/biomech_labs/assets/README.md`). The atlas gives them in
//! millimetres with x toward the body's left, y toward the back and z up. Here
//! they are converted to metres in the labs' world axes (x forward, y up, z to
//! the body's right) and re-expressed in two joint frames:
//!
//! - the humerus in a frame whose origin is the centre of the head of the
//!   humerus (the shoulder), with +y pointing from the elbow to the shoulder;
//! - the radius and ulna in a frame whose origin is the centre of the elbow,
//!   with +y pointing from the wrist to the elbow.
//!
//! In both frames +z lies along the elbow's bending axis, toward the outside
//! of the arm, and +x points forward. The landmarks were estimated by fitting
//! spheres and circles to the joint surfaces with
//! `tools/meshes/bone_landmarks.py`.

use nalgebra::{Matrix3, Vector3};

use crate::view::{Item, Role};
use crate::LabError;

const HUMERUS_OBJ: &str = include_str!("../../../assets/bones/humerus.obj");
const RADIUS_OBJ: &str = include_str!("../../../assets/bones/radius.obj");
/// The ulna as the model has it (joint round 14: shortened and its head
/// reshaped to the measurements), not the atlas's.
const ULNA_OBJ: &str = biomech_arm::bone_surfaces::ULNA_OBJ;

// Landmarks in atlas coordinates, millimetres.
const SHOULDER: [f64; 3] = [-162.8, -76.1, 1314.8];
const TROCHLEA: [f64; 3] = [-201.0, -71.0, 1041.7];
const CAPITULUM: [f64; 3] = [-224.6, -68.7, 1044.5];
const RADIAL_HEAD: [f64; 3] = [-230.5, -72.9, 1030.2];
const ULNAR_HEAD: [f64; 3] = [-237.9, -113.6, 810.5];
const WRIST: [f64; 3] = [-256.2, -115.1, 805.5];

/// Atlas millimetres to world metres: x forward, y up, z to the body's right.
fn to_world(atlas: [f64; 3]) -> Vector3<f64> {
    Vector3::new(-atlas[1], atlas[2], -atlas[0]) * 1e-3
}

/// A frame at `origin` whose +y is `up` and whose +z is `side` made perpendicular to it.
fn frame(up: &Vector3<f64>, side: &Vector3<f64>) -> Matrix3<f64> {
    let y = up.normalize();
    let z = (side - y * side.dot(&y)).normalize();
    Matrix3::from_columns(&[y.cross(&z), y, z])
}

/// One bone surface in a joint frame, in metres.
pub(crate) struct Surface {
    vertices: Vec<Vector3<f64>>,
    triangles: Vec<[u32; 3]>,
}

impl Surface {
    fn parse(text: &str, origin: &Vector3<f64>, axes: &Matrix3<f64>) -> Result<Self, LabError> {
        let malformed = || LabError::Model("a bone surface file is malformed".into());
        let mut vertices = Vec::new();
        let mut triangles = Vec::new();
        for line in text.lines() {
            let mut parts = line.split_whitespace();
            match parts.next() {
                Some("v") => {
                    let mut atlas = [0.0; 3];
                    for value in &mut atlas {
                        *value = parts
                            .next()
                            .and_then(|token| token.parse().ok())
                            .ok_or_else(malformed)?;
                    }
                    vertices.push(axes.transpose() * (to_world(atlas) - origin));
                }
                Some("f") => {
                    let mut corners = [0_u32; 3];
                    for corner in &mut corners {
                        // "12", "12/3" and "12//7" all start with the vertex number.
                        let index: u32 = parts
                            .next()
                            .and_then(|token| token.split('/').next())
                            .and_then(|token| token.parse().ok())
                            .ok_or_else(malformed)?;
                        *corner = index.checked_sub(1).ok_or_else(malformed)?;
                    }
                    triangles.push(corners);
                }
                _ => {}
            }
        }
        let count = vertices.len() as u32;
        if vertices.is_empty() || triangles.iter().flatten().any(|&index| index >= count) {
            return Err(malformed());
        }
        Ok(Self {
            vertices,
            triangles,
        })
    }

    /// The surface drawn with its frame at `origin`, turned by `rotation`
    /// (columns are the frame's axes in the world) and enlarged by `scale`.
    pub(crate) fn item(
        &self,
        rotation: &Matrix3<f64>,
        origin: &Vector3<f64>,
        scale: f64,
        role: Role,
    ) -> Item {
        // A hundredth of a millimetre is finer than any screen and keeps the frame small.
        let round = |value: f64| (value * 1e5).round() / 1e5;
        let vertices = self
            .vertices
            .iter()
            .map(|local| {
                let world = origin + rotation * local * scale;
                [round(world.x), round(world.y), round(world.z)]
            })
            .collect();
        Item::Mesh {
            vertices,
            triangles: self.triangles.clone(),
            role,
        }
    }

    #[cfg(test)]
    fn bounds(&self) -> (Vector3<f64>, Vector3<f64>) {
        let mut low = Vector3::repeat(f64::INFINITY);
        let mut high = Vector3::repeat(f64::NEG_INFINITY);
        for vertex in &self.vertices {
            low = low.inf(vertex);
            high = high.sup(vertex);
        }
        (low, high)
    }
}

/// The three atlas bones and the landmarks the labs need.
pub(crate) struct Bones {
    /// In the shoulder frame.
    pub(crate) humerus: Surface,
    /// In the elbow frame.
    pub(crate) ulna: Surface,
    /// In the elbow frame.
    pub(crate) radius: Surface,
    /// Shoulder centre to elbow centre on the atlas bones, in metres.
    pub(crate) upper_arm_length: f64,
    /// Elbow centre to wrist centre on the atlas bones, in metres.
    pub(crate) forearm_length: f64,
    /// Centre of the radial head in the elbow frame: the upper end of the
    /// axis the radius turns about.
    pub(crate) radial_head: Vector3<f64>,
    /// Centre of the head of the ulna in the elbow frame: the lower end of
    /// that axis.
    pub(crate) ulnar_head: Vector3<f64>,
}

impl Bones {
    pub(crate) fn load() -> Result<Self, LabError> {
        let shoulder = to_world(SHOULDER);
        let (trochlea, capitulum) = (to_world(TROCHLEA), to_world(CAPITULUM));
        let elbow = (trochlea + capitulum) * 0.5;
        let wrist = to_world(WRIST);
        let bending_axis = capitulum - trochlea;
        let shoulder_axes = frame(&(shoulder - elbow), &bending_axis);
        let elbow_axes = frame(&(elbow - wrist), &bending_axis);
        let in_elbow_frame = |atlas: [f64; 3]| elbow_axes.transpose() * (to_world(atlas) - elbow);
        Ok(Self {
            humerus: Surface::parse(HUMERUS_OBJ, &shoulder, &shoulder_axes)?,
            ulna: Surface::parse(ULNA_OBJ, &elbow, &elbow_axes)?,
            radius: Surface::parse(RADIUS_OBJ, &elbow, &elbow_axes)?,
            upper_arm_length: (shoulder - elbow).norm(),
            forearm_length: (elbow - wrist).norm(),
            radial_head: in_elbow_frame(RADIAL_HEAD),
            ulnar_head: in_elbow_frame(ULNAR_HEAD),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bones_sit_in_their_joint_frames_at_life_size() -> Result<(), LabError> {
        let bones = Bones::load()?;
        // Lengths between the fitted joint centres (tools/meshes/bone_landmarks.py).
        assert!((bones.upper_arm_length - 0.2763).abs() < 2e-4);
        assert!((bones.forearm_length - 0.2457).abs() < 2e-4);
        // The humerus hangs below the shoulder: its head reaches about one head
        // radius (22 mm) above the origin and its lower end lies just past the elbow.
        let (low, high) = bones.humerus.bounds();
        assert!(
            high.y > 0.015 && high.y < 0.03,
            "top of the humerus at {}",
            high.y
        );
        assert!(low.y < -bones.upper_arm_length && low.y > -bones.upper_arm_length - 0.03);
        // Forearm bones run from just above the elbow (the olecranon) to the wrist.
        for bone in [&bones.ulna, &bones.radius] {
            let (low, high) = bone.bounds();
            assert!(high.y < 0.03 && high.y > -0.03);
            assert!(low.y < -bones.forearm_length + 0.02 && low.y > -bones.forearm_length - 0.02);
            assert!(low.x > -0.06 && high.x < 0.06 && low.z > -0.06 && high.z < 0.06);
        }
        // In the palm-forward pose the radius lies on the outer (+z) side of the ulna.
        let centre = |surface: &Surface| {
            surface.vertices.iter().sum::<Vector3<f64>>() / surface.vertices.len() as f64
        };
        assert!(centre(&bones.radius).z > centre(&bones.ulna).z + 0.01);
        // The forearm's turning axis runs from the outer side of the elbow to the
        // inner side of the wrist.
        assert!(bones.radial_head.z > 0.005 && bones.radial_head.y.abs() < 0.03);
        assert!(
            bones.ulnar_head.z < 0.0 && (bones.ulnar_head.y + bones.forearm_length).abs() < 0.02
        );
        Ok(())
    }

    #[test]
    fn atlas_axes_map_to_a_right_handed_world() {
        // Atlas x is the body's left, y its back, z up.
        assert_eq!(to_world([1000.0, 0.0, 0.0]), Vector3::new(0.0, 0.0, -1.0));
        assert_eq!(to_world([0.0, 1000.0, 0.0]), Vector3::new(-1.0, 0.0, 0.0));
        assert_eq!(to_world([0.0, 0.0, 1000.0]), Vector3::new(0.0, 1.0, 0.0));
        let axes = Matrix3::from_columns(&[
            to_world([1000.0, 0.0, 0.0]),
            to_world([0.0, 1000.0, 0.0]),
            to_world([0.0, 0.0, 1000.0]),
        ]);
        assert!((axes.determinant() - 1.0).abs() < 1e-15);
    }
}
