//! The bone surfaces of the arm model, as assets the scene places by name.
//!
//! The model file lists, for each body, the atlas files drawn with it
//! (`bodies[].meshes`). Every such file is embedded here from
//! `crates/biomech_labs/assets` (see the README there for where each comes
//! from and what was done to it). The atlas gives positions in millimetres
//! with x toward the body's left, y toward its back and z up; the model's
//! world frame is in metres with x forward, y up and z toward the body's
//! right, so `world = (−y, z, −x) / 1000`.
//!
//! Each surface becomes one asset, named by its atlas file id and expressed
//! in the frame of the body that carries it: the frame whose origin is the
//! body's joint centre and whose axes are parallel to the world's in the
//! pose of the atlas. A frame then draws the asset at the body's current
//! position and orientation.

use std::collections::HashMap;

use biomech::multibody::Kinematics;
use biomech_arm::Arm;
use nalgebra::Vector3;

use super::support::{point, skeleton_error};
use crate::view::{Item, MeshAsset, Role};
use crate::LabError;

macro_rules! embedded {
    ($($id:literal => $path:literal),* $(,)?) => {
        &[$(($id, include_str!(concat!("../../../assets/", $path)))),*]
    };
}

/// Atlas file id and the text of the embedded surface file.
const SURFACES: &[(&str, &str)] = embedded! {
    "FJ3368" => "bones/humerus.obj",
    "FJ3349" => "bones/radius.obj",
    "FJ3193" => "arm/FJ3193.obj",
    "FJ3194" => "arm/FJ3194.obj",
    "FJ3196" => "arm/FJ3196.obj",
    "FJ3197" => "arm/FJ3197.obj",
    "FJ3198" => "arm/FJ3198.obj",
    "FJ3292" => "arm/FJ3292.obj",
    "FJ3303" => "arm/FJ3303.obj",
    "FJ3304" => "arm/FJ3304.obj",
    "FJ3306" => "arm/FJ3306.obj",
    "FJ3322" => "arm/FJ3322.obj",
    "FJ3323" => "arm/FJ3323.obj",
    "FJ3325" => "arm/FJ3325.obj",
    "FJ3326" => "arm/FJ3326.obj",
    "FJ3327" => "arm/FJ3327.obj",
    "FJ3350" => "arm/FJ3350.obj",
    "FJ3352" => "arm/FJ3352.obj",
    "FJ3354" => "arm/FJ3354.obj",
    "FJ3356" => "arm/FJ3356.obj",
    "FJ3358" => "arm/FJ3358.obj",
    "FJ3361" => "arm/FJ3361.obj",
    "FJ3362" => "arm/FJ3362.obj",
    "FJ3367" => "arm/FJ3367.obj",
    "FJ3374" => "arm/FJ3374.obj",
    "FJ3382" => "arm/FJ3382.obj",
    "FJ3383" => "arm/FJ3383.obj",
    "FJ3384" => "arm/FJ3384.obj",
    "FJ3388" => "arm/FJ3388.obj",
    "FJ3389" => "arm/FJ3389.obj",
    "FJ3390" => "arm/FJ3390.obj",
};

/// Positions are kept to a hundredth of a millimetre, finer than any screen:
/// this many steps to the metre. Dividing a whole number of steps by it gives
/// the nearest number to that decimal, which is short when written out.
const STEPS_PER_METRE: f64 = 1e5;

/// Atlas millimetres to world metres.
fn to_world(atlas: [f64; 3]) -> Vector3<f64> {
    Vector3::new(-atlas[1], atlas[2], -atlas[0]) * 1e-3
}

/// Reads one surface file into an asset whose positions are relative to
/// `origin` (world metres). Corners at the same position are merged, so the
/// surface is shaded smoothly, and triangles that collapse are dropped.
#[cfg(test)]
fn asset(name: &str, text: &str, origin: &Vector3<f64>) -> Result<MeshAsset, LabError> {
    placed_asset(name, text, origin, None)
}

