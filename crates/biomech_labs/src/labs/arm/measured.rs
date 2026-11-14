//! Published measurements the whole-arm labs plot beside the model.
//!
//! The values are copied from the tables in `reference/measurements`; the
//! tests in `crates/biomech_labs/tests/arm.rs` compare every number plotted
//! here with those tables.

/// Registry id of Murray, Buchanan & Delp (2002).
pub(super) const MURRAY_2002: &str = "murray2002";
/// Registry id of Frey-Law et al. (2012).
pub(super) const FREY_LAW_2012: &str = "freylaw2012";

/// The peak elbow flexion moment arm of one muscle in cadaver arms with the
/// forearm in neutral rotation (Murray et al. 2002, Table 3). Lengths are in
/// millimetres, negative for a muscle that extends the elbow; angles are
/// degrees of elbow flexion.
pub(super) struct PeakMomentArm {
    /// The muscle as the table names it.
    pub(super) muscle: &'static str,
    pub(super) specimens: u32,
    pub(super) mean: f64,
    /// The smallest and largest peak among the specimens.
    pub(super) range: [f64; 2],
    pub(super) angle_mean: f64,
    /// The first and last angle at which a specimen's peak occurred.
    pub(super) angle_range: [f64; 2],
}

const PEAK_MOMENT_ARMS: [PeakMomentArm; 6] = [
    PeakMomentArm {
        muscle: "brachioradialis",
        specimens: 10,
        mean: 77.0,
        range: [70.0, 90.0],
        angle_mean: 108.0,
        angle_range: [100.0, 118.0],
    },
    PeakMomentArm {
        muscle: "biceps brachii",
        specimens: 10,
        mean: 47.0,
        range: [42.0, 54.0],
        angle_mean: 88.0,
        angle_range: [80.0, 93.0],
    },
    PeakMomentArm {
        muscle: "extensor carpi radialis longus",
        specimens: 9,
        mean: 32.0,
        range: [26.0, 45.0],
        angle_mean: 106.0,
        angle_range: [99.0, 115.0],
    },
    PeakMomentArm {
        muscle: "brachialis",
        specimens: 9,
        mean: 26.0,
        range: [21.0, 30.0],
        angle_mean: 88.0,
        angle_range: [76.0, 102.0],
    },
    PeakMomentArm {
        muscle: "pronator teres",
        specimens: 10,
        mean: 17.0,
        range: [13.0, 20.0],
        angle_mean: 100.0,
        angle_range: [94.0, 113.0],
    },
    PeakMomentArm {
        muscle: "triceps brachii",
        specimens: 10,
        mean: -23.0,
        range: [-18.0, -28.0],
        angle_mean: 44.0,
        angle_range: [31.0, 62.0],
    },
];

/// The measured peak for a muscle of the model, when the study measured it.
/// The study treats the heads of biceps and of triceps as one muscle each.
pub(super) fn peak_moment_arm(model_muscle: &str) -> Option<&'static PeakMomentArm> {
    let measured_as = if model_muscle.starts_with("biceps_") {
        "biceps brachii".to_string()
    } else if model_muscle.starts_with("triceps_") {
        "triceps brachii".to_string()
    } else {
        model_muscle.replace('_', " ")
    };
    PEAK_MOMENT_ARMS
        .iter()
        .find(|peak| peak.muscle == measured_as)
}

/// Peak isometric elbow torque of the 30 men of Frey-Law et al. (2012,
/// Tables 4 and 5) at one elbow angle: degrees of flexion, then mean and
/// standard deviation in newton metres.
pub(super) type TorqueAtAngle = (f64, f64, f64);

pub(super) const FLEXION_TORQUE: [TorqueAtAngle; 5] = [
    (15.0, 56.4, 13.5),
    (40.0, 62.9, 14.8),
    (65.0, 63.0, 12.9),
    (90.0, 60.3, 12.6),
    (110.0, 56.4, 14.0),
];

pub(super) const EXTENSION_TORQUE: [TorqueAtAngle; 5] = [
    (15.0, 40.2, 11.3),
    (40.0, 50.5, 14.7),
    (65.0, 52.8, 13.6),
    (90.0, 50.7, 11.6),
    (110.0, 45.4, 10.8),
];

/// Mean stature (metres) and body mass (kilograms) of those men (Table 1).
pub(super) const MEASURED_STATURE: f64 = 1.801;
pub(super) const MEASURED_BODY_MASS: f64 = 81.5;
/// The posture they were measured in: seated with the shoulder flexed about
/// 25° and the forearm supinated. The model's forearm is turned 75° towards
/// supination from the thumb-up position, 10° short of the end of its range.
pub(super) const MEASURED_SHOULDER_FLEXION: f64 = 25.0;
pub(super) const MEASURED_FOREARM_PRONATION: f64 = -75.0;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heads_of_one_muscle_share_its_measurement() {
        for head in ["biceps_long", "biceps_short"] {
            assert_eq!(
                peak_moment_arm(head).map(|peak| peak.muscle),
                Some("biceps brachii")
            );
        }
        assert_eq!(
            peak_moment_arm("triceps_medial").map(|peak| peak.mean),
            Some(-23.0)
        );
        assert_eq!(
            peak_moment_arm("extensor_carpi_radialis_longus").map(|peak| peak.specimens),
            Some(9)
        );
        assert!(peak_moment_arm("deltoid_anterior").is_none());
    }
}
