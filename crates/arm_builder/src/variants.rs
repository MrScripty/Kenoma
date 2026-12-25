//! Variants of the model (tissue round 12): changes measured against the
//! committed model before the owner adopts them.
//!
//! `models/arm/variants.toml` lists each variant: fibre entries of
//! `spec.toml` it replaces, and options of `tissue-spec.toml` it turns on.
//! `cargo run -p arm_builder -- --variants` builds each into
//! `models/arm/variants/<name>/`: its `arm.json` and `build-report.md`,
//! and, when it turns on a tissue option, its `tissue.json` and
//! `tissue-report.md`. A variant without tissue options uses the committed
//! `tissue.json`. The tests read a variant when `KENOMA_VARIANT` names it
//! (`crates/biomech_arm/tests/common/variant.rs`). The directory is not
//! committed: it is rebuilt from the two specifications.

use std::path::Path;

use biomech::model::Tendon;
use biomech_arm::Arm;
use serde::Deserialize;

use crate::atlas::Atlas;
use crate::{read, spec, tissue, BuildError};

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct VariantsFile {
    variants: Vec<Variant>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Variant {
    name: String,
    note: String,
    /// Fibre entries of `spec.toml` replaced.
    #[serde(default)]
    fibres: Vec<FibreChange>,
    /// Options of `tissue-spec.toml` turned on.
    #[serde(default)]
    tissue: Vec<String>,
    /// Build the variant's own `tissue.json` from its arm even with no
    /// tissue option on (round P17): the shapes made free of overlap depend
    /// on the line muscles' fibre lengths, so a variant that restores an
    /// earlier fibre length restores the earlier tissue only so.
    #[serde(default)]
    own_tissue: bool,
    /// Size entries of `spec.toml` replaced (tissue round 14): the line
    /// muscles' volume factors. A variant's own `tissue.json` scales the
    /// tissue bodies' surfaces by the same factors, as the committed tissue
    /// does since the owner's ruling of 2026-11-19.
    #[serde(default)]
    sizes: Vec<SizeChange>,
    /// Build the variant's own `tissue.json` with the tissue bodies at the
    /// atlas's sizes, unscaled: the committed tissue before the owner's
    /// ruling of 2026-11-19 (variant `sizes-atlas`).
    #[serde(default)]
    atlas_sizes: bool,
    /// Hand H2g: moment arms of `[[hand.intrinsics]]` entries replaced, by
    /// joint (the entry's other moment arms kept).
    #[serde(default)]
    hand_arms: Vec<HandArmChange>,
    /// Joint round 20: the carpal seating file (`[carpus] seating` of
    /// `spec.toml`) replaced, from the repository root. The atlas is seated
    /// again from it, so every surface measured on the wrist and the hand
    /// follows; the file must record the same ulna as the committed one.
    #[serde(default)]
    carpus_seating: Option<String>,
    /// Carpus round 6: whether the pisiform turns by its measured coupling
    /// (`[carpus] pisiform_coupling` of `spec.toml`) or rides on the
    /// proximal row. Unset keeps `spec.toml`'s choice (measured since
    /// carpus round 7), so `false` measures the old row rule.
    #[serde(default)]
    pisiform_measured: Option<bool>,
    /// Carpus round 7: whether flexor carpi ulnaris's continuation beyond
    /// the pisiform goes slack below its neutral span (`[carpus]
    /// pisiform_ligament_slack`); unset keeps `spec.toml`'s choice.
    #[serde(default)]
    pisiform_ligament_slack: Option<bool>,
    /// Own-mesh stage 3: build on the measured mean bones whose stage-3
    /// files are in this directory (from the repository root), with the
    /// atlas ulna's corrections off (`crate::mean_bones`). The variant then
    /// also writes the real elbow's files, the drawn ulna, the nerves, the
    /// deep veins and the seated elbow's contact files on those bones.
    #[serde(default)]
    bones: Option<String>,
    /// Joint round J28: build on the atlas ulna with its shaft turned to the
    /// measured angle (`[ulna_shape]` of `spec.toml` turned on,
    /// `crate::ulna_shape`); the variant then writes the same files as one on
    /// the mean bones.
    #[serde(default)]
    ulna_shape: bool,
    /// Own-mesh stage 6: a path past an end of a bone's shaft wrap passes
    /// over the end's rim (`[shaft_rims]` of `spec.toml` turned on).
    #[serde(default)]
    shaft_rims: bool,
    /// Elbow round E4: staged muscles of `spec.toml` (`staged`) built in
    /// this variant.
    #[serde(default)]
    muscles: Vec<String>,
    /// Own-mesh stage 7: the stages of `[shoulder_sites]` of `spec.toml`
    /// turned on (the shoulder's measured sites and the capsule's humeral
    /// ends).
    #[serde(default)]
    shoulder_sites: Vec<String>,
    /// Own-mesh stage 8: on the mean bones, the humeral head's sphere
    /// re-fitted on the mean humerus (`[bone_geometry] refit_head`).
    #[serde(default)]
    refit_head: bool,
    /// Capsule round C1: the capsule membrane acts in place of the lines it
    /// replaces (`[girdle.capsule_membrane] on` of `spec.toml` turned on).
    #[serde(default)]
    capsule_membrane: bool,
    /// Capsule round C2: the fibre-reinforced membrane acts in place of the
    /// lines it replaces (`[girdle.capsule_membrane.fibre] on` turned on).
    #[serde(default)]
    capsule_fibre_membrane: bool,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct HandArmChange {
    muscle: String,
    arms_mm: std::collections::BTreeMap<String, f64>,
    source: String,
    locator: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct SizeChange {
    muscle: String,
    volume_factor: f64,
    source: String,
    locator: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct FibreChange {
    muscle: String,
    optimal_fibre_length_m: f64,
    source: String,
    locator: String,
}

/// Builds every variant of `models/arm/variants.toml`.
pub fn build(atlas: &Atlas, root: &Path, arm_directory: &Path) -> Result<(), BuildError> {
    let file: VariantsFile = toml::from_str(&read(&arm_directory.join("variants.toml"))?)?;
    // `KENOMA_VARIANTS` (names separated by commas) builds only those.
    let only: Option<Vec<String>> = std::env::var("KENOMA_VARIANTS").ok().map(|list| {
        list.split(',')
            .map(|name| name.trim().to_string())
            .collect()
    });
    for variant in file
        .variants
        .iter()
        .filter(|v| only.as_ref().is_none_or(|names| names.contains(&v.name)))
    {
        if variant.name.is_empty()
            || !variant
                .name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-')
        {
            return Err(BuildError::Spec(format!(
                "variants.toml: `{}` is not a name of letters, digits and hyphens",
                variant.name
            )));
        }
        let mut spec: spec::Spec = toml::from_str(&read(&arm_directory.join("spec.toml"))?)?;
        spec.stage(&variant.muscles)
            .map_err(|error| BuildError::Spec(format!("variant `{}`: {error}", variant.name)))?;
        for change in &variant.fibres {
            let muscle = spec
                .muscles
                .iter_mut()
                .find(|m| m.name == change.muscle)
                .ok_or_else(|| {
                    BuildError::Spec(format!(
                        "variant `{}`: spec.toml has no muscle `{}`",
                        variant.name, change.muscle
                    ))
                })?;
            muscle.fibres.optimal_fibre_length_m = change.optimal_fibre_length_m;
            muscle.fibres.source = change.source.clone();
            muscle.fibres.locator = change.locator.clone();
        }
        for change in &variant.sizes {
            let muscle = spec
                .muscles
                .iter_mut()
                .find(|m| m.name == change.muscle)
                .ok_or_else(|| {
                    BuildError::Spec(format!(
                        "variant `{}`: spec.toml has no muscle `{}`",
                        variant.name, change.muscle
                    ))
                })?;
            muscle.size = Some(spec::SizeSpec {
                volume_factor: change.volume_factor,
                source: change.source.clone(),
                locator: change.locator.clone(),
            });
        }
        for change in &variant.hand_arms {
            let intrinsic = spec
                .hand
                .as_mut()
                .and_then(|hand| hand.intrinsics.iter_mut().find(|m| m.name == change.muscle))
                .ok_or_else(|| {
                    BuildError::Spec(format!(
                        "variant `{}`: spec.toml has no hand intrinsic `{}`",
                        variant.name, change.muscle
                    ))
                })?;
            for (joint, arm) in &change.arms_mm {
                if !intrinsic.arms_mm.contains_key(joint) {
                    return Err(BuildError::Spec(format!(
                        "variant `{}`: {} has no moment arm at {joint}",
                        variant.name, change.muscle
                    )));
                }
                intrinsic.arms_mm.insert(joint.clone(), *arm);
            }
            intrinsic.source = change.source.clone();
            intrinsic.note = format!("Variant `{}`: {}", variant.name, change.locator);
        }
        if let Some(measured) = variant.pisiform_measured {
            let carpus = spec.carpus.as_mut().ok_or_else(|| {
                BuildError::Spec(format!(
                    "variant `{}`: spec.toml has no [carpus] whose pisiform to turn",
                    variant.name
                ))
            })?;
            carpus.pisiform_measured = measured;
        }
        if let Some(slack) = variant.pisiform_ligament_slack {
            let carpus = spec.carpus.as_mut().ok_or_else(|| {
                BuildError::Spec(format!(
                    "variant `{}`: spec.toml has no [carpus] whose ligaments to change",
                    variant.name
                ))
            })?;
            carpus.pisiform_ligament_slack = slack;
        }
        if let Some(path) = &variant.carpus_seating {
            let carpus = spec.carpus.as_mut().ok_or_else(|| {
                BuildError::Spec(format!(
                    "variant `{}`: spec.toml has no [carpus] to re-seat",
                    variant.name
                ))
            })?;
            carpus.seating.clone_from(path);
        }
        if let Some(directory) = &variant.bones {
            spec.bone_geometry = Some(crate::mean_bones::BoneGeometrySpec {
                source: "multis-mean".into(),
                directory: directory.clone(),
                note: variant.note.clone(),
                refit_head: variant.refit_head,
            });
            if let Some(ulna) = spec.ulna.as_mut() {
                ulna.correct_variance = false;
            }
        }
        if !variant.shoulder_sites.is_empty() {
            let shoulder = spec.shoulder_sites.as_mut().ok_or_else(|| {
                BuildError::Spec(format!(
                    "variant `{}`: spec.toml has no [shoulder_sites] to turn on",
                    variant.name
                ))
            })?;
            for stage in &variant.shoulder_sites {
                if !shoulder.on.contains(stage) {
                    shoulder.on.push(stage.clone());
                }
            }
        }
        if variant.ulna_shape {
            let shape = spec.ulna_shape.as_mut().ok_or_else(|| {
                BuildError::Spec(format!(
                    "variant `{}`: spec.toml has no [ulna_shape] to turn on",
                    variant.name
                ))
            })?;
            shape.on = true;
        }
        if variant.shaft_rims {
            let rims = spec.shaft_rims.as_mut().ok_or_else(|| {
                BuildError::Spec(format!(
                    "variant `{}`: spec.toml has no [shaft_rims] to turn on",
                    variant.name
                ))
            })?;
            rims.on = true;
        }
        if variant.capsule_membrane {
            let membrane = spec
                .girdle
                .as_mut()
                .and_then(|g| g.capsule_membrane.as_mut())
                .ok_or_else(|| {
                    BuildError::Spec(format!(
                        "variant `{}`: spec.toml has no [girdle.capsule_membrane] to turn on",
                        variant.name
                    ))
                })?;
            membrane.on = true;
        }
        if variant.capsule_fibre_membrane {
            let fibre = spec
                .girdle
                .as_mut()
                .and_then(|g| g.capsule_membrane.as_mut())
                .and_then(|m| m.fibre.as_mut())
                .ok_or_else(|| {
                    BuildError::Spec(format!(
                        "variant `{}`: spec.toml has no [girdle.capsule_membrane.fibre] to turn on",
                        variant.name
                    ))
                })?;
            fibre.on = true;
        }
        let carried = variant.bones.is_some() || variant.ulna_shape;
        let reseated = if variant.carpus_seating.is_some() || carried {
            Some(crate::prepared_atlas(root, &spec)?)
        } else {
            None
        };
        let committed_atlas = atlas;
        let atlas = reseated.as_ref().unwrap_or(atlas);
        let (mut definition, skeleton, built) = crate::arm_definition(atlas, &spec)?;
        let out = arm_directory.join("variants").join(&variant.name);
        std::fs::create_dir_all(&out).map_err(|source| BuildError::Write {
            path: out.clone(),
            source,
        })?;
        let options: tissue::Options = variant.tissue.iter().cloned().collect();
        if !options.is_empty() || variant.own_tissue || variant.atlas_sizes {
            let sizes = if variant.atlas_sizes {
                tissue::Sizes::new()
            } else {
                spec::sizes(&spec)
            };
            let extras = tissue::build_variant(
                atlas,
                arm_directory,
                &out,
                &definition,
                &options,
                &sizes,
                false,
            )?;
            // A muscle carved to make room for a constructed body keeps the
            // force of the volume it has left; the constructed bodies join
            // the arm.
            for (name, ratio) in &extras.volume_ratios {
                if let Some(muscle) = definition.muscles.iter_mut().find(|m| &m.name == name) {
                    muscle.peak_force *= ratio;
                    muscle.provenance.push(biomech_arm::definition::Provenance {
                        of: "peak_force".into(),
                        kind: "derived".into(),
                        source: String::new(),
                        note: format!(
                            "Variant `{}`: times {ratio:.4}, the share of its atlas volume left \
                             after the constructed bodies were carved out of it.",
                            variant.name
                        ),
                    });
                }
            }
            definition.muscles.extend(extras.line_muscles);
        }
        let arm = Arm::assemble_as_drawn(definition.clone(), Tendon::Rigid)?;
        let mut json = serde_json::to_string_pretty(&definition).map_err(BuildError::Serialize)?;
        json.push('\n');
        let report = format!(
            "# Variant `{}`\n\n{}\n\nWritten by `cargo run -p arm_builder -- --variants`. Do not \
             edit.\n\n{}",
            variant.name,
            variant.note,
            crate::arm_report(root, &definition, &spec, &skeleton, &built, &arm, atlas)?
        );
        crate::emit(&out.join("arm.json"), &json, false)?;
        let report = if carried {
            // The committed atlas's frames, for what is carried from its fit.
            let mut committed: spec::Spec =
                toml::from_str(&read(&arm_directory.join("spec.toml"))?)?;
            committed.stage(&[]).map_err(BuildError::Spec)?;
            let committed_frames = crate::skeleton::build(committed_atlas, &committed)?.frames;
            let notes = crate::mean_bones::write_variant_files(
                atlas,
                root,
                arm_directory,
                &out,
                &definition,
                &skeleton.frames,
                (committed_atlas, &committed_frames),
            )?;
            let mut report = report;
            report.push_str(if variant.ulna_shape {
                "\n## Other files of the variant (joint round J28)\n\n"
            } else {
                "\n## Other files of the variant (own-mesh stage 3)\n\n"
            });
            for note in notes {
                report.push_str("- ");
                report.push_str(&note);
                report.push('\n');
            }
            report
        } else {
            report
        };
        crate::emit(&out.join("build-report.md"), &report, false)?;
        println!("variant {}: built in {}", variant.name, out.display());
    }
    Ok(())
}