/// As [`asset`], with the surface first moved to where the model places it
/// (`R x + t` in the world frame; the seated wrist of carpus round 2).
fn placed_asset(
    name: &str,
    text: &str,
    origin: &Vector3<f64>,
    placement: Option<&(nalgebra::Matrix3<f64>, Vector3<f64>)>,
) -> Result<MeshAsset, LabError> {
    let malformed = || LabError::Model(format!("the bone surface {name} is malformed"));
    let mut vertices: Vec<[f64; 3]> = Vec::new();
    let mut merged: HashMap<[i64; 3], u32> = HashMap::new();
    // Index in `vertices` of each `v` line of the file.
    let mut remap: Vec<u32> = Vec::new();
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
                let world = to_world(atlas);
                let world = placement.map_or(world, |(r, t)| r * world + t);
                let local = world - origin;
                let key = [local.x, local.y, local.z]
                    .map(|value| (value * STEPS_PER_METRE).round() as i64);
                let next = vertices.len() as u32;
                let index = *merged.entry(key).or_insert(next);
                if index == next {
                    vertices.push(key.map(|steps| steps as f64 / STEPS_PER_METRE));
                }
                remap.push(index);
            }
            Some("f") => {
                let mut corners = [0_u32; 3];
                for corner in &mut corners {
                    // "12", "12/3" and "12//7" all start with the vertex number.
                    let listed: usize = parts
                        .next()
                        .and_then(|token| token.split('/').next())
                        .and_then(|token| token.parse().ok())
                        .ok_or_else(malformed)?;
                    *corner = listed
                        .checked_sub(1)
                        .and_then(|index| remap.get(index).copied())
                        .ok_or_else(malformed)?;
                }
                let [a, b, c] = corners;
                if a != b && b != c && c != a {
                    triangles.push(corners);
                }
            }
            _ => {}
        }
    }
    let found = MeshAsset {
        name: name.into(),
        vertices,
        triangles,
    };
    found
        .validate()
        .map_err(|error| LabError::Model(error.to_string()))?;
    Ok(found)
}

/// How a drawing of an arm is laid into a scene.
#[derive(Clone, Copy, Debug)]
pub(super) struct Layout {
    /// Size of the arm relative to the atlas's: 1 unless it has been scaled
    /// to another person.
    pub(super) scale: f64,
    /// Size of the drawing relative to the arm it shows; 1 is life size.
    pub(super) zoom: f64,
    /// A point of the arm, where the arm's own coordinates have it...
    pub(super) pivot: Vector3<f64>,
    /// ...and where the scene shows that point.
    pub(super) at: Vector3<f64>,
}

impl Layout {
    /// The arm drawn where it is, at its own size.
    pub(super) fn life_size() -> Self {
        Self {
            scale: 1.0,
            zoom: 1.0,
            pivot: Vector3::zeros(),
            at: Vector3::zeros(),
        }
    }

    /// Where the scene shows a point of the arm.
    pub(super) fn point(&self, of_arm: &Vector3<f64>) -> Vector3<f64> {
        self.at + (of_arm - self.pivot) * self.zoom
    }
}

/// The bone surfaces of an arm and the body each one moves with.
pub(super) struct Bones {
    assets: Vec<MeshAsset>,
    /// Name of the body that carries each asset, in the same order.
    bodies: Vec<String>,
    /// The outermost corners of each asset, in the asset's own frame, in the
    /// same order (see [`outermost`]).
    extremes: Vec<Vec<Vector3<f64>>>,
}

