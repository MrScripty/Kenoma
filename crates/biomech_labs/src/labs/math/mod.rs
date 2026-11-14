//! Labs for the mathematics toolkit part of the book.
//!
//! These labs have no mechanics of their own. They draw arrows, blocks and
//! curves from the same linear-algebra library and integrator the simulator
//! uses, so the numbers a reader sees are the numbers later chapters rely on.

mod adding_up;
mod cross_product;
mod dot_product;
mod gradient;
mod matrix_order;
mod matrix_transform;
mod slope;
mod vector_sum;

use nalgebra::Vector3;

use crate::view::{Item, Readout, Role};
use crate::{Lab, LabError};

pub(crate) const NAMES: &[&str] = &[
    "vector-sum",
    "dot-product",
    "cross-product",
    "matrix-transform",
    "matrix-order",
    "slope",
    "gradient",
    "adding-up",
];

pub(crate) fn create(name: &str) -> Option<Result<Box<dyn Lab>, LabError>> {
    let lab: Box<dyn Lab> = match name {
        "vector-sum" => Box::new(vector_sum::VectorSumLab::new()),
        "dot-product" => Box::new(dot_product::DotProductLab::new()),
        "cross-product" => Box::new(cross_product::CrossProductLab::new()),
        "matrix-transform" => Box::new(matrix_transform::MatrixTransformLab::new()),
        "matrix-order" => Box::new(matrix_order::MatrixOrderLab::new()),
        "slope" => Box::new(slope::SlopeLab::new()),
        "gradient" => Box::new(gradient::GradientLab::new()),
        "adding-up" => Box::new(adding_up::AddingUpLab::new()),
        _ => return None,
    };
    Some(Ok(lab))
}

/// Rounding noise smaller than this is reported as exactly zero.
const ROUNDING_NOISE: f64 = 1e-12;
/// Two arrows count as parallel when the sine of the angle between them is below this.
const PARALLEL: f64 = 1e-9;
/// Tick lengths as a fraction of a ruler's length, matching the viewer's own ruler.
const MAJOR_TICK: f64 = 0.022;
const MINOR_TICK: f64 = 0.011;

fn quiet(value: f64) -> f64 {
    if value.abs() < ROUNDING_NOISE {
        0.0
    } else {
        value
    }
}

fn readout(label: &str, value: f64, unit: &str) -> Readout {
    Readout {
        label: label.into(),
        value: quiet(value),
        unit: unit.into(),
    }
}

fn point(v: &Vector3<f64>) -> [f64; 3] {
    [v.x, v.y, v.z]
}

/// A number for a scene label: two decimals at most, without trailing zeros.
fn number(value: f64) -> String {
    let text = format!("{:.2}", quiet(value));
    let text = text.trim_end_matches('0').trim_end_matches('.');
    if text.is_empty() || text == "-0" {
        "0".into()
    } else {
        text.into()
    }
}

/// The three components of an arrow for a scene label, such as `(0.1, -0.3, 0)`.
fn triple(v: &Vector3<f64>) -> String {
    format!("({}, {}, {})", number(v.x), number(v.y), number(v.z))
}

fn label(at: &Vector3<f64>, text: impl Into<String>) -> Item {
    Item::Label {
        at: point(at),
        text: text.into(),
    }
}

fn arrow(from: &Vector3<f64>, to: &Vector3<f64>, role: Role, text: impl Into<String>) -> Item {
    Item::Arrow {
        from: point(from),
        to: point(to),
        role,
        label: text.into(),
    }
}

fn line(points: &[Vector3<f64>], role: Role) -> Item {
    Item::Line {
        points: points.iter().map(point).collect(),
        role,
    }
}

fn sphere(center: &Vector3<f64>, radius: f64, role: Role) -> Item {
    Item::Sphere {
        center: point(center),
        radius,
        role,
    }
}

/// The unit arrow along `v`, or `fallback` when `v` has no length.
fn unit_or(v: &Vector3<f64>, fallback: Vector3<f64>) -> Vector3<f64> {
    v.try_normalize(ROUNDING_NOISE).unwrap_or(fallback)
}

/// The angle between two arrows in radians, from 0 to π. An arrow of zero
/// length has no direction, and the angle is then reported as zero.
fn angle_between(a: &Vector3<f64>, b: &Vector3<f64>) -> f64 {
    a.cross(b).norm().atan2(a.dot(b))
}

