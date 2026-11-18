//! Two strips of tendon side by side, held at one end and pulled by
//! different forces at the other, bonded, free to slide, or sliding against
//! a bounded shear.

use biomech::interfaces::plane::{Elastic, PlaneState};
use biomech::interfaces::strips::{Join, Pulled, Strips};
use biomech::tissue::interface::{LOOSE_TISSUE_SHEAR_LIMIT, LOOSE_TISSUE_SHEAR_STIFFNESS};
use biomech_arm::tissue_definition::TissueDefinition;
use nalgebra::Vector3;

use super::super::joints::kit::{
    arrow, label, line, model_error, plot, readout, ruler, series, source, stopped, trimmed,
};
use crate::labs::Panel;
use crate::view::{Camera, Description, Frame, Item, PlotData, Role, SeriesKind};
use crate::{Lab, LabError};

/// Length, width and depth of each strip, in metres: a size chosen for the
/// laboratory, near that of a subtendon of the distal biceps.
const LENGTH: f64 = 0.06;
const WIDTH: f64 = 0.003;
const DEPTH: f64 = 0.003;
/// Quadrilaterals along and across each strip.
const ALONG: usize = 40;
const ACROSS: usize = 3;
/// Stiffness that holds the two sides together, in pascals per metre.
const PENALTY: f64 = 1.0e10;
/// Spacing of the marks drawn across both strips at rest, in metres.
const MARK: f64 = 0.01;

const JOINS: [&str; 3] = [
    "bonded: no slip, no separation",
    "frictionless: no separation, free to slide",
    "bounded shear: no separation, sliding resisted up to a limit",
];

/// The three results for one setting: bonded, frictionless, chosen.
struct Solved {
    bonded: Pulled,
    free: Pulled,
    chosen: Pulled,
}

pub(crate) struct SlidingStripsLab {
    panel: Panel,
    /// Seconds run; the model itself does not change with time.
    time: f64,
    material: Elastic,
    result: Result<Solved, LabError>,
}

impl SlidingStripsLab {
    pub(crate) fn new() -> Result<Self, LabError> {
        let constants = TissueDefinition::atlas().map_err(model_error)?.constants;
        let (mu, k) = (
            constants.tendon_shear_modulus.value,
            constants.tendon_bulk_modulus.value,
        );
        let material = Elastic {
            young: 9.0 * k * mu / (3.0 * k + mu),
            poisson: (3.0 * k - 2.0 * mu) / (2.0 * (3.0 * k + mu)),
            thickness: DEPTH,
            state: PlaneState::Stress,
        };
        let panel = Panel::new()
            .choice("join", "How the strips are joined", &JOINS, 0)
            .range(
                "force_a",
                "Pull on strip A (upper)",
                "mN",
                (0.0, 100.0, 1.0),
                50.0,
                true,
            )
            .range(
                "force_b",
                "Pull on strip B (lower)",
                "mN",
                (0.0, 100.0, 1.0),
                25.0,
                true,
            )
            .range(
                "limit",
                "Largest shear the interface carries",
                "Pa",
                (30.0, 1000.0, 10.0),
                LOOSE_TISSUE_SHEAR_LIMIT,
                true,
            )
            .range(
                "stiffness",
                "Shear stiffness of the interface",
                "kPa/mm",
                (0.3, 10.0, 0.1),
                LOOSE_TISSUE_SHEAR_STIFFNESS / 1e6,
                true,
            );
        let mut lab = Self {
            panel,
            time: 0.0,
            material,
            result: Err(LabError::Model("not yet solved".into())),
        };
        lab.solve();
        Ok(lab)
    }

    fn strips(&self) -> Strips {
        // Strip A is the upper one in the drawing: the model's strip B lies
        // above its strip A, so the forces are given the other way round.
        Strips {
            length: LENGTH,
            width: WIDTH,
            along: ALONG,
            across: ACROSS,
            material: self.material,
            forces: (
                self.panel.get("force_b") / 1e3,
                self.panel.get("force_a") / 1e3,
            ),
            penalty: PENALTY,
        }
    }

