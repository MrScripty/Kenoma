//! The atlas hand moved to its seated place on the radius (carpus round 2,
//! item 1, approved by the owner on 2026-11-19).
//!
//! Carpus round 1 re-seated the eight atlas carpal bones on the mean
//! relation of three living wrists' static CT to their radius
//! (`carpus_seating.json`, `adopted`; every one of the 17 neighbouring
//! joint spaces inside the CT range). Joint round 15 re-seated them again,
//! together with the ulna shortened to the same wrists' mean ulnar variance
//! (`carpus_seating_jr15.json`, written by
//! `tools/research/jr15/joint_reseat.py` in the same schema): the least
//! movement from carpus round 1's seat that keeps all 17 spaces inside
//! their windows against that ulna, the lunate–ulna space among them. That
//! file records the shortening it was solved against, and the builder holds
//! the ulna to it ([`HandSeat::ulna_shortening`]). The seated capitate then
//! lay 3.1 mm radial, 1.4 mm volar and 2.2 mm distal of the atlas
//! capitate (carpus round 1: 4.3, 2.4 and 1.8 mm). Since carpus round 5
//! the default seat is joint round 20's (`carpus_seating_jr20.json`, the
//! same schema and ulna): joint round 19's carpus-only fit against the CT
//! spaces corrected for the CT surfaces' bias, the hand 4.88 mm from the
//! atlas (`reports/carpus-round5.md`). The
//! capitate is rigid with the metacarpals (`rainbow2012`), so that is where
//! the hand belongs. With [`HandSeat`] the builder's atlas hands out every
//! surface where the seated wrist has it:
//!
//! - each **carpal bone** at its adopted pose (the five re-posed bones
//!   turned, including the three of the distal row: owner item 3);
//! - every other **bone of the hand** (metacarpals, phalanges) and the
//!   flexor retinaculum moved with the capitate, a translation;
//! - the **forearm and upper-arm bones** as drawn;
//! - the surface of every **muscle that ends on the hand or the carpus**
//!   moved by a share `w` of the hand's translation that grows linearly
//!   along the forearm from 0 at the radiocarpal joint (the proximal pole of
//!   the lunate) to 1 at the midcarpal joint (the hand's joint centre): the
//!   tendons are held to the radius by the extensor retinaculum and the
//!   flexor bellies above the wrist, and ride with the carpus beyond it
//!   **(judgement: no source measures how the soft tissue over the carpus
//!   follows a re-seated hand)**. A vertex with `w = 0` is returned
//!   unchanged, bit for bit;
//! - every other surface as drawn (the muscles that end on the forearm
//!   bones, such as brachioradialis on the radial styloid, stay with them).
//!
//! Everything the builder measures on the atlas (the wrist centre, the
//! knuckle, attachments, centrelines, levels, the grasp, the tissue bodies)
//! then follows; the definition records each moved bone's placement
//! ([`HandSeat::placements`]) so that the bones are drawn where they are.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use biomech::geometry::mesh::TriangleMesh;
use biomech::geometry::obj::parse_obj;
use nalgebra::{Matrix3, Vector3};
use serde_json::Value;

use crate::spec::Spec;
use crate::BuildError;

/// Atlas file of the lunate, whose proximal pole marks the radiocarpal joint.
const LUNATE: &str = "FJ3374";
/// Atlas file of the capitate, which carries the hand.
const CAPITATE: &str = "FJ3361";

fn seat_error(message: impl Into<String>) -> BuildError {
    BuildError::Spec(format!("hand seat: {}", message.into()))
}

