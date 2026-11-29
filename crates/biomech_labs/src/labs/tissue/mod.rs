//! Labs for the deformable-tissue part of the book.
//!
//! The labs of this part share one body, so that a number worked out in one
//! chapter can be recognised in the next: a block of soft tissue 40 mm long
//! and 20 mm square, cut into bricks and solved by the simulator's own
//! tissue code.

mod ball_contact;
mod bending;
mod binding;
mod block;
mod bulge;
mod cylinder_squeeze;
mod deformation;
mod falling_side;
mod fibre_field;
mod fibres;
mod lattice_view;
mod lattice_volume;
mod newton;
mod newton_line;
mod sag;
mod shortening;
mod speed;
mod split_brick;
mod stress;
mod stress_inside;
mod stress_recovery;
pub(crate) mod surfaces;
mod tendon;

pub(crate) mod sheets;

use biomech::tissue::fibre::MuscleFibre;
use biomech::tissue::solid::{equilibrium, Material, NewtonOptions, NewtonReport};
use biomech::tissue::sparse::Held;
use nalgebra::Vector3;

use self::block::{model_error, Block};
use crate::view::{Item, PlotSpec, Readout, Role, Series, SeriesKind, Source};
use crate::{Lab, LabError};

pub(crate) const NAMES: &[&str] = &[
    "deformation-gradient",
    "stress-stretch",
    "muscle-bulge",
    "fibre-block",
    "tendon-block",
    "brick-bending",
    "newton-one-variable",
    "newton-steps",
    "lattice-from-surface",
    "split-brick",
    "fibre-field",
    "falling-side-block",
    "shortening-block",
    "ball-contact",
    "cylinder-squeeze",
    "binding-rules",
    "stress-inside",
    "stress-recovery",
    "sag-and-jiggle",
];

pub(crate) fn create(name: &str) -> Option<Result<Box<dyn Lab>, LabError>> {
    fn boxed<L: Lab + 'static>(lab: Result<L, LabError>) -> Result<Box<dyn Lab>, LabError> {
        lab.map(|lab| Box::new(lab) as Box<dyn Lab>)
    }
    match name {
        "deformation-gradient" => Some(boxed(deformation::DeformationLab::new())),
        "stress-stretch" => Some(boxed(stress::StressLab::new())),
        "muscle-bulge" => Some(boxed(bulge::BulgeLab::new())),
        "fibre-block" => Some(boxed(fibres::FibreLab::new())),
        "tendon-block" => Some(boxed(tendon::TendonLab::new())),
        "brick-bending" => Some(boxed(bending::BendingLab::new())),
        "newton-one-variable" => Some(boxed(newton_line::NewtonLineLab::new())),
        "newton-steps" => Some(boxed(newton::NewtonLab::new())),
        "lattice-from-surface" => Some(boxed(lattice_volume::LatticeVolumeLab::new())),
        "split-brick" => Some(boxed(split_brick::SplitBrickLab::new())),
        "fibre-field" => Some(boxed(fibre_field::FibreFieldLab::new())),
        "falling-side-block" => Some(boxed(falling_side::FallingSideLab::new())),
        "shortening-block" => Some(boxed(shortening::ShorteningLab::new())),
        "ball-contact" => Some(boxed(ball_contact::BallContactLab::new())),
        "cylinder-squeeze" => Some(boxed(cylinder_squeeze::CylinderSqueezeLab::new())),
        "binding-rules" => Some(boxed(binding::BindingLab::new())),
        "stress-inside" => Some(boxed(stress_inside::StressInsideLab::new())),
        "stress-recovery" => Some(boxed(stress_recovery::StressRecoveryLab::new())),
        "sag-and-jiggle" => Some(boxed(sag::SagLab::new())),
        _ => None,
    }
}

/// Length of the example block along its fibres, in metres.
const LENGTH: f64 = 0.04;
/// Side of the example block's square cross-section, in metres.
const SIDE: f64 = 0.02;
/// Bricks along the block's length and across each side.
const BRICKS: [usize; 3] = [4, 2, 2];
/// Shear modulus of relaxed muscle, in pascals: 5 kPa, the round figure
/// nearest the 5.2 kPa measured in the relaxed biceps of young adults with
/// the elbow at a right angle (source `eby2015`, Table 1).
const MUSCLE_SHEAR_MODULUS: f64 = 5.0e3;
/// Bulk modulus of muscle tissue in a published finite-element model of the
/// biceps, in pascals (source `blemker2005`, Table 2).
const MUSCLE_BULK_MODULUS: f64 = 1.0e7;
/// Greatest active stress along the fibres in the same model, in pascals
/// (source `blemker2005`, Table 2).
const PEAK_STRESS: f64 = 3.0e5;
/// Fibre strain at which passive stress equals the peak stress (the default
/// of the one-dimensional muscle model).
const PASSIVE_STRAIN_AT_PEAK: f64 = 0.6;

/// Cross-section of the example block, in square metres.
fn cross_section() -> f64 {
    SIDE * SIDE
}

