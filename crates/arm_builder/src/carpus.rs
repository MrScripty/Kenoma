//! The two-row wrist (carpus round 1): the proximal row's coupling from the
//! specification (`[carpus]` of `spec.toml`) and its joint centres and the
//! re-seated carpal bones from `carpus_seating.json`, written by
//! `tools/research/carpus1/carpus_reseat.py` from the atlas and the
//! Andreassen 2026 CT bones. `biomech_arm::carpus` assembles it.

use std::path::Path;

use biomech_arm::carpus::{CarpusDefinition, RowCoupling, RowCouplingRange, SeatedBone};
use biomech_arm::definition::{ArmDefinition, Provenance};
use nalgebra::Vector3;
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
    /// Carpus round 2: move the atlas hand to its seated place
    /// (`crate::hand_seat`). Without it the hand is where the atlas draws it.
    #[serde(default)]
    pub seat_hand: bool,
    #[serde(default)]
    pub seat_note: String,
    /// Carpus round 2, item 2: the hand hangs from the proximal row (two
    /// joints in series) instead of turning on the radius beside it.
    #[serde(default)]
    pub series: bool,
    #[serde(default)]
    pub series_note: String,
    /// Carpus round 2, item 5: the pisiform as its own body
    /// (`crate::pisiform`), the sesamoid of flexor carpi ulnaris.
    #[serde(default)]
    pub pisiform_body: bool,
    /// With the pisiform body: let it slide on the triquetrum's facet to
    /// keep its ligaments' length (fitted turns) instead of riding on the
    /// row (`crate::pisiform`).
    #[serde(default)]
    pub pisiform_slides: bool,
    /// Carpus round 6: the pisiform's own measured turns with the wrist
    /// (`akhbari2019`'s Brown carpal database, derived by
    /// `tools/research/cr6/pisiform_kinematics.py`). Recorded here; used
    /// only with `pisiform_measured`.
    #[serde(default)]
    pub pisiform_coupling: Option<PisiformCouplingSpec>,
    /// With the pisiform body: turn it by `pisiform_coupling` about the
    /// radiocarpal centre instead of riding on the proximal row.
    #[serde(default)]
    pub pisiform_measured: bool,
    /// Carpus round 7: flexor carpi ulnaris's continuation beyond the
    /// pisiform (the pisohamate and pisometacarpal ligaments) goes slack
    /// when its span is shorter than at the neutral wrist, instead of
    /// counting as tendon at every length (`crate::pisiform`).
    #[serde(default)]
    pub pisiform_ligament_slack: bool,
}

/// The pisiform's turns per degree of the hand's (the capitate's) turns
/// against the radius, as [`RowCoupling`] gives the row's.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PisiformCouplingSpec {
    pub fe_per_fe: f64,
    pub fe_per_rud: f64,
    pub rud_per_fe: f64,
    pub rud_per_rud: f64,
    pub source: String,
    pub note: String,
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
fn world(atlas: &crate::atlas::Atlas, atlas_mm: &Vector3<f64>) -> [f64; 3] {
    let w = atlas.on_hand(&(to_world_axes() * atlas_mm * 1e-3));
    [round(w.x), round(w.y), round(w.z)]
}

