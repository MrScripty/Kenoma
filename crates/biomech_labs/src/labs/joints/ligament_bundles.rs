//! The bundles of the elbow's collateral ligaments on the bones: how the
//! length and strain of each one change as the elbow bends about the axis
//! of its joint surfaces.

use biomech::ligament::LigamentLaw;
use biomech::path::{MusclePath, PathState};
use biomech_arm::{path_on, Arm};
use nalgebra::{DVector, Vector3};

use super::elbow::{bundle_name, bundle_role, Definitions, Drawing};
use super::kit::{
    capsule, label, line, measured, model_error, plot, readout, series, source, stopped, trimmed,
};
use crate::labs::Panel;
use crate::view::{Camera, Description, Frame, Item, PlotData, Role, SeriesKind};
use crate::{Lab, LabError};

/// Seconds Play takes to bend the elbow fully, straighten it and return.
const CYCLE: f64 = 12.0;
const FULL_BEND: f64 = 140.0;
/// How far from the elbow centre the bones are drawn, in metres.
const REACH: f64 = 0.055;
/// Spacing of the plotted samples, in degrees.
const PLOT_STEP: f64 = 2.0;
/// Distance from the centre of the anterior bundle's origin to the tip of
/// the sublime tubercle, and between the centres of the posterior bundle's
/// two attachments, at 0°, 30°, 60° and 90° of bending, in millimetres:
/// means of ten elbows (Camp et al. 2018, Table 3).
const MEASURED_ANGLES: [f64; 4] = [0.0, 30.0, 60.0, 90.0];
const ANTERIOR_BUNDLE_LENGTHS: [f64; 4] = [20.3, 21.3, 22.3, 22.6];
const POSTERIOR_BUNDLE_LENGTHS: [f64; 4] = [16.4, 15.5, 15.0, 16.0];
/// The arcs of bending in which a published elbow model takes each medial
/// bundle to carry load, in degrees (Terzini et al. 2017, Table I): the two
/// bands of the anterior bundle and the front band of the posterior bundle.
const TAUT_ARCS: [(&str, f64, f64); 3] = [
    ("mcl_anterior_bundle_anterior_band", 0.0, 50.0),
    ("mcl_anterior_bundle_posterior_band", 85.0, 140.0),
    ("mcl_posterior_bundle", 80.0, 140.0),
];
/// Strain of the anterior bundle at failure: the subject-weighted pool
/// (elbow ligament round LG1; `elbow-spec.toml` `failure_strain.medial`) of
/// its strain at the greatest load in a test to failure, 8.7 % (read in the
/// review of Looney et al. 2026, Table 3), and its failure stretch in
/// tension, 7.7 % (Jordan 2021, abstract): 8.2 %.
const FAILURE_STRAIN: f64 = 0.082;

struct Bundle {
    name: String,
    path: MusclePath,
    /// Newtons per metre of stretch on the straight part of the law.
    stiffness: f64,
    /// Metres.
    slack_length: f64,
    toe_strain: f64,
}

impl Bundle {
    fn law(&self, change: f64) -> LigamentLaw {
        LigamentLaw::from_linear_stiffness(
            self.slack_length + change,
            self.stiffness,
            self.toe_strain,
        )
    }
}

pub(crate) struct LigamentBundlesLab {
    panel: Panel,
    /// The arm with its elbow as a hinge about the axis of the joint surfaces.
    arm: Arm,
    drawing: Drawing,
    bundles: Vec<Bundle>,
    /// Length of every bundle at every [`PLOT_STEP`] degrees of bend, in
    /// metres: `[bend, length]`. The lengths depend on the bones alone.
    lengths: Vec<Vec<[f64; 2]>>,
    /// A point of the axis and its direction, world frame.
    axis: (Vector3<f64>, Vector3<f64>),
    time: f64,
}

