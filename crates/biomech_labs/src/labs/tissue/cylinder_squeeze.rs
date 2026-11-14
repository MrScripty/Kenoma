//! Two soft cylinders squeezed between two rigid plates: contact between
//! deformable bodies, equal and opposite forces across it, and the offset
//! that lets out an overlap the shapes start with.
//!
//! The two cylinders are the same body twice. They share one lattice, one
//! surface and one signed distance, all in the cylinder's own frame, and
//! differ only in where their nodes are.

use biomech::geometry::mesh::TriangleMesh;
use biomech::geometry::sdf::{SdfSettings, SignedDistanceGrid};
use biomech::tissue::contact::{
    BodyContact, BodyObstacle, ContactSettings, ContactSurface, ObstacleContact, RigidObstacle,
};
use biomech::tissue::lattice::{CellTissue, EmbeddedSurface, Lattice, LatticeSettings};
use biomech::tissue::newton::minimise;
use biomech::tissue::solid::{Material, Solid};
use biomech::tissue::sparse::Held;
use biomech::tissue::system::System;
use nalgebra::{Matrix3, Vector3};

use super::block::{model_error, point};
use super::lattice_view::Hull;
use super::surfaces::{box_surface, geometry_error, lying_cylinder};
use super::{
    arrow, label, model_series, newton_options, plot_spec, readout, ruler_mm, source,
    upright_ruler_mm, MUSCLE_BULK_MODULUS, MUSCLE_SHEAR_MODULUS,
};
use crate::labs::Panel;
use crate::view::{Camera, Description, Frame, Item, PlotData, Role};
use crate::{Lab, LabError};

/// Radius and length of each cylinder, in metres.
const RADIUS: f64 = 0.01;
const LENGTH: f64 = 0.01;
/// Edge of the lattice's bricks, in metres: four across a cylinder and two
/// along it.
const SPACING: f64 = 0.005;
/// Spacing of the cylinder's distance grid, in metres.
const GRID_SPACING: f64 = 0.00125;
/// Half the size of each plate along x and along z, and its thickness, in metres.
const PLATE_HALF: [f64; 2] = [0.02, 0.01];
const PLATE_THICKNESS: f64 = 0.004;
/// The contact pressure for which the penalty is chosen, in pascals: it
/// overlaps by a twentieth of a brick.
const PENALTY_PRESSURE: f64 = 1.0e4;
/// The plates close, or the offset falls, by no more than this at a time, in
/// metres, so that each search starts near its answer.
const LARGEST_STAGE: f64 = 0.25e-3;
/// Overlap with its plate that each cylinder is given in the starting shape
/// of the second way of loading, in metres, so that the plates hold the
/// cylinders from the first step of the search.
const FOOTHOLD: f64 = 2.0e-5;
/// Range and step of the squeeze control, in millimetres, and its default.
const SQUEEZE: (f64, f64, f64) = (0.25, 3.0, 0.25);
const DEFAULT_SQUEEZE: f64 = 1.0;
/// Real seconds between the stages in which Play loads the cylinders.
const PRESS_SECONDS: f64 = 0.25;
/// Where along a cylinder its height and width are measured: z of the ring
/// of surface points, in the cylinder's own frame. The middle of its length.
const MEASURED_AT: f64 = 0.0;

/// What the solver found for one arrangement of the plates.
#[derive(Clone, Copy)]
struct Squeezed {
    /// Upward force of the lower cylinder on the upper across their contact,
    /// and the forces of the cylinders on the lower and the upper plate
    /// (negative: downwards), in newtons.
    across: f64,
    on_lower_plate: f64,
    on_upper_plate: f64,
    /// Height and width of each cylinder's surface, lower then upper, in metres.
    heights: [f64; 2],
    widths: [f64; 2],
    /// Deepest overlap between the two cylinders beyond the offset, measured
    /// in the undeformed shape of the one entered, and into a plate, in metres.
    deepest_between: f64,
    deepest_into_plate: f64,
    /// Surface points of either cylinder inside the other.
    touching: usize,
}

