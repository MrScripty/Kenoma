//! Own-mesh stage 4b: muscle attachments placed where measurements put
//! them, by the bone's landmarks, in place of the centre of the atlas
//! surface's contact area (research lane R44a, report
//! `docs/plans/accurate-arm-baseline/reports/r44a-elbow-attachments.md`,
//! section 3's pooled table).
//!
//! The frames are R44a's (its section 1, `tools/research/r44a/
//! attachments.py`), built from own-mesh stage 1's landmarks as stage 3
//! measured them on the atlas bones as drawn and on the mean bones
//! (`atlas_map.json`): the same rule on either set of bones, so the
//! committed model and the variant `mean-bones` place each site alike.
//! On the committed model the ulna's landmarks move with the ulna as built
//! (joint rounds 13 and 16, `Atlas::on_built_ulna`).

use std::collections::BTreeMap;
use std::path::Path;

use nalgebra::Vector3;

use crate::atlas::Atlas;
use crate::spec::{SiteFrame, SiteSpec, SitesSpec};
use crate::surface::Bone;
use crate::BuildError;

/// Half the thickness of the slice of the radius a radial site is taken
/// in, metres (R44a: 2 mm slices).
const RADIUS_SLICE: f64 = 0.001;
/// How far round the radius from the site's bearing a surface point may
/// lie and still count as in its direction, degrees (R44a: 6°). The
/// bearing is taken about the line from the head's top centre to the
/// distal centre, which at the tuberosity's level runs near the bone's
/// edge (the shaft bows), so a narrower window can hold no surface; the
/// placed bearing is reported.
const RADIUS_BEARING_DEG: f64 = 6.0;
/// How far from the measured distance to the olecranon's tip a vertex may
/// lie and count as at it, metres.
const OLECRANON_SHELL: f64 = 0.0005;

/// Stage 1's landmarks on the bones the model is built on, metres.
pub struct Landmarks {
    points: BTreeMap<String, Vector3<f64>>,
    /// Which column of the file was read: `atlas` or `mean`.
    pub column: &'static str,
}

fn error(message: impl Into<String>) -> BuildError {
    BuildError::Spec(format!("measured sites: {}", message.into()))
}

impl Landmarks {
    /// Reads `spec.landmarks` (from the repository root): the mean bones'
    /// column when the atlas is built on them, else the atlas's.
    pub fn read(spec: &SitesSpec, atlas: &Atlas) -> Result<Self, BuildError> {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..");
        let path = root.join(&spec.landmarks);
        let text = std::fs::read_to_string(&path).map_err(|source| BuildError::Read {
            path: path.clone(),
            source,
        })?;
        let value: serde_json::Value =
            serde_json::from_str(&text).map_err(|source| BuildError::Json {
                path: path.clone(),
                source,
            })?;
        let column = if atlas
            .mean_bones()
            .is_some_and(|b| b.kind == crate::mean_bones::Kind::Mean)
        {
            "mean"
        } else {
            "atlas"
        };
        let bones = value["bones"]
            .as_object()
            .ok_or_else(|| error(format!("{} has no bones", spec.landmarks)))?;
        let mut points = BTreeMap::new();
        for (bone, entry) in bones {
            let Some(marks) = entry["landmarks_world_mm"].as_object() else {
                continue;
            };
            for (name, pair) in marks {
                let at = pair[column]
                    .as_array()
                    .filter(|c| c.len() == 3)
                    .and_then(|c| {
                        Some(Vector3::new(c[0].as_f64()?, c[1].as_f64()?, c[2].as_f64()?) * 1e-3)
                    })
                    .ok_or_else(|| error(format!("landmark `{name}` has no {column} point")))?;
                // The committed ulna is shortened and its olecranon's tip
                // extended (identity on the mean bones).
                let at = if bone == "ulna" {
                    atlas.on_built_ulna(&at)
                } else {
                    at
                };
                // Joint round J28 (staged): carried onto the reshaped ulna
                // and the turned radius.
                let at = atlas.on_reshaped(&at);
                points.insert(name.clone(), at);
            }
        }
        Ok(Self { points, column })
    }

    pub fn get(&self, name: &str) -> Result<Vector3<f64>, BuildError> {
        self.points
            .get(name)
            .copied()
            .ok_or_else(|| error(format!("no landmark `{name}`")))
    }

    /// R44a's humeral frame: superior, anterior, lateral.
    fn humerus(&self) -> Result<[Vector3<f64>; 3], BuildError> {
        let (lateral, medial, head) = (self.get("EL")?, self.get("EM")?, self.get("GH")?);
        let superior = (head - (lateral + medial) / 2.0).normalize();
        let across = lateral - medial;
        let lateral = (across - superior * across.dot(&superior)).normalize();
        Ok([superior, superior.cross(&lateral), lateral])
    }
}

/// A site placed on `bone`, with what the report says about it.
pub struct Placed {
    pub at: Vector3<f64>,
    pub note: String,
}

