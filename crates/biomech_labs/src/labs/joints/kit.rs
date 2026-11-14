//! Small builders shared by the real-joint labs for scene items, readouts
//! and plot series.

use std::fmt::Display;

use nalgebra::Vector3;

use crate::view::{Frame, Item, PlotSpec, Readout, Role, Series, SeriesKind, Source};
use crate::LabError;

/// Wraps any model failure as the lab error that reports it to the reader.
pub(super) fn model_error(error: impl Display) -> LabError {
    LabError::Model(error.to_string())
}

pub(super) fn point(v: &Vector3<f64>) -> [f64; 3] {
    [v.x, v.y, v.z]
}

pub(super) fn readout(label: &str, value: f64, unit: &str) -> Readout {
    // Rounding noise is reported as exactly zero.
    let value = if value.abs() < 1e-12 { 0.0 } else { value };
    Readout {
        label: label.into(),
        value,
        unit: unit.into(),
    }
}

pub(super) fn label(at: &Vector3<f64>, text: impl Into<String>) -> Item {
    Item::Label {
        at: point(at),
        text: text.into(),
    }
}

pub(super) fn sphere(center: &Vector3<f64>, radius: f64, role: Role) -> Item {
    Item::Sphere {
        center: point(center),
        radius,
        role,
    }
}

pub(super) fn capsule(from: &Vector3<f64>, to: &Vector3<f64>, radius: f64, role: Role) -> Item {
    Item::Capsule {
        from: point(from),
        to: point(to),
        radius,
        role,
    }
}

pub(super) fn line(points: &[Vector3<f64>], role: Role) -> Item {
    Item::Line {
        points: points.iter().map(point).collect(),
        role,
    }
}

pub(super) fn arrow(
    from: &Vector3<f64>,
    to: &Vector3<f64>,
    role: Role,
    text: impl Into<String>,
) -> Item {
    Item::Arrow {
        from: point(from),
        to: point(to),
        role,
        label: text.into(),
    }
}

/// A polyline drawn as a chain of round bars, so that it has visible thickness.
pub(super) fn cord(points: &[Vector3<f64>], radius: f64, role: Role) -> Vec<Item> {
    points
        .windows(2)
        .filter_map(|pair| match pair {
            [from, to] => Some(capsule(from, to, radius, role)),
            _ => None,
        })
        .collect()
}

/// A flat rectangle in the plane z = `depth`, between two opposite corners.
pub(super) fn panel(low: (f64, f64), high: (f64, f64), depth: f64, role: Role) -> Item {
    Item::Mesh {
        vertices: vec![
            [low.0, low.1, depth],
            [high.0, low.1, depth],
            [high.0, high.1, depth],
            [low.0, high.1, depth],
        ],
        triangles: vec![[0, 1, 2], [0, 2, 3]],
        role,
    }
}

/// A numbered ruler between two points of the plane z = 0.
#[allow(clippy::too_many_arguments)]
pub(super) fn ruler(
    from: (f64, f64),
    to: (f64, f64),
    (ticks, major): (u32, u32),
    (value_from, value_to): (f64, f64),
    unit: &str,
) -> Item {
    Item::Ruler {
        from: [from.0, from.1, 0.0],
        to: [to.0, to.1, 0.0],
        ticks,
        major,
        value_from,
        value_to,
        unit: unit.into(),
    }
}

/// A numbered ruler standing upright, which the viewer's own ruler does not
/// draw well: ticks run sideways and the numbers sit `number_gap` beside the
/// line (to its left when negative).
pub(super) struct Upright<'a> {
    pub at: (f64, f64),
    pub height: f64,
    pub ticks: u32,
    /// Every `major`-th tick is longer and numbered.
    pub major: u32,
    pub value_from: f64,
    pub value_to: f64,
    pub unit: &'a str,
    pub number_gap: f64,
}

impl Upright<'_> {
    pub(super) fn items(&self) -> Vec<Item> {
        let (x, y) = self.at;
        let mut comb = Vec::new();
        let mut items = Vec::new();
        let ticks = self.ticks.max(1);
        for i in 0..=ticks {
            let fraction = f64::from(i) / f64::from(ticks);
            let height = y + self.height * fraction;
            let major = self.major > 0 && i % self.major == 0;
            let half = self.height.abs() * if major { 0.022 } else { 0.011 };
            let here = Vector3::new(x, height, 0.0);
            comb.extend([
                here,
                Vector3::new(x - half, height, 0.0),
                Vector3::new(x + half, height, 0.0),
                here,
            ]);
            if major {
                let value = self.value_from + (self.value_to - self.value_from) * fraction;
                let text = format!("{} {}", trimmed(value, 2), self.unit);
                items.push(label(
                    &Vector3::new(x + self.number_gap, height, 0.0),
                    text.trim(),
                ));
            }
        }
        items.insert(0, line(&comb, Role::Guide));
        items
    }
}

/// A number with at most `decimals` decimals and no trailing zeros.
pub(super) fn trimmed(value: f64, decimals: usize) -> String {
    let text = format!("{value:.decimals$}");
    let text = if text.contains('.') {
        text.trim_end_matches('0').trim_end_matches('.')
    } else {
        text.as_str()
    };
    if text.is_empty() || text == "-0" {
        "0".into()
    } else {
        text.into()
    }
}

pub(super) fn plot(name: &str, title: &str, x_label: &str, y_label: &str) -> PlotSpec {
    PlotSpec {
        name: name.into(),
        title: title.into(),
        x_label: x_label.into(),
        y_label: y_label.into(),
    }
}

pub(super) fn series(label: &str, points: Vec<[f64; 2]>, kind: SeriesKind) -> Series {
    Series {
        label: label.into(),
        points,
        kind,
        source: None,
    }
}

/// Published values drawn as markers, with the id of their source.
pub(super) fn measured(label: &str, points: Vec<[f64; 2]>, source: &str) -> Series {
    Series {
        label: label.into(),
        points,
        kind: SeriesKind::Measured,
        source: Some(source.into()),
    }
}

pub(super) fn source(id: &str, used_for: &str) -> Source {
    Source {
        id: id.into(),
        used_for: used_for.into(),
    }
}

/// The frame shown when the model cannot be evaluated for the chosen controls.
pub(super) fn stopped(time: f64, error: &LabError) -> Frame {
    Frame {
        time,
        readouts: Vec::new(),
        scene: Vec::new(),
        plots: Vec::new(),
        notice: format!("The model could not be evaluated: {error}"),
    }
}

/// A fraction that rises from 0 to 1 and falls back to 0 as `phase` runs
/// from 0 to 1.
pub(super) fn there_and_back(phase: f64) -> f64 {
    1.0 - (2.0 * phase.clamp(0.0, 1.0) - 1.0).abs()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_are_trimmed_and_the_swing_returns() {
        assert_eq!(trimmed(1.50, 2), "1.5");
        assert_eq!(trimmed(-0.001, 2), "0");
        assert_eq!(trimmed(12.0, 0), "12");
        assert_eq!(there_and_back(0.0), 0.0);
        assert_eq!(there_and_back(0.5), 1.0);
        assert_eq!(there_and_back(1.0), 0.0);
        assert_eq!(there_and_back(0.25), 0.5);
    }
}
