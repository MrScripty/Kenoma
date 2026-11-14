//! The inputs of the three-dimensional muscles (`models/arm/tissue.json`),
//! measured on the atlas's muscle surfaces.
//!
//! For each muscle named in the hand-written `models/arm/tissue-spec.toml`
//! this step writes the muscle's atlas surface in the model's world frame
//! and the vertices of that surface that lie on what the muscle is attached
//! to, found by the rule the line muscles' attachments use
//! ([`crate::muscles`]): the surface lies on a bone where it comes within
//! the contact reach of the bone's surface or is inside it; an attachment
//! by a tendon that runs along the bone is only the far end of that area.
//! It also writes the surfaces of the bones the muscles press on, and the
//! material constants with their sources.
//!
//! The bodies themselves are not built here. They are built from this file
//! when they are needed, at whatever lattice spacing is asked for
//! (`biomech_arm::tissue_arm`); the report written beside the file
//! (`tissue-report.md`) shows what that gives at one spacing.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

use biomech::geometry::mesh::TriangleMesh;
use biomech_arm::definition::ArmDefinition;
use biomech_arm::tissue_arm;
use biomech_arm::tissue_definition::{
    AttachedTo, AttachmentDefinition, Constant, SurfaceDefinition, TissueBoneDefinition,
    TissueConstants, TissueDefinition, TissueMuscleDefinition, TISSUE_SCHEMA,
};
use serde::Deserialize;

use crate::atlas::Atlas;
use crate::surface::{Bone, Surface};
use crate::{emit, read, BuildError};

/// Lattice spacing of the bodies described in the report, in metres.
const REPORT_SPACING: f64 = 0.005;

