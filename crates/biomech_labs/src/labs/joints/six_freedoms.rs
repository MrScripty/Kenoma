//! The ulna on the humerus with all six of its freedoms open to the reader:
//! the one a hinge keeps, and the five that cartilage and ligaments resist.

use biomech::joint::{element_forces, SkeletonState};
use biomech_arm::real_elbow::{ElbowOptions, ElbowState, Loads, RealElbow};
use nalgebra::{DVector, Vector3};

use super::elbow::{
    contact_arrow, coordinate, hinge_pose, ligament_items, set_coordinate, settle, Definitions,
    Drawing,
};
use super::kit::{
    arrow, label, line, model_error, plot, readout, series, source, stopped, trimmed,
};
use crate::labs::Panel;
use crate::view::{Camera, Description, Frame, Item, PlotData, Role, SeriesKind};
use crate::{Lab, LabError};

/// Seconds Play takes to swing the chosen freedom out, back through its
/// starting value to the other side, and home again.
const CYCLE: f64 = 8.0;
/// How far from the elbow centre the bones are drawn, in metres.
const REACH: f64 = 0.11;
/// Display length of a contact-force arrow, in metres per square root of a newton.
const FORCE_SCALE: f64 = 6e-3;
/// Samples of the energy curve across the range of a slide, tip or twist.
const SAMPLES: u32 = 80;
/// Spacing of the bends at which the resting pose is found in advance, in degrees.
const GRID: f64 = 5.0;
const FULL_BEND: f64 = 140.0;

/// One of the six freedoms: its control, what a unit of it is, and its range.
#[derive(Clone, Copy)]
struct Freedom {
    control: &'static str,
    name: &'static str,
    unit: &'static str,
    /// Control units (mm or degrees) to model units (m or rad).
    scale: f64,
    range: (f64, f64),
    /// How far Play swings it either way, in control units.
    swing: f64,
}

const DEGREE: f64 = std::f64::consts::PI / 180.0;

const FREEDOMS: [Freedom; 6] = [
    Freedom {
        control: "flexion",
        name: "bend (flexion)",
        unit: "°",
        scale: DEGREE,
        range: (0.0, FULL_BEND),
        swing: 40.0,
    },
    Freedom {
        control: "anterior",
        name: "slide forward",
        unit: "mm",
        scale: 1e-3,
        range: (-1.0, 1.0),
        swing: 1.0,
    },
    Freedom {
        control: "proximal",
        name: "slide towards the shoulder",
        unit: "mm",
        scale: 1e-3,
        range: (-1.0, 1.0),
        swing: 1.0,
    },
    Freedom {
        control: "lateral",
        name: "slide outward",
        unit: "mm",
        scale: 1e-3,
        range: (-1.0, 1.0),
        swing: 1.0,
    },
    Freedom {
        control: "valgus",
        name: "tip outward (valgus)",
        unit: "°",
        scale: DEGREE,
        range: (-4.0, 4.0),
        swing: 4.0,
    },
    Freedom {
        control: "axial",
        name: "twist about the forearm",
        unit: "°",
        scale: DEGREE,
        range: (-4.0, 4.0),
        swing: 4.0,
    },
];

/// What the joint's tissues answer to one pose.
struct Answer {
    state: ElbowState,
    /// Joint force of cartilage and ligaments along every coordinate.
    forces: DVector<f64>,
}

/// Energy stored in cartilage and in ligaments, in joules.
fn energies(state: &ElbowState) -> (f64, f64) {
    let cartilage =
        state.humeroulnar.energy + state.humeroradial.map_or(0.0, |contact| contact.energy);
    let ligaments = state.ligaments.iter().map(|(_, b)| b.energy).sum();
    (cartilage, ligaments)
}

pub(crate) struct SixFreedomsLab {
    panel: Panel,
    elbow: RealElbow,
    drawing: Drawing,
    /// Coordinate index of each freedom, in the order of [`FREEDOMS`].
    indices: [usize; 6],
    /// The pose in which the unloaded joint rests at every [`GRID`] degrees of bend.
    resting: Vec<DVector<f64>>,
    time: f64,
}

