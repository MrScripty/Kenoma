//! A strip of fibre-reinforced tissue pulled over part of one end, as a
//! tendon is at its attachment, and the stress across it against the beam
//! theory a rod would give.

use biomech::tissue::fibre::LinearFibre;
use biomech::tissue::rod::{beam_stress, rectangle, resultants};
use biomech::tissue::solid::{equilibrium, Material};
use biomech::tissue::sparse::Held;
use biomech::tissue::stress::sample;
use nalgebra::Vector3;

use super::super::block::{model_error, plate, Block};
use super::super::{
    arrow, dashed_series, label, model_series, newton_options, plot_spec, readout, ruler_mm,
    source, upright_ruler_mm,
};
use crate::labs::Panel;
use crate::view::{Camera, Description, Frame, PlotData, Role};
use crate::{Lab, LabError};

/// Length of the strip, in metres.
const LENGTH: f64 = 0.096;
/// Width of the strip across its fibres, in metres: about the 7.5 mm long
/// axis of the distal biceps tendon's section (source `blaker2026`), rounded
/// to a whole number of bricks.
const WIDTH: f64 = 0.006;
/// Thickness of the slice, in metres. Its nodes are held against moving
/// through it, so it stands for a slice of a wide strip.
const DEPTH: f64 = 0.001;
/// Bricks along and across the strip.
const BRICKS: [usize; 3] = [48, 8, 1];
/// Shear modulus of the ground substance between the fibres, in pascals:
/// the tendon matrix of a published biceps model (source `blemker2005`,
/// Table 2).
const SHEAR_MODULUS: f64 = 5.0e4;
/// Bulk modulus ÷ shear modulus of the ground substance.
const BULK_RATIO: f64 = 100.0;
/// The ratios of stiffness along the fibres to shear stiffness offered.
const RATIOS: [f64; 4] = [4.0, 16.0, 64.0, 256.0];
/// Mean strain along the strip under the load: small, so that the answer
/// is the linear one.
const MEAN_STRAIN: f64 = 0.002;
/// A station counts as beam-like once the stress across it is within this
/// share of the mean stress of beam theory's everywhere.
const BEAM_LIKE: f64 = 0.05;

/// Modulus along the fibres for a ratio `ratio` of it to the shear
/// modulus: fibres plus the matrix's own `3 μ`.
fn fibre_modulus(ratio: f64) -> f64 {
    (ratio - 3.0) * SHEAR_MODULUS
}

/// One balanced strip.
struct Pulled {
    ratio: f64,
    block: Block,
    x: Vec<Vector3<f64>>,
    /// Pull on the attachment, in newtons.
    load: f64,
    /// Stress along the strip in each brick, `[along][across]`, in pascals.
    stress: Vec<Vec<f64>>,
    /// For each station along the strip: its distance from the loaded end
    /// (metres) and the largest difference between the stress across it and
    /// beam theory's, divided by the mean stress.
    mismatch: Vec<[f64; 2]>,
}

impl Pulled {
    /// Distance from the loaded end beyond which every station is within
    /// [`BEAM_LIKE`] of beam theory, in metres, up to the strip's middle.
    fn decay_length(&self) -> f64 {
        let half: Vec<&[f64; 2]> = self
            .mismatch
            .iter()
            .filter(|m| m[0] <= 0.5 * LENGTH)
            .collect();
        half.iter()
            .rposition(|m| m[1] > BEAM_LIKE)
            .and_then(|i| half.get(i + 1))
            .map_or(0.5 * LENGTH, |m| m[0])
    }

    /// Beam theory's stress across the station `i` bricks from the loaded
    /// end, from the resultants of the bricks' own stress there, at each
    /// brick's centre.
    fn beam_profile(&self, i: usize) -> Vec<f64> {
        let ny = BRICKS[1];
        let h = WIDTH / ny as f64;
        let (area, inertia) = rectangle(DEPTH, WIDTH);
        let samples: Vec<(f64, f64, f64)> = (0..ny)
            .map(|j| {
                let y = -0.5 * WIDTH + (j as f64 + 0.5) * h;
                (y, self.stress[i][j], DEPTH * h)
            })
            .collect();
        let (n, m) = resultants(&samples);
        samples
            .iter()
            .map(|&(y, _, _)| beam_stress(n, m, area, inertia, y))
            .collect()
    }
}

