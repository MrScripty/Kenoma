//! Stage 2 with the elbow locked: the fibres shorten against a tendon that stretches.

use biomech::model::Tendon;
use nalgebra::Vector3;

use super::stage_arm::{
    arrow, bar, centimetres, label, line, readout, Arm, Run, Snapshot, RESTING_ACTIVATION,
    TENDON_STRAIN_AT_MAX_FORCE,
};
use crate::labs::{Panel, Trace};
use crate::view::{
    Camera, Description, Frame, Item, PlotData, PlotSpec, Role, Series, SeriesKind, Source,
};
use crate::{Lab, LabError};

/// Simulated seconds per second of watching: shown ten times slower than life.
const SLOW_MOTION: f64 = 0.1;
/// The run ends after this many simulated seconds.
const LAST_TIME: f64 = 1.5;
/// Longest simulated time between two plotted points, in seconds.
const PLOT_INTERVAL: f64 = 0.001;
/// Display length of a force arrow, in metres per newton.
const FORCE_SCALE: f64 = 2.0e-4;
/// Angle between samples of the steady torque curve, in degrees.
const ANGLE_STEP: usize = 5;
/// Elongation of the distal biceps tendon during steady efforts to bend the
/// elbow, held at 70°, in millimetres against force as a percentage of maximum
/// voluntary force (Smart et al. 2021, Results p. 7).
const MEASURED_STRETCH: [[f64; 2]; 4] = [[5.0, 2.78], [10.0, 3.98], [60.0, 13.88], [80.0, 15.47]];

struct History {
    force: Trace,
    rigid_force: Trace,
    fibre_change: Trace,
    tendon_change: Trace,
}

impl History {
    fn new() -> Self {
        let trace = || Trace::new(900);
        Self {
            force: trace(),
            rigid_force: trace(),
            fibre_change: trace(),
            tendon_change: trace(),
        }
    }
}

/// Curves that do not change while a run plays.
struct Curves {
    /// Steady torque against elbow angle at the current excitation.
    stretchy_torque: Vec<[f64; 2]>,
    rigid_torque: Vec<[f64; 2]>,
    /// Steady tendon elongation from rest (mm) against steady force (% of
    /// the force at full activation), at the locked angle.
    elongation: Vec<[f64; 2]>,
    /// Steady force at full activation at the locked angle, in newtons.
    full_force: f64,
}

pub(crate) struct FixedEndContractionLab {
    panel: Panel,
    stretchy: Run,
    rigid: Run,
    /// Fibre and tendon lengths at the start, in metres.
    rest: (f64, f64),
    history: History,
    curves: Curves,
}

impl FixedEndContractionLab {
    pub(crate) fn new() -> Result<Self, LabError> {
        let panel = Panel::new()
            .range(
                "excitation",
                "Excitation",
                "",
                (RESTING_ACTIVATION, 1.0, 0.01),
                1.0,
                false,
            )
            .range(
                "angle",
                "Elbow angle (locked)",
                "°",
                (5.0, 130.0, 5.0),
                70.0,
                true,
            )
            .range(
                "strain",
                "Tendon strain at maximum isometric force",
                "%",
                (1.0, 10.0, 0.1),
                100.0 * TENDON_STRAIN_AT_MAX_FORCE,
                true,
            );
        let (stretchy, rigid) = Self::start(&panel)?;
        let rest = Self::lengths(&stretchy, &panel)?;
        let curves = Self::curves(&stretchy, &rigid, &panel)?;
        let mut lab = Self {
            panel,
            stretchy,
            rigid,
            rest,
            history: History::new(),
            curves,
        };
        lab.record()?;
        Ok(lab)
    }

    fn start(panel: &Panel) -> Result<(Run, Run), LabError> {
        let angle = panel.get("angle").to_radians();
        let strain = 0.01 * panel.get("strain");
        Ok((
            Run::new(Arm::new(Tendon::Stretchy, 0.0, strain)?, angle, true)?,
            Run::new(Arm::new(Tendon::Rigid, 0.0, strain)?, angle, true)?,
        ))
    }

    fn lengths(run: &Run, panel: &Panel) -> Result<(f64, f64), LabError> {
        let now = run.snapshot(panel.get("excitation"))?;
        Ok((now.muscle.fiber_length, now.muscle.tendon_length))
    }

