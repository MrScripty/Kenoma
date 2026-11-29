//! A closed surface laid over a lattice of bricks: how much volume the
//! bricks stand for when each is counted whole, and when each cut brick
//! counts for the fraction of it inside the surface.

use biomech::geometry::mesh::TriangleMesh;
use biomech::tissue::lattice::{CellTissue, Lattice, LatticeSettings};
use biomech::tissue::solid::{Material, DEFAULT_MIN_FILL};
use nalgebra::Vector3;

use super::lattice_view::Hull;
use super::surfaces::{asset, ball, bent_tube, biceps_long_head, evenly, geometry_error, revolved};
use super::{label, model_series, plot_spec, readout, source};
use crate::labs::Panel;
use crate::view::{Camera, Description, Frame, Item, MeshAsset, PlotData, Role};
use crate::{Lab, LabError};

/// Smallest and largest lattice spacing the control offers, in millimetres.
const SPACING_RANGE: (f64, f64) = (4.0, 12.0);
/// Spacing of the worked example, in millimetres.
const DEFAULT_SPACING: f64 = 10.0;
/// While the lab plays, the spacing falls by one step of the control every
/// this many seconds, from the largest to the smallest.
const SECONDS_PER_SPACING: f64 = 0.5;
const SPACING_STEP: f64 = 0.5;

/// One row of the recorded volume errors: lattice spacing in millimetres,
/// then the error, in percent of the volume inside the surface, of the
/// bricks counted whole and of the filled fractions.
type Recorded = [f64; 3];

/// A body the lab can lay on a lattice.
struct Shape {
    /// Name of the asset that draws the surface.
    name: &'static str,
    mesh: TriangleMesh,
    /// Factor by which the body is drawn smaller than life, so that every
    /// shape fits the same view. The ruler is numbered in true millimetres.
    drawn: f64,
    /// Distance between the ruler's ticks, in true metres.
    tick: f64,
    /// Volume errors on lattices from 12 mm down to 2 mm, recorded from this
    /// same construction; finer than the control allows here, where a
    /// lattice has to be built in a fraction of a second.
    recorded: &'static [Recorded],
}

const BALL: &[Recorded] = &[
    [12.0, 179.5773, 1.1302],
    [10.0, 91.7540, 0.6922],
    [8.0, 79.4817, 0.4986],
    [7.0, 86.0104, 0.3355],
    [6.0, 76.0302, 0.2280],
    [5.0, 52.8040, 0.2071],
    [4.0, 38.0629, 0.1373],
    [3.0, 36.1483, 0.0587],
    [2.5, 27.7112, 0.0380],
    [2.0, 22.5308, 0.0252],
];
const CYLINDER: &[Recorded] = &[
    [12.0, 27.5184, 0.8031],
    [10.0, 99.2475, 0.6369],
    [8.0, 36.0196, 0.5780],
    [7.0, 70.8547, 0.4549],
    [6.0, 27.5184, 0.1844],
    [5.0, 38.3663, 0.1683],
    [4.0, 27.5184, 0.1218],
    [3.0, 19.5485, 0.0896],
    [2.5, 24.5297, 0.0567],
    [2.0, 16.8918, 0.0219],
];
const TUBE: &[Recorded] = &[
    [12.0, 103.1027, 0.9040],
    [10.0, 125.6697, 0.6313],
    [8.0, 72.1107, 0.4153],
    [7.0, 90.2865, 0.2992],
    [6.0, 56.3891, 0.2246],
    [5.0, 55.4417, 0.1695],
    [4.0, 41.4197, 0.0999],
    [3.0, 31.3821, 0.0707],
    [2.5, 29.1063, 0.0460],
    [2.0, 21.7488, 0.0242],
];
const BICEPS: &[Recorded] = &[
    [12.0, 233.0769, 1.7391],
    [10.0, 187.0342, 1.1588],
    [8.0, 139.2147, 0.8201],
    [7.0, 119.9017, 0.6606],
    [6.0, 100.4797, 0.4397],
    [5.0, 79.3963, 0.3212],
    [4.0, 64.6612, 0.1909],
    [3.0, 45.4100, 0.1115],
    [2.5, 37.2971, 0.0798],
    [2.0, 29.3456, 0.0513],
];

/// What laying the present lattice over the present shape gave.
struct Laid {
    spacing: f64,
    hull: Hull,
    lattice: Lattice,
    bricks: usize,
    whole: usize,
    below_minimum: usize,
    smallest_fill: f64,
    surface_volume: f64,
    whole_volume: f64,
    filled_volume: f64,
    /// Volume the minimum weight adds to the bricks emptier than it.
    added_volume: f64,
}

