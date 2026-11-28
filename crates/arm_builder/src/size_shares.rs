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
//!
//! Shoulder round 3 does the same for the shoulder set, the muscles of
//! `holzbaur2007vol`'s table that cross only the shoulder and that the
//! atlas draws (deltoid, the rotator cuff, teres major, pectoralis major,
//! coracobrachialis): each takes its measured share of the set, and the
//! set keeps the atlas man's total. Latissimus dorsi, which the atlas does
//! not draw, already takes its measured volume and is not in the set. A
//! surface drawn once and modelled as several lines (`part`) counts once.

use std::path::Path;

use crate::atlas::Atlas;
use crate::report::{lookup, table};
use crate::spec::Spec;
use crate::{read, BuildError};

/// The rows of `holzbaur2007vol`'s Table 2 that make up the elbow set.
pub const ELBOW_SET: [&str; 5] = ["BIC", "BRA", "BRD", "PT", "TRI"];

/// The rows of `holzbaur2007vol`'s Table 2 that make up the shoulder set
/// (shoulder round 3).
pub const SHOULDER_SET: [&str; 8] = [
    "DELT", "SUPRA", "INFRA", "TMIN", "SUBSCAP", "TMAJ", "PEC", "CORACO",
];

/// The rows of `holzbaur2007vol`'s Table 2 that make up the forearm set
/// (line-model forearm share round): the eighteen rows outside the elbow
/// and shoulder sets, the same as the labelled volume's `[[share]] forearm`
/// group (`models/arm/volume/volume-rules.toml`) and R22b section 5.1.
pub const FOREARM_SET: [&str; 18] = [
    "FCR", "PL", "FDS", "FCU", "FDP", "FPL", "ECRL", "ECRB", "EDC", "EDM", "ECU", "ANC", "APL",
    "EPB", "EPL", "EIP", "SUP", "PQ",
];

/// The measured quantity of `holzbaur2007vol`'s Table 2 that a set's
/// shares are taken from.
#[derive(Clone, Copy, Debug)]
pub enum Basis {
    /// The volume fractions (each subject's share of the whole arm's muscle
    /// volume, averaged), printed to 0.1 %: the elbow and shoulder sets.
    Fraction,
    /// The mean volumes: the forearm set, whose smallest muscles' printed
    /// fractions (0.2 to 0.4 %) are rounded by up to 25 to 50 % of
    /// themselves (R22b section 5.1; the labelled volume's forearm group
    /// takes them likewise).
    MeanVolume,
}

impl Basis {
    fn column(self) -> &'static str {
        match self {
            Basis::Fraction => "volume_fraction_mean_frac",
            Basis::MeanVolume => "volume_mean_m3",
        }
    }
}

/// The forearm set at its measured shares, its total scaled to the
/// measured proportion of the elbow set.
#[derive(Debug)]
pub struct ForearmSet {
    /// The atlas man's elbow set (m³): the base of the scaling. Under the
    /// elbow set's share rule it is also that set's total at its measured
    /// shares.
    pub elbow_atlas: f64,
    /// The elbow set's measured total on the same basis.
    pub elbow_measured: f64,
    /// The atlas man's forearm set (m³).
    pub forearm_atlas: f64,
    /// The forearm set's measured total on the same basis.
    pub forearm_measured: f64,
    /// The forearm set's total in the model: the atlas elbow set times the
    /// measured ratio of the forearm set to the elbow set (m³).
    pub target: f64,
    /// Each row: the atlas volume of its muscles (m³), its measured share
    /// of the set, and the factor that gives it that share of `target`.
    pub rows: Vec<(String, f64, f64, f64)>,
}

/// Each row of the elbow set: the atlas volume of its muscles (m³), its
/// measured share of the set, and the factor that gives it that share.
pub fn factors(root: &Path, spec: &Spec) -> Result<Vec<(String, f64, f64, f64)>, BuildError> {
    factors_of(root, spec, &ELBOW_SET)
}

/// As [`factors`], for any set of rows that keeps the atlas man's total.
pub fn factors_of(
    root: &Path,
    spec: &Spec,
    set: &[&str],
) -> Result<Vec<(String, f64, f64, f64)>, BuildError> {
    let rows = measured(root, spec, set, Basis::Fraction)?;
    let total = rows.iter().map(|r| r.1).sum();
    Ok(shared(rows, total))
}