/// Where the seated wrist puts each atlas surface, in atlas millimetres.
#[derive(Clone, Debug)]
pub struct HandSeat {
    /// Carpal bones: `x ↦ R x + t`.
    carpals: Placements,
    /// The hand's (the capitate's) translation.
    translation: Vector3<f64>,
    /// Surfaces moved with the hand.
    hand: BTreeSet<String>,
    /// Muscle surfaces that take a share of the move.
    soft: BTreeSet<String>,
    /// Origin of the band over which the soft tissue takes up the move,
    /// and the forearm's direction (unit).
    origin: Vector3<f64>,
    along: Vector3<f64>,
    /// Where the share is 0 and where it is 1, along `along` from `origin`.
    band: (f64, f64),
    /// The ulna's shortening the carpus was seated against (metres), when
    /// the seating file records one (joint round 15,
    /// `carpus_seating_jr15.json`, `ulna.shortening_mm`).
    ulna_shortening: Option<f64>,
    /// The ulnar head's seat it was solved against (world, metres;
    /// `ulna.seat_world_m`).
    ulna_seat: Option<Vector3<f64>>,
    /// The olecranon's extension the same fit chose (metres;
    /// `ulna.olecranon_mm`, joint round 16).
    ulna_olecranon: Option<f64>,
}

fn triple(value: &Value, what: &str) -> Result<Vector3<f64>, BuildError> {
    let items = value
        .as_array()
        .filter(|a| a.len() == 3)
        .ok_or_else(|| seat_error(format!("{what} is not three numbers")))?;
    let mut out = [0.0; 3];
    for (slot, item) in out.iter_mut().zip(items) {
        *slot = item
            .as_f64()
            .ok_or_else(|| seat_error(format!("{what} is not three numbers")))?;
    }
    Ok(Vector3::from(out))
}

fn read_json(path: &Path) -> Result<Value, BuildError> {
    let text = std::fs::read_to_string(path).map_err(|source| BuildError::Read {
        path: path.to_path_buf(),
        source,
    })?;
    serde_json::from_str(&text).map_err(|source| BuildError::Json {
        path: path.to_path_buf(),
        source,
    })
}

/// Rigid placements `x ↦ R x + t` by atlas file, atlas millimetres.
pub type Placements = BTreeMap<String, (Matrix3<f64>, Vector3<f64>)>;

/// The adopted pose of each carpal bone of the seating file, by atlas file.
pub fn adopted_carpals(seating: &Value) -> Result<Placements, BuildError> {
    let bones = seating["adopted"]["bones"]
        .as_object()
        .ok_or_else(|| seat_error("the seating file has no adopted bones"))?;
    let mut out = BTreeMap::new();
    for bone in bones.values() {
        let file = bone["atlas_file_id"]
            .as_str()
            .ok_or_else(|| seat_error("a seated bone has no atlas file"))?;
        let rows = bone["rotation"]
            .as_array()
            .filter(|r| r.len() == 3)
            .ok_or_else(|| seat_error("a seated bone's rotation is not 3 by 3"))?;
        let mut r = Matrix3::zeros();
        for (i, row) in rows.iter().enumerate() {
            let v = triple(row, "a rotation row")?;
            for j in 0..3 {
                r[(i, j)] = v[j];
            }
        }
        out.insert(
            file.to_string(),
            (r, triple(&bone["translation"], "a translation")?),
        );
    }
    Ok(out)
}

