//! Meshes of bricks that follow a swept muscle: an O-grid, or the polar
//! grid that shrinks to the axis, and each brick judged by its Jacobian.

use biomech::geometry::mesh::TriangleMesh;
use biomech::shape::fourier::FourierSection;
use biomech::shape::hex::{quality, swept_hexes, BrickQuality, GridCounts, HexMesh, SectionGrid};
use biomech::shape::sweep::{slice_along_x, Slices, SweptShape};
use biomech::tissue::lattice::{Lattice, LatticeSettings};
use nalgebra::Vector3;

use super::super::tissue::surfaces::{atlas_muscle_along_x, geometry_error};
use super::section_fit::{test_section, TEST_LENGTH};
use super::{label, line, plot_spec, readout, ruler, series, shape_error, source};
use crate::labs::Panel;
use crate::view::{Camera, ColourMap, Description, Frame, Item, PlotData, Role, SeriesKind};
use crate::{Lab, LabError};

/// Harmonics and spline control values of the fitted long head.
pub(crate) const LONG_HEAD_FIT: (usize, usize) = (4, 10);

/// A swept body the lab meshes.
enum Swept {
    /// The test body of "A muscle from a few numbers".
    Test,
    /// The long head of the biceps, fitted.
    Fitted { shape: SweptShape, slices: Slices },
}

impl Swept {
    fn section(&self, x: f64) -> ([f64; 2], FourierSection) {
        match self {
            Self::Test => ([0.0, 0.0], test_section()),
            Self::Fitted { shape, .. } => shape.section_at(x),
        }
    }

    /// The stretch of x that is meshed: the whole test body, or the fitted
    /// muscle from its first section to its last.
    fn span(&self) -> (f64, f64) {
        match self {
            Self::Test => (-0.5 * TEST_LENGTH, 0.5 * TEST_LENGTH),
            Self::Fitted { slices, .. } => (
                slices.sections.first().map_or(0.0, |s| s.at),
                slices.sections.last().map_or(0.0, |s| s.at),
            ),
        }
    }
}

struct Entry {
    swept: Swept,
    /// The body's surface.
    surface: TriangleMesh,
    /// Cubes a lattice of 5 mm gives that surface, counted when the body is
    /// first chosen.
    lattice_cubes: Option<usize>,
    drawn: f64,
    tick: f64,
}

pub(crate) struct OGridLab {
    panel: Panel,
    /// Simulated time: nothing here moves with it, the scene is fixed by
    /// the controls.
    time: f64,
    entries: Vec<Entry>,
    mesh: HexMesh,
    qualities: Vec<BrickQuality>,
}

fn lattice_counts(mesh: &TriangleMesh) -> Result<usize, LabError> {
    Ok(
        Lattice::from_surface(mesh, &LatticeSettings::with_spacing(0.005))
            .map_err(geometry_error)?
            .cells()
            .len(),
    )
}

