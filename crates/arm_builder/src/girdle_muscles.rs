//! The shoulder girdle's own muscles (shoulder round 2,
//! `reports/shoulder-round2.md`): trapezius in its three parts, serratus
//! anterior in three, the two rhomboids, levator scapulae and pectoralis
//! minor, each a line from the thorax to the collar bone or the shoulder
//! blade measured on its atlas surface.
//!
//! - **Origin**: the area-weighted centre of the part of the muscle's
//!   surface that lies on the named trunk bones (within the builder's
//!   contact reach), together with, where asked, the part within a stated
//!   distance of the body's midline (the nuchal and supraspinous ligaments,
//!   which the atlas does not draw). Where asked, only the far end of that
//!   area counts: the vertices within a stated distance of the one furthest
//!   from the insertion (the digitations of serratus anterior, whose
//!   surface lies on every rib it crosses).
//! - **Insertion**: the centre of the part of the surface on the clavicle or
//!   the scapula, where asked only between two heights of the scapula
//!   (fractions of its height from the inferior angle).
//! - **Path**: a straight line; a muscle that lies on the rib cage passes
//!   round the scapulothoracic gliding surface's horizontal section at its
//!   level, an elliptic cylinder (shoulder round 3, `scapulothoracic.rs`;
//!   round 2 used a circle fitted to the right ribs' vertices there).
//! - **Peak force**: specific tension times volume over optimal fibre length,
//!   the rule of every other muscle; a muscle drawn as one surface and
//!   modelled in parts gives each part its stated share of the volume.
//! - **Tendon slack length**: the fibres at the stated fraction of optimal
//!   length at the middle of the path's range of length over the shoulder's
//!   ranges with the girdle moving (`[operating.middle]`), or, where the
//!   operating length was measured with the arm at the side (serratus
//!   anterior, `kleinbreteler1996`'s sarcomere lengths; shoulder round 4),
//!   in the reference pose with the girdle at rest.
//! - **Measured origins** (shoulder round 4): where the atlas surface's
//!   contact centre disagrees with a measured attachment mapped onto the
//!   atlas thorax, the measured one is used (`origin.measured`), and the
//!   atlas centre is recorded in the provenance.

use biomech::geometry::bvh::Bvh;
use biomech::geometry::mesh::TriangleMesh;
use biomech::model::Tendon;
use biomech_arm::definition::{
    ArmDefinition, MuscleDefinition, PointDefinition, Provenance, Surface as WrapSurface,
    WrapDefinition,
};
use biomech_arm::{Arm, Girdle, SHORTEST_TENDON};
use nalgebra::{DVector, Matrix3, Vector3};
use serde::Deserialize;

use crate::atlas::Atlas;
use crate::skeleton::round;
use crate::spec::{FibreSpec, Spec};
use crate::surface::{Bone, Surface};
use crate::BuildError;

/// Where a girdle muscle arises.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GirdleOriginSpec {
    /// Atlas files of the trunk bones it arises from.
    pub files: Vec<String>,
    /// Also the part of the surface within this distance of the body's
    /// midline, in millimetres.
    #[serde(default)]
    pub midline_mm: Option<f64>,
    /// Only the part of the origin area within this distance of its vertex
    /// furthest from the insertion, in millimetres.
    #[serde(default)]
    pub far_end_mm: Option<f64>,
    /// Shoulder round 4: a measured attachment mapped onto the atlas thorax,
    /// in place of the centre of the surface's contact area.
    #[serde(default)]
    pub measured: Option<MeasuredOrigin>,
}

/// A measured attachment, mapped onto the atlas thorax.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MeasuredOrigin {
    /// World position (metres; x forward, y up, z right).
    pub at: [f64; 3],
    /// Registry id of the measurement.
    pub source: String,
    pub note: String,
}

/// Where a girdle muscle inserts.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GirdleInsertionSpec {
    /// `scapula` or `clavicle`.
    pub bone: String,
    /// Only between these heights of the scapula, as fractions of its
    /// height from the inferior angle (0) to its highest point (1).
    #[serde(default)]
    pub height: Option<[f64; 2]>,
    /// Shoulder round 6: a measured attachment mapped onto the atlas
    /// scapula, in place of the centre of the surface's contact area. The
    /// origin is still chosen from the atlas contact (`far_end_mm`).
    #[serde(default)]
    pub measured: Option<MeasuredOrigin>,
}

