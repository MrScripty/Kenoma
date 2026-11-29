//! Labs for the skeleton part of the book.

mod arm;
mod arm_pose;
mod bones;
mod draw;
mod first_arm;
mod gimbal_lock;
mod inertia_axes;
mod joint_gallery;
mod pose_view;
mod rotation_order;
mod scaling;
mod two_link;

use crate::{Lab, LabError};

pub(crate) const NAMES: &[&str] = &[
    "inertia-axes",
    "rotation-order",
    "gimbal-lock",
    "joint-gallery",
    "arm-pose",
    "two-link-arm",
    "segment-scaling",
    "first-arm",
];

fn boxed<L: Lab + 'static>(lab: Result<L, LabError>) -> Option<Result<Box<dyn Lab>, LabError>> {
    Some(lab.map(|lab| Box::new(lab) as Box<dyn Lab>))
}

pub(crate) fn create(name: &str) -> Option<Result<Box<dyn Lab>, LabError>> {
    match name {
        "inertia-axes" => boxed(inertia_axes::InertiaAxesLab::new()),
        "rotation-order" => boxed(rotation_order::RotationOrderLab::new()),
        "gimbal-lock" => boxed(gimbal_lock::GimbalLockLab::new()),
        "joint-gallery" => boxed(joint_gallery::JointGalleryLab::new()),
        "arm-pose" => boxed(arm_pose::ArmPoseLab::new()),
        "two-link-arm" => boxed(two_link::TwoLinkLab::new()),
        "segment-scaling" => boxed(scaling::ScalingLab::new()),
        "first-arm" => boxed(first_arm::FirstArmLab::new()),
        _ => None,
    }
}