impl OGridLab {
    pub(crate) fn new() -> Result<Self, LabError> {
        let panel = Panel::new()
            .choice(
                "body",
                "Body",
                &[
                    "long head of the biceps, fitted (K = 4, n = 10)",
                    "test body: section 12 + 3 cos 2θ mm",
                ],
                0,
            )
            .choice(
                "grid",
                "Section divided as",
                &[
                    "an O-grid: a square and four blocks",
                    "a polar grid shrunk to the axis",
                ],
                0,
            )
            .range(
                "around",
                "Cells round the section",
                "",
                (4.0, 32.0, 4.0),
                8.0,
                true,
            )
            .range(
                "outward",
                "Layers out to the outline",
                "",
                (1.0, 6.0, 1.0),
                2.0,
                true,
            )
            .range(
                "along",
                "Layers along the muscle",
                "",
                (2.0, 80.0, 1.0),
                35.0,
                true,
            )
            .range(
                "core",
                "Corner of the square, as a fraction of the mean radius",
                "",
                (0.2, 0.9, 0.05),
                0.5,
                true,
            );
        let atlas = atlas_muscle_along_x(include_str!("../../../assets/muscles/FJ1478.obj"))?;
        let slices = slice_along_x(&atlas, 0.005, 72).map_err(shape_error)?;
        let shape =
            SweptShape::fit(&slices, LONG_HEAD_FIT.0, LONG_HEAD_FIT.1).map_err(shape_error)?;
        let fitted_surface = shape.surface(&slices).map_err(shape_error)?;
        let test_surface = biomech::shape::sweep::ring_surface(
            &[
                (-0.5 * TEST_LENGTH, [0.0, 0.0], test_section()),
                (0.5 * TEST_LENGTH, [0.0, 0.0], test_section()),
            ],
            360,
            [
                Vector3::new(-0.5 * TEST_LENGTH, 0.0, 0.0),
                Vector3::new(0.5 * TEST_LENGTH, 0.0, 0.0),
            ],
        )
        .map_err(shape_error)?;
        let entries = vec![
            Entry {
                surface: fitted_surface,
                lattice_cubes: None,
                swept: Swept::Fitted { shape, slices },
                drawn: 0.3,
                tick: 0.05,
            },
            Entry {
                surface: test_surface,
                lattice_cubes: None,
                swept: Swept::Test,
                drawn: 0.8,
                tick: 0.01,
            },
        ];
        let mut lab = Self {
            panel,
            time: 0.0,
            entries,
            mesh: HexMesh {
                nodes: Vec::new(),
                cells: Vec::new(),
                nodes_per_section: 0,
            },
            qualities: Vec::new(),
        };
        lab.rebuild()?;
        Ok(lab)
    }

    fn entry(&self) -> Option<&Entry> {
        self.entries.get(self.panel.get("body") as usize)
    }

    fn rebuild(&mut self) -> Result<(), LabError> {
        let chosen = self.panel.get("body") as usize;
        if let Some(entry) = self.entries.get_mut(chosen) {
            if entry.lattice_cubes.is_none() {
                entry.lattice_cubes = Some(lattice_counts(&entry.surface)?);
            }
        }
        let grid = if self.panel.get("grid") >= 0.5 {
            SectionGrid::Polar
        } else {
            SectionGrid::OGrid {
                core_fraction: self.panel.get("core"),
            }
        };
        let counts = GridCounts {
            around: self.panel.get("around") as usize,
            outward: self.panel.get("outward") as usize,
            along: self.panel.get("along") as usize,
        };
        let entry = self
            .entry()
            .ok_or_else(|| LabError::Model("no such body".into()))?;
        let (from, to) = entry.swept.span();
        let swept = &entry.swept;
        let mesh =
            swept_hexes(&|x| swept.section(x), from, to, grid, counts).map_err(shape_error)?;
        self.qualities = (0..mesh.cells.len())
            .filter_map(|cell| mesh.corners(cell).map(|c| quality(&c)))
            .collect();
        self.mesh = mesh;
        Ok(())
    }
}

