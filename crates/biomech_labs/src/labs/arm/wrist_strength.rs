//! The wrist's strength tested as Delp, Grierson & Buchanan (1996) tested
//! ten men, like for like (carpus round 5): bending and straightening with
//! the forearm thumb up, tilting sideways with it palm down, the muscles
//! driven as the men drove theirs, and the model's moments set beside the
//! ten men's mean curve and their ranges.
//!
//! The moments are those of `atlas_forearm.rs`'s three Delp tests
//! (`wrist_flexion_moment_at_40_degrees_compared_with_the_ten_men_s_mean`,
//! `wrist_deviation_strength_compared_with_delp_1996_in_its_posture` and
//! `wrist_deviation_moments_at_delp_1996_s_three_positions_lie_in_the_ten_men_s_ranges`):
//! the same posture, the same activation rules and the same function,
//! `biomech_arm::strength::strength`.

use biomech_arm::strength::{strength, Protocol};
use biomech_arm::Arm;
use nalgebra::{DVector, Vector3};

use super::figure::{Figure, MUSCLE_TUBE};
use super::measured::{
    DelpPeaks, DelpPosition, DELP_1996, DELP_EXTENSION_PEAKS, DELP_FLEXION_CURVE,
    DELP_FLEXION_PEAKS, DELP_INTERVAL, DELP_INTERVAL_ANGLE, DELP_RADIAL_PEAKS, DELP_TABLE_1,
    DELP_ULNAR_PEAKS, T_975_NINE_DEGREES,
};
use super::support::{
    atlas_arm, callouts, cite, coordinate, measured_series, midpoint, model_series, model_sources,
    muscle_paths, plot_spec, pose, readout, skeleton_error, sweep, tube, words, Tag, ELBOW,
};
use crate::labs::Panel;
use crate::view::{Camera, Description, Frame, Item, MeshAsset, PlotData, Readout, Role};
use crate::{Lab, LabError};

const FLEXION: &str = "wrist_flexion";
const DEVIATION: &str = "wrist_deviation";
const FOREARM: &str = "forearm_pronation";
/// Delp's men had the elbow bent 90° and the shoulder abducted 90°. No
/// muscle that crosses the wrist crosses the shoulder, so the model's
/// shoulder is left hanging.
const ELBOW_ANGLE: f64 = 90.0;
/// Thumb up: the model's forearm at 0°, Delp's "90° of supination" from his
/// palm-down zero (R30a; carpus round 5).
const THUMB_UP: f64 = 0.0;
/// The bend the lab opens at: 40°, where the men's mean bending moment was
/// greatest and where Fig. 2's confidence interval was read.
const DEFAULT_FLEXION: f64 = 40.0;
/// Seconds for the wrist to go once up and down its range while playing.
const SWEEP_PERIOD: f64 = 14.0;
/// The step of the model's plotted curves, in degrees.
const CURVE_STEP: f64 = 1.0;
/// Two angles closer than this, in degrees, are taken to be the same.
const SAME_ANGLE: f64 = 1e-6;
/// The bending test is seen from the thumb's side, where the wrist bends
/// across the view; the tilting test from above, where it tilts across it.
const FROM_THE_SIDE: Camera = Camera {
    target: [0.12, 0.8, 0.25],
    extent: [0.4, 0.4],
    azimuth: 90.0,
    elevation: 10.0,
};
const FROM_ABOVE: Camera = Camera {
    target: [0.12, 0.8, 0.25],
    extent: [0.4, 0.4],
    azimuth: 90.0,
    elevation: 80.0,
};
/// The bodies the view is fitted round.
const FRAMED: [&str; 3] = ["radius", "ulna", "hand"];

/// Which of Delp's two tests the lab shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Test {
    /// Bending toward the palm and straightening back, thumb up.
    Bending,
    /// Tilting toward the little finger and toward the thumb, palm down.
    Tilting,
}

/// The model's moments over the wrist's range, both positive, in newton
/// metres, against the angle in degrees.
#[derive(Clone, Debug, Default)]
struct Curves {
    flexion: Vec<[f64; 2]>,
    extension: Vec<[f64; 2]>,
    ulnar: Vec<[f64; 2]>,
    radial: Vec<[f64; 2]>,
}

/// One of Table 1's positions in the model: Delp's angle, kept inside the
/// model's range (its wrist tilts 24° toward the thumb where the men's
/// averaged 29°), and the model's two moments there.
#[derive(Clone, Copy, Debug)]
struct AtPosition {
    measured: DelpPosition,
    angle: f64,
    ulnar: f64,
    radial: f64,
}

