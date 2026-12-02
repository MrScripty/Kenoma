//! The surface of the long head of the biceps rebuilt with even triangles:
//! the atlas's slivers and long edges against the remeshed surface, and
//! what the remeshing keeps (shape, volume, the attachments' areas).

use biomech::geometry::mesh::TriangleMesh;
use biomech::geometry::remesh::{
    edge_lengths, hausdorff_distance, percentile, remesh, smallest_angles, triangle_regions,
    Options,
};
use biomech_arm::tissue_definition::SurfaceDefinition;
use nalgebra::{Rotation3, Vector3};
use serde::Deserialize;

use crate::labs::joints::kit::{self, model_error, point, readout, source, stopped, trimmed};
use crate::labs::Panel;
use crate::view::{Callout, Camera, Description, Frame, Item, PlotData, Role, SeriesKind};
use crate::{Lab, LabError};

/// Seconds Play shows each iteration for.
const SECONDS_PER_ITERATION: f64 = 0.8;
/// Width of a bar of the angle histogram, in degrees.
const BIN: f64 = 5.0;
/// Triangles whose smallest angle is under this, in degrees, are drawn as
/// slivers.
const SLIVER: f64 = 20.0;
/// The names of the attachments of the muscle shown (the long head of
/// biceps), in the order of [`atlas_muscle`]'s vertex sets.
const ATTACHMENTS: [&str; 3] = [
    "origin on the scapula",
    "insertion on the radius",
    "held to the humerus",
];

fn series(label: &str, points: Vec<[f64; 2]>) -> crate::view::Series {
    kit::series(label, points, SeriesKind::Model)
}

/// What is measured on one surface.
#[derive(Clone, Debug)]
struct Measures {
    triangles: usize,
    vertices: usize,
    angles: Vec<f64>,
    under_10: f64,
    under_20: f64,
    median_angle: f64,
    median_edge: f64,
    longest_edge: f64,
    volume: f64,
    area: f64,
    hausdorff: f64,
    attachments: Vec<f64>,
}

struct Stage {
    mesh: TriangleMesh,
    measures: Measures,
    /// Each triangle's attachment, read by projection onto the atlas.
    labels: Vec<u8>,
}

/// Tissue round 23: the long head of biceps as the atlas draws it, before
/// the builder remeshes it for the tissue arm, with its attachments
/// (`models/arm/tissue-atlas-biceps-long.json`, written by the builder).
const ATLAS_SURFACE: &str = include_str!("../../../../../models/arm/tissue-atlas-biceps-long.json");

#[derive(Deserialize)]
struct DrawnSurface {
    surface: SurfaceDefinition,
    origin: Vec<u32>,
    insertion: Vec<u32>,
    held: Vec<u32>,
}

/// The atlas surface laid along x, shoulder end at the left, middle of its
/// box at the origin, with its attachments as vertex sets.
fn atlas_muscle() -> Result<(TriangleMesh, Vec<Vec<u32>>), LabError> {
    let drawn: DrawnSurface = serde_json::from_str(ATLAS_SURFACE).map_err(model_error)?;
    let mesh = drawn.surface.mesh().map_err(model_error)?;
    let regions = vec![drawn.origin, drawn.insertion, drawn.held];
    let centroid = |set: &[u32]| -> Vector3<f64> {
        let sum: Vector3<f64> = set
            .iter()
            .filter_map(|&v| mesh.vertices().get(v as usize))
            .sum();
        sum / set.len().max(1) as f64
    };
    let axis = centroid(&regions[1]) - centroid(&regions[0]);
    let turn = Rotation3::rotation_between(&axis, &Vector3::x())
        .ok_or_else(|| model_error("the muscle has no long axis"))?;
    let turned = mesh
        .transformed(turn.matrix(), &Vector3::zeros())
        .map_err(model_error)?;
    let centre = turned
        .bounds()
        .ok_or_else(|| model_error("the muscle surface has no vertices"))?
        .centre();
    let placed = turned
        .transformed(&nalgebra::Matrix3::identity(), &(-centre))
        .map_err(model_error)?;
    Ok((placed, regions))
}

/// The area of the triangles of each attachment, from each triangle's
/// attachment (0 for none).
fn attachment_areas(mesh: &TriangleMesh, labels: &[u8]) -> Vec<f64> {
    let mut areas = vec![0.0; ATTACHMENTS.len()];
    for (t, &label) in labels.iter().enumerate() {
        if let Some(area) = (label as usize)
            .checked_sub(1)
            .and_then(|i| areas.get_mut(i))
        {
            let [p, q, r] = mesh.triangle(t);
            *area += (q - p).cross(&(r - p)).norm() / 2.0;
        }
    }
    areas
}

