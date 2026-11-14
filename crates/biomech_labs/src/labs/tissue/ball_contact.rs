//! A rigid ball pressed into a soft block: the penalty that keeps the
//! block's surface out of the ball, and the force it takes beside Hertz's
//! law.
//!
//! The block and the ball are both symmetric about two upright planes
//! through the ball's lowest point, so one quarter of the block is solved,
//! with rollers on the two planes, and every force is multiplied by four.

use std::f64::consts::PI;

use biomech::geometry::mesh::TriangleMesh;
use biomech::geometry::sdf::{SdfSettings, SignedDistanceGrid};
use biomech::tissue::contact::{
    ContactSettings, ContactSurface, ObstacleContact, ObstacleLoad, RigidObstacle,
};
use biomech::tissue::lattice::{CellTissue, EmbeddedSurface, Lattice, LatticeSettings};
use biomech::tissue::newton::minimise;
use biomech::tissue::solid::{Material, Solid};
use biomech::tissue::sparse::Held;
use biomech::tissue::system::System;
use nalgebra::{Matrix3, Vector3};

use super::block::model_error;
use super::lattice_view::{carried_surface, Hull};
use super::surfaces::{ball_cap, box_surface, geometry_error};
use super::{
    arrow, dashed_series, label, model_series, newton_options, plot_spec, readout, ruler_mm,
    sample, source, upright_ruler_mm, MUSCLE_BULK_MODULUS, MUSCLE_SHEAR_MODULUS,
};
use crate::labs::Panel;
use crate::view::{
    Camera, Description, Frame, Item, MeshAsset, PlotData, Role, Series, SeriesKind,
};
use crate::{Lab, LabError};

/// Half the width of the block and its depth, in metres. The quarter that
/// is solved is this wide each way.
const HALF_WIDTH: f64 = 0.024;
const DEPTH: f64 = 0.024;
/// Edge of the lattice's bricks, in metres.
const SPACING: f64 = 0.004;
/// Surface points along each brick edge.
const POINTS_PER_BRICK: usize = 2;
/// Radius of the ball, in metres.
const BALL_RADIUS: f64 = 0.04;
/// Half-angle of the part of the ball that the distance grid covers, in
/// radians: a cap 17 mm in radius, twice the widest contact the lab makes.
const CAP_ANGLE: f64 = 0.45;
/// Half-angle of the part of the ball that is drawn, in radians.
const DRAWN_CAP_ANGLE: f64 = 0.75;
/// Spacing of the ball's distance grid and the margin round the cap, in metres.
const GRID_SPACING: f64 = 0.001;
const GRID_PADDING: f64 = 0.003;
/// The ball is let in by no more than this at a time, in metres, so that
/// each search starts near its answer.
const LARGEST_STAGE: f64 = 1.0e-3;
/// Range and step of the indentation control, in millimetres, and its default.
const INDENTATION: (f64, f64, f64) = (0.2, 2.0, 0.1);
const DEFAULT_INDENTATION: f64 = 1.0;
/// Range and step of the penalty control, in kilopascals of pressure for
/// each millimetre of overlap, and its default.
const PENALTY: (f64, f64, f64) = (5.0, 200.0, 5.0);
const DEFAULT_PENALTY: f64 = 40.0;
/// Real seconds between the steps in which Play presses the ball in.
const PRESS_SECONDS: f64 = 0.2;
/// The force of the block on the ball, divided by Hertz's force, as the
/// simulator gave it for an indentation of a hundredth of the ball's radius
/// on blocks too large to solve here: half-width of the block (the width of
/// the quarter that is solved) in contact radii, then the ratio. The blocks
/// were as deep as their half-width and their bricks half a contact radius
/// across. Recorded from
/// `measure_the_approach_to_hertz_force_as_the_block_grows_and_the_lattice_is_refined`
/// in `crates/biomech/tests/tissue_contact.rs`, whose tissue has a bulk
/// modulus a thousand times its shear modulus. The ratio does not depend on
/// how stiff the tissue is, and depends on that thousand only through
/// Poisson's ratio, which is 0.4995 there and 0.49975 here.
const RECORDED_AGAINST_HERTZ: [[f64; 2]; 3] = [[6.0, 1.092], [8.0, 1.068], [12.0, 1.044]];
/// The same for the smallest of those blocks with bricks a quarter of a
/// contact radius across.
const RECORDED_WITH_FINER_BRICKS: [[f64; 2]; 1] = [[6.0, 1.069]];

