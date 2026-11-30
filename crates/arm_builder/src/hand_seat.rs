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
//! lies 3.1 mm radial, 1.4 mm volar and 2.2 mm distal of the atlas
//! capitate (carpus round 1: 4.3, 2.4 and 1.8 mm), and the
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
//! Hand round H2k: when the seating file has an `adopted.thumb_ray` block
//! (`carpus_seating_h2k.json`, written by `tools/research/h2k/thumb_seat.py`),
//! the **thumb ray** (the first metacarpal and its two phalanges) is not
//! moved with the capitate but carried by the trapezium, the bone it
//! articulates with: its placement is the trapezium's seat composed with the
//! ray's placement relative to it, which seats the first metacarpal's base
//! on the trapezium by the Brown carpal database's relations (carpus round
//! 7's fit, `akhbari2019`; derived). Before, the base lay 2.54 mm inside the
//! seated trapezium. The surfaces of the muscles that end on the ray take
//! the ray's move beyond the hand's by a second share, rising along the
//! first metacarpal's long axis from none at the radial styloid's level to
//! all at its base **(judgement, as for the hand's share)**.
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
    /// Hand H2k: the thumb ray carried by the trapezium, when the seating
    /// file seats it.
    thumb: Option<ThumbRay>,
}

/// Hand H2k: the thumb ray's seat (`adopted.thumb_ray`).
#[derive(Clone, Debug)]
pub struct ThumbRay {
    /// The ray's surfaces (atlas files).
    files: BTreeSet<String>,
    /// The carpal bone that carries it (the seating file's name).
    carried_by: String,
    /// Its placement: the carrier's seat composed with the relative one.
    rotation: Matrix3<f64>,
    translation: Vector3<f64>,
    /// Muscle surfaces that end on the ray and take a share of its move
    /// beyond the hand's.
    soft: BTreeSet<String>,
    /// The share's band: from `origin` along `along` (the drawn first
    /// metacarpal's base and long axis), none at `band.0`, all at `band.1`;
    /// a surface in `held` over its own band (flexor pollicis longus, held
    /// in the carpal tunnel past the metacarpal's base).
    origin: Vector3<f64>,
    along: Vector3<f64>,
    band: (f64, f64),
    held: BTreeMap<String, (f64, f64)>,
}

impl ThumbRay {
    /// The share of the ray's move beyond the hand's that a point drawn at
    /// `x` of the surface `file` takes.
    fn share(&self, file: &str, x: &Vector3<f64>) -> f64 {
        let s = (x - self.origin).dot(&self.along);
        let (start, end) = self.held.get(file).copied().unwrap_or(self.band);
        ((s - start) / (end - start)).clamp(0.0, 1.0)
    }

    /// The carrier's name in the seating file.
    pub fn carried_by(&self) -> &str {
        &self.carried_by
    }

    /// The ray's placement (`x ↦ R x + t`, atlas millimetres).
    pub fn placement(&self) -> (Matrix3<f64>, Vector3<f64>) {
        (self.rotation, self.translation)
    }

    /// The muscle surfaces that take a share of the ray's move.
    pub fn soft(&self) -> &BTreeSet<String> {
        &self.soft
    }

    /// The share's band along the first metacarpal's axis, millimetres.
    pub fn band(&self) -> (f64, f64) {
        self.band
    }
}

fn matrix(value: &Value, what: &str) -> Result<Matrix3<f64>, BuildError> {
    let rows = value
        .as_array()
        .filter(|r| r.len() == 3)
        .ok_or_else(|| seat_error(format!("{what} is not 3 by 3")))?;
    let mut r = Matrix3::zeros();
    for (i, row) in rows.iter().enumerate() {
        let v = triple(row, what)?;
        for j in 0..3 {
            r[(i, j)] = v[j];
        }
    }
    Ok(r)
}