/// The angles from `low` to `high` in steps of [`CURVE_STEP`], both ends
/// included.
fn angles((low, high): (f64, f64)) -> Vec<f64> {
    let mut found = Vec::new();
    let mut angle = low;
    while angle < high - SAME_ANGLE {
        found.push(angle);
        angle += CURVE_STEP;
    }
    found.push(high);
    found
}

/// The greatest value of a curve and the angle at which it is reached.
fn greatest(curve: &[[f64; 2]]) -> [f64; 2] {
    curve
        .iter()
        .copied()
        .fold([f64::NAN, f64::NEG_INFINITY], |best, point| {
            if point[1] > best[1] {
                point
            } else {
                best
            }
        })
}

pub(crate) struct WristStrengthLab {
    arm: Arm,
    figure: Figure,
    panel: Panel,
    flexion_range: (f64, f64),
    deviation_range: (f64, f64),
    /// The model's forearm at the end of its pronation range: palm down,
    /// 13° short of a full 90° (judged, as in the test).
    palm_down: f64,
    curves: Curves,
    positions: Vec<AtPosition>,
    time: f64,
}

impl WristStrengthLab {
    pub(crate) fn new() -> Result<Self, LabError> {
        let arm = atlas_arm()?;
        let range = |name: &str| -> Result<(f64, f64), LabError> {
            let [low, high] = arm.coordinates[coordinate(&arm, name)?]
                .range
                .map(f64::to_degrees);
            Ok((low, high))
        };
        let flexion_range = range(FLEXION)?;
        let deviation_range = range(DEVIATION)?;
        let palm_down = range(FOREARM)?.1;
        // The sliders move in whole degrees. The model file's limits are
        // whole degrees to within a nanodegree (stored in radians), so they
        // are rounded, not cut inward a degree.
        let whole = |(low, high): (f64, f64)| (low.round(), high.round());
        let (flexion_low, flexion_high) = whole(flexion_range);
        let (deviation_low, deviation_high) = whole(deviation_range);
        let panel = Panel::new()
            .choice(
                "test",
                "Delp's test and the forearm's posture",
                &[
                    "bend and straighten the wrist, thumb up",
                    "tilt the wrist sideways, palm down",
                ],
                0,
            )
            .range(
                "flexion",
                "Thumb up: wrist bent toward the palm (− bent back)",
                "°",
                (flexion_low, flexion_high, 1.0),
                DEFAULT_FLEXION,
                false,
            )
            .range(
                "deviation",
                "Palm down: wrist tilted toward the little finger (− toward the thumb)",
                "°",
                (deviation_low, deviation_high, 1.0),
                0.0,
                false,
            );
        let figure = Figure::new(&arm, FROM_THE_SIDE)?;
        let mut lab = Self {
            arm,
            figure,
            panel,
            flexion_range: (flexion_low, flexion_high),
            deviation_range: (deviation_low, deviation_high),
            palm_down,
            curves: Curves::default(),
            positions: Vec::new(),
            time: 0.0,
        };
        lab.curves = lab.curves()?;
        lab.positions = lab.positions(lab.deviation_range)?;
        Ok(lab)
    }

    fn test(&self) -> Test {
        if self.panel.get("test") > 0.5 {
            Test::Tilting
        } else {
            Test::Bending
        }
    }

    /// Delp's posture for bending, with the wrist bent `flexion` degrees.
    fn bending_pose(&self, flexion: f64) -> Result<DVector<f64>, LabError> {
        pose(
            &self.arm,
            &[
                (ELBOW, ELBOW_ANGLE),
                (FOREARM, THUMB_UP),
                (DEVIATION, 0.0),
                (FLEXION, flexion),
            ],
        )
    }

    /// Delp's posture for tilting, with the wrist tilted `deviation` degrees
    /// toward the little finger.
    fn tilting_pose(&self, deviation: f64) -> Result<DVector<f64>, LabError> {
        pose(
            &self.arm,
            &[
                (ELBOW, ELBOW_ANGLE),
                (FOREARM, self.palm_down),
                (FLEXION, 0.0),
                (DEVIATION, deviation),
            ],
        )
    }