/// Young's modulus and the modulus that Hertz's law uses for a rigid ball
/// on this tissue, `E ÷ (1 − ν²)`, in pascals.
fn contact_modulus() -> f64 {
    let (shear, bulk) = (MUSCLE_SHEAR_MODULUS, MUSCLE_BULK_MODULUS);
    let young = 9.0 * bulk * shear / (3.0 * bulk + shear);
    let poisson = (3.0 * bulk - 2.0 * shear) / (2.0 * (3.0 * bulk + shear));
    young / (1.0 - poisson * poisson)
}

/// Hertz's force for the rigid ball pressed `indentation` metres into a
/// half-space of the block's tissue, in newtons (source
/// `bower-solids-contact`).
fn hertz_force(indentation: f64) -> f64 {
    4.0 / 3.0 * contact_modulus() * BALL_RADIUS.sqrt() * indentation.max(0.0).powf(1.5)
}

/// Radius of Hertz's circle of contact, in metres.
fn contact_radius(indentation: f64) -> f64 {
    (BALL_RADIUS * indentation.max(0.0)).sqrt()
}

/// Hertz's pressure at the centre of the contact, in pascals.
fn peak_pressure(indentation: f64) -> f64 {
    let radius = contact_radius(indentation);
    if radius > 0.0 {
        3.0 * hertz_force(indentation) / (2.0 * PI * radius * radius)
    } else {
        0.0
    }
}

pub(crate) struct BallContactLab {
    panel: Panel,
    /// Real time handed to the lab since the last restart, in seconds.
    clock: f64,
    lattice: Lattice,
    solid: Solid,
    /// The block's smooth surface, and its points tied to the lattice.
    skin: TriangleMesh,
    embedded: EmbeddedSurface,
    surface: ContactSurface,
    hull: Hull,
    held: Vec<Held>,
    /// Signed distance to the ball, in the ball's own frame: its lowest
    /// point at the origin.
    distance: SignedDistanceGrid,
    /// Half of the ball's lower part, for drawing.
    ball: MeshAsset,
    x: Vec<Vector3<f64>>,
    /// Indentation of the shape in `x`, in metres, and what the block does
    /// to the ball in it.
    shown: f64,
    load: ObstacleLoad,
    /// Indentation (mm) and force on the whole ball (mN) of every shape found
    /// since the last restart, in order of indentation.
    trace: Vec<[f64; 2]>,
}

/// Half of a ball's lower cap, cut by the upright plane z = 0 and lying
/// behind it, with its lowest point at the origin: the curved surface, the
/// flat cut face and the flat top.
fn half_cap(radius: f64, half_angle: f64, bands: u32, segments: u32) -> MeshAsset {
    let mut vertices = vec![[0.0, 0.0, 0.0]];
    for band in 1..=bands {
        let polar = half_angle * f64::from(band) / f64::from(bands);
        for segment in 0..=segments {
            let round = PI * f64::from(segment) / f64::from(segments);
            vertices.push([
                radius * polar.sin() * round.cos(),
                radius * (1.0 - polar.cos()),
                -radius * polar.sin() * round.sin(),
            ]);
        }
    }
    let at = |band: u32, segment: u32| 1 + (band - 1) * (segments + 1) + segment;
    let mut triangles = Vec::new();
    for segment in 0..segments {
        triangles.push([0, at(1, segment), at(1, segment + 1)]);
    }
    for band in 1..bands {
        for segment in 0..segments {
            triangles.push([
                at(band, segment),
                at(band + 1, segment),
                at(band + 1, segment + 1),
            ]);
            triangles.push([
                at(band, segment),
                at(band + 1, segment + 1),
                at(band, segment + 1),
            ]);
        }
    }
    // The middle of the flat top, shared by the top and by the cut face.
    let top = vertices.len() as u32;
    vertices.push([0.0, radius * (1.0 - half_angle.cos()), 0.0]);
    for segment in 0..segments {
        triangles.push([top, at(bands, segment + 1), at(bands, segment)]);
    }
    // The cut face: fans from the top's middle down each side of the
    // profile to the lowest point.
    for side in [0, segments] {
        triangles.push([top, 0, at(1, side)]);
        for band in 1..bands {
            triangles.push([top, at(band, side), at(band + 1, side)]);
        }
    }
    MeshAsset {
        name: "ball".into(),
        vertices,
        triangles,
    }
}

