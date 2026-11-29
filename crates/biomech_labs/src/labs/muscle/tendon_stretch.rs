//! A tendon pulled slowly: force, stiffness and stored energy against strain.

use biomech::muscle::curves::{tendon_force, tendon_length};
use biomech::muscle::derived::tendon_energy;

use super::support::{
    arrow, bar, biceps, label, line, measured_series, model_series, plot_spec, readout, ruler,
    sample, source,
};
use crate::labs::Panel;
use crate::view::{Camera, Description, Frame, Item, PlotData, Role};
use crate::{Lab, LabError};

/// Cross-section of the distal biceps tendon in young men, in square
/// millimetres (Smart, O'Connor & Jakobi 2021).
const CROSS_SECTION_MM2: f64 = 23.0;
/// The pull stops at this strain, in percent, or earlier at [`LAST_FORCE`].
const LAST_STRAIN: f64 = 9.0;
/// The pull also stops once the tendon carries this multiple of the maximum isometric force.
const LAST_FORCE: f64 = 4.0;
/// Stretch rate while playing, in percent strain per second.
const RATE: f64 = 0.5;
/// Model forces above this multiple of the maximum isometric force are left off the plot.
const FORCE_PLOT_LIMIT: f64 = 2.5;
/// Scene metres per metre of stretch in the magnified strip.
const MAGNIFICATION: f64 = 10.0;
/// Strain, in percent, of finger flexor tendons loaded to their muscle's
/// predicted maximum force (Ward et al. 2006, Table 1; eight tendons).
const FINGER_FLEXORS: [f64; 8] = [1.16, 1.00, 1.21, 1.53, 0.83, 1.42, 1.21, 0.98];
/// Tibialis anterior tendon at the greatest stimulated force (Maganaris & Paul 1999).
const TIBIALIS_ANTERIOR: [f64; 1] = [2.5];
/// Calf aponeurosis and tendon at greatest voluntary force, two sites (Magnusson et al. 2001).
const CALF: [f64; 2] = [4.4, 5.6];

pub(crate) struct TendonStretchLab {
    panel: Panel,
    time: f64,
}

impl TendonStretchLab {
    pub(crate) fn new() -> Self {
        let panel = Panel::new()
            .range(
                "start",
                "Tendon strain at the start",
                "%",
                (0.0, 8.0, 0.1),
                4.9,
                true,
            )
            .range(
                "reference",
                "Strain at the muscle's greatest force",
                "%",
                (1.0, 8.0, 0.1),
                4.9,
                true,
            );
        Self { panel, time: 0.0 }
    }

    /// Strain at which the pull ends, in percent.
    fn last_strain(&self) -> f64 {
        let reference = 1e-2 * self.panel.get("reference");
        (1e2 * (tendon_length(LAST_FORCE, reference) - 1.0)).min(LAST_STRAIN)
    }

    /// Current strain, in percent.
    fn strain(&self) -> f64 {
        (self.panel.get("start") + RATE * self.time).min(self.last_strain())
    }
}