/// The hand-written specification of the tissue bodies.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct TissueSpec {
    contact_reach_mm: f64,
    tendon_end_mm: f64,
    constants: ConstantsSpec,
    bones: Vec<BoneSpec>,
    muscles: Vec<MuscleSpec>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ConstantsSpec {
    specific_tension: ConstantSpec,
    muscle_shear_modulus: ConstantSpec,
    muscle_bulk_modulus: ConstantSpec,
    tendon_shear_modulus: ConstantSpec,
    tendon_bulk_modulus: ConstantSpec,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ConstantSpec {
    value: f64,
    unit: String,
    kind: String,
    #[serde(default)]
    source: String,
    note: String,
}

impl ConstantSpec {
    fn constant(&self) -> Constant {
        Constant {
            value: self.value,
            unit: self.unit.clone(),
            kind: self.kind.clone(),
            source: self.source.clone(),
            note: self.note.clone(),
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct BoneSpec {
    name: String,
    file: String,
    body: String,
    obstacle: bool,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct MuscleSpec {
    name: String,
    surface: String,
    origin: EndSpec,
    insertion: EndSpec,
    /// Bones the surface is bound to wherever it lies on them, besides its
    /// two ends.
    #[serde(default)]
    held_on: Vec<String>,
    #[serde(default)]
    note: String,
}

/// Which part of the contact with a bone is the attachment.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum Region {
    /// The whole area in contact.
    #[default]
    Footprint,
    /// Only its far end.
    End,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct EndSpec {
    #[serde(default)]
    bone: Option<String>,
    /// The muscle this one joins, for an end that lies on another muscle.
    #[serde(default)]
    muscle: Option<String>,
    #[serde(default)]
    region: Region,
}

/// Rounds a coordinate to a tenth of a micrometre, far below the atlas's
/// own accuracy, so that the file is stable against rounding noise.
fn rounded(value: f64) -> f64 {
    (value * 1e7).round() / 1e7
}

fn surface_definition(mesh: &TriangleMesh) -> SurfaceDefinition {
    SurfaceDefinition {
        vertices: mesh
            .vertices()
            .iter()
            .map(|v| [rounded(v.x), rounded(v.y), rounded(v.z)])
            .collect(),
        triangles: mesh.triangles().to_vec(),
    }
}

/// A mesh with its coordinates rounded as they are written.
fn as_written(mesh: &TriangleMesh, owner: &str) -> Result<TriangleMesh, BuildError> {
    surface_definition(mesh)
        .mesh()
        .map_err(|error| BuildError::Atlas(format!("surface of `{owner}`: {error}")))
}

/// The largest connected part of a surface, as a mesh of its own.
fn main_part(surface: &Surface) -> Result<TriangleMesh, biomech::geometry::mesh::MeshError> {
    let mesh = &surface.mesh;
    let mut renumbered = vec![u32::MAX; mesh.vertices().len()];
    let mut vertices = Vec::new();
    for (index, vertex) in mesh.vertices().iter().enumerate() {
        if surface.is_main(index) {
            renumbered[index] = vertices.len() as u32;
            vertices.push(*vertex);
        }
    }
    let triangles = mesh
        .triangles()
        .iter()
        .filter(|corners| {
            corners
                .iter()
                .all(|&corner| surface.is_main(corner as usize))
        })
        .map(|corners| corners.map(|corner| renumbered[corner as usize]))
        .collect();
    TriangleMesh::new(vertices, triangles)
}

fn spec_error(muscle: &MuscleSpec, message: impl std::fmt::Display) -> BuildError {
    BuildError::Spec(format!("tissue muscle `{}`: {message}", muscle.name))
}

/// What a muscle's end lies on: the surface to test against, and how the
/// file names it.
struct Target<'a> {
    surface: &'a Bone,
    on: AttachedTo,
    name: &'a str,
}

/// Writes `value` as JSON with one entry per line, except that lists of
/// numbers, and lists of such lists, stay on one line: the file is then
/// readable where it describes things and compact where it holds surfaces.
fn write_json(value: &serde_json::Value, indent: usize, out: &mut String) {
    use serde_json::Value;
    let pad = |out: &mut String, level: usize| out.push_str(&"  ".repeat(level));
    let flat = |value: &Value| match value {
        Value::Array(items) => items.iter().all(Value::is_number),
        _ => false,
    };
    match value {
        Value::Object(entries) => {
            out.push_str("{\n");
            for (index, (key, entry)) in entries.iter().enumerate() {
                pad(out, indent + 1);
                out.push_str(&Value::String(key.clone()).to_string());
                out.push_str(": ");
                write_json(entry, indent + 1, out);
                if index + 1 < entries.len() {
                    out.push(',');
                }
                out.push('\n');
            }
            pad(out, indent);
            out.push('}');
        }
        Value::Array(items) if flat(value) || items.iter().all(flat) => {
            out.push_str(&value.to_string());
        }
        Value::Array(items) => {
            out.push_str("[\n");
            for (index, item) in items.iter().enumerate() {
                pad(out, indent + 1);
                write_json(item, indent + 1, out);
                if index + 1 < items.len() {
                    out.push(',');
                }
                out.push('\n');
            }
            pad(out, indent);
            out.push(']');
        }
        other => out.push_str(&other.to_string()),
    }
}

/// Builds the tissue definition and its report from the atlas and the
/// tissue specification, and writes them beside the arm definition (or,
/// with `check`, compares them with what is there).
pub fn build(
    atlas: &Atlas,
    arm_directory: &Path,
    arm: &ArmDefinition,
    check: bool,
) -> Result<(), BuildError> {
    let spec: TissueSpec = toml::from_str(&read(&arm_directory.join("tissue-spec.toml"))?)?;
    let reach = spec.contact_reach_mm * 1e-3;
    let tendon_end = spec.tendon_end_mm * 1e-3;

    let mut bones: BTreeMap<&str, (Bone, &BoneSpec)> = BTreeMap::new();
    let mut obstacles = Vec::new();
    for bone in &spec.bones {
        if !arm.bodies.iter().any(|body| body.name == bone.body) {
            return Err(BuildError::Spec(format!(
                "tissue bone `{}` names the body `{}`, which the arm does not have",
                bone.name, bone.body
            )));
        }
        let mesh = as_written(&atlas.mesh(&bone.file)?, &bone.name)?;
        if bone.obstacle {
            obstacles.push(TissueBoneDefinition {
                name: bone.name.clone(),
                body: bone.body.clone(),
                atlas_file: bone.file.clone(),
                surface: surface_definition(&mesh),
            });
        }
        bones.insert(&bone.name, (Bone::new(&bone.name, vec![mesh])?, bone));
    }

    // Every muscle's surface, also prepared as something another muscle can
    // lie on.
    let mut surfaces: Vec<Surface> = Vec::new();
    let mut as_targets: BTreeMap<&str, Bone> = BTreeMap::new();
    for muscle in &spec.muscles {
        if !arm.muscles.iter().any(|line| line.name == muscle.name) {
            return Err(spec_error(muscle, "the arm has no muscle of this name"));
        }
        // The line muscles count only the largest connected part of an atlas
        // surface as the muscle (the atlas's polygon reduction left specks
        // beside some surfaces); the body is built on that part alone.
        let whole = Surface::new(as_written(&atlas.mesh(&muscle.surface)?, &muscle.name)?);
        let mesh = main_part(&whole)
            .map_err(|error| BuildError::Atlas(format!("surface of `{}`: {error}", muscle.name)))?;
        as_targets.insert(&muscle.name, Bone::new(&muscle.name, vec![mesh.clone()])?);
        surfaces.push(Surface::new(mesh));
    }

    let mut muscles = Vec::new();
    let mut notes = Vec::new();
    for (muscle, surface) in spec.muscles.iter().zip(&surfaces) {
        let target = |end: &EndSpec, which: &str| -> Result<Target<'_>, BuildError> {
            match (&end.bone, &end.muscle) {
                (Some(name), None) => {
                    let (surface, bone) = bones
                        .get(name.as_str())
                        .ok_or_else(|| spec_error(muscle, format!("unknown bone `{name}`")))?;
                    Ok(Target {
                        surface,
                        on: AttachedTo::Bone {
                            bone: bone.name.clone(),
                            body: bone.body.clone(),
                        },
                        name: &bone.name,
                    })
                }
                (None, Some(name)) => {
                    let (key, surface) = as_targets
                        .get_key_value(name.as_str())
                        .filter(|_| name != &muscle.name)
                        .ok_or_else(|| spec_error(muscle, format!("unknown muscle `{name}`")))?;
                    Ok(Target {
                        surface,
                        on: AttachedTo::Muscle {
                            muscle: name.clone(),
                        },
                        name: key,
                    })
                }
                _ => Err(spec_error(
                    muscle,
                    format!("its {which} must name either a bone or a muscle"),
                )),
            }
        };
        let area_of = |vertices: &[usize]| vertices.iter().map(|&v| surface.area[v]).sum::<f64>();
        let indices = |vertices: &[usize]| vertices.iter().map(|&v| v as u32).collect();

        let from = target(&muscle.origin, "origin")?;
        if muscle.origin.region != Region::Footprint {
            return Err(spec_error(muscle, "an origin is always the whole area"));
        }
        let origin = surface.touching(from.surface, reach);
        if origin.is_empty() {
            return Err(spec_error(
                muscle,
                format!("its surface does not touch the {}", from.name),
            ));
        }
        let along = surface.distance_along_surface(&origin);

        let to = target(&muscle.insertion, "insertion")?;
        let touching: Vec<usize> = surface
            .touching(to.surface, reach)
            .into_iter()
            .filter(|&v| along[v].is_finite())
            .collect();
        let far = touching.iter().map(|&v| along[v]).fold(0.0, f64::max);
        let (insertion, rule): (Vec<usize>, String) = match muscle.insertion.region {
            Region::Footprint => (
                touching,
                format!(
                    "the whole area within {} mm of the {}",
                    spec.contact_reach_mm, to.name
                ),
            ),
            Region::End => (
                touching
                    .into_iter()
                    .filter(|&v| along[v] >= far - tendon_end)
                    .collect(),
                format!(
                    "the far {} mm (along the surface from the origin) of the area within {} mm \
                     of the {}",
                    spec.tendon_end_mm, spec.contact_reach_mm, to.name
                ),
            ),
        };
        if insertion.is_empty() {
            return Err(spec_error(
                muscle,
                format!("its surface does not touch the {}", to.name),
            ));
        }
        if let Some(&shared) = insertion.iter().find(|v| origin.contains(v)) {
            return Err(spec_error(
                muscle,
                format!("vertex {shared} lies on both its origin and its insertion"),
            ));
        }
        let mut held = Vec::new();
        let mut held_note = String::new();
        for name in &muscle.held_on {
            let (bone_surface, bone) = bones
                .get(name.as_str())
                .ok_or_else(|| spec_error(muscle, format!("unknown bone `{name}`")))?;
            let vertices: Vec<usize> = surface
                .touching(bone_surface, reach)
                .into_iter()
                .filter(|v| !origin.contains(v) && !insertion.contains(v))
                .collect();
            if vertices.is_empty() {
                return Err(spec_error(
                    muscle,
                    format!("its surface does not touch the {name}"),
                ));
            }
            let _ = write!(
                held_note,
                " Also bound where it lies on the {name}: {} vertices, {:.1} cm².",
                vertices.len(),
                area_of(&vertices) * 1e4
            );
            held.push(AttachmentDefinition {
                on: AttachedTo::Bone {
                    bone: bone.name.clone(),
                    body: bone.body.clone(),
                },
                vertices: indices(&vertices),
                area: rounded(area_of(&vertices)),
                rule: format!(
                    "the whole area within {} mm of the {name}, less the muscle's two ends",
                    spec.contact_reach_mm
                ),
            });
        }
        let volume = surface.mesh.signed_volume();
        notes.push(format!(
            "**{}** — atlas surface {}: {} vertices, {} triangles, volume {:.1} cm³, area {:.1} \
             cm²; origin: {} vertices, {:.1} cm² on the {}; insertion: {} vertices, {:.1} cm² on \
             the {} ({}).{}{}",
            muscle.name,
            muscle.surface,
            surface.mesh.vertices().len(),
            surface.mesh.triangles().len(),
            volume * 1e6,
            surface.mesh.surface_area() * 1e4,
            origin.len(),
            area_of(&origin) * 1e4,
            from.name,
            insertion.len(),
            area_of(&insertion) * 1e4,
            to.name,
            match muscle.insertion.region {
                Region::Footprint => "whole contact area",
                Region::End => "far end of the contact area",
            },
            held_note,
            if muscle.note.is_empty() {
                String::new()
            } else {
                format!(" {}", muscle.note)
            }
        ));
        muscles.push(TissueMuscleDefinition {
            name: muscle.name.clone(),
            atlas_file: muscle.surface.clone(),
            volume: rounded(volume * 1e3) / 1e3,
            surface: surface_definition(&surface.mesh),
            origin: AttachmentDefinition {
                on: from.on,
                vertices: indices(&origin),
                area: rounded(area_of(&origin)),
                rule: format!(
                    "the whole area within {} mm of the {}",
                    spec.contact_reach_mm, from.name
                ),
            },
            insertion: AttachmentDefinition {
                on: to.on,
                vertices: indices(&insertion),
                area: rounded(area_of(&insertion)),
                rule,
            },
            held,
        });
    }

    let constants = &spec.constants;
    let definition = TissueDefinition {
        schema: TISSUE_SCHEMA,
        arm: arm.name.clone(),
        contact_reach: reach,
        constants: TissueConstants {
            specific_tension: constants.specific_tension.constant(),
            muscle_shear_modulus: constants.muscle_shear_modulus.constant(),
            muscle_bulk_modulus: constants.muscle_bulk_modulus.constant(),
            tendon_shear_modulus: constants.tendon_shear_modulus.constant(),
            tendon_bulk_modulus: constants.tendon_bulk_modulus.constant(),
        },
        muscles,
        bones: obstacles,
    };
    // The definition must pass the reader's checks before it is written.
    definition
        .check()
        .map_err(|error| BuildError::Spec(format!("the tissue definition: {error}")))?;

    let value = serde_json::to_value(&definition).map_err(BuildError::Serialize)?;
    let mut json = String::new();
    write_json(&value, 0, &mut json);
    json.push('\n');

    let mut report = String::from(
        "# Tissue bodies build report\n\nWritten by `cargo run -p arm_builder`. Do not edit.\n\n\
         ## Surfaces and attachments\n\n",
    );
    for note in &notes {
        report.push_str("- ");
        report.push_str(note);
        report.push('\n');
    }
    report.push_str("\n## Obstacles\n\n");
    for bone in &definition.bones {
        let _ = writeln!(
            report,
            "- **{}** — atlas surface {}, carried by the body `{}`: {} vertices, {} triangles.",
            bone.name,
            bone.atlas_file,
            bone.body,
            bone.surface.vertices.len(),
            bone.surface.triangles.len()
        );
    }
    report.push_str(
        &tissue_arm::body_report(arm, &definition, REPORT_SPACING)
            .map_err(|error| BuildError::Spec(format!("the tissue bodies: {error}")))?,
    );
    emit(&arm_directory.join("tissue.json"), &json, check)?;
    emit(&arm_directory.join("tissue-report.md"), &report, check)?;
    if !check {
        println!("tissue.json: {} bytes", json.len());
    }
    Ok(())
}