pub(crate) struct CylinderSqueezeLab {
    panel: Panel,
    /// Real time handed to the lab since the last restart, in seconds.
    clock: f64,
    lattice: Lattice,
    solid: Solid,
    skin: TriangleMesh,
    embedded: EmbeddedSurface,
    /// The cylinder's surface points as the lower body of the pair, and as
    /// the upper.
    surfaces: [ContactSurface; 2],
    hull: Hull,
    held: Vec<Held>,
    /// Signed distance to the undeformed cylinder, in its own frame.
    distance: SignedDistanceGrid,
    /// Signed distance to a plate whose working face is the plane y = 0,
    /// the plate lying below it.
    plate: SignedDistanceGrid,
    /// Positions of the lower cylinder's nodes, then the upper's.
    x: Vec<Vector3<f64>>,
    /// How far the plates have closed, and the offset in force between the
    /// cylinders, for the shape in `x`, in metres.
    closed: f64,
    offset: f64,
    state: Squeezed,
    /// Squeeze (mm) against force on the lower plate (mN) and against the
    /// cylinders' loss of height (mm), for every balanced shape since the
    /// last restart that had no offset.
    force_trace: Vec<[f64; 2]>,
    height_trace: Vec<[f64; 2]>,
    /// The same two for the balanced shapes of a run that started
    /// overlapping, against the plates' closing less the offset (mm).
    release_force_trace: Vec<[f64; 2]>,
    release_height_trace: Vec<[f64; 2]>,
    /// Whether the shape in `x` belongs to a run that started overlapping.
    releasing: bool,
}

impl CylinderSqueezeLab {
    pub(crate) fn new() -> Result<Self, LabError> {
        let panel = Panel::new()
            .range(
                "squeeze",
                "Plates closer than the two cylinders' height by",
                "mm",
                SQUEEZE,
                DEFAULT_SQUEEZE,
                false,
            )
            .choice(
                "start",
                "Play starts with the cylinders",
                &[
                    "just touching: the plates close in",
                    "overlapping: the overlap is let out",
                ],
                0,
            );
        // One cylinder, its axis along z through the origin.
        let skin = lying_cylinder(0.0, RADIUS, LENGTH, 4, 48)?
            .transformed(&Matrix3::identity(), &Vector3::new(0.0, 0.0, -0.5 * LENGTH))
            .map_err(geometry_error)?;
        let lattice = Lattice::from_surface(&skin, &LatticeSettings::with_spacing(SPACING))
            .map_err(geometry_error)?;
        let solid = lattice
            .solid(
                vec![Material {
                    shear_modulus: MUSCLE_SHEAR_MODULUS,
                    bulk_modulus: MUSCLE_BULK_MODULUS,
                    fibre_law: None,
                }],
                |_| CellTissue {
                    material: 0,
                    fibre: Vector3::z(),
                    activation_group: 0,
                },
            )
            .map_err(geometry_error)?;
        let embedded = lattice.embed_surface(&skin).map_err(geometry_error)?;
        let count = lattice.nodes().len();
        let surfaces = [
            ContactSurface::new(&lattice, &embedded, 0),
            ContactSurface::new(&lattice, &embedded, count),
        ];
        let distance = SignedDistanceGrid::build(
            &skin,
            &SdfSettings {
                spacing: GRID_SPACING,
                padding: SPACING,
                narrow_band: None,
            },
        )
        .map_err(geometry_error)?;
        let slab = box_surface(
            Vector3::new(-PLATE_HALF[0], -0.01, -PLATE_HALF[1]),
            Vector3::new(2.0 * PLATE_HALF[0], 0.01, 2.0 * PLATE_HALF[1]),
            [1, 1, 1],
        )?;
        let plate = SignedDistanceGrid::build(
            &slab,
            &SdfSettings {
                spacing: SPACING,
                padding: 2.0 * SPACING,
                narrow_band: None,
            },
        )
        .map_err(geometry_error)?;
        // Each cylinder's middle planes keep it from drifting sideways or
        // along its axis, and from turning. Nothing but contact holds it up.
        let one: Vec<Held> = lattice
            .nodes()
            .iter()
            .map(|p| [p.x.abs() < 1e-9, false, p.z.abs() < 1e-9])
            .collect();
        let held = one.iter().chain(&one).copied().collect();
        let mut lab = Self {
            panel,
            clock: 0.0,
            hull: Hull::new(&lattice, |_, _| true),
            lattice,
            solid,
            skin,
            embedded,
            surfaces,
            held,
            distance,
            plate,
            x: Vec::new(),
            closed: 0.0,
            offset: 0.0,
            state: Squeezed {
                across: 0.0,
                on_lower_plate: 0.0,
                on_upper_plate: 0.0,
                heights: [2.0 * RADIUS; 2],
                widths: [2.0 * RADIUS; 2],
                deepest_between: 0.0,
                deepest_into_plate: 0.0,
                touching: 0,
            },
            force_trace: Vec::new(),
            height_trace: Vec::new(),
            release_force_trace: Vec::new(),
            release_height_trace: Vec::new(),
            releasing: false,
        };
        lab.apart();
        lab.close_to(1e-3 * DEFAULT_SQUEEZE)?;
        Ok(lab)
    }