impl LigamentBundlesLab {
    pub(crate) fn new() -> Result<Self, LabError> {
        let definitions = Definitions::load()?;
        let pair = &definitions.elbow.humeroulnar;
        let axis = (
            Vector3::from(pair.axis_point),
            Vector3::from(pair.axis).normalize(),
        );
        let arm = definitions.hinged_about(&axis.0, &axis.1)?;
        let drawing = Drawing::load(&arm, &definitions.elbow, REACH)?;
        let mut bundles = Vec::new();
        for ligament in &definitions.elbow.ligaments {
            bundles.push(Bundle {
                name: ligament.name.clone(),
                path: path_on(
                    &ligament.name,
                    &ligament.points,
                    &ligament.wraps,
                    &arm.bodies,
                )
                .map_err(model_error)?,
                stiffness: ligament.stiffness,
                slack_length: ligament.zero_load_length,
                toe_strain: ligament.toe_strain,
            });
        }
        let names: Vec<&str> = bundles
            .iter()
            .map(|bundle| bundle_name(&bundle.name))
            .collect();
        let panel = Panel::new()
            .range(
                "flexion",
                "Bend of the elbow",
                "°",
                (0.0, FULL_BEND, 1.0),
                90.0,
                true,
            )
            .choice("bundle", "Bundle", &names, 0)
            .range(
                "slack",
                "Change of the chosen bundle's slack length",
                "mm",
                (-1.0, 1.0, 0.1),
                0.0,
                true,
            );
        let mut lab = Self {
            panel,
            arm,
            drawing,
            bundles,
            lengths: Vec::new(),
            axis,
            time: 0.0,
        };
        let count = (FULL_BEND / PLOT_STEP).round() as u32;
        for bundle in &lab.bundles {
            let mut curve = Vec::with_capacity(count as usize + 1);
            for i in 0..=count {
                let at = PLOT_STEP * f64::from(i);
                curve.push([at, lab.path_state(bundle, at)?.length]);
            }
            lab.lengths.push(curve);
        }
        Ok(lab)
    }

    /// The bend now, in degrees: the slider value, taken up to the full
    /// bend, down to the straight elbow and back by Play.
    fn angle(&self) -> f64 {
        let chosen = self.panel.get("flexion");
        let travelled = 2.0 * FULL_BEND * (self.time / CYCLE).clamp(0.0, 1.0);
        let up = FULL_BEND - chosen;
        if travelled <= up {
            chosen + travelled
        } else if travelled <= up + FULL_BEND {
            FULL_BEND - (travelled - up)
        } else {
            travelled - up - FULL_BEND
        }
    }

    fn pose(&self, degrees: f64) -> DVector<f64> {
        let mut q = self.arm.reference_pose();
        if let Some(slot) = self
            .arm
            .coordinate("elbow_flexion")
            .and_then(|index| q.get_mut(index))
        {
            *slot = degrees.to_radians();
        }
        q
    }

    fn path_state(&self, bundle: &Bundle, degrees: f64) -> Result<PathState, LabError> {
        bundle
            .path
            .state(self.arm.model.skeleton(), &self.pose(degrees))
            .map_err(model_error)
    }

    fn chosen(&self) -> usize {
        (self.panel.get("bundle") as usize).min(self.bundles.len().saturating_sub(1))
    }

    /// The change of slack length that applies to bundle `index`, in metres.
    fn change(&self, index: usize) -> f64 {
        if index == self.chosen() {
            self.panel.get("slack") / 1e3
        } else {
            0.0
        }
    }