/// The unit axis about which `a` turns toward `b` the short way round.
/// Parallel arrows have no such axis; a direction square to `a` is used
/// instead, the world z axis when `a` lies in the x–y plane.
fn turning_axis(a: &Vector3<f64>, b: &Vector3<f64>) -> Vector3<f64> {
    let normal = a.cross(b);
    if normal.norm() > PARALLEL * a.norm() * b.norm() {
        return normal.normalize();
    }
    let Some(along) = a.try_normalize(ROUNDING_NOISE) else {
        return Vector3::z();
    };
    [Vector3::z(), Vector3::y(), Vector3::x()]
        .into_iter()
        .map(|candidate| candidate - along * along.dot(&candidate))
        .find_map(|square| square.try_normalize(0.5))
        .unwrap_or_else(Vector3::z)
}

/// Room a label needs around the point it is centred on. A label is a line
/// of text, wider than it is tall, so it needs more room sideways.
#[derive(Clone, Copy)]
struct LabelRoom {
    /// Clear distance to keep above and below the text, in scene metres.
    gap: f64,
    /// Half the width of the text, in scene metres.
    half_width: f64,
}

impl LabelRoom {
    /// How far the middle of the label must be from a point when it is
    /// pushed away from it along the unit direction `push`.
    fn along(self, push: &Vector3<f64>) -> f64 {
        self.gap + self.half_width * push.x.abs()
    }
}

/// Where to put the label of the arrow `from → to`: beside the middle of its
/// shaft, on whichever side is farther from the point `clear_of`.
fn beside(
    from: &Vector3<f64>,
    to: &Vector3<f64>,
    clear_of: &Vector3<f64>,
    room: LabelRoom,
) -> Vector3<f64> {
    let middle = (from + to) * 0.5;
    let along = to - from;
    let sideways = unit_or(&Vector3::new(-along.y, along.x, 0.0), Vector3::x());
    let distance = room.along(&sideways);
    let one = middle + sideways * distance;
    let other = middle - sideways * distance;
    if (one - clear_of).norm() >= (other - clear_of).norm() {
        one
    } else {
        other
    }
}

/// Where to put the label of the arrow `from → to`: just past its tip.
fn beyond(from: &Vector3<f64>, to: &Vector3<f64>, room: LabelRoom) -> Vector3<f64> {
    let forward = unit_or(&(to - from), Vector3::y());
    to + forward * room.along(&forward)
}

/// A numbered ruler along any segment. The viewer's own ruler draws its ticks
/// vertically, so it cannot mark a vertical or slanted length; this one draws
/// its ticks along `across` and puts its numbers on that side of the line.
struct Scale<'a> {
    from: Vector3<f64>,
    to: Vector3<f64>,
    /// Unit direction of the tick marks, square to the ruler.
    across: Vector3<f64>,
    ticks: u32,
    /// Every `major`-th tick is longer and numbered; zero leaves all ticks plain.
    major: u32,
    value_from: f64,
    value_to: f64,
    unit: &'a str,
    /// Distance from the line to the middle of each number.
    number_gap: f64,
}

impl Scale<'_> {
    fn items(&self) -> Vec<Item> {
        let length = (self.to - self.from).norm();
        let mut comb = Vec::new();
        let mut items = Vec::new();
        for i in 0..=self.ticks {
            let fraction = f64::from(i) / f64::from(self.ticks.max(1));
            let at = self.from + (self.to - self.from) * fraction;
            let major = self.major > 0 && i % self.major == 0;
            let half = self.across * length * if major { MAJOR_TICK } else { MINOR_TICK };
            // Out to one end of the tick, across to the other, back to the line.
            comb.extend([at, at - half, at + half, at]);
            if major {
                let value = self.value_from + (self.value_to - self.value_from) * fraction;
                let text = format!("{} {}", number(value), self.unit);
                items.push(label(&(at + self.across * self.number_gap), text.trim()));
            }
        }
        items.insert(0, line(&comb, Role::Guide));
        items
    }
}

