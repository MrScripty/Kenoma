//! The drawing shared by the arm labs that show one part of the arm at life
//! size: the bones where the arm has them, a few muscles as tubes, and a
//! view fitted round the part that matters.

use biomech::multibody::Kinematics;
use biomech_arm::Arm;
use nalgebra::{DVector, Vector3};

use super::bones::{Bones, Layout};
use super::support::{muscle_paths, tube, Region};
use crate::view::{Camera, Item, MeshAsset, Role};
use crate::LabError;

/// Radius of the tube a muscle is drawn as, in metres.
pub(super) const MUSCLE_TUBE: f64 = 0.0025;

/// The bones of one arm and the direction the lab looks from.
pub(super) struct Figure {
    bones: Bones,
    home: Camera,
}

impl Figure {
    /// The bones of `arm` (an arm at its atlas size), seen from `home`.
    /// A surface listed by two bodies (with the girdle moving, the thorax
    /// still lists the collar bone and shoulder blade that their own bodies
    /// carry) is drawn once, with the later body, the one that moves it.
    pub(super) fn new(arm: &Arm, home: Camera) -> Result<Self, LabError> {
        let mut drawn = arm.clone();
        let mut later: Vec<String> = Vec::new();
        for body in drawn.bodies.iter_mut().rev() {
            body.meshes.retain(|mesh| !later.contains(mesh));
            later.extend(body.meshes.iter().cloned());
        }
        Ok(Self {
            bones: Bones::load(&drawn)?,
            home,
        })
    }

    pub(super) fn assets(&self) -> Vec<MeshAsset> {
        self.bones.assets()
    }

    /// Adds every bone where `arm` has it in the pose `kinematics`.
    pub(super) fn bones(
        &self,
        scene: &mut Vec<Item>,
        arm: &Arm,
        kinematics: &Kinematics,
    ) -> Result<(), LabError> {
        self.bones
            .place(scene, arm, kinematics, &Layout::life_size(), Role::Bone)
    }

    /// Draws the muscles of `arm` named in `drawn` (with the role each is
    /// drawn in) along their paths in pose `q`, and returns their points.
    pub(super) fn muscles(
        scene: &mut Vec<Item>,
        arm: &Arm,
        q: &DVector<f64>,
        kinematics: &Kinematics,
        drawn: &[(&str, Role)],
    ) -> Vec<Vector3<f64>> {
        let mut points = Vec::new();
        for (muscle, path) in arm
            .model
            .muscles()
            .iter()
            .zip(muscle_paths(arm, q, kinematics))
        {
            let Some((_, role)) = drawn.iter().find(|(name, _)| *name == muscle.name) else {
                continue;
            };
            if let Ok(path) = path {
                tube(scene, &path.points, MUSCLE_TUBE, *role);
                points.extend(path.points.iter().copied());
            }
        }
        points
    }

    /// The middle of the space the bones of `body` fill in the pose
    /// `kinematics`.
    pub(super) fn centre(
        &self,
        arm: &Arm,
        kinematics: &Kinematics,
        body: &str,
    ) -> Option<Vector3<f64>> {
        let points = self
            .bones
            .outline(arm, kinematics, &Layout::life_size(), Some(body))
            .ok()?;
        (!points.is_empty()).then(|| points.iter().sum::<Vector3<f64>>() / points.len() as f64)
    }

    /// The view that holds the bones of the named bodies and `extra` points,
    /// seen from the lab's own direction.
    pub(super) fn view_of(
        &self,
        arm: &Arm,
        kinematics: &Kinematics,
        bodies: &[&str],
        extra: &[Vector3<f64>],
    ) -> Option<Camera> {
        self.view_from(&self.home, arm, kinematics, bodies, extra)
    }

    /// As [`Figure::view_of`], seen from the direction of `home` in place
    /// of the lab's own: for a lab whose view turns with its controls.
    pub(super) fn view_from(
        &self,
        home: &Camera,
        arm: &Arm,
        kinematics: &Kinematics,
        bodies: &[&str],
        extra: &[Vector3<f64>],
    ) -> Option<Camera> {
        let mut points = extra.to_vec();
        for body in bodies {
            points.extend(
                self.bones
                    .outline(arm, kinematics, &Layout::life_size(), Some(body))
                    .ok()?,
            );
        }
        Region::around(home, &points).map(|region| region.camera(home))
    }
}