    fn build(&self) -> Result<Frame, LabError> {
        let angle = self.angle();
        let chosen = self.chosen();
        let bundle = self
            .bundles
            .get(chosen)
            .ok_or_else(|| model_error("no such bundle"))?;
        let path = self.path_state(bundle, angle)?;
        let law = bundle.law(self.change(chosen));
        let state = law.state(path.length);
        let lever = self
            .arm
            .coordinate("elbow_flexion")
            .and_then(|index| path.moment_arms.get(index).copied())
            .unwrap_or(0.0);
        let strain_with = |change: f64| {
            bundle
                .law(self.change(chosen) + change)
                .state(path.length)
                .strain
        };

        // Length and strain of every bundle through the whole bend.
        let mut lengths: Vec<Vec<[f64; 2]>> = Vec::new();
        let mut strains: Vec<Vec<[f64; 2]>> = Vec::new();
        let mut taut_now = 0;
        for (index, (other, curve)) in self.bundles.iter().zip(&self.lengths).enumerate() {
            let law = other.law(self.change(index));
            lengths.push(
                curve
                    .iter()
                    .map(|[at, length]| [*at, 1e3 * length])
                    .collect(),
            );
            strains.push(
                curve
                    .iter()
                    .map(|[at, length]| [*at, 100.0 * law.state(*length).strain])
                    .collect(),
            );
            // A bundle exactly at its slack length carries nothing worth counting.
            if law.state(self.path_state(other, angle)?.length).force > 0.01 {
                taut_now += 1;
            }
        }

        let name = bundle_name(&bundle.name);
        let mut length_series = vec![series(
            &format!("{name}: distance between its attachments"),
            lengths.get(chosen).cloned().unwrap_or_default(),
            SeriesKind::Model,
        )];
        let slack = 1e3 * law.zero_load_length;
        length_series.push(series(
            "its slack length",
            vec![[0.0, slack], [FULL_BEND, slack]],
            SeriesKind::Exact,
        ));
        // The two bands of the anterior bundle share one measurement, taken
        // between the middles of the bundle's attachments.
        let band_partner = match bundle.name.as_str() {
            "mcl_anterior_bundle_anterior_band" => Some("mcl_anterior_bundle_posterior_band"),
            "mcl_anterior_bundle_posterior_band" => Some("mcl_anterior_bundle_anterior_band"),
            _ => None,
        };
        if let Some(partner) = band_partner
            .and_then(|partner| self.bundles.iter().position(|other| other.name == partner))
        {
            length_series.push(series(
                "the other band of the anterior bundle",
                lengths.get(partner).cloned().unwrap_or_default(),
                SeriesKind::Model,
            ));
        }
        let published = if band_partner.is_some() {
            Some((
                "anterior bundle, middle of origin to tubercle: measured",
                ANTERIOR_BUNDLE_LENGTHS,
            ))
        } else if bundle.name == "mcl_posterior_bundle" {
            Some(("posterior bundle: measured", POSTERIOR_BUNDLE_LENGTHS))
        } else {
            None
        };
        if let Some((text, values)) = published {
            length_series.push(measured(
                text,
                MEASURED_ANGLES
                    .iter()
                    .zip(values)
                    .map(|(at, length)| [*at, length])
                    .collect(),
                "camp2018",
            ));
        }

        let mut strain_series: Vec<_> = self
            .bundles
            .iter()
            .zip(&strains)
            .map(|(other, curve)| {
                series(bundle_name(&other.name), curve.clone(), SeriesKind::Model)
            })
            .collect();
        for (bundle, from, to) in TAUT_ARCS {
            strain_series.push(measured(
                &format!(
                    "{}: taken to carry load from {}° to {}° in a published model",
                    bundle_name(bundle),
                    trimmed(from, 0),
                    trimmed(to, 0)
                ),
                vec![[from, 0.0], [to, 0.0]],
                "terzini2017",
            ));
        }
        strain_series.push(measured(
            "strain of the anterior bundle at failure, measured",
            vec![
                [0.0, 100.0 * FAILURE_STRAIN],
                [FULL_BEND, 100.0 * FAILURE_STRAIN],
            ],
            "looney2026",
        ));

        let notice = if self.time >= CYCLE {
            "The elbow has been bent fully, straightened and brought back. Press Reset to repeat."
                .to_string()
        } else {
            String::new()
        };
        Ok(Frame {
            time: self.time,
            readouts: vec![
                readout("Bend of the elbow", angle, "°"),
                readout(
                    &format!("Distance between the attachments of the {name}"),
                    1e3 * path.length,
                    "mm",
                ),
                readout("Its slack length", slack, "mm"),
                readout("Strain", 100.0 * state.strain, "%"),
                readout("Tension", state.force, "N"),
                readout(
                    "Lever about the bending axis (positive: its tension bends the elbow)",
                    1e3 * lever,
                    "mm",
                ),
                readout(
                    "Strain if the slack length were 0.5 mm shorter",
                    100.0 * strain_with(-0.5e-3),
                    "%",
                ),
                readout(
                    "Strain if the slack length were 0.5 mm longer",
                    100.0 * strain_with(0.5e-3),
                    "%",
                ),
                readout(
                    "Strain as a share of the anterior bundle's strain at failure",
                    100.0 * state.strain.max(0.0) / FAILURE_STRAIN,
                    "%",
                ),
                readout(
                    "Bundles under tension at this bend",
                    f64::from(taut_now),
                    "of 5",
                ),
            ],
            scene: self.scene(angle, chosen)?,
            plots: vec![
                PlotData {
                    name: "length".into(),
                    series: length_series,
                    cursor: Some([angle, 1e3 * path.length]),
                },
                PlotData {
                    name: "strain".into(),
                    series: strain_series,
                    cursor: Some([angle, 100.0 * state.strain]),
                },
            ],
            notice,
        })
    }

