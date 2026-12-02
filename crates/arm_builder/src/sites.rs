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
    pub fn humerus(&self) -> Result<[Vector3<f64>; 3], BuildError> {
        let (lateral, medial, head) = (self.get("EL")?, self.get("EM")?, self.get("GH")?);
        let superior = (head - (lateral + medial) / 2.0).normalize();
        let across = lateral - medial;
        let lateral = (across - superior * across.dot(&superior)).normalize();
        Ok([superior, superior.cross(&lateral), lateral])
    }

    /// The humerus's length in R44a's frame, |GH − mid(EL, EM)|, metres
    /// (R54a section 2: the length its shaft offsets are shares of).
    pub fn humerus_length(&self) -> Result<f64, BuildError> {
        Ok((self.get("GH")? - (self.get("EL")? + self.get("EM")?) / 2.0).norm())
    }
}

/// The stages of `[shoulder_sites]` (own-mesh stage 7): the humeral shaft's
/// insertions, the cuff on the head, the capsule's humeral ends, and the
/// origins on the scapula and the clavicle. Own-mesh stage 8: the origins of
/// the two-joint arm muscles (the biceps's heads, the triceps's long head)
/// are their own stage, `arm_origins`, since their move changes the elbow.
/// Own-mesh stage 10: `trunk_origins`, pectoralis major's parts as fans of
/// lines from their measured origins on the clavicle and the chest
/// (`spec::FanSpec`).
pub const STAGES: [&str; 6] = [
    "shaft",
    "head",
    "capsule",
    "origins",
    "arm_origins",
    "trunk_origins",
];

// The head frame's rule (R54a section 3.1, `tools/research/r54a/
// head_axis.py`; constructed).
/// The head's sphere is fitted to the bone within this far of its top along
/// the humeral frame's superior axis, metres (own-mesh stage 1's rule).
const HEAD_TOP: f64 = 0.030;
/// Points within this far of the sphere are refitted, metres.
const HEAD_INLIER: f64 = 0.0015;
/// Refits of the sphere.
const HEAD_REFITS: usize = 8;
/// The articular cap is read on the bone within this far of its top, m.
const CAP_REACH: f64 = 0.050;
/// A bone point within this far of the sphere lies on it, metres.
const CAP_ON: f64 = 0.001;
/// The rings a sector's margin is read in, degrees.
const CAP_RING_DEG: f64 = 2.5;
/// A ring counts only with at least this many points.
const CAP_RING_POINTS: usize = 3;
/// A sector's margin when no ring falls off the sphere, degrees.
const CAP_LIMIT_DEG: f64 = 140.0;
/// The articular axis is searched within this angle of the inliers' mean
/// direction, degrees.
const AXIS_CONE_DEG: f64 = 60.0;
/// Directions on the whole sphere the search's trial axes are taken from
/// (a Fibonacci lattice; R54a drew 3,000 at random).
const AXIS_LATTICE: usize = 6000;
/// Sectors round the axis.
const SECTORS: usize = 12;

/// The least-squares sphere through `points` (metres, about `about`), each
/// point weighted by the area it stands for.
fn fit_sphere(points: &[(Vector3<f64>, f64)], about: &Vector3<f64>) -> Option<(Vector3<f64>, f64)> {
    let mut normal = nalgebra::Matrix4::<f64>::zeros();
    let mut right = nalgebra::Vector4::<f64>::zeros();
    for (p, weight) in points {
        let q = p - about;
        let row = nalgebra::Vector4::new(2.0 * q.x, 2.0 * q.y, 2.0 * q.z, 1.0);
        normal += row * row.transpose() * *weight;
        right += row * (q.norm_squared() * weight);
    }
    let x = normal.lu().solve(&right)?;
    let centre = Vector3::new(x[0], x[1], x[2]);
    let squared = x[3] + centre.norm_squared();
    (squared > 0.0).then(|| (about + centre, squared.sqrt()))
}

