//! Helpers shared by the tests of the atlas arm: reading the published
//! measurements in `reference/measurements` and evaluating the model.

#![allow(dead_code)] // each test file uses its own subset

use std::collections::HashMap;
use std::error::Error;
use std::path::Path;

use biomech_arm::Arm;
use nalgebra::DVector;

pub type TestResult = Result<(), Box<dyn Error>>;

/// Splits one line of comma-separated values, honouring double quotes.
fn fields(line: &str) -> Vec<String> {
    let mut out = vec![String::new()];
    let mut quoted = false;
    let mut characters = line.chars().peekable();
    while let Some(character) = characters.next() {
        match character {
            '"' if quoted && characters.peek() == Some(&'"') => {
                characters.next();
                if let Some(last) = out.last_mut() {
                    last.push('"');
                }
            }
            '"' => quoted = !quoted,
            ',' if !quoted => out.push(String::new()),
            other => {
                if let Some(last) = out.last_mut() {
                    last.push(other);
                }
            }
        }
    }
    out
}

/// The rows of a table in `reference/measurements`, each as column → value.
pub fn measurements(file: &str) -> Result<Vec<HashMap<String, String>>, Box<dyn Error>> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../reference/measurements")
        .join(file);
    let text =
        std::fs::read_to_string(&path).map_err(|error| format!("{}: {error}", path.display()))?;
    let mut lines = text.lines();
    let header = fields(lines.next().ok_or("empty table")?);
    Ok(lines
        .filter(|line| !line.trim().is_empty())
        .map(|line| header.iter().cloned().zip(fields(line)).collect())
        .collect())
}

/// The row whose `column` equals `value`.
pub fn row<'a>(
    rows: &'a [HashMap<String, String>],
    column: &str,
    value: &str,
) -> Result<&'a HashMap<String, String>, Box<dyn Error>> {
    rows.iter()
        .find(|row| row.get(column).map(String::as_str) == Some(value))
        .ok_or_else(|| format!("no row with {column} = {value}").into())
}

pub fn number(row: &HashMap<String, String>, column: &str) -> Result<f64, Box<dyn Error>> {
    let text = row
        .get(column)
        .ok_or_else(|| format!("no column {column}"))?;
    text.trim()
        .parse()
        .map_err(|_| format!("column {column}: `{text}` is not a number").into())
}

/// A pose with the named coordinates set (degrees) and all others zero.
pub fn pose(arm: &Arm, degrees: &[(&str, f64)]) -> Result<DVector<f64>, Box<dyn Error>> {
    let mut q = DVector::zeros(arm.coordinates.len());
    for (name, value) in degrees {
        let index = arm
            .coordinate(name)
            .ok_or_else(|| format!("no coordinate {name}"))?;
        q[index] = value.to_radians();
    }
    Ok(q)
}

/// Moment arm of a muscle about a coordinate in pose `q`, in metres.
pub fn moment_arm(
    arm: &Arm,
    muscle: &str,
    coordinate: &str,
    q: &DVector<f64>,
) -> Result<f64, Box<dyn Error>> {
    let index = arm
        .muscle(muscle)
        .ok_or_else(|| format!("no muscle {muscle}"))?;
    let coordinate = arm
        .coordinate(coordinate)
        .ok_or_else(|| format!("no coordinate {coordinate}"))?;
    let state = arm.model.muscles()[index]
        .path
        .state(arm.model.skeleton(), q)?;
    Ok(state.moment_arms[coordinate])
}

/// Path length of a muscle in pose `q`, in metres.
pub fn path_length(arm: &Arm, muscle: &str, q: &DVector<f64>) -> Result<f64, Box<dyn Error>> {
    let index = arm
        .muscle(muscle)
        .ok_or_else(|| format!("no muscle {muscle}"))?;
    Ok(arm.model.muscles()[index]
        .path
        .state(arm.model.skeleton(), q)?
        .length)
}

/// The elbow flexion moment arm of largest size between 20° and 120° of
/// elbow flexion with the forearm in neutral rotation, and the angle (in
/// degrees) at which it occurs.
pub fn peak_elbow_moment_arm(arm: &Arm, muscle: &str) -> Result<(f64, f64), Box<dyn Error>> {
    let mut peak = (0.0_f64, 0.0);
    for degrees in 20..=120 {
        let q = pose(arm, &[("elbow_flexion", f64::from(degrees))])?;
        let value = moment_arm(arm, muscle, "elbow_flexion", &q)?;
        if value.abs() > peak.0.abs() {
            peak = (value, f64::from(degrees));
        }
    }
    Ok(peak)
}