impl SixFreedomsLab {
    pub(crate) fn new() -> Result<Self, LabError> {
        let elbow = Definitions::load()?.assemble(&ElbowOptions::default(), false, 0.0)?;
        let drawing = Drawing::load(&elbow.arm, &elbow.definition, REACH)?;
        let c = elbow.coordinates;
        let [anterior, proximal, lateral] = c.slides;
        let slide = (-1.0, 1.0, 0.05);
        let turn = (-4.0, 4.0, 0.25);
        let panel = Panel::new()
            .range(
                "flexion",
                "Bend (flexion): the one freedom of a hinge",
                "°",
                (0.0, FULL_BEND, 1.0),
                90.0,
                true,
            )
            .range(
                "anterior",
                "Slide forward (anterior)",
                "mm",
                slide,
                0.0,
                true,
            )
            .range(
                "proximal",
                "Slide towards the shoulder (proximal)",
                "mm",
                slide,
                0.0,
                true,
            )
            .range("lateral", "Slide outward (lateral)", "mm", slide, 0.0, true)
            .range("valgus", "Tip outward (valgus)", "°", turn, 2.0, true)
            .range(
                "axial",
                "Twist about the forearm's long axis",
                "°",
                turn,
                0.0,
                true,
            )
            .choice(
                "moved",
                "The freedom that Play moves and the plot follows",
                &FREEDOMS.map(|freedom| freedom.name),
                4,
            );
        // The resting pose at each bend, each search started from the last.
        let count = (FULL_BEND / GRID).round() as u32;
        let mut resting = Vec::with_capacity(count as usize + 1);
        let mut q = hinge_pose(&elbow, 0.0);
        for i in 0..=count {
            set_coordinate(&mut q, c.flexion, (GRID * f64::from(i)).to_radians());
            q = settle(&elbow, &q, &Loads::default())?
                .ok_or_else(|| model_error("the unloaded joint has no resting pose"))?;
            resting.push(q.clone());
        }
        Ok(Self {
            panel,
            elbow,
            drawing,
            indices: [c.flexion, anterior, proximal, lateral, c.valgus, c.axial],
            resting,
            time: 0.0,
        })
    }

    fn moved(&self) -> usize {
        (self.panel.get("moved") as usize).min(FREEDOMS.len() - 1)
    }

    /// The value of the moved freedom now, in its control's units: the
    /// slider value, swung either way by Play and kept inside its range.
    fn moved_value(&self) -> f64 {
        let Some(freedom) = FREEDOMS.get(self.moved()) else {
            return 0.0;
        };
        let swing = freedom.swing * (std::f64::consts::TAU * self.time / CYCLE).sin();
        (self.panel.get(freedom.control) + swing).clamp(freedom.range.0, freedom.range.1)
    }

    /// The value of freedom `number` when the moved freedom is at `moved_value`.
    fn value(&self, number: usize, moved_value: f64) -> f64 {
        if number == self.moved() {
            moved_value
        } else {
            FREEDOMS
                .get(number)
                .map_or(0.0, |freedom| self.panel.get(freedom.control))
        }
    }

    /// The pose in which the unloaded joint rests when bent to `degrees`.
    fn rest(&self, degrees: f64) -> Result<DVector<f64>, LabError> {
        let nearest = ((degrees / GRID).round().max(0.0) as usize).min(self.resting.len() - 1);
        let mut q = self
            .resting
            .get(nearest)
            .cloned()
            .ok_or_else(|| model_error("no resting pose"))?;
        if (GRID * nearest as f64 - degrees).abs() < 1e-9 {
            return Ok(q);
        }
        set_coordinate(&mut q, self.elbow.coordinates.flexion, degrees.to_radians());
        settle(&self.elbow, &q, &Loads::default())?
            .ok_or_else(|| model_error("the unloaded joint has no resting pose"))
    }

    /// The resting pose `rest` with the five other freedoms moved away from
    /// it by their values.
    fn displaced(&self, rest: &DVector<f64>, moved_value: f64) -> DVector<f64> {
        let mut q = rest.clone();
        for (number, (freedom, index)) in FREEDOMS.iter().zip(self.indices).enumerate().skip(1) {
            let from_rest = self.value(number, moved_value) * freedom.scale;
            set_coordinate(&mut q, index, coordinate(rest, index) + from_rest);
        }
        q
    }

    fn answer(&self, q: &DVector<f64>) -> Result<Answer, LabError> {
        let skeleton = self.elbow.arm.model.skeleton();
        let kinematics = skeleton.kinematics(q).map_err(model_error)?;
        let state = SkeletonState {
            skeleton,
            q,
            kinematics: &kinematics,
            motion: None,
        };
        let (on_links, _) =
            element_forces(self.elbow.arm.model.elements(), &state).map_err(model_error)?;
        Ok(Answer {
            state: self.elbow.state(q).map_err(model_error)?,
            forces: skeleton
                .generalized_force(q, &on_links)
                .map_err(model_error)?,
        })
    }

    /// Where the wrist is in pose `q`, in the world frame.
    fn wrist(&self, q: &DVector<f64>) -> Result<Vector3<f64>, LabError> {
        let arm = &self.elbow.arm;
        let mark = arm
            .definition
            .landmarks
            .iter()
            .find(|mark| mark.name == "wrist_centre")
            .ok_or_else(|| model_error("the arm has no wrist landmark"))?;
        let body = arm
            .body(&mark.body)
            .ok_or_else(|| model_error("the wrist landmark has no body"))?;
        let kinematics = arm.model.skeleton().kinematics(q).map_err(model_error)?;
        arm.carried(body, &Vector3::from(mark.at), &kinematics)
            .map_err(model_error)
    }