    /// The largest bending and straightening moments with the wrist bent
    /// `flexion` degrees, the muscles driven as Delp's men drove theirs.
    fn bending(&self, flexion: f64) -> Result<(f64, f64), LabError> {
        let q = self.bending_pose(flexion)?;
        strength(&self.arm, FLEXION, &q, Protocol::Delp1996FlexionExtension)
            .map_err(|error| LabError::Model(error.to_string()))
    }

    /// The largest moments toward the little finger and toward the thumb
    /// with the wrist tilted `deviation` degrees.
    fn tilting(&self, deviation: f64) -> Result<(f64, f64), LabError> {
        let q = self.tilting_pose(deviation)?;
        strength(&self.arm, DEVIATION, &q, Protocol::Delp1996Deviation)
            .map_err(|error| LabError::Model(error.to_string()))
    }

    fn curves(&self) -> Result<Curves, LabError> {
        let mut found = Curves::default();
        for angle in angles(self.flexion_range) {
            let (flexion, extension) = self.bending(angle)?;
            found.flexion.push([angle, flexion]);
            found.extension.push([angle, extension]);
        }
        for angle in angles(self.deviation_range) {
            let (ulnar, radial) = self.tilting(angle)?;
            found.ulnar.push([angle, ulnar]);
            found.radial.push([angle, radial]);
        }
        Ok(found)
    }

    /// Table 1's three positions in the model, at Delp's mean limits kept
    /// inside the model's own range of tilt.
    fn positions(
        &self,
        (radial_limit, ulnar_limit): (f64, f64),
    ) -> Result<Vec<AtPosition>, LabError> {
        DELP_TABLE_1
            .iter()
            .map(|measured| {
                let angle = measured.angle.clamp(radial_limit, ulnar_limit);
                let (ulnar, radial) = self.tilting(angle)?;
                Ok(AtPosition {
                    measured: *measured,
                    angle,
                    ulnar,
                    radial,
                })
            })
            .collect()
    }

    /// The wrist's two angles now, in degrees: the sliders' values, the one
    /// of the test shown swept to and fro while the lab plays.
    fn angles(&self) -> (f64, f64) {
        let (flexion, deviation) = (self.panel.get("flexion"), self.panel.get("deviation"));
        match self.test() {
            Test::Bending => (
                sweep(flexion, self.flexion_range, self.time, SWEEP_PERIOD),
                deviation,
            ),
            Test::Tilting => (
                flexion,
                sweep(deviation, self.deviation_range, self.time, SWEEP_PERIOD),
            ),
        }
    }

    /// The posture drawn: the test's, with the wrist at its slider's angle.
    fn drawn_pose(&self) -> Result<DVector<f64>, LabError> {
        let (flexion, deviation) = self.angles();
        match self.test() {
            Test::Bending => self.bending_pose(flexion),
            Test::Tilting => self.tilting_pose(deviation),
        }
    }

