//! Scaling body segments to a person.
//!
//! Published body-segment data give each segment's mass as a fraction of body
//! mass, the position of its centre of mass and its radii of gyration as
//! fractions of segment length, together with the mean segment length of the
//! measured group. This module turns a person's stature and body mass into
//! the mass, centre of mass and rotational inertia of each arm segment.
//!
//! The values are those of de Leva, "Adjustments to Zatsiorsky-Seluyanov's
//! segment inertia parameters", *Journal of Biomechanics* 29 (1996), table 4.
//! The same numbers are kept, with their locators, in
//! `models/anthropometry/segments.toml`.

use nalgebra::{Matrix3, Vector3};

use crate::inertia::{combine, MassProperties};

/// Proportions of one segment, averaged over a measured group.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SegmentProportions {
    /// Mean segment length of the group, in metres.
    pub mean_length: f64,
    /// Segment mass divided by body mass.
    pub mass_fraction: f64,
    /// Distance from the proximal end to the centre of mass, divided by segment length.
    pub com_fraction: f64,
    /// Radii of gyration about the sagittal (front-to-back), transverse
    /// (side-to-side) and longitudinal axes through the centre of mass,
    /// divided by segment length.
    pub gyration: [f64; 3],
}

/// The arm segments of one measured group.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArmProportions {
    /// Mean stature of the group, in metres.
    pub mean_stature: f64,
    /// Mean body mass of the group, in kilograms.
    pub mean_body_mass: f64,
    /// Shoulder joint centre to elbow joint centre.
    pub upper_arm: SegmentProportions,
    /// Elbow joint centre to wrist joint centre.
    pub forearm: SegmentProportions,
    /// Wrist joint centre to the knuckle of the middle finger.
    pub hand: SegmentProportions,
}

/// de Leva (1996), table 4, males: 100 subjects, mean age 24 years.
pub const DE_LEVA_1996_MALE: ArmProportions = ArmProportions {
    mean_stature: 1.741,
    mean_body_mass: 73.0,
    upper_arm: SegmentProportions {
        mean_length: 0.2817,
        mass_fraction: 0.0271,
        com_fraction: 0.5772,
        gyration: [0.285, 0.269, 0.158],
    },
    forearm: SegmentProportions {
        mean_length: 0.2689,
        mass_fraction: 0.0162,
        com_fraction: 0.4574,
        gyration: [0.276, 0.265, 0.121],
    },
    hand: SegmentProportions {
        mean_length: 0.0862,
        mass_fraction: 0.0061,
        com_fraction: 0.7900,
        gyration: [0.628, 0.513, 0.401],
    },
};

/// de Leva (1996), table 4, females: 15 subjects, mean age 19 years.
pub const DE_LEVA_1996_FEMALE: ArmProportions = ArmProportions {
    mean_stature: 1.735,
    mean_body_mass: 61.9,
    upper_arm: SegmentProportions {
        mean_length: 0.2751,
        mass_fraction: 0.0255,
        com_fraction: 0.5754,
        gyration: [0.278, 0.260, 0.148],
    },
    forearm: SegmentProportions {
        mean_length: 0.2643,
        mass_fraction: 0.0138,
        com_fraction: 0.4559,
        gyration: [0.261, 0.257, 0.094],
    },
    hand: SegmentProportions {
        mean_length: 0.0780,
        mass_fraction: 0.0056,
        com_fraction: 0.7474,
        gyration: [0.531, 0.454, 0.335],
    },
};

/// One segment of one person, in SI units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Segment {
    /// Distance between the segment's two ends, in metres.
    pub length: f64,
    /// Kilograms.
    pub mass: f64,
    /// Distance from the proximal end to the centre of mass, in metres.
    pub com_from_proximal: f64,
    /// Rotational inertia about the sagittal, transverse and longitudinal
    /// axes through the centre of mass, in kg·m².
    pub inertia: [f64; 3],
}

impl Segment {
    /// The segment as a rigid body in a frame whose origin is the proximal
    /// end, with +y pointing from the distal end to the proximal end, +x
    /// forward (the sagittal axis) and +z to the side (the transverse axis).
    pub fn mass_properties(&self) -> MassProperties {
        let [sagittal, transverse, longitudinal] = self.inertia;
        MassProperties {
            mass: self.mass,
            com: Vector3::new(0.0, -self.com_from_proximal, 0.0),
            inertia_about_com: Matrix3::from_diagonal(&Vector3::new(
                sagittal,
                longitudinal,
                transverse,
            )),
        }
    }
}