pub(crate) struct LatticeVolumeLab {
    panel: Panel,
    time: f64,
    shapes: Vec<Shape>,
    laid: Laid,
}

/// Positions kept to a hundredth of a millimetre, so that the surface the
/// lattice is laid over is exactly the one the viewer is sent.
fn snapped(mesh: &TriangleMesh) -> Result<TriangleMesh, LabError> {
    let rounded = asset("", mesh);
    TriangleMesh::new(
        rounded
            .vertices
            .iter()
            .map(|&[x, y, z]| Vector3::new(x, y, z))
            .collect(),
        rounded.triangles,
    )
    .map_err(geometry_error)
}

fn shapes() -> Result<Vec<Shape>, LabError> {
    // The cylinder and the tube are moved so that the middle of each lies
    // at the origin of the view.
    let cylinder = revolved(&evenly(-0.03, 0.03, 12), |_| 0.012, 64)?;
    let tube = bent_tube(0.06, 0.012, std::f64::consts::FRAC_PI_2, 24, 64)?
        .transformed(
            &nalgebra::Matrix3::identity(),
            &Vector3::new(-0.036, -0.036, 0.0),
        )
        .map_err(geometry_error)?;
    Ok(vec![
        Shape {
            name: "ball",
            mesh: snapped(&ball(0.02, 32, 64)?)?,
            drawn: 1.0,
            tick: 0.01,
            recorded: BALL,
        },
        Shape {
            name: "cylinder",
            mesh: snapped(&cylinder)?,
            drawn: 1.0,
            tick: 0.01,
            recorded: CYLINDER,
        },
        Shape {
            name: "bent-tube",
            mesh: snapped(&tube)?,
            drawn: 0.6,
            tick: 0.02,
            recorded: TUBE,
        },
        Shape {
            name: "biceps-long-head",
            mesh: snapped(&biceps_long_head()?)?,
            drawn: 0.3,
            tick: 0.05,
            recorded: BICEPS,
        },
    ])
}

fn lay(shape: &Shape, spacing: f64) -> Result<Laid, LabError> {
    let lattice = Lattice::from_surface(&shape.mesh, &LatticeSettings::with_spacing(spacing))
        .map_err(geometry_error)?;
    // The solid is built only to ask it what the minimum weight adds.
    let solid = lattice
        .solid(
            vec![Material {
                shear_modulus: super::MUSCLE_SHEAR_MODULUS,
                bulk_modulus: super::MUSCLE_BULK_MODULUS,
                fibre_law: None,
            }],
            |_| CellTissue {
                material: 0,
                fibre: Vector3::x(),
                activation_group: 0,
            },
        )
        .map_err(geometry_error)?;
    let cells = lattice.cells();
    Ok(Laid {
        spacing,
        hull: Hull::new(&lattice, |_, _| true),
        bricks: cells.len(),
        whole: cells.iter().filter(|cell| cell.fill > 1.0 - 1e-9).count(),
        below_minimum: cells
            .iter()
            .filter(|cell| cell.fill < DEFAULT_MIN_FILL)
            .count(),
        smallest_fill: cells.iter().map(|cell| cell.fill).fold(1.0, f64::min),
        surface_volume: shape.mesh.signed_volume(),
        whole_volume: cells.len() as f64 * spacing.powi(3),
        filled_volume: lattice.filled_volume(),
        added_volume: solid.reference_volume() - solid.filled_volume(),
        lattice,
    })
}

impl LatticeVolumeLab {
    pub(crate) fn new() -> Result<Self, LabError> {
        let panel = Panel::new()
            .choice(
                "shape",
                "Shape",
                &[
                    "ball, radius 20 mm",
                    "cylinder, radius 12 mm, 60 mm long",
                    "bent tube, radius 12 mm",
                    "long head of the biceps",
                ],
                0,
            )
            .range(
                "spacing",
                "Lattice spacing",
                "mm",
                (SPACING_RANGE.0, SPACING_RANGE.1, SPACING_STEP),
                DEFAULT_SPACING,
                true,
            )
            .choice(
                "count",
                "A brick cut by the surface counts as",
                &["the fraction of it inside", "a whole brick"],
                0,
            );
        let shapes = shapes()?;
        let first = shapes
            .first()
            .ok_or_else(|| LabError::Model("the lab has no shapes".into()))?;
        let laid = lay(first, 1e-3 * DEFAULT_SPACING)?;
        Ok(Self {
            panel,
            time: 0.0,
            shapes,
            laid,
        })
    }

