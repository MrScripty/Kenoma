//! Fibre directions from the shape of a body: a potential that is 0 at one
//! attachment and 1 at the other, fibres along its slope, the body's
//! cross-section along the way, and the rule that calls its thin parts
//! tendon.

use std::f64::consts::{FRAC_PI_2, PI};

use biomech::geometry::mesh::TriangleMesh;
use biomech::tissue::fibre_field::{FibreField, Stations};
use biomech::tissue::lattice::{Lattice, LatticeSettings};
use biomech::tissue::regions::{Region, Regions, DEFAULT_TENDON_AREA_FRACTION};
use biomech::tissue::solid::DEFAULT_MIN_FILL;
use nalgebra::{Matrix3, Vector3};

use super::block::point;
use super::surfaces::{asset, bent_tube, biceps_long_head, evenly, geometry_error, revolved};
use super::{dashed_series, label, line, model_series, plot_spec, readout, source};
use crate::labs::Panel;
use crate::view::{Camera, Description, Frame, Item, MeshAsset, PlotData, Role};
use crate::{Lab, LabError};

/// Seconds Play takes to raise the threshold from the smallest value the
/// control offers to the largest.
const SWEEP_SECONDS: f64 = 8.0;
/// Range and step of the threshold control: the fraction of the largest
/// cross-section below which the body counts as tendon.
const THRESHOLD: (f64, f64, f64) = (0.05, 0.95, 0.05);

/// Radius and length of the straight bar and of the bent tube's section.
const BAR_RADIUS: f64 = 0.012;
const BAR_LENGTH: f64 = 0.06;
/// Radius of the arc the bent tube's centre line follows.
const BEND_RADIUS: f64 = 0.06;
/// The bar with thin ends: radius of its ends and of its belly, and the
/// lengths of an end, of a taper and of the belly.
const THIN_RADIUS: f64 = 0.005;
const BELLY_RADIUS: f64 = 0.012;
const END_LENGTH: f64 = 0.02;
const TAPER_LENGTH: f64 = 0.028;
const BELLY_LENGTH: f64 = 0.024;

/// Radius of the bar with thin ends at distance `s` from its origin end.
fn thin_ended_radius(s: f64) -> f64 {
    let whole = 2.0 * (END_LENGTH + TAPER_LENGTH) + BELLY_LENGTH;
    let from_end = s.min(whole - s);
    let up_taper = ((from_end - END_LENGTH) / TAPER_LENGTH).clamp(0.0, 1.0);
    THIN_RADIUS + (BELLY_RADIUS - THIN_RADIUS) * up_taper
}

/// Which exact fibre direction a shape has, for the shapes that have one.
#[derive(Clone, Copy, PartialEq)]
enum Exact {
    /// Along the x axis everywhere.
    Straight,
    /// Along the circle round the bend's axis, which passes through
    /// `centre` and runs along z.
    Bent { centre: [f64; 2] },
    /// Not known in closed form.
    Unknown,
}

/// A body the lab can find fibres in.
struct Shape {
    name: &'static str,
    mesh: TriangleMesh,
    /// Lattice spacing, in metres.
    spacing: f64,
    /// Number of slices the body is sorted into from origin to insertion.
    slices: usize,
    /// Factor by which the body is drawn smaller than life.
    drawn: f64,
    /// Distance between the ruler's ticks, in true metres.
    tick: f64,
    exact: Exact,
    ends: Ends,
}

/// Where a shape is attached.
#[derive(Clone, Copy)]
enum Ends {
    /// The origin is the nodes with x below `low`, the insertion those with
    /// x above `high`.
    AlongX { low: f64, high: f64 },
    /// A tube that starts on the plane x = `corner` and ends on the plane
    /// y = `corner`: the origin is the nodes within `reach` of the first
    /// plane and the insertion those within `reach` of the second, each on
    /// its own half of the bend.
    Tube { corner: f64, reach: f64 },
}

impl Ends {
    fn origin(self, p: &Vector3<f64>) -> bool {
        match self {
            Self::AlongX { low, .. } => p.x < low,
            Self::Tube { corner, reach } => {
                p.x < corner + reach && p.y > corner + 0.5 * BEND_RADIUS
            }
        }
    }

    fn insertion(self, p: &Vector3<f64>) -> bool {
        match self {
            Self::AlongX { high, .. } => p.x > high,
            Self::Tube { corner, reach } => {
                p.y < corner + reach && p.x > corner + 0.5 * BEND_RADIUS
            }
        }
    }
}