impl HandSeat {
    /// The seat from `[carpus]` of the specification, or `None` when the
    /// specification keeps the hand as the atlas draws it.
    pub fn from_spec(
        root: &Path,
        spec: &Spec,
        landmarks: impl Fn(&str) -> Result<Vector3<f64>, BuildError>,
        meshes: &Path,
    ) -> Result<Option<Self>, BuildError> {
        let Some(carpus) = spec.carpus.as_ref().filter(|c| c.seat_hand) else {
            return Ok(None);
        };
        let seating = read_json(&root.join(&carpus.seating))?;
        let carpals = adopted_carpals(&seating)?;
        let (rotation, translation) = *carpals
            .get(CAPITATE)
            .ok_or_else(|| seat_error("the seating file has no capitate"))?;
        if (rotation - Matrix3::identity()).abs().max() > 1e-9 {
            return Err(seat_error(
                "the seated capitate is turned; the hand is moved by translation only",
            ));
        }
        let mut hand: BTreeSet<String> = spec
            .meshes
            .get("hand")
            .cloned()
            .unwrap_or_default()
            .into_iter()
            .collect();
        for bone in spec.bones.values().filter(|bone| bone.body == "hand") {
            hand.extend(bone.files.iter().cloned());
        }
        for file in carpals.keys() {
            hand.remove(file);
        }
        // The muscles whose insertion is on the hand (or the carpus).
        let soft = spec
            .muscles
            .iter()
            .filter(|muscle| {
                spec.bones
                    .get(&muscle.insertion.bone)
                    .is_some_and(|bone| bone.body == "hand")
            })
            .filter_map(|muscle| muscle.mesh.clone())
            .collect();
        // The forearm's direction: from the elbow centre to the middle of
        // the styloids (atlas landmarks are in metres, world axes; the band
        // is measured in atlas millimetres).
        let to_atlas = crate::atlas::to_world_axes().transpose() * 1e3;
        let atlas = |name: &str| landmarks(name).map(|w| to_atlas * w);
        let elbow = (atlas("capitellum_centre")? + atlas("trochlea_centre")?) / 2.0;
        let styloids = (atlas("radial_styloid_tip")? + atlas("ulnar_styloid_tip")?) / 2.0;
        let along = (styloids - elbow).normalize();
        let line = &seating["line_model"];
        let origin = triple(&line["radiocarpal_centre"], "radiocarpal_centre")?;
        let midcarpal = triple(&line["midcarpal_centre"], "midcarpal_centre")?;
        let lunate_path = meshes.join(format!("{LUNATE}.obj"));
        let lunate = parse_obj(&std::fs::read_to_string(&lunate_path).map_err(|source| {
            BuildError::Read {
                path: lunate_path.clone(),
                source,
            }
        })?)
        .map_err(|error| seat_error(format!("{}: {error}", lunate_path.display())))?;
        let start = lunate
            .vertices()
            .iter()
            .map(|v| (v - origin).dot(&along))
            .fold(f64::INFINITY, f64::min);
        let end = (midcarpal - origin).dot(&along);
        if start.partial_cmp(&end) != Some(std::cmp::Ordering::Less) {
            return Err(seat_error("the band over the carpus is empty"));
        }
        let ulna_shortening = match &seating["ulna"]["shortening_mm"] {
            Value::Null => None,
            value => Some(
                value
                    .as_f64()
                    .ok_or_else(|| seat_error("the seating's ulna shortening is not a number"))?
                    * 1e-3,
            ),
        };
        let ulna_seat = match &seating["ulna"]["seat_world_m"] {
            Value::Null => None,
            value => Some(triple(value, "ulna.seat_world_m")?),
        };
        let ulna_olecranon = match &seating["ulna"]["olecranon_mm"] {
            Value::Null => None,
            value => Some(
                value.as_f64().ok_or_else(|| {
                    seat_error("the seating's olecranon extension is not a number")
                })? * 1e-3,
            ),
        };
        Ok(Some(Self {
            carpals,
            translation,
            hand,
            soft,
            origin,
            along,
            band: (start, end),
            ulna_shortening,
            ulna_seat,
            ulna_olecranon,
        }))
    }

    /// The ulna's shortening the carpus was seated against, metres (joint
    /// round 15): the carpus and the ulna are solved together, so the
    /// builder holds the two to the same value.
    pub fn ulna_shortening(&self) -> Option<f64> {
        self.ulna_shortening
    }

    /// The ulnar head's seat the carpus was seated against, world, metres.
    pub fn ulna_seat(&self) -> Option<Vector3<f64>> {
        self.ulna_seat
    }

    /// The olecranon's extension the same fit chose, metres (joint round
    /// 16): the builder holds the ulna to it.
    pub fn ulna_olecranon(&self) -> Option<f64> {
        self.ulna_olecranon
    }