/// The three arm segments of one person.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Arm {
    pub upper_arm: Segment,
    pub forearm: Segment,
    pub hand: Segment,
}

impl Arm {
    /// The forearm and hand fixed together with a straight wrist, as one
    /// rigid body in the forearm's frame (see [`Segment::mass_properties`]).
    pub fn forearm_with_hand(&self) -> MassProperties {
        let mut hand = self.hand.mass_properties();
        hand.com.y -= self.forearm.length;
        combine(&[self.forearm.mass_properties(), hand])
    }
}

impl ArmProportions {
    /// Segment length divided by stature for the measured group. The source
    /// reports mean lengths and mean stature; this is their ratio.
    pub fn length_per_stature(&self, segment: &SegmentProportions) -> f64 {
        segment.mean_length / self.mean_stature
    }

    fn segment(&self, proportions: &SegmentProportions, stature: f64, body_mass: f64) -> Segment {
        let length = stature * self.length_per_stature(proportions);
        let mass = body_mass * proportions.mass_fraction;
        Segment {
            length,
            mass,
            com_from_proximal: proportions.com_fraction * length,
            inertia: proportions
                .gyration
                .map(|r| mass * (r * length) * (r * length)),
        }
    }

    /// The arm of a person of the given stature (metres) and body mass
    /// (kilograms), assuming the group's proportions.
    pub fn scaled(&self, stature: f64, body_mass: f64) -> Arm {
        Arm {
            upper_arm: self.segment(&self.upper_arm, stature, body_mass),
            forearm: self.segment(&self.forearm, stature, body_mass),
            hand: self.segment(&self.hand, stature, body_mass),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_mean_person_gets_the_mean_segments() {
        let group = DE_LEVA_1996_MALE;
        let arm = group.scaled(group.mean_stature, group.mean_body_mass);
        assert!((arm.upper_arm.length - 0.2817).abs() < 1e-15);
        assert!((arm.forearm.length - 0.2689).abs() < 1e-15);
        // Forearm: 1.62 % of 73.0 kg, centre of mass 45.74 % of 268.9 mm from the elbow.
        assert!((arm.forearm.mass - 1.1826).abs() < 1e-12);
        assert!((arm.forearm.com_from_proximal - 0.122_994_86).abs() < 1e-9);
        // I = m (r l)² about the transverse axis: 1.1826 × (0.265 × 0.2689)².
        let expected = 1.1826 * (0.265_f64 * 0.2689).powi(2);
        assert!((arm.forearm.inertia[1] - expected).abs() < 1e-15);
        assert!((expected - 0.006_005).abs() < 1e-6);
    }

    #[test]
    fn length_scales_with_stature_mass_with_body_mass_and_inertia_with_both() {
        let group = DE_LEVA_1996_FEMALE;
        let base = group.scaled(1.60, 55.0);
        let taller = group.scaled(1.76, 55.0);
        let heavier = group.scaled(1.60, 66.0);
        assert!((taller.hand.length / base.hand.length - 1.1).abs() < 1e-12);
        assert!((taller.hand.mass - base.hand.mass).abs() < 1e-15);
        assert!((taller.hand.inertia[0] / base.hand.inertia[0] - 1.21).abs() < 1e-12);
        assert!((heavier.hand.mass / base.hand.mass - 1.2).abs() < 1e-12);
        assert!((heavier.hand.inertia[2] / base.hand.inertia[2] - 1.2).abs() < 1e-12);
        assert!((heavier.hand.length - base.hand.length).abs() < 1e-15);
    }

    #[test]
    fn forearm_and_hand_join_by_the_parallel_axis_rule() {
        let arm = DE_LEVA_1996_MALE.scaled(1.741, 73.0);
        let (forearm, hand) = (arm.forearm, arm.hand);
        let joined = arm.forearm_with_hand();
        let mass = forearm.mass + hand.mass;
        let hand_distance = forearm.length + hand.com_from_proximal;
        let distance =
            (forearm.mass * forearm.com_from_proximal + hand.mass * hand_distance) / mass;
        assert!((joined.mass - mass).abs() < 1e-15);
        assert!((joined.com.y + distance).abs() < 1e-15);
        // About the elbow's bending axis, each part contributes I + m d².
        let about_elbow = forearm.inertia[1]
            + forearm.mass * forearm.com_from_proximal.powi(2)
            + hand.inertia[1]
            + hand.mass * hand_distance.powi(2);
        let found = joined.inertia_about_com[(2, 2)] + mass * distance * distance;
        assert!((found - about_elbow).abs() < 1e-15);
    }
}