/// A shape's lattice, potential and slices.
struct Solved {
    lattice: Lattice,
    field: FibreField,
    stations: Stations,
    /// Greatest angle between a brick's fibre and the exact direction, in
    /// degrees, where the exact direction is known.
    worst_angle: Option<f64>,
}

pub(crate) struct FibreFieldLab {
    panel: Panel,
    time: f64,
    shapes: Vec<Shape>,
    /// What has been solved so far, one slot for each shape.
    solved: Vec<Option<Solved>>,
}

fn shapes() -> Result<Vec<Shape>, LabError> {
    let half = 0.5 * BAR_LENGTH;
    let bar = revolved(&evenly(-half, half, 12), |_| BAR_RADIUS, 64)?;
    let whole = 2.0 * (END_LENGTH + TAPER_LENGTH) + BELLY_LENGTH;
    // A ring of vertices at every change of slope, and a few between.
    let mut stations = vec![0.0];
    for (length, pieces) in [
        (END_LENGTH, 4),
        (TAPER_LENGTH, 7),
        (BELLY_LENGTH, 4),
        (TAPER_LENGTH, 7),
        (END_LENGTH, 4),
    ] {
        let start = stations.last().copied().unwrap_or(0.0);
        stations.extend(
            (1..=pieces).map(|piece| start + length * f64::from(piece) / f64::from(pieces)),
        );
    }
    let offset = 0.5 * whole;
    let shifted: Vec<f64> = stations.iter().map(|s| s - offset).collect();
    let thin_ended = revolved(&shifted, |x| thin_ended_radius(x + offset), 48)?;
    // The tube is moved so that the middle of its bounding box is at the origin.
    let shift = -0.5 * (BEND_RADIUS + BAR_RADIUS);
    let tube = bent_tube(BEND_RADIUS, BAR_RADIUS, FRAC_PI_2, 24, 64)?
        .transformed(&Matrix3::identity(), &Vector3::new(shift, shift, 0.0))
        .map_err(geometry_error)?;
    let biceps = biceps_long_head()?;
    let biceps_bounds = biceps
        .bounds()
        .ok_or_else(|| LabError::Model("the muscle surface has no vertices".into()))?;
    let (left, right) = (biceps_bounds.min.x, biceps_bounds.max.x);
    let spacing = 0.004;
    let biceps_spacing = 0.005;
    Ok(vec![
        Shape {
            name: "straight-bar",
            mesh: bar,
            spacing,
            slices: 15,
            drawn: 1.0,
            tick: 0.01,
            exact: Exact::Straight,
            ends: Ends::AlongX {
                low: -half + 0.5 * spacing,
                high: half - 0.5 * spacing,
            },
        },
        Shape {
            name: "thin-ended-bar",
            mesh: thin_ended,
            spacing,
            slices: 60,
            drawn: 0.75,
            tick: 0.01,
            exact: Exact::Unknown,
            ends: Ends::AlongX {
                low: -offset + 0.5 * spacing,
                high: offset - 0.5 * spacing,
            },
        },
        Shape {
            name: "bent-tube",
            mesh: tube,
            spacing,
            slices: 15,
            drawn: 0.7,
            tick: 0.01,
            exact: Exact::Bent {
                centre: [shift, shift],
            },
            ends: Ends::Tube {
                corner: shift,
                reach: 0.5 * spacing,
            },
        },
        Shape {
            name: "biceps-long-head",
            mesh: biceps,
            spacing: biceps_spacing,
            slices: 120,
            drawn: 0.3,
            tick: 0.05,
            exact: Exact::Unknown,
            ends: Ends::AlongX {
                low: left + biceps_spacing,
                high: right - biceps_spacing,
            },
        },
    ])
}

fn solve(shape: &Shape) -> Result<Solved, LabError> {
    let lattice = Lattice::from_surface(&shape.mesh, &LatticeSettings::with_spacing(shape.spacing))
        .map_err(geometry_error)?;
    let origin = lattice.nodes_where(|p| shape.ends.origin(p));
    let insertion = lattice.nodes_where(|p| shape.ends.insertion(p));
    let field = FibreField::solve(&lattice, &origin, &insertion, DEFAULT_MIN_FILL)
        .map_err(geometry_error)?;
    let stations = field
        .stations(&lattice, shape.slices)
        .map_err(geometry_error)?;
    let exact_at = |centre: &Vector3<f64>| -> Option<Vector3<f64>> {
        match shape.exact {
            Exact::Straight => Some(Vector3::x()),
            Exact::Bent { centre: [cx, cy] } => {
                // Angle round the bend, from the y axis towards the x axis.
                let round = (centre.x - cx).atan2(centre.y - cy);
                Some(Vector3::new(round.cos(), -round.sin(), 0.0))
            }
            Exact::Unknown => None,
        }
    };
    let half = Vector3::repeat(0.5 * shape.spacing);
    let worst_angle = field
        .directions()
        .iter()
        .enumerate()
        .filter_map(|(cell, direction)| {
            let exact = exact_at(&(lattice.cell_corner(cell) + half))?;
            Some(direction.angle(&exact).to_degrees())
        })
        .reduce(f64::max);
    Ok(Solved {
        lattice,
        field,
        stations,
        worst_angle,
    })
}

