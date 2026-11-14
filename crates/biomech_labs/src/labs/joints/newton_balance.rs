//! Newton's method on the out-of-balance force of a ball resting on
//! cartilage, one step at a time, with and without added stiffness.

use nalgebra::Vector3;

use super::ball::BallOnLayer;
use super::kit::{label, plot, readout, series, source, stopped, trimmed};
use crate::labs::Panel;
use crate::view::{Camera, Description, Frame, PlotData, Role, SeriesKind};
use crate::{Lab, LabError};

/// The ball and layer of the chapter on cartilage contact: a 10 mm ball on
/// 1.87 mm of cartilage with a Young's modulus of 0.7 MPa and a Poisson's
/// ratio of 0.495.
const RADIUS: f64 = 0.010;
const THICKNESS: f64 = 1.87e-3;
const MODULUS: f64 = 0.7e6;
const POISSON: f64 = 0.495;
/// Overlap beyond which the lab stops: half the layer's thickness, in metres.
const DEEPEST: f64 = 0.5 * THICKNESS;
/// The search is balanced when less than this is out of balance, in newtons.
const BALANCED: f64 = 1e-4;
/// Rings of points on the ball: enough for the layer's stiffness, a
/// difference of two nearly equal forces, to be right to a part in ten
/// thousand.
const RINGS: usize = 1600;
/// Most steps the lab takes.
const MOST_STEPS: usize = 40;
/// Simulated seconds for one Newton step: one press of Step.
const STEP_SECONDS: f64 = 1.0;

/// The ball at one step of the search.
#[derive(Clone, Copy)]
struct Iterate {
    /// Metres; negative when the ball is clear of the layer.
    overlap: f64,
    /// The layer's push, in newtons.
    push: f64,
    /// Load minus push, in newtons: positive when the ball must sink further.
    out_of_balance: f64,
    /// Rise of the layer's push per metre of overlap, in N/m.
    stiffness: f64,
    /// The step Newton's method takes from here, in metres; zero where it
    /// has none to take.
    step: f64,
}

/// Why the search ended.
#[derive(Clone, Copy, PartialEq)]
enum Ending {
    Balanced,
    /// No stiffness at all: the step would be a division by zero.
    NoStiffness,
    /// The next step leaves the range the layer's law is good for.
    TooFar,
    OutOfSteps,
}

pub(crate) struct NewtonBalanceLab {
    panel: Panel,
    model: BallOnLayer,
    /// Every step of the search for the controls as they stand, how it
    /// ended, and the balance the simulator's own search finds, in metres.
    path: Vec<Iterate>,
    ending: Ending,
    solver: f64,
    time: f64,
}

impl NewtonBalanceLab {
    pub(crate) fn new() -> Result<Self, LabError> {
        let panel = Panel::new()
            .range(
                "load",
                "Load on the ball",
                "N",
                (1.0, 60.0, 1.0),
                16.0,
                true,
            )
            .range(
                "start",
                "Starting overlap (negative: the ball starts clear of the layer)",
                "mm",
                (-0.3, 0.6, 0.01),
                0.5,
                true,
            )
            .range(
                "added",
                "Stiffness added to the layer's own",
                "N/mm",
                (0.0, 400.0, 10.0),
                0.0,
                true,
            );
        let mut lab = Self {
            panel,
            model: BallOnLayer::new(RADIUS, THICKNESS, MODULUS, POISSON, THICKNESS, RINGS)?,
            path: Vec::new(),
            ending: Ending::OutOfSteps,
            solver: 0.0,
            time: 0.0,
        };
        lab.solve()?;
        Ok(lab)
    }

    /// Runs the search for the controls as they stand.
    fn solve(&mut self) -> Result<(), LabError> {
        let (path, ending) = self.search(&self.model)?;
        self.path = path;
        self.ending = ending;
        self.solver = self.model.balance(self.panel.get("load"))?;
        Ok(())
    }

