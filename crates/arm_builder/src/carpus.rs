//! The two-row wrist (carpus round 1): the proximal row's coupling from the
//! specification (`[carpus]` of `spec.toml`) and its joint centres and the
//! re-seated carpal bones from `carpus_seating.json`, written by
//! `tools/research/carpus1/carpus_reseat.py` from the atlas and the
//! Andreassen 2026 CT bones. `biomech_arm::carpus` assembles it.

use std::path::Path;

use biomech_arm::carpus::{CarpusDefinition, RowCoupling, RowCouplingRange, SeatedBone};
use biomech_arm::definition::{ArmDefinition, Provenance};
use nalgebra::{Matrix3, Vector3};
use serde::Deserialize;
use serde_json::Value;

use crate::atlas::to_world_axes;
use crate::skeleton::round;
use crate::BuildError;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CarpusSpec {
    /// Path of the seating file, from the repository root.
    pub seating: String,
    /// Atlas files of the proximal row (scaphoid, lunate, triquetrum,
    /// pisiform).
    pub row_meshes: Vec<String>,
    pub fe_per_fe: f64,
    pub fe_per_rud: f64,
    pub rud_per_fe: f64,
    pub rud_per_rud: f64,
    pub fe_per_fe_range: [f64; 2],
    pub fe_per_rud_range: [f64; 2],
    pub rud_per_rud_range: [f64; 2],
    pub coupling_note: String,
    pub centres_note: String,
}

fn spec_error(message: impl Into<String>) -> BuildError {
    BuildError::Spec(format!("carpus: {}", message.into()))
}

fn triple(value: &Value, what: &str) -> Result<Vector3<f64>, BuildError> {
    let items = value
        .as_array()
        .filter(|a| a.len() == 3)
        .ok_or_else(|| spec_error(format!("{what} is not three numbers")))?;
    let mut out = [0.0; 3];
    for (slot, item) in out.iter_mut().zip(items) {
        *slot = item
            .as_f64()
            .ok_or_else(|| spec_error(format!("{what} is not three numbers")))?;
    }
    Ok(Vector3::from(out))
}

/// A position in atlas millimetres, in the world frame in metres.
fn world(atlas_mm: &Vector3<f64>) -> [f64; 3] {
    let w = to_world_axes() * atlas_mm * 1e-3;
    [round(w.x), round(w.y), round(w.z)]
}

/// The carpus section of the definition, or `None` without a `[carpus]`.
pub fn build(
    root: &Path,
    spec: Option<&CarpusSpec>,
    definition: &ArmDefinition,
) -> Result<Option<CarpusDefinition>, BuildError> {
    let Some(spec) = spec else {
        return Ok(None);
    };
    let path = root.join(&spec.seating);
    let text = std::fs::read_to_string(&path).map_err(|source| BuildError::Read {
        path: path.clone(),
        source,
    })?;
    let seating: Value =
        serde_json::from_str(&text).map_err(|source| BuildError::Json { path, source })?;
    let line = &seating["line_model"];
    let radiocarpal = world(&triple(&line["radiocarpal_centre"], "radiocarpal_centre")?);
    let measured_midcarpal = world(&triple(&line["midcarpal_centre"], "midcarpal_centre")?);
    let hand = definition
        .bodies
        .iter()
        .find(|body| body.name == "hand")
        .ok_or_else(|| spec_error("no hand body"))?;
    // The hand turns on the row about its own joint centre, the capitate
    // head of the rigid wrist (the skeleton's rule), which lies within the
    // measured axes' scatter of the measured midcarpal centre: the wrist's
    // wrapping cylinders, centred there, then stay coaxial with the hand.
    let midcarpal = hand.joint_centre;
    let offset_mm = (Vector3::from(midcarpal) - Vector3::from(measured_midcarpal)).norm() * 1e3;
    let separation_mm = (Vector3::from(midcarpal) - Vector3::from(radiocarpal)).norm() * 1e3;
    let joint = |name: &str| {
        hand.joints
            .iter()
            .find(|j| j.coordinate == name)
            .ok_or_else(|| spec_error(format!("the hand has no `{name}`")))
    };
    let (flexion, deviation) = (joint("wrist_flexion")?, joint("wrist_deviation")?);
    // The re-seated bones: x_world' = W R Wᵀ x_world + W t / 1000.
    let w = to_world_axes();
    let mut seated = Vec::new();
    if let Some(bones) = seating["adopted"]["bones"].as_object() {
        for bone in bones.values() {
            let mesh = bone["atlas_file_id"]
                .as_str()
                .ok_or_else(|| spec_error("a seated bone has no atlas file"))?
                .to_string();
            let rows = bone["rotation"]
                .as_array()
                .filter(|r| r.len() == 3)
                .ok_or_else(|| spec_error("a seated bone's rotation is not 3 by 3"))?;
            let mut r = Matrix3::zeros();
            for (i, row) in rows.iter().enumerate() {
                let v = triple(row, "a rotation row")?;
                for j in 0..3 {
                    r[(i, j)] = v[j];
                }
            }
            let rw = w * r * w.transpose();
            let t = w * triple(&bone["translation"], "a translation")? * 1e-3;
            seated.push(SeatedBone {
                mesh,
                rotation: [0, 1, 2].map(|i| [0, 1, 2].map(|j| round(rw[(i, j)]))),
                translation: [round(t.x), round(t.y), round(t.z)],
            });
        }
    }
    let provenance = vec![
        Provenance {
            of: "coupling".into(),
            kind: "measured".into(),
            source: "andreassen2026data".into(),
            note: spec.coupling_note.clone(),
        },
        Provenance {
            of: "radiocarpal_centre, midcarpal_centre".into(),
            kind: "derived".into(),
            source: "andreassen2026data".into(),
            note: format!(
                "{} The midcarpal centre is the hand's joint centre of the rigid wrist (the capitate \
                 head), {offset_mm:.1} mm from the measured one and within the axes' median scatter; \
                 it lies {separation_mm:.1} mm from the radiocarpal centre.",
                spec.centres_note
            ),
        },
        Provenance {
            of: "seated".into(),
            kind: "derived".into(),
            source: "andreassen2026data".into(),
            note: "Each carpal bone moved onto the mean relation of three living wrists' static CT to their \
                   radius, carried to the atlas hand's posture by the coupling, with every joint space inside \
                   the participants' range (tools/research/carpus1/carpus_reseat.py; carpus-round1.md \
                   section 2). For drawing and for the full carpus; the line model's hand is not moved."
                .into(),
        },
    ];
    Ok(Some(CarpusDefinition {
        flexion: flexion.coordinate.clone(),
        deviation: deviation.coordinate.clone(),
        flexion_axis: flexion.axis,
        deviation_axis: deviation.axis,
        reference_angles: [flexion.reference_angle, deviation.reference_angle],
        radiocarpal_centre: radiocarpal,
        midcarpal_centre: midcarpal,
        coupling: RowCoupling {
            fe_per_fe: spec.fe_per_fe,
            fe_per_rud: spec.fe_per_rud,
            rud_per_fe: spec.rud_per_fe,
            rud_per_rud: spec.rud_per_rud,
        },
        series: false,
        coupling_range: RowCouplingRange {
            fe_per_fe: spec.fe_per_fe_range,
            fe_per_rud: spec.fe_per_rud_range,
            rud_per_rud: spec.rud_per_rud_range,
        },
        row_meshes: spec.row_meshes.clone(),
        seated,
        provenance,
    }))
}
