//! Labs for the part of the book "How good is the answer?": how fast the
//! error falls as the cells shrink, which elements lock, and cells of two
//! sizes side by side.
//!
//! These labs solve a flat slice through a bar (plane strain, small
//! displacements) with `biomech::plane`, because there the exact answer is
//! known and every kind of element can be compared on it. The stress lab of
//! the same part, `stress-recovery`, uses the simulator's own bricks and
//! lives with the tissue labs.

mod convergence_bar;
mod locking_bar;
mod octree_bar;

use biomech::plane::analysis::Solution;
use biomech::plane::cantilever::Cantilever;
use biomech::plane::mesh::Mesh;
use biomech::plane::{Elastic, PlaneError};

use crate::view::{ColourMap, Item, PlotSpec, Readout, Role, Series, SeriesKind, Source};
use crate::{Lab, LabError};

pub(crate) const NAMES: &[&str] = &["convergence-bar", "octree-bar", "locking-bar"];

pub(crate) fn create(name: &str) -> Option<Result<Box<dyn Lab>, LabError>> {
    fn boxed<L: Lab + 'static>(lab: Result<L, LabError>) -> Result<Box<dyn Lab>, LabError> {
        lab.map(|lab| Box::new(lab) as Box<dyn Lab>)
    }
    match name {
        "convergence-bar" => Some(boxed(convergence_bar::ConvergenceBarLab::new())),
        "octree-bar" => Some(boxed(octree_bar::OctreeBarLab::new())),
        "locking-bar" => Some(boxed(locking_bar::LockingBarLab::new())),
        _ => None,
    }
}

/// Length and depth of the bar, in metres: the bar of the chapter on
/// bricks, 60 mm by 10 mm.
const LENGTH: f64 = 0.06;
const DEPTH: f64 = 0.01;
/// Thickness of the slice, in metres, so that the bar is 10 mm square.
const THICKNESS: f64 = 0.01;
/// Shear modulus of vulcanised rubber, in pascals (source `bower-solids`,
/// section 3.5.7), as in the chapter on bricks.
const SHEAR_MODULUS: f64 = 4.0e5;
/// The load at the free end, in newtons, downward.
const LOAD: f64 = 0.05;
/// Colours sampled along a legend.
const LEGEND_SAMPLES: usize = 17;

fn plane_error(error: PlaneError) -> LabError {
    LabError::Model(error.to_string())
}