fn measure(
    mesh: &TriangleMesh,
    original: &TriangleMesh,
    labels: &[u8],
) -> Result<Measures, LabError> {
    let angles = smallest_angles(mesh);
    let mut sorted = angles.clone();
    sorted.sort_by(f64::total_cmp);
    let share = |limit: f64| {
        100.0 * angles.iter().filter(|&&a| a < limit).count() as f64 / angles.len().max(1) as f64
    };
    let edges = edge_lengths(mesh);
    Ok(Measures {
        triangles: mesh.triangles().len(),
        vertices: mesh.vertices().len(),
        under_10: share(10.0),
        under_20: share(20.0),
        median_angle: percentile(&sorted, 0.5),
        median_edge: percentile(&edges, 0.5),
        longest_edge: edges.last().copied().unwrap_or(0.0),
        volume: mesh.signed_volume(),
        area: mesh.surface_area(),
        hausdorff: hausdorff_distance(mesh, original).map_err(model_error)?,
        attachments: attachment_areas(mesh, labels),
        angles,
    })
}

pub(crate) struct RemeshLab {
    panel: Panel,
    time: f64,
    original: TriangleMesh,
    regions: Vec<Vec<u32>>,
    stages: Vec<Stage>,
}

impl RemeshLab {
    pub(crate) fn new() -> Result<Self, LabError> {
        let panel = Panel::new()
            .range(
                "edge",
                "Target edge length L",
                "mm",
                (3.0, 8.0, 0.5),
                4.0,
                true,
            )
            .range(
                "iterations",
                "Iterations of split, collapse, flip, smooth and project",
                "",
                (0.0, 10.0, 1.0),
                5.0,
                true,
            )
            .choice(
                "attachments",
                "Boundaries of the attachments",
                &["kept as feature loops", "free to move"],
                0,
            );
        let (original, regions) = atlas_muscle()?;
        let mut lab = Self {
            panel,
            time: 0.0,
            original,
            regions,
            stages: Vec::new(),
        };
        lab.rebuild()?;
        Ok(lab)
    }

    fn rebuild(&mut self) -> Result<(), LabError> {
        let (original, regions) = (&self.original, &self.regions);
        let labels = triangle_regions(original, regions).map_err(model_error)?;
        let options = Options {
            target_edge: self.panel.get("edge") / 1e3,
            keep_regions: self.panel.get("attachments") < 0.5,
        };
        let iterations = self.panel.get("iterations").round() as usize;
        let surfaces = remesh(original, regions, options, iterations).map_err(model_error)?;
        self.stages = surfaces
            .into_iter()
            .map(|(mesh, kept)| {
                // Kept loops carry each triangle's attachment through the
                // passes; free ones are read by projection onto the atlas.
                let labels = if options.keep_regions {
                    kept
                } else {
                    projected_labels(&mesh, original, &labels)?
                };
                let measures = measure(&mesh, original, &labels)?;
                Ok(Stage {
                    mesh,
                    measures,
                    labels,
                })
            })
            .collect::<Result<_, LabError>>()?;
        Ok(())
    }

    /// The iteration shown: the last at rest, and one after another from
    /// the atlas surface while Play runs.
    fn shown(&self) -> usize {
        let last = self.stages.len().saturating_sub(1);
        if self.time <= 0.0 {
            last
        } else {
            ((self.time / SECONDS_PER_ITERATION).floor() as usize).min(last)
        }
    }

    fn histogram(angles: &[f64]) -> Vec<[f64; 2]> {
        let bins = (60.0 / BIN) as usize;
        let mut counts = vec![0usize; bins];
        for &a in angles {
            let bin = ((a / BIN).floor().max(0.0) as usize).min(bins - 1);
            counts[bin] += 1;
        }
        let total = angles.len().max(1) as f64;
        let mut points = Vec::new();
        for (i, count) in counts.iter().enumerate() {
            let share = 100.0 * *count as f64 / total;
            let (low, high) = (i as f64 * BIN, (i + 1) as f64 * BIN);
            points.push([low, share]);
            points.push([high, share]);
        }
        points
    }

