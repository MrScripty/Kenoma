//! Builds the labelled volume of the arm and its shared surfaces.
//!
//! ```text
//! cargo run --release -p arm_volume                      # rewrite arm-surfaces.json, arm-voxels.json and volume-report.md in models/arm/volume/
//! cargo run --release -p arm_volume -- --check           # fail if they differ from a fresh build
//! cargo run --release -p arm_volume -- --filler atlas --build composite --out DIR
//! cargo run --release -p arm_volume -- --voxel 0.5 --cell 3   # other resolutions (written to target/arm-volume/)
//! cargo run --release -p arm_volume -- --out DIR --quick      # without the comparison of the four choices
//! cargo run --release -p arm_volume -- --growth distance --out DIR   # round P13's growth by distance (round V2: by share)
//! cargo run --release -p arm_volume -- --labels FILE     # also write the labelled voxels (raw u8, x fastest) and a header beside it
//! ```
//!
//! With the choices of the rules file and no `--out`, the committed files
//! are written (or checked); any other choice writes to `--out` (by default
//! `target/arm-volume/`).

use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Instant;

use arm_volume::rules::{BuildChoice, FillerChoice, GrowthChoice};
use arm_volume::{emit, file, label, read_rules, report, voxels, VolumeError};

fn parse_filler(text: &str) -> Result<FillerChoice, VolumeError> {
    match text {
        "anatomy" => Ok(FillerChoice::Anatomy),
        "atlas" => Ok(FillerChoice::Atlas),
        other => Err(VolumeError::Rules(format!(
            "--filler {other}: anatomy or atlas"
        ))),
    }
}

fn parse_build(text: &str) -> Result<BuildChoice, VolumeError> {
    match text {
        "atlas" => Ok(BuildChoice::Atlas),
        "composite" => Ok(BuildChoice::Composite),
        other => Err(VolumeError::Rules(format!(
            "--build {other}: atlas or composite"
        ))),
    }
}

fn parse_growth(text: &str) -> Result<GrowthChoice, VolumeError> {
    match text {
        "distance" => Ok(GrowthChoice::Distance),
        "share" => Ok(GrowthChoice::Share),
        other => Err(VolumeError::Rules(format!(
            "--growth {other}: distance or share"
        ))),
    }
}

fn parse_mm(text: &str) -> Result<f64, VolumeError> {
    text.parse::<f64>()
        .ok()
        .filter(|v| v.is_finite() && *v > 0.0)
        .ok_or_else(|| VolumeError::Rules(format!("`{text}` is not a size in mm")))
}

fn run() -> Result<(), VolumeError> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..");
    let mut rules = read_rules(&root)?;
    let (default_voxel, default_cell) = (rules.grid.voxel_mm, rules.grid.surface_cell_mm);
    let default_growth = rules.choices.growth;
    let mut filler = rules.choices.filler;
    let mut build = rules.choices.build;
    let mut check = false;
    // Without the comparison of the other choices (only away from the committed files).
    let mut quick = false;
    let mut out: Option<PathBuf> = None;
    let mut labels_out: Option<PathBuf> = None;
    let mut arguments = std::env::args().skip(1);
    while let Some(argument) = arguments.next() {
        let mut value = || {
            arguments
                .next()
                .ok_or_else(|| VolumeError::Rules(format!("{argument} needs a value")))
        };
        match argument.as_str() {
            "--check" => check = true,
            "--quick" => quick = true,
            "--filler" => filler = parse_filler(&value()?)?,
            "--build" => build = parse_build(&value()?)?,
            "--growth" => rules.choices.growth = parse_growth(&value()?)?,
            "--out" => out = Some(PathBuf::from(value()?)),
            "--labels" => labels_out = Some(PathBuf::from(value()?)),
            "--voxel" => rules.grid.voxel_mm = parse_mm(&value()?)?,
            "--cell" => rules.grid.surface_cell_mm = parse_mm(&value()?)?,
            other => return Err(VolumeError::Rules(format!("unknown argument `{other}`"))),
        }
    }
    let committed = out.is_none()
        && filler == rules.choices.filler
        && build == rules.choices.build
        && rules.grid.voxel_mm == default_voxel
        && rules.grid.surface_cell_mm == default_cell
        && rules.choices.growth == default_growth;
    let directory = match &out {
        Some(dir) => dir.clone(),
        None if committed => root.join("models").join("arm").join("volume"),
        None => root.join("target").join("arm-volume"),
    };
    let started = Instant::now();
    let built = arm_volume::build(&root, &rules, filler, build)?;
    let seconds = started.elapsed().as_secs_f64();
    eprintln!("built in {seconds:.1} s");
    // The other choices, for the comparison in the report.
    let mut others = Vec::new();
    for f in [FillerChoice::Anatomy, FillerChoice::Atlas] {
        for b in [BuildChoice::Atlas, BuildChoice::Composite] {
            if (f == filler && b == build) || (quick && !committed) {
                continue;
            }
            let volume = label::build(&root, &rules, f, b)?;
            others.push(report::summary(&volume, &rules, f, b));
        }
    }
    let settings = vec![
        ("voxel_mm".to_string(), format!("{}", rules.grid.voxel_mm)),
        (
            "surface_cell_mm".to_string(),
            format!("{}", rules.grid.surface_cell_mm),
        ),
        ("filler".to_string(), format!("{filler:?}").to_lowercase()),
        ("build".to_string(), format!("{build:?}").to_lowercase()),
        (
            "growth".to_string(),
            format!("{:?}", rules.choices.growth).to_lowercase(),
        ),
        ("rules".to_string(), arm_volume::RULES.to_string()),
    ];
    let json = file::write(
        &built,
        &rules.output.builder_bodies,
        &rules.tendons,
        &settings,
    )?;
    let voxel_text = voxels::write(&built)?;
    // The report is the same however long the build took, so that `--check`
    // compares contents only.
    let text = report::write(&root, &rules, &built, filler, build, &others, None)?;
    emit(&directory.join("arm-surfaces.json"), &json, check)?;
    emit(&directory.join("arm-voxels.json"), &voxel_text, check)?;
    emit(&directory.join("volume-report.md"), &text, check)?;
    if let Some(path) = labels_out {
        let v = &built.volume;
        let header = serde_json::json!({
            "frame": "atlas (mm): x to the subject's left, y back, z up",
            "origin_mm": v.grid.origin,
            "voxel_mm": v.grid.h,
            "size": v.grid.n,
            "order": "x fastest, then y, then z; one byte per voxel",
            "labels": v.table.iter().map(|l| l.name.clone()).collect::<Vec<_>>(),
        });
        std::fs::write(&path, &v.labels).map_err(|source| VolumeError::Write {
            path: path.clone(),
            source,
        })?;
        let header_path = path.with_extension("json");
        std::fs::write(&header_path, header.to_string()).map_err(|source| VolumeError::Write {
            path: header_path,
            source,
        })?;
    }
    if !check {
        eprintln!(
            "wrote {} ({} bytes), arm-voxels.json ({} bytes) and volume-report.md in {:.1} s",
            directory.join("arm-surfaces.json").display(),
            json.len(),
            voxel_text.len(),
            started.elapsed().as_secs_f64()
        );
    }
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("arm_volume: {error}");
            ExitCode::FAILURE
        }
    }
}