    fn node_count(&self) -> usize {
        self.lattice.nodes().len()
    }

    /// Both cylinders undeformed, the lower one's axis `lower` above the
    /// lower plate's resting place and the upper one's axis at `upper`.
    fn placed(&self, lower: f64, upper: f64) -> Vec<Vector3<f64>> {
        let nodes = self.lattice.nodes();
        nodes
            .iter()
            .map(|p| p + Vector3::new(0.0, lower, 0.0))
            .chain(nodes.iter().map(|p| p + Vector3::new(0.0, upper, 0.0)))
            .collect()
    }

    /// The cylinders just touching each other and the plates.
    fn apart(&mut self) {
        self.x = self.placed(RADIUS, 3.0 * RADIUS);
        self.closed = 0.0;
        self.offset = 0.0;
        self.force_trace.clear();
        self.height_trace.clear();
        self.leave_release();
    }

    /// The cylinders undeformed and overlapping by `overlap` metres, between
    /// plates that have already closed by that much. What the closing plates
    /// have drawn stays: those shapes do not depend on how they were reached.
    fn overlapping(&mut self, overlap: f64) {
        let foothold = FOOTHOLD.min(0.25 * overlap);
        let shift = 0.5 * overlap - foothold;
        self.x = self.placed(RADIUS + shift, 3.0 * RADIUS - shift);
        self.closed = overlap;
        self.offset = overlap;
        self.leave_release();
        self.releasing = true;
    }

    /// Forgets the run that started overlapping, if there was one.
    fn leave_release(&mut self) {
        self.releasing = false;
        self.release_force_trace.clear();
        self.release_height_trace.clear();
    }

    fn settings(&self, offset: f64) -> ContactSettings {
        ContactSettings::for_pressure(PENALTY_PRESSURE, SPACING).with_offset(offset)
    }

    /// Finds the balanced shape with the plates closed by `closed` metres
    /// and an offset of `offset` metres between the cylinders, starting from
    /// the present shape.
    fn balance(&mut self, closed: f64, offset: f64) -> Result<(), LabError> {
        let (x, state) = self.balanced(closed, offset)?;
        self.state = state;
        self.x = x;
        self.closed = closed;
        self.offset = offset;
        let squeeze = 1e3 * (closed - offset);
        let force = -1e3 * state.on_lower_plate;
        let lost = 1e3 * (2.0 * RADIUS - state.heights[0]);
        if self.releasing {
            record(&mut self.release_force_trace, [squeeze, force]);
            record(&mut self.release_height_trace, [squeeze, lost]);
        }
        if offset == 0.0 {
            record(&mut self.force_trace, [squeeze, force]);
            record(&mut self.height_trace, [squeeze, lost]);
        }
        Ok(())
    }

