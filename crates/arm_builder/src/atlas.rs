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
    /// The hand moved to its seated place (carpus round 2), if asked for.
    seat: Option<crate::hand_seat::HandSeat>,
    /// The ulna shortened to the measured ulnar variance (joint round 13), if
    /// asked for.
    ulna: Option<crate::ulna_length::UlnaLength>,
    /// Own-mesh stage 3: the measured mean bones in place of the atlas's,
    /// and every other surface carried onto them, if asked for.
    bones: Option<crate::mean_bones::MeanBones>,
    /// The surfaces already carried onto the mean bones, by file.
    carried: std::sync::Mutex<BTreeMap<String, TriangleMesh>>,
    /// Own-mesh stage 8: the humeral head's sphere as carried (centre,
    /// radius) when it has been re-fitted on the bone built on.
    head_refit: Option<(Vector3<f64>, f64)>,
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
            seat: None,
            ulna: None,
            bones: None,
            carried: std::sync::Mutex::new(BTreeMap::new()),
            head_refit: None,
        })
    }

    /// The directory of the atlas surfaces.
    pub fn mesh_directory(&self) -> &Path {
        &self.meshes
    }

    /// The same atlas with every surface where the seated wrist puts it
    /// (`crate::hand_seat`).
    pub fn seated(mut self, seat: Option<crate::hand_seat::HandSeat>) -> Self {
        self.seat = seat;
        self
    }

    /// The same atlas with the ulna shortened (`crate::ulna_length`): its
    /// surface and its styloid tip landmark.
    pub fn with_ulna(mut self, ulna: Option<crate::ulna_length::UlnaLength>) -> Self {
        self.ulna = ulna;
        self
    }

    /// The same atlas on the mean bones (own-mesh stage 3,
    /// `crate::mean_bones`): the three bones replaced, every other surface
    /// carried onto them, and the landmarks and fitted radii carried.
    pub fn with_bones(
        mut self,
        bones: Option<crate::mean_bones::MeanBones>,
    ) -> Result<Self, BuildError> {
        if let Some(found) = &bones {
            let mut landmarks = BTreeMap::new();
            for name in self.landmarks.keys() {
                let inside = name.ends_with("_centre");
                let key = name.trim_end_matches("_centre");
                // The landmark on the bone as built (joint round J28: the
                // reshaped ulna keeps the atlas ulna's corrections, which
                // come first), then carried.
                let x = self.landmark(name)?;
                let (moved, radius) = found.landmark(&x, inside, self.radii.get(key).copied())?;
                if let Some(radius) = radius {
                    self.radii.insert(key.to_string(), radius);
                }
                landmarks.insert(name.clone(), moved);
            }
            self.landmarks = landmarks;
        }
        self.bones = bones;
        Ok(self)
    }

    /// Own-mesh stage 8: the humeral head's radius (`humeral_head`) set to
    /// that of a sphere fitted on the humerus built on. The shoulder's joint
    /// centre (`humeral_head_centre`) stays the carried one: moving it moves
    /// the humerus's long axis, on which the elbow's seat and its fits were
    /// made. Kept for the report: the fitted centre and the carried radius.
    pub fn with_head(mut self, centre: Vector3<f64>, radius: f64) -> Result<Self, BuildError> {
        let carried = self.fitted_radius("humeral_head")?;
        self.radii.insert("humeral_head".into(), radius);
        self.head_refit = Some((centre, carried));
        Ok(self)
    }

    /// The fitted head's centre and the carried radius, if the head was
    /// re-fitted ([`Atlas::with_head`]).
    pub fn head_refit(&self) -> Option<(Vector3<f64>, f64)> {
        self.head_refit
    }

    /// The mean bones, if the atlas is built on them.
    pub fn mean_bones(&self) -> Option<&crate::mean_bones::MeanBones> {
        self.bones.as_ref()
    }

    /// Where the model has a point given on the atlas hand as seated (a
    /// carpal joint centre of the seating file): moved with the hand onto
    /// the mean radius when the atlas is built on the mean bones.
    pub fn on_hand(&self, x: &Vector3<f64>) -> Vector3<f64> {
        self.bones.as_ref().map_or(*x, |b| b.hand_point(x))
    }

    /// The hand's rotation onto the mean radius (identity on the atlas).
    pub fn hand_rotation(&self) -> Matrix3<f64> {
        self.bones
            .as_ref()
            .map_or(Matrix3::identity(), |b| b.hand_motion().0)
    }

    /// The ulna's shortening, if the atlas has one.
    pub fn ulna_length(&self) -> Option<&crate::ulna_length::UlnaLength> {
        self.ulna.as_ref()
    }

    /// The hand's seat, if the atlas has one.
    pub fn seat(&self) -> Option<&crate::hand_seat::HandSeat> {
        self.seat.as_ref()
    }

    /// Radius of a surface fitted to a bone (for example `capitellum` or
    /// `humeral_head`), in metres.
    pub fn fitted_radius(&self, name: &str) -> Result<f64, BuildError> {
        self.radii.get(name).copied().ok_or_else(|| {
            BuildError::Atlas(format!("the atlas records no fitted radius `{name}`"))
        })
    }

    /// Where the ulna as built (shortened, its olecranon's tip extended,
    /// joint rounds 13 and 16) puts the point `x` of the ulna as drawn;
    /// `x` itself when the ulna is as drawn.
    pub fn on_built_ulna(&self, x: &Vector3<f64>) -> Vector3<f64> {
        self.ulna.as_ref().map_or(*x, |ulna| ulna.place(x))
    }

    /// Where the model has the point `x` given on the bones as built before
    /// any carrying: carried by the bones' blend when the atlas is built on
    /// the reshaped ulna (joint round J28); `x` itself otherwise (the mean
    /// bones' landmarks are read on the mean bones themselves).
    pub fn on_reshaped(&self, x: &Vector3<f64>) -> Vector3<f64> {
        match &self.bones {
            Some(bones) if bones.kind == crate::mean_bones::Kind::Reshaped => bones.place(x),
            _ => *x,
        }
    }

    /// The names of the bony landmarks the atlas records.
    pub fn landmark_names(&self) -> impl Iterator<Item = &String> {
        self.landmarks.keys()
    }

    /// A bony landmark in the world frame, in metres.
    pub fn landmark(&self, name: &str) -> Result<Vector3<f64>, BuildError> {
        let found = self
            .landmarks
            .get(name)
            .copied()
            .ok_or_else(|| BuildError::Atlas(format!("the atlas has no landmark `{name}`")))?;
        // On carried bones the landmarks were carried from the ulna as built
        // (`Self::with_bones`).
        Ok(match (&self.ulna, &self.bones, name) {
            (Some(ulna), None, "ulnar_styloid_tip") => ulna.place(&found),
            _ => found,
        })
    }

    /// One atlas surface in the world frame, in metres, with repeated
    /// vertices merged, where the atlas draws it (without the hand's seat):
    /// for a muscle's volume, which moving its tendon with the hand must not
    /// change.
    pub fn mesh_as_drawn(&self, file_id: &str) -> Result<TriangleMesh, BuildError> {
        let unseated = Self {
            meshes: self.meshes.clone(),
            landmarks: BTreeMap::new(),
            radii: BTreeMap::new(),
            seat: None,
            ulna: None,
            bones: None,
            carried: std::sync::Mutex::new(BTreeMap::new()),
            head_refit: None,
        };
        unseated.mesh(file_id)
    }

    /// One atlas surface in the world frame, in metres, with repeated
    /// vertices merged.
    pub fn mesh(&self, file_id: &str) -> Result<TriangleMesh, BuildError> {
        if let Some(bones) = &self.bones {
            if let Some(found) = self
                .carried
                .lock()
                .map_err(|_| BuildError::Atlas("the carried surfaces' lock is poisoned".into()))?
                .get(file_id)
            {
                return Ok(found.clone());
            }
            let mesh = match bones.replaced(file_id) {
                Some(mean) => mean.clone(),
                None => bones.carry(file_id, &self.drawn_mesh(file_id)?)?,
            };
            self.carried
                .lock()
                .map_err(|_| BuildError::Atlas("the carried surfaces' lock is poisoned".into()))?
                .insert(file_id.to_string(), mesh.clone());
            return Ok(mesh);
        }
        self.drawn_mesh(file_id)
    }

    /// One atlas surface in the world frame, seated and with the ulna as
    /// built, before any move onto the mean bones.
    fn drawn_mesh(&self, file_id: &str) -> Result<TriangleMesh, BuildError> {
        let path = self.meshes.join(format!("{file_id}.obj"));
        let text = std::fs::read_to_string(&path).map_err(|source| BuildError::Read {
            path: path.clone(),
            source,
        })?;
        let mut mesh = parse_obj(&text)
            .map_err(|error| BuildError::Atlas(format!("{}: {error}", path.display())))?;
        if let Some(seat) = &self.seat {
            mesh = seat
                .seat_mesh(file_id, &mesh)
                .map_err(|error| BuildError::Atlas(format!("{}: {error}", path.display())))?;
        }
        let mut mesh = mesh
            .transformed(&(to_world_axes() * 1e-3), &Vector3::zeros())
            .map(|moved| moved.welded())
            .map_err(|error| BuildError::Atlas(format!("{}: {error}", path.display())))?;
        if let Some(ulna) = self.ulna.as_ref().filter(|u| u.carries(file_id)) {
            mesh = ulna
                .mesh(file_id, &mesh)
                .map_err(|error| BuildError::Atlas(format!("{}: {error}", path.display())))?;
        }
        Ok(mesh)
    }
}