/// Own-mesh stage 7's head frame (R54a section 3.1): the humeral head's
/// sphere, its articular axis, the articular margin and a clock round the
/// axis with 12 superior and 3 anterior (`dekker2020`'s humeral clock face
/// on a right shoulder; its definition is read from the abstract, judged).
pub struct HeadFrame {
    pub centre: Vector3<f64>,
    pub radius: f64,
    /// From the centre to the middle of the cartilage.
    pub axis: Vector3<f64>,
    twelve: Vector3<f64>,
    three: Vector3<f64>,
    /// The margin the sites are placed from, degrees from the axis.
    pub margin_deg: f64,
    /// The bone's own margin by R54a's rule, by sector from 12 o'clock, and
    /// their mean, degrees (a check of `margin_deg`).
    pub sector_margins_deg: [f64; SECTORS],
    pub fitted_margin_deg: f64,
    pub inliers: usize,
    /// The sphere's centre from the landmark GH, metres.
    pub from_gh: f64,
}

impl HeadFrame {
    /// Fits the frame on `humerus` (the bone the model is built on) by R54a's
    /// rule, with the articular margin at `margin_deg`.
    pub fn fit(humerus: &Bone, landmarks: &Landmarks, margin_deg: f64) -> Result<Self, BuildError> {
        let [superior, anterior, _] = landmarks.humerus()?;
        let gh = landmarks.get("GH")?;
        // Points over the bone, each with the area it stands for: the rule is
        // read by area, so that it does not depend on how finely the mesh is
        // cut (R54a read the vertices of stage 3's evenly remeshed bones;
        // the atlas humerus's triangles are uneven).
        let points = humerus.samples();
        let height = |p: &Vector3<f64>| (p - gh).dot(&superior);
        let top = points
            .iter()
            .map(|(p, _)| height(p))
            .fold(f64::NEG_INFINITY, f64::max);
        let near_top: Vec<(Vector3<f64>, f64)> = points
            .iter()
            .copied()
            .filter(|(p, _)| height(p) > top - HEAD_TOP)
            .collect();
        let no_head = || error("no sphere fits the humeral head");
        let (mut centre, mut radius) = fit_sphere(&near_top, &gh).ok_or_else(no_head)?;
        let inliers = |centre: &Vector3<f64>, radius: f64| -> Vec<(Vector3<f64>, f64)> {
            near_top
                .iter()
                .copied()
                .filter(|(p, _)| ((p - centre).norm() - radius).abs() < HEAD_INLIER)
                .collect()
        };
        for _ in 0..HEAD_REFITS {
            (centre, radius) = fit_sphere(&inliers(&centre, radius), &gh).ok_or_else(no_head)?;
        }
        let kept = inliers(&centre, radius);
        if kept.is_empty() {
            return Err(no_head());
        }
        // The articular cap: each of 12 sectors about a trial axis has a
        // margin, the first ring outwards in which less than half the
        // bone's area lies on the sphere; the axis is the one, within 60° of
        // the inliers' mean direction, whose smallest sector margin is
        // largest (ties: the larger mean).
        let near: Vec<(Vector3<f64>, f64, bool)> = points
            .iter()
            .filter(|(p, _)| height(p) > top - CAP_REACH)
            .map(|(p, area)| {
                let r = p - centre;
                (r.normalize(), *area, (r.norm() - radius).abs() < CAP_ON)
            })
            .collect();
        let start = kept
            .iter()
            .map(|(p, area)| (p - centre).normalize() * *area)
            .sum::<Vector3<f64>>()
            .normalize();
        let clock_of = |axis: &Vector3<f64>| {
            let twelve = (superior - axis * superior.dot(axis)).normalize();
            let mut three = axis.cross(&twelve);
            if three.dot(&anterior) < 0.0 {
                three = -three;
            }
            (twelve, three)
        };
        let rings = (CAP_LIMIT_DEG / CAP_RING_DEG) as usize;
        let margins = |axis: &Vector3<f64>| -> [f64; SECTORS] {
            let (twelve, three) = clock_of(axis);
            // (points, area, area on the sphere) by sector, then ring.
            let mut counts = vec![(0_usize, 0.0_f64, 0.0_f64); SECTORS * rings];
            for (direction, area, is_on) in &near {
                let angle = direction.dot(axis).clamp(-1.0, 1.0).acos().to_degrees();
                let ring = (angle / CAP_RING_DEG) as usize;
                if ring >= rings {
                    continue;
                }
                let round = direction
                    .dot(&three)
                    .atan2(direction.dot(&twelve))
                    .to_degrees()
                    .rem_euclid(360.0);
                let sector = ((round / 30.0) as usize).min(SECTORS - 1);
                if let Some(count) = counts.get_mut(sector * rings + ring) {
                    count.0 += 1;
                    count.1 += area;
                    if *is_on {
                        count.2 += area;
                    }
                }
            }
            let mut out = [CAP_LIMIT_DEG; SECTORS];
            for (edge, sector) in out.iter_mut().zip(counts.chunks(rings)) {
                if let Some(ring) = sector
                    .iter()
                    .position(|&(n, total, on)| n >= CAP_RING_POINTS && 2.0 * on < total)
                {
                    *edge = ring as f64 * CAP_RING_DEG;
                }
            }
            out
        };
        let score = |m: &[f64; SECTORS]| {
            (
                m.iter().copied().fold(f64::INFINITY, f64::min),
                m.iter().sum::<f64>() / SECTORS as f64,
            )
        };
        let cone = AXIS_CONE_DEG.to_radians().cos();
        let golden = std::f64::consts::PI * (3.0 - 5.0_f64.sqrt());
        let mut best = (start, margins(&start));
        for i in 0..AXIS_LATTICE {
            let y = 1.0 - 2.0 * (i as f64 + 0.5) / AXIS_LATTICE as f64;
            let ring = (1.0 - y * y).sqrt();
            let turn = golden * i as f64;
            let trial = Vector3::new(ring * turn.cos(), y, ring * turn.sin());
            if trial.dot(&start) <= cone {
                continue;
            }
            let found = margins(&trial);
            let (a, b) = (score(&found), score(&best.1));
            if a.0 > b.0 || (a.0 == b.0 && a.1 > b.1) {
                best = (trial, found);
            }
        }
        let (axis, sector_margins_deg) = best;
        let (twelve, three) = clock_of(&axis);
        Ok(Self {
            centre,
            radius,
            axis,
            twelve,
            three,
            margin_deg,
            fitted_margin_deg: score(&sector_margins_deg).1,
            sector_margins_deg,
            inliers: kept.len(),
            from_gh: (centre - gh).norm(),
        })
    }

