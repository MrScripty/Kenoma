//! A soft block pressed onto a rigid table, kept off it by a penalty, by a
//! penalty with augmented-Lagrangian updates, or by the barrier of
//! incremental potential contact.

use biomech::interfaces::barrier::{Enforcement, Pressed, Table};
use biomech::interfaces::plane::{Elastic, Grid, PlaneState};
use nalgebra::Vector3;

use super::super::joints::kit::{
    arrow, label, model_error, panel, plot, readout, ruler, series, source, stopped, trimmed,
};
use crate::labs::Panel;
use crate::view::{Camera, Description, Frame, Item, PlotData, Role, SeriesKind};
use crate::{Lab, LabError};

/// Width, height and depth of the block, in metres.
const WIDTH: f64 = 0.04;
const HEIGHT: f64 = 0.02;
const DEPTH: f64 = 0.04;
/// Quadrilaterals across and up.
const COLUMNS: usize = 20;
const ROWS: usize = 10;
/// A soft, compressible block: Young's modulus near that of relaxed muscle
/// in this book, but with Poisson's ratio 0.3.
const YOUNG: f64 = 1.5e4;
const POISSON: f64 = 0.3;
/// Overlap accepted by an augmented-Lagrangian run, in metres, and its
/// most updates.
const TOLERANCE: f64 = 1e-6;
const UPDATES: usize = 20;
/// Stiffnesses of the sweep, in kPa/mm.
const SWEEP: [f64; 7] = [1.0, 3.0, 10.0, 30.0, 100.0, 300.0, 1000.0];

const METHODS: [&str; 3] = [
    "penalty",
    "penalty with augmented-Lagrangian updates",
    "barrier (IPC)",
];

struct Solved {
    pressed: Pressed,
    /// For each stiffness of the sweep: penalty, augmented, barrier.
    sweep: Vec<(f64, Pressed, Pressed, Pressed)>,
}

pub(crate) struct BarrierTableLab {
    panel: Panel,
    /// Seconds run; the model itself does not change with time.
    time: f64,
    result: Result<Solved, LabError>,
    /// The controls the sweep was last computed for: press, gap, plate,
    /// reach. The sweep does not depend on the method or the stiffness.
    swept: Option<[f64; 4]>,
}

impl BarrierTableLab {
    pub(crate) fn new() -> Self {
        let panel = Panel::new()
            .choice("method", "How the block is kept off the table", &METHODS, 0)
            .range(
                "press",
                "How far the plate moves down",
                "mm",
                (0.0, 2.0, 0.05),
                1.0,
                true,
            )
            .range(
                "gap",
                "Gap under the block at the start",
                "mm",
                (0.0, 1.0, 0.05),
                0.0,
                true,
            )
            .choice(
                "plate",
                "The plate covers",
                &["the whole top", "the middle third of the top"],
                0,
            )
            .range(
                "stiffness",
                "Stiffness k of the penalty, or κ of the barrier",
                "kPa/mm",
                (1.0, 1000.0, 1.0),
                20.0,
                true,
            )
            .range(
                "reach",
                "Reach d̂ of the barrier",
                "mm",
                (0.05, 1.0, 0.05),
                0.5,
                true,
            );
        let mut lab = Self {
            panel,
            time: 0.0,
            result: Err(LabError::Model("not yet solved".into())),
            swept: None,
        };
        lab.solve();
        lab
    }

    fn table(&self) -> Result<Table, LabError> {
        let grid = Grid::new([-0.5 * WIDTH, 0.0], [WIDTH, HEIGHT], COLUMNS, ROWS, 0)
            .map_err(model_error)?;
        let plate = if self.panel.get("plate") as usize == 1 {
            (-WIDTH / 6.0, WIDTH / 6.0)
        } else {
            (-0.5 * WIDTH, 0.5 * WIDTH)
        };
        Ok(Table {
            grid,
            material: Elastic {
                young: YOUNG,
                poisson: POISSON,
                thickness: DEPTH,
                state: PlaneState::Strain,
            },
            start_gap: self.panel.get("gap") / 1e3,
            press: self.panel.get("press") / 1e3,
            plate,
        })
    }

    fn enforcement(method: usize, stiffness: f64, reach: f64) -> Enforcement {
        match method {
            1 => Enforcement::Augmented {
                stiffness,
                tolerance: TOLERANCE,
                updates: UPDATES,
            },
            2 => Enforcement::Barrier { stiffness, reach },
            _ => Enforcement::Penalty { stiffness },
        }
    }