    /// Every step of the search from the starting overlap, and how it ended.
    fn search(&self, model: &BallOnLayer) -> Result<(Vec<Iterate>, Ending), LabError> {
        let load = self.panel.get("load");
        let added = self.panel.get("added") * 1e3;
        let mut overlap = self.panel.get("start") / 1e3;
        let mut path = Vec::new();
        loop {
            let push = model.force(overlap)?;
            // The layer's stiffness: the rise of its push over a small step either way.
            let small = 2e-6;
            let stiffness =
                (model.force(overlap + small)? - model.force(overlap - small)?) / (2.0 * small);
            let out_of_balance = load - push;
            let mut here = Iterate {
                overlap,
                push,
                out_of_balance,
                stiffness,
                step: 0.0,
            };
            let ending = if out_of_balance.abs() <= BALANCED {
                Some(Ending::Balanced)
            } else if stiffness + added <= 1e-6 {
                Some(Ending::NoStiffness)
            } else {
                here.step = out_of_balance / (stiffness + added);
                if overlap + here.step > DEEPEST {
                    Some(Ending::TooFar)
                } else if path.len() >= MOST_STEPS {
                    Some(Ending::OutOfSteps)
                } else {
                    None
                }
            };
            path.push(here);
            if let Some(ending) = ending {
                return Ok((path, ending));
            }
            overlap += here.step;
        }
    }

    fn build(&self) -> Result<Frame, LabError> {
        let model = &self.model;
        let load = self.panel.get("load");
        let (path, ending) = (&self.path, self.ending);
        let last = path.len().saturating_sub(1);
        let shown = ((self.time / STEP_SECONDS + 1e-9).floor() as usize).min(last);
        let here = path
            .get(shown)
            .copied()
            .ok_or_else(|| LabError::Model("the search has no steps".into()))?;
        let closed_form =
            (load / (std::f64::consts::PI * model.pressure_per_overlap() * RADIUS)).sqrt();
        let solver = self.solver;

        // The curve Newton's method works on, and its steps so far: along
        // the tangent to zero, then straight to the curve.
        let curve: Vec<[f64; 2]> = (0..=120)
            .map(|i| {
                let overlap = -0.3e-3 + 1.2e-3 * f64::from(i) / 120.0;
                [1e3 * overlap, load - model.closed_form_force(overlap)]
            })
            .collect();
        let mut zigzag = Vec::new();
        for iterate in path.iter().take(shown + 1) {
            zigzag.push([1e3 * iterate.overlap, 0.0]);
            zigzag.push([1e3 * iterate.overlap, iterate.out_of_balance]);
        }
        let steps: Vec<[f64; 2]> = path
            .iter()
            .enumerate()
            .map(|(index, iterate)| [index as f64, 1e3 * iterate.overlap])
            .collect();

        let mut scene = model.scene(here.overlap);
        scene.push(model.force_arrow(
            here.overlap,
            -load,
            Role::Load,
            format!("load {} N", trimmed(load, 1)),
        ));
        if here.push > 0.0 {
            scene.push(model.force_arrow(
                here.overlap,
                here.push,
                Role::Force,
                format!("layer pushes back {} N", trimmed(here.push, 1)),
            ));
        }
        let state = if here.overlap < 0.0 {
            format!(
                "clear of the layer by {} mm",
                trimmed(-1e3 * here.overlap, 3)
            )
        } else {
            format!("overlap {} mm", trimmed(1e3 * here.overlap, 4))
        };
        scene.push(label(
            &Vector3::new(-0.0125, 0.0016, RADIUS),
            format!(
                "step {shown}: {state}, {} N out of balance",
                trimmed(here.out_of_balance, 2)
            ),
        ));

        let notice = if shown < last {
            String::new()
        } else {
            match ending {
                Ending::Balanced => format!(
                    "Balance after {last} steps: the layer's push equals the load. Press Reset \
                     to watch again."
                ),
                Ending::NoStiffness => "The ball is clear of the layer. Moving it a little \
                     changes no force, so the stiffness is zero and Newton's step, a force \
                     divided by a stiffness, has no value. Add stiffness and the ball moves."
                    .to_string(),
                Ending::TooFar => format!(
                    "Newton's step from here is {} mm, which would press the ball more than \
                     half-way through the layer. The layer is barely touched, so its stiffness \
                     is small and the step is far too long. Add stiffness to shorten it.",
                    trimmed(1e3 * here.step, 2)
                ),
                Ending::OutOfSteps => format!(
                    "Still out of balance after {MOST_STEPS} steps: with this much added \
                     stiffness every step is short. Lower it to finish sooner."
                ),
            }
        };
        Ok(Frame {
            time: self.time,
            readouts: vec![
                readout("Newton steps taken", shown as f64, ""),
                readout("Overlap", 1e3 * here.overlap, "mm"),
                readout("Push of the layer", here.push, "N"),
                readout(
                    "Out of balance: load minus the layer's push",
                    here.out_of_balance,
                    "N",
                ),
                readout("Stiffness of the layer here", here.stiffness / 1e3, "N/mm"),
                readout("Step to take next", 1e3 * here.step, "mm"),
                readout("Steps needed in all", last as f64, ""),
                readout("Overlap at balance: closed form", 1e3 * closed_form, "mm"),
                readout(
                    "Overlap at balance: the simulator's own search",
                    1e3 * solver,
                    "mm",
                ),
            ],
            scene,
            plots: vec![
                PlotData {
                    name: "newton".into(),
                    series: vec![
                        series("load minus the layer's push", curve, SeriesKind::Model),
                        series(
                            "Newton's steps so far: each mark on the axis is one overlap tried",
                            zigzag,
                            SeriesKind::Exact,
                        ),
                    ],
                    cursor: Some([1e3 * here.overlap, here.out_of_balance]),
                },
                PlotData {
                    name: "path".into(),
                    series: vec![
                        series("overlap after each step", steps, SeriesKind::Model),
                        series(
                            "balance, from the closed form",
                            vec![
                                [0.0, 1e3 * closed_form],
                                [last.max(1) as f64, 1e3 * closed_form],
                            ],
                            SeriesKind::Exact,
                        ),
                    ],
                    cursor: Some([shown as f64, 1e3 * here.overlap]),
                },
            ],
            notice,
        })
    }
}

