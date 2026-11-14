//! A mass pushed along a line by a constant force (Newton's second law).

use crate::labs::{Panel, Trace};
use crate::view::{
    Camera, Description, Frame, Item, PlotData, PlotSpec, Readout, Role, Series, SeriesKind, Source,
};
use crate::{Lab, LabError};

const RULER_HALF_LENGTH: f64 = 5.0;
const LAST_TIME: f64 = 10.0;
/// Display length of a force arrow, in metres per newton.
const FORCE_SCALE: f64 = 0.2;
/// Display length of a velocity arrow, in metres per (metre per second).
const VELOCITY_SCALE: f64 = 0.3;

pub(crate) struct ForceLab {
    panel: Panel,
    time: f64,
    position: Trace,
    velocity: Trace,
}

impl ForceLab {
    pub(crate) fn new() -> Self {
        let panel = Panel::new()
            .range("force", "Net force", "N", (-10.0, 10.0, 0.5), 4.0, true)
            .range("mass", "Mass", "kg", (0.5, 10.0, 0.5), 2.0, true);
        let mut lab = Self {
            panel,
            time: 0.0,
            position: Trace::new(600),
            velocity: Trace::new(600),
        };
        lab.reset();
        lab
    }

    fn acceleration(&self) -> f64 {
        self.panel.get("force") / self.panel.get("mass")
    }

    fn state_at(&self, time: f64) -> (f64, f64) {
        let a = self.acceleration();
        (0.5 * a * time * time, a * time)
    }

    fn record(&mut self) {
        let (x, v) = self.state_at(self.time);
        self.position.push(self.time, x);
        self.velocity.push(self.time, v);
    }
}

impl Lab for ForceLab {
    fn describe(&self) -> Description {
        Description {
            name: "force".into(),
            title: "A constant force on a mass".into(),
            summary: "One mass on a frictionless line, pushed by a constant net force, \
                      starting at rest. There is no friction, drag or gravity in this model."
                .into(),
            controls: self.panel.controls(),
            plots: vec![
                PlotSpec {
                    name: "position".into(),
                    title: "Position".into(),
                    x_label: "time (s)".into(),
                    y_label: "position (m)".into(),
                },
                PlotSpec {
                    name: "velocity".into(),
                    title: "Velocity".into(),
                    x_label: "time (s)".into(),
                    y_label: "velocity (m/s)".into(),
                },
            ],
            sources: vec![Source {
                id: "dourmashkin-newtons-laws".into(),
                used_for: "Second law of motion: acceleration equals net force divided by mass."
                    .into(),
            }],
            camera: Camera {
                target: [0.0, 0.5, 0.0],
                extent: [11.5, 3.2],
                azimuth: 0.0,
                elevation: 8.0,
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
        self.position.clear();
        self.velocity.clear();
        self.record();
    }

    fn advance(&mut self, seconds: f64) -> Result<(), LabError> {
        if self.time < LAST_TIME {
            self.time = (self.time + seconds.max(0.0)).min(LAST_TIME);
            self.record();
        }
        Ok(())
    }

    fn frame(&self) -> Frame {
        let (force, mass) = (self.panel.get("force"), self.panel.get("mass"));
        let (x, v) = self.state_at(self.time);
        let radius = 0.22 * mass.cbrt();
        let centre = [x, radius, 0.0];
        let mut scene = vec![
            Item::Ruler {
                from: [-RULER_HALF_LENGTH, 0.0, 0.0],
                to: [RULER_HALF_LENGTH, 0.0, 0.0],
                ticks: 10,
                major: 5,
                value_from: -RULER_HALF_LENGTH,
                value_to: RULER_HALF_LENGTH,
                unit: "m".into(),
            },
            Item::Sphere {
                center: centre,
                radius,
                role: Role::Load,
            },
        ];
        if force != 0.0 {
            scene.push(Item::Arrow {
                from: centre,
                to: [x + FORCE_SCALE * force, radius, 0.0],
                role: Role::Force,
                label: format!("force {force:.1} N"),
            });
        }
        if v != 0.0 {
            scene.push(Item::Arrow {
                from: [x, 2.0 * radius + 0.3, 0.0],
                to: [x + VELOCITY_SCALE * v, 2.0 * radius + 0.3, 0.0],
                role: Role::Velocity,
                label: format!("velocity {v:.2} m/s"),
            });
        }
        let notice = if x.abs() > RULER_HALF_LENGTH {
            "The mass has passed the end of the ruler. The numbers keep going.".to_string()
        } else if self.time >= LAST_TIME {
            "The experiment ends at 10 s. Press Reset to run it again.".to_string()
        } else {
            String::new()
        };
        let series = |label: &str, trace: &Trace| {
            vec![Series {
                label: label.into(),
                points: trace.points(),
                kind: SeriesKind::Model,
                source: None,
            }]
        };
        Frame {
            time: self.time,
            readouts: vec![
                Readout {
                    label: "Acceleration".into(),
                    value: force / mass,
                    unit: "m/s²".into(),
                },
                Readout {
                    label: "Velocity".into(),
                    value: v,
                    unit: "m/s".into(),
                },
                Readout {
                    label: "Position".into(),
                    value: x,
                    unit: "m".into(),
                },
                Readout {
                    label: "Work done by the force".into(),
                    value: force * x,
                    unit: "J".into(),
                },
                Readout {
                    label: "Kinetic energy".into(),
                    value: 0.5 * mass * v * v,
                    unit: "J".into(),
                },
            ],
            scene,
            plots: vec![
                PlotData {
                    name: "position".into(),
                    series: series("position", &self.position),
                    cursor: Some([self.time, x]),
                },
                PlotData {
                    name: "velocity".into(),
                    series: series("velocity", &self.velocity),
                    cursor: Some([self.time, v]),
                },
            ],
            notice,
        }
    }
}
