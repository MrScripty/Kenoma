//! An arm scaled to a person's stature and body mass from published
//! proportions, drawn to size beside the measured group's average arm.

use biomech::anthropometry::{Arm, ArmProportions, DE_LEVA_1996_FEMALE, DE_LEVA_1996_MALE};
use biomech::inertia::{combine, MassProperties};
use biomech::integrate::rk4_step;
use biomech::multibody::{Joint, LinkSpec, Multibody};
use biomech::spatial::rotation_about;
use nalgebra::{DVector, Matrix3, Vector3};

use super::arm::{ArmPose, ArmShape, BODY_MASS, GRAVITY, STATURE};
use super::bones::Bones;
use super::draw::{label, model_error, plot_spec, readout, ruler, series, sphere};
use crate::labs::{Panel, Trace};
use crate::view::{Camera, Description, Frame, PlotData, Role, SeriesKind, Source};
use crate::{Lab, LabError};

const STEP: f64 = 1e-3;
const LAST_TIME: f64 = 8.0;
/// Half-width of the swing the arms are started with, in radians.
const SWING: f64 = 10.0 * std::f64::consts::PI / 180.0;
/// Where the group's average arm hangs, to the left of the scaled arm.
const AVERAGE_OFFSET: f64 = -0.52;

/// One straight, rigid arm hanging from a hinge at the shoulder.
struct Pendulum {
    shape: ArmShape,
    model: Multibody,
    whole: MassProperties,
    /// Angle (rad) and rate (rad/s).
    state: [f64; 2],
}

impl Pendulum {
    fn new(arm: Arm, bones: &Bones) -> Result<Self, LabError> {
        let mut forearm = arm.forearm.mass_properties();
        forearm.com.y -= arm.upper_arm.length;
        let mut hand = arm.hand.mass_properties();
        hand.com.y -= arm.upper_arm.length + arm.forearm.length;
        let whole = combine(&[arm.upper_arm.mass_properties(), forearm, hand]);
        let link = LinkSpec {
            name: "whole arm".into(),
            parent: None,
            joint: Joint::Revolute { axis: Vector3::z() },
            rotation_in_parent: Matrix3::identity(),
            origin_in_parent: Vector3::zeros(),
            mass: whole.mass,
            com: whole.com,
            inertia_about_com: whole.inertia_about_com,
        };
        let model =
            Multibody::new(&[link], Vector3::new(0.0, -GRAVITY, 0.0)).map_err(model_error)?;
        let mut pendulum = Self {
            shape: ArmShape::new(arm, bones),
            model,
            whole,
            state: [0.0; 2],
        };
        pendulum.restart();
        Ok(pendulum)
    }

    fn distance(&self) -> f64 {
        -self.whole.com.y
    }

    /// Rotational inertia of the straight arm about the shoulder's side-to-side axis.
    fn inertia_about_shoulder(&self) -> f64 {
        self.whole.inertia_about_com[(2, 2)] + self.whole.mass * self.distance().powi(2)
    }

    /// Period of small swings of a rigid body about a fixed axis.
    fn period(&self) -> f64 {
        2.0 * std::f64::consts::PI
            * (self.inertia_about_shoulder() / (self.whole.mass * GRAVITY * self.distance())).sqrt()
    }

    /// Hanging straight down, moving just fast enough to swing out to `SWING`.
    fn restart(&mut self) {
        let height = self.distance() * (1.0 - SWING.cos());
        let rate =
            (2.0 * self.whole.mass * GRAVITY * height / self.inertia_about_shoulder()).sqrt();
        self.state = [0.0, rate];
    }

    fn step(&mut self) -> Result<(), LabError> {
        let mut derivative = |_: f64, y: &DVector<f64>| -> Result<DVector<f64>, LabError> {
            let qdd = self
                .model
                .forward_dynamics(
                    &DVector::from_element(1, y[0]),
                    &DVector::from_element(1, y[1]),
                    &DVector::zeros(1),
                    &[],
                )
                .map_err(model_error)?;
            Ok(DVector::from_vec(vec![y[1], qdd[0]]))
        };
        let next = rk4_step(
            &mut derivative,
            0.0,
            &DVector::from_column_slice(&self.state),
            STEP,
        )?;
        self.state = [next[0], next[1]];
        Ok(())
    }