/// The corners of a surface that lie furthest out in each of 98 directions:
/// from the middle of a cube to a grid of five by five points on each of its
/// faces. Every corner of the surface lies within a few hundredths of its
/// size of the solid these mark out, however the surface is turned, and they
/// are few enough to carry with the bone in every frame. (The 26 directions
/// of a grid of three by three fell 6 mm short of the shoulder blade's edge
/// once it turned with the arm.)
fn outermost(asset: &MeshAsset) -> Vec<Vector3<f64>> {
    let mut directions = Vec::new();
    for x in -2..=2_i32 {
        for y in -2..=2_i32 {
            for z in -2..=2_i32 {
                if x.abs().max(y.abs()).max(z.abs()) == 2 {
                    directions.push(Vector3::new(f64::from(x), f64::from(y), f64::from(z)));
                }
            }
        }
    }
    let mut found: Vec<Vector3<f64>> = directions
        .iter()
        .filter_map(|direction| {
            asset
                .vertices
                .iter()
                .map(|vertex| Vector3::from(*vertex))
                .max_by(|a, b| a.dot(direction).total_cmp(&b.dot(direction)))
        })
        .collect();
    found.sort_by(|a, b| {
        a.iter()
            .zip(b.iter())
            .map(|(a, b)| a.total_cmp(b))
            .find(|order| order.is_ne())
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    found.dedup();
    found
}

impl Bones {
    /// Prepares every surface the model file lists. `atlas` must be the arm
    /// at its own size, as the model file gives it.
    pub(super) fn load(atlas: &Arm) -> Result<Self, LabError> {
        let mut assets = Vec::new();
        let mut bodies = Vec::new();
        for body in &atlas.bodies {
            for file in &body.meshes {
                // A bone the model reshapes from the atlas is drawn as the
                // model has it (joint round 14: the corrected ulna).
                let text = biomech_arm::bone_surfaces::reshaped(file)
                    .or_else(|| {
                        SURFACES
                            .iter()
                            .find(|(id, _)| id == file)
                            .map(|(_, text)| *text)
                    })
                    .ok_or_else(|| {
                        LabError::Model(format!(
                            "the arm model draws the surface {file} with its {}, but that \
                             surface is not among the embedded ones",
                            body.name
                        ))
                    })?;
                let placement = atlas
                    .definition
                    .carpus
                    .as_ref()
                    .and_then(|carpus| carpus.placement(file));
                assets.push(placed_asset(
                    file,
                    text,
                    &body.reference_origin,
                    placement.as_ref(),
                )?);
                bodies.push(body.name.clone());
            }
        }
        let extremes = assets.iter().map(outermost).collect();
        Ok(Self {
            assets,
            bodies,
            extremes,
        })
    }

    /// Points that mark out the space the bones fill where `arm` has them in
    /// the pose `kinematics`: the outermost corners of each bone, carried
    /// with the bone. With `only`, the bones of that body alone.
    pub(super) fn outline(
        &self,
        arm: &Arm,
        kinematics: &Kinematics,
        layout: &Layout,
        only: Option<&str>,
    ) -> Result<Vec<Vector3<f64>>, LabError> {
        let mut points = Vec::new();
        for (body, extremes) in self.bodies.iter().zip(&self.extremes) {
            if only.is_some_and(|wanted| wanted != body) {
                continue;
            }
            let link = arm
                .carrier(body)
                .ok_or_else(|| LabError::Model(format!("the arm has no body `{body}`")))?
                .link;
            let rotation = kinematics.rotation(link).map_err(skeleton_error)?;
            let origin = kinematics.origin(link).map_err(skeleton_error)?;
            for local in extremes {
                points.push(layout.point(&(origin + rotation * (local * layout.scale))));
            }
        }
        Ok(points)
    }

    pub(super) fn assets(&self) -> Vec<MeshAsset> {
        self.assets.clone()
    }

    /// Every surface with the name of the body that carries it, in the
    /// order the model file lists them.
    pub(super) fn into_surfaces(self) -> Vec<(String, MeshAsset)> {
        self.bodies.into_iter().zip(self.assets).collect()
    }

    /// Adds every bone to the scene where `arm` has it in the pose
    /// `kinematics`, laid out as `layout` says. `arm` may be the atlas arm or
    /// one derived from it (with joints held, or scaled).
    pub(super) fn place(
        &self,
        scene: &mut Vec<Item>,
        arm: &Arm,
        kinematics: &Kinematics,
        layout: &Layout,
        role: Role,
    ) -> Result<(), LabError> {
        for (asset, body) in self.assets.iter().zip(&self.bodies) {
            let link = arm
                .carrier(body)
                .ok_or_else(|| LabError::Model(format!("the arm has no body `{body}`")))?
                .link;
            let rotation = kinematics.rotation(link).map_err(skeleton_error)?;
            let origin = kinematics.origin(link).map_err(skeleton_error)?;
            scene.push(Item::Asset {
                name: asset.name.clone(),
                origin: point(&layout.point(origin)),
                axes: [0, 1, 2].map(|column| point(&rotation.column(column).into_owned())),
                scale: layout.scale * layout.zoom,
                role,
            });
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::labs::arm::support::atlas_arm;

    #[test]
    fn every_surface_the_model_lists_is_embedded_and_none_is_spare() -> Result<(), LabError> {
        let arm = atlas_arm()?;
        let bones = Bones::load(&arm)?;
        let listed: Vec<&String> = arm.bodies.iter().flat_map(|body| &body.meshes).collect();
        assert_eq!(bones.assets.len(), listed.len());
        // The ulna is drawn as the model reshapes it, not from the atlas's
        // copy (joint round 14).
        let reshaped = listed
            .iter()
            .filter(|file| biomech_arm::bone_surfaces::reshaped(file).is_some())
            .count();
        assert_eq!(reshaped, 1);
        assert_eq!(listed.len(), SURFACES.len() + reshaped);
        for asset in &bones.assets {
            assert!(asset.validate().is_ok(), "{}", asset.name);
        }
        Ok(())
    }

    #[test]
    fn bones_sit_on_their_joint_centres_at_life_size() -> Result<(), LabError> {
        let arm = atlas_arm()?;
        let bones = Bones::load(&arm)?;
        let extent = |name: &str| -> Option<(Vector3<f64>, Vector3<f64>)> {
            let asset = bones.assets.iter().find(|asset| asset.name == name)?;
            let mut low = Vector3::repeat(f64::INFINITY);
            let mut high = Vector3::repeat(f64::NEG_INFINITY);
            for vertex in &asset.vertices {
                let vertex = Vector3::from(*vertex);
                low = low.inf(&vertex);
                high = high.sup(&vertex);
            }
            Some((low, high))
        };
        // The humerus is given relative to the centre of its head: the head
        // reaches about its own radius (some 22 mm) above that centre, and
        // the bone ends near the elbow, 275 mm below (the build report's
        // shoulder-to-elbow length is 274.8 mm).
        let (low, high) = extent("FJ3368").ok_or(LabError::Model("no humerus".into()))?;
        assert!(
            high.y > 0.015 && high.y < 0.03,
            "top of the humerus {}",
            high.y
        );
        assert!(
            low.y < -0.27 && low.y > -0.31,
            "foot of the humerus {}",
            low.y
        );
        // The ulna is given relative to the elbow centre and reaches the wrist,
        // 253 mm away; its olecranon stands a little above the elbow.
        let (low, high) = extent("FJ3391").ok_or(LabError::Model("no ulna".into()))?;
        assert!(high.y > 0.0 && high.y < 0.03);
        assert!((high - low).norm() > 0.24 && (high - low).norm() < 0.30);
        // The scapula is given relative to the acromioclavicular joint it
        // turns about, near its top: shoulder height in the atlas is about
        // 1.3 m.
        let turns_about = arm
            .body("scapula")
            .ok_or(LabError::Model("the scapula does not move".into()))?
            .reference_origin;
        let (low, high) = extent("FJ3384").ok_or(LabError::Model("no scapula".into()))?;
        assert!(low.y + turns_about.y > 1.15 && high.y + turns_about.y < 1.40);
        assert!(high.y < 0.03 && low.y < -0.1);
        Ok(())
    }

    #[test]
    fn corners_at_one_position_are_merged_and_flat_triangles_dropped() -> Result<(), LabError> {
        // Two triangles sharing an edge, the shared corners written twice,
        // and a third triangle that uses one position for two corners.
        let text = "v 0 0 0\nv 10 0 0\nv 0 10 0\nv 10 0 0\nv 0 10 0\nv 10 10 0\n\
                    f 1 2 3\nf 4//1 6//1 5//1\nf 2 4 6\n";
        let found = asset("patch", text, &Vector3::zeros())?;
        assert_eq!(found.vertices.len(), 4);
        assert_eq!(found.triangles, vec![[0, 1, 2], [1, 3, 2]]);
        // Atlas (10, 0, 0) mm is 10 mm to the left: world z = −0.01 m.
        assert_eq!(found.vertices.get(1), Some(&[0.0, 0.0, -0.01]));
        assert!(asset("broken", "v 0 0 0\nf 1 2 3\n", &Vector3::zeros()).is_err());
        Ok(())
    }
}
