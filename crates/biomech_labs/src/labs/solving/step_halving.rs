//! The order of accuracy of five stepping rules, measured: the step is halved
//! again and again and the error of each rule is watched as it falls.

use biomech::integrate::{
    backward_euler_step, dopri5, euler_step, rk4_step, semi_implicit_euler_step, tr_bdf2_step,
    Tolerance,
};
use biomech::multibody::{Joint, LinkSpec, Multibody};
use nalgebra::{DVector, Matrix3, Vector3};

use super::{failed_frame, label, line, plot_spec, readout, series, source, sphere, Presses};
use crate::labs::Panel;
use crate::view::{Camera, Description, Frame, Item, PlotData, Role, SeriesKind};
use crate::{Lab, LabError};

/// The swinging weight of the time-stepping chapter: 2 kg on a light rod of 0.35 m.
const MASS: f64 = 2.0;
const ROD: f64 = 0.35;
const GRAVITY: f64 = 9.81;
/// The moment at which the rules are compared, in seconds.
const COMPARED_AT: f64 = 0.48;
/// The longest step, in seconds; the comparison time is twelve of them.
const LONGEST_STEP: f64 = 0.04;
/// The step is halved this many times in all; the lab starts after the first.
const LAST_HALVING: usize = 5;
/// The rules, the factor each should divide its error by when the step is
/// halved (two to the power of its order), and the role that colours it.
const RULES: [(&str, f64, Role); 5] = [
    ("Explicit Euler", 2.0, Role::Load),
    ("Semi-implicit Euler", 2.0, Role::Velocity),
    ("Backward Euler", 2.0, Role::Force),
    ("TR-BDF2", 4.0, Role::Accent),
    ("Runge–Kutta 4", 16.0, Role::Muscle),
];
/// How closely the reference solution and the implicit rules' step equations are solved.
const REFERENCE: Tolerance = Tolerance {
    absolute: 1e-13,
    relative: 1e-13,
};
const SOLVE: Tolerance = Tolerance {
    absolute: 1e-11,
    relative: 1e-11,
};

pub(crate) struct StepHalvingLab {
    panel: Panel,
    presses: Presses,
    model: Multibody,
    /// Angle at the comparison time from the reference solution, in radians.
    reference: f64,
    /// Signed angle error of each rule, in radians, for the longest step and
    /// after each halving done so far.
    errors: Vec<[f64; 5]>,
    failure: Option<String>,
}

/// An angle error for a scene label: three decimals while that shows it,
/// otherwise its first two digits and a power of ten.
fn degrees(error: f64) -> String {
    if error.abs() >= 0.001 {
        format!("{error:+.3}°")
    } else {
        format!("{error:+.1e}°")
    }
}

fn model_error(error: impl std::fmt::Display) -> LabError {
    LabError::Model(error.to_string())
}

impl StepHalvingLab {
    pub(crate) fn new() -> Result<Self, LabError> {
        let weight = LinkSpec {
            name: "weight".into(),
            parent: None,
            joint: Joint::Revolute { axis: Vector3::z() },
            rotation_in_parent: Matrix3::identity(),
            origin_in_parent: Vector3::zeros(),
            mass: MASS,
            com: Vector3::new(0.0, -ROD, 0.0),
            inertia_about_com: Matrix3::zeros(),
        };
        let model =
            Multibody::new(&[weight], Vector3::new(0.0, -GRAVITY, 0.0)).map_err(model_error)?;
        let panel = Panel::new().range(
            "start",
            "Starting angle",
            "°",
            (5.0, 170.0, 5.0),
            60.0,
            true,
        );
        let mut lab = Self {
            panel,
            presses: Presses::every(1.0),
            model,
            reference: 0.0,
            errors: Vec::new(),
            failure: None,
        };
        lab.reset();
        match lab.failure.take() {
            Some(reason) => Err(LabError::Model(reason)),
            None => Ok(lab),
        }
    }