    /// The balanced shape reached from the present one with the plates
    /// closed by `closed` metres and an offset of `offset` metres between
    /// the cylinders, and what the solver found in it.
    fn balanced(
        &self,
        closed: f64,
        offset: f64,
    ) -> Result<(Vec<Vector3<f64>>, Squeezed), LabError> {
        let count = self.node_count();
        let [lower_surface, upper_surface] = &self.surfaces;
        let plates = self.settings(0.0);
        let below = ObstacleContact {
            surface: lower_surface,
            obstacle: RigidObstacle {
                distance: &self.plate,
                rotation: Matrix3::identity(),
                translation: Vector3::new(0.0, 0.5 * closed, 0.0),
            },
            settings: plates,
        };
        // The same plate turned upside down above the upper cylinder.
        let above = ObstacleContact {
            surface: upper_surface,
            obstacle: RigidObstacle {
                distance: &self.plate,
                rotation: Matrix3::from_diagonal(&Vector3::new(1.0, -1.0, -1.0)),
                translation: Vector3::new(0.0, 4.0 * RADIUS - 0.5 * closed, 0.0),
            },
            settings: plates,
        };
        let between = self.settings(offset);
        let upper_into_lower = BodyContact {
            surface: upper_surface,
            other: BodyObstacle {
                lattice: &self.lattice,
                node_offset: 0,
                distance: &self.distance,
            },
            settings: between,
        };
        let lower_into_upper = BodyContact {
            surface: lower_surface,
            other: BodyObstacle {
                lattice: &self.lattice,
                node_offset: count,
                distance: &self.distance,
            },
            settings: between,
        };
        let loads = vec![Vector3::zeros(); 2 * count];
        let mut x = self.x.clone();
        let report = {
            let mut system = System::new();
            system.add_body(&self.solid, &[], None);
            system.add_body(&self.solid, &[], None);
            system.add_term(&below);
            system.add_term(&above);
            system.add_term(&upper_into_lower);
            system.add_term(&lower_into_upper);
            minimise(
                &system,
                &mut x,
                &self.held,
                &loads,
                &newton_options(1e-7, 60),
            )
            .map_err(model_error)?
        };
        if !report.converged {
            return Err(LabError::Model(format!(
                "the search for the balanced shape stopped after {} steps with {:.2e} N \
                 unbalanced",
                report.iterations, report.residual
            )));
        }
        let (on_lower_plate, on_upper_plate) = (below.load(&x), above.load(&x));
        let down = upper_into_lower.load(&x).map_err(model_error)?;
        let up = lower_into_upper.load(&x).map_err(model_error)?;
        if on_lower_plate.touching == 0 || on_upper_plate.touching == 0 {
            return Err(LabError::Model(
                "a cylinder has come away from its plate, so nothing holds it".into(),
            ));
        }
        // Extent along y, and along x, of the ring of surface points that
        // goes round each cylinder at the middle of its length.
        let extent = |surface: &ContactSurface, axis: usize| -> f64 {
            let values = || {
                surface
                    .points
                    .iter()
                    .zip(self.skin.vertices())
                    .filter(|(_, vertex)| (vertex.z - MEASURED_AT).abs() < 1e-9)
                    .map(|(p, _)| p.position(&x)[axis])
            };
            values().fold(f64::NEG_INFINITY, f64::max) - values().fold(f64::INFINITY, f64::min)
        };
        let state = Squeezed {
            // The force the upper cylinder's points put on the lower one is
            // downwards; the lower one's points push the upper one up.
            across: up.force.y - down.force.y,
            on_lower_plate: on_lower_plate.force.y,
            on_upper_plate: on_upper_plate.force.y,
            heights: [extent(lower_surface, 1), extent(upper_surface, 1)],
            widths: [extent(lower_surface, 0), extent(upper_surface, 0)],
            deepest_between: down.deepest.max(up.deepest),
            deepest_into_plate: on_lower_plate.deepest.max(on_upper_plate.deepest),
            touching: down.touching + up.touching,
        };
        Ok((x, state))
    }