/// The three world axes through the origin, each reaching `reach` both ways
/// with a tick every `tick`. The positive end of each axis is named and
/// carries its value, so every length in the scene can be counted off.
fn world_axes(reach: f64, tick: f64, unit: &str) -> Vec<Item> {
    let ticks = (2.0 * reach / tick).round() as u32;
    let plain = |from: [f64; 3], to: [f64; 3]| Item::Ruler {
        from,
        to,
        ticks,
        major: 0,
        value_from: -reach,
        value_to: reach,
        unit: unit.into(),
    };
    let mut items = vec![
        plain([-reach, 0.0, 0.0], [reach, 0.0, 0.0]),
        plain([0.0, 0.0, -reach], [0.0, 0.0, reach]),
    ];
    items.extend(
        Scale {
            from: Vector3::new(0.0, -reach, 0.0),
            to: Vector3::new(0.0, reach, 0.0),
            across: Vector3::x(),
            ticks,
            major: 0,
            value_from: -reach,
            value_to: reach,
            unit,
            number_gap: 0.0,
        }
        .items(),
    );
    let end = 1.09 * reach;
    let value = format!("{} {unit}", number(reach));
    let value = value.trim();
    items.push(label(&Vector3::new(end, 0.0, 0.0), format!("x: {value}")));
    items.push(label(
        &Vector3::new(0.0, end, 0.0),
        format!("y (up): {value}"),
    ));
    items.push(label(&Vector3::new(0.0, 0.0, end), format!("z: {value}")));
    items
}

/// The eight corners of a slanted box with one corner at `origin` and the
/// three edges `edges` leaving it. Corner `i` adds edge 0 when bit 0 of `i`
/// is set, edge 1 for bit 1 and edge 2 for bit 2.
fn box_corners(origin: &Vector3<f64>, edges: &[Vector3<f64>; 3]) -> [Vector3<f64>; 8] {
    std::array::from_fn(|i| {
        let mut corner = *origin;
        for (bit, edge) in edges.iter().enumerate() {
            if i & (1 << bit) != 0 {
                corner += edge;
            }
        }
        corner
    })
}

/// Corner indices of the six faces of [`box_corners`], each listed
/// anticlockwise as seen from outside a right-handed box.
const BOX_FACES: [[usize; 4]; 6] = [
    [0, 4, 6, 2],
    [1, 3, 7, 5],
    [0, 1, 5, 4],
    [2, 6, 7, 3],
    [0, 2, 3, 1],
    [4, 5, 7, 6],
];

/// The surface of a slanted box. Each face has its own four corners so that
/// faces are shaded flat.
fn box_mesh(corners: &[Vector3<f64>; 8], role: Role) -> Item {
    let mut vertices = Vec::with_capacity(24);
    let mut triangles = Vec::with_capacity(12);
    for face in BOX_FACES {
        let first = vertices.len() as u32;
        vertices.extend(face.iter().map(|&corner| point(&corners[corner])));
        triangles.push([first, first + 1, first + 2]);
        triangles.push([first, first + 2, first + 3]);
    }
    Item::Mesh {
        vertices,
        triangles,
        role,
    }
}

/// The twelve edges of a slanted box as thin lines.
fn box_edges(corners: &[Vector3<f64>; 8], role: Role) -> Vec<Item> {
    let ring = |indices: [usize; 5]| line(&indices.map(|i| corners[i]), role);
    let mut items = vec![ring([0, 1, 3, 2, 0]), ring([4, 5, 7, 6, 4])];
    for low in 0..4 {
        items.push(line(&[corners[low], corners[low + 4]], role));
    }
    items
}

/// The twelve edges of a slanted box as round bars, for a box whose faces
/// would otherwise be hard to tell apart.
fn box_bars(corners: &[Vector3<f64>; 8], radius: f64, role: Role) -> Vec<Item> {
    let mut items = Vec::with_capacity(12);
    for low in 0..8usize {
        for bit in 0..3 {
            let high = low | (1 << bit);
            if high != low {
                items.push(Item::Capsule {
                    from: point(&corners[low]),
                    to: point(&corners[high]),
                    radius,
                    role,
                });
            }
        }
    }
    items
}

/// A flat band following a curve drawn in the plane z = `depth`, so that a
/// graph line has visible thickness.
fn ribbon(curve: &[[f64; 2]], half_width: f64, depth: f64, role: Role) -> Item {
    let mut vertices = Vec::with_capacity(2 * curve.len());
    let mut triangles = Vec::new();
    for (i, here) in curve.iter().enumerate() {
        let before = curve[i.saturating_sub(1)];
        let after = curve[(i + 1).min(curve.len() - 1)];
        let (dx, dy) = (after[0] - before[0], after[1] - before[1]);
        let length = dx.hypot(dy).max(ROUNDING_NOISE);
        let (nx, ny) = (-dy / length * half_width, dx / length * half_width);
        vertices.push([here[0] + nx, here[1] + ny, depth]);
        vertices.push([here[0] - nx, here[1] - ny, depth]);
        if i > 0 {
            let base = 2 * (i as u32 - 1);
            triangles.push([base, base + 1, base + 2]);
            triangles.push([base + 1, base + 3, base + 2]);
        }
    }
    Item::Mesh {
        vertices,
        triangles,
        role,
    }
}