/// The bar with bulk modulus `ratio` times its shear modulus.
fn cantilever(ratio: f64) -> Result<Cantilever, LabError> {
    Ok(Cantilever {
        length: LENGTH,
        depth: DEPTH,
        thickness: THICKNESS,
        load: -LOAD,
        material: Elastic::new(SHEAR_MODULUS, ratio * SHEAR_MODULUS).map_err(plane_error)?,
    })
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

/// A horizontal ruler in millimetres from x = `from` to x = `to` (metres) at
/// height `y`.
fn ruler_mm(from: f64, to: f64, y: f64, tick: f64, major: u32) -> Item {
    Item::Ruler {
        from: [from, y, 0.0],
        to: [to, y, 0.0],
        ticks: ((to - from) / tick).round() as u32,
        major,
        value_from: 1000.0 * from,
        value_to: 1000.0 * to,
        unit: "mm".into(),
    }
}

/// Where a node is drawn: its position moved by its displacement.
fn moved(mesh: &Mesh, solution: &Solution, node: usize) -> [f64; 3] {
    let p = mesh.nodes().get(node).copied().unwrap_or([0.0; 2]);
    let u = solution.displacement.get(node).copied().unwrap_or([0.0; 2]);
    [p[0] + u[0], p[1] + u[1], 0.0]
}

/// The deformed slice coloured cell by cell with `values` (one per cell)
/// through `map` from `low` to `high`, its cell edges drawn on it, and the
/// legend for the colours.
fn coloured_slice(
    mesh: &Mesh,
    solution: &Solution,
    values: &[f64],
    (low, high): (f64, f64),
    map: ColourMap,
    (title, unit): (&str, &str),
) -> Vec<Item> {
    let layout = mesh.kind().layout();
    let corners = if layout.is_square() { 4 } else { 3 };
    let mut vertices = Vec::new();
    let mut triangles = Vec::new();
    let mut colours = Vec::new();
    let mut items = Vec::new();
    let span = (high - low).max(f64::MIN_POSITIVE);
    for (cell, value) in mesh.cells().iter().zip(values) {
        let base = vertices.len() as u32;
        let colour = map.colour((value - low) / span);
        for &node in cell.iter().take(corners) {
            vertices.push(moved(mesh, solution, node));
            colours.push(colour);
        }
        triangles.push([base, base + 1, base + 2]);
        if corners == 4 {
            triangles.push([base, base + 2, base + 3]);
        }
        // The edges, through their middle nodes where the element has them.
        for edge in layout.edges() {
            let points = edge
                .iter()
                .filter_map(|&local| cell.get(local))
                .map(|&node| moved(mesh, solution, node))
                .collect();
            items.push(Item::Line {
                points,
                role: Role::Guide,
            });
        }
    }
    let mut scene = vec![
        Item::Field {
            vertices,
            triangles,
            colours,
        },
        Item::Legend {
            title: title.into(),
            unit: unit.into(),
            min: low,
            max: high,
            colours: map.samples(LEGEND_SAMPLES),
        },
    ];
    scene.extend(items);
    scene
}

/// The outline of the bar in its exact deflected shape.
fn exact_outline(bar: &Cantilever) -> Item {
    let steps = 60;
    let half = 0.5 * bar.depth;
    let mut points = Vec::with_capacity(2 * steps + 3);
    let at = |x: f64, y: f64| {
        let u = bar.displacement([x, y]);
        [x + u[0], y + u[1], 0.0]
    };
    for i in 0..=steps {
        points.push(at(bar.length * i as f64 / steps as f64, half));
    }
    for i in (0..=steps).rev() {
        points.push(at(bar.length * i as f64 / steps as f64, -half));
    }
    points.push(at(0.0, half));
    Item::Line {
        points,
        role: Role::Reference,
    }
}

/// The wall the bar is held by, and the load arrow at its free end.
fn wall_and_load(load: f64, tip: [f64; 2]) -> Vec<Item> {
    vec![
        Item::Box {
            center: [-0.0015, 0.0, 0.0],
            half_extents: [0.0015, 0.009, 0.006],
            axes: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            role: Role::Bone,
        },
        Item::Arrow {
            from: [tip[0], tip[1] + 0.012, 0.0],
            to: [tip[0], tip[1] + 0.0055, 0.0],
            role: Role::Load,
            label: format!("{load:.2} N"),
        },
    ]
}

/// log₁₀ of a positive value, for the log–log plots; `None` for a value that
/// is not positive.
fn log10(value: f64) -> Option<f64> {
    (value > 0.0 && value.is_finite()).then(|| value.log10())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Prints the readouts of the part's labs at the settings the chapters'
    /// steps use: `cargo test -p biomech_labs --lib print_accuracy_readouts
    /// -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn print_accuracy_readouts() -> Result<(), LabError> {
        let show = |name: &str, settings: &[(&str, f64)]| -> Result<(), LabError> {
            let mut lab = crate::create(name)?;
            for (control, value) in settings {
                lab.set(control, *value)?;
            }
            println!("{name} {settings:?}");
            for r in lab.frame().readouts {
                println!("  {}: {:.5} {}", r.label, r.value, r.unit);
            }
            Ok(())
        };
        for element in 0..4 {
            for ratio in 0..3 {
                for size in [1, 4] {
                    show(
                        "convergence-bar",
                        &[
                            ("element", element as f64),
                            ("bulk-ratio", ratio as f64),
                            ("size", size as f64),
                        ],
                    )?;
                }
            }
        }
        for element in 0..7 {
            for across in 0..4 {
                for ratio in [0, 2, 4] {
                    show(
                        "locking-bar",
                        &[
                            ("element", element as f64),
                            ("across", across as f64),
                            ("bulk-ratio", ratio as f64),
                        ],
                    )?;
                }
            }
        }
        for plan in 0..6 {
            show("octree-bar", &[("plan", plan as f64)])?;
        }
        Ok(())
    }
}