    fn shape(&self) -> Option<&Shape> {
        self.shapes.get(self.panel.get("shape") as usize)
    }

    /// The spacing the lattice has at the present time, in millimetres: the
    /// value set while the lab is at rest, and a descent from the largest to
    /// the smallest the control offers while it runs.
    fn spacing_now(&self) -> f64 {
        if self.time == 0.0 {
            self.panel.get("spacing")
        } else {
            let steps = (self.time / SECONDS_PER_SPACING).floor();
            (SPACING_RANGE.1 - SPACING_STEP * steps).max(SPACING_RANGE.0)
        }
    }

    fn rebuild(&mut self) -> Result<(), LabError> {
        let spacing = 1e-3 * self.spacing_now();
        let shape = self
            .shape()
            .ok_or_else(|| LabError::Model("no such shape".into()))?;
        self.laid = lay(shape, spacing)?;
        Ok(())
    }

    fn whole_bricks(&self) -> bool {
        self.panel.get("count") >= 0.5
    }
}

/// Error of `volume` against `exact`, in percent.
fn percent(volume: f64, exact: f64) -> f64 {
    100.0 * (volume / exact - 1.0)
}

impl Lab for LatticeVolumeLab {
    fn describe(&self) -> Description {
        Description {
            name: "lattice-from-surface".into(),
            title: "A shape laid over a lattice of bricks".into(),
            summary: "A closed surface of triangles and the bricks of a regular lattice that \
                      overlap its inside. Counted whole, the bricks make a staircase that holds \
                      far more than the surface does. Counted by the fraction of each that lies \
                      inside, they hold the surface's volume to a fraction of a percent. The \
                      tube is bent through a right angle on an arc of radius 60 mm, and the \
                      muscle's surface comes from an anatomy atlas. The bent tube is drawn at \
                      six tenths of its size and the muscle at three tenths; the rulers are \
                      numbered in true millimetres. The curves under the \
                      laboratory were recorded from this same construction on lattices down to \
                      2 mm, finer than the laboratory builds while you wait. Nothing is deformed \
                      here: the laboratory only measures."
                .into(),
            controls: self.panel.controls(),
            plots: vec![
                plot_spec(
                    "whole",
                    "Volume error, every brick counted whole",
                    "lattice spacing (mm)",
                    "error (%)",
                ),
                plot_spec(
                    "filled",
                    "Volume error, cut bricks counted by their filled fraction",
                    "lattice spacing (mm)",
                    "error (%)",
                ),
            ],
            sources: vec![
                source(
                    "mcadams2011-skinning",
                    "A body laid over a regular lattice of cubes, each kept if it overlaps the \
                     body (read in part: the domain description and section 7).",
                ),
                source(
                    "jacobson2013-winding",
                    "The winding number as the test of whether a point is inside a surface.",
                ),
                source(
                    "bodyparts3d-2009",
                    "Surface of the long head of the right biceps, atlas element FJ1478, with \
                     corners stored twice merged, two specks that enclose no volume dropped and \
                     its shading normals not kept; no point of it was moved.",
                ),
            ],
            camera: Camera {
                target: [0.0, 0.0, 0.0],
                extent: [0.125, 0.095],
                azimuth: 24.0,
                elevation: 18.0,
            },
            frame_seconds: 1.0 / 30.0,
        }
    }

    fn assets(&self) -> Vec<MeshAsset> {
        self.shapes
            .iter()
            .map(|shape| asset(shape.name, &shape.mesh))
            .collect()
    }

    fn set(&mut self, control: &str, value: f64) -> Result<(), LabError> {
        if self.panel.set(control, value)? {
            self.time = 0.0;
            self.rebuild()?;
        }
        Ok(())
    }

    fn reset(&mut self) {
        self.time = 0.0;
        // The lattice for these settings was built once already when they
        // were made; if it could not be built again the last one stays.
        let _ = self.rebuild();
    }

    fn advance(&mut self, seconds: f64) -> Result<(), LabError> {
        let before = self.spacing_now();
        self.time += seconds.max(0.0);
        if self.spacing_now() != before {
            self.rebuild()?;
        }
        Ok(())
    }