impl Lab for NewtonBalanceLab {
    fn describe(&self) -> Description {
        Description {
            name: "newton-balance".into(),
            title: "Newton's method finding where a ball rests on cartilage".into(),
            summary: "A 10 mm ball under a steady load sinks into a 1.87 mm layer of \
                      cartilage until the layer pushes back as hard as the load pushes down. \
                      Each press of Step takes one step of Newton's method towards that \
                      balance: the out-of-balance force divided by the stiffness. Added \
                      stiffness shortens every step. The ball moves straight down only, and \
                      the search takes no account of time: these are steps of a calculation, \
                      not a motion."
                .into(),
            controls: self.panel.controls(),
            plots: vec![
                plot(
                    "newton",
                    "Out-of-balance force against overlap",
                    "overlap (mm)",
                    "load minus the layer's push (N)",
                ),
                plot(
                    "path",
                    "Overlap after each step",
                    "Newton steps taken",
                    "overlap (mm)",
                ),
            ],
            sources: vec![
                source(
                    "bei2004",
                    "The pressure law of the cartilage layer (equation 1).",
                ),
                source(
                    "rahman2018mcl",
                    "Young's modulus 0.7 MPa and Poisson's ratio 0.495 used for elbow \
                     cartilage in a published model (section 2).",
                ),
                source(
                    "miyamura2019",
                    "The thickness of the layer, 1.87 mm: the cartilage of the trochlea and \
                     of the notch of the ulna together.",
                ),
            ],
            camera: Camera {
                target: [0.0, 0.0105, 0.0],
                extent: [0.042, 0.034],
                azimuth: 0.0,
                elevation: 0.0,
            },
            frame_seconds: STEP_SECONDS / 6.0,
        }
    }

    fn set(&mut self, control: &str, value: f64) -> Result<(), LabError> {
        self.panel.set(control, value)?;
        self.reset();
        self.solve()
    }

    fn reset(&mut self) {
        self.time = 0.0;
    }

    fn advance(&mut self, seconds: f64) -> Result<(), LabError> {
        // Time counts steps; it stops a little after the last possible one.
        self.time = (self.time + seconds.max(0.0)).min((MOST_STEPS + 1) as f64 * STEP_SECONDS);
        Ok(())
    }

    fn frame(&self) -> Frame {
        self.build()
            .unwrap_or_else(|error| stopped(self.time, &error))
    }
}
