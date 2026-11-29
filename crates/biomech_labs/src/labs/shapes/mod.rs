//! Labs for the part "Shapes from numbers": a muscle fitted with a few
//! numbers, fibres drawn in a cube and carried into the muscle, and meshes
//! of bricks that follow the muscle. Geometry comes from
//! `biomech::shape`; nothing here is solved for balance.

mod fibre_template;
mod o_grid;
mod section_fit;

use crate::view::{Item, PlotSpec, Readout, Role, Series, SeriesKind, Source};
use crate::{Lab, LabError};

pub(crate) const NAMES: &[&str] = &["section-fit", "fibre-template", "muscle-o-grid"];

pub(crate) fn create(name: &str) -> Option<Result<Box<dyn Lab>, LabError>> {
    fn boxed<L: Lab + 'static>(lab: Result<L, LabError>) -> Result<Box<dyn Lab>, LabError> {
        lab.map(|lab| Box::new(lab) as Box<dyn Lab>)
    }
    match name {
        "section-fit" => Some(boxed(section_fit::SectionFitLab::new())),
        "fibre-template" => Some(boxed(fibre_template::FibreTemplateLab::new())),
        "muscle-o-grid" => Some(boxed(o_grid::OGridLab::new())),
        _ => None,
    }
}

fn shape_error(error: biomech::shape::ShapeError) -> LabError {
    LabError::Model(error.to_string())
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

fn series(label: &str, points: Vec<[f64; 2]>, kind: SeriesKind) -> Series {
    Series {
        label: label.into(),
        points,
        kind,
        source: None,
    }
}

fn label(at: [f64; 3], text: impl Into<String>) -> Item {
    Item::Label {
        at,
        text: text.into(),
    }
}

fn line(points: Vec<[f64; 3]>, role: Role) -> Item {
    Item::Line { points, role }
}

/// A level ruler in millimetres under a drawing: true positions `from` to
/// `to` (metres) drawn at `drawn` times their size, at height `y` and depth
/// `z` (drawn metres), a tick every `tick` true metres.
fn ruler(from: f64, to: f64, drawn: f64, y: f64, z: f64, tick: f64) -> Item {
    let start = (from / tick).floor() * tick;
    let end = (to / tick).ceil() * tick;
    Item::Ruler {
        from: [drawn * start, y, z],
        to: [drawn * end, y, z],
        ticks: ((end - start) / tick).round().max(1.0) as u32,
        major: 2,
        value_from: 1e3 * start,
        value_to: 1e3 * end,
        unit: "mm".into(),
    }
}

/// The value below which `share` of `values` lie (nearest rank).
fn percentile(values: &[f64], share: f64) -> f64 {
    let mut sorted: Vec<f64> = values.iter().copied().filter(|v| v.is_finite()).collect();
    if sorted.is_empty() {
        return 0.0;
    }
    sorted.sort_by(f64::total_cmp);
    let rank = ((share * sorted.len() as f64).ceil() as usize).clamp(1, sorted.len());
    sorted.get(rank - 1).copied().unwrap_or(0.0)
}