impl FibreFieldLab {
    pub(crate) fn new() -> Result<Self, LabError> {
        let panel = Panel::new()
            .choice(
                "shape",
                "Shape",
                &[
                    "straight bar, 60 mm long",
                    "bar with thin ends, 120 mm long",
                    "bent tube, radius 12 mm",
                    "long head of the biceps",
                ],
                0,
            )
            .range(
                "threshold",
                "Tendon where the cross-section is below this fraction of the largest",
                "",
                THRESHOLD,
                DEFAULT_TENDON_AREA_FRACTION,
                true,
            );
        let shapes = shapes()?;
        let solved = shapes.iter().map(|_| None).collect();
        let mut lab = Self {
            panel,
            time: 0.0,
            shapes,
            solved,
        };
        lab.prepare()?;
        Ok(lab)
    }

    fn chosen(&self) -> usize {
        self.panel.get("shape") as usize
    }

    /// Solves the chosen shape if it has not been solved yet.
    fn prepare(&mut self) -> Result<(), LabError> {
        let chosen = self.chosen();
        let (Some(shape), Some(slot)) = (self.shapes.get(chosen), self.solved.get_mut(chosen))
        else {
            return Err(LabError::Model("no such shape".into()));
        };
        if slot.is_none() {
            *slot = Some(solve(shape)?);
        }
        Ok(())
    }

    /// The threshold at the present time: the value set while the lab is at
    /// rest, and a climb from the smallest to the largest while it runs.
    fn threshold(&self) -> f64 {
        if self.time == 0.0 {
            self.panel.get("threshold")
        } else {
            let (low, high, step) = THRESHOLD;
            let climbed = low + (high - low) * (self.time / SWEEP_SECONDS).min(1.0);
            // Whole steps of the control, so the readouts stay round.
            (climbed / step).round() * step
        }
    }

    fn current(&self) -> Option<(&Shape, &Solved)> {
        let chosen = self.chosen();
        Some((self.shapes.get(chosen)?, self.solved.get(chosen)?.as_ref()?))
    }
}

/// Distance along the fibres from the origin to the middle of each slice,
/// and to the far side of each slice, in metres.
fn distances(stations: &Stations) -> (Vec<f64>, Vec<f64>) {
    let mut middles = Vec::with_capacity(stations.count());
    let mut ends = Vec::with_capacity(stations.count());
    let mut so_far = 0.0;
    for thickness in &stations.thickness {
        middles.push(so_far + 0.5 * thickness);
        so_far += thickness;
        ends.push(so_far);
    }
    (middles, ends)
}

