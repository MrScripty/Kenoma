//! How big the elbow's muscles are in the two arms of the model: the tissue
//! arm, whose nine elbow bodies are scaled to the measured shares of the elbow
//! set since the cleanup pass of 2026-11-19 (the atlas's sizes are variant
//! `sizes-atlas`), and the line model, whose elbow muscles take the same
//! shares. A muscle's
//! strength is its volume over its fibre length times one specific tension,
//! so a share of the volume is a share of the strength.

use biomech_arm::tissue_arm::line_peak_force;
use biomech_arm::tissue_definition::TissueDefinition;
use biomech_arm::Arm;
use nalgebra::Vector3;

use super::support::{
    atlas_arm, cite, exact_series, label, measured_series, model_series, plot_spec, readout, source,
};
use crate::labs::Panel;
use crate::view::{Camera, Description, Frame, Item, MeshAsset, PlotData, Role};
use crate::{Lab, LabError};

/// The elbow set, in the rows of [`MEASURED_FRACTIONS`], and the heads of
/// the model that make up each row.
pub(crate) const ROWS: [(&str, &[&str]); 5] = [
    ("biceps", &["biceps_long", "biceps_short"]),
    ("brachialis", &["brachialis"]),
    ("brachioradialis", &["brachioradialis"]),
    (
        "pronator teres",
        &["pronator_teres", "pronator_teres_ulnar"],
    ),
    (
        "triceps",
        &["triceps_long", "triceps_lateral", "triceps_medial"],
    ),
];

/// Each row's volume as a percentage of the whole arm's muscle volume, mean
/// and standard deviation over ten young adults (MRI; `holzbaur2007vol`,
/// Table 2, p. 746; `reference/measurements/b_holzbaur2007vol_table2_muscle_volumes_pcsa.csv`),
/// in the order of [`ROWS`].
pub(crate) const MEASURED_FRACTIONS: [(f64, f64); 5] =
    [(5.6, 0.5), (5.7, 0.7), (2.5, 0.5), (1.5, 0.2), (14.5, 0.7)];

const HOME: Camera = Camera {
    target: [0.07, 1.06, 0.21],
    extent: [0.42, 0.62],
    azimuth: 90.0,
    elevation: 5.0,
};

/// One row of the elbow set in the two arms.
#[derive(Clone, Debug)]
pub(crate) struct Row {
    pub(crate) name: &'static str,
    /// The volume the row's strength stands for, m³: peak force times
    /// optimal fibre length over the specific tension.
    pub(crate) tissue_volume: f64,
    pub(crate) line_volume: f64,
    /// Greatest isometric force of the row's heads together, N.
    pub(crate) tissue_force: f64,
    pub(crate) line_force: f64,
    /// Shares of the set, per cent.
    pub(crate) tissue_share: f64,
    pub(crate) line_share: f64,
    pub(crate) measured_share: f64,
    pub(crate) measured_sd: f64,
}

/// The five rows in both arms. A head with a tissue body has the body's
/// strength in the tissue arm (`line_peak_force`, from its body's volume);
/// a head without one (the ulnar head of pronator teres) pulls there as a
/// line, at the line model's strength.
pub(crate) fn rows(arm: &Arm, tissue: &TissueDefinition) -> Result<Vec<Row>, LabError> {
    let sigma = tissue.constants.specific_tension.value;
    let measured_total: f64 = MEASURED_FRACTIONS.iter().map(|(mean, _)| mean).sum();
    let mut rows = Vec::new();
    for ((name, heads), (mean, sd)) in ROWS.iter().zip(MEASURED_FRACTIONS) {
        let mut row = Row {
            name,
            tissue_volume: 0.0,
            line_volume: 0.0,
            tissue_force: 0.0,
            line_force: 0.0,
            tissue_share: 0.0,
            line_share: 0.0,
            measured_share: 100.0 * mean / measured_total,
            measured_sd: 100.0 * sd / measured_total,
        };
        for head in heads.iter() {
            let index = arm
                .muscle(head)
                .ok_or_else(|| LabError::Model(format!("the arm has no muscle `{head}`")))?;
            let parameters = &arm.model.muscles()[index].parameters;
            let (force, fibre) = (
                parameters.max_isometric_force,
                parameters.optimal_fiber_length,
            );
            let body_force = tissue
                .muscle(head)
                .map_or(force, |body| line_peak_force(tissue, body, fibre));
            row.line_force += force;
            row.line_volume += force * fibre / sigma;
            row.tissue_force += body_force;
            row.tissue_volume += body_force * fibre / sigma;
        }
        rows.push(row);
    }
    let tissue_total: f64 = rows.iter().map(|row| row.tissue_volume).sum();
    let line_total: f64 = rows.iter().map(|row| row.line_volume).sum();
    for row in &mut rows {
        row.tissue_share = 100.0 * row.tissue_volume / tissue_total;
        row.line_share = 100.0 * row.line_volume / line_total;
    }
    Ok(rows)
}