    /// The hand's translation, atlas millimetres.
    pub fn translation(&self) -> Vector3<f64> {
        self.translation
    }

    /// The band over the carpus, millimetres along the forearm from the
    /// atlas's radiocarpal centre.
    pub fn band(&self) -> (f64, f64) {
        self.band
    }

    /// The share of the hand's translation a soft-tissue point takes.
    fn share(&self, x: &Vector3<f64>) -> f64 {
        let s = (x - self.origin).dot(&self.along);
        let (start, end) = self.band;
        ((s - start) / (end - start)).clamp(0.0, 1.0)
    }

    /// Where the seated wrist puts the vertex `x` of the surface `file`
    /// (atlas millimetres).
    pub fn place(&self, file: &str, x: &Vector3<f64>) -> Vector3<f64> {
        if let Some((r, t)) = self.carpals.get(file) {
            return r * x + t;
        }
        if self.hand.contains(file) {
            return x + self.translation;
        }
        if !self.soft.contains(file) {
            return *x;
        }
        let w = self.share(x);
        if w == 0.0 {
            *x
        } else {
            x + self.translation * w
        }
    }

    /// The surface `file` where the seated wrist puts it (atlas
    /// millimetres). The shear over the carpus stretches a tendon along the
    /// forearm and so changes the volume its surface encloses (by 0.03 % for
    /// ECRL); a muscle is not made larger by the hand's move, so a moved
    /// muscle surface is then scaled back to its volume as drawn, about the
    /// centre of its moved part and in proportion to each vertex's share of
    /// the move (a vertex the seat leaves stays bit for bit; the largest
    /// shift is a few hundredths of a millimetre).
    pub fn seat_mesh(
        &self,
        file: &str,
        mesh: &TriangleMesh,
    ) -> Result<TriangleMesh, biomech::geometry::mesh::MeshError> {
        let moved: Vec<Vector3<f64>> = mesh
            .vertices()
            .iter()
            .map(|x| self.place(file, x))
            .collect();
        if !self.soft.contains(file) {
            return TriangleMesh::new(moved, mesh.triangles().to_vec());
        }
        let shares: Vec<f64> = mesh.vertices().iter().map(|x| self.share(x)).collect();
        let carried: Vec<&Vector3<f64>> = moved
            .iter()
            .zip(&shares)
            .filter(|(_, w)| **w > 0.0)
            .map(|(x, _)| x)
            .collect();
        if carried.is_empty() {
            return TriangleMesh::new(moved, mesh.triangles().to_vec());
        }
        let centre = carried.iter().copied().sum::<Vector3<f64>>() / carried.len() as f64;
        let target = mesh.signed_volume();
        let at = |k: f64| -> Result<TriangleMesh, biomech::geometry::mesh::MeshError> {
            let vertices = moved
                .iter()
                .zip(&shares)
                .map(|(x, w)| x + (x - centre) * ((k - 1.0) * w))
                .collect();
            TriangleMesh::new(vertices, mesh.triangles().to_vec())
        };
        // The secant method on the volume as a function of the scale.
        let (mut k0, mut k1) = (1.0, 1.0 + 1e-4);
        let (mut v0, mut v1) = (at(k0)?.signed_volume(), at(k1)?.signed_volume());
        for _ in 0..20 {
            if (v1 - target).abs() <= 1e-13 * target.abs() || v1 == v0 {
                break;
            }
            let k2 = k1 - (v1 - target) * (k1 - k0) / (v1 - v0);
            (k0, v0) = (k1, v1);
            k1 = k2;
            v1 = at(k1)?.signed_volume();
        }
        at(k1)
    }

    /// The rigid placement of every bone the seat moves, by atlas file, in
    /// atlas millimetres (`x ↦ R x + t`): the carpals and the hand's bones.
    pub fn placements(&self) -> Placements {
        let mut out = self.carpals.clone();
        for file in &self.hand {
            out.insert(file.clone(), (Matrix3::identity(), self.translation));
        }
        out
    }
}
