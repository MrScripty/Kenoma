//! Scaling the arm to a person of another height and body mass.
//!
//! Only what measurement shows to follow body size is scaled; optimal fibre
//! length is not:
//!
//! - every length fixed to the bones (joint centres, centres of mass,
//!   landmarks, path points, wrapping surfaces) scales with stature, by `s`,
//!   so every muscle–tendon path length and moment arm scales by `s`
//!   (proportional scaling of body segments, de Leva 1996);
//! - every mass scales with body mass, by `m`, so rotational inertia scales
//!   by `m s²` (de Leva 1996);
//! - **optimal fibre length does not change.** In 34 legs no muscle's
//!   sarcomere-normalised fibre length correlated with body mass or with the
//!   length of the femur or tibia, and the authors advise models not to scale
//!   fibre length with body size (Son, Ward & Lieber 2024); in ten arms
//!   fascicle length followed bone length only in brachioradialis and
//!   extensor carpi radialis longus (Murray et al. 2000). The pennation angle
//!   at optimal length is kept with it;
//! - muscle volume scales with body mass, by `m`, as the segment masses do.
//!   Each muscle kept a nearly constant share of total arm muscle volume in
//!   ten adults (Holzbaur et al. 2007), but how total volume follows body
//!   size is less certain: in those ten it followed stature more closely
//!   than body weight, and in the leg muscle mass grew as body mass to the
//!   power 1.30 (Son et al. 2024). Peak force is volume over fibre length
//!   times a fixed specific tension, so with the fibres unchanged it scales
//!   by `m`;
//! - tendon slack length takes up the rest of the scaled path. It is set so
//!   that each muscle's fibres reach their optimal length at the same joint
//!   angles as before: the path at that pose is `s` times as long and the
//!   fibres are not, so the tendon becomes `s (l_ts + l_0 cos α_0) − l_0 cos
//!   α_0`. This is derived, not measured: no study registered measures how
//!   tendon length follows body size. Where it would leave less tendon than
//!   [`SHORTEST_TENDON`] (in a small person, a muscle that is nearly all
//!   fibre), the tendon is that length, as in the atlas arm's own
//!   construction, and the fibres sit a little short of optimal there.
//!
//! Joint torque is force times lever. Near the pose where its fibres are at
//! optimal length a muscle's torque therefore grows by about `m s`; away from
//! it the same fibres travel `s` times as far along their force–length curve
//! for the same turn of the joint, which changes the torque further.

use crate::definition::{ArmDefinition, CapsuleLaw, MuscleDefinition, Surface};
use crate::ArmError;

/// The shortest tendon slack length, in metres, that a muscle is given when
/// its path leaves less: the atlas arm's construction (`arm_builder`) and
/// [`ArmDefinition::scaled`] both use it.
pub const SHORTEST_TENDON: f64 = 0.001;

/// A wrapping surface scaled with stature.
fn scale_surface(surface: &mut Surface, length: f64) {
    match surface {
        Surface::Sphere { centre, radius } => {
            scale3(centre, length);
            *radius *= length;
        }
        Surface::Cylinder {
            point,
            radius,
            ends,
            cam,
            ..
        } => {
            scale3(point, length);
            *radius *= length;
            for end in ends.iter_mut().flatten() {
                *end *= length;
            }
            // Hand H2r: a cam's moment arm is a length at each angle.
            if let Some(cam) = cam {
                for coefficient in &mut cam.moment_arm {
                    *coefficient *= length;
                }
                cam.pulley *= length;
            }
        }
        Surface::EllipticCylinder { point, radii, .. } => {
            scale3(point, length);
            for radius in radii {
                *radius *= length;
            }
        }
        Surface::HeadAndNeck {
            centre,
            radius,
            neck_radius,
            ..
        } => {
            scale3(centre, length);
            *radius *= length;
            *neck_radius *= length;
        }
    }
}

fn scale3(v: &mut [f64; 3], factor: f64) {
    for value in v {
        *value *= factor;
    }
}