    fn pose(&self, shoulder: &Vector3<f64>) -> ArmPose {
        ArmPose::rigid(
            &self.shape,
            &rotation_about(&Vector3::z(), self.state[0]),
            shoulder,
        )
    }
}

pub(crate) struct ScalingLab {
    panel: Panel,
    bones: Bones,
    person: Pendulum,
    average: Pendulum,
    time: f64,
    pending: f64,
    person_angle: Trace,
    average_angle: Trace,
}

impl ScalingLab {
    pub(crate) fn new() -> Result<Self, LabError> {
        let panel = Panel::new()
            .range("stature", "Stature", "m", (1.5, 2.0, 0.01), STATURE, true)
            .range(
                "mass",
                "Body mass",
                "kg",
                (45.0, 110.0, 1.0),
                BODY_MASS,
                true,
            )
            .choice(
                "group",
                "Proportions measured on",
                &["Men (100 measured)", "Women (15 measured)"],
                0,
            );
        let bones = Bones::load()?;
        let (person, average) = Self::pendulums(&panel, &bones)?;
        let mut lab = Self {
            panel,
            bones,
            person,
            average,
            time: 0.0,
            pending: 0.0,
            person_angle: Trace::new(800),
            average_angle: Trace::new(800),
        };
        lab.reset();
        Ok(lab)
    }

    fn group_of(panel: &Panel) -> ArmProportions {
        if panel.get("group") < 0.5 {
            DE_LEVA_1996_MALE
        } else {
            DE_LEVA_1996_FEMALE
        }
    }

    fn pendulums(panel: &Panel, bones: &Bones) -> Result<(Pendulum, Pendulum), LabError> {
        let group = Self::group_of(panel);
        Ok((
            Pendulum::new(group.scaled(panel.get("stature"), panel.get("mass")), bones)?,
            Pendulum::new(
                group.scaled(group.mean_stature, group.mean_body_mass),
                bones,
            )?,
        ))
    }

    fn record(&mut self) {
        self.person_angle
            .push(self.time, self.person.state[0].to_degrees());
        self.average_angle
            .push(self.time, self.average.state[0].to_degrees());
    }
}

impl Lab for ScalingLab {
    fn describe(&self) -> Description {
        Description {
            name: "segment-scaling".into(),
            title: "An arm scaled to a person".into(),
            summary: "Stature sets each segment's length and body mass sets its mass, using \
                      the average proportions of one measured group of young adults. The pale \
                      arm is that group's average person. Real people differ from these \
                      averages by several percent. Playing the lab lets both arms swing from \
                      the shoulder, held straight, with no muscles and no friction. Bone shapes \
                      are from the BodyParts3D atlas; the hand is drawn as a bar."
                .into(),
            controls: self.panel.controls(),
            plots: vec![plot_spec(
                "swing",
                "Swing of the straight arm",
                "time (s)",
                "angle from hanging (°)",
            )],
            sources: vec![
                Source {
                    id: "deleva1996".into(),
                    used_for: "Segment lengths, mass fractions, centre-of-mass positions and \
                               radii of gyration of the upper arm, forearm and hand."
                        .into(),
                },
                Source {
                    id: "bodyparts3d-2009".into(),
                    used_for: "Shapes of the humerus, radius and ulna.".into(),
                },
            ],
            camera: Camera {
                target: [-0.1, -0.36, 0.0],
                extent: [1.36, 1.0],
                azimuth: 0.0,
                elevation: 0.0,
            },
            frame_seconds: 1.0 / 60.0,
        }
    }

    fn set(&mut self, control: &str, value: f64) -> Result<(), LabError> {
        if self.panel.set(control, value)? {
            (self.person, self.average) = Self::pendulums(&self.panel, &self.bones)?;
            self.reset();
        }
        Ok(())
    }

    fn reset(&mut self) {
        self.time = 0.0;
        self.pending = 0.0;
        self.person.restart();
        self.average.restart();
        self.person_angle.clear();
        self.average_angle.clear();
        self.record();
    }

    fn advance(&mut self, seconds: f64) -> Result<(), LabError> {
        if self.time >= LAST_TIME {
            return Ok(());
        }
        self.pending += seconds.max(0.0);
        let mut since_record = 0;
        while self.pending >= STEP && self.time < LAST_TIME {
            self.person.step()?;
            self.average.step()?;
            self.pending -= STEP;
            self.time += STEP;
            since_record += 1;
            if since_record == 10 {
                self.record();
                since_record = 0;
            }
        }
        if since_record > 0 {
            self.record();
        }
        Ok(())
    }

