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

/// A number with at most two decimals and no trailing zeros.
fn tidy(value: f64) -> String {
    let text = format!("{value:.2}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    if text == "-0" {
        "0".into()
    } else {
        text.into()
    }
}

/// A numbered ruler along any direction. `ticks` equal divisions run from
/// `from` to `to`; every `major`-th tick is longer and labelled with its
/// value, which runs linearly from `value_from` to `value_to`. Ticks and
/// numbers are drawn toward `across`, a unit vector perpendicular to the ruler.
#[allow(clippy::too_many_arguments)]
pub(crate) fn ruler(
    scene: &mut Vec<Item>,
    from: &Vector3<f64>,
    to: &Vector3<f64>,
    ticks: u32,
    major: u32,
    (value_from, value_to): (f64, f64),
    unit: &str,
    across: &Vector3<f64>,
) {
    let length = (to - from).norm();
    scene.push(line(&[*from, *to], Role::Guide));
    for index in 0..=ticks {
        let fraction = f64::from(index) / f64::from(ticks.max(1));
        let at = from + (to - from) * fraction;
        let is_major = major > 0 && index % major == 0;
        let reach = length * if is_major { 0.03 } else { 0.015 };
        scene.push(line(&[at, at + across * reach], Role::Guide));
        if is_major {
            let value = value_from + (value_to - value_from) * fraction;
            scene.push(label(
                &(at + across * (reach + length * 0.055)),
                format!("{} {unit}", tidy(value)).trim().to_string(),
            ));
        }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ruler_numbers_are_short() {
        assert_eq!(tidy(0.30000000000000004), "0.3");
        assert_eq!(tidy(-0.0), "0");
        assert_eq!(tidy(1.0), "1");
        assert_eq!(tidy(-0.25), "-0.25");
    }

    #[test]
    fn ruler_labels_every_major_tick() {
        let mut scene = Vec::new();
        ruler(
            &mut scene,
            &Vector3::zeros(),
            &Vector3::new(0.0, -0.6, 0.0),
            12,
            4,
            (0.0, 0.6),
            "m",
            &-Vector3::x(),
        );
        let labels: Vec<_> = scene
            .iter()
            .filter_map(|item| match item {
                Item::Label { text, .. } => Some(text.as_str()),
                _ => None,
            })
            .collect();
        assert_eq!(labels, ["0 m", "0.2 m", "0.4 m", "0.6 m"]);
    }
}