    fn home(&self) -> &'static Camera {
        match self.test() {
            Test::Bending => &FROM_THE_SIDE,
            Test::Tilting => &FROM_ABOVE,
        }
    }

    /// The readouts of the bending test, thumb up, with the wrist bent
    /// `flexion` degrees. Returns the bending moment there.
    fn bending_readouts(&self, flexion: f64, readouts: &mut Vec<Readout>) -> Result<f64, LabError> {
        let (bending, straightening) = self.bending(flexion)?;
        readouts.push(readout(
            "Thumb up: wrist bent toward the palm",
            flexion,
            "°",
        ));
        readouts.push(readout("Thumb up: bending moment", bending, "N·m"));
        readouts.push(readout(
            "Thumb up: straightening moment",
            straightening,
            "N·m",
        ));
        if let Some((_, mean, _)) = DELP_FLEXION_CURVE
            .iter()
            .find(|(angle, _, _)| (angle - flexion).abs() < SAME_ANGLE)
        {
            readouts.push(readout("Bending: the ten men's mean here", *mean, "N·m"));
            if (flexion - DELP_INTERVAL_ANGLE).abs() < SAME_ANGLE {
                // Fig. 2's 95 per cent interval is the mean ± t SD / √10.
                let sd = (DELP_INTERVAL[1] - DELP_INTERVAL[0]) / 2.0 * 10.0_f64.sqrt()
                    / T_975_NINE_DEGREES;
                readouts.push(readout(
                    "Bending: the ten men's SD here (from the 95 % interval)",
                    sd,
                    "N·m",
                ));
                readouts.push(readout(
                    "Bending: model above the men's mean by",
                    (bending - mean) / sd,
                    "SD",
                ));
            }
        }
        for (name, curve, peaks) in [
            ("Bending", &self.curves.flexion, DELP_FLEXION_PEAKS),
            (
                "Straightening",
                &self.curves.extension,
                DELP_EXTENSION_PEAKS,
            ),
        ] {
            let [angle, most] = greatest(curve);
            readouts.push(readout(
                format!("{name}: the model's greatest"),
                most,
                "N·m",
            ));
            readouts.push(readout(
                format!("{name}: the model's greatest, with the wrist bent"),
                angle,
                "°",
            ));
            Self::peak_readouts(name, peaks, readouts);
        }
        Ok(bending)
    }

    /// The least and greatest of the ten men's own greatest moments.
    fn peak_readouts(name: &str, peaks: DelpPeaks, readouts: &mut Vec<Readout>) {
        readouts.push(readout(
            format!("{name}: least of the ten men's own greatest"),
            peaks.least,
            "N·m",
        ));
        readouts.push(readout(
            format!("{name}: largest of the ten men's own greatest"),
            peaks.greatest,
            "N·m",
        ));
    }

    /// The readouts of the tilting test, palm down, with the wrist tilted
    /// `deviation` degrees toward the little finger. Returns the moment
    /// toward the little finger there.
    fn tilting_readouts(
        &self,
        deviation: f64,
        readouts: &mut Vec<Readout>,
    ) -> Result<f64, LabError> {
        let (ulnar, radial) = self.tilting(deviation)?;
        readouts.push(readout(
            "Palm down: wrist tilted toward the little finger",
            deviation,
            "°",
        ));
        readouts.push(readout(
            "Palm down: moment toward the little finger",
            ulnar,
            "N·m",
        ));
        readouts.push(readout("Palm down: moment toward the thumb", radial, "N·m"));
        if let Some(here) = self
            .positions
            .iter()
            .find(|position| (position.angle - deviation).abs() < SAME_ANGLE)
        {
            for (side, [mean, least, most]) in [
                ("Toward the little finger", here.measured.ulnar),
                ("Toward the thumb", here.measured.radial),
            ] {
                readouts.push(readout(
                    format!("{side}: the ten men's mean here"),
                    mean,
                    "N·m",
                ));
                readouts.push(readout(
                    format!("{side}: the least of the ten"),
                    least,
                    "N·m",
                ));
                readouts.push(readout(
                    format!("{side}: the largest of the ten"),
                    most,
                    "N·m",
                ));
            }
        }
        let inside = self
            .positions
            .iter()
            .flat_map(|position| {
                [
                    (position.ulnar, position.measured.ulnar),
                    (position.radial, position.measured.radial),
                ]
            })
            .filter(|(model, [_, least, most])| (*least..=*most).contains(model))
            .count();
        readouts.push(readout(
            "Table 1: the model's moments inside the ten men's range",
            inside as f64,
            "of 6",
        ));
        for (side, model, peaks) in [
            (
                "Toward the little finger",
                self.positions.iter().map(|p| p.ulnar).fold(0.0, f64::max),
                DELP_ULNAR_PEAKS,
            ),
            (
                "Toward the thumb",
                self.positions.iter().map(|p| p.radial).fold(0.0, f64::max),
                DELP_RADIAL_PEAKS,
            ),
        ] {
            readouts.push(readout(
                format!("{side}: the model's greatest of the three positions"),
                model,
                "N·m",
            ));
            readouts.push(readout(
                format!("{side}: model above the men's mean greatest by"),
                (model - peaks.mean) / peaks.sd,
                "SD",
            ));
        }
        Ok(ulnar)
    }

    fn bending_plot(&self, cursor: Option<[f64; 2]>) -> PlotData {
        PlotData {
            name: "bending".into(),
            series: vec![
                model_series("Model: bending", self.curves.flexion.clone()),
                model_series("Model: straightening", self.curves.extension.clone()),
                measured_series(
                    "The ten men's mean bending moment (Fig. 2)",
                    DELP_FLEXION_CURVE
                        .iter()
                        .map(|(angle, mean, _)| [*angle, *mean])
                        .collect(),
                    DELP_1996,
                ),
                measured_series(
                    "95 % interval of that mean at 40°",
                    DELP_INTERVAL
                        .iter()
                        .map(|end| [DELP_INTERVAL_ANGLE, *end])
                        .collect(),
                    DELP_1996,
                ),
            ],
            cursor,
        }
    }

    fn tilting_plot(&self, cursor: Option<[f64; 2]>) -> PlotData {
        let means = |pick: fn(&DelpPosition) -> [f64; 3]| -> Vec<[f64; 2]> {
            DELP_TABLE_1
                .iter()
                .map(|position| [position.angle, pick(position)[0]])
                .collect()
        };
        let ranges = |pick: fn(&DelpPosition) -> [f64; 3]| -> Vec<[f64; 2]> {
            DELP_TABLE_1
                .iter()
                .flat_map(|position| {
                    let [_, least, most] = pick(position);
                    [[position.angle, least], [position.angle, most]]
                })
                .collect()
        };
        PlotData {
            name: "tilting".into(),
            series: vec![
                model_series("Model: toward the little finger", self.curves.ulnar.clone()),
                model_series("Model: toward the thumb", self.curves.radial.clone()),
                measured_series(
                    "The ten men's mean toward the little finger (Table 1)",
                    means(|position| position.ulnar),
                    DELP_1996,
                ),
                measured_series(
                    "Least and largest of the ten, toward the little finger",
                    ranges(|position| position.ulnar),
                    DELP_1996,
                ),
                measured_series(
                    "The ten men's mean toward the thumb (Table 1)",
                    means(|position| position.radial),
                    DELP_1996,
                ),
                measured_series(
                    "Least and largest of the ten, toward the thumb",
                    ranges(|position| position.radial),
                    DELP_1996,
                ),
            ],
            cursor,
        }
    }

    /// Draws the forearm and hand in the test's posture, with each muscle
    /// that crosses the wrist coloured by the way it turns it, and names the
    /// one with the longest lever each way.
    fn draw(&self, scene: &mut Vec<Item>) -> Result<(), LabError> {
        let q = self.drawn_pose()?;
        let kinematics = self
            .arm
            .model
            .skeleton()
            .kinematics(&q)
            .map_err(skeleton_error)?;
        self.figure.bones(scene, &self.arm, &kinematics)?;
        let (index, toward, away) = match self.test() {
            Test::Bending => (
                coordinate(&self.arm, FLEXION)?,
                "bends the wrist toward the palm",
                "bends it back",
            ),
            Test::Tilting => (
                coordinate(&self.arm, DEVIATION)?,
                "tilts the wrist toward the little finger",
                "tilts it toward the thumb",
            ),
        };
        // The muscle with the longest lever each way, and the middle of its path.
        let mut longest: [Option<(f64, String, Vector3<f64>)>; 2] = [None, None];
        for (muscle, path) in
            self.arm
                .model
                .muscles()
                .iter()
                .zip(muscle_paths(&self.arm, &q, &kinematics))
        {
            let Ok(path) = path else { continue };
            let lever = path.moment_arms.get(index).copied().unwrap_or(0.0);
            if lever.abs() < 1e-9 {
                continue;
            }
            let (role, side) = if lever > 0.0 {
                (Role::Muscle, 0)
            } else {
                (Role::Load, 1)
            };
            tube(scene, &path.points, MUSCLE_TUBE, role);
            if let Some(middle) = midpoint(&path.points) {
                if longest[side]
                    .as_ref()
                    .is_none_or(|(best, _, _)| lever.abs() > *best)
                {
                    longest[side] = Some((lever.abs(), words(&muscle.name), middle));
                }
            }
        }
        let mut tags = Vec::new();
        for (found, does) in longest.into_iter().zip([toward, away]) {
            if let Some((_, name, middle)) = found {
                tags.push(Tag {
                    text: format!("{name}: {does}"),
                    names: middle,
                });
            }
        }
        if let Some(names) = self.figure.centre(&self.arm, &kinematics, "hand") {
            tags.push(Tag {
                text: match self.test() {
                    Test::Bending => "hand, thumb up".into(),
                    Test::Tilting => "hand, palm down".into(),
                },
                names,
            });
        }
        let clear: Vec<Vector3<f64>> = tags.iter().map(|tag| tag.names).collect();
        callouts(scene, tags, &clear);
        Ok(())
    }
}