    fn curves(stretchy: &Run, rigid: &Run, panel: &Panel) -> Result<Curves, LabError> {
        let excitation = panel.get("excitation");
        let (mut stretchy_torque, mut rigid_torque) = (Vec::new(), Vec::new());
        for degrees in (0..=130).step_by(ANGLE_STEP) {
            let angle = f64::from(degrees).to_radians();
            stretchy_torque.push([
                f64::from(degrees),
                stretchy.arm.held(angle, excitation)?.muscle_torque,
            ]);
            rigid_torque.push([
                f64::from(degrees),
                rigid.arm.held(angle, excitation)?.muscle_torque,
            ]);
        }
        let angle = panel.get("angle").to_radians();
        let rest = stretchy.arm.held(angle, RESTING_ACTIVATION)?;
        let full = stretchy.arm.held(angle, 1.0)?;
        let mut elongation = Vec::new();
        for step in 0..=33 {
            let activation = RESTING_ACTIVATION + 0.03 * f64::from(step);
            let at = stretchy.arm.held(angle, activation)?;
            elongation.push([
                100.0 * at.muscle.tendon_force / full.muscle.tendon_force,
                1000.0 * (at.muscle.tendon_length - rest.muscle.tendon_length),
            ]);
        }
        Ok(Curves {
            stretchy_torque,
            rigid_torque,
            elongation,
            full_force: full.muscle.tendon_force,
        })
    }

    fn now(&self) -> Result<(Snapshot, Snapshot), LabError> {
        let excitation = self.panel.get("excitation");
        Ok((
            self.stretchy.snapshot(excitation)?,
            self.rigid.snapshot(excitation)?,
        ))
    }

    fn record(&mut self) -> Result<(), LabError> {
        let (stretchy, rigid) = self.now()?;
        let time = self.stretchy.time();
        let history = &mut self.history;
        history.force.push(time, stretchy.muscle.tendon_force);
        history.rigid_force.push(time, rigid.muscle.tendon_force);
        history
            .fibre_change
            .push(time, 1000.0 * (stretchy.muscle.fiber_length - self.rest.0));
        history
            .tendon_change
            .push(time, 1000.0 * (stretchy.muscle.tendon_length - self.rest.1));
        Ok(())
    }

    fn restart(&mut self) -> Result<(), LabError> {
        let (stretchy, rigid) = Self::start(&self.panel)?;
        self.rest = Self::lengths(&stretchy, &self.panel)?;
        self.curves = Self::curves(&stretchy, &rigid, &self.panel)?;
        self.stretchy = stretchy;
        self.rigid = rigid;
        self.history = History::new();
        self.record()
    }

    /// The muscle and tendon laid out straight along a ruler, fibres first.
    fn scene(&self, now: &Snapshot) -> Vec<Item> {
        let at = |x: f64, y: f64| Vector3::new(x, y, 0.0);
        let (fibre, tendon) = (now.muscle.fiber_length, now.muscle.tendon_length);
        let end = fibre + tendon;
        let (rest_fibre, rest_tendon) = self.rest;
        // Rows of the picture, from the top down.
        let (names, parts, pull_row, start_row, change_row, ruler_row) =
            (0.1, 0.045, -0.05, -0.105, -0.185, -0.215);
        let block = |x: f64| Item::Box {
            center: [x, -0.05, 0.0],
            half_extents: [0.012, 0.085, 0.02],
            axes: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            role: Role::Bone,
        };
        let mut items = vec![
            block(-0.012),
            block(end + 0.012),
            label(at(0.02, names), "upper arm (fixed)"),
            label(
                at(end - 0.045, names),
                format!("forearm (locked at {:.0}°)", self.panel.get("angle")),
            ),
            bar(at(0.0, 0.0), at(fibre, 0.0), 0.013, Role::Muscle),
            bar(at(fibre, 0.0), at(end, 0.0), 0.0045, Role::Tendon),
            label(
                at(0.5 * fibre, parts),
                format!("fibres {}", centimetres(fibre)),
            ),
            label(
                at(fibre + 0.5 * tendon, parts),
                format!(
                    "tendon {}, strain {:.2} %",
                    centimetres(tendon),
                    100.0 * now.muscle.tendon_strain
                ),
            ),
            // The same muscle as it was at the start.
            bar(
                at(0.0, start_row),
                at(rest_fibre, start_row),
                0.008,
                Role::Reference,
            ),
            bar(
                at(rest_fibre, start_row),
                at(rest_fibre + rest_tendon, start_row),
                0.003,
                Role::Reference,
            ),
            label(
                at(0.5 * (rest_fibre + rest_tendon), start_row - 0.035),
                format!(
                    "at the start: fibres {}, tendon {}",
                    centimetres(rest_fibre),
                    centimetres(rest_tendon)
                ),
            ),
            Item::Ruler {
                from: [0.0, ruler_row, 0.0],
                to: [0.4, ruler_row, 0.0],
                ticks: 40,
                major: 10,
                value_from: 0.0,
                value_to: 40.0,
                unit: "cm".into(),
            },
            line(
                &[at(rest_fibre, start_row), at(rest_fibre, ruler_row)],
                Role::Guide,
            ),
            line(&[at(fibre, 0.0), at(fibre, ruler_row)], Role::Accent),
        ];
        let moved = fibre - rest_fibre;
        if moved.abs() > 2e-4 {
            items.push(arrow(
                at(rest_fibre, change_row),
                at(fibre, change_row),
                Role::Accent,
                "",
            ));
        }
        items.push(label(
            at(0.5 * (fibre + rest_fibre) + 0.13, change_row),
            format!(
                "fibres {} {:.1} mm",
                if moved > 0.0 {
                    "longer by"
                } else {
                    "shorter by"
                },
                1000.0 * moved.abs()
            ),
        ));
        let pull = now.muscle.tendon_force;
        if pull > 0.5 {
            items.push(arrow(
                at(end, pull_row),
                at(end - FORCE_SCALE * pull, pull_row),
                Role::Force,
                "",
            ));
        }
        items.push(label(
            at(end - 0.19, pull_row + 0.012),
            format!("pull on the forearm {pull:.0} N"),
        ));
        items
    }
}