impl Lab for FibreFieldLab {
    fn describe(&self) -> Description {
        Description {
            name: "fibre-field".into(),
            title: "Fibre directions and tendon from the shape alone".into(),
            summary: "A body on a lattice of bricks, with a potential that is 0 on the bricks' \
                      corners at one end, 1 at the other, and as smooth as it can be in between. \
                      Each short line is the fibre direction of one brick: the direction in \
                      which the potential rises fastest. Slices of equal steps of the potential \
                      give the cross-section along the body, and the body is called tendon \
                      (purple lines) from each end for as long as its cross-section stays below \
                      the chosen fraction of the largest; the rest is muscle (red lines). The \
                      attachments are simply the two ends of each shape, and the threshold is a \
                      choice, not a measurement. The straight bar has a radius of 12 mm, the \
                      tube is bent through a right angle on an arc of radius 60 mm, and the \
                      muscle's surface comes from an anatomy atlas. The bar with thin ends is \
                      drawn at three quarters of its size, the bent tube at seven tenths and the \
                      muscle at three tenths; the rulers are numbered in true millimetres."
                .into(),
            controls: self.panel.controls(),
            plots: vec![
                plot_spec(
                    "area",
                    "Cross-section along the body",
                    "distance along the fibres from the origin (mm)",
                    "cross-section (mm²)",
                ),
                plot_spec(
                    "potential",
                    "Potential along the body",
                    "distance along the fibres from the origin (mm)",
                    "potential",
                ),
            ],
            sources: vec![
                source(
                    "choi2013-laplacian-fascicles",
                    "Fibre directions as the gradient of a solution of Laplace's equation with \
                     no flow through the muscle's surface (read in part: the abstract and the \
                     theoretical foundation; the lab fixes the potential at the attachments \
                     where the paper fixes the flow).",
                ),
                source(
                    "mcadams2011-skinning",
                    "A body laid over a regular lattice of cubes (read in part).",
                ),
                source(
                    "bodyparts3d-2009",
                    "Surface of the long head of the right biceps, atlas element FJ1478, with \
                     corners stored twice merged, two specks that enclose no volume dropped and \
                     its shading normals not kept; no point of it was moved.",
                ),
            ],
            camera: Camera {
                target: [0.0, -0.002, 0.0],
                extent: [0.125, 0.09],
                azimuth: 0.0,
                elevation: 12.0,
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
            self.prepare()?;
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
        let threshold = self.threshold();
        let mut readouts = vec![readout(
            "Tendon below this fraction of the largest cross-section",
            threshold,
            "",
        )];
        let mut scene = Vec::new();
        let plots;
        let mut notice = String::new();
        let regions = self.current().and_then(|(shape, solved)| {
            Regions::from_area(&solved.lattice, &solved.field, &solved.stations, threshold)
                .ok()
                .map(|regions| (shape, solved, regions))
        });
        if let Some((shape, solved, regions)) = regions {
            let (lattice, stations) = (&solved.lattice, &solved.stations);
            let drawn = shape.drawn;
            let h = shape.spacing;
            let whole = stations.length();
            let (tendon_bricks, muscle_bricks) =
                regions
                    .cells
                    .iter()
                    .fold((0_usize, 0_usize), |(tendon, muscle), region| {
                        if *region == Region::Muscle {
                            (tendon, muscle + 1)
                        } else {
                            (tendon + 1, muscle)
                        }
                    });
            readouts.extend([
                readout("Length along the fibres", 1e3 * whole, "mm"),
                readout("Largest cross-section", 1e6 * regions.largest_area, "mm²"),
                readout(
                    "Cross-section below which the body is tendon",
                    1e6 * threshold * regions.largest_area,
                    "mm²",
                ),
                readout(
                    "Tendon at the origin end",
                    1e3 * regions.origin_tendon_length,
                    "mm",
                ),
                readout("Muscle belly", 1e3 * regions.belly_length, "mm"),
                readout(
                    "Tendon at the insertion end",
                    1e3 * regions.insertion_tendon_length,
                    "mm",
                ),
                readout("Bricks of tendon", tendon_bricks as f64, ""),
                readout("Bricks of muscle", muscle_bricks as f64, ""),
            ]);
            if let Some(worst) = solved.worst_angle {
                readouts.push(readout(
                    "Greatest angle between a brick's fibre and the exact direction",
                    worst,
                    "°",
                ));
            }

            scene.push(Item::Asset {
                name: shape.name.into(),
                origin: [0.0; 3],
                axes: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
                scale: drawn,
                role: Role::Reference,
            });
            // One short line for each brick that is at least half inside.
            let half = Vector3::repeat(0.5 * h);
            for (index, cell) in lattice.cells().iter().enumerate() {
                if cell.fill < 0.5 {
                    continue;
                }
                let (Some(direction), Some(region)) = (
                    solved.field.directions().get(index),
                    regions.cells.get(index),
                ) else {
                    continue;
                };
                let centre = lattice.cell_corner(index) + half;
                let reach = direction * (0.4 * h);
                scene.push(line(
                    vec![
                        point(&((centre - reach) * drawn)),
                        point(&((centre + reach) * drawn)),
                    ],
                    // Tendon's own pale colour would not show against the
                    // pale surface, so its lines take the accent colour.
                    if *region == Region::Muscle {
                        Role::Muscle
                    } else {
                        Role::Accent
                    },
                ));
            }
            // Labels where the body begins, ends and changes from tendon to
            // muscle: at the centre of the slice that holds each place.
            let centre_of = |potential: f64| -> Option<[f64; 3]> {
                let slice = stations.station_of(potential.clamp(0.0, 1.0 - 1e-9));
                stations.centroid.get(slice).map(|c| point(&(c * drawn)))
            };
            let lifted = |at: Option<[f64; 3]>, lift: f64| at.map(|[x, y, z]| [x, y + lift, z]);
            let lift = drawn * (regions.largest_area / PI).sqrt() + 0.006;
            if let Some(at) = lifted(centre_of(0.0), lift) {
                scene.push(label(at, "origin, potential 0"));
            }
            // The bent tube ends pointing downwards, so its insertion is
            // named beside its end and not above it.
            let insertion_label = match shape.ends {
                Ends::AlongX { .. } => lifted(centre_of(1.0), lift),
                Ends::Tube { .. } => centre_of(1.0).map(|[x, y, z]| [x + lift + 0.012, y, z]),
            };
            if let Some(at) = insertion_label {
                scene.push(label(at, "insertion, potential 1"));
            }
            // Each part named under its own middle.
            let (first, last) = (regions.origin_boundary, regions.insertion_boundary);
            for (from, to, name, length) in [
                (0.0, first, "tendon", regions.origin_tendon_length),
                (first, last, "muscle belly", regions.belly_length),
                (last, 1.0, "tendon", regions.insertion_tendon_length),
            ] {
                if to > from {
                    if let Some(at) = lifted(centre_of(0.5 * (from + to)), -lift) {
                        scene.push(label(at, format!("{name} {:.1} mm", 1e3 * length)));
                    }
                }
            }
            // A ruler under the body in true millimetres.
            let origin = lattice.origin();
            let [nx, _, nz] = lattice.cells_per_axis();
            let from = (origin.x / shape.tick).floor() * shape.tick;
            let to = ((origin.x + nx as f64 * h) / shape.tick).ceil() * shape.tick;
            let below = drawn * origin.y - 0.007;
            let front = drawn * (origin.z + nz as f64 * h);
            scene.push(Item::Ruler {
                from: [drawn * from, below, front],
                to: [drawn * to, below, front],
                ticks: ((to - from) / shape.tick).round() as u32,
                major: 2,
                value_from: 1e3 * from,
                value_to: 1e3 * to,
                unit: "mm".into(),
            });

            let (middles, ends) = distances(stations);
            let area: Vec<[f64; 2]> = middles
                .iter()
                .zip(&stations.area)
                .map(|(s, a)| [1e3 * s, 1e6 * a])
                .collect();
            let level = 1e6 * threshold * regions.largest_area;
            let mut potential = vec![[0.0, 0.0]];
            potential.extend(
                ends.iter().enumerate().map(|(slice, s)| {
                    [1e3 * s, (slice + 1) as f64 / stations.count().max(1) as f64]
                }),
            );
            let mut potential_series = vec![model_series(
                "potential at the faces of the slices",
                potential,
            )];
            if shape.exact != Exact::Unknown {
                let exact_length = match shape.exact {
                    Exact::Bent { .. } => BEND_RADIUS * FRAC_PI_2,
                    _ => BAR_LENGTH,
                };
                potential_series.push(dashed_series(
                    "exact: distance along the centre line ÷ its length",
                    vec![[0.0, 0.0], [1e3 * exact_length, 1.0]],
                ));
            }
            let mut area_series = vec![
                model_series("cross-section of each slice", area),
                dashed_series(
                    "tendon below this line",
                    vec![[0.0, level], [1e3 * whole, level]],
                ),
            ];
            if shape.exact != Exact::Unknown {
                let exact_area = 1e6 * PI * BAR_RADIUS * BAR_RADIUS;
                area_series.push(dashed_series(
                    "exact: π × radius²",
                    vec![[0.0, exact_area], [1e3 * whole, exact_area]],
                ));
            }
            plots = vec![
                PlotData {
                    name: "area".into(),
                    series: area_series,
                    cursor: None,
                },
                PlotData {
                    name: "potential".into(),
                    series: potential_series,
                    cursor: None,
                },
            ];
        } else {
            notice = "The regions could not be worked out for this shape.".into();
            plots = ["area", "potential"]
                .into_iter()
                .map(|name| PlotData {
                    name: name.into(),
                    series: Vec::new(),
                    cursor: None,
                })
                .collect();
        }
        if notice.is_empty() && self.time >= SWEEP_SECONDS {
            notice = "The threshold has reached the largest value the control offers. Press \
                      Reset to return to the value set."
                .into();
        }
        Frame {
            time: self.time,
            readouts,
            scene,
            plots,
            notice,
        }
    }
}
