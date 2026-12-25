//! The model's variants, for the measurements (tissue round 12).
//!
//! A variant is a set of changes to the model that are measured against the
//! committed one before the owner adopts them. `cargo run -p arm_builder --
//! --variants` builds each variant that `models/arm/variants.toml` lists
//! into `models/arm/variants/<name>/`: an `arm.json`, and a `tissue.json`
//! when the variant changes the tissue. `KENOMA_VARIANT=<name>` makes the
//! tests that read the model through this module read that variant's files
//! instead of the committed ones (a file the variant does not have is the
//! committed one). Unset, they read exactly the committed files.

use std::borrow::Cow;
use std::error::Error;
use std::path::PathBuf;

use biomech::model::Tendon;
use biomech_arm::definition::ArmDefinition;
use biomech_arm::tissue_definition::{StagedBodies, TissueDefinition, ATLAS_FOREARM_JSON};
use biomech_arm::{Arm, ATLAS_ARM_JSON};

/// The directory of the variant `KENOMA_VARIANT` names, if any.
fn directory() -> Option<PathBuf> {
    let name = std::env::var("KENOMA_VARIANT").ok()?;
    let name = name.trim();
    (!name.is_empty()).then(|| {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../models/arm/variants")
            .join(name)
    })
}

/// The text of `file` in the variant's directory, or `committed`.
fn text(file: &str, committed: &'static str) -> Result<Cow<'static, str>, Box<dyn Error>> {
    let Some(directory) = directory() else {
        return Ok(Cow::Borrowed(committed));
    };
    if !directory.is_dir() {
        return Err(format!(
            "KENOMA_VARIANT names {}, which has not been built (cargo run -p arm_builder -- \
             --variants)",
            directory.display()
        )
        .into());
    }
    let path = directory.join(file);
    if !path.exists() {
        return Ok(Cow::Borrowed(committed));
    }
    Ok(Cow::Owned(
        std::fs::read_to_string(&path).map_err(|error| format!("{}: {error}", path.display()))?,
    ))
}

/// The text of the arm definition: the variant's or the committed one.
pub fn arm_json() -> Result<Cow<'static, str>, Box<dyn Error>> {
    text("arm.json", ATLAS_ARM_JSON)
}

/// The arm definition: the variant's or the committed one.
pub fn arm_definition() -> Result<ArmDefinition, Box<dyn Error>> {
    Ok(serde_json::from_str(&arm_json()?)?)
}

/// The arm assembled from [`arm_definition`] with the girdle fixed, as
/// `Arm::atlas` assembles the committed one (joint round 20: the wrist,
/// carpus, DRUJ and grasp tests read the model through this, so that
/// `KENOMA_VARIANT=carpus-ct-bias` measures the staged carpal seat).
pub fn arm(tendon: Tendon) -> Result<Arm, Box<dyn Error>> {
    Ok(Arm::assemble(arm_definition()?, tendon)?)
}

/// The tissue definition: the variant's, when it has one; otherwise the one
/// `TISSUE_PATH` names (`solver::tissue_definition`: the committed atlas
/// surfaces, or with `surfaces=volume` the labelled volume's).
pub fn tissue() -> Result<TissueDefinition, Box<dyn Error>> {
    if let Some(directory) = directory() {
        let path = directory.join("tissue.json");
        if path.exists() {
            let text = std::fs::read_to_string(&path)
                .map_err(|error| format!("{}: {error}", path.display()))?;
            // The variant's file holds the elbow's nine bodies; the forearm
            // bodies on by default join them, as in `TissueDefinition::atlas`.
            let forearm = StagedBodies::from_json(ATLAS_FOREARM_JSON)?;
            let names: Vec<&str> = forearm.on_by_default.iter().map(String::as_str).collect();
            let definition = TissueDefinition::from_json(&text)?.with_staged(&forearm, &names)?;
            return super::solver::staged_forearm(definition);
        }
        if !directory.is_dir() {
            return Err(format!(
                "KENOMA_VARIANT names {}, which has not been built (cargo run -p arm_builder -- \
                 --variants)",
                directory.display()
            )
            .into());
        }
    }
    super::solver::tissue_definition()
}

/// The variant's tissue definition, or the committed atlas one (not the
/// surfaces `TISSUE_PATH` names): the line model the curl is compared with.
pub fn atlas_tissue() -> Result<TissueDefinition, Box<dyn Error>> {
    match directory()
        .map(|d| d.join("tissue.json"))
        .filter(|p| p.exists())
    {
        Some(_) => tissue(),
        None => Ok(TissueDefinition::atlas()?),
    }
}

/// The variant's name, for the logs ("committed" when none is named).
pub fn name() -> String {
    std::env::var("KENOMA_VARIANT")
        .ok()
        .filter(|name| !name.trim().is_empty())
        .unwrap_or_else(|| "committed".into())
}
