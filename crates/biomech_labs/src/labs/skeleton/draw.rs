//! Small builders shared by the skeleton labs for scene items, readouts and plots.

use biomech::multibody::MultibodyError;
use nalgebra::Vector3;

use crate::view::{Item, PlotSpec, Readout, Role, Series, SeriesKind};
use crate::LabError;

pub(crate) fn model_error(error: MultibodyError) -> LabError {
    LabError::Model(error.to_string())
}

pub(crate) fn point(v: &Vector3<f64>) -> [f64; 3] {
    [v.x, v.y, v.z]
}

pub(crate) fn sphere(center: &Vector3<f64>, radius: f64, role: Role) -> Item {
    Item::Sphere {
        center: point(center),
        radius,
        role,
    }
}

pub(crate) fn capsule(from: &Vector3<f64>, to: &Vector3<f64>, radius: f64, role: Role) -> Item {
    Item::Capsule {
        from: point(from),
        to: point(to),
        radius,
        role,
    }
}

pub(crate) fn line(points: &[Vector3<f64>], role: Role) -> Item {
    Item::Line {
        points: points.iter().map(point).collect(),
        role,
    }
}

pub(crate) fn arrow(from: &Vector3<f64>, to: &Vector3<f64>, role: Role, label: String) -> Item {
    Item::Arrow {
        from: point(from),
        to: point(to),
        role,
        label,
    }
}

pub(crate) fn label(at: &Vector3<f64>, text: String) -> Item {
    Item::Label {
        at: point(at),
        text,
    }
}

/// An arc about `center` from the direction `start`, sweeping `angle` radians about `axis`.
pub(crate) fn arc(
    center: &Vector3<f64>,
    start: &Vector3<f64>,
    axis: &Vector3<f64>,
    angle: f64,
    radius: f64,
    label: String,
) -> Item {
    Item::Arc {
        center: point(center),
        start: point(start),
        axis: point(axis),
        angle,
        radius,
        label,
    }
}

/// The outline of a round bar with flat ends: a circle at each end joined by straight lines.
pub(crate) fn wire_cylinder(
    scene: &mut Vec<Item>,
    from: &Vector3<f64>,
    to: &Vector3<f64>,
    radius: f64,
    role: Role,
) {
    let along = (to - from).normalize();
    let helper = if along.x.abs() < 0.9 {
        Vector3::x()
    } else {
        Vector3::y()
    };
    let u = along.cross(&helper).normalize();
    let v = along.cross(&u);
    let rim = |turn: f64| (u * turn.cos() + v * turn.sin()) * radius;
    for end in [from, to] {
        let circle: Vec<Vector3<f64>> = (0..=36)
            .map(|i| end + rim(f64::from(i) * std::f64::consts::PI / 18.0))
            .collect();
        scene.push(line(&circle, role));
    }
    for side in 0..8 {
        let offset = rim(f64::from(side) * std::f64::consts::FRAC_PI_4);
        scene.push(line(&[from + offset, to + offset], role));
    }
}

/// Rounding dust, anything below a millionth, shown as exactly zero.
pub(crate) fn settle(value: f64) -> f64 {
    if value.abs() < 1e-6 {
        0.0
    } else {
        value
    }
}

pub(crate) fn readout(label: &str, value: f64, unit: &str) -> Readout {
    Readout {
        label: label.into(),
        value,
        unit: unit.into(),
    }
}

pub(crate) fn plot_spec(name: &str, title: &str, x_label: &str, y_label: &str) -> PlotSpec {
    PlotSpec {
        name: name.into(),
        title: title.into(),
        x_label: x_label.into(),
        y_label: y_label.into(),
    }
}

pub(crate) fn series(label: &str, points: Vec<[f64; 2]>, kind: SeriesKind) -> Series {
    Series {
        label: label.into(),
        points,
        kind,
        source: None,
    }
}