    /// Closes (or opens) the plates to `closed` metres a little at a time,
    /// with no offset between the cylinders.
    fn close_to(&mut self, closed: f64) -> Result<(), LabError> {
        let from = self.closed;
        let stages = ((closed - from).abs() / LARGEST_STAGE).ceil().max(1.0) as u32;
        for stage in 1..=stages {
            let now = from + (closed - from) * f64::from(stage) / f64::from(stages);
            self.balance(now, 0.0)?;
        }
        Ok(())
    }

    fn squeeze_set(&self) -> f64 {
        1e-3 * self.panel.get("squeeze")
    }

    fn starts_overlapping(&self) -> bool {
        self.panel.get("start") >= 0.5
    }

    /// Number of stages in which Play reaches the squeeze set.
    fn stages(&self) -> u32 {
        (self.squeeze_set() / LARGEST_STAGE).ceil().max(1.0) as u32
    }

    /// Stages of loading that are due at the present time.
    fn stages_due(&self) -> u32 {
        ((self.clock / PRESS_SECONDS + 1e-6).floor() as u32).min(self.stages())
    }
}

/// Adds a point to a trace kept in order of its first coordinate, in place
/// of any point already there.
fn record(trace: &mut Vec<[f64; 2]>, point: [f64; 2]) {
    trace.retain(|known| (known[0] - point[0]).abs() > 1e-9);
    let index = trace.partition_point(|known| known[0] < point[0]);
    trace.insert(index, point);
}

impl Lab for CylinderSqueezeLab {
    fn describe(&self) -> Description {
        Description {
            name: "cylinder-squeeze".into(),
            title: "Two soft cylinders squeezed between plates".into(),
            summary: "Two cylinders of relaxed muscle tissue, 20 mm across and 10 mm long, lie \
                      one on the other between two rigid plates. Each cylinder's surface points \
                      are kept out of the plates and out of the other cylinder by a penalty, \
                      and what is inside the other cylinder is judged in that cylinder's \
                      undeformed shape. Play loads them in one of two ways: the plates close in \
                      from just touching, or the cylinders start overlapping between plates \
                      already closed and the overlap is let out a little at a time. Both end in \
                      the same shape, and the plots draw each against the plates' closing less \
                      the overlap still let be. The bricks are 5 mm across, a quarter of a cylinder's \
                      width, so the numbers are rough; nothing rubs, and the tissue has no \
                      weight."
                .into(),
            controls: self.panel.controls(),
            plots: vec![
                plot_spec(
                    "force",
                    "Force against squeeze",
                    "closing of the plates less the overlap still let be (mm)",
                    "force on each plate (mN)",
                ),
                plot_spec(
                    "flattening",
                    "Height lost by each cylinder",
                    "closing of the plates less the overlap still let be (mm)",
                    "height lost (mm)",
                ),
            ],
            sources: vec![
                source(
                    "mcadams2011-skinning",
                    "Contact between deformable bodies by pulling a surface point back to the \
                     undeformed shape of the body it has entered and reading a signed distance \
                     there (section 7, read in full; the rest of the paper read in part).",
                ),
                source(
                    "eby2015",
                    "Shear modulus of relaxed biceps muscle, 5.2 kPa (Table 1), rounded to \
                     5 kPa.",
                ),
                source(
                    "blemker2005",
                    "Bulk modulus of muscle tissue in a published model, 10 MPa (Table 2).",
                ),
            ],
            camera: Camera {
                target: [0.0, 0.018, 0.0],
                extent: [0.094, 0.088],
                azimuth: 22.0,
                elevation: 10.0,
            },
            frame_seconds: PRESS_SECONDS / 6.0,
        }
    }