/// One of the girdle's muscles, or one part of one.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GirdleMuscleSpec {
    pub name: String,
    /// Atlas file of the muscle's surface.
    pub mesh: String,
    /// The share of the surface's volume this part stands for.
    #[serde(default = "whole")]
    pub share: f64,
    #[serde(default)]
    pub share_note: Option<String>,
    pub origin: GirdleOriginSpec,
    pub insertion: GirdleInsertionSpec,
    /// Whether the path passes round the rib cage.
    #[serde(default)]
    pub on_ribs: bool,
    pub fibres: FibreSpec,
    /// The share of the muscle-tendon length that is fibre in the model the
    /// fibre length comes from; where the stated fibre length is longer than
    /// this share of the atlas path's middle length, the fibre takes that
    /// share instead (as teres major's fibres are bounded by the muscle).
    #[serde(default)]
    pub fibre_share_of_path: Option<f64>,
    /// Name of the entry of `[operating]` that fixes the tendon slack length;
    /// it must state the middle of the range.
    pub operating: String,
    pub tendon: String,
    pub note: String,
}

fn whole() -> f64 {
    1.0
}

/// What the girdle's builder knows that its muscles need.
pub struct GirdleFrame<'a> {
    /// Columns: the thorax's forward, up and right axes.
    pub thorax: &'a Matrix3<f64>,
    /// The incisura jugularis, on the thorax's midline.
    pub ij: Vector3<f64>,
    pub scapula: &'a TriangleMesh,
    pub clavicle: &'a TriangleMesh,
    /// The right ribs the scapula lies over.
    pub ribs: &'a [String],
    /// The scapulothoracic gliding surface fitted to them.
    pub gliding: &'a crate::scapulothoracic::Gliding,
}

fn mm(v: f64) -> String {
    format!("{:.1} mm", v * 1e3)
}

fn mm_point(v: &Vector3<f64>) -> String {
    format!("({:.1}, {:.1}, {:.1}) mm", v.x * 1e3, v.y * 1e3, v.z * 1e3)
}

fn list(v: &Vector3<f64>) -> [f64; 3] {
    [round(v.x), round(v.y), round(v.z)]
}