    fn frame(&self) -> Frame {
        let laid = &self.laid;
        let whole_error = percent(laid.whole_volume, laid.surface_volume);
        let filled_error = percent(laid.filled_volume, laid.surface_volume);
        let spacing_mm = 1e3 * laid.spacing;
        let mut scene = Vec::new();
        let mut plots = Vec::new();
        if let Some(shape) = self.shape() {
            let drawn = shape.drawn;
            let nodes: Vec<Vector3<f64>> = laid.lattice.nodes().iter().map(|p| p * drawn).collect();
            if self.whole_bricks() {
                scene.push(laid.hull.mesh(&nodes, Role::Muscle));
            } else {
                scene.push(Item::Asset {
                    name: shape.name.into(),
                    origin: [0.0; 3],
                    axes: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
                    scale: drawn,
                    role: Role::Muscle,
                });
                scene.push(laid.hull.mesh(&nodes, Role::Reference));
            }
            scene.extend(
                laid.hull
                    .reference_lines(&laid.lattice, |p| p * drawn, Role::Guide),
            );
            // The lattice's own box, and a ruler under it in true millimetres.
            let origin = laid.lattice.origin();
            let [nx, ny, _] = laid.lattice.cells_per_axis();
            let (low, high) = (origin.x, origin.x + nx as f64 * laid.spacing);
            let from = (low / shape.tick).floor() * shape.tick;
            let to = (high / shape.tick).ceil() * shape.tick;
            let below = drawn * origin.y - 0.006;
            let front = drawn * (origin.z + laid.lattice.cells_per_axis()[2] as f64 * laid.spacing);
            scene.push(Item::Ruler {
                from: [drawn * from, below, front],
                to: [drawn * to, below, front],
                ticks: ((to - from) / shape.tick).round() as u32,
                major: 2,
                value_from: 1e3 * from,
                value_to: 1e3 * to,
                unit: "mm".into(),
            });
            let top = drawn * (origin.y + ny as f64 * laid.spacing) + 0.005;
            scene.push(label(
                [0.0, top + 0.010, 0.0],
                format!(
                    "{} bricks of {spacing_mm:.1} mm: {} whole, {} cut",
                    laid.bricks,
                    laid.whole,
                    laid.bricks - laid.whole
                ),
            ));
            scene.push(label(
                [0.0, top + 0.005, 0.0],
                if self.whole_bricks() {
                    format!(
                        "every brick whole: {:.2} cm³ ({whole_error:+.1} %)",
                        1e6 * laid.whole_volume
                    )
                } else {
                    format!(
                        "by filled fraction: {:.2} cm³ ({filled_error:+.2} %)",
                        1e6 * laid.filled_volume
                    )
                },
            ));
            scene.push(label(
                [0.0, top, 0.0],
                format!("inside the surface: {:.2} cm³", 1e6 * laid.surface_volume),
            ));
            let series = |column: usize| -> Vec<[f64; 2]> {
                shape
                    .recorded
                    .iter()
                    .filter_map(|row| Some([*row.first()?, *row.get(column)?]))
                    .collect()
            };
            plots = vec![
                PlotData {
                    name: "whole".into(),
                    series: vec![model_series(
                        "this shape, recorded on lattices from 12 mm to 2 mm",
                        series(1),
                    )],
                    cursor: Some([spacing_mm, whole_error]),
                },
                PlotData {
                    name: "filled".into(),
                    series: vec![model_series(
                        "this shape, recorded on lattices from 12 mm to 2 mm",
                        series(2),
                    )],
                    cursor: Some([spacing_mm, filled_error]),
                },
            ];
        }
        let notice = if self.time > 0.0 && self.spacing_now() <= SPACING_RANGE.0 {
            "The lattice has reached the finest spacing this laboratory builds. Press Reset to \
             return to the spacing set."
                .to_string()
        } else {
            String::new()
        };
        Frame {
            time: self.time,
            readouts: vec![
                readout("Lattice spacing", spacing_mm, "mm"),
                readout("Bricks", laid.bricks as f64, ""),
                readout("Bricks wholly inside the surface", laid.whole as f64, ""),
                readout(
                    "Bricks cut by the surface",
                    (laid.bricks - laid.whole) as f64,
                    "",
                ),
                readout(
                    "Volume inside the surface",
                    1e6 * laid.surface_volume,
                    "cm³",
                ),
                readout(
                    "Volume of the bricks counted whole",
                    1e6 * laid.whole_volume,
                    "cm³",
                ),
                readout("Error of the bricks counted whole", whole_error, "%"),
                readout(
                    "Volume by filled fractions",
                    1e6 * laid.filled_volume,
                    "cm³",
                ),
                readout("Error of the filled fractions", filled_error, "%"),
                readout("Smallest filled fraction", laid.smallest_fill, ""),
                readout(
                    "Bricks filled less than the minimum weight of 0.02",
                    laid.below_minimum as f64,
                    "",
                ),
                readout(
                    "Volume the minimum weight adds",
                    1e9 * laid.added_volume,
                    "mm³",
                ),
            ],
            scene,
            plots,
            notice,
        }
    }
}