/// Pulls a strip whose stiffness along its fibres is `ratio` times its
/// shear modulus. The end at x = L is held; the end at x = 0 is pulled
/// over its half y > 0 only, the attachment, and that half is kept from
/// moving across the strip.
fn pull(ratio: f64) -> Result<Pulled, LabError> {
    let material = Material {
        shear_modulus: SHEAR_MODULUS,
        bulk_modulus: BULK_RATIO * SHEAR_MODULUS,
        fibre_law: Some(Box::new(LinearFibre {
            modulus: fibre_modulus(ratio),
        })),
    };
    let block = Block::new(
        Vector3::new(LENGTH, WIDTH, DEPTH),
        BRICKS,
        material,
        Vector3::x(),
    )?;
    let [nx, ny, nz] = BRICKS;
    let mut held: Vec<Held> = vec![[false, false, true]; block.node_count()];
    for node in block.end(true) {
        if let Some(flags) = held.get_mut(node) {
            *flags = [true; 3];
        }
    }
    let load = MEAN_STRAIN * ratio * SHEAR_MODULUS * WIDTH * DEPTH;
    let mut loads = vec![Vector3::zeros(); block.node_count()];
    // Half of the end face, j from ny/2 to ny, each node by its share of
    // the area.
    let half = ny / 2;
    let share = load / (4 * (ny - half) * nz) as f64;
    for k in 0..nz {
        for j in half..ny {
            for (dj, dk) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                let node = block.node(0, j + dj, k + dk);
                if let Some(l) = loads.get_mut(node) {
                    l.x -= share;
                }
                if let Some(flags) = held.get_mut(node) {
                    flags[1] = true;
                }
            }
        }
    }
    let mut x = block.solid.reference().to_vec();
    let report = equilibrium(
        &block.solid,
        &mut x,
        &held,
        &loads,
        &[0.0],
        &newton_options(1e-5 * load, 30),
    )
    .map_err(model_error)?;
    if !report.converged {
        return Err(LabError::Model(format!(
            "the search for the balanced shape stopped after {} steps with {:.2e} N unbalanced",
            report.iterations, report.residual
        )));
    }
    let sampled =
        sample(&block.solid, &x, &[0.0], None).map_err(|e| LabError::Model(e.to_string()))?;
    let stress: Vec<Vec<f64>> = (0..nx)
        .map(|i| {
            (0..ny)
                .map(|j| {
                    sampled.elements.get(i + nx * j).map_or(0.0, |e| {
                        e.points.iter().map(|p| p.cauchy[(0, 0)]).sum::<f64>() / 8.0
                    })
                })
                .collect()
        })
        .collect();
    let mean = load / (WIDTH * DEPTH);
    let mut pulled = Pulled {
        ratio,
        block,
        x,
        load,
        stress,
        mismatch: Vec::new(),
    };
    pulled.mismatch = (0..nx)
        .map(|i| {
            let beam = pulled.beam_profile(i);
            let worst = beam
                .iter()
                .zip(&pulled.stress[i])
                .map(|(b, s)| (b - s).abs())
                .fold(0.0, f64::max);
            [(i as f64 + 0.5) * LENGTH / nx as f64, worst / mean]
        })
        .collect();
    Ok(pulled)
}

pub(crate) struct SaintVenantLab {
    panel: Panel,
    time: f64,
    shown: Pulled,
    /// The distance to beam-like stress against √(E/G), one point a ratio.
    decay: Vec<[f64; 2]>,
}

impl SaintVenantLab {
    pub(crate) fn new() -> Result<Self, LabError> {
        let panel = Panel::new()
            .choice(
                "ratio",
                "Stiffness along the fibres ÷ shear stiffness, E/G",
                &["4", "16", "64", "256"],
                2,
            )
            .range(
                "station",
                "Section shown, distance from the attachment",
                "mm",
                (1.0, 47.0, 2.0),
                5.0,
                false,
            );
        let mut decay = Vec::with_capacity(RATIOS.len());
        let mut shown = None;
        for (index, ratio) in RATIOS.into_iter().enumerate() {
            let pulled = pull(ratio)?;
            decay.push([ratio.sqrt(), 1000.0 * pulled.decay_length()]);
            if index == 2 {
                shown = Some(pulled);
            }
        }
        let shown = shown.ok_or_else(|| LabError::Model("no strip was pulled".into()))?;
        Ok(Self {
            panel,
            time: 0.0,
            shown,
            decay,
        })
    }

    fn station(&self) -> usize {
        let spacing = LENGTH / BRICKS[0] as f64;
        let at = 1e-3 * self.panel.get("station");
        ((at / spacing).floor() as usize).min(BRICKS[0] - 1)
    }
}

impl Lab for SaintVenantLab {
    fn describe(&self) -> Description {
        Description {
            name: "saint-venant-tendon".into(),
            title: "Where a rod's stress becomes right".into(),
            summary: "A slice of fibre-reinforced tissue 96 mm long and 6 mm wide, its fibres \
                      along it, held at its right end and pulled at its left end over the upper \
                      half only, as a tendon is pulled by its attachment to bone. The pull \
                      stretches it by 0.2 % on average. The plot compares the stress across one section with \
                      beam theory's straight line, worked out from the same section's force and \
                      moment as a rod would. Left out: the tendon's real shape and twist, \
                      the soft start of its fibres, and any sliding between fascicles."
                .into(),
            controls: self.panel.controls(),
            plots: vec![
                plot_spec(
                    "section",
                    "Stress across the section shown",
                    "height across the strip, mm",
                    "stress along the fibres, kPa",
                ),
                plot_spec(
                    "decay",
                    "Distance to beam-like stress",
                    "√(E/G)",
                    "distance from the attachment, mm",
                ),
            ],
            sources: vec![
                source(
                    "blemker2005",
                    "Shear modulus of the tendon matrix, 50 kPa (Table 2).",
                ),
                source(
                    "blaker2026",
                    "Size of the distal biceps tendon's section by ultrasound.",
                ),
                source(
                    "horgan1982",
                    "End effects in a fibre-reinforced strip reach a distance of order \
                     b √(E/G) (abstract).",
                ),
            ],
            camera: Camera {
                target: [0.048, 0.0, 0.0],
                extent: [0.11, 0.04],
                azimuth: 0.0,
                elevation: 0.0,
            },
            frame_seconds: 1.0 / 60.0,
        }
    }