pub(crate) struct ElbowSetSizesLab {
    rows: Vec<Row>,
    /// Asset name, role when not chosen, and the row it belongs to.
    drawn: Vec<(String, Role, Option<usize>)>,
    assets: Vec<MeshAsset>,
    /// The centre of each row's bodies, for its label.
    centres: Vec<Vector3<f64>>,
    panel: Panel,
    time: f64,
}

impl ElbowSetSizesLab {
    pub(crate) fn new() -> Result<Self, LabError> {
        let arm = atlas_arm()?;
        let tissue =
            TissueDefinition::atlas().map_err(|error| LabError::Model(error.to_string()))?;
        let rows = rows(&arm, &tissue)?;
        let mut assets = Vec::new();
        let mut drawn = Vec::new();
        for bone in &tissue.bones {
            assets.push(MeshAsset {
                name: bone.name.clone(),
                vertices: bone.surface.vertices.clone(),
                triangles: bone.surface.triangles.clone(),
            });
            drawn.push((bone.name.clone(), Role::Bone, None));
        }
        let mut sums = vec![(Vector3::zeros(), 0_usize); ROWS.len()];
        for body in &tissue.muscles {
            let row = ROWS
                .iter()
                .position(|(_, heads)| heads.contains(&body.name.as_str()));
            if let Some((sum, count)) = row.and_then(|row| sums.get_mut(row)) {
                for v in &body.surface.vertices {
                    *sum += Vector3::new(v[0], v[1], v[2]);
                }
                *count += body.surface.vertices.len();
            }
            assets.push(MeshAsset {
                name: body.name.clone(),
                vertices: body.surface.vertices.clone(),
                triangles: body.surface.triangles.clone(),
            });
            drawn.push((body.name.clone(), Role::Muscle, row));
        }
        let centres = sums
            .into_iter()
            .map(|(sum, count)| sum / count.max(1) as f64)
            .collect();
        let options: Vec<&str> = ROWS.iter().map(|(name, _)| *name).collect();
        let panel = Panel::new().choice("row", "Muscle", &options, 0);
        Ok(Self {
            rows,
            drawn,
            assets,
            centres,
            panel,
            time: 0.0,
        })
    }

    fn chosen(&self) -> usize {
        (self.panel.get("row").round().max(0.0) as usize).min(ROWS.len() - 1)
    }
}