impl Lab for WristStrengthLab {
    fn describe(&self) -> Description {
        let mut sources = model_sources(&self.arm);
        for protocol in [
            Protocol::Delp1996FlexionExtension,
            Protocol::Delp1996Deviation,
        ] {
            for id in protocol.record().sources {
                cite(
                    &mut sources,
                    id,
                    "How hard each muscle is driven in Delp's maximal wrist efforts.",
                );
            }
        }
        cite(
            &mut sources,
            DELP_1996,
            "Maximum isometric wrist moments of ten men: the mean bending curve and its 95 % \
             interval (Fig. 2), each man's greatest moment (Abstract) and the moments at three \
             tilts (Table 1), with the posture and the men's ages.",
        );
        cite(
            &mut sources,
            "cdc-normal-rom",
            "The forearm's pronation limit, where it is put palm down.",
        );
        cite(&mut sources, "bodyparts3d-2009", "Shapes of the bones.");
        cite(
            &mut sources,
            "bodyparts3d-licence",
            "BodyParts3D, © The Database Center for Life Science, licensed under CC \
             Attribution 4.0 International: the bone surfaces drawn.",
        );
        Description {
            name: "wrist-strength".into(),
            title: "The wrist's strength, tested as Delp tested ten men".into(),
            summary: "The largest moment the arm model's muscles can hold at the wrist, in the \
                      posture and with the effort of Delp and colleagues' ten men: elbow bent \
                      90°; for bending and straightening the forearm thumb up, the finger \
                      muscles working with the wrist's; for tilting sideways the forearm palm \
                      down (the model's forearm turns 13° short of a full palm down) and the \
                      fingers free. The muscles that pull the tested way are at the voluntary \
                      ceiling, 0.96, the others working a little as measured or judged. Beside \
                      the model are the men's mean bending curve, its 95 % interval at 40° and, \
                      for tilting, each position's mean and the least and largest of the ten. \
                      Delp's men held their finger joints bent with rubber bands; the model's \
                      hand is one rigid body, so that is not matched. Nothing moves, so speed \
                      plays no part. Bone surfaces: BodyParts3D, © The Database Center for Life \
                      Science, CC BY 4.0."
                .into(),
            controls: self.panel.controls(),
            plots: vec![
                plot_spec(
                    "bending",
                    "Thumb up: bending and straightening the wrist",
                    "wrist bent toward the palm (°)",
                    "largest moment held (N·m)",
                ),
                plot_spec(
                    "tilting",
                    "Palm down: tilting the wrist sideways",
                    "wrist tilted toward the little finger (°)",
                    "largest moment held (N·m)",
                ),
            ],
            sources,
            camera: FROM_THE_SIDE,
            frame_seconds: 1.0 / 30.0,
        }
    }