/// The forearm set (line-model forearm share round): each row takes its
/// share of the set's measured quantity on `basis`, and the set's total is
/// the atlas man's elbow set times the measured ratio of the forearm set to
/// the elbow set (the owner's decision on R22b section 5.2: the atlas draws
/// the forearm set at 0.92 of that ratio). The model uses
/// [`Basis::MeanVolume`].
pub fn forearm(root: &Path, spec: &Spec, basis: Basis) -> Result<ForearmSet, BuildError> {
    let elbow = measured(root, spec, &ELBOW_SET, basis)?;
    let forearm = measured(root, spec, &FOREARM_SET, basis)?;
    let atlas = |rows: &[(String, f64, f64)]| rows.iter().map(|r| r.1).sum::<f64>();
    let quantity = |rows: &[(String, f64, f64)]| rows.iter().map(|r| r.2).sum::<f64>();
    let (elbow_atlas, elbow_measured) = (atlas(&elbow), quantity(&elbow));
    let (forearm_atlas, forearm_measured) = (atlas(&forearm), quantity(&forearm));
    let target = elbow_atlas * forearm_measured / elbow_measured;
    Ok(ForearmSet {
        elbow_atlas,
        elbow_measured,
        forearm_atlas,
        forearm_measured,
        target,
        rows: shared(forearm, target),
    })
}

/// Each row's share of the set's measured total, and the factor that
/// brings its atlas volume to that share of `total`.
fn shared(rows: Vec<(String, f64, f64)>, total: f64) -> Vec<(String, f64, f64, f64)> {
    let measured: f64 = rows.iter().map(|r| r.2).sum();
    rows.into_iter()
        .map(|(row, volume, quantity)| {
            let share = quantity / measured;
            (row, volume, share, total * share / volume)
        })
        .collect()
}