    fn set(&mut self, control: &str, value: f64) -> Result<(), LabError> {
        self.panel.set(control, value)?;
        self.clock = 0.0;
        if self.offset != 0.0 {
            // A run that was letting an overlap out is abandoned.
            self.apart();
        } else {
            self.leave_release();
        }
        self.close_to(self.squeeze_set())
    }

    fn reset(&mut self) {
        self.clock = 0.0;
        if self.offset != 0.0 {
            self.apart();
        } else {
            self.leave_release();
        }
        // The shape for these settings was found once already when they
        // were made; if it could not be found again the last one stays.
        let _ = self.close_to(self.squeeze_set());
    }

    fn advance(&mut self, seconds: f64) -> Result<(), LabError> {
        let set = self.squeeze_set();
        if self.clock == 0.0 {
            // Play starts from the unloaded cylinders.
            if self.starts_overlapping() {
                self.overlapping(set);
            } else {
                self.apart();
            }
        }
        let before = self.stages_due();
        self.clock += seconds.max(0.0);
        let (due, stages) = (self.stages_due(), self.stages());
        for stage in before + 1..=due {
            let share = f64::from(stage) / f64::from(stages);
            if self.starts_overlapping() {
                self.balance(set, set * (1.0 - share))?;
            } else {
                self.balance(set * share, 0.0)?;
            }
        }
        Ok(())
    }