    fn set(&mut self, control: &str, value: f64) -> Result<(), LabError> {
        if self.panel.set(control, value)? {
            let index = (self.panel.get("ratio") as usize).min(RATIOS.len() - 1);
            self.shown = pull(RATIOS[index])?;
            self.time = 0.0;
        }
        Ok(())
    }

    fn reset(&mut self) {
        self.time = 0.0;
    }

    fn advance(&mut self, seconds: f64) -> Result<(), LabError> {
        // A balanced shape: time only runs.
        self.time += seconds.max(0.0);
        Ok(())
    }

    fn frame(&self) -> Frame {
        let shown = &self.shown;
        let [nx, ny, _] = BRICKS;
        let mean = shown.load / (WIDTH * DEPTH);
        let i = self.station();
        let spacing = LENGTH / nx as f64;
        let h = WIDTH / ny as f64;
        let mut scene = vec![
            plate(LENGTH, 1.0, 0.003, [0.006, 0.002], Role::Bone),
            shown.block.mesh(&shown.x, Role::Tendon),
        ];
        scene.extend(shown.block.brick_lines(&shown.x, Role::Guide));
        let station_x = (i as f64 + 0.5) * spacing;
        scene.extend([
            super::super::line(
                vec![
                    [station_x, -0.5 * WIDTH - 0.001, 0.5 * DEPTH],
                    [station_x, 0.5 * WIDTH + 0.005, 0.5 * DEPTH],
                ],
                Role::Accent,
            ),
            // Kept clear of the pull's label at the left end.
            label(
                [station_x.max(0.04), 0.5 * WIDTH + 0.008, 0.0],
                format!("section {:.0} mm from the attachment", 1000.0 * station_x),
            ),
            arrow(
                [0.0, 0.25 * WIDTH, 0.0],
                [-0.010, 0.25 * WIDTH, 0.0],
                Role::Load,
                String::new(),
            ),
            label([-0.012, -0.007, 0.0], format!("pull {:.3} N", shown.load)),
            label([LENGTH + 0.002, 0.008, 0.0], "held"),
            ruler_mm(0.0, LENGTH, -0.012, 0.5 * DEPTH, 0.004, 3),
            upright_ruler_mm(
                LENGTH + 0.010,
                -0.5 * WIDTH,
                0.5 * WIDTH,
                0.5 * DEPTH,
                0.001,
                3,
            ),
        ]);
        let heights: Vec<f64> = (0..ny)
            .map(|j| 1000.0 * (-0.5 * WIDTH + (j as f64 + 0.5) * h))
            .collect();
        let bricks: Vec<[f64; 2]> = heights
            .iter()
            .zip(&shown.stress[i])
            .map(|(y, s)| [*y, 1e-3 * s])
            .collect();
        let beam: Vec<[f64; 2]> = heights
            .iter()
            .zip(shown.beam_profile(i))
            .map(|(y, s)| [*y, 1e-3 * s])
            .collect();
        let mismatch = shown.mismatch.get(i).map_or(0.0, |m| m[1]);
        let readouts = vec![
            readout("E/G", shown.ratio, ""),
            readout("Pull on the attachment", shown.load, "N"),
            readout("Mean stress, pull ÷ area", 1e-3 * mean, "kPa"),
            readout(
                "Section shown, from the attachment",
                1000.0 * station_x,
                "mm",
            ),
            readout(
                "Largest difference from beam theory there ÷ mean stress",
                100.0 * mismatch,
                "%",
            ),
            readout(
                "Distance to within 5 % of beam theory",
                1000.0 * shown.decay_length(),
                "mm",
            ),
            readout("Width × √(E/G)", 1000.0 * WIDTH * shown.ratio.sqrt(), "mm"),
        ];
        let width_line: Vec<[f64; 2]> = self
            .decay
            .iter()
            .map(|p| [p[0], 1000.0 * WIDTH * p[0] / std::f64::consts::PI])
            .collect();
        Frame {
            time: self.time,
            readouts,
            scene,
            plots: vec![
                PlotData {
                    name: "section".into(),
                    series: vec![
                        model_series("bricks", bricks),
                        dashed_series("beam theory from the same force and moment", beam),
                    ],
                    cursor: None,
                },
                PlotData {
                    name: "decay".into(),
                    series: vec![
                        model_series("bricks, to within 5 %", self.decay.clone()),
                        dashed_series("width × √(E/G) ÷ π", width_line),
                    ],
                    cursor: Some([shown.ratio.sqrt(), 1000.0 * shown.decay_length()]),
                },
            ],
            notice: String::new(),
        }
    }
}