    /// The frame on the humerus the model is built on (`[sites]`'s landmarks
    /// and the bone `humerus` of `spec.toml`), with that bone.
    pub fn of_model(atlas: &Atlas, spec: &crate::spec::Spec) -> Result<(Self, Bone), BuildError> {
        let sites = spec
            .sites
            .as_ref()
            .ok_or_else(|| error("the head frame needs `[sites]`"))?;
        let shoulder = spec
            .shoulder_sites
            .as_ref()
            .ok_or_else(|| error("the head frame needs `[shoulder_sites]`"))?;
        let landmarks = Landmarks::read(sites, atlas)?;
        let files = &spec
            .bones
            .get("humerus")
            .ok_or_else(|| error("no bone `humerus`"))?
            .files;
        let meshes = files
            .iter()
            .map(|file| atlas.mesh(file))
            .collect::<Result<Vec<_>, _>>()?;
        let humerus = Bone::new("humerus", meshes)?;
        let frame = Self::fit(&humerus, &landmarks, shoulder.margin_deg)?;
        Ok((frame, humerus))
    }

    /// The unit direction from the centre at `clock_h` and `beyond` metres
    /// beyond the margin (turned from the axis by the margin plus `beyond`
    /// over the sphere's radius).
    pub fn direction(&self, clock_h: f64, beyond: f64) -> Vector3<f64> {
        let round = (clock_h * 30.0).to_radians();
        let side = self.twelve * round.cos() + self.three * round.sin();
        let from_axis = self.margin_deg.to_radians() + beyond / self.radius;
        self.axis * from_axis.cos() + side * from_axis.sin()
    }