impl BallContactLab {
    pub(crate) fn new() -> Result<Self, LabError> {
        let panel = Panel::new()
            .range(
                "indentation",
                "Ball pressed in by",
                "mm",
                INDENTATION,
                DEFAULT_INDENTATION,
                false,
            )
            .range(
                "penalty",
                "Penalty stiffness",
                "kPa per mm",
                PENALTY,
                DEFAULT_PENALTY,
                false,
            );
        // The quarter of the block behind the plane z = 0 and to the right
        // of the plane x = 0, its top face at y = 0.
        let bricks = |length: f64| (length / SPACING).round() as usize * POINTS_PER_BRICK;
        let skin = box_surface(
            Vector3::new(0.0, -DEPTH, -HALF_WIDTH),
            Vector3::new(HALF_WIDTH, DEPTH, HALF_WIDTH),
            [bricks(HALF_WIDTH), bricks(DEPTH), bricks(HALF_WIDTH)],
        )?;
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
                    fibre: Vector3::x(),
                    activation_group: 0,
                },
            )
            .map_err(geometry_error)?;
        let embedded = lattice.embed_surface(&skin).map_err(geometry_error)?;
        let surface = ContactSurface::new(&lattice, &embedded, 0);
        // Rollers on the two planes of symmetry and under the block.
        let on = |value: f64, plane: f64| (value - plane).abs() < 1e-9;
        let held = lattice
            .nodes()
            .iter()
            .map(|p| [on(p.x, 0.0), on(p.y, -DEPTH), on(p.z, 0.0)])
            .collect();
        let cap = ball_cap(BALL_RADIUS, CAP_ANGLE, 16, 48)?;
        let distance = SignedDistanceGrid::build(
            &cap,
            &SdfSettings {
                spacing: GRID_SPACING,
                padding: GRID_PADDING,
                narrow_band: None,
            },
        )
        .map_err(geometry_error)?;
        let x = lattice.nodes().to_vec();
        let mut lab = Self {
            panel,
            clock: 0.0,
            hull: Hull::new(&lattice, |_, _| true),
            lattice,
            solid,
            skin,
            embedded,
            surface,
            held,
            distance,
            ball: half_cap(BALL_RADIUS, DRAWN_CAP_ANGLE, 14, 28),
            x,
            shown: 0.0,
            load: untouched(),
            trace: Vec::new(),
        };
        lab.press_to(1e-3 * DEFAULT_INDENTATION)?;
        Ok(lab)
    }

    /// Penalty stiffness, in pascals of pressure for each metre of overlap.
    fn penalty(&self) -> f64 {
        1e6 * self.panel.get("penalty")
    }

    /// The contact between the block's surface and the ball when the ball's
    /// lowest point is `indentation` metres below the block's top face.
    fn contact(&self, indentation: f64) -> ObstacleContact<'_> {
        ObstacleContact {
            surface: &self.surface,
            obstacle: RigidObstacle {
                distance: &self.distance,
                rotation: Matrix3::identity(),
                translation: Vector3::new(0.0, -indentation, 0.0),
            },
            settings: ContactSettings {
                stiffness: self.penalty(),
                offset: 0.0,
            },
        }
    }

    /// Finds the balanced shape with the ball pressed in by `indentation`
    /// metres, starting from the present shape.
    fn balance(&mut self, indentation: f64) -> Result<(), LabError> {
        let loads = vec![Vector3::zeros(); self.x.len()];
        // A ten-thousandth of the force Hertz's law gives, which the
        // browser's solver reaches reliably.
        let tolerance = (1e-4 * hertz_force(indentation)).max(1e-9);
        let mut x = self.x.clone();
        let (report, load) = {
            let contact = self.contact(indentation);
            let mut system = System::new();
            system.add_body(&self.solid, &[], None);
            system.add_term(&contact);
            let report = minimise(
                &system,
                &mut x,
                &self.held,
                &loads,
                &newton_options(tolerance, 60),
            )
            .map_err(model_error)?;
            (report, contact.load(&x))
        };
        if !report.converged {
            return Err(LabError::Model(format!(
                "the search for the balanced shape stopped after {} steps with {:.2e} N \
                 unbalanced",
                report.iterations, report.residual
            )));
        }
        self.x = x;
        self.shown = indentation;
        self.load = load;
        // Kept in order of indentation, one point for each indentation.
        let point = [1e3 * indentation, 1e3 * self.force()];
        self.trace
            .retain(|known| (known[0] - point[0]).abs() > 1e-9);
        let index = self.trace.partition_point(|known| known[0] < point[0]);
        self.trace.insert(index, point);
        Ok(())
    }

    /// Moves the ball from where it is to `indentation` metres, a little at
    /// a time.
    fn press_to(&mut self, indentation: f64) -> Result<(), LabError> {
        let from = self.shown;
        let stages = ((indentation - from).abs() / LARGEST_STAGE).ceil().max(1.0) as u32;
        for stage in 1..=stages {
            self.balance(from + (indentation - from) * f64::from(stage) / f64::from(stages))?;
        }
        Ok(())
    }

    /// The undeformed block with the ball just touching it.
    fn lift_off(&mut self) {
        self.x = self.lattice.nodes().to_vec();
        self.shown = 0.0;
        self.load = untouched();
        self.trace.clear();
    }

    /// Force of the block on the whole ball, in newtons: four times the
    /// quarter's.
    fn force(&self) -> f64 {
        4.0 * self.load.force.y
    }

    /// The indentation the ball has at the present time, in metres: the
    /// value set while the lab is at rest, and a climb to it in steps of a
    /// tenth of a millimetre while it runs.
    fn indentation_now(&self) -> f64 {
        let set = 1e-3 * self.panel.get("indentation");
        if self.clock == 0.0 {
            set
        } else {
            let steps = (self.clock / PRESS_SECONDS + 1e-6).floor();
            (1e-4 * steps).min(set)
        }
    }
}