    fn acceleration(&self, angle: f64, speed: f64) -> Result<f64, LabError> {
        let one = |value: f64| DVector::from_element(1, value);
        let qdd = self
            .model
            .forward_dynamics(&one(angle), &one(speed), &one(0.0), &[])
            .map_err(model_error)?;
        Ok(qdd[0])
    }

    /// Angle at the comparison time when rule number `rule` takes `steps` equal steps.
    fn angle_with(&self, rule: usize, steps: usize) -> Result<f64, LabError> {
        let mut rates = |_: f64, y: &DVector<f64>| -> Result<DVector<f64>, LabError> {
            Ok(DVector::from_vec(vec![
                y[1],
                self.acceleration(y[0], y[1])?,
            ]))
        };
        let h = COMPARED_AT / steps as f64;
        let mut y = DVector::from_vec(vec![self.panel.get("start").to_radians(), 0.0]);
        for step in 0..steps {
            let t = step as f64 * h;
            y = match rule {
                0 => euler_step(&mut rates, t, &y, h)?,
                1 => {
                    let one = |value: f64| DVector::from_element(1, value);
                    let mut swing = |_: f64,
                                     q: &DVector<f64>,
                                     v: &DVector<f64>|
                     -> Result<DVector<f64>, LabError> {
                        Ok(one(self.acceleration(q[0], v[0])?))
                    };
                    let (q, v) =
                        semi_implicit_euler_step(&mut swing, t, &one(y[0]), &one(y[1]), h)?;
                    DVector::from_vec(vec![q[0], v[0]])
                }
                2 => backward_euler_step(&mut rates, t, &y, h, SOLVE).map_err(model_error)?,
                3 => tr_bdf2_step(&mut rates, t, &y, h, SOLVE).map_err(model_error)?,
                _ => rk4_step(&mut rates, t, &y, h)?,
            };
        }
        Ok(y[0])
    }

    /// The reference: the simulator's adaptive rule held to thirteen digits.
    fn reference_angle(&self) -> Result<f64, LabError> {
        let mut rates = |_: f64, y: &DVector<f64>| -> Result<DVector<f64>, LabError> {
            Ok(DVector::from_vec(vec![
                y[1],
                self.acceleration(y[0], y[1])?,
            ]))
        };
        let start = DVector::from_vec(vec![self.panel.get("start").to_radians(), 0.0]);
        let end = dopri5(
            &mut rates,
            0.0,
            COMPARED_AT,
            &start,
            REFERENCE,
            &mut |_, _| {},
        )
        .map_err(model_error)?;
        Ok(end[0])
    }

    /// Errors of all five rules after `halvings` halvings of the longest step.
    fn errors_after(&self, halvings: usize) -> Result<[f64; 5], LabError> {
        let steps = ((COMPARED_AT / LONGEST_STEP).round() as usize) << halvings;
        let mut errors = [0.0; 5];
        for (rule, error) in errors.iter_mut().enumerate() {
            *error = self.angle_with(rule, steps)? - self.reference;
        }
        Ok(errors)
    }

    /// Halvings done so far.
    fn halvings(&self) -> usize {
        self.errors.len().saturating_sub(1)
    }

    fn step_ms(&self) -> f64 {
        LONGEST_STEP * 1e3 / f64::from(1u32 << self.halvings().min(30))
    }

    fn finished(&self) -> bool {
        self.failure.is_some() || self.halvings() >= LAST_HALVING
    }

    /// For each rule: its error now, and the factor by which the last halving divided it.
    fn latest(&self) -> Option<([f64; 5], [f64; 5])> {
        let now = self.errors.last()?;
        let before = self.errors.get(self.errors.len().checked_sub(2)?)?;
        let mut factors = [0.0; 5];
        for ((factor, was), is) in factors.iter_mut().zip(before).zip(now) {
            // A rule that has reached the accuracy of the reference has no measurable factor.
            *factor = if is.abs() > 1e-13 { was / is } else { 0.0 };
        }
        Some((*now, factors))
    }