    /// The outermost point of `bone` on the ray from the centre at `clock_h`
    /// and `beyond` metres beyond the margin.
    pub fn on_bone(
        &self,
        bone: &Bone,
        clock_h: f64,
        beyond: f64,
    ) -> Result<Vector3<f64>, BuildError> {
        bone.outermost_on_ray(&self.centre, &self.direction(clock_h, beyond))
            .map(|(at, _)| at)
            .ok_or_else(|| {
                error(format!(
                    "no bone on the head frame's ray at {clock_h:.2} h, {:.1} mm beyond the margin",
                    beyond * 1e3
                ))
            })
    }

    /// Where `p` lies in the frame: its angle from the axis (degrees), its
    /// clock (hours) and its distance beyond the margin along the sphere (m).
    pub fn read(&self, p: &Vector3<f64>) -> (f64, f64, f64) {
        let u = (p - self.centre).normalize();
        let angle = u.dot(&self.axis).clamp(-1.0, 1.0).acos();
        let clock =
            (u.dot(&self.three).atan2(u.dot(&self.twelve)).to_degrees() / 30.0).rem_euclid(12.0);
        (
            angle.to_degrees(),
            clock,
            (angle - self.margin_deg.to_radians()) * self.radius,
        )
    }

    /// For the build report.
    pub fn describe(&self) -> String {
        let [s, a] = [self.twelve, self.three];
        format!(
            "Head frame (own-mesh stage 7; R54a section 3.1's rule, constructed): the head's \
             sphere {:.2} mm in radius, its centre {:.2} mm from the landmark GH ({} points on it); \
             the articular axis ({:.3}, {:.3}, {:.3}); 12 o'clock ({:.3}, {:.3}, {:.3}) and 3 \
             o'clock ({:.3}, {:.3}, {:.3}); sites placed from the articular margin at {:.1}°. The \
             bone's own margin by R54a's rule: {:.1}° on average over its 12 sectors ({}).",
            self.radius * 1e3,
            self.from_gh * 1e3,
            self.inliers,
            self.axis.x,
            self.axis.y,
            self.axis.z,
            s.x,
            s.y,
            s.z,
            a.x,
            a.y,
            a.z,
            self.margin_deg,
            self.fitted_margin_deg,
            self.sector_margins_deg
                .iter()
                .map(|m| format!("{m:.0}"))
                .collect::<Vec<_>>()
                .join(", ")
        )
    }
}

/// The ISB scapula frame (own-mesh stage 7): AA, its axes (forward, up,
/// lateral) and |AA − TS|, from the atlas scapula (R18c's landmark rules,
/// `crate::girdle`).
pub struct ScapulaFrame {
    pub aa: Vector3<f64>,
    pub axes: nalgebra::Matrix3<f64>,
    pub width: f64,
}

impl ScapulaFrame {
    pub fn new(scapula: &Bone, glenohumeral: &Vector3<f64>) -> Result<Self, BuildError> {
        let vertices: Vec<Vector3<f64>> = scapula.vertices().copied().collect();
        let [ai, ts, aa] = crate::girdle::isb_scapula_landmarks(&vertices, glenohumeral)?;
        Ok(Self {
            aa,
            axes: crate::girdle::scapula_frame(&ai, &ts, &aa),
            width: (aa - ts).norm(),
        })
    }
}