/// Builds the girdle's muscles. `moving` is the arm definition whose
/// girdle these muscles are added to; it is assembled with the girdle
/// moving to set each tendon slack length.
pub fn build(
    atlas: &Atlas,
    spec: &Spec,
    muscles: &[GirdleMuscleSpec],
    frame: &GirdleFrame<'_>,
    moving: &ArmDefinition,
) -> Result<(Vec<MuscleDefinition>, Vec<String>), BuildError> {
    let reach = spec.contact_reach_mm * 1e-3;
    let up = frame.thorax.column(1).into_owned();
    let mut rib_meshes = Vec::new();
    for file in frame.ribs {
        rib_meshes.push(atlas.mesh(file)?);
    }
    let (mut rib_vertices, mut rib_triangles) = (Vec::new(), Vec::new());
    for mesh in &rib_meshes {
        let offset = rib_vertices.len() as u32;
        rib_vertices.extend_from_slice(mesh.vertices());
        rib_triangles.extend(mesh.triangles().iter().map(|t| t.map(|i| i + offset)));
    }
    let rib_mesh = TriangleMesh::new(rib_vertices.clone(), rib_triangles)
        .map_err(|e| BuildError::Atlas(format!("{e:?}")))?;
    let rib_tree = Bvh::build(&rib_mesh).map_err(|e| BuildError::Atlas(format!("{e:?}")))?;
    let scapula = Bone::new("scapula", vec![frame.scapula.clone()])?;
    let clavicle = Bone::new("clavicle", vec![frame.clavicle.clone()])?;
    let (bottom, top) = frame
        .scapula
        .vertices()
        .iter()
        .map(|v| v.y)
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), y| {
            (lo.min(y), hi.max(y))
        });
    let mut built = Vec::new();
    let mut notes = Vec::new();
    for muscle in muscles {
        let error = |message: String| {
            BuildError::Spec(format!("girdle muscle `{}`: {message}", muscle.name))
        };
        let surface = Surface::new(atlas.mesh(&muscle.mesh)?);
        let vertices = surface.mesh.vertices();

        // Insertion.
        let (insertion_bone, body) = match muscle.insertion.bone.as_str() {
            "scapula" => (&scapula, "scapula"),
            "clavicle" => (&clavicle, "clavicle"),
            other => return Err(error(format!("unknown insertion bone `{other}`"))),
        };
        let mut inserting = touching_any(&surface, insertion_bone, reach);
        if let Some([low, high]) = muscle.insertion.height {
            inserting.retain(|&v| {
                let h = (vertices[v].y - bottom) / (top - bottom);
                (low..=high).contains(&h)
            });
        }
        let mut insertion = surface
            .centre_of(&inserting)
            .ok_or_else(|| error("its surface does not touch its insertion bone".into()))?;
        let insertion_area: f64 = inserting.iter().map(|&v| surface.area[v]).sum();

        // Origin.
        // Each named bone's part of the origin; with `far_end_mm`, only the
        // part of each furthest from the insertion (one digitation a rib).
        let mut arising: Vec<usize> = Vec::new();
        for file in &muscle.origin.files {
            let bone = Bone::new(file, vec![atlas.mesh(file)?])?;
            let mut on_bone = touching_any(&surface, &bone, reach);
            on_bone.retain(|v| !inserting.contains(v));
            if let Some(far) = muscle.origin.far_end_mm {
                let furthest = on_bone
                    .iter()
                    .map(|&v| (vertices[v] - insertion).norm())
                    .fold(0.0, f64::max);
                on_bone.retain(|&v| (vertices[v] - insertion).norm() >= furthest - far * 1e-3);
            }
            arising.extend(on_bone);
        }
        if let Some(width) = muscle.origin.midline_mm {
            for (index, vertex) in vertices.iter().enumerate() {
                if vertex.z.abs() <= width * 1e-3 {
                    arising.push(index);
                }
            }
            arising.sort_unstable();
            arising.dedup();
        }
        // Not the vertices that are also the insertion's.
        arising.retain(|v| !inserting.contains(v));
        let mut origin = surface
            .centre_of(&arising)
            .ok_or_else(|| error("its surface does not touch its origin".into()))?;
        let origin_area: f64 = arising.iter().map(|&v| surface.area[v]).sum();
        // Shoulder round 4: research beats the atlas where they disagree.
        let atlas_origin = origin;
        if let Some(measured) = &muscle.origin.measured {
            origin = Vector3::from(measured.at);
        }
        let atlas_insertion = insertion;
        if let Some(measured) = &muscle.insertion.measured {
            insertion = Vector3::from(measured.at);
        }

        // The rib cage at the muscle's level: a circle fitted to the right
        // ribs in the thorax's horizontal plane.
        let mut wraps = Vec::new();
        let mut path_note = "a straight line".to_string();
        if muscle.on_ribs {
            // The gliding surface's section at the muscle's level, shrunk
            // where needed so that both ends lie outside it (0.98 of the
            // least of 1 and each end's elliptic radius, the rule of the
            // other wrapping surfaces).
            let level = (origin + insertion) / 2.0;
            let (centre, forward, right) = frame
                .gliding
                .section(&level)
                .ok_or_else(|| error("the gliding surface does not reach its level".into()))?;
            let (ahead, side) = (
                frame.thorax.column(0).into_owned(),
                frame.thorax.column(2).into_owned(),
            );
            let elliptic = |p: &Vector3<f64>| {
                let r = p - centre;
                (r.dot(&ahead) / forward).hypot(r.dot(&side) / right)
            };
            // The centre of a band of digitations over several curved ribs
            // lies inside the cage: the origin is put on the surface,
            // straight out from its axis at the same height (derived).
            let before = elliptic(&origin);
            let mut moved = 0.0;
            if before < 1.0 {
                let r = origin - centre;
                let along = up * up.dot(&r);
                let placed = centre + along + (r - along) / before;
                moved = (placed - origin).norm();
                origin = placed;
            }
            let shrink = 0.98 * 1.0_f64.min(elliptic(&origin)).min(elliptic(&insertion));
            path_note = format!(
                "round the scapulothoracic gliding surface's horizontal section at its level, an \
                 elliptic cylinder of semi-axes {} forward and {} right ({} and {} at that \
                 height, times {shrink:.3}: 0.98 of the least of 1 and the two ends' elliptic \
                 radii); the origin's centre, {before:.3} of the way out to the surface, is \
                 moved {} out onto it",
                mm(forward * shrink),
                mm(right * shrink),
                mm(forward),
                mm(right),
                mm(moved)
            );
            wraps.push(WrapDefinition {
                after_point: 0,
                body: "thorax".into(),
                surface: WrapSurface::EllipticCylinder {
                    point: list(&centre),
                    axis: list(&up),
                    major: list(&ahead),
                    radii: [round(forward * shrink), round(right * shrink)],
                },
            });
        }

        // Peak force.
        let fibres = &muscle.fibres;
        let volume = surface.mesh.signed_volume().abs() * muscle.share;
        let tendon = spec
            .tendons
            .get(&muscle.tendon)
            .ok_or_else(|| error(format!("no tendon entry `{}`", muscle.tendon)))?;
        let operating = spec
            .operating
            .get(&muscle.operating)
            .ok_or_else(|| error(format!("no operating entry `{}`", muscle.operating)))?;
        // The fibres' stated length: at the middle of the path's range, or
        // (shoulder round 4) measured with the arm at the side, the
        // reference pose with the girdle at rest.
        let (norm, at_rest) = match (operating.middle_of_range, operating.norm_fibre_length) {
            (Some(norm), None) => (norm, false),
            (None, Some(norm)) if operating.pose_deg.is_empty() => (norm, true),
            _ => {
                return Err(error(
                    "its operating entry must state the middle of the range, or a length at \
                     the reference pose"
                        .into(),
                ))
            }
        };
        let mut definition = MuscleDefinition {
            parts: Vec::new(),
            slack_end: None,
            name: muscle.name.clone(),
            peak_force: 1.0,
            optimal_fibre_length: fibres.optimal_fibre_length_m,
            tendon_slack_length: 1.0,
            pennation: round(fibres.pennation_deg.to_radians()),
            tendon_strain_at_peak_force: tendon.strain_at_peak_force,
            points: vec![
                PointDefinition {
                    body: "thorax".into(),
                    at: list(&origin),
                },
                PointDefinition {
                    body: body.into(),
                    at: list(&insertion),
                },
            ],
            wraps,
            provenance: Vec::new(),
        };

        // Tendon slack length: the fibres at `norm` of optimal length at the
        // middle of the path's range over the shoulder's ranges, or at rest.
        let mut trial = moving.clone();
        if let Some(girdle) = &mut trial.girdle {
            girdle.muscles = vec![definition.clone()];
        }
        let arm = Arm::assemble_with(trial, Tendon::Rigid, Girdle::Rhythm)?;
        let index = arm
            .muscle(&muscle.name)
            .ok_or_else(|| error("not in the assembled arm".into()))?;
        let path = &arm.model.muscles()[index].path;
        let shoulder: Vec<usize> = [
            &"shoulder_flexion",
            &"shoulder_abduction",
            &"shoulder_rotation",
        ]
        .iter()
        .filter_map(|name| arm.coordinate(name))
        .collect();
        let (mut shortest, mut longest) = (f64::INFINITY, 0.0_f64);
        let mut deepest = 0.0_f64;
        for q in grid(&arm, &shoulder) {
            let state = path
                .state(arm.model.skeleton(), &q)
                .map_err(|e| error(e.to_string()))?;
            shortest = shortest.min(state.length);
            longest = longest.max(state.length);
            for pair in state.points.windows(2) {
                for k in 0..=4 {
                    let p = pair[0] + (pair[1] - pair[0]) * (f64::from(k) / 4.0);
                    deepest = deepest.max(-rib_side(&rib_tree, frame, &p));
                }
            }
        }
        let middle = (shortest + longest) / 2.0;
        let rest = path
            .state(arm.model.skeleton(), &arm.reference_pose())
            .map_err(|e| error(e.to_string()))?
            .length;
        // A fibre measured in another body may be longer than this path
        // allows: then it takes the measured model's share of the path.
        let (optimal, bounded) = match muscle.fibre_share_of_path {
            Some(share) if share * middle < fibres.optimal_fibre_length_m => (share * middle, true),
            _ => (fibres.optimal_fibre_length_m, false),
        };
        let peak_force = spec.specific_tension.pa * volume / optimal;
        definition.peak_force = round(peak_force);
        definition.optimal_fibre_length = round(optimal);
        let fibre = norm * optimal;
        let height = optimal * fibres.pennation_deg.to_radians().sin();
        let fixed_at = if at_rest { rest } else { middle };
        let unclamped = fixed_at - (fibre * fibre - height * height).max(0.0).sqrt();
        // A length measured at the side that the path cannot give is an
        // error, not a silently shorter fibre.
        if at_rest && unclamped < SHORTEST_TENDON {
            return Err(error(format!(
                "its path is {:.1} mm long at the side, too short for fibres at {norm} of optimal \
                 length and the shortest tendon",
                rest * 1e3
            )));
        }
        let slack = unclamped.max(SHORTEST_TENDON);
        definition.tendon_slack_length = round(slack);
        // The fibres' range over the shoulder's ranges (rigid tendon).
        let normalised = |length: f64| (length - slack).hypot(height) / optimal;
        let (low, high, at_side) = (normalised(shortest), normalised(longest), normalised(rest));
        let fibre_note = if bounded {
            format!(
                "{} Bounded by the atlas path: {:.1} cm is longer than {} of the path's middle \
                 length {:.1} mm, the share of the muscle-tendon length that is fibre in the \
                 measured model's elements, so the optimal fibre length is {:.1} cm (derived).",
                fibres.locator,
                fibres.optimal_fibre_length_m * 1e2,
                muscle.fibre_share_of_path.unwrap_or(1.0),
                middle * 1e3,
                optimal * 1e2
            )
        } else {
            fibres.locator.clone()
        };
        definition.provenance = vec![
            Provenance {
                of: "path".into(),
                kind: "derived".into(),
                source: "bodyparts3d-2009".into(),
                note: format!(
                    "{} From the centre of {:.1} cm² of the atlas surface {} on its origin \
                     ({}) to the centre of {:.1} cm² on the {}{}; {path_note}. {}",
                    muscle.note,
                    origin_area * 1e4,
                    muscle.mesh,
                    origin_rule(&muscle.origin),
                    insertion_area * 1e4,
                    muscle.insertion.bone,
                    muscle
                        .insertion
                        .height
                        .map_or(String::new(), |[a, b]| format!(
                            " between {a} and {b} of the scapula's height from its inferior angle"
                        )),
                    muscle.share_note.clone().unwrap_or_default()
                ),
            },
            Provenance {
                of: "optimal_fibre_length".into(),
                kind: "measured".into(),
                source: fibres.source.clone(),
                note: fibre_note,
            },
            Provenance {
                of: "peak_force".into(),
                kind: "derived".into(),
                source: spec.specific_tension.source.clone(),
                note: format!(
                    "Specific tension {} N/cm² times the cross-section, the volume the atlas \
                     surface {} encloses ({:.1} cm³{}) over the optimal fibre length.",
                    spec.specific_tension.pa * 1e-4,
                    muscle.mesh,
                    volume * 1e6,
                    if muscle.share < 1.0 {
                        format!(", {:.3} of the whole surface's", muscle.share)
                    } else {
                        String::new()
                    }
                ),
            },
            Provenance {
                of: "tendon_slack_length".into(),
                kind: operating.kind.clone(),
                source: operating.source.clone(),
                note: if at_rest {
                    format!(
                        "The path is {:.1} to {:.1} mm long over the shoulder's ranges with the \
                         girdle moving and {:.1} mm with the arm at the side; that length less \
                         the fibres at {norm} of optimal length. {} The fibres then run {low:.2} \
                         to {high:.2} of optimal over the ranges (rigid tendon).",
                        shortest * 1e3,
                        longest * 1e3,
                        rest * 1e3,
                        operating.note
                    )
                } else {
                    format!(
                        "The path is {:.1} to {:.1} mm long over the shoulder's ranges with the \
                         girdle moving; the middle of that range less the fibres at {norm} of \
                         optimal length.",
                        shortest * 1e3,
                        longest * 1e3
                    )
                },
            },
        ];
        if let Some(measured) = &muscle.insertion.measured {
            definition.provenance.push(Provenance {
                of: "path: insertion".into(),
                kind: "measured".into(),
                source: measured.source.clone(),
                note: format!(
                    "{} The atlas surface's contact centre, which it replaces, lay {:.1} mm away \
                     ({}).",
                    measured.note,
                    (atlas_insertion - insertion).norm() * 1e3,
                    mm_point(&atlas_insertion)
                ),
            });
        }
        if let Some(measured) = &muscle.origin.measured {
            definition.provenance.push(Provenance {
                of: "path: origin".into(),
                kind: "measured".into(),
                source: measured.source.clone(),
                note: format!(
                    "{} The atlas surface's contact centre, which it replaces, lay {:.1} mm away \
                     ({}).",
                    measured.note,
                    (atlas_origin - origin).norm() * 1e3,
                    mm_point(&atlas_origin)
                ),
            });
        }
        notes.push(format!(
            "{}: origin {:.1} cm², insertion {:.1} cm², {:.1} cm³, peak force {:.0} N, path {:.1} \
             to {:.1} mm ({:.1} mm at the side), tendon {:.1} mm, fibres {low:.2} to {high:.2} of \
             optimal ({at_side:.2} at the side), deepest inside the rib cage over the shoulder's \
             ranges {}",
            muscle.name,
            origin_area * 1e4,
            insertion_area * 1e4,
            volume * 1e6,
            peak_force,
            shortest * 1e3,
            longest * 1e3,
            rest * 1e3,
            slack * 1e3,
            mm(deepest)
        ));
        built.push(definition);
    }
    Ok((built, notes))
}