    fn solve(&mut self) {
        let method = self.panel.get("method") as usize;
        let stiffness = self.panel.get("stiffness") * 1e6;
        let reach = self.panel.get("reach") / 1e3;
        let key = ["press", "gap", "plate", "reach"].map(|c| self.panel.get(c));
        let previous =
            match std::mem::replace(&mut self.result, Err(LabError::Model(String::new()))) {
                Ok(solved) if self.swept == Some(key) => Some(solved.sweep),
                _ => None,
            };
        self.result = self.table().and_then(|table| {
            let press = |m: usize, k: f64| {
                table
                    .press(Self::enforcement(m, k, reach))
                    .map_err(model_error)
            };
            let pressed = press(method, stiffness)?;
            let sweep = match previous {
                Some(sweep) => sweep,
                None => {
                    let mut sweep = Vec::new();
                    for s in SWEEP {
                        let k = s * 1e6;
                        sweep.push((s, press(0, k)?, press(1, k)?, press(2, k)?));
                    }
                    sweep
                }
            };
            Ok(Solved { pressed, sweep })
        });
        self.swept = self.result.is_ok().then_some(key);
    }

    fn build(&self, solved: &Solved) -> Result<Frame, LabError> {
        let table = self.table()?;
        let grid = &table.grid;
        let p = &solved.pressed;
        let u = &p.displacements;
        let gap = table.start_gap;
        let at = |i: usize, j: usize| {
            let [x, y] = grid.position(i, j);
            let n = grid.node(i, j);
            Vector3::new(x + u[2 * n], gap + y + u[2 * n + 1], 0.0)
        };
        let mut vertices = Vec::new();
        let mut triangles = Vec::new();
        for i in 0..=COLUMNS {
            for j in 0..=ROWS {
                let v = at(i, j);
                vertices.push([v.x, v.y, 0.0]);
            }
        }
        let index = |i: usize, j: usize| (i * (ROWS + 1) + j) as u32;
        for i in 0..COLUMNS {
            for j in 0..ROWS {
                triangles.push([index(i, j), index(i + 1, j), index(i + 1, j + 1)]);
                triangles.push([index(i, j), index(i + 1, j + 1), index(i, j + 1)]);
            }
        }
        let mut scene = vec![
            Item::Mesh {
                vertices,
                triangles,
                role: Role::Muscle,
            },
            panel((-0.03, -0.004), (0.03, 0.0), -0.001, Role::Bone),
        ];
        let (from, to) = table.plate;
        let top = gap + HEIGHT - table.press;
        scene.push(panel((from, top), (to, top + 0.0015), 0.001, Role::Load));
        let largest = p.pressures.iter().fold(0.0_f64, |m, q| m.max(*q)).max(1e-9);
        for (k, (x, q)) in p.positions.iter().zip(&p.pressures).enumerate() {
            if *q > 0.0 && k % 2 == 0 {
                // The underside node is at the height of its gap.
                let foot = Vector3::new(*x, p.gaps[k], 0.001);
                scene.push(arrow(
                    &(foot - Vector3::new(0.0, 0.003 * q / largest, 0.0)),
                    &foot,
                    Role::Force,
                    String::new(),
                ));
            }
        }
        let method = self.panel.get("method") as usize;
        let note = if method == 2 {
            format!(
                "smallest gap {} mm (reach {} mm)",
                trimmed(1e3 * p.smallest_gap(), 3),
                trimmed(self.panel.get("reach"), 2)
            )
        } else {
            format!("deepest overlap {} mm", trimmed(1e3 * p.deepest(), 4))
        };
        scene.push(label(&Vector3::new(-0.02, -0.007, 0.0), note));
        scene.push(label(
            &Vector3::new(from, top + 0.003, 0.0),
            format!("plate presses {} N", trimmed(p.plate_force, 3)),
        ));
        scene.push(ruler(
            (-0.02, -0.0045),
            (0.02, -0.0045),
            (8, 2),
            (-20.0, 20.0),
            "mm",
        ));

        let log = |s: f64| s.log10();
        let mut overlap = Vec::new();
        let mut barrier_gap = Vec::new();
        let mut solves = Vec::new();
        let mut iterations = (Vec::new(), Vec::new(), Vec::new());
        for (s, pen, aug, bar) in &solved.sweep {
            overlap.push([log(*s), 1e3 * pen.deepest()]);
            barrier_gap.push([log(*s), 1e3 * bar.smallest_gap()]);
            solves.push([log(*s), aug.solves as f64]);
            iterations.0.push([log(*s), pen.iterations as f64]);
            iterations.1.push([log(*s), aug.iterations as f64]);
            iterations.2.push([log(*s), bar.iterations as f64]);
        }
        let stiffness = log(self.panel.get("stiffness"));
        let under: Vec<[f64; 2]> = p
            .positions
            .iter()
            .zip(&p.pressures)
            .map(|(x, q)| [1e3 * x, q / 1e3])
            .collect();
        let gaps: Vec<[f64; 2]> = p
            .positions
            .iter()
            .zip(&p.gaps)
            .map(|(x, g)| [1e3 * x, 1e3 * g])
            .collect();
        Ok(Frame {
            time: self.time,
            readouts: vec![
                readout("Force of the plate", p.plate_force, "N"),
                readout("Force carried by the table", p.table_force, "N"),
                readout("Deepest overlap", 1e3 * p.deepest(), "mm"),
                readout(
                    "Smallest gap (negative: overlap)",
                    1e3 * p.smallest_gap(),
                    "mm",
                ),
                readout("Newton iterations", p.iterations as f64, ""),
                readout("Balances solved", p.solves as f64, ""),
                readout("Steps cut short at the table", p.cut_steps as f64, ""),
            ],
            scene,
            plots: vec![
                PlotData {
                    name: "underside".into(),
                    series: vec![
                        series("contact pressure (kPa)", under, SeriesKind::Model),
                        series("gap (mm)", gaps, SeriesKind::Model),
                    ],
                    cursor: None,
                },
                PlotData {
                    name: "sweep".into(),
                    series: vec![
                        series("penalty: deepest overlap (mm)", overlap, SeriesKind::Model),
                        series("barrier: smallest gap (mm)", barrier_gap, SeriesKind::Model),
                    ],
                    cursor: Some([
                        stiffness,
                        1e3 * if method == 2 {
                            p.smallest_gap()
                        } else {
                            p.deepest()
                        },
                    ]),
                },
                PlotData {
                    name: "cost".into(),
                    series: vec![
                        series(
                            "penalty: Newton iterations",
                            iterations.0,
                            SeriesKind::Model,
                        ),
                        series(
                            "augmented: Newton iterations",
                            iterations.1,
                            SeriesKind::Model,
                        ),
                        series("augmented: balances solved", solves, SeriesKind::Model),
                        series(
                            "barrier: Newton iterations",
                            iterations.2,
                            SeriesKind::Model,
                        ),
                    ],
                    cursor: None,
                },
            ],
            notice: String::new(),
        })
    }
}

