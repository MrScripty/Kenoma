//! Reading the anatomy atlas: surfaces and landmarks, converted to the
//! model's world frame.
//!
//! The atlas works in millimetres with x towards the subject's left, y
//! towards the back and z up. The model's world frame is in metres with x
//! forward, y up and z towards the subject's right, so
//! `world = (−y, z, −x)` of the atlas.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use biomech::geometry::mesh::TriangleMesh;
use biomech::geometry::obj::parse_obj;
use nalgebra::{Matrix3, Vector3};

use crate::BuildError;

/// Atlas axes to world axes (no change of unit).
pub fn to_world_axes() -> Matrix3<f64> {
    Matrix3::new(0.0, -1.0, 0.0, 0.0, 0.0, 1.0, -1.0, 0.0, 0.0)
}

/// A position given in atlas axes in metres, in the world frame.
pub fn world_point(atlas_metres: &[f64; 3]) -> Vector3<f64> {
    to_world_axes() * Vector3::new(atlas_metres[0], atlas_metres[1], atlas_metres[2])
}

/// The atlas on disk.
pub struct Atlas {
    meshes: PathBuf,
    landmarks: BTreeMap<String, Vector3<f64>>,
    /// Radii of the surfaces fitted to the bones, in metres, by name.
    radii: BTreeMap<String, f64>,
}

impl Atlas {
    /// Opens the atlas directory (`models/atlas/bodyparts3d`).
    pub fn open(root: &Path) -> Result<Self, BuildError> {
        let path = root.join("landmarks.json");
        let text = std::fs::read_to_string(&path).map_err(|source| BuildError::Read {
            path: path.clone(),
            source,
        })?;
        let value: serde_json::Value =
            serde_json::from_str(&text).map_err(|source| BuildError::Json {
                path: path.clone(),
                source,
            })?;
        let mut landmarks = BTreeMap::new();
        let entries = value
            .get("landmarks")
            .and_then(serde_json::Value::as_array)
            .ok_or_else(|| BuildError::Atlas(format!("{} has no landmark list", path.display())))?;
        for entry in entries {
            let name = entry.get("landmark").and_then(serde_json::Value::as_str);
            let position: Option<Vec<f64>> = entry
                .get("release4_mesh_m")
                .and_then(serde_json::Value::as_array)
                .map(|list| list.iter().filter_map(serde_json::Value::as_f64).collect());
            if let (Some(name), Some(position)) = (name, position) {
                if let [x, y, z] = position[..] {
                    landmarks.insert(name.to_string(), world_point(&[x, y, z]));
                }
            }
        }
        // Radii of fitted surfaces: `fit_details.<bone>.release4.<name>_radius`,
        // in millimetres.
        let mut radii = BTreeMap::new();
        let fits = value
            .get("fit_details")
            .and_then(serde_json::Value::as_object);
        for bone in fits.into_iter().flat_map(|fits| fits.values()) {
            let Some(release) = bone.get("release4").and_then(serde_json::Value::as_object) else {
                continue;
            };
            for (key, entry) in release {
                if let (Some(name), Some(millimetres)) =
                    (key.strip_suffix("_radius"), entry.as_f64())
                {
                    radii.insert(name.to_string(), millimetres * 1e-3);
                }
            }
        }
        Ok(Self {
            meshes: root.join("original").join("release4.0_isa_obj99"),
            landmarks,
            radii,
        })
    }

    /// Radius of a surface fitted to a bone (for example `capitellum` or
    /// `humeral_head`), in metres.
    pub fn fitted_radius(&self, name: &str) -> Result<f64, BuildError> {
        self.radii.get(name).copied().ok_or_else(|| {
            BuildError::Atlas(format!("the atlas records no fitted radius `{name}`"))
        })
    }

    /// A bony landmark in the world frame, in metres.
    pub fn landmark(&self, name: &str) -> Result<Vector3<f64>, BuildError> {
        self.landmarks
            .get(name)
            .copied()
            .ok_or_else(|| BuildError::Atlas(format!("the atlas has no landmark `{name}`")))
    }

    /// One atlas surface in the world frame, in metres, with repeated
    /// vertices merged.
    pub fn mesh(&self, file_id: &str) -> Result<TriangleMesh, BuildError> {
        let path = self.meshes.join(format!("{file_id}.obj"));
        let text = std::fs::read_to_string(&path).map_err(|source| BuildError::Read {
            path: path.clone(),
            source,
        })?;
        let mesh = parse_obj(&text)
            .map_err(|error| BuildError::Atlas(format!("{}: {error}", path.display())))?;
        mesh.transformed(&(to_world_axes() * 1e-3), &Vector3::zeros())
            .map(|moved| moved.welded())
            .map_err(|error| BuildError::Atlas(format!("{}: {error}", path.display())))
    }
}
