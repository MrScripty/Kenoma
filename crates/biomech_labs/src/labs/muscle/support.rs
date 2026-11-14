//! Shared pieces of the muscle–tendon labs: the example muscle and small
//! constructors for view items.

use crate::view::{Item, PlotSpec, Readout, Role, Series, SeriesKind, Source};

/// The example muscle of the fibre and tendon chapters: the long head of
/// biceps brachii as measured in cadavers by Murray, Buchanan & Delp (2000,
/// Table 2), with the specific tension Holzbaur, Murray & Delp (2005) paired
/// with those cadaver cross-sections.
pub(super) mod biceps {
    /// Optimal fascicle length, in metres (12.8 cm).
    pub(crate) const OPTIMAL_FIBRE_LENGTH: f64 = 0.128;
    /// Physiological cross-sectional area, in square centimetres.
    pub(crate) const PCSA_CM2: f64 = 2.5;
    /// Specific tension, in newtons per square centimetre.
    pub(crate) const SPECIFIC_TENSION: f64 = 140.0;
    /// Maximum isometric force, in newtons: 2.5 cm² × 140 N/cm².
    pub(crate) const MAX_ISOMETRIC_FORCE: f64 = PCSA_CM2 * SPECIFIC_TENSION;
    /// Tendon length, in metres (22.9 cm), taken as the slack length.
    pub(crate) const TENDON_SLACK_LENGTH: f64 = 0.229;
    /// Maximum shortening velocity, in optimal fibre lengths per second (model default).
    pub(crate) const MAX_VELOCITY: f64 = 10.0;
}

pub(super) fn readout(label: &str, value: f64, unit: &str) -> Readout {
    Readout {
        label: label.into(),
        value,
        unit: unit.into(),
    }
}

pub(super) fn plot_spec(name: &str, title: &str, x_label: &str, y_label: &str) -> PlotSpec {
    PlotSpec {
        name: name.into(),
        title: title.into(),
        x_label: x_label.into(),
        y_label: y_label.into(),
    }
}

pub(super) fn source(id: &str, used_for: &str) -> Source {
    Source {
        id: id.into(),
        used_for: used_for.into(),
    }
}

pub(super) fn model_series(label: &str, points: Vec<[f64; 2]>) -> Series {
    Series {
        label: label.into(),
        points,
        kind: SeriesKind::Model,
        source: None,
    }
}

/// A dashed comparison curve, with the source it comes from when it has one.
pub(super) fn dashed_series(label: &str, points: Vec<[f64; 2]>, source: Option<&str>) -> Series {
    Series {
        label: label.into(),
        points,
        kind: SeriesKind::Exact,
        source: source.map(Into::into),
    }
}

pub(super) fn measured_series(label: &str, points: Vec<[f64; 2]>, source: &str) -> Series {
    Series {
        label: label.into(),
        points,
        kind: SeriesKind::Measured,
        source: Some(source.into()),
    }
}

/// `count + 1` evenly spaced samples of `f` between `from` and `to`.
pub(super) fn sample(from: f64, to: f64, count: u32, f: impl Fn(f64) -> f64) -> Vec<[f64; 2]> {
    (0..=count)
        .map(|index| {
            let x = from + (to - from) * f64::from(index) / f64::from(count);
            [x, f(x)]
        })
        .collect()
}

/// A rectangular bar lying along +x from `x0` to `x1`, centred on `(y, z)`.
pub(super) fn bar(x0: f64, x1: f64, y: f64, z: f64, half: [f64; 2], role: Role) -> Item {
    Item::Box {
        center: [0.5 * (x0 + x1), y, z],
        half_extents: [0.5 * (x1 - x0).abs().max(1e-9), half[0], half[1]],
        axes: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        role,
    }
}

pub(super) fn label(at: [f64; 3], text: impl Into<String>) -> Item {
    Item::Label {
        at,
        text: text.into(),
    }
}

pub(super) fn line(points: Vec<[f64; 3]>, role: Role) -> Item {
    Item::Line { points, role }
}

pub(super) fn arrow(from: [f64; 3], to: [f64; 3], role: Role, text: impl Into<String>) -> Item {
    Item::Arrow {
        from,
        to,
        role,
        label: text.into(),
    }
}

/// A horizontal ruler from `x0` to `x1` at height `y` whose labels run from
/// `value_from` to `value_to`.
#[allow(clippy::too_many_arguments)]
pub(super) fn ruler(
    x0: f64,
    x1: f64,
    y: f64,
    (ticks, major): (u32, u32),
    (value_from, value_to): (f64, f64),
    unit: &str,
) -> Item {
    Item::Ruler {
        from: [x0, y, 0.0],
        to: [x1, y, 0.0],
        ticks,
        major,
        value_from,
        value_to,
        unit: unit.into(),
    }
}