impl Lab for BarrierTableLab {
    fn describe(&self) -> Description {
        Description {
            name: "penalty-augmented-barrier".into(),
            title: "Penalty, augmented Lagrangian or barrier".into(),
            summary: "A soft block 40 mm wide and 20 mm tall, a slice of a block 40 mm deep, \
                      stands on a rigid table and is pressed by a rigid plate; table and plate \
                      are frictionless. Its underside is kept off the table by a penalty, by a \
                      penalty whose pressures are updated between solves, or by a barrier \
                      whose steps never cross the table. The block is linear and \
                      two-dimensional; friction, time and the block's own weight are left \
                      out."
                .into(),
            controls: self.panel.controls(),
            plots: vec![
                plot(
                    "underside",
                    "Along the underside",
                    "position (mm)",
                    "pressure (kPa) and gap (mm)",
                ),
                plot(
                    "sweep",
                    "Overlap or gap against stiffness",
                    "log₁₀ of the stiffness in kPa/mm",
                    "mm",
                ),
                plot(
                    "cost",
                    "Work against stiffness",
                    "log₁₀ of the stiffness in kPa/mm",
                    "count",
                ),
            ],
            sources: vec![
                source(
                    "li2020-ipc",
                    "The barrier −(d − d̂)² ln(d/d̂), zero beyond d̂, and a line search that \
                     never steps past the time of impact.",
                ),
                source(
                    "simo-laursen-1992",
                    "Augmented-Lagrangian updates of the contact pressure between solves.",
                ),
                source(
                    "bower-solids",
                    "The four-node quadrilateral and the plane-strain law of the block.",
                ),
            ],
            camera: Camera {
                target: [0.0, 0.009, 0.0],
                extent: [0.06, 0.036],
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
            Ok(solved) => self
                .build(solved)
                .unwrap_or_else(|e| stopped(self.time, &e)),
            Err(error) => stopped(self.time, error),
        }
    }
}