/// The carpus section of the definition, or `None` without a `[carpus]`.
pub fn build(
    root: &Path,
    spec: Option<&CarpusSpec>,
    definition: &ArmDefinition,
    atlas: &crate::atlas::Atlas,
    frames: &crate::skeleton::Frames,
) -> Result<Option<CarpusDefinition>, BuildError> {
    let seat = atlas.seat();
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
    // With the hand seated (carpus round 2) the row turns about the
    // radiocarpal centre placed on the seated capitate.
    let line = if seat.is_some() {
        &seating["adopted"]
    } else {
        &seating["line_model"]
    };
    let radiocarpal = world(
        atlas,
        &triple(&line["radiocarpal_centre"], "radiocarpal_centre")?,
    );
    let measured_midcarpal = world(
        atlas,
        &triple(&line["midcarpal_centre"], "midcarpal_centre")?,
    );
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
    // The re-seated bones: x_world' = W R Wᵀ x_world + W t / 1000. With
    // the hand seated, every bone the seat moves; without, the carpals
    // (data for drawing and for the full carpus).
    let w = to_world_axes();
    let placements = match seat {
        Some(seat) => seat.placements(),
        None => crate::hand_seat::adopted_carpals(&seating)?,
    };
    let seated = placements
        .iter()
        .map(|(mesh, (r, t))| {
            // On the mean bones the hand's rigid move follows the seat.
            let rw = atlas.hand_rotation() * w * r * w.transpose();
            let t = atlas.on_hand(&(w * t * 1e-3));
            SeatedBone {
                mesh: mesh.clone(),
                rotation: [0, 1, 2].map(|i| [0, 1, 2].map(|j| round(rw[(i, j)]))),
                translation: [round(t.x), round(t.y), round(t.z)],
            }
        })
        .collect();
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
                   section 2)."
                .into(),
        },
    ];
    let mut provenance = provenance;
    if let Some(seat) = seat {
        let d = seat.translation();
        let (start, end) = seat.band();
        provenance.push(Provenance {
            of: "hand_seated".into(),
            kind: "derived".into(),
            source: "andreassen2026data".into(),
            note: format!(
                "{} The hand moved by ({:.2}, {:.2}, {:.2}) mm in atlas axes ({:.2} mm); the muscles \
                 ending on the hand take the move from {start:.1} to {end:.1} mm along the forearm \
                 from the atlas's radiocarpal centre.",
                spec.seat_note,
                d.x,
                d.y,
                d.z,
                d.norm()
            ),
        });
        if let Some(ray) = seat.thumb_ray() {
            let (_, t) = ray.placement();
            let beyond = t - d;
            let (start, end) = ray.band();
            provenance.push(Provenance {
                of: "thumb_ray_seated".into(),
                kind: "derived".into(),
                source: "akhbari2019".into(),
                note: format!(
                    "Hand H2k: the thumb ray (first metacarpal and phalanges) is carried by the {} \
                     (the bone it articulates with), seated on it by carpus round 7's fit to the Brown \
                     carpal database's relations (60 wrists, the sexes weighted equally; \
                     tools/research/cr7/out_carpal_relations.json, thumb_ray_fit; \
                     tools/research/h2k/thumb_seat.py), {:.2} mm beyond the hand's move, its attitude \
                     kept (judged). The surfaces of the {} muscles that end on it take that move from \
                     {start:.1} to {end:.1} mm along the first metacarpal's long axis from its base \
                     (judged).",
                    ray.carried_by().to_lowercase(),
                    beyond.norm(),
                    ray.soft().len()
                ),
            });
        }
    }
    if spec.series {
        provenance.push(Provenance {
            of: "series".into(),
            kind: "derived".into(),
            source: "andreassen2026data".into(),
            note: spec.series_note.clone(),
        });
    }
    let mut carpus = CarpusDefinition {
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
        series: spec.series,
        coupling_range: RowCouplingRange {
            fe_per_fe: spec.fe_per_fe_range,
            fe_per_rud: spec.fe_per_rud_range,
            rud_per_rud: spec.rud_per_rud_range,
        },
        row_meshes: spec.row_meshes.clone(),
        hand_seated: seat.is_some(),
        seated,
        pisiform: None,
        provenance,
    };
    if spec.pisiform_body {
        let mut with_row = definition.clone();
        with_row.carpus = Some(carpus.clone());
        with_row.muscles.clear();
        let measured = if spec.pisiform_measured {
            Some(spec.pisiform_coupling.as_ref().ok_or_else(|| {
                spec_error("`pisiform_measured` is on but there is no `pisiform_coupling`")
            })?)
        } else {
            None
        };
        let pisiform = crate::pisiform::build(
            atlas,
            frames,
            &with_row,
            spec.pisiform_slides,
            measured,
            spec.pisiform_ligament_slack,
        )?;
        carpus.row_meshes.retain(|mesh| *mesh != pisiform.mesh);
        carpus.pisiform = Some(pisiform);
    }
    Ok(Some(carpus))
}