    fn assets(&self) -> Vec<MeshAsset> {
        self.figure.assets()
    }

    fn view(&self) -> Option<Camera> {
        let q = self.drawn_pose().ok()?;
        let kinematics = self.arm.model.skeleton().kinematics(&q).ok()?;
        self.figure
            .view_from(self.home(), &self.arm, &kinematics, &FRAMED, &[])
    }

    fn set(&mut self, control: &str, value: f64) -> Result<(), LabError> {
        if self.panel.set(control, value)? {
            self.reset();
        }
        Ok(())
    }

    fn reset(&mut self) {
        self.time = 0.0;
    }

    fn advance(&mut self, seconds: f64) -> Result<(), LabError> {
        self.time += seconds.max(0.0);
        Ok(())
    }

    fn frame(&self) -> Frame {
        let (flexion, deviation) = self.angles();
        let mut scene = Vec::new();
        let mut notice = String::new();
        let mut readouts = Vec::new();
        // The test shown has its readouts first.
        let filled = match self.test() {
            Test::Bending => self
                .bending_readouts(flexion, &mut readouts)
                .and_then(|bending| {
                    Ok((bending, self.tilting_readouts(deviation, &mut readouts)?))
                }),
            Test::Tilting => self
                .tilting_readouts(deviation, &mut readouts)
                .and_then(|ulnar| Ok((self.bending_readouts(flexion, &mut readouts)?, ulnar))),
        };
        let mut cursors = (None, None);
        match filled.and_then(|moments| self.draw(&mut scene).map(|()| moments)) {
            Ok((bending, ulnar)) => {
                cursors = (Some([flexion, bending]), Some([deviation, ulnar]));
            }
            Err(error) => notice = error.to_string(),
        }
        Frame {
            time: self.time,
            readouts,
            scene,
            plots: vec![self.bending_plot(cursors.0), self.tilting_plot(cursors.1)],
            notice,
        }
    }
}