    fn scene(&self, errors: &[f64; 5]) -> Vec<Item> {
        let bob = |angle: f64, reach: f64| [reach * angle.sin(), -reach * angle.cos(), 0.0];
        let mut scene = vec![
            line(vec![[0.0, 0.0, 0.0], [0.0, -ROD * 1.12, 0.0]], Role::Guide),
            Item::Capsule {
                from: [0.0, 0.0, 0.0],
                to: bob(self.reference, ROD),
                radius: 0.005,
                role: Role::Reference,
            },
            sphere(bob(self.reference, ROD), 0.034, Role::Reference),
            sphere([0.0, 0.0, 0.0], 0.011, Role::Guide),
            label([0.0, 0.035, 0.0], "pivot"),
            Item::Arc {
                center: [0.0, 0.0, 0.0],
                start: [0.0, -1.0, 0.0],
                axis: [0.0, 0.0, 1.0],
                angle: self.reference,
                radius: 0.09,
                label: format!("reference {:.2}°", self.reference.to_degrees()),
            },
            Item::Ruler {
                from: [-0.4, -0.47, 0.0],
                to: [0.4, -0.47, 0.0],
                ticks: 8,
                major: 2,
                value_from: -0.4,
                value_to: 0.4,
                unit: "m".into(),
            },
        ];
        // Each rule's weight, with its name and error written beyond it along its rod.
        // The list of rules stands on the side the weight has swung away from.
        let side = if self.reference < 0.0 { 1.0 } else { -1.0 };
        for (index, ((name, _, role), error)) in RULES.iter().zip(errors).enumerate() {
            let angle = self.reference + error;
            scene.push(line(vec![[0.0, 0.0, 0.0], bob(angle, ROD)], *role));
            scene.push(sphere(bob(angle, ROD), 0.014, *role));
            scene.push(label(
                [side * 0.62, 0.02 - 0.05 * index as f64, 0.0],
                format!("{name}: off by {}", degrees(error.to_degrees())),
            ));
        }
        scene.push(label(
            [side * 0.62, 0.08, 0.0],
            format!(
                "at {COMPARED_AT} s, with steps of {} ms",
                super::number(self.step_ms(), 3)
            ),
        ));
        scene
    }

    fn try_frame(&self) -> Result<Frame, LabError> {
        let (errors, factors) = self
            .latest()
            .ok_or_else(|| LabError::Model("the rules have not been compared".into()))?;
        let mut readouts = vec![
            readout("Step size", self.step_ms(), "ms"),
            readout(
                "Steps to reach 0.48 s",
                COMPARED_AT * 1e3 / self.step_ms(),
                "",
            ),
        ];
        for (((name, _, _), error), factor) in RULES.iter().zip(&errors).zip(&factors) {
            readouts.push(readout(
                &format!("{name}: size of the angle error"),
                error.to_degrees().abs(),
                "°",
            ));
            readouts.push(readout(
                &format!("{name}: the last halving divided it by"),
                *factor,
                "",
            ));
        }
        let halvings = self.halvings() as f64;
        let across = [1.0, (LAST_HALVING as f64).max(halvings)];
        let mut factor_series: Vec<_> = [2.0, 4.0, 16.0]
            .iter()
            .zip(["first order: 2", "second order: 4", "fourth order: 16"])
            .map(|(level, name)| {
                series(
                    name,
                    across.iter().map(|x| [*x, *level]).collect(),
                    SeriesKind::Exact,
                )
            })
            .collect();
        let mut digit_series = Vec::new();
        for (rule, (name, _, _)) in RULES.iter().enumerate() {
            let column = |index: usize| -> Option<f64> {
                self.errors.get(index)?.get(rule).copied().map(f64::abs)
            };
            let mut measured = Vec::new();
            let mut digits = Vec::new();
            for index in 0..self.errors.len() {
                let Some(now) = column(index) else { continue };
                if now > 1e-13 {
                    digits.push([index as f64, -now.to_degrees().log10()]);
                    if let Some(before) = index.checked_sub(1).and_then(column) {
                        measured.push([index as f64, before / now]);
                    }
                }
            }
            factor_series.push(series(name, measured, SeriesKind::Model));
            digit_series.push(series(name, digits, SeriesKind::Model));
        }
        let notice = match &self.failure {
            Some(reason) => format!("Stopped: {reason}."),
            None if self.finished() => format!(
                "The step has been halved {LAST_HALVING} times, to {} ms. Press Reset to start \
                 again.",
                super::number(self.step_ms(), 3)
            ),
            None => String::new(),
        };
        Ok(Frame {
            time: self.presses.time(),
            readouts,
            scene: self.scene(&errors),
            plots: vec![
                PlotData {
                    name: "factor".into(),
                    series: factor_series,
                    cursor: None,
                },
                PlotData {
                    name: "digits".into(),
                    series: digit_series,
                    cursor: None,
                },
            ],
            notice,
        })
    }
}