/// The vertices of every part of the surface within `reach` of the bone or
/// inside it. Unlike [`Surface::touching`] this keeps the parts not joined
/// to the largest: the atlas draws serratus anterior's digitations as
/// separate pieces.
fn touching_any(surface: &Surface, bone: &Bone, reach: f64) -> Vec<usize> {
    surface
        .mesh
        .vertices()
        .iter()
        .enumerate()
        .filter(|(_, vertex)| bone.signed_distance(vertex) <= reach)
        .map(|(index, _)| index)
        .collect()
}

fn origin_rule(origin: &GirdleOriginSpec) -> String {
    let mut parts = Vec::new();
    if !origin.files.is_empty() {
        parts.push(format!("the surface on {}", origin.files.join(", ")));
    }
    if let Some(width) = origin.midline_mm {
        parts.push(format!("within {width} mm of the midline"));
    }
    let mut rule = parts.join(" and ");
    if let Some(far) = origin.far_end_mm {
        rule.push_str(&format!(
            ", on each bone only its {far} mm furthest from the insertion"
        ));
    }
    rule
}

/// Poses over the shoulder's three ranges, nine values each, the other
/// coordinates at the reference pose.
fn grid(arm: &Arm, shoulder: &[usize]) -> Vec<DVector<f64>> {
    let mut poses = vec![arm.reference_pose()];
    for &coordinate in shoulder {
        let [low, high] = arm.coordinates[coordinate].range;
        poses = poses
            .iter()
            .flat_map(|pose| {
                (0..=8).map(move |step| {
                    let mut next = pose.clone();
                    next[coordinate] = low + (high - low) * f64::from(step) / 8.0;
                    next
                })
            })
            .collect();
    }
    poses
}

/// Signed distance of `point` from the nearest rib vertex, negative when it
/// lies on the side of that vertex towards the thorax's long axis through
/// the incisura jugularis (inside the rib cage).
fn rib_side(ribs: &Bvh, frame: &GirdleFrame<'_>, point: &Vector3<f64>) -> f64 {
    let near = ribs.closest_point(point).point;
    // Above the cage (the neck), the nearest rib is below, not beside.
    if (point - near).dot(&frame.thorax.column(1).into_owned()) > (point - near).norm() * 0.7 {
        return f64::INFINITY;
    }
    let up = frame.thorax.column(1).into_owned();
    let out = near - frame.ij;
    let radial = (out - up * up.dot(&out)).normalize();
    let distance = (point - near).norm();
    if (point - near).dot(&radial) < 0.0 {
        -distance
    } else {
        distance
    }
}