fn block_size() -> Vector3<f64> {
    Vector3::new(LENGTH, SIDE, SIDE)
}

/// Muscle fibres at their optimal length in the block's reference shape.
fn muscle_fibre() -> MuscleFibre {
    MuscleFibre {
        peak_stress: PEAK_STRESS,
        reference_norm_length: 1.0,
        passive_strain_at_peak: PASSIVE_STRAIN_AT_PEAK,
        velocity_multiplier: 1.0,
    }
}

/// Muscle tissue: a soft ground substance that keeps its volume, with fibres.
fn muscle(bulk_modulus: f64) -> Material {
    Material {
        shear_modulus: MUSCLE_SHEAR_MODULUS,
        bulk_modulus,
        fibre_law: Some(Box::new(muscle_fibre())),
    }
}

/// Settings of the equilibrium search used by the labs: stop when no node
/// has more than `force_tolerance` newtons unbalanced.
fn newton_options(force_tolerance: f64, max_iterations: usize) -> NewtonOptions {
    NewtonOptions {
        force_tolerance,
        max_iterations,
        linear_tolerance: 1e-9,
        max_linear_iterations: 4000,
    }
}

/// Moves `x` to the balanced shape and reports how the search went. A search
/// that runs out of steps is an error, because every number the lab would
/// show afterwards would describe a shape that does not balance.
fn settle(
    block: &Block,
    x: &mut [Vector3<f64>],
    held: &[Held],
    loads: &[Vector3<f64>],
    activation: f64,
    force_tolerance: f64,
) -> Result<NewtonReport, LabError> {
    let options = newton_options(force_tolerance, 80);
    let report =
        equilibrium(&block.solid, x, held, loads, &[activation], &options).map_err(model_error)?;
    if report.converged {
        Ok(report)
    } else {
        Err(LabError::Model(format!(
            "the search for the balanced shape stopped after {} steps with {:.2e} N unbalanced",
            report.iterations, report.residual
        )))
    }
}

fn readout(label: &str, value: f64, unit: &str) -> Readout {
    Readout {
        label: label.into(),
        value: if value.abs() < 1e-12 { 0.0 } else { value },
        unit: unit.into(),
    }
}

fn plot_spec(name: &str, title: &str, x_label: &str, y_label: &str) -> PlotSpec {
    PlotSpec {
        name: name.into(),
        title: title.into(),
        x_label: x_label.into(),
        y_label: y_label.into(),
    }
}

fn source(id: &str, used_for: &str) -> Source {
    Source {
        id: id.into(),
        used_for: used_for.into(),
    }
}

fn model_series(label: &str, points: Vec<[f64; 2]>) -> Series {
    Series {
        label: label.into(),
        points,
        kind: SeriesKind::Model,
        source: None,
    }
}

/// A dashed comparison curve: an exact answer, or another model named in `label`.
fn dashed_series(label: &str, points: Vec<[f64; 2]>) -> Series {
    Series {
        label: label.into(),
        points,
        kind: SeriesKind::Exact,
        source: None,
    }
}

/// `count + 1` evenly spaced samples of `f` between `from` and `to`.
fn sample(from: f64, to: f64, count: u32, f: impl Fn(f64) -> f64) -> Vec<[f64; 2]> {
    (0..=count)
        .map(|index| {
            let x = from + (to - from) * f64::from(index) / f64::from(count);
            [x, f(x)]
        })
        .collect()
}

fn label(at: [f64; 3], text: impl Into<String>) -> Item {
    Item::Label {
        at,
        text: text.into(),
    }
}

fn arrow(from: [f64; 3], to: [f64; 3], role: Role, text: impl Into<String>) -> Item {
    Item::Arrow {
        from,
        to,
        role,
        label: text.into(),
    }
}

fn line(points: Vec<[f64; 3]>, role: Role) -> Item {
    Item::Line { points, role }
}

/// A horizontal ruler in millimetres from x = `from` to x = `to` (metres) at
/// height `y`, in the plane z = `z`, with a tick every `tick` metres and a
/// number on every `major`-th tick.
fn ruler_mm(from: f64, to: f64, y: f64, z: f64, tick: f64, major: u32) -> Item {
    Item::Ruler {
        from: [from, y, z],
        to: [to, y, z],
        ticks: ((to - from) / tick).round() as u32,
        major,
        value_from: 1000.0 * from,
        value_to: 1000.0 * to,
        unit: "mm".into(),
    }
}

/// A vertical ruler in millimetres at `x`, from y = `from` to y = `to`
/// (metres), in the plane z = `z`: a tick every `tick` metres and a number on
/// every `major`-th tick. The viewers write the numbers on its left, the side
/// away from the block.
fn upright_ruler_mm(x: f64, from: f64, to: f64, z: f64, tick: f64, major: u32) -> Item {
    Item::Ruler {
        from: [x, from, z],
        to: [x, to, z],
        ticks: ((to - from) / tick).round().max(1.0) as u32,
        major,
        value_from: 1000.0 * from,
        value_to: 1000.0 * to,
        unit: "mm".into(),
    }
}