/// Hand H2k: the thumb ray's seat from the seating file, if it has one.
fn thumb_ray(
    seating: &Value,
    carpals: &Placements,
    spec: &Spec,
) -> Result<Option<ThumbRay>, BuildError> {
    let block = &seating["adopted"]["thumb_ray"];
    if block.is_null() {
        return Ok(None);
    }
    let files: BTreeSet<String> = block["files"]
        .as_object()
        .ok_or_else(|| seat_error("thumb_ray.files is not a map of atlas files"))?
        .keys()
        .cloned()
        .collect();
    let carried_by = block["carried_by"]
        .as_str()
        .ok_or_else(|| seat_error("thumb_ray.carried_by is not a bone"))?
        .to_string();
    let carrier_file = seating["adopted"]["bones"][&carried_by]["atlas_file_id"]
        .as_str()
        .ok_or_else(|| {
            seat_error(format!(
                "the thumb ray's carrier {carried_by} is not seated"
            ))
        })?;
    let (r_carrier, t_carrier) = *carpals.get(carrier_file).ok_or_else(|| {
        seat_error(format!(
            "the thumb ray's carrier {carried_by} is not seated"
        ))
    })?;
    let r_rel = matrix(&block["relative_rotation"], "thumb_ray.relative_rotation")?;
    let t_rel = triple(
        &block["relative_translation"],
        "thumb_ray.relative_translation",
    )?;
    let rotation = r_carrier * r_rel;
    let translation = r_carrier * t_rel + t_carrier;
    // The file records what the composition gives; a re-seated carrier
    // without a rewritten file would part the two.
    let recorded = (
        matrix(&block["rotation"], "thumb_ray.rotation")?,
        triple(&block["translation"], "thumb_ray.translation")?,
    );
    if (rotation - recorded.0).abs().max() > 1e-6 || (translation - recorded.1).norm() > 1e-6 {
        return Err(seat_error(
            "the thumb ray's recorded placement is not its carrier's seat composed with the relative one",
        ));
    }
    if files.iter().any(|file| carpals.contains_key(file)) {
        return Err(seat_error("a thumb ray surface is also a seated carpal"));
    }
    // The muscles whose insertion is on a bone of the ray.
    let soft: BTreeSet<String> = spec
        .muscles
        .iter()
        .filter(|muscle| {
            spec.bones.get(&muscle.insertion.bone).is_some_and(|bone| {
                !bone.files.is_empty() && bone.files.iter().all(|f| files.contains(f))
            })
        })
        .filter_map(|muscle| muscle.mesh.clone())
        .collect();
    let band = &block["soft_band"];
    let along = triple(&band["along"], "thumb_ray.soft_band.along")?.normalize();
    let ends = |value: &Value| -> Result<(f64, f64), BuildError> {
        let ends = value
            .as_array()
            .filter(|e| e.len() == 2)
            .and_then(|e| Some((e[0].as_f64()?, e[1].as_f64()?)))
            .ok_or_else(|| seat_error("a thumb ray soft band is not two numbers"))?;
        if ends.0 >= ends.1 {
            return Err(seat_error("a thumb ray soft band is empty"));
        }
        Ok(ends)
    };
    let mut held = BTreeMap::new();
    if let Some(map) = band["held"].as_object() {
        for (file, entry) in map {
            if !soft.contains(file) {
                return Err(seat_error(format!(
                    "{file} has its own soft band but does not end on the thumb ray"
                )));
            }
            held.insert(file.clone(), ends(&entry["band_mm"])?);
        }
    }
    Ok(Some(ThumbRay {
        files,
        carried_by,
        rotation,
        translation,
        soft,
        origin: triple(&band["origin"], "thumb_ray.soft_band.origin")?,
        along,
        band: ends(&band["band_mm"])?,
        held,
    }))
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
        out.insert(
            file.to_string(),
            (
                matrix(&bone["rotation"], "a seated bone's rotation")?,
                triple(&bone["translation"], "a translation")?,
            ),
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
        // Hand H2k: the thumb ray, when seated, is carried by the trapezium.
        let thumb = thumb_ray(&seating, &carpals, spec)?;
        if let Some(ray) = &thumb {
            for file in &ray.files {
                hand.remove(file);
            }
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
            thumb,
        }))
    }

    /// Hand H2k: the thumb ray's seat, when the seating file has one.
    pub fn thumb_ray(&self) -> Option<&ThumbRay> {
        self.thumb.as_ref()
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
        if let Some(ray) = self.thumb.as_ref().filter(|ray| ray.files.contains(file)) {
            return ray.rotation * x + ray.translation;
        }
        if !self.soft.contains(file) {
            return *x;
        }
        let w = self.share(x);
        let moved = if w == 0.0 {
            *x
        } else {
            x + self.translation * w
        };
        match self.thumb.as_ref().filter(|ray| ray.soft.contains(file)) {
            // Hand H2k: the ray's move beyond the hand's, by its own share.
            Some(ray) => {
                let v = ray.share(file, x);
                if v == 0.0 {
                    moved
                } else {
                    let beyond = ray.rotation * x + ray.translation - (x + self.translation);
                    moved + beyond * v
                }
            }
            None => moved,
        }
    }

    /// The share of the seat's moves a soft-tissue point takes: the hand's,
    /// or the thumb ray's where that is larger (hand H2k).
    fn soft_share(&self, file: &str, x: &Vector3<f64>) -> f64 {
        let w = self.share(x);
        match self.thumb.as_ref().filter(|ray| ray.soft.contains(file)) {
            Some(ray) => w.max(ray.share(file, x)),
            None => w,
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
        let shares: Vec<f64> = mesh
            .vertices()
            .iter()
            .map(|x| self.soft_share(file, x))
            .collect();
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
        if let Some(ray) = &self.thumb {
            for file in &ray.files {
                out.insert(file.clone(), (ray.rotation, ray.translation));
            }
        }
        out
    }
}
