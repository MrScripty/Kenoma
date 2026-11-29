//! Shared pieces of the leverage, load-sharing and ligament labs: a planar
//! hinge built from the simulator's skeleton type, and small builders for
//! scene items, readouts and plot series.

use std::fmt::Display;

use biomech::multibody::{Joint, LinkSpec, Multibody};
use nalgebra::{Matrix3, Vector3};

use crate::view::{Frame, Item, PlotSpec, Readout, Role, Series, SeriesKind};
use crate::LabError;

/// Index of the fixed link of [`hinge`].
pub(super) const FIXED: usize = 0;
/// Index of the moving link of [`hinge`].
pub(super) const MOVING: usize = 1;

/// A bone fixed to the world and a second bone that turns about `axis`
/// through the world origin. Both link frames coincide with the world frame
/// when the joint coordinate is zero. Only the geometry is used by the labs,
/// so the mass properties are nominal.
pub(super) fn hinge(axis: Vector3<f64>) -> Result<Multibody, LabError> {
    let link = |name: &str, parent: Option<usize>, joint: Joint| LinkSpec {
        name: name.into(),
        parent,
        joint,
        rotation_in_parent: Matrix3::identity(),
        origin_in_parent: Vector3::zeros(),
        mass: 1.0,
        com: Vector3::new(0.0, -0.1, 0.0),
        inertia_about_com: Matrix3::identity() * 0.01,
    };
    Multibody::new(
        &[
            link("fixed bone", None, Joint::Fixed),
            link("moving bone", Some(FIXED), Joint::Revolute { axis }),
        ],
        Vector3::zeros(),
    )
    .map_err(model_error)
}

/// Wraps any model failure as the lab error that reports it to the reader.
pub(super) fn model_error(error: impl Display) -> LabError {
    LabError::Model(error.to_string())
}

/// The value of `x` in `[low, high]` at which the decreasing function
/// `residual` crosses zero, found by halving the interval; the nearer end
/// when the function does not change sign inside it.
pub(super) fn crossing(
    mut residual: impl FnMut(f64) -> Result<f64, LabError>,
    (mut low, mut high): (f64, f64),
) -> Result<f64, LabError> {
    if residual(low)? <= 0.0 {
        return Ok(low);
    }
    if residual(high)? >= 0.0 {
        return Ok(high);
    }
    for _ in 0..60 {
        let middle = 0.5 * (low + high);
        if residual(middle)? > 0.0 {
            low = middle;
        } else {
            high = middle;
        }
    }
    Ok(0.5 * (low + high))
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

/// A flat disc in the plane z = `depth`.
pub(super) fn disc(center: &Vector3<f64>, radius: f64, depth: f64, role: Role) -> Item {
    const SIDES: u32 = 48;
    let mut vertices = vec![[center.x, center.y, depth]];
    vertices.extend((0..SIDES).map(|i| {
        let angle = std::f64::consts::TAU * f64::from(i) / f64::from(SIDES);
        [
            center.x + radius * angle.cos(),
            center.y + radius * angle.sin(),
            depth,
        ]
    }));
    let triangles = (0..SIDES)
        .map(|i| [0, 1 + i, 1 + (i + 1) % SIDES])
        .collect();
    Item::Mesh {
        vertices,
        triangles,
        role,
    }
}

/// A numbered ruler standing upright: ticks run sideways and the numbers sit
/// `number_gap` to the right of the line (to the left when negative). The
/// viewers' own ruler ([`crate::view::Item::Ruler`]) always numbers an
/// upright ruler on its left; this one is for numbers on the right.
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
            let half = self.height * if major { 0.022 } else { 0.011 };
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

/// Published values drawn as markers, with the id of their source.
pub(super) fn measured(label: &str, points: Vec<[f64; 2]>, source: &str) -> Series {
    Series {
        label: label.into(),
        points,
        kind: SeriesKind::Measured,
        source: Some(source.into()),
    }
}