impl Lab for ElbowSetSizesLab {
    fn describe(&self) -> Description {
        let mut sources = vec![source(
            "holzbaur2007vol",
            "Each elbow muscle's share of the arm's muscle volume in ten young adults (MRI), \
             which the line model takes and the plot shows.",
        )];
        cite(
            &mut sources,
            "bodyparts3d-2009",
            "Shapes of the bones and muscles.",
        );
        cite(
            &mut sources,
            "saul2015",
            "The specific tension that turns volume over fibre length into strength.",
        );
        Description {
            name: "elbow-set-sizes".into(),
            title: "The elbow's muscles in the two arms".into(),
            summary: "The tissue arm's bodies and the line model both give the elbow's \
                      muscles their measured shares of the set: the bodies are the atlas's \
                      shapes scaled across their length to the measured volumes. The plot sets \
                      each muscle's share in both against the measured share. The bodies are \
                      drawn in the atlas's pose; nothing moves."
                .into(),
            controls: self.panel.controls(),
            plots: vec![plot_spec(
                "shares",
                "Share of the elbow set",
                "measured share (%)",
                "share in the model (%)",
            )],
            sources,
            camera: HOME,
            frame_seconds: 1.0 / 30.0,
        }
    }

    fn assets(&self) -> Vec<MeshAsset> {
        self.assets.clone()
    }

    fn set(&mut self, control: &str, value: f64) -> Result<(), LabError> {
        self.panel.set(control, value)?;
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
        let chosen = self.chosen();
        let mut scene: Vec<Item> = self
            .drawn
            .iter()
            .map(|(name, role, row)| Item::Asset {
                name: name.clone(),
                origin: [0.0; 3],
                axes: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
                scale: 1.0,
                role: if *row == Some(chosen) {
                    Role::Accent
                } else {
                    *role
                },
            })
            .collect();
        let mut readouts = Vec::new();
        if let (Some(row), Some(centre)) = (self.rows.get(chosen), self.centres.get(chosen)) {
            scene.push(label(
                &(centre + Vector3::new(0.0, 0.0, 0.03)),
                format!(
                    "{}: {:.0} cm³, {:.1} % of the set (measured {:.1} %)",
                    row.name,
                    1e6 * row.tissue_volume,
                    row.tissue_share,
                    row.measured_share
                ),
            ));
            readouts = vec![
                readout(
                    "Tissue arm: volume its strength stands for",
                    1e6 * row.tissue_volume,
                    "cm³",
                ),
                readout("Tissue arm: share of the elbow set", row.tissue_share, "%"),
                readout("Tissue arm: peak force", row.tissue_force, "N"),
                readout(
                    "Line model: volume its strength stands for",
                    1e6 * row.line_volume,
                    "cm³",
                ),
                readout("Line model: share of the elbow set", row.line_share, "%"),
                readout("Line model: peak force", row.line_force, "N"),
                readout("Measured share (mean)", row.measured_share, "%"),
                readout(
                    "Measured share (one standard deviation)",
                    row.measured_sd,
                    "%",
                ),
                readout(
                    "Tissue arm: distance from the measured share",
                    (row.tissue_share - row.measured_share) / row.measured_sd,
                    "SD",
                ),
            ];
        }
        let mut sorted: Vec<&Row> = self.rows.iter().collect();
        sorted.sort_by(|a, b| a.measured_share.total_cmp(&b.measured_share));
        let points = |pick: fn(&Row) -> f64| -> Vec<[f64; 2]> {
            sorted
                .iter()
                .map(|row| [row.measured_share, pick(row)])
                .collect()
        };
        let mut spread = Vec::new();
        for row in &sorted {
            spread.push([row.measured_share, row.measured_share - row.measured_sd]);
            spread.push([row.measured_share, row.measured_share + row.measured_sd]);
        }
        let cursor = self
            .rows
            .get(chosen)
            .map(|row| [row.measured_share, row.tissue_share]);
        Frame {
            time: self.time,
            readouts,
            scene,
            plots: vec![PlotData {
                name: "shares".into(),
                series: vec![
                    model_series("Tissue arm (measured sizes)", points(|r| r.tissue_share)),
                    model_series("Line model (measured shares)", points(|r| r.line_share)),
                    measured_series(
                        "Measured, one SD either side of the mean",
                        spread,
                        "holzbaur2007vol",
                    ),
                    exact_series(
                        "Equal to the measured share",
                        vec![[0.0, 0.0], [55.0, 55.0]],
                    ),
                ],
                cursor,
            }],
            notice: String::new(),
        }
    }
}