impl Lab for StepHalvingLab {
    fn describe(&self) -> Description {
        Description {
            name: "step-halving".into(),
            title: "Halve the step and watch the error".into(),
            summary: "The swinging weight of the time-stepping chapter, let go from rest and \
                      looked at 0.48 s later. Five stepping rules each compute where it is, and \
                      each is compared with a reference held to thirteen digits. The lab opens \
                      with steps of 20 ms; each press of Step halves the step. A rule of order \
                      p should then divide its error by 2 to the power p. Only this one motion \
                      is tested, and only at one moment."
                .into(),
            controls: self.panel.controls(),
            plots: vec![
                plot_spec(
                    "factor",
                    "What each halving divided the error by",
                    "times the 40 ms step has been halved",
                    "error before ÷ error after",
                ),
                plot_spec(
                    "digits",
                    "Decimal places of the angle that are right",
                    "times the 40 ms step has been halved",
                    "decimal places of a degree",
                ),
            ],
            sources: vec![
                source(
                    "fjordholm-numerical-odes-2022",
                    "The order of the explicit and implicit Euler rules (lemma 2.5 and \
                     lemma 2.8), of the symplectic Euler rule (proposition 5.5) and of the \
                     fourth-order Runge–Kutta rule (example 4.3).",
                ),
                source(
                    "hosea-shampine-1996",
                    "TR-BDF2 as a rule of order two (section 2).",
                ),
                source(
                    "thacker-2004",
                    "Halving the step until the answer settles as a check on a computed \
                     solution (section 3.2).",
                ),
            ],
            camera: Camera {
                target: [0.0, -0.2, 0.0],
                extent: [1.75, 0.75],
                azimuth: 0.0,
                elevation: 0.0,
            },
            frame_seconds: self.presses.frame_seconds(),
        }
    }

    fn set(&mut self, control: &str, value: f64) -> Result<(), LabError> {
        if self.panel.set(control, value)? {
            self.reset();
        }
        Ok(())
    }

    fn reset(&mut self) {
        self.presses.clear();
        self.errors.clear();
        self.failure = None;
        let first = self.reference_angle().and_then(|reference| {
            self.reference = reference;
            Ok([self.errors_after(0)?, self.errors_after(1)?])
        });
        match first {
            Ok(errors) => self.errors.extend(errors),
            Err(error) => self.failure = Some(error.to_string()),
        }
    }

    fn advance(&mut self, seconds: f64) -> Result<(), LabError> {
        let room = if self.finished() {
            0
        } else {
            (LAST_HALVING - self.halvings()) as u32
        };
        for _ in 0..self.presses.take(seconds, room) {
            if self.finished() {
                break;
            }
            match self.errors_after(self.halvings() + 1) {
                Ok(errors) => self.errors.push(errors),
                Err(error) => self.failure = Some(error.to_string()),
            }
        }
        Ok(())
    }

    fn frame(&self) -> Frame {
        self.try_frame()
            .unwrap_or_else(|error| failed_frame(self.presses.time(), &error))
    }
}