fn series(label: &str, points: Vec<[f64; 2]>) -> Series {
    Series {
        label: label.into(),
        points,
        kind: SeriesKind::Model,
        source: None,
    }
}

impl Lab for FixedEndContractionLab {
    fn describe(&self) -> Description {
        let plot = |name: &str, title: &str, x_label: &str, y_label: &str| PlotSpec {
            name: name.into(),
            title: title.into(),
            x_label: x_label.into(),
            y_label: y_label.into(),
        };
        Description {
            name: "fixed-end-contraction".into(),
            title: "A contraction with both ends held".into(),
            summary: "The long head of the biceps with its tendon as a spring, drawn straightened \
                      out along a ruler: all the fibres, then all the tendon. The elbow is \
                      locked, so the two ends cannot move. At the start the muscle rests, and \
                      from then on it receives the excitation on the slider. Shown ten times \
                      slower than life. The energy a real tendon loses each time it is \
                      stretched and let go is left out."
                .into(),
            controls: self.panel.controls(),
            plots: vec![
                plot("force", "Force on the bones", "time (s)", "force (N)"),
                plot(
                    "lengths",
                    "Change of length since the start",
                    "time (s)",
                    "change (mm)",
                ),
                plot(
                    "torque",
                    "Steady torque at this excitation",
                    "elbow angle (°)",
                    "torque (N·m)",
                ),
                plot(
                    "elongation",
                    "Steady tendon stretch against force",
                    "force (% of maximum)",
                    "stretch since rest (mm)",
                ),
            ],
            sources: vec![
                Source {
                    id: "holzbaur2005".into(),
                    used_for: "Maximum isometric force, optimal fibre length and tendon slack \
                               length of the long head of the biceps (table 1)."
                        .into(),
                },
                Source {
                    id: "degroote2016-supplement".into(),
                    used_for: "The tendon force curve and the fibre curves.".into(),
                },
                Source {
                    id: "opensim-degrootefregly2016muscle".into(),
                    used_for: "The tendon strain of 4.9 % at maximum isometric force, and the \
                               corrected form of the curves."
                        .into(),
                },
                Source {
                    id: "smart2021".into(),
                    used_for: "Measured stretch of the biceps tendon at the elbow during \
                               steady efforts to bend the elbow, held at 70°."
                        .into(),
                },
            ],
            camera: Camera {
                target: [0.195, -0.07, 0.0],
                extent: [0.54, 0.41],
                azimuth: 0.0,
                elevation: 0.0,
            },
            frame_seconds: 1.0 / 120.0,
        }
    }

    fn set(&mut self, control: &str, value: f64) -> Result<(), LabError> {
        if self.panel.set(control, value)? {
            self.restart()?;
        } else {
            self.curves = Self::curves(&self.stretchy, &self.rigid, &self.panel)?;
        }
        Ok(())
    }

    fn reset(&mut self) {
        // Restarting rebuilds a model that was built once already with these values.
        let _ = self.restart();
    }