fn needed(value: Option<f64>, what: &str, frame: &str) -> Result<f64, BuildError> {
    value.ok_or_else(|| error(format!("a site in the {frame} frame needs `{what}`")))
}

/// R44a's angle about the radius's axis (head's top centre to distal
/// centre, `axis` a unit vector) from the radial styloid's direction to
/// `p`'s, degrees.
fn radius_angle(
    p: &Vector3<f64>,
    top: &Vector3<f64>,
    axis: &Vector3<f64>,
    styloid: &Vector3<f64>,
) -> f64 {
    let perpendicular = |r: Vector3<f64>| (r - axis * r.dot(axis)).normalize();
    let towards_styloid = perpendicular(*styloid);
    let towards = perpendicular(p - top);
    towards_styloid
        .cross(&towards)
        .dot(axis)
        .atan2(towards_styloid.dot(&towards))
        .to_degrees()
}

/// Places `site` on `bone`; `carried` is the attachment the atlas's contact
/// area gives (the olecranon frame keeps its side of the bone).
pub fn place(
    site: &SiteSpec,
    landmarks: &Landmarks,
    bone: &Bone,
    carried: &Vector3<f64>,
) -> Result<Placed, BuildError> {
    let mm = |v: f64| v * 1e-3;
    match site.frame {
        SiteFrame::Humerus => {
            let from = site
                .from
                .as_deref()
                .ok_or_else(|| error("a humeral site needs `from`"))?;
            let [superior, anterior, lateral] = landmarks.humerus()?;
            let target = landmarks.get(from)?
                + superior * mm(needed(site.proximal_mm, "proximal_mm", "humerus")?)
                + anterior * mm(needed(site.anterior_mm, "anterior_mm", "humerus")?)
                + lateral * mm(needed(site.lateral_mm, "lateral_mm", "humerus")?);
            let at = bone
                .closest(&target)
                .ok_or_else(|| error("the humerus has no surface"))?;
            Ok(Placed {
                at,
                note: format!(
                    "{from} + {:.1} mm proximal, {:.1} anterior, {:.1} lateral in R44a's humeral \
                     frame, put on the bone's nearest point ({:.1} mm from that place)",
                    site.proximal_mm.unwrap_or_default(),
                    site.anterior_mm.unwrap_or_default(),
                    site.lateral_mm.unwrap_or_default(),
                    (at - target).norm() * 1e3
                ),
            })
        }
        SiteFrame::Radius => {
            let distal = mm(needed(site.distal_mm, "distal_mm", "radius")?);
            let angle = needed(site.angle_deg, "angle_deg", "radius")?;
            let top = landmarks.get("radius_head_top_centre")?;
            let axis = (landmarks.get("radius_distal_centre")? - top).normalize();
            let styloid = landmarks.get("RS")? - landmarks.get("radius_distal_centre")?;
            let slice: Vec<Vector3<f64>> = bone
                .samples()
                .into_iter()
                .map(|(at, _)| at)
                .filter(|v| ((v - top).dot(&axis) - distal).abs() <= RADIUS_SLICE)
                .collect();
            if slice.is_empty() {
                return Err(error("no radius surface at that level"));
            }
            let centroid = slice.iter().sum::<Vector3<f64>>() / slice.len() as f64;
            let off = |a: f64| ((a - angle + 180.0).rem_euclid(360.0) - 180.0).abs();
            let at = slice
                .iter()
                .filter(|v| off(radius_angle(v, &top, &axis, &styloid)) < RADIUS_BEARING_DEG)
                .max_by(|a, b| (*a - centroid).norm().total_cmp(&(*b - centroid).norm()))
                .copied()
                .ok_or_else(|| error(format!("no radius surface at {angle:.0}° there")))?;
            Ok(Placed {
                at,
                note: format!(
                    "{:.1} mm distal to the radial head's top centre and {:.1}° from the radial \
                     styloid about the radius (R44a's frame), the outermost point of the bone \
                     in that direction ({:.1}° as placed)",
                    distal * 1e3,
                    angle,
                    radius_angle(&at, &top, &axis, &styloid)
                ),
            })
        }
        SiteFrame::Olecranon => {
            let distance = mm(needed(site.distance_mm, "distance_mm", "olecranon")?);
            let tip = landmarks.get("olecranon_tip")?;
            let at = bone
                .samples()
                .into_iter()
                .map(|(at, _)| at)
                .filter(|v| ((v - tip).norm() - distance).abs() <= OLECRANON_SHELL)
                .min_by(|a, b| (a - carried).norm().total_cmp(&(b - carried).norm()))
                .ok_or_else(|| error("no ulna surface at that distance from the tip"))?;
            Ok(Placed {
                at,
                note: format!(
                    "{:.1} mm from the olecranon's tip, the ulna's surface point at that distance \
                     nearest to the atlas's contact centre ({:.1} mm from the tip, moved {:.1} mm)",
                    distance * 1e3,
                    (carried - tip).norm() * 1e3,
                    (at - carried).norm() * 1e3
                ),
            })
        }
    }
}