impl ArmDefinition {
    /// The same arm for a person of the given stature (metres) and body
    /// mass (kilograms). See the module documentation for the assumptions.
    pub fn scaled(mut self, stature_m: f64, body_mass_kg: f64) -> Result<Self, ArmError> {
        for (quantity, value) in [("stature", stature_m), ("body mass", body_mass_kg)] {
            if !(value.is_finite() && value > 0.0) {
                return Err(ArmError::NotPositive {
                    owner: self.name.clone(),
                    quantity,
                    value,
                });
            }
        }
        let length = stature_m / self.subject.stature_m;
        let mass = body_mass_kg / self.subject.body_mass_kg;
        self.subject.stature_m = stature_m;
        self.subject.body_mass_kg = body_mass_kg;
        self.subject.description = format!(
            "{} Scaled to a stature of {stature_m} m and a body mass of {body_mass_kg} kg, optimal fibre lengths kept.",
            self.subject.description
        );
        for body in &mut self.bodies {
            scale3(&mut body.joint_centre, length);
            scale3(&mut body.centre_of_mass, length);
            body.mass *= mass;
            for row in &mut body.inertia {
                scale3(row, mass * length * length);
            }
        }
        for landmark in &mut self.landmarks {
            scale3(&mut landmark.at, length);
        }
        if let Some(girdle) = &mut self.girdle {
            scale3(&mut girdle.sternoclavicular_centre, length);
            scale3(&mut girdle.acromioclavicular_centre, length);
            for wrap in &mut girdle.wraps {
                scale_surface(&mut wrap.surface, length);
            }
            for line in &mut girdle.capsule {
                scale3(&mut line.glenoid, length);
                scale3(&mut line.humerus, length);
                scale3(&mut line.head_centre, length);
                line.head_radius *= length;
                line.zero_load_length *= length;
                // A cross-section scales with length squared, a stiffness
                // (force per elongation) with length.
                match &mut line.law {
                    CapsuleLaw::VerondaWestmann { area, .. } => *area *= length * length,
                    CapsuleLaw::Linear { stiffness, .. } => *stiffness *= length,
                }
            }
            if let Some(glenoid) = &mut girdle.glenoid {
                scale3(&mut glenoid.centre, length);
                scale3(&mut glenoid.head, length);
            }
            // Capsule round C1: the membrane's places scale with length, and
            // its thickness too, so that its tension per width (a force per
            // length) scales with length as the lines' tension does.
            // Capsule round C2: the fibre-reinforced membrane alike (its
            // fibre directions and ratios are dimensionless).
            for membrane in [
                &mut girdle.capsule_membrane,
                &mut girdle.capsule_fibre_membrane,
            ]
            .into_iter()
            .flatten()
            {
                for node in &mut membrane.nodes {
                    scale3(&mut node.reference, length);
                    scale3(&mut node.on_scapula, length);
                    scale3(&mut node.on_humerus, length);
                }
                for triangle in &mut membrane.triangles {
                    triangle.thickness *= length;
                }
                scale3(&mut membrane.head_centre, length);
                membrane.head_radius *= length;
                // A penalty in pascals per metre: pressure per penetration.
                membrane.contact_stiffness /= length;
            }
            for tendon in &mut girdle.tendon_slack_lengths {
                // As every tendon below: the growth of the path at optimal
                // fibre length goes to the tendon.
                if let Some(muscle) = self.muscles.iter().find(|m| m.name == tendon.muscle) {
                    let at_optimum = tendon.tendon_slack_length
                        + muscle.optimal_fibre_length * muscle.pennation.cos();
                    tendon.tendon_slack_length = (tendon.tendon_slack_length
                        + (length - 1.0) * at_optimum)
                        .max(SHORTEST_TENDON);
                }
            }
        }
        // The carpus's centres and placements are lengths too (carpus round
        // 2: the pisiform carries muscle points and the series wrist hangs
        // the hand from the row, so they must scale with the bones).
        if let Some(carpus) = &mut self.carpus {
            scale3(&mut carpus.radiocarpal_centre, length);
            scale3(&mut carpus.midcarpal_centre, length);
            for bone in &mut carpus.seated {
                scale3(&mut bone.translation, length);
            }
            if let Some(pisiform) = &mut carpus.pisiform {
                scale3(&mut pisiform.centre, length);
                scale3(&mut pisiform.distal_pole, length);
                scale3(&mut pisiform.ligament_end, length);
                pisiform.fit_rms *= length;
                pisiform.fit_greatest *= length;
                if let Some(slack) = &mut pisiform.ligament_slack {
                    *slack *= length;
                }
            }
        }
        for muscle in &mut self.muscles {
            scale_muscle(muscle, length, mass);
        }
        if let Some(girdle) = &mut self.girdle {
            for muscle in &mut girdle.muscles {
                scale_muscle(muscle, length, mass);
            }
        }
        Ok(self)
    }
}

/// A muscle for a person `length` times as tall and `mass` times as heavy.
fn scale_muscle(muscle: &mut MuscleDefinition, length: f64, mass: f64) {
    // Fibres keep their length: volume over fibre length grows with the
    // volume alone.
    muscle.peak_force *= mass;
    let fibres_along_path = muscle.optimal_fibre_length * muscle.pennation.cos();
    // The path at the pose of optimal fibre length grows by `(length - 1)`
    // times its atlas length, all of it tendon.
    let at_optimum = muscle.tendon_slack_length + fibres_along_path;
    muscle.tendon_slack_length =
        (muscle.tendon_slack_length + (length - 1.0) * at_optimum).max(SHORTEST_TENDON);
    // A slack-capable ligament at the end scales with the bones it joins.
    if let Some(slack) = &mut muscle.slack_end {
        *slack *= length;
    }
    for point in &mut muscle.points {
        scale3(&mut point.at, length);
    }
    for wrap in &mut muscle.wraps {
        scale_surface(&mut wrap.surface, length);
    }
    // The paths counted in its length (own-mesh stage 10: a fan's other
    // lines; a tendon network's branches) are lengths too.
    for part in &mut muscle.parts {
        part.offset *= length;
        for point in &mut part.points {
            scale3(&mut point.at, length);
        }
        for wrap in &mut part.wraps {
            scale_surface(&mut wrap.surface, length);
        }
    }
}