    fn advance(&mut self, seconds: f64) -> Result<(), LabError> {
        if self.stretchy.stop().is_some() || self.stretchy.ended(LAST_TIME) {
            return Ok(());
        }
        let left = LAST_TIME - self.stretchy.time();
        let mut remaining = (seconds.max(0.0) * SLOW_MOTION).min(left);
        let excitation = self.panel.get("excitation");
        // Record often enough for smooth plots, however long the request.
        while remaining > 0.0 && self.stretchy.stop().is_none() {
            let step = remaining.min(PLOT_INTERVAL);
            let taken = self.stretchy.advance(step, excitation)?;
            self.rigid.advance(taken, excitation)?;
            self.record()?;
            remaining -= step;
        }
        Ok(())
    }

    fn frame(&self) -> Frame {
        let time = self.stretchy.time();
        let Ok((now, rigid)) = self.now() else {
            return Frame {
                time,
                readouts: Vec::new(),
                scene: Vec::new(),
                plots: Vec::new(),
                notice: "The model could not be evaluated in this state.".into(),
            };
        };
        let start = self.stretchy.start_energy();
        let notice = match self.stretchy.stop() {
            Some(stop) => stop.sentence().to_string(),
            None if self.stretchy.ended(LAST_TIME) => {
                "The run ends at 1.5 s. Press Reset to run it again.".to_string()
            }
            None => String::new(),
        };
        let history = &self.history;
        Frame {
            time,
            readouts: vec![
                readout("Activation", now.activation, ""),
                readout("Force on the bones", now.muscle.tendon_force, "N"),
                readout(
                    "Force with a tendon that cannot stretch",
                    rigid.muscle.tendon_force,
                    "N",
                ),
                readout("Fibre length", 100.0 * now.muscle.fiber_length, "cm"),
                readout("Tendon length", 100.0 * now.muscle.tendon_length, "cm"),
                readout(
                    "Fibres shorter than at the start by",
                    1000.0 * (self.rest.0 - now.muscle.fiber_length),
                    "mm",
                ),
                readout("Tendon strain", 100.0 * now.muscle.tendon_strain, "%"),
                readout(
                    "Fibre length ÷ optimal fibre length",
                    now.muscle.norm_fiber_length,
                    "",
                ),
                readout("Active force–length factor", now.active_factor, ""),
                readout("Passive force–length factor", now.passive_factor, ""),
                readout("Force–velocity factor", now.velocity_factor, ""),
                readout("Muscle torque", now.muscle_torque, "N·m"),
                readout("Work done by the active fibres", self.stretchy.work(), "J"),
                readout(
                    "Tendon energy gained",
                    now.energy.tendon - start.tendon,
                    "J",
                ),
                readout(
                    "Passive fibre energy gained",
                    now.energy.passive_fibre - start.passive_fibre,
                    "J",
                ),
            ],
            scene: self.scene(&now),
            plots: vec![
                PlotData {
                    name: "force".into(),
                    series: vec![
                        series("tendon that stretches", history.force.points()),
                        series("tendon that cannot stretch", history.rigid_force.points()),
                    ],
                    cursor: Some([time, now.muscle.tendon_force]),
                },
                PlotData {
                    name: "lengths".into(),
                    series: vec![
                        series("fibres", history.fibre_change.points()),
                        series("tendon", history.tendon_change.points()),
                    ],
                    cursor: Some([time, 1000.0 * (now.muscle.fiber_length - self.rest.0)]),
                },
                PlotData {
                    name: "torque".into(),
                    series: vec![
                        series("tendon that stretches", self.curves.stretchy_torque.clone()),
                        series(
                            "tendon that cannot stretch",
                            self.curves.rigid_torque.clone(),
                        ),
                    ],
                    cursor: Some([now.angle.to_degrees(), now.muscle_torque]),
                },
                PlotData {
                    name: "elongation".into(),
                    series: vec![
                        series("model, at the locked angle", self.curves.elongation.clone()),
                        Series {
                            label: "measured at 70°: all groups at 5 % and 10 %, young men at \
                                    60 % and 80 %"
                                .into(),
                            points: MEASURED_STRETCH.to_vec(),
                            kind: SeriesKind::Measured,
                            source: Some("smart2021".into()),
                        },
                    ],
                    cursor: Some([
                        100.0 * now.muscle.tendon_force / self.curves.full_force,
                        1000.0 * (now.muscle.tendon_length - self.rest.1),
                    ]),
                },
            ],
            notice,
        }
    }
}
