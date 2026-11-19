//! Tissue round 14: the elbow muscles' volume factors of `spec.toml`
//! (`size`), recomputed from the atlas and the measured volume fractions.
//!
//! Each muscle of the elbow set (biceps, brachialis, brachioradialis,
//! pronator teres with both heads, triceps) is given its measured share of
//! the set, and the set keeps the atlas man's total (report P22, section
//! 3.5): the factor of a muscle is the set's atlas total times its share,
//! over its own atlas volume. Shares are `holzbaur2007vol`'s volume
//! fractions (Table 2: the share of the whole arm's muscle volume, mean of
//! ten young adults) over their sum for the set. Triceps is at its measured
//! share already (48.9 % of the atlas set against 48.7 %, +0.1 SD) and is
//! not scaled.

use std::path::Path;

use crate::atlas::Atlas;
use crate::report::{lookup, table};
use crate::spec::Spec;
use crate::{read, BuildError};

/// The rows of `holzbaur2007vol`'s Table 2 that make up the elbow set.
pub const ELBOW_SET: [&str; 5] = ["BIC", "BRA", "BRD", "PT", "TRI"];

/// Each row of the elbow set: the atlas volume of its muscles (m³), its
/// measured share of the set, and the factor that gives it that share.
pub fn factors(root: &Path, spec: &Spec) -> Result<Vec<(String, f64, f64, f64)>, BuildError> {
    let atlas = Atlas::open(&root.join("models").join("atlas").join("bodyparts3d"))?;
    let volumes = table(
        &root
            .join("reference")
            .join("measurements")
            .join("b_holzbaur2007vol_table2_muscle_volumes_pcsa.csv"),
    )?;
    let mut rows = Vec::new();
    for row in ELBOW_SET {
        let mut volume = 0.0;
        for muscle in spec
            .muscles
            .iter()
            .filter(|m| m.published.volume.as_deref() == Some(row))
        {
            let file = muscle
                .mesh
                .as_ref()
                .ok_or_else(|| BuildError::Spec(format!("{} has no atlas surface", muscle.name)))?;
            volume += atlas.mesh(file)?.signed_volume().abs();
        }
        let fraction = lookup(&volumes, "abbreviation", row, "volume_fraction_mean_frac")
            .ok_or_else(|| BuildError::Spec(format!("no volume fraction for {row}")))?;
        rows.push((row.to_string(), volume, fraction));
    }
    let total: f64 = rows.iter().map(|r| r.1).sum();
    let fractions: f64 = rows.iter().map(|r| r.2).sum();
    Ok(rows
        .into_iter()
        .map(|(row, volume, fraction)| {
            let share = fraction / fractions;
            (row, volume, share, total * share / volume)
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_elbow_muscles_take_their_measured_shares() -> Result<(), BuildError> {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..");
        let spec: Spec = toml::from_str(&read(&root.join("models/arm/spec.toml"))?)?;
        let found = factors(&root, &spec)?;
        for (row, volume, share, factor) in &found {
            println!(
                "{row}: atlas {:.2} cm³, measured share {share:.4}, factor {factor:.4}",
                volume * 1e6
            );
        }
        for (row, _, _, factor) in found {
            for muscle in spec
                .muscles
                .iter()
                .filter(|m| m.published.volume.as_deref() == Some(row.as_str()))
            {
                let stated = muscle.size.as_ref().map_or(1.0, |s| s.volume_factor);
                if row == "TRI" {
                    // Not scaled: within 1 % of its share already.
                    assert_eq!(stated, 1.0, "{}", muscle.name);
                    assert!((factor - 1.0).abs() < 0.01, "triceps {factor}");
                } else {
                    assert!(
                        (stated - factor).abs() < 5e-5,
                        "{}: spec.toml {stated}, from the measurements {factor:.4}",
                        muscle.name
                    );
                }
            }
        }
        Ok(())
    }
}
