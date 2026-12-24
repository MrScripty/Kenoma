//! A gap-free, overlap-free labelled volume of the arm, and one shared
//! surface per interface between two tissues.
//!
//! The volume is built from raw inputs only, by rules written in
//! `models/arm/volume/volume-rules.toml`: the BodyParts3D release-4.0
//! surfaces of the bones and muscles (CC BY 4.0), the arm builder's
//! cartilage and ligaments, and the measured layers and fillers named there.
//! See [`label`] for the labelling, [`surface`] for the surfaces, and
//! `docs/plans/accurate-arm-baseline/reports/p13-arm-volume-pipeline.md` for
//! the round that built it.

// Voxel grids are indexed arrays whose indices are computed from their own
// dimensions; element access is the basic operation here, as in the
// `biomech` crate.
#![allow(clippy::indexing_slicing)]

pub mod bundles;
pub mod file;
pub mod grid;
pub mod grow;
pub mod label;
pub mod obstacle;
pub mod report;
pub mod rules;
pub mod section;
pub mod sources;
pub mod superficial;
pub mod surface;
pub mod voxelise;
pub mod voxels;

use std::path::{Path, PathBuf};

use grid::Grid;
use label::{keep_largest_pieces, Volume};
use rules::{BuildChoice, FillerChoice, Kind, Rules};
use surface::Surfaces;

#[derive(Debug, thiserror::Error)]
pub enum VolumeError {
    #[error("cannot read {path}: {source}")]
    Read {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("cannot write {path}: {source}")]
    Write {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("input: {0}")]
    Input(String),
    #[error("rules: {0}")]
    Rules(String),
    #[error("the rules are not valid TOML: {0}")]
    Toml(#[from] toml::de::Error),
    #[error("{0}")]
    Check(String),
}

/// The rules file, relative to the repository root.
pub const RULES: &str = "models/arm/volume/volume-rules.toml";

pub fn read_rules(root: &Path) -> Result<Rules, VolumeError> {
    Ok(toml::from_str(&sources::read(&root.join(RULES))?)?)
}

/// Everything one build makes.
pub struct Built {
    pub volume: Volume,
    /// The labels on the surface cells (padded by one cell of outside).
    pub cells: Grid,
    pub cell_labels: Vec<u8>,
    pub surfaces: Surfaces,
    /// Cells moved to keep one piece per bone and muscle on the surface
    /// cells.
    pub cell_pieces_moved: usize,
    /// Cells that joined a bone or muscle to reconnect the pieces the
    /// coarsening broke it into.
    pub cells_bridged: usize,
    /// Round V2: the soft tissues given to the solver as rigid obstacles.
    pub obstacles: Vec<obstacle::Obstacle>,
}

/// The rank of each label for ties and repairs: lower is kept.
pub fn ranks(volume: &Volume) -> Vec<u8> {
    volume.table.iter().map(|l| l.kind.priority()).collect()
}

/// Builds the volume and its surfaces.
pub fn build(
    root: &Path,
    rules: &Rules,
    filler: FillerChoice,
    build: BuildChoice,
) -> Result<Built, VolumeError> {
    let volume = label::build(root, rules, filler, build)?;
    let factor = (rules.grid.surface_cell_mm / rules.grid.voxel_mm).round() as usize;
    let rank = ranks(&volume);
    let (coarse, mut cells) = surface::coarsen(&volume.grid, &volume.labels, factor);
    let keep: Vec<bool> = volume
        .table
        .iter()
        .enumerate()
        .map(|(i, l)| i > 0 && matches!(l.kind, Kind::Bone | Kind::Muscle))
        .collect();
    let bridged = surface::bridge_pieces(
        &coarse,
        &mut cells,
        &volume.grid,
        &volume.labels,
        factor,
        &keep,
    );
    let (grid, mut padded) = {
        let mut moved = 0;
        for _ in 0..4 {
            moved += keep_largest_pieces(&coarse, &mut cells, &keep, None)
                .values()
                .sum::<usize>();
        }
        let (grid, padded) = surface::padded(&coarse, &cells);
        (grid, (padded, moved))
    };
    // A common tendon is drawn as one body with the muscle that carries it
    // (`file::SurfaceFile::body`, the builder's `joined`), so their union
    // must be edge-manifold too (tissue round 18: on the ulna shortened by
    // joint round 13 the triceps's tendon touched the long head along three
    // edges only, and the joined body was not closed).
    let id_of = |name: &str| volume.table.iter().position(|l| l.name == name);
    let mut group: Vec<u8> = (0..=u8::MAX).collect();
    for tendon in &rules.tendons {
        if let (Some(t), Some(c)) = (id_of(&tendon.name), id_of(&tendon.carried_by)) {
            if let (Ok(t), Ok(c)) = (u8::try_from(t), u8::try_from(c)) {
                group[t as usize] = c;
            }
        }
    }
    let mut repaired = 0;
    let mut unrepaired = 0;
    for round in 0..6 {
        let (changed, left) =
            surface::make_manifold_grouped(&grid, &mut padded.0, &rank, &group, 200);
        repaired += changed;
        unrepaired = left;
        if round == 5 {
            break;
        }
        let moved: usize = keep_largest_pieces(&grid, &mut padded.0, &keep, None)
            .values()
            .sum();
        padded.1 += moved;
        if moved == 0 {
            break;
        }
    }
    let mut surfaces = surface::extract(
        &grid,
        &padded.0,
        rules.surface.smoothing_rounds,
        rules.surface.cell_clamp,
    );
    surfaces.repaired = repaired;
    surfaces.unrepaired = unrepaired;
    let obstacles = obstacle::build(
        &volume,
        &rules.obstacles,
        factor,
        rules.surface.smoothing_rounds,
        rules.surface.cell_clamp,
    )?;
    Ok(Built {
        obstacles,
        volume,
        cells: grid,
        cell_labels: padded.0,
        surfaces,
        cell_pieces_moved: padded.1,
        cells_bridged: bridged,
    })
}

/// Writes `text` to `path`, or with `check` fails if the file differs.
pub fn emit(path: &Path, text: &str, check: bool) -> Result<(), VolumeError> {
    if check {
        let on_disk = std::fs::read_to_string(path).unwrap_or_default();
        if on_disk != text {
            return Err(VolumeError::Check(format!(
                "{} differs from a fresh build; run `cargo run --release -p arm_volume` and commit the result",
                path.display()
            )));
        }
        return Ok(());
    }
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|source| VolumeError::Write {
            path: parent.to_path_buf(),
            source,
        })?;
    }
    std::fs::write(path, text).map_err(|source| VolumeError::Write {
        path: path.to_path_buf(),
        source,
    })
}