    /// Energy stored against the moved freedom, in millijoules: together,
    /// in cartilage and in ligaments.
    fn curves(&self, rest: &DVector<f64>) -> Result<[Vec<[f64; 2]>; 3], LabError> {
        let mut curves = [Vec::new(), Vec::new(), Vec::new()];
        let mut add = |x: f64, q: &DVector<f64>| -> Result<(), LabError> {
            let (cartilage, ligaments) = energies(&self.elbow.state(q).map_err(model_error)?);
            for (curve, energy) in
                curves
                    .iter_mut()
                    .zip([cartilage + ligaments, cartilage, ligaments])
            {
                curve.push([x, 1e3 * energy]);
            }
            Ok(())
        };
        if self.moved() == 0 {
            // Bending: the joint rests anew at every bend.
            for (i, rest) in self.resting.iter().enumerate() {
                add(GRID * i as f64, &self.displaced(rest, 0.0))?;
            }
        } else if let Some(freedom) = FREEDOMS.get(self.moved()) {
            for i in 0..=SAMPLES {
                let x = freedom.range.0
                    + (freedom.range.1 - freedom.range.0) * f64::from(i) / f64::from(SAMPLES);
                add(x, &self.displaced(rest, x))?;
            }
        }
        Ok(curves)
    }

    fn build(&self) -> Result<Frame, LabError> {
        let number = self.moved();
        let freedom = FREEDOMS
            .get(number)
            .ok_or_else(|| model_error("no such freedom"))?;
        let value = self.moved_value();
        let rest = self.rest(self.value(0, value))?;
        let q = self.displaced(&rest, value);
        let found = self.answer(&q)?;
        let (ulnar, radial) = (found.state.humeroulnar, found.state.humeroradial);
        let (cartilage, ligaments) = energies(&found.state);
        let taut = found
            .state
            .ligaments
            .iter()
            .filter(|(_, bundle)| bundle.tension > 0.0)
            .count();
        let wrist_moved = (self.wrist(&q)? - self.wrist(&rest)?).norm();
        let index = self.indices.get(number).copied().unwrap_or(0);
        // Force for a slide, in newtons; moment for a turn, in newton-metres.
        let returning = coordinate(&found.forces, index);
        let returning_unit = if freedom.unit == "mm" { "N" } else { "N·m" };
        let [total, in_cartilage, in_ligaments] = self.curves(&rest)?;

        let notice = if self.time >= CYCLE {
            "The freedom has been swung both ways and brought back. Press Reset to repeat."
                .to_string()
        } else {
            String::new()
        };
        Ok(Frame {
            time: self.time,
            readouts: vec![
                readout(
                    &format!("Moved freedom: {}", freedom.name),
                    value,
                    freedom.unit,
                ),
                readout(
                    "Wrist: distance from its resting place",
                    1e3 * wrist_moved,
                    "mm",
                ),
                readout(
                    "Cartilage overlap between humerus and ulna",
                    1e3 * ulnar.peak_depth,
                    "mm",
                ),
                readout(
                    "Cartilage overlap between humerus and radius",
                    1e3 * radial.map_or(0.0, |contact| contact.peak_depth),
                    "mm",
                ),
                readout(
                    "Push of the forearm on the humerus through cartilage",
                    found.state.joint_force().norm(),
                    "N",
                ),
                readout("Ligament bundles under tension", taut as f64, "of 5"),
                readout("Energy stored in cartilage", 1e3 * cartilage, "mJ"),
                readout("Energy stored in ligaments", 1e3 * ligaments, "mJ"),
                readout(
                    "Push of cartilage and ligaments along the moved freedom",
                    returning,
                    returning_unit,
                ),
            ],
            scene: self.scene(&q, &found.state)?,
            plots: vec![PlotData {
                name: "energy".into(),
                series: vec![
                    series("cartilage and ligaments together", total, SeriesKind::Model),
                    series("cartilage", in_cartilage, SeriesKind::Model),
                    series("ligaments", in_ligaments, SeriesKind::Model),
                ],
                cursor: Some([value, 1e3 * (cartilage + ligaments)]),
            }],
            notice,
        })
    }