    fn join(&self) -> Join {
        match self.panel.get("join") as usize {
            0 => Join::Bonded,
            1 => Join::Frictionless,
            _ => Join::BoundedShear {
                stiffness: self.panel.get("stiffness") * 1e6,
                limit: self.panel.get("limit"),
            },
        }
    }

    fn solve(&mut self) {
        let strips = self.strips();
        let join = self.join();
        self.result = (|| -> Result<Solved, biomech::interfaces::plane::PlaneError> {
            Ok(Solved {
                bonded: strips.pull(Join::Bonded)?,
                free: strips.pull(Join::Frictionless)?,
                chosen: strips.pull(join)?,
            })
        })()
        .map_err(model_error);
    }

    fn build(&self, solved: &Solved) -> Frame {
        let strips = self.strips();
        let p = &solved.chosen;
        let u = &p.displacements;
        let at = |upper: bool, i: usize, j: usize| -> Vector3<f64> {
            let n = strips.node(upper, i, j);
            let x = LENGTH * i as f64 / ALONG as f64 + u[2 * n];
            let y =
                if upper { WIDTH } else { 0.0 } + WIDTH * j as f64 / ACROSS as f64 + u[2 * n + 1];
            Vector3::new(x, y, 0.0)
        };
        let mut scene = Vec::new();
        for (upper, role) in [(true, Role::Tendon), (false, Role::Ligament)] {
            let mut vertices = Vec::new();
            let mut triangles = Vec::new();
            for i in 0..=ALONG {
                for j in 0..=ACROSS {
                    let v = at(upper, i, j);
                    vertices.push([v.x, v.y, 0.0]);
                }
            }
            let index = |i: usize, j: usize| (i * (ACROSS + 1) + j) as u32;
            for i in 0..ALONG {
                for j in 0..ACROSS {
                    triangles.push([index(i, j), index(i + 1, j), index(i + 1, j + 1)]);
                    triangles.push([index(i, j), index(i + 1, j + 1), index(i, j + 1)]);
                }
            }
            scene.push(Item::Mesh {
                vertices,
                triangles,
                role,
            });
        }
        // Marks drawn straight across both strips at rest.
        let step = (MARK / LENGTH * ALONG as f64).round() as usize;
        for i in (0..=ALONG).step_by(step.max(1)) {
            for upper in [false, true] {
                scene.push(line(
                    &[
                        at(upper, i, 0) + Vector3::new(0.0, 0.0, 0.0005),
                        at(upper, i, ACROSS) + Vector3::new(0.0, 0.0, 0.0005),
                    ],
                    Role::Guide,
                ));
            }
        }
        let (fa, fb) = (self.panel.get("force_a"), self.panel.get("force_b"));
        for (upper, force) in [(true, fa), (false, fb)] {
            let from =
                at(upper, ALONG, ACROSS / 2) + Vector3::new(0.0, 0.5 * WIDTH / ACROSS as f64, 0.0);
            let to = from + Vector3::new(0.004 * force / 50.0, 0.0, 0.0);
            if force > 0.0 {
                scene.push(arrow(
                    &from,
                    &to,
                    Role::Force,
                    format!("{} {} mN", if upper { "A" } else { "B" }, trimmed(force, 0)),
                ));
            }
        }
        scene.push(Item::Box {
            center: [-0.001, WIDTH, 0.0],
            half_extents: [0.001, WIDTH + 0.001, 0.002],
            axes: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            role: Role::Bone,
        });
        scene.push(label(&Vector3::new(-0.002, -0.003, 0.0), "held end"));
        scene.push(ruler(
            (0.0, -0.0025),
            (LENGTH, -0.0025),
            (12, 2),
            (0.0, 1e3 * LENGTH),
            "mm",
        ));

        let positions = |pulled: &Pulled, upper: bool| -> Vec<[f64; 2]> {
            pulled
                .positions
                .iter()
                .zip(if upper {
                    &pulled.along_b
                } else {
                    &pulled.along_a
                })
                .map(|(x, d)| [1e3 * x, 1e3 * d])
                .collect()
        };
        let slip_far = |pulled: &Pulled| pulled.ends.1 - pulled.ends.0;
        let largest_shear = p.shear.iter().fold(0.0_f64, |m, s| m.max(s.abs()));
        Frame {
            time: self.time,
            readouts: vec![
                readout("Far end of strip A moves", 1e3 * p.ends.1, "mm"),
                readout("Far end of strip B moves", 1e3 * p.ends.0, "mm"),
                readout("A's end ahead of B's", 1e3 * slip_far(p), "mm"),
                readout("The same, bonded", 1e3 * slip_far(&solved.bonded), "mm"),
                readout("The same, frictionless", 1e3 * slip_far(&solved.free), "mm"),
                readout(
                    "Force passed across the interface",
                    1e3 * p.passed.abs(),
                    "mN",
                ),
                readout("Largest shear on the interface", largest_shear, "Pa"),
                readout(
                    "Young's modulus of the tendon",
                    self.material.young / 1e3,
                    "kPa",
                ),
                readout("Newton iterations", p.iterations as f64, ""),
            ],
            scene,
            plots: vec![
                PlotData {
                    name: "displacement".into(),
                    series: vec![
                        series(
                            "strip A, at the interface",
                            positions(p, true),
                            SeriesKind::Model,
                        ),
                        series(
                            "strip B, at the interface",
                            positions(p, false),
                            SeriesKind::Model,
                        ),
                    ],
                    cursor: None,
                },
                PlotData {
                    name: "shear".into(),
                    series: vec![series(
                        "shear on strip B from strip A",
                        p.positions
                            .iter()
                            .zip(&p.shear)
                            .map(|(x, s)| [1e3 * x, -s])
                            .collect(),
                        SeriesKind::Model,
                    )],
                    cursor: None,
                },
            ],
            notice: String::new(),
        }
    }
}