    fn scene(&self, angle: f64, chosen: usize) -> Result<Vec<Item>, LabError> {
        let skeleton = self.arm.model.skeleton();
        let kinematics = skeleton
            .kinematics(&self.pose(angle))
            .map_err(model_error)?;
        let mut scene = self.drawing.bones(&kinematics)?;
        scene.extend(self.drawing.cartilage(&kinematics)?);
        let (point, direction) = self.axis;
        scene.push(line(
            &[point - direction * 0.045, point + direction * 0.045],
            Role::Accent,
        ));
        scene.push(label(
            &(point - direction * 0.05),
            "axis of the joint surfaces",
        ));
        for (index, bundle) in self.bundles.iter().enumerate() {
            let path = self.path_state(bundle, angle)?;
            let state = bundle.law(self.change(index)).state(path.length);
            let role = bundle_role(state.strain, FAILURE_STRAIN);
            let radius = if index == chosen { 0.0013 } else { 0.0006 };
            for pair in path.points.windows(2) {
                if let [from, to] = pair {
                    scene.push(capsule(from, to, radius, role));
                }
            }
            if let (true, Some(first), Some(last)) =
                (index == chosen, path.points.first(), path.points.last())
            {
                let text = if state.strain > 0.0 {
                    format!(
                        "{}: {} mm, strain {} %",
                        bundle_name(&bundle.name),
                        trimmed(1e3 * path.length, 1),
                        trimmed(100.0 * state.strain, 1)
                    )
                } else {
                    format!(
                        "{}: {} mm, slack",
                        bundle_name(&bundle.name),
                        trimmed(1e3 * path.length, 1)
                    )
                };
                scene.push(label(&((first + last) * 0.5), text));
            }
        }
        Ok(scene)
    }
}

impl Lab for LigamentBundlesLab {
    fn describe(&self) -> Description {
        let centre = self.drawing.centre;
        Description {
            name: "ligament-bundles".into(),
            title: "Ligament bundles as the elbow bends".into(),
            summary: "The right elbow seen from its inner side, with the five ligament \
                      bundles of the model on the bones: three medial ones in view, two \
                      lateral ones on the far side (drag the picture round to see them). A \
                      bundle is green while it is stretched, grey while slack and orange \
                      beyond the strain at which the anterior bundle has been measured to \
                      fail. The forearm turns about one fixed line, the axis of the joint \
                      surfaces: the joint does not shift or tip here, and nothing is loaded. \
                      Each bundle is one straight band; real bundles are sheets of fibres."
                .into(),
            controls: self.panel.controls(),
            plots: vec![
                plot(
                    "length",
                    "Length of the chosen bundle against the bend",
                    "bend of the elbow (°)",
                    "distance between attachments (mm)",
                ),
                plot(
                    "strain",
                    "Strain of every bundle against the bend",
                    "bend of the elbow (°)",
                    "strain (%)",
                ),
            ],
            sources: vec![
                source(
                    "camp2018",
                    "Where the medial bundles attach, and the distance between their \
                     attachments at four angles of bending (Results and Table 3).",
                ),
                source(
                    "terzini2017",
                    "The arcs of bending in which each medial bundle carries load, as a \
                     published model takes them (Table I), and the stiffness of the two \
                     bands of the anterior bundle.",
                ),
                source(
                    "miguel2017",
                    "Stiffness of the posterior bundle and of the two lateral bundles, as \
                     used in a published elbow model.",
                ),
                source(
                    "rahman2018mcl",
                    "The ligament force law and its toe strain of 0.03.",
                ),
                source(
                    "looney2026",
                    "Strain of the anterior bundle at its greatest load in a test to \
                     failure, 8.7 % (Table 3 of a review); pooled with Jordan 2021's \
                     7.7 %, the 8.2 % the lab marks.",
                ),
                source(
                    "jordan2021thesis",
                    "Failure stretch of the anterior bundle in tension, 1.077 (11 \
                     bundles; abstract).",
                ),
                source(
                    "bodyparts3d-2009",
                    "The surfaces of the humerus, ulna and radius.",
                ),
            ],
            camera: Camera {
                target: [centre.x, centre.y - 0.004, centre.z],
                extent: [0.085, 0.075],
                azimuth: 160.0,
                elevation: 5.0,
            },
            frame_seconds: 1.0 / 60.0,
        }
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
        self.time = (self.time + seconds.max(0.0)).min(CYCLE);
        Ok(())
    }

    fn frame(&self) -> Frame {
        self.build()
            .unwrap_or_else(|error| stopped(self.time, &error))
    }
}