    fn frame(&self) -> Frame {
        let group = Self::group_of(&self.panel);
        let arm = self.person.shape.arm;
        let shoulder = Vector3::zeros();
        let average_shoulder = Vector3::new(AVERAGE_OFFSET, 0.0, 0.0);
        let pose = self.person.pose(&shoulder);

        let mut scene = Vec::new();
        ruler(
            &mut scene,
            &Vector3::new(-0.16, 0.0, 0.0),
            &Vector3::new(-0.16, -0.8, 0.0),
            16,
            2,
            (0.0, 0.8),
            "m",
            &-Vector3::x(),
        );
        self.average.pose(&average_shoulder).draw(
            &mut scene,
            &self.bones,
            &self.average.shape,
            Role::Reference,
        );
        scene.push(label(
            &(average_shoulder + Vector3::new(0.0, 0.1, 0.0)),
            format!(
                "group average: {:.3} m, {:.1} kg",
                group.mean_stature, group.mean_body_mass
            ),
        ));
        pose.draw(&mut scene, &self.bones, &self.person.shape, Role::Bone);
        scene.push(label(
            &Vector3::new(0.08, 0.1, 0.0),
            format!(
                "this person: {:.2} m, {:.0} kg",
                self.panel.get("stature"),
                self.panel.get("mass")
            ),
        ));
        let wrist = pose.wrist(&self.person.shape);
        for joint in [shoulder, pose.elbow(), wrist] {
            scene.push(sphere(&joint, 0.012, Role::Accent));
        }
        // Each segment's centre of mass, with its length and mass beside it.
        let turn = pose.upper.0;
        let segments = [
            ("upper arm", arm.upper_arm, shoulder),
            ("forearm", arm.forearm, pose.elbow()),
            ("hand", arm.hand, wrist),
        ];
        for (name, segment, top) in segments {
            let centre = top + turn * Vector3::new(0.0, -segment.com_from_proximal, 0.0);
            scene.push(sphere(&centre, 0.013, Role::Load));
            scene.push(label(
                &(centre + Vector3::new(0.27, 0.0, 0.0)),
                format!("{name}: {:.3} m, {:.2} kg", segment.length, segment.mass),
            ));
        }

        let notice = if self.time >= LAST_TIME {
            "The run ends at 8 s. Press Reset to run it again.".to_string()
        } else {
            String::new()
        };
        Frame {
            time: self.time,
            readouts: vec![
                readout("Upper arm length", arm.upper_arm.length, "m"),
                readout("Upper arm mass", arm.upper_arm.mass, "kg"),
                readout(
                    "Upper arm: centre of mass below the shoulder",
                    arm.upper_arm.com_from_proximal,
                    "m",
                ),
                readout(
                    "Upper arm: inertia about its centre of mass",
                    1e3 * arm.upper_arm.inertia[1],
                    "×10⁻³ kg·m²",
                ),
                readout("Forearm length", arm.forearm.length, "m"),
                readout("Forearm mass", arm.forearm.mass, "kg"),
                readout(
                    "Forearm: centre of mass below the elbow",
                    arm.forearm.com_from_proximal,
                    "m",
                ),
                readout(
                    "Forearm: inertia about its centre of mass",
                    1e3 * arm.forearm.inertia[1],
                    "×10⁻³ kg·m²",
                ),
                readout("Hand length, wrist to knuckle", arm.hand.length, "m"),
                readout("Hand mass", arm.hand.mass, "kg"),
                readout(
                    "Hand: centre of mass below the wrist",
                    arm.hand.com_from_proximal,
                    "m",
                ),
                readout(
                    "Hand: inertia about its centre of mass",
                    1e3 * arm.hand.inertia[1],
                    "×10⁻³ kg·m²",
                ),
                readout(
                    "Whole arm: period of small swings",
                    self.person.period(),
                    "s",
                ),
            ],
            scene,
            plots: vec![PlotData {
                name: "swing".into(),
                series: vec![
                    series("this person", self.person_angle.points(), SeriesKind::Model),
                    series(
                        "group average",
                        self.average_angle.points(),
                        SeriesKind::Model,
                    ),
                ],
                cursor: Some([self.time, self.person.state[0].to_degrees()]),
            }],
            notice,
        }
    }
}
