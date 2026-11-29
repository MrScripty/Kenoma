//! Labs for the rigid-mechanics part of the book.
//!
//! The labs of this part share one body, so that a number worked out in one
//! chapter can be recognised in the next: a light rigid rod, as long as a
//! forearm, turning about one end and carrying a weight at the other.

mod energy;
mod force;
mod holding;
mod rotational_inertia;
mod time_stepping;
mod torque;

use biomech::multibody::{Joint, LinkSpec, Multibody, MultibodyError};
use nalgebra::{DVector, Matrix3, Vector3, Vector6};

use crate::view::{Frame, Item, PlotSpec, Readout, Role, Series, SeriesKind};
use crate::{Lab, LabError};

pub(crate) const NAMES: &[&str] = &[
    "force",
    "torque",
    "holding",
    "rotational-inertia",
    "energy",
    "time-stepping",
];

pub(crate) fn create(name: &str) -> Option<Result<Box<dyn Lab>, LabError>> {
    fn boxed<L: Lab + 'static>(lab: Result<L, LabError>) -> Result<Box<dyn Lab>, LabError> {
        lab.map(|lab| Box::new(lab) as Box<dyn Lab>)
    }
    match name {
        "force" => Some(Ok(Box::new(force::ForceLab::new()))),
        "torque" => Some(Ok(Box::new(torque::TorqueLab::new()))),
        "holding" => Some(boxed(holding::HoldingLab::new())),
        "rotational-inertia" => Some(boxed(rotational_inertia::RotationalInertiaLab::new())),
        "energy" => Some(boxed(energy::EnergyLab::new())),
        "time-stepping" => Some(boxed(time_stepping::TimeSteppingLab::new())),
        _ => None,
    }
}

/// Acceleration of free fall in m/s²: the standard value 9.806 65 rounded to
/// three figures (source `nist-standard-gravity`).
const GRAVITY: f64 = 9.81;
/// Length of the rod from its pivot to the weight, in metres. Chosen as a
/// round figure close to the distance from an adult's elbow to the palm.
const ROD_LENGTH: f64 = 0.35;
/// Mass of the weight at the end of the rod in the worked examples, in kilograms.
const WEIGHT_MASS: f64 = 2.0;

/// Points of one plotted curve, as `[x, y]` pairs.
type Curve = Vec<[f64; 2]>;

fn model_error(error: MultibodyError) -> LabError {
    LabError::Model(error.to_string())
}

/// A one-coordinate state vector.
fn scalar(value: f64) -> DVector<f64> {
    DVector::from_element(1, value)
}

/// A point mass on a light rigid rod hanging from a hinge at the origin.
///
/// The hinge turns about the z axis. The coordinate is the angle of the rod
/// from hanging straight down, positive counter-clockwise seen from +z, so a
/// positive angle carries the weight toward +x.
fn hanging_weight(mass: f64, length: f64) -> Result<Multibody, LabError> {
    let link = LinkSpec {
        name: "weight".into(),
        parent: None,
        joint: Joint::Revolute { axis: Vector3::z() },
        rotation_in_parent: Matrix3::identity(),
        origin_in_parent: Vector3::zeros(),
        mass,
        com: Vector3::new(0.0, -length, 0.0),
        inertia_about_com: Matrix3::zeros(),
    };
    Multibody::new(&[link], Vector3::new(0.0, -GRAVITY, 0.0)).map_err(model_error)
}

/// Raises `value` steadily toward `last` at `rate` per second for at most
/// `seconds`, stopping exactly at `last`. Returns the new value and the time
/// the move took.
fn sweep(value: f64, last: f64, rate: f64, seconds: f64) -> (f64, f64) {
    let room = last - value;
    let seconds = seconds.max(0.0);
    if room <= 0.0 {
        (value, 0.0)
    } else if rate * seconds >= room {
        (last, room / rate)
    } else {
        (value + rate * seconds, seconds)
    }
}

/// The moment part of a spatial force `[n; f]`: the torque about the frame origin.
fn moment(spatial_force: &Vector6<f64>) -> Vector3<f64> {
    Vector3::new(spatial_force.x, spatial_force.y, spatial_force.z)
}

/// The frame shown when a model cannot produce its picture: the reason, and nothing else.
fn failed_frame(time: f64, error: &LabError) -> Frame {
    Frame {
        time,
        readouts: Vec::new(),
        scene: Vec::new(),
        plots: Vec::new(),
        notice: format!("This laboratory could not draw its model: {error}"),
    }
}