    fn scene(&self, q: &DVector<f64>, state: &ElbowState) -> Result<Vec<Item>, LabError> {
        let skeleton = self.elbow.arm.model.skeleton();
        let kinematics = skeleton.kinematics(q).map_err(model_error)?;
        let mut scene = self.drawing.bones(&kinematics)?;
        scene.extend(self.drawing.cartilage(&kinematics)?);
        scene.extend(ligament_items(state, f64::INFINITY, false));

        let centre = self.drawing.centre;
        let axis_of = |joint: usize| {
            self.elbow
                .definition
                .joints
                .get(joint)
                .map_or_else(Vector3::zeros, |joint| Vector3::from(joint.axis))
        };
        // The hinge axis, fixed in the humerus.
        let hinge = axis_of(3);
        scene.push(line(
            &[centre - hinge * 0.085, centre + hinge * 0.085],
            Role::Accent,
        ));
        scene.push(label(&(centre + hinge * 0.09), "hinge axis"));
        // The three slides, drawn from a point beside the joint.
        let corner = centre + hinge * 0.03 + Vector3::new(0.045, 0.05, 0.0);
        for (joint, name) in [(0, "forward"), (1, "to shoulder"), (2, "outward")] {
            scene.push(arrow(
                &corner,
                &(corner + axis_of(joint) * 0.03),
                Role::Guide,
                name,
            ));
        }
        scene.push(label(
            &(corner - Vector3::new(0.0, 0.012, 0.0)),
            "the three slides",
        ));
        // The forearm's direction with the elbow straight, and the bend from it.
        let flexion = coordinate(q, self.elbow.coordinates.flexion);
        let straight = self.wrist(&hinge_pose(&self.elbow, 0.0))? - centre;
        let start = (straight - hinge * straight.dot(&hinge)).normalize();
        scene.push(line(&[centre, centre + start * 0.1], Role::Guide));
        if flexion.abs() > 1e-6 {
            scene.push(Item::Arc {
                center: [centre.x, centre.y, centre.z],
                start: [start.x, start.y, start.z],
                axis: [hinge.x, hinge.y, hinge.z],
                angle: flexion,
                radius: 0.075,
                label: format!("bend {}°", trimmed(flexion.to_degrees(), 1)),
            });
        }
        for (contact, name) in [
            (Some(&state.humeroulnar), "ulna pushes"),
            (state.humeroradial.as_ref(), "radius pushes"),
        ] {
            if let Some(item) =
                contact.and_then(|contact| contact_arrow(contact, &centre, FORCE_SCALE, name))
            {
                scene.push(item);
            }
        }
        Ok(scene)
    }
}

impl Lab for SixFreedomsLab {
    fn describe(&self) -> Description {
        let centre = self.drawing.centre;
        Description {
            name: "six-freedoms".into(),
            title: "Six freedoms of the ulna on the humerus".into(),
            summary: "The right elbow: the lower end of the humerus, fixed, with the ulna and \
                      radius below it. For each bend the forearm starts in the pose where the \
                      unloaded joint rests; the other five sliders slide and turn it away from \
                      there. Bending is the one freedom a hinge keeps. Cartilage (blue) and \
                      ligament bundles (green when taut, grey when slack) resist the other \
                      five, and the plot shows the energy that moving one of them stores. \
                      Muscles, the joint capsule and gravity are left out."
                .into(),
            controls: self.panel.controls(),
            plots: vec![plot(
                "energy",
                "Energy stored against the moved freedom",
                "moved freedom (° for a bend, tip or twist; mm for a slide)",
                "energy stored (mJ)",
            )],
            sources: vec![
                source(
                    "bodyparts3d-2009",
                    "The surfaces of the humerus, ulna and radius, and the lower end of the \
                     humerus to which the joint surfaces are fitted.",
                ),
                source(
                    "rahman2018mcl",
                    "The pressure law of the cartilage layer and its stiffness (Young's \
                     modulus 0.7 MPa, Poisson's ratio 0.495), and the ligament law's toe \
                     strain of 0.03.",
                ),
                source(
                    "miyamura2019",
                    "Cartilage thickness on the trochlea, the notch of the ulna, the \
                     capitellum and the head of the radius.",
                ),
                source(
                    "camp2018",
                    "Where the bundles of the medial collateral ligament attach and how long \
                     they are at four angles of bending.",
                ),
                source(
                    "miguel2017",
                    "Stiffness of the ligament bundles, as used in a published elbow model.",
                ),
            ],
            camera: Camera {
                target: [centre.x + 0.02, centre.y - 0.01, centre.z],
                extent: [0.24, 0.2],
                azimuth: 35.0,
                elevation: 8.0,
            },
            frame_seconds: 1.0 / 60.0,
        }
    }

    fn set(&mut self, control: &str, value: f64) -> Result<(), LabError> {
        if self.panel.set(control, value)? {
            self.reset();
        }
        Ok(())
    }

    fn reset(&mut self) {
        self.time = 0.0;
    }

    fn advance(&mut self, seconds: f64) -> Result<(), LabError> {
        self.time = (self.time + seconds.max(0.0)).min(CYCLE);
        Ok(())
    }

    fn frame(&self) -> Frame {
        self.build()
            .unwrap_or_else(|error| stopped(self.time, &error))
    }
}