impl Lab for TendonStretchLab {
    fn describe(&self) -> Description {
        Description {
            name: "tendon-stretch".into(),
            title: "Pulling on a tendon".into(),
            summary: "The tendon of the long head of the biceps, 229 mm long when slack, pulled \
                      slowly beyond its slack length. The model tendon is a perfect spring: it \
                      gives back all the energy put into it, does not creep, and never breaks. \
                      Real tendon loses a little energy on each cycle and fails if stretched too far."
                .into(),
            controls: self.panel.controls(),
            plots: vec![
                plot_spec(
                    "force-strain",
                    "Force against strain",
                    "strain (%)",
                    "force ÷ greatest muscle force",
                ),
                plot_spec("energy", "Energy stored in the tendon", "strain (%)", "energy (J)"),
            ],
            sources: vec![
                source(
                    "degroote2016-supplement",
                    "Tendon force curve; the simulator uses the OpenSim 4.6 form, with 4.9 % strain at the greatest force by default.",
                ),
                source("murray2000", "Tendon length of the long head of the biceps."),
                source(
                    "smart2021",
                    "Cross-section of the distal biceps tendon (23 mm² in young men).",
                ),
                source(
                    "ward2006",
                    "Strain of finger flexor tendons at their muscle's predicted greatest force.",
                ),
                source(
                    "maganaris1999",
                    "Strain of the tibialis anterior tendon at the greatest stimulated force, in living subjects.",
                ),
                source(
                    "magnusson2001",
                    "Strain of the calf aponeurosis and tendon at greatest voluntary force, in living subjects.",
                ),
                source(
                    "zhang2022",
                    "Strain at which donor tendons broke when pulled to failure.",
                ),
            ],
            camera: Camera {
                target: [0.145, -0.02, 0.0],
                extent: [0.36, 0.15],
                azimuth: 0.0,
                elevation: 0.0,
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
        if self.strain() < self.last_strain() {
            self.time += seconds.max(0.0);
        }
        Ok(())
    }

    fn frame(&self) -> Frame {
        let f0 = biceps::MAX_ISOMETRIC_FORCE;
        let slack = biceps::TENDON_SLACK_LENGTH;
        let reference = 1e-2 * self.panel.get("reference");
        let strain = 1e-2 * self.strain();
        let (norm_force, norm_slope) = tendon_force(1.0 + strain, reference);
        let force = f0 * norm_force;
        // Newtons per millimetre of stretch.
        let stiffness = 1e-3 * f0 * norm_slope / slack;
        let energy = f0 * slack * tendon_energy(1.0 + strain, reference);
        let stretch = slack * strain;
        let end = slack + stretch;

        let mut scene: Vec<Item> = vec![
            ruler(0.0, 0.25, -0.012, (25, 5), (0.0, 250.0), "mm"),
            Item::Box {
                center: [-0.004, 0.0, 0.0],
                half_extents: [0.004, 0.015, 0.012],
                axes: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
                role: Role::Bone,
            },
            Item::Capsule {
                from: [0.0, 0.0, 0.0],
                to: [end, 0.0, 0.0],
                radius: 0.0035,
                role: Role::Tendon,
            },
            line(vec![[slack, -0.012, 0.0], [slack, 0.016, 0.0]], Role::Guide),
            label([slack - 0.05, 0.024, 0.0], "slack length 229 mm"),
            label([0.11, 0.012, 0.0], format!("tendon {:.1} mm", 1e3 * end)),
            ruler(0.0, 0.25, -0.066, (25, 5), (0.0, 25.0), "mm"),
            bar(
                0.0,
                MAGNIFICATION * stretch,
                -0.054,
                0.0,
                [0.004, 0.004],
                Role::Tendon,
            ),
            label(
                [0.125, -0.04, 0.0],
                format!(
                    "stretch beyond slack length {:.2} mm, drawn ten times larger",
                    1e3 * stretch
                ),
            ),
        ];
        if force > 0.5 {
            scene.push(arrow(
                [end + 0.004, 0.0, 0.0],
                [end + 0.004 + (0.03 * norm_force).min(0.075), 0.0, 0.0],
                Role::Force,
                format!("pull {force:.0} N"),
            ));
        }
        let last = self.last_strain();
        let curve: Vec<[f64; 2]> = sample(0.0, last, 180, |percent| {
            tendon_force(1.0 + 1e-2 * percent, reference).0
        })
        .into_iter()
        .filter(|point| point[1] <= FORCE_PLOT_LIMIT)
        .collect();
        let at_greatest_force =
            |strains: &[f64]| -> Vec<[f64; 2]> { strains.iter().map(|s| [*s, 1.0]).collect() };
        let notice = if self.strain() >= last {
            format!(
                "The pull ends at {last:.1} % strain. Donor tendons pulled until they broke \
                 failed at 8.1 ± 2.1 % strain; the model curve has no breaking point."
            )
        } else {
            String::new()
        };
        Frame {
            time: self.time,
            readouts: vec![
                readout("Strain", 1e2 * strain, "%"),
                readout("Stretch beyond slack length", 1e3 * stretch, "mm"),
                readout("Tendon force", force, "N"),
                readout("Force ÷ muscle's greatest isometric force", norm_force, ""),
                readout("Stiffness", stiffness, "N/mm"),
                readout("Stress", force / CROSS_SECTION_MM2, "MPa"),
                readout(
                    "Tangent modulus",
                    1e-3 * stiffness * 1e3 * slack / CROSS_SECTION_MM2,
                    "GPa",
                ),
                readout("Stored energy", energy, "J"),
            ],
            scene,
            plots: vec![
                PlotData {
                    name: "force-strain".into(),
                    series: vec![
                        model_series("model", curve),
                        measured_series(
                            "finger flexor tendons, 0.8 to 1.5 %",
                            at_greatest_force(&FINGER_FLEXORS),
                            "ward2006",
                        ),
                        measured_series(
                            "tibialis anterior tendon, 2.5 %",
                            at_greatest_force(&TIBIALIS_ANTERIOR),
                            "maganaris1999",
                        ),
                        measured_series(
                            "calf aponeurosis and tendon, 4.4 % and 5.6 %",
                            at_greatest_force(&CALF),
                            "magnusson2001",
                        ),
                    ],
                    cursor: (norm_force <= FORCE_PLOT_LIMIT).then_some([1e2 * strain, norm_force]),
                },
                PlotData {
                    name: "energy".into(),
                    series: vec![model_series(
                        "model",
                        sample(0.0, last, 90, |percent| {
                            f0 * slack * tendon_energy(1.0 + 1e-2 * percent, reference)
                        }),
                    )],
                    cursor: Some([1e2 * strain, energy]),
                },
            ],
            notice,
        }
    }
}