    fn frame(&self) -> Frame {
        let count = self.node_count();
        let state = &self.state;
        let (lower_plate, upper_plate) = (0.5 * self.closed, 4.0 * RADIUS - 0.5 * self.closed);
        let front = 0.5 * LENGTH;
        let mut scene = vec![
            Item::Box {
                center: [0.0, lower_plate - 0.5 * PLATE_THICKNESS, 0.0],
                half_extents: [PLATE_HALF[0], 0.5 * PLATE_THICKNESS, PLATE_HALF[1]],
                axes: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
                role: Role::Bone,
            },
            Item::Box {
                center: [0.0, upper_plate + 0.5 * PLATE_THICKNESS, 0.0],
                half_extents: [PLATE_HALF[0], 0.5 * PLATE_THICKNESS, PLATE_HALF[1]],
                axes: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
                role: Role::Bone,
            },
        ];
        for (body, role) in [(0, Role::Muscle), (1, Role::Tendon)] {
            let Some(nodes) = self.x.get(body * count..(body + 1) * count) else {
                continue;
            };
            scene.push(Item::Mesh {
                vertices: self
                    .embedded
                    .points
                    .iter()
                    .map(|embedded| point(&self.lattice.position(embedded, nodes)))
                    .collect(),
                triangles: self.skin.triangles().to_vec(),
                role,
            });
            scene.extend(self.hull.lines(nodes, |p| *p, Role::Guide));
        }
        scene.push(ruler_mm(
            -0.02,
            0.02,
            -PLATE_THICKNESS - 0.012,
            PLATE_HALF[1],
            0.005,
            4,
        ));
        scene.extend(upright_ruler_mm(
            -PLATE_HALF[0] - 0.004,
            0.0,
            4.0 * RADIUS,
            front,
            0.005,
            2,
        ));
        let [lower_height, upper_height] = state.heights;
        scene.extend([
            label(
                [0.0, RADIUS, front + 0.0005],
                format!("lower cylinder, {:.2} mm high", 1e3 * lower_height),
            ),
            label(
                [0.0, 3.0 * RADIUS, front + 0.0005],
                format!("upper cylinder, {:.2} mm high", 1e3 * upper_height),
            ),
            label(
                [-0.016, upper_plate + PLATE_THICKNESS + 0.005, 0.0],
                format!("plates closed in by {:.2} mm", 1e3 * self.closed),
            ),
        ]);
        if self.offset > 0.0 {
            scene.push(label(
                [0.0, 2.0 * RADIUS, front + 0.001],
                format!("overlap of {:.2} mm still let be", 1e3 * self.offset),
            ));
        }
        if state.on_lower_plate.abs() > 1e-9 {
            // Outside each plate, pointing the way the cylinders push it.
            let length = 0.003 + 0.05 * state.on_lower_plate.abs().min(0.1);
            scene.extend([
                arrow(
                    [0.019, lower_plate - PLATE_THICKNESS - 0.001, front],
                    [0.019, lower_plate - PLATE_THICKNESS - 0.001 - length, front],
                    Role::Force,
                    format!("plate pushed down {:.2} mN", -1e3 * state.on_lower_plate),
                ),
                arrow(
                    [0.019, upper_plate + PLATE_THICKNESS + 0.001, front],
                    [0.019, upper_plate + PLATE_THICKNESS + 0.001 + length, front],
                    Role::Force,
                    format!("plate pushed up {:.2} mN", 1e3 * state.on_upper_plate),
                ),
            ]);
        }
        let [lower_width, upper_width] = state.widths;
        // What the plots are drawn against: the plates' closing less the
        // overlap that the contact still lets be.
        let squeeze_in_force = 1e3 * (self.closed - self.offset);
        let notice = if self.clock > 0.0 && self.stages_due() >= self.stages() {
            "The loading is complete. Press Reset to return to the squeeze set.".to_string()
        } else {
            String::new()
        };
        Frame {
            time: self.clock,
            readouts: vec![
                readout(
                    "Plates closer than the cylinders' height by",
                    1e3 * self.closed,
                    "mm",
                ),
                readout(
                    "Overlap still allowed between the cylinders",
                    1e3 * self.offset,
                    "mm",
                ),
                readout(
                    "Force of the lower cylinder on the lower plate",
                    -1e3 * state.on_lower_plate,
                    "mN",
                ),
                readout(
                    "Force of the lower cylinder on the upper, across their contact",
                    1e3 * state.across,
                    "mN",
                ),
                readout(
                    "Force of the upper cylinder on the upper plate",
                    1e3 * state.on_upper_plate,
                    "mN",
                ),
                readout(
                    "Height of the lower cylinder at mid-length",
                    1e3 * lower_height,
                    "mm",
                ),
                readout(
                    "Height of the upper cylinder at mid-length",
                    1e3 * upper_height,
                    "mm",
                ),
                readout(
                    "Width of the lower cylinder at mid-length",
                    1e3 * lower_width,
                    "mm",
                ),
                readout(
                    "Width of the upper cylinder at mid-length",
                    1e3 * upper_width,
                    "mm",
                ),
                readout(
                    "Deepest overlap between the cylinders",
                    1e3 * state.deepest_between,
                    "mm",
                ),
                readout(
                    "Deepest overlap with a plate",
                    1e3 * state.deepest_into_plate,
                    "mm",
                ),
                readout(
                    "Surface points of one cylinder inside the other",
                    state.touching as f64,
                    "",
                ),
            ],
            scene,
            plots: vec![
                PlotData {
                    name: "force".into(),
                    series: vec![
                        model_series("the plates closing in", self.force_trace.clone()),
                        model_series(
                            "the overlap being let out",
                            self.release_force_trace.clone(),
                        ),
                    ],
                    cursor: Some([squeeze_in_force, -1e3 * state.on_lower_plate]),
                },
                PlotData {
                    name: "flattening".into(),
                    series: vec![
                        model_series("the plates closing in", self.height_trace.clone()),
                        model_series(
                            "the overlap being let out",
                            self.release_height_trace.clone(),
                        ),
                    ],
                    cursor: Some([squeeze_in_force, 1e3 * (2.0 * RADIUS - lower_height)]),
                },
            ],
            notice,
        }
    }
}