impl Lab for OGridLab {
    fn describe(&self) -> Description {
        Description {
            name: "muscle-o-grid".into(),
            title: "Bricks that follow the muscle".into(),
            summary: "A swept shape is cut at stations along its axis, each section divided into \
                      four-sided cells, and the cells of neighbouring stations joined into bricks \
                      with eight corners. The O-grid puts a square in the middle of each section \
                      and four blocks round it; the polar grid runs every line straight to the \
                      centre, so that its innermost bricks have four corners on the axis. The \
                      skin is coloured by each brick's scaled Jacobian (1 for a cube's corner, 0 \
                      for a flattened one), and the section grid is drawn at the first station \
                      and in the middle. A brick is certified when all 27 Bernstein coefficients \
                      of its Jacobian determinant are positive. The long head is the atlas \
                      muscle fitted with 4 harmonics and 10 control values; only the mesh is \
                      built, nothing is solved. The muscle is drawn at three tenths of its size, \
                      the test body at eight tenths; the rulers are in true millimetres."
                .into(),
            controls: self.panel.controls(),
            plots: vec![plot_spec(
                "quality",
                "Scaled Jacobian of the bricks, in order",
                "share of bricks (%)",
                "smallest scaled Jacobian at a corner",
            )],
            sources: vec![
                source(
                    "blemker-delp-2005",
                    "Meshes of bricks mapped from a cube template slice by slice onto a muscle's \
                     outline.",
                ),
                source(
                    "zhou2005",
                    "A muscle's surface shrunk onto its centre line to make a solid, whose \
                     parametrisation is singular on that line.",
                ),
                source(
                    "bodyparts3d-2009",
                    "Surface of the long head of the right biceps, atlas element FJ1478, fitted \
                     here.",
                ),
            ],
            camera: Camera {
                target: [0.0, 0.0, 0.0],
                extent: [0.13, 0.085],
                azimuth: 30.0,
                elevation: 20.0,
            },
            frame_seconds: 1.0 / 30.0,
        }
    }

    fn set(&mut self, control: &str, value: f64) -> Result<(), LabError> {
        if self.panel.set(control, value)? {
            self.rebuild()?;
        }
        Ok(())
    }

    fn reset(&mut self) {
        self.time = 0.0;
    }

    fn advance(&mut self, seconds: f64) -> Result<(), LabError> {
        self.time += seconds.max(0.0);
        Ok(())
    }

