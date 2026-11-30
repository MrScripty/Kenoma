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

/// Registry id of Delp, Grierson & Buchanan (1996): the maximum isometric
/// wrist moments of ten healthy men aged 23 to 33.
pub(super) const DELP_1996: &str = "delp1996";

/// The ten men's mean bending (flexion) moment at one wrist angle, the
/// ensemble average of their curves, forearm thumb up (Fig. 2, read from
/// the page image in carpus round 5;
/// `c_delp1996_fig2_flexion_moment_by_wrist_angle.csv`): degrees of wrist
/// flexion (negative bent back), the mean in newton metres, and how many of
/// the ten reached that angle.
pub(super) type DelpMeanAtAngle = (f64, f64, u32);

pub(super) const DELP_FLEXION_CURVE: [DelpMeanAtAngle; 13] = [
    (-90.0, 4.64, 8),
    (-80.0, 4.43, 10),
    (-70.0, 4.5, 10),
    (-60.0, 5.0, 10),
    (-40.0, 6.5, 10),
    (-20.0, 8.09, 10),
    (0.0, 9.6, 10),
    (20.0, 10.36, 10),
    (40.0, 11.1, 10),
    (60.0, 10.4, 10),
    (70.0, 8.16, 10),
    (80.0, 8.84, 8),
    (90.0, 5.51, 7),
];

/// The one angle at which Fig. 2's 95 per cent confidence interval of the
/// mean was read, and the interval's ends in newton metres.
pub(super) const DELP_INTERVAL_ANGLE: f64 = 40.0;
pub(super) const DELP_INTERVAL: [f64; 2] = [8.49, 13.73];
/// Student's t at 97.5 per cent with nine degrees of freedom: for ten men
/// the 95 per cent interval is the mean ± t SD / √10.
pub(super) const T_975_NINE_DEGREES: f64 = 2.262;

/// Each man's own greatest moment over the range, summarised over the ten
/// (Abstract): mean, SD, least and greatest, in newton metres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct DelpPeaks {
    pub(super) mean: f64,
    pub(super) sd: f64,
    pub(super) least: f64,
    pub(super) greatest: f64,
}

pub(super) const DELP_FLEXION_PEAKS: DelpPeaks = DelpPeaks {
    mean: 12.2,
    sd: 3.7,
    least: 5.2,
    greatest: 18.7,
};
pub(super) const DELP_EXTENSION_PEAKS: DelpPeaks = DelpPeaks {
    mean: 7.1,
    sd: 2.1,
    least: 3.4,
    greatest: 9.4,
};
pub(super) const DELP_ULNAR_PEAKS: DelpPeaks = DelpPeaks {
    mean: 9.5,
    sd: 2.2,
    least: 5.9,
    greatest: 11.9,
};
pub(super) const DELP_RADIAL_PEAKS: DelpPeaks = DelpPeaks {
    mean: 11.0,
    sd: 2.0,
    least: 7.9,
    greatest: 15.3,
};

/// One wrist position of Delp's Table 1, forearm palm down: where it is
/// (degrees of ulnar deviation, negative towards the thumb, at the ten
/// men's mean limit), and for the muscles that tilt the wrist towards the
/// little finger (ulnar) and towards the thumb (radial) the mean, least and
/// greatest moment of the ten, in newton metres. No SD is printed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct DelpPosition {
    pub(super) name: &'static str,
    pub(super) angle: f64,
    pub(super) ulnar: [f64; 3],
    pub(super) radial: [f64; 3],
}

pub(super) const DELP_TABLE_1: [DelpPosition; 3] = [
    DelpPosition {
        name: "full radial",
        angle: -29.0,
        ulnar: [6.1, 2.0, 11.9],
        radial: [7.6, 4.4, 10.4],
    },
    DelpPosition {
        name: "neutral",
        angle: 0.0,
        ulnar: [9.1, 5.9, 11.9],
        radial: [11.0, 7.9, 15.3],
    },
    DelpPosition {
        name: "full ulnar",
        angle: 35.0,
        // The mean is printed below the least value; taken as printed.
        ulnar: [2.8, 2.3, 7.3],
        radial: [6.9, 1.4, 12.4],
    },
];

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