    fn scene(stage: &Stage) -> Vec<Item> {
        let (mesh, labels) = (&stage.mesh, &stage.labels);
        let vertices: Vec<[f64; 3]> = mesh.vertices().iter().map(point).collect();
        let (mut plain, mut slivers, mut attached) = (Vec::new(), Vec::new(), Vec::new());
        for (t, corners) in mesh.triangles().iter().enumerate() {
            if labels.get(t).copied().unwrap_or(0) > 0 {
                attached.push(*corners);
            } else if stage.measures.angles.get(t).copied().unwrap_or(0.0) < SLIVER {
                slivers.push(*corners);
            } else {
                plain.push(*corners);
            }
        }
        let mut scene = Vec::new();
        for (triangles, role) in [
            (plain, Role::Muscle),
            (slivers, Role::Accent),
            (attached, Role::Tendon),
        ] {
            if !triangles.is_empty() {
                scene.push(Item::Mesh {
                    vertices: vertices.clone(),
                    triangles,
                    role,
                });
            }
        }
        let (low, high) = mesh
            .bounds()
            .map_or((Vector3::zeros(), Vector3::zeros()), |b| (b.min, b.max));
        let below = low.y - 0.012;
        let span = (1e3 * (high.x - low.x) / 50.0).ceil() * 50.0;
        scene.push(Item::Ruler {
            from: [low.x, below, 0.0],
            to: [low.x + span / 1e3, below, 0.0],
            ticks: (span / 10.0) as u32,
            major: 5,
            value_from: 0.0,
            value_to: span,
            unit: "mm".into(),
        });
        let mut callouts = Vec::new();
        for (index, name) in ATTACHMENTS.iter().enumerate() {
            let region = (index + 1) as u8;
            let centres: Vec<Vector3<f64>> = labels
                .iter()
                .enumerate()
                .filter(|(_, &l)| l == region)
                .map(|(t, _)| {
                    let [p, q, r] = mesh.triangle(t);
                    (p + q + r) / 3.0
                })
                .collect();
            if let Some(first) = centres.first() {
                callouts.push(Callout {
                    at: point(first),
                    text: format!(
                        "{name}: {} mm²",
                        trimmed(1e6 * stage.measures.attachments[index], 1)
                    ),
                });
            }
        }
        let sliver = (0..mesh.triangles().len()).find(|&t| {
            labels.get(t).copied().unwrap_or(0) == 0
                && stage.measures.angles.get(t).copied().unwrap_or(90.0) < SLIVER
        });
        if let Some(t) = sliver {
            let [p, q, r] = mesh.triangle(t);
            callouts.push(Callout {
                at: point(&((p + q + r) / 3.0)),
                text: format!(
                    "highlighted: smallest angle under {SLIVER:.0}° ({} %)",
                    trimmed(stage.measures.under_20, 1)
                ),
            });
        }
        scene.push(Item::Callouts {
            labels: callouts,
            clear_of: vec![
                point(&low),
                point(&high),
                [low.x, below, 0.0],
                [low.x + span / 1e3, below, 0.0],
            ],
        });
        scene
    }

    fn build(&self) -> Result<Frame, LabError> {
        let shown = self.shown();
        let stage = self
            .stages
            .get(shown)
            .ok_or_else(|| model_error("nothing has been remeshed"))?;
        let first = &self
            .stages
            .first()
            .ok_or_else(|| model_error("nothing has been remeshed"))?
            .measures;
        let now = &stage.measures;
        let mut readouts = vec![
            readout("Iteration shown", shown as f64, ""),
            readout("Triangles", now.triangles as f64, ""),
            readout("Vertices", now.vertices as f64, ""),
            readout("Median edge", 1e3 * now.median_edge, "mm"),
            readout("Longest edge", 1e3 * now.longest_edge, "mm"),
            readout("Median smallest angle", now.median_angle, "°"),
            readout("Triangles with smallest angle under 10°", now.under_10, "%"),
            readout("Triangles with smallest angle under 20°", now.under_20, "%"),
            readout(
                "Farthest distance between the new and the atlas surface",
                1e3 * now.hausdorff,
                "mm",
            ),
            readout("Area of the surface", 1e4 * now.area, "cm²"),
            readout("Volume enclosed", 1e6 * now.volume, "cm³"),
            readout(
                "Change of volume",
                100.0 * (now.volume - first.volume) / first.volume,
                "%",
            ),
            readout(
                "Offset of the whole surface that would restore the volume",
                1e3 * (first.volume - now.volume) / now.area,
                "mm",
            ),
        ];
        for (index, name) in ATTACHMENTS.iter().enumerate() {
            let (before, after) = (first.attachments[index], now.attachments[index]);
            readouts.push(readout(&format!("Area of the {name}"), 1e6 * after, "mm²"));
            readouts.push(readout(
                &format!("Change of the area of the {name}"),
                if before > 0.0 {
                    100.0 * (after - before) / before
                } else {
                    0.0
                },
                "%",
            ));
        }
        let progress: Vec<[f64; 2]> = self
            .stages
            .iter()
            .enumerate()
            .map(|(i, s)| [i as f64, s.measures.under_20])
            .collect();
        let farthest: Vec<[f64; 2]> = self
            .stages
            .iter()
            .enumerate()
            .map(|(i, s)| [i as f64, 1e3 * s.measures.hausdorff])
            .collect();
        let last = self.stages.len().saturating_sub(1);
        let notice = if self.time > 0.0 && shown == last {
            "Replay finished: this is the surface after the last iteration. Press Reset to see it again at rest."
                .to_string()
        } else {
            String::new()
        };
        Ok(Frame {
            time: self.time,
            readouts,
            scene: Self::scene(stage),
            plots: vec![
                PlotData {
                    name: "angles".into(),
                    series: vec![
                        series("atlas surface", Self::histogram(&first.angles)),
                        series(
                            &format!("after iteration {shown}"),
                            Self::histogram(&now.angles),
                        ),
                    ],
                    cursor: None,
                },
                PlotData {
                    name: "progress".into(),
                    series: vec![
                        series("triangles under 20° (%)", progress),
                        series("farthest distance from the atlas (mm)", farthest),
                    ],
                    cursor: Some([shown as f64, now.under_20]),
                },
            ],
            notice,
        })
    }
}