    fn frame(&self) -> Frame {
        let Some(entry) = self.entry() else {
            return Frame {
                time: 0.0,
                readouts: Vec::new(),
                scene: Vec::new(),
                plots: Vec::new(),
                notice: "No such body.".into(),
            };
        };
        let mesh = &self.mesh;
        let q = &self.qualities;
        let drawn = entry.drawn;
        let place = |x: &Vector3<f64>| [drawn * x.x, drawn * x.y, drawn * x.z];
        let certified = q.iter().filter(|b| b.bernstein_bound > 0.0).count();
        let flat = q.iter().filter(|b| b.corner_determinant <= 1e-15).count();
        let smallest_scaled = q
            .iter()
            .map(|b| b.scaled_jacobian)
            .fold(f64::INFINITY, f64::min);
        let worst_ratio = q
            .iter()
            .map(|b| b.gauss_ratio)
            .filter(|r| r.is_finite())
            .fold(1.0_f64, f64::max);
        let volume: f64 = q.iter().map(|b| b.volume).sum();
        let (from, to) = entry.swept.span();
        // Cavalieri's integral of the swept sections over the same stretch,
        // by Simpson's rule on 200 intervals.
        let steps = 200;
        let h = (to - from) / steps as f64;
        let swept_volume = (0..=steps)
            .map(|i| {
                let w = if i == 0 || i == steps {
                    1.0
                } else if i % 2 == 1 {
                    4.0
                } else {
                    2.0
                };
                w * entry.swept.section(from + h * i as f64).1.area()
            })
            .sum::<f64>()
            * h
            / 3.0;
        let along = self.panel.get("along") as usize;
        let per_layer = mesh.cells.len() / along.max(1);

        let mut scene = Vec::new();
        // The skin: the outermost quads of every layer, coloured by brick.
        let around = self.panel.get("around") as usize;
        let per_section = mesh.nodes_per_section;
        let outer_start = per_section.saturating_sub(around);
        let mut vertices = Vec::new();
        let mut triangles = Vec::new();
        let mut colours = Vec::new();
        let outer_first_cell = per_layer.saturating_sub(around);
        for layer in 0..along {
            for k in 0..around {
                let nodes = [
                    layer * per_section + outer_start + k,
                    layer * per_section + outer_start + (k + 1) % around,
                    (layer + 1) * per_section + outer_start + (k + 1) % around,
                    (layer + 1) * per_section + outer_start + k,
                ];
                let cell = layer * per_layer + outer_first_cell + k;
                let colour =
                    ColourMap::Viridis.colour(q.get(cell).map_or(0.0, |b| b.scaled_jacobian));
                let base = vertices.len() as u32;
                for node in nodes {
                    if let Some(x) = mesh.nodes.get(node) {
                        vertices.push(place(x));
                        colours.push(colour);
                    }
                }
                if vertices.len() as u32 == base + 4 {
                    triangles.push([base, base + 1, base + 2]);
                    triangles.push([base, base + 2, base + 3]);
                }
            }
        }
        scene.push(Item::Field {
            vertices,
            triangles,
            colours,
        });
        scene.push(Item::Legend {
            title: "scaled Jacobian".into(),
            unit: "".into(),
            min: 0.0,
            max: 1.0,
            colours: ColourMap::Viridis.samples(9),
        });
        // The section grid at the first station and in the middle.
        for layer in [0, along / 2] {
            for cell in 0..per_layer {
                if let Some(corners) = mesh.corners(layer * per_layer + cell) {
                    let ring = [corners[0], corners[1], corners[3], corners[2], corners[0]];
                    scene.push(line(ring.iter().map(place).collect(), Role::Guide));
                }
            }
        }
        let low = mesh.nodes.iter().map(|n| n.y).fold(f64::INFINITY, f64::min);
        let high = mesh
            .nodes
            .iter()
            .map(|n| n.y)
            .fold(f64::NEG_INFINITY, f64::max);
        let front = mesh
            .nodes
            .iter()
            .map(|n| n.z)
            .fold(f64::NEG_INFINITY, f64::max);
        if low.is_finite() {
            scene.push(ruler(
                from,
                to,
                drawn,
                drawn * low - 0.008,
                drawn * front,
                entry.tick,
            ));
            scene.push(label(
                [0.0, drawn * high + 0.012, 0.0],
                format!(
                    "{} bricks: {} certified, {} with a flat corner",
                    mesh.cells.len(),
                    certified,
                    flat
                ),
            ));
        }

        let mut sorted: Vec<f64> = q.iter().map(|b| b.scaled_jacobian).collect();
        sorted.sort_by(f64::total_cmp);
        let count = sorted.len().max(1) as f64;
        let curve: Vec<[f64; 2]> = sorted
            .iter()
            .enumerate()
            .map(|(i, s)| [100.0 * (i as f64 + 0.5) / count, *s])
            .collect();
        let readouts = vec![
            readout("Bricks", mesh.cells.len() as f64, ""),
            readout("Bricks in each layer", per_layer as f64, ""),
            readout("Nodes", mesh.nodes.len() as f64, ""),
            readout(
                "Lattice cubes of 5 mm on the same surface",
                entry.lattice_cubes.unwrap_or(0) as f64,
                "",
            ),
            readout("Smallest scaled Jacobian at a corner", smallest_scaled, ""),
            readout(
                "Bricks certified by their Bernstein coefficients",
                certified as f64,
                "",
            ),
            readout(
                "Bricks with a corner where the Jacobian is zero or less",
                flat as f64,
                "",
            ),
            readout(
                "Largest ratio of Jacobians within a brick (Gauss points)",
                worst_ratio,
                "",
            ),
            readout("Volume of the bricks", 1e6 * volume, "cm³"),
            readout(
                "Volume of the swept shape over the same length",
                1e6 * swept_volume,
                "cm³",
            ),
        ];
        let notice = if flat > 0 {
            format!(
                "{flat} bricks have a corner where the Jacobian is zero or negative: the map is \
                 singular or folded there, and such a brick cannot be used by the solver."
            )
        } else {
            String::new()
        };
        Frame {
            time: self.time,
            readouts,
            scene,
            plots: vec![PlotData {
                name: "quality".into(),
                series: vec![series("each brick", curve, SeriesKind::Model)],
                cursor: None,
            }],
            notice,
        }
    }
}
