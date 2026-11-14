//! The segment proportions compiled into the crate are the ones recorded,
//! with their source locators, in `models/anthropometry/segments.toml`.

use std::collections::HashMap;
use std::error::Error;

use biomech::anthropometry::{
    ArmProportions, SegmentProportions, DE_LEVA_1996_FEMALE, DE_LEVA_1996_MALE,
};

type TestResult = Result<(), Box<dyn Error>>;

/// Numeric values of the data file, keyed by `table.key`. The file uses only
/// `[table]` headers and `key = value` lines.
fn numbers() -> Result<HashMap<String, f64>, Box<dyn Error>> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../models/anthropometry/segments.toml");
    let mut table = String::new();
    let mut values = HashMap::new();
    for line in std::fs::read_to_string(path)?.lines() {
        let line = line.trim();
        if let Some(name) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            table = name.to_string();
        } else if let Some((key, value)) = line.split_once('=') {
            if let Ok(number) = value.trim().parse::<f64>() {
                values.insert(format!("{table}.{}", key.trim()), number);
            }
        }
    }
    Ok(values)
}

fn check_segment(
    values: &HashMap<String, f64>,
    table: &str,
    segment: &SegmentProportions,
) -> TestResult {
    let get = |key: &str| {
        values
            .get(&format!("{table}.{key}"))
            .copied()
            .ok_or_else(|| format!("{table}.{key} is missing from the data file"))
    };
    let close = |a: f64, b: f64| (a - b).abs() < 1e-12;
    assert!(
        close(segment.mean_length, get("mean_length_mm")? / 1000.0),
        "{table} length"
    );
    assert!(
        close(
            segment.mass_fraction,
            get("mass_percent_of_body_mass")? / 100.0
        ),
        "{table} mass"
    );
    assert!(
        close(
            segment.com_fraction,
            get("com_from_proximal_end_percent_of_length")? / 100.0
        ),
        "{table} centre of mass"
    );
    for (index, axis) in ["sagittal", "transverse", "longitudinal"]
        .iter()
        .enumerate()
    {
        let key = format!("gyration_radius_{axis}_percent_of_length");
        let expected = get(&key)? / 100.0;
        let found = segment
            .gyration
            .get(index)
            .copied()
            .ok_or("missing radius")?;
        assert!(close(found, expected), "{table} {axis} radius");
    }
    Ok(())
}

fn check_group(values: &HashMap<String, f64>, group: &str, arm: &ArmProportions) -> TestResult {
    let stature = values
        .get(&format!("{group}.group.mean_stature_m"))
        .ok_or("missing stature")?;
    let mass = values
        .get(&format!("{group}.group.mean_body_mass_kg"))
        .ok_or("missing body mass")?;
    assert!((arm.mean_stature - stature).abs() < 1e-12);
    assert!((arm.mean_body_mass - mass).abs() < 1e-12);
    check_segment(values, &format!("{group}.upper-arm"), &arm.upper_arm)?;
    check_segment(values, &format!("{group}.forearm"), &arm.forearm)?;
    check_segment(values, &format!("{group}.hand"), &arm.hand)
}

#[test]
fn compiled_proportions_match_the_data_file() -> TestResult {
    let values = numbers()?;
    check_group(&values, "de-leva-1996.male", &DE_LEVA_1996_MALE)?;
    check_group(&values, "de-leva-1996.female", &DE_LEVA_1996_FEMALE)
}

#[test]
fn living_and_cadaver_mass_fractions_agree_within_the_cadaver_spread() -> TestResult {
    // Two independent measurements of the same quantity on different groups:
    // de Leva's living young men and Clauser's male cadavers. Each mean mass
    // fraction of de Leva lies within the range Clauser observed.
    let values = numbers()?;
    for (segment, fraction) in [
        ("upper-arm", DE_LEVA_1996_MALE.upper_arm.mass_fraction),
        ("forearm", DE_LEVA_1996_MALE.forearm.mass_fraction),
        ("hand", DE_LEVA_1996_MALE.hand.mass_fraction),
    ] {
        let get = |suffix: &str| {
            values
                .get(&format!(
                    "clauser-1969.{segment}.mass_percent_of_body_mass_{suffix}"
                ))
                .copied()
                .ok_or_else(|| format!("clauser-1969.{segment} {suffix} is missing"))
        };
        let percent = 100.0 * fraction;
        assert!(
            get("min")? <= percent && percent <= get("max")?,
            "{segment}"
        );
        assert!((percent - get("mean")?).abs() <= get("sd")?, "{segment}");
    }
    Ok(())
}