/// Each triangle's attachment on `mesh` (0 for none): the attachment of
/// the atlas triangle nearest its centre.
fn projected_labels(
    mesh: &TriangleMesh,
    original: &TriangleMesh,
    labels: &[u8],
) -> Result<Vec<u8>, LabError> {
    let tree = biomech::geometry::bvh::Bvh::build(original).map_err(model_error)?;
    Ok((0..mesh.triangles().len())
        .map(|t| {
            let [p, q, r] = mesh.triangle(t);
            let found = tree.closest_point(&((p + q + r) / 3.0));
            labels.get(found.triangle).copied().unwrap_or(0)
        })
        .collect())
}

impl Lab for RemeshLab {
    fn describe(&self) -> Description {
        Description {
            name: "remesh".into(),
            title: "Even triangles on the long head of the biceps".into(),
            summary: "The atlas surface of the long head of the biceps is rebuilt with \
                      triangles of nearly one edge length: long edges are split, short ones \
                      collapsed, edges flipped towards six neighbours a corner, and each \
                      corner smoothed along the surface and put back on the atlas surface. \
                      Press Play to watch the iterations one after another. The surface's \
                      shape is only as good as the atlas's, the remeshed surface is not \
                      yet the one the simulator's bodies use, and features thinner than a \
                      triangle are not resolved."
                .into(),
            controls: self.panel.controls(),
            plots: vec![
                kit::plot(
                    "angles",
                    "Smallest angle of each triangle",
                    "smallest angle (°)",
                    "share of triangles (%)",
                ),
                kit::plot(
                    "progress",
                    "Slivers and distance, iteration by iteration",
                    "iteration",
                    "% under 20°, or mm",
                ),
            ],
            sources: vec![
                source(
                    "bodyparts3d-licence",
                    "The surface of the long head of the biceps (element FJ1478), as the \
                     model builder prepared it from the atlas, and its attachments.",
                ),
                source(
                    "botsch2004",
                    "Names the method: split, collapse, flip, smooth along the surface, \
                     project back.",
                ),
                source(
                    "pmp-library",
                    "A permissively licensed reference implementation of the same method.",
                ),
            ],
            camera: Camera {
                target: [0.0, 0.0, 0.0],
                extent: [0.40, 0.12],
                azimuth: 0.0,
                elevation: 10.0,
            },
            frame_seconds: 1.0 / 60.0,
        }
    }

    fn set(&mut self, control: &str, value: f64) -> Result<(), LabError> {
        if self.panel.set(control, value)? {
            self.reset();
            self.rebuild()?;
        }
        Ok(())
    }

    fn reset(&mut self) {
        self.time = 0.0;
    }

    fn advance(&mut self, seconds: f64) -> Result<(), LabError> {
        let end = SECONDS_PER_ITERATION * (self.stages.len() as f64);
        self.time = (self.time + seconds.max(0.0)).min(end);
        Ok(())
    }

    fn frame(&self) -> Frame {
        self.build()
            .unwrap_or_else(|error| stopped(self.time, &error))
    }
}
