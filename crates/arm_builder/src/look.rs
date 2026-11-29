//! Writes the built model in several poses as Wavefront OBJ files, so that
//! the muscle paths can be looked at against the bones in any mesh viewer.
//!
//! Each pose gives two files: `<pose>_bones.obj` holds every atlas bone
//! surface carried to that pose, one object per atlas file; and
//! `<pose>_muscles.obj` holds each muscle's path as a line, one object per
//! muscle, including the points along the parts that lie on wrapping
//! surfaces. Coordinates are metres in the model's world frame.

use std::fmt::Write as _;
use std::path::Path;

use biomech_arm::Arm;
use nalgebra::DVector;

use crate::atlas::Atlas;
use crate::spec::Spec;
use crate::BuildError;

/// The poses written: a name, and the coordinates that are not zero, in degrees.
const POSES: &[(&str, &[(&str, f64)])] = &[
    ("hanging", &[]),
    ("elbow_90", &[("elbow_flexion", 90.0)]),
    ("elbow_140", &[("elbow_flexion", 140.0)]),
    (
        "elbow_90_pronated",
        &[("elbow_flexion", 90.0), ("forearm_pronation", 75.0)],
    ),
    (
        "elbow_90_supinated",
        &[("elbow_flexion", 90.0), ("forearm_pronation", -80.0)],
    ),
    (
        "wrist_flexed",
        &[("elbow_flexion", 90.0), ("wrist_flexion", 70.0)],
    ),
    (
        "wrist_extended",
        &[("elbow_flexion", 90.0), ("wrist_flexion", -70.0)],
    ),
    (
        "wrist_ulnar",
        &[("elbow_flexion", 90.0), ("wrist_deviation", 28.0)],
    ),
    ("shoulder_flexed_90", &[("shoulder_flexion", 90.0)]),
    ("shoulder_abducted_90", &[("shoulder_abduction", 90.0)]),
    (
        "reach",
        &[
            ("shoulder_flexion", 60.0),
            ("shoulder_abduction", 20.0),
            ("elbow_flexion", 60.0),
        ],
    ),
];

fn save(path: &Path, text: &str) -> Result<(), BuildError> {
    std::fs::write(path, text).map_err(|source| BuildError::Write {
        path: path.to_path_buf(),
        source,
    })
}

/// Writes the files into `directory`, which is created if need be. The
/// atlas pose is written too, as `atlas`.
pub fn write(arm: &Arm, atlas: &Atlas, spec: &Spec, directory: &Path) -> Result<(), BuildError> {
    std::fs::create_dir_all(directory).map_err(|source| BuildError::Write {
        path: directory.to_path_buf(),
        source,
    })?;
    let failed = |error: &dyn std::fmt::Display| BuildError::Spec(error.to_string());
    let mut poses: Vec<(String, DVector<f64>)> = vec![("atlas".into(), arm.reference_pose())];
    for (name, degrees) in POSES {
        let mut q = DVector::zeros(arm.coordinates.len());
        for (coordinate, value) in *degrees {
            if let Some(index) = arm.coordinate(coordinate) {
                q[index] = value.to_radians();
            }
        }
        poses.push(((*name).to_string(), q));
    }
    let skeleton = arm.model.skeleton();
    for (name, q) in &poses {
        let kinematics = skeleton.kinematics(q).map_err(|e| failed(&e))?;
        let (mut bones, mut offset) = (String::new(), 0);
        for body in &arm.bodies {
            let rotation = kinematics.rotation(body.link).map_err(|e| failed(&e))?;
            let origin = kinematics.origin(body.link).map_err(|e| failed(&e))?;
            for file in spec.meshes.get(&body.name).into_iter().flatten() {
                let mesh = atlas.mesh(file)?;
                let _ = writeln!(bones, "o {}_{file}", body.name);
                for vertex in mesh.vertices() {
                    let at = rotation * (vertex - body.reference_origin) + origin;
                    let _ = writeln!(bones, "v {:.6} {:.6} {:.6}", at.x, at.y, at.z);
                }
                for [a, b, c] in mesh.triangles() {
                    let _ = writeln!(
                        bones,
                        "f {} {} {}",
                        *a as usize + offset + 1,
                        *b as usize + offset + 1,
                        *c as usize + offset + 1
                    );
                }
                offset += mesh.vertices().len();
            }
        }
        save(&directory.join(format!("{name}_bones.obj")), &bones)?;

        let (mut lines, mut offset) = (String::new(), 0);
        for muscle in arm.model.muscles() {
            let state = muscle
                .path
                .state_in(skeleton, q, &kinematics)
                .map_err(|error| BuildError::Spec(format!("muscle `{}`: {error}", muscle.name)))?;
            let _ = writeln!(lines, "o {}", muscle.name);
            for point in &state.points {
                let _ = writeln!(lines, "v {:.6} {:.6} {:.6}", point.x, point.y, point.z);
            }
            lines.push('l');
            for index in 0..state.points.len() {
                let _ = write!(lines, " {}", offset + index + 1);
            }
            lines.push('\n');
            offset += state.points.len();
        }
        save(&directory.join(format!("{name}_muscles.obj")), &lines)?;
    }
    println!("wrote {} poses to {}", poses.len(), directory.display());
    Ok(())
}