fn readout(label: &str, value: f64, unit: &str) -> Readout {
    Readout {
        label: label.into(),
        value,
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

fn series(label: &str, points: Curve, kind: SeriesKind) -> Series {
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

fn point(v: &Vector3<f64>) -> [f64; 3] {
    [v.x, v.y, v.z]
}

/// A torque about the unit `axis` through `at`, drawn as an arrow along that
/// axis with its value written just beyond the tip. By the right-hand rule the
/// arrow points along `axis` for a positive torque and against it for a
/// negative one. Nothing is drawn for a zero torque.
fn torque_arrow(at: &Vector3<f64>, axis: &Vector3<f64>, torque: f64, scale: f64) -> Vec<Item> {
    if torque.abs() <= 1e-9 {
        return Vec::new();
    }
    let tip = at + axis * (scale * torque);
    vec![
        Item::Arrow {
            from: point(at),
            to: point(&tip),
            role: Role::Accent,
            label: String::new(),
        },
        label(
            point(&(tip + axis * (0.05 * torque.signum()))),
            format!("torque {torque:+.2} N·m"),
        ),
    ]
}

/// The table that a lab's rod lies on: the outline of a rectangle in the
/// plane y = 0, centred at (`x`, `z`), with its name at the far right corner.
/// Only the outline is drawn, so that nothing lying on the table loses contrast.
fn table((x, z): (f64, f64), (half_x, half_z): (f64, f64)) -> [Item; 2] {
    let corner = |side_x: f64, side_z: f64| [x + side_x * half_x, 0.0, z + side_z * half_z];
    [
        Item::Line {
            points: vec![
                corner(-1.0, -1.0),
                corner(1.0, -1.0),
                corner(1.0, 1.0),
                corner(-1.0, 1.0),
                corner(-1.0, -1.0),
            ],
            role: Role::Guide,
        },
        label([x + half_x - 0.07, 0.0, z - half_z + 0.035], "table"),
    ]
}

/// A small square corner at `corner`, marking that the directions `a` and `b`
/// (unit vectors) meet at a right angle.
fn right_angle_mark(corner: &Vector3<f64>, a: &Vector3<f64>, b: &Vector3<f64>, size: f64) -> Item {
    Item::Line {
        points: vec![
            point(&(corner + a * size)),
            point(&(corner + a * size + b * size)),
            point(&(corner + b * size)),
        ],
        role: Role::Guide,
    }
}

/// A numbered ruler drawn from lines and labels. The viewer's own ruler item
/// always draws its ticks vertically, which suits a horizontal ruler seen from
/// the side; this one takes the direction of its ticks from the lab.
struct Ruler<'a> {
    from: Vector3<f64>,
    to: Vector3<f64>,
    /// Number of equal divisions; every `major`-th tick is longer and numbered.
    ticks: u32,
    major: u32,
    /// Values at `from` and at `to`, in `unit`.
    values: (f64, f64),
    unit: &'a str,
    /// Unit vector along which the ticks are drawn, across the ruler.
    across: Vector3<f64>,
    /// Where each number sits relative to its tick, in metres.
    number_offset: Vector3<f64>,
    /// Whether the tick at `from` is numbered. A ruler that starts at a
    /// labelled pivot leaves its zero unwritten to keep the pivot clear.
    number_at_start: bool,
}

impl Ruler<'_> {
    fn items(&self) -> Vec<Item> {
        let length = (self.to - self.from).norm();
        let mut items = vec![Item::Line {
            points: vec![point(&self.from), point(&self.to)],
            role: Role::Guide,
        }];
        for tick in 0..=self.ticks {
            let fraction = f64::from(tick) / f64::from(self.ticks.max(1));
            let at = self.from + (self.to - self.from) * fraction;
            let is_major = self.major > 0 && tick % self.major == 0;
            let half = self.across * (length * if is_major { 0.03 } else { 0.018 });
            items.push(Item::Line {
                points: vec![point(&(at - half)), point(&(at + half))],
                role: Role::Guide,
            });
            if is_major && (tick > 0 || self.number_at_start) {
                let value = self.values.0 + (self.values.1 - self.values.0) * fraction;
                // Three decimals at most, without trailing zeros, as the viewer writes its rulers.
                let number = format!("{value:.3}");
                let number = number.trim_end_matches('0').trim_end_matches('.');
                items.push(label(
                    point(&(at + self.number_offset)),
                    format!("{number} {}", self.unit),
                ));
            }
        }
        items
    }
}