fn untouched() -> ObstacleLoad {
    ObstacleLoad {
        force: Vector3::zeros(),
        moment: Vector3::zeros(),
        about: Vector3::zeros(),
        deepest: 0.0,
        touching: 0,
    }
}

impl Lab for BallContactLab {
    fn describe(&self) -> Description {
        Description {
            name: "ball-contact".into(),
            title: "A rigid ball pressed into a soft block".into(),
            summary: "A block of relaxed muscle tissue 48 mm square and 24 mm deep rests on a \
                      smooth table, and a rigid ball of radius 40 mm is pressed into the middle \
                      of its top face. The block is drawn cut in half, so that the dent shows. \
                      Every point of the block's surface that gets inside the ball is pushed \
                      back out along the shortest way, with a pressure equal to the penalty \
                      stiffness times its depth. The dashed curve is Hertz's law for a ball on \
                      a body that is flat, very large and only slightly dented; this block is \
                      none of the three, and its bricks are 4 mm across, so the two differ. \
                      Nothing rubs: the contact has no friction."
                .into(),
            controls: self.panel.controls(),
            plots: vec![
                plot_spec(
                    "force",
                    "Force against indentation",
                    "ball pressed in by (mm)",
                    "force on the ball (mN)",
                ),
                plot_spec(
                    "hertz",
                    "How near Hertz's law, against the size of the block",
                    "half-width of the block ÷ radius of the contact",
                    "force ÷ Hertz's force",
                ),
            ],
            sources: vec![
                source(
                    "bower-solids-contact",
                    "Hertz's law for a ball pressed into an elastic body: force, radius of the \
                     contact and peak pressure (section 5.4.10, a textbook statement).",
                ),
                source(
                    "mcadams2011-skinning",
                    "Contact by a penalty on surface points carried by the lattice, tested \
                     against a signed distance and shared out to the corners of their bricks \
                     (section 7, read in full; the rest of the paper read in part).",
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
                target: [0.0, -0.009, 0.0],
                extent: [0.092, 0.064],
                azimuth: 0.0,
                elevation: 14.0,
            },
            frame_seconds: PRESS_SECONDS / 6.0,
        }
    }

    fn assets(&self) -> Vec<MeshAsset> {
        vec![self.ball.clone()]
    }

    fn set(&mut self, control: &str, value: f64) -> Result<(), LabError> {
        self.panel.set(control, value)?;
        self.clock = 0.0;
        // The balance for a new penalty is found from the present shape;
        // a new indentation is reached from it a little at a time.
        let target = self.indentation_now();
        if control == "penalty" {
            self.trace.clear();
        }
        self.press_to(target)
    }

    fn reset(&mut self) {
        self.clock = 0.0;
        let target = self.indentation_now();
        // The shape for these settings was found once already when they
        // were made; if it could not be found again the last one stays.
        let _ = self.press_to(target);
    }

    fn advance(&mut self, seconds: f64) -> Result<(), LabError> {
        if self.clock == 0.0 {
            // Play starts with the ball just touching the block.
            self.lift_off();
        }
        self.clock += seconds.max(0.0);
        let target = self.indentation_now();
        if (target - self.shown).abs() > 1e-9 {
            self.press_to(target)?;
        }
        Ok(())
    }

    fn frame(&self) -> Frame {
        let indentation = self.shown;
        let force = self.force();
        let hertz = hertz_force(indentation);
        let radius = contact_radius(indentation);
        let peak = peak_pressure(indentation);
        let allowed = if self.penalty() > 0.0 {
            peak / self.penalty()
        } else {
            0.0
        };
        let mirrored = |p: &Vector3<f64>| Vector3::new(-p.x, p.y, p.z);
        let same = |p: &Vector3<f64>| *p;

        let mut scene = vec![
            carried_surface(
                &self.lattice,
                &self.embedded,
                &self.skin,
                &self.x,
                same,
                Role::Muscle,
            ),
            carried_surface(
                &self.lattice,
                &self.embedded,
                &self.skin,
                &self.x,
                mirrored,
                Role::Muscle,
            ),
            Item::Asset {
                name: self.ball.name.clone(),
                origin: [0.0, -indentation, 0.0],
                axes: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
                scale: 1.0,
                role: Role::Bone,
            },
            Item::Box {
                center: [0.0, -DEPTH - 0.001, -0.5 * HALF_WIDTH],
                half_extents: [HALF_WIDTH + 0.004, 0.001, 0.5 * HALF_WIDTH + 0.002],
                axes: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
                role: Role::Bone,
            },
        ];
        scene.extend(self.hull.lines(&self.x, same, Role::Guide));
        scene.extend(self.hull.lines(&self.x, mirrored, Role::Guide));
        scene.push(ruler_mm(
            -HALF_WIDTH,
            HALF_WIDTH,
            -DEPTH - 0.006,
            0.0,
            0.004,
            3,
        ));
        scene.extend(upright_ruler_mm(
            -HALF_WIDTH - 0.006,
            -DEPTH,
            0.0,
            0.0,
            0.004,
            3,
        ));
        // Height of the drawn part of the ball above the block's top face.
        let ball_top = BALL_RADIUS * (1.0 - DRAWN_CAP_ANGLE.cos()) - indentation;
        scene.extend([
            label(
                [-0.016, ball_top + 0.004, 0.0],
                format!("rigid ball, radius {:.0} mm", 1e3 * BALL_RADIUS),
            ),
            label(
                [0.0, 0.5 * ball_top, 0.0005],
                format!("pressed in {:.2} mm", 1e3 * indentation),
            ),
            label(
                [0.0, -0.5 * DEPTH, 0.0],
                "soft block, cut through its middle",
            ),
            label(
                [0.0, -0.2 * DEPTH, 0.0],
                format!(
                    "deepest overlap {:.3} mm, at {} points",
                    1e3 * self.load.deepest,
                    4 * self.load.touching
                ),
            ),
            label([HALF_WIDTH + 0.007, -DEPTH + 0.002, 0.0], "smooth table"),
        ]);
        if force.abs() > 1e-9 {
            scene.push(arrow(
                [0.018, ball_top + 0.001, 0.0],
                [0.018, ball_top + 0.004 + 0.008 * force.min(1.0), 0.0],
                Role::Force,
                format!("block pushes up {:.1} mN", 1e3 * force),
            ));
        }

        let against_hertz = if hertz > 0.0 { force / hertz } else { 0.0 };
        let relative_size = if radius > 0.0 {
            HALF_WIDTH / radius
        } else {
            0.0
        };
        Frame {
            time: self.clock,
            readouts: vec![
                readout("Ball pressed in by", 1e3 * indentation, "mm"),
                readout("Force of the block on the ball", 1e3 * force, "mN"),
                readout("Hertz's force for this indentation", 1e3 * hertz, "mN"),
                readout("Force ÷ Hertz's force", against_hertz, ""),
                readout("Radius of the contact by Hertz's law", 1e3 * radius, "mm"),
                readout("Peak pressure by Hertz's law", 1e-3 * peak, "kPa"),
                readout("Penalty stiffness", 1e-6 * self.penalty(), "kPa per mm"),
                readout(
                    "Overlap the penalty allows at that peak pressure",
                    1e3 * allowed,
                    "mm",
                ),
                readout("Deepest overlap found", 1e3 * self.load.deepest, "mm"),
                readout(
                    "Surface points inside the ball",
                    (4 * self.load.touching) as f64,
                    "",
                ),
            ],
            scene,
            plots: vec![
                PlotData {
                    name: "force".into(),
                    series: vec![
                        model_series("this block", self.trace.clone()),
                        dashed_series(
                            "Hertz's law",
                            sample(0.0, INDENTATION.1, 60, |depth| {
                                1e3 * hertz_force(1e-3 * depth)
                            }),
                        ),
                    ],
                    cursor: Some([1e3 * indentation, 1e3 * force]),
                },
                PlotData {
                    name: "hertz".into(),
                    series: vec![
                        Series {
                            label: "the simulator on larger blocks with bricks half a contact \
                                    radius across, recorded; Hertz's law from"
                                .into(),
                            points: RECORDED_AGAINST_HERTZ.to_vec(),
                            kind: SeriesKind::Measured,
                            source: Some("bower-solids-contact".into()),
                        },
                        Series {
                            label: "the same with bricks a quarter of a contact radius across, \
                                    recorded; Hertz's law from"
                                .into(),
                            points: RECORDED_WITH_FINER_BRICKS.to_vec(),
                            kind: SeriesKind::Measured,
                            source: Some("bower-solids-contact".into()),
                        },
                        dashed_series("Hertz's law itself", vec![[0.0, 1.0], [12.0, 1.0]]),
                    ],
                    cursor: (radius > 0.0).then_some([relative_size, against_hertz]),
                },
            ],
            notice: String::new(),
        }
    }
}