/// Each row of `set`: the atlas volume of its muscles (m³) and its measured
/// quantity on `basis`. A surface drawn once and modelled as several lines
/// (`part`) counts once.
fn measured(
    root: &Path,
    spec: &Spec,
    set: &[&str],
    basis: Basis,
) -> Result<Vec<(String, f64, f64)>, BuildError> {
    let atlas = Atlas::open(&root.join("models").join("atlas").join("bodyparts3d"))?;
    let volumes = table(
        &root
            .join("reference")
            .join("measurements")
            .join("b_holzbaur2007vol_table2_muscle_volumes_pcsa.csv"),
    )?;
    let mut rows = Vec::new();
    for &row in set {
        let mut volume = 0.0;
        let mut counted: Vec<&str> = Vec::new();
        for muscle in spec
            .muscles
            .iter()
            .filter(|m| m.published.volume.as_deref() == Some(row))
        {
            let file = muscle
                .mesh
                .as_ref()
                .ok_or_else(|| BuildError::Spec(format!("{} has no atlas surface", muscle.name)))?;
            if counted.contains(&file.as_str()) {
                continue;
            }
            counted.push(file);
            volume += atlas.mesh(file)?.signed_volume().abs();
        }
        if counted.is_empty() {
            return Err(BuildError::Spec(format!(
                "no muscle of the specification has the volume row {row}"
            )));
        }
        let quantity = lookup(&volumes, "abbreviation", row, basis.column())
            .ok_or_else(|| BuildError::Spec(format!("no {} for {row}", basis.column())))?;
        rows.push((row.to_string(), volume, quantity));
    }
    Ok(rows)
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

    #[test]
    fn the_shoulder_muscles_take_their_measured_shares() -> Result<(), BuildError> {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..");
        let spec: Spec = toml::from_str(&read(&root.join("models/arm/spec.toml"))?)?;
        let found = factors_of(&root, &spec, &SHOULDER_SET)?;
        let total: f64 = found.iter().map(|r| r.1).sum();
        println!("shoulder set: atlas {:.1} cm³", total * 1e6);
        for (row, volume, share, factor) in &found {
            println!(
                "{row}: atlas {:.2} cm³ (share {:.4}), measured share {share:.4}, factor {factor:.4}",
                volume * 1e6,
                volume / total
            );
        }
        for (row, _, _, factor) in found {
            for muscle in spec
                .muscles
                .iter()
                .filter(|m| m.published.volume.as_deref() == Some(row.as_str()))
            {
                let stated = muscle.size.as_ref().map_or(1.0, |s| s.volume_factor);
                assert!(
                    (stated - factor).abs() < 5e-5,
                    "{}: spec.toml {stated}, from the measurements {factor:.4}",
                    muscle.name
                );
            }
        }
        Ok(())
    }

    #[test]
    fn the_forearm_muscles_take_their_measured_shares_of_a_scaled_set() -> Result<(), BuildError> {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..");
        let spec: Spec = toml::from_str(&read(&root.join("models/arm/spec.toml"))?)?;
        // The same eighteen rows as the labelled volume's forearm group.
        let rules = read(&root.join("models/arm/volume/volume-rules.toml"))?;
        let group = rules
            .split("[[share]]\nname = \"forearm\"")
            .nth(1)
            .and_then(|rest| rest.split("[[share]]").next())
            .ok_or_else(|| BuildError::Spec("no forearm share group".into()))?;
        let members = group.matches("[[share.member]]").count();
        assert_eq!(members, FOREARM_SET.len());
        for row in FOREARM_SET {
            assert!(
                group.contains(&format!("note = \"{row}\""))
                    || group.contains(&format!("note = \"{row} (both heads)\"")),
                "{row} is not in the volume's forearm group"
            );
        }
        let set = forearm(&root, &spec, Basis::MeanVolume)?;
        let scale = set.target / set.forearm_atlas;
        println!(
            "elbow set: atlas {:.1} cm³, measured mean {:.1} cm³; forearm set: atlas {:.1} cm³ \
             ({:.4} of the elbow set), measured mean {:.1} cm³ ({:.4}); target {:.1} cm³, \
             {scale:.4} times the atlas",
            set.elbow_atlas * 1e6,
            set.elbow_measured * 1e6,
            set.forearm_atlas * 1e6,
            set.forearm_atlas / set.elbow_atlas,
            set.forearm_measured * 1e6,
            set.forearm_measured / set.elbow_measured,
            set.target * 1e6,
        );
        // The base: the elbow set at its own measured shares has the atlas
        // man's total, so the atlas total and the shares' total are one.
        let elbow = factors(&root, &spec)?;
        let at_shares: f64 = elbow.iter().map(|(_, v, _, f)| v * f).sum();
        assert!((at_shares - set.elbow_atlas).abs() < 1e-12);
        // R22b section 5.2: atlas 0.535 of the elbow set, measured 0.584.
        assert!((set.forearm_atlas / set.elbow_atlas - 0.535).abs() < 5e-4);
        assert!((set.forearm_measured / set.elbow_measured - 0.584).abs() < 5e-4);
        for (row, volume, share, factor) in &set.rows {
            println!(
                "{row}: atlas {:.2} cm³, measured share {share:.4}, target {:.2} cm³, factor {factor:.4}",
                volume * 1e6,
                set.target * share * 1e6
            );
        }
        // On the printed fractions instead (not used; see `Basis`).
        let fractions = forearm(&root, &spec, Basis::Fraction)?;
        println!(
            "on the fractions: ratio {:.4}, target {:.1} cm³, {:.4} times the atlas",
            fractions.forearm_measured / fractions.elbow_measured,
            fractions.target * 1e6,
            fractions.target / fractions.forearm_atlas
        );
        for (row, _, share, factor) in &fractions.rows {
            println!("  {row}: share {share:.4}, factor {factor:.4}");
        }
        for (row, _, _, factor) in set.rows {
            let mut found = 0;
            for muscle in spec
                .muscles
                .iter()
                .filter(|m| m.published.volume.as_deref() == Some(row.as_str()))
            {
                found += 1;
                let stated = muscle.size.as_ref().map_or(1.0, |s| s.volume_factor);
                assert!(
                    (stated - factor).abs() < 5e-5,
                    "{}: spec.toml {stated}, from the measurements {factor:.4}",
                    muscle.name
                );
            }
            assert!(found > 0, "{row}");
        }
        Ok(())
    }
}