/// What a site is placed by.
pub struct SiteFrames<'a> {
    pub landmarks: &'a Landmarks,
    pub head: Option<&'a HeadFrame>,
    pub scapula: Option<&'a ScapulaFrame>,
}

/// A site placed on `bone`, with what the report says about it.
pub struct Placed {
    pub at: Vector3<f64>,
    pub note: String,
}

fn needed(value: Option<f64>, what: &str, frame: &str) -> Result<f64, BuildError> {
    value.ok_or_else(|| error(format!("a site in the {frame} frame needs `{what}`")))
}

/// The place in space a humerus- or scapula-frame site names, before it is
/// put on the bone, with its description; `None` for the other frames.
pub fn target(
    site: &SiteSpec,
    frames: &SiteFrames,
) -> Result<Option<(Vector3<f64>, String)>, BuildError> {
    let mm = |v: f64| v * 1e-3;
    match site.frame {
        SiteFrame::Humerus => {
            let landmarks = frames.landmarks;
            let from = site
                .from
                .as_deref()
                .ok_or_else(|| error("a humeral site needs `from`"))?;
            let [superior, anterior, lateral] = landmarks.humerus()?;
            let (proximal, described) = match (site.proximal_mm, site.proximal_fraction) {
                (Some(p), None) => (mm(p), format!("{p:.1} mm proximal")),
                (None, Some(share)) => {
                    let length = landmarks.humerus_length()?;
                    (
                        share * length,
                        format!(
                            "{share:.3} of the humerus's {:.1} mm ({:.1} mm) proximal",
                            length * 1e3,
                            share * length * 1e3
                        ),
                    )
                }
                _ => {
                    return Err(error(
                        "a humeral site needs one of `proximal_mm` and `proximal_fraction`",
                    ))
                }
            };
            let (a, l) = (
                needed(site.anterior_mm, "anterior_mm", "humerus")?,
                needed(site.lateral_mm, "lateral_mm", "humerus")?,
            );
            Ok(Some((
                landmarks.get(from)? + superior * proximal + anterior * mm(a) + lateral * mm(l),
                format!(
                    "{from} + {described}, {a:.1} anterior, {l:.1} lateral in R44a's humeral frame"
                ),
            )))
        }
        SiteFrame::Scapula => {
            let frame = frames
                .scapula
                .ok_or_else(|| error("a scapular site needs the ISB scapula frame"))?;
            let (f, u, share) = (
                needed(site.forward_mm, "forward_mm", "scapula")?,
                needed(site.up_mm, "up_mm", "scapula")?,
                needed(site.lateral_fraction, "lateral_fraction", "scapula")?,
            );
            let lateral = share * frame.width;
            Ok(Some((
                frame.aa
                    + frame.axes.column(0) * mm(f)
                    + frame.axes.column(1) * mm(u)
                    + frame.axes.column(2) * lateral,
                format!(
                    "AA + {f:.1} mm forward, {u:.1} up and {share:.3} of |AA - TS| ({:.1} mm; \
                     {:.1} mm here) lateral in the ISB scapula frame",
                    lateral * 1e3,
                    frame.width * 1e3
                ),
            )))
        }
        _ => Ok(None),
    }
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
/// area gives (the olecranon frame keeps its side of the bone). A site of a
/// `group` comes with the group's `shift` (its target less the mean of the
/// parts' carried attachments): the part's attachment is `carried` moved
/// by it, put on the bone.
pub fn place(
    site: &SiteSpec,
    frames: &SiteFrames,
    bone: &Bone,
    carried: &Vector3<f64>,
    shift: Option<&Vector3<f64>>,
) -> Result<Placed, BuildError> {
    let landmarks = frames.landmarks;
    let mm = |v: f64| v * 1e-3;
    match site.frame {
        SiteFrame::Humerus | SiteFrame::Scapula => {
            let (target, described) =
                target(site, frames)?.ok_or_else(|| error("a frame without a target"))?;
            let (wanted, how) = match (shift, &site.group) {
                (Some(shift), Some(group)) => (
                    carried + shift,
                    format!(
                        "; the group `{group}`'s parts moved together by {:.1} mm, so that their \
                         atlas attachments' mean lies there (the parts keep the atlas's spacing)",
                        shift.norm() * 1e3
                    ),
                ),
                (None, None) => (target, String::new()),
                _ => return Err(error("a group site needs its group's shift")),
            };
            let at = bone
                .closest(&wanted)
                .ok_or_else(|| error("the bone has no surface"))?;
            Ok(Placed {
                at,
                note: format!(
                    "{described}{how}, put on the bone's nearest point ({:.1} mm from that place)",
                    (at - wanted).norm() * 1e3
                ),
            })
        }
        SiteFrame::Head => {
            let head = frames
                .head
                .ok_or_else(|| error("a site on the head needs the head frame"))?;
            let clock = needed(site.clock_h, "clock_h", "head")?;
            let beyond = needed(site.beyond_margin_mm, "beyond_margin_mm", "head")?;
            let at = head.on_bone(bone, clock, mm(beyond))?;
            let (from_axis, _, _) = head.read(&at);
            Ok(Placed {
                at,
                note: format!(
                    "{clock:.2} h and {beyond:.2} mm beyond the articular margin ({:.1}°) in the \
                     head frame: {from_axis:.1}° from the articular axis, the outermost bone on the \
                     ray from the head's centre, {:.1} mm from it ({:+.1} mm off the head's sphere)",
                    head.margin_deg,
                    (at - head.centre).norm() * 1e3,
                    ((at - head.centre).norm() - head.radius) * 1e3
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

#[cfg(test)]
mod tests {
    use super::*;

    /// A frame about the origin with the axis along x, 12 o'clock along y
    /// and 3 o'clock along z.
    fn frame() -> HeadFrame {
        HeadFrame {
            centre: Vector3::zeros(),
            radius: 0.025,
            axis: Vector3::x(),
            twelve: Vector3::y(),
            three: Vector3::z(),
            margin_deg: 76.0,
            sector_margins_deg: [76.0; SECTORS],
            fitted_margin_deg: 76.0,
            inliers: 0,
            from_gh: 0.0,
        }
    }

    #[test]
    fn a_head_frame_direction_reads_back_as_its_clock_and_distance() {
        let head = frame();
        for (clock, beyond) in [(0.19, 0.00865), (3.53, 0.0134), (8.99, 0.0141), (10.0, 0.0)] {
            let point = head.centre + head.direction(clock, beyond) * 0.03;
            let (_, read_clock, read_beyond) = head.read(&point);
            assert!(
                (read_clock - clock).abs() < 1e-9,
                "{read_clock} against {clock}"
            );
            assert!(
                (read_beyond - beyond).abs() < 1e-12,
                "{read_beyond} against {beyond}"
            );
        }
        // 3 o'clock lies towards `three`, 12 towards `twelve`.
        assert!(head.direction(3.0, 0.0).z > 0.9);
        assert!(head.direction(0.0, 0.0).y > 0.9);
    }

    #[test]
    fn a_sphere_is_fitted_through_its_points() {
        let centre = Vector3::new(0.07, 1.31, 0.16);
        let points: Vec<(Vector3<f64>, f64)> = (0..200)
            .map(|i| {
                let a = f64::from(i) * 0.7;
                let b = (f64::from(i) * 0.37).sin() * 1.2;
                (
                    centre + Vector3::new(b.cos() * a.cos(), b.cos() * a.sin(), b.sin()) * 0.023,
                    1.0 + f64::from(i % 3),
                )
            })
            .collect();
        let Some((found, radius)) = fit_sphere(&points, &(centre + Vector3::x() * 0.01)) else {
            panic!("no sphere");
        };
        assert!((found - centre).norm() < 1e-9);
        assert!((radius - 0.023).abs() < 1e-9);
    }
}