impl Lab for SlidingStripsLab {
    fn describe(&self) -> Description {
        Description {
            name: "sliding-subtendons".into(),
            title: "Two strips of tendon, joined or sliding".into(),
            summary: "Two strips of tendon, each 60 mm long and 3 mm wide, lie side by side \
                      in a frictionless sheath that keeps them straight. Both are held at the \
                      left and pulled at the right by forces you choose. Between them the \
                      interface is bonded, free to slide, or sliding against a shear that \
                      cannot exceed a limit. The lines were drawn straight across both strips \
                      before they were pulled. The model is linear and two-dimensional, with \
                      the simulator's soft tendon law; fibres along the strips, large strains \
                      and the time the interface takes to give are left out."
                .into(),
            controls: self.panel.controls(),
            plots: vec![
                plot(
                    "displacement",
                    "Displacement along the strips, at the interface",
                    "position along the strips (mm)",
                    "displacement (mm)",
                ),
                plot(
                    "shear",
                    "Shear on the interface",
                    "position along the strips (mm)",
                    "shear (Pa)",
                ),
            ],
            sources: vec![
                source(
                    "handsfield2017",
                    "Sliding between subtendons makes the displacement of a tendon nonuniform; \
                     frictionless and tied runs bound an interface that has not been measured.",
                ),
                source(
                    "blemker2005",
                    "The shear and bulk moduli the simulator uses for tendon and aponeurosis.",
                ),
                source(
                    "iatridis2003",
                    "The shear stiffness of loose connective tissue behind the default \
                     stiffness of the interface.",
                ),
                source(
                    "diong2019",
                    "The small force passed between healthy human muscles, which bounds the \
                     default limit of the shear.",
                ),
            ],
            camera: Camera {
                target: [0.03, 0.003, 0.0],
                extent: [0.075, 0.03],
                azimuth: 0.0,
                elevation: 0.0,
            },
            frame_seconds: 1.0 / 60.0,
        }
    }

    fn set(&mut self, control: &str, value: f64) -> Result<(), LabError> {
        self.panel.set(control, value)?;
        self.solve();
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
        match &self.result {
            Ok(solved) => self.build(solved),
            Err(error) => stopped(self.time, error),
        }
    }
}
