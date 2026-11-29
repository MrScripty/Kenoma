//! How hard the hand squeezes a held handle: the grip-force law of R19b
//! (`r19b-grip-force-control.md`, section 6), adopted in grasp round 3.
//!
//! People do not hold an object at a constant grip. The grip force is
//! planned from the load the coming motion will put on the object, rises and
//! falls with it, and stays a measured factor above the force at which the
//! object would slip (`hiramatsu2015`, `toma2020`, `flanagan1993b`; R19b
//! sections 1–2). The law, for the lumped grasp's handle:
//!
//! N(t) = clamp( S · L⊥(t + τ) / (2 w μ) + |L∥(t + τ)| / 2 + N₀ , N_guard , N_max )
//!
//! - L⊥ and L∥: the object's load, its mass times its acceleration less
//!   gravity, across the squeeze (held by friction) and along it
//!   ([`super::handle_load`]), planned from the motion.
//! - S, the safety factor: 1.67 (1.25–2.0, `hiramatsu2015`'s 20–50 %
//!   relative margin). τ, the lead of grip on load: 0 (−15 to +20 ms,
//!   `toma2020`).
//! - w μ: the handle's friction (0.45, R19b's palm composite) and the hand's
//!   wrap round it (1.22, `welcome2004`), from the handle's definition.
//! - |L∥| / 2: the handle's contact force is the mean of the palm's and the
//!   fingers' normal forces, which differ by the load along the squeeze; the
//!   weaker contact must still hold its share (R19b section 1.3, the issue
//!   R19b asked to check; grasp round 3 item 4).
//! - N₀, the offset that rises with the movement's frequency and the mass,
//!   from White 2015's Figure 3B, digitised by
//!   `tools/research/grasp3/white2015_digitise.py`: as a load the offset
//!   is m (19.52 f − 11.08) N/kg, nothing below 0.57 Hz, and the law turns it
//!   into squeeze with its own gain.
//! - N_guard: a **numerical guard, not physiology** (grasp round 4, after
//!   R21c). No measured grip floor tied to the object's weight exists: in
//!   the precision-grip data the grip follows the margin law down to almost
//!   zero load, with a small absolute margin (`hiramatsu2015`; R21c section
//!   1), and no power-grip value was found. The guard only keeps the
//!   squeeze positive, so that the contact and the grasp's target stay
//!   defined, when a planned load across the squeeze vanishes. It is a
//!   tenth of the squeeze the weight would need across the squeeze
//!   ([`GUARD`]): 3.0 N for 2 kg at μ 0.45, under a third of the least a
//!   still weight in any orientation asks (W/2, 9.8 N, with the weight
//!   along the squeeze), so the law, not the guard, sets the squeeze in
//!   every real motion. (Grasp round 3's chosen floor, half the need
//!   across, 14.9 N for 2 kg, sat above W/2 and would have bound with the
//!   weight along the squeeze.)
//! - N_max: the model's own maximal grip with the wrist straight, 341 N
//!   (`line-model-round-wrist-hand.md`).
//!
//! A slip reflex ([`GripReflex`]): when an unplanned load makes the margin
//! fall below 1, the squeeze is raised 70 ms later (`johansson1984`,
//! `johansson1987`: 60–80 ms, 74 ± 9 ms) by the ratio of the load felt to
//! the load planned, and kept (sensorimotor memory). The raise comes in
//! over 150 ms, the middle of the 100–200 ms the triggered grip responses
//! last (`cole1988`, abstract; precision grip; grasp round 4 after R21c).
//! The step's size (the ratio) is **chosen**: it restores the planned
//! margin for the load felt, as the catch-up response does
//! (`johansson1992a`, abstract), and no source gives a power grip's value.
//! After a slow load ramp, not a slip, people respond later (80–174 ms at
//! 32–2 N/s, `johansson1992b`, abstract); the model has no ramp trigger,
//! so that is recorded, not built (`round-bone3-grasp4-labs.md`).
//!
//! The controller holds the grasp's angle, not its force, so the plan is
//! given to it as the grasp's target angle: the angle past the closure at
//! which the handle pushes back with the planned squeeze
//! ([`GripPlan::steer`]). The controller counts the handle's push
//! (`HandleContact::counted_by_controller`), so it activates the finger
//! flexors to close the fingers to that angle against it.

use std::cell::Cell;

use biomech::task::{minimum_jerk, Target};
use nalgebra::DVector;

use super::{handle_load_on, invalid, HandleDefinition, GRASP};
use crate::{Arm, ArmError};

/// White 2015's offset as a load, per kilogram held, rises by this much per
/// hertz of movement (N/(kg·Hz)): the least-squares surface
/// `offset / gain = m (a f + b)` over the 32 means of Figure 3, digitised by
/// `tools/research/grasp3/white2015_digitise.py` (derived).
pub const OFFSET_PER_KG_HZ: f64 = 19.52;
/// ... and starts from this (N/kg): zero below 0.57 Hz (derived, as above).
pub const OFFSET_PER_KG: f64 = -11.08;

/// The numerical guard on the squeeze as a fraction of the squeeze the
/// weight would need across the squeeze at the safety factor (chosen, a
/// guard, not physiology; see the module's notes).
pub const GUARD: f64 = 0.1;

/// The slip reflex's rise (s): the middle of the 100–200 ms that triggered
/// grip responses last (`cole1988`, abstract).
pub const REFLEX_RISE: f64 = 0.150;

/// The grip-force law (see the module's notes).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GripLaw {
    /// S, the safety factor over the slip limit.
    pub safety: f64,
    /// τ, seconds the grip leads the load (negative: lags).
    pub lead: f64,
    /// The movement's frequency, Hz, for the offset: 1/(2 T) for one
    /// movement of T seconds ([`GripLaw::for_movement`]); 0 holding still.
    pub frequency: f64,
    /// N_guard as a fraction of the squeeze the weight would need across
    /// the squeeze at the safety factor: a numerical guard, not physiology
    /// ([`GUARD`]; see the module's notes).
    pub guard: f64,
    /// N_max, newtons.
    pub ceiling: f64,
    /// The slip reflex's latency and the time its step takes to rise,
    /// seconds.
    pub reflex_latency: f64,
    pub reflex_rise: f64,
}

impl Default for GripLaw {
    /// R19b's defaults (section 6.1), with grasp round 4's guard and reflex
    /// rise (R21c).
    fn default() -> Self {
        Self {
            safety: 1.67,
            lead: 0.0,
            frequency: 0.0,
            guard: GUARD,
            ceiling: 341.0,
            reflex_latency: 0.070,
            reflex_rise: REFLEX_RISE,
        }
    }
}

impl GripLaw {
    /// The law for one movement lasting `duration` seconds: the frequency
    /// is that of a cycle whose half is the movement, 1/(2 T).
    pub fn for_movement(self, duration: f64) -> Self {
        Self {
            frequency: 0.5 / duration,
            ..self
        }
    }

    /// Squeeze per newton of load across the squeeze: S / (2 w μ).
    pub fn gain(&self, handle: &HandleDefinition) -> f64 {
        self.safety / (2.0 * handle.wrap * handle.friction)
    }

    /// N₀ for an object of `mass` kilograms, newtons of squeeze.
    pub fn offset(&self, handle: &HandleDefinition, mass: f64) -> f64 {
        self.gain(handle) * mass * (OFFSET_PER_KG_HZ * self.frequency + OFFSET_PER_KG).max(0.0)
    }

    /// The squeeze for a load of `across` and `along` newtons on an object
    /// of `mass` kilograms weighing `weight` newtons.
    pub fn squeeze(
        &self,
        handle: &HandleDefinition,
        mass: f64,
        weight: f64,
        across: f64,
        along: f64,
    ) -> f64 {
        let gain = self.gain(handle);
        let wanted = gain * across + along.abs() / 2.0 + self.offset(handle, mass);
        wanted.max(self.guard * gain * weight).min(self.ceiling)
    }

    /// The squeeze that holds a weight still in whatever orientation: the
    /// largest over the weight's direction of S W sin φ / (2 w μ) +
    /// W |cos φ| / 2, which is W √(g² + 1/4) with g the gain.
    pub fn static_squeeze(&self, handle: &HandleDefinition, weight: f64) -> f64 {
        let gain = self.gain(handle);
        (weight * (gain * gain + 0.25).sqrt()).min(self.ceiling)
    }

    /// The squeeze planned for an object of `mass` kilograms through the
    /// motion `pose` (the arm's coordinates at a time), sampled at `times`
    /// (seconds, increasing; at least two) and interpolated between them by
    /// a natural cubic spline, so that the grasp's target has a continuous
    /// acceleration. `arm` must have the grasp's definition and a hand.
    pub fn plan(
        &self,
        arm: &Arm,
        mass: f64,
        pose: impl Fn(f64) -> Result<DVector<f64>, ArmError>,
        times: &[f64],
    ) -> Result<GripPlan, ArmError> {
        let grasp = arm
            .definition
            .grasp
            .as_ref()
            .ok_or_else(|| invalid("the definition has no grasp"))?;
        self.plan_on(arm, &grasp.handle, mass, pose, times)
    }

    /// The same for a handle `handle` carried by the hand in place of the
    /// grasp's (hand H2d: the handle the phalanges hold,
    /// [`crate::hand::Handle::definition`]): its squeeze direction, friction
    /// and wrap set the load and the squeeze. [`GripPlan::angle`] and
    /// [`GripPlan::steer`] still give the lumped grasp's angle (the arm's
    /// grasp definition); the fingers are steered by
    /// [`crate::hand::FingerGrip::steer`].
    pub fn plan_on(
        &self,
        arm: &Arm,
        handle: &HandleDefinition,
        mass: f64,
        pose: impl Fn(f64) -> Result<DVector<f64>, ArmError>,
        times: &[f64],
    ) -> Result<GripPlan, ArmError> {
        let grasp = arm
            .definition
            .grasp
            .as_ref()
            .ok_or_else(|| invalid("the definition has no grasp"))?;
        if times.len() < 2 || times.windows(2).any(|pair| pair[1] <= pair[0]) {
            return Err(invalid("a grip plan needs at least two increasing times"));
        }
        let weight = mass * nalgebra::Vector3::from(arm.definition.gravity).norm();
        let mut across = Vec::with_capacity(times.len());
        let mut along = Vec::with_capacity(times.len());
        let mut squeeze = Vec::with_capacity(times.len());
        for &time in times {
            let (a, l) = handle_load_on(arm, handle, mass, &pose, time + self.lead)?;
            across.push(a);
            along.push(l);
            squeeze.push(self.squeeze(handle, mass, weight, a, l));
        }
        let curvature = natural_spline(times, &squeeze);
        Ok(GripPlan {
            law: *self,
            times: times.to_vec(),
            squeeze,
            curvature,
            across,
            along,
            closure: grasp.handle.closure,
            stiffness_lever: grasp.handle.stiffness * grasp.squeeze_lever(),
            capacity: 2.0 * handle.wrap * handle.friction,
        })
    }
}

/// A planned squeeze through a motion ([`GripLaw::plan`]).
#[derive(Clone, Debug, PartialEq)]
pub struct GripPlan {
    pub law: GripLaw,
    /// The samples: times (s), the planned squeeze (N), and the load across
    /// and along the squeeze at each (N; at the time plus the lead).
    pub times: Vec<f64>,
    pub squeeze: Vec<f64>,
    pub across: Vec<f64>,
    pub along: Vec<f64>,
    /// The spline's second derivatives at the samples.
    curvature: Vec<f64>,
    /// The grasp angle at which the fingers meet the handle (rad), the
    /// handle's stiffness times the squeeze's lever (N/rad), and 2 w μ.
    closure: f64,
    stiffness_lever: f64,
    capacity: f64,
}

impl GripPlan {
    /// The first planned time.
    pub fn start(&self) -> f64 {
        self.times.first().copied().unwrap_or(0.0)
    }

    /// The planned squeeze at `time` (held at the ends outside the plan).
    pub fn planned_squeeze(&self, time: f64) -> f64 {
        self.spline(time).0
    }

    /// The squeeze wanted at `time`, with the reflex's raise when it has
    /// fired.
    pub fn squeeze(&self, time: f64, reflex: Option<&GripReflex>) -> f64 {
        self.wanted(time, reflex).0
    }

    /// The planned load across and along the squeeze at `time`, linearly
    /// between the samples.
    pub fn load(&self, time: f64) -> (f64, f64) {
        (
            linear(&self.times, &self.across, time),
            linear(&self.times, &self.along, time),
        )
    }

    /// The margin of the weaker contact against slipping with a squeeze of
    /// `normal_force` and a load `across` and `along` the squeeze:
    /// 2 w μ (N − |L∥| / 2) / L⊥ (1 is the edge of slipping; the safety
    /// factor S where the law holds).
    pub fn margin(&self, normal_force: f64, across: f64, along: f64) -> f64 {
        self.capacity * (normal_force - along.abs() / 2.0) / across
    }

    /// The grasp's angle (rad), speed and acceleration at `time`: where the
    /// handle pushes back with the squeeze wanted then.
    pub fn angle(&self, time: f64, reflex: Option<&GripReflex>) -> (f64, f64, f64) {
        let (n, dn, ddn) = self.wanted(time, reflex);
        (
            self.closure + n / self.stiffness_lever,
            dn / self.stiffness_lever,
            ddn / self.stiffness_lever,
        )
    }

    /// Sets the grasp's coordinate of `target` (a target for `arm`) to
    /// [`GripPlan::angle`] at `time`.
    pub fn steer(
        &self,
        arm: &Arm,
        target: &mut Target,
        time: f64,
        reflex: Option<&GripReflex>,
    ) -> Result<(), ArmError> {
        let index = arm
            .coordinate(GRASP)
            .ok_or_else(|| invalid("the grasp coordinate is missing"))?;
        let (q, qd, qdd) = self.angle(time, reflex);
        for (vector, value) in [
            (&mut target.q, q),
            (&mut target.qd, qd),
            (&mut target.qdd, qdd),
        ] {
            let slot = vector
                .get_mut(index)
                .ok_or_else(|| invalid("the target has no grasp coordinate"))?;
            *slot = value;
        }
        Ok(())
    }

    /// The squeeze wanted at `time`, its rate and its acceleration, the
    /// reflex's raise included and capped at the law's ceiling: what a
    /// controller of several contacts steers by (hand H2d).
    pub fn wanted_with_rates(&self, time: f64, reflex: Option<&GripReflex>) -> (f64, f64, f64) {
        self.wanted(time, reflex)
    }

    /// Squeeze, its rate and its acceleration at `time`, the reflex's raise
    /// included, capped at the law's ceiling.
    fn wanted(&self, time: f64, reflex: Option<&GripReflex>) -> (f64, f64, f64) {
        let (n, dn, ddn) = self.spline(time);
        let (f, df, ddf) = reflex.map_or((1.0, 0.0, 0.0), |reflex| reflex.factor(time));
        let raised = (f * n, df * n + f * dn, ddf * n + 2.0 * df * dn + f * ddn);
        if raised.0 > self.law.ceiling {
            (self.law.ceiling, 0.0, 0.0)
        } else {
            raised
        }
    }

    /// The spline's value, slope and second derivative at `time`.
    fn spline(&self, time: f64) -> (f64, f64, f64) {
        let (times, values, curvature) = (&self.times, &self.squeeze, &self.curvature);
        let last = times.len() - 1;
        if time <= times[0] {
            return (values[0], 0.0, 0.0);
        }
        if time >= times[last] {
            return (values[last], 0.0, 0.0);
        }
        let i = times
            .partition_point(|&t| t <= time)
            .saturating_sub(1)
            .min(last - 1);
        let h = times[i + 1] - times[i];
        let (a, b) = ((times[i + 1] - time) / h, (time - times[i]) / h);
        let (m0, m1) = (curvature[i], curvature[i + 1]);
        let value = a * values[i]
            + b * values[i + 1]
            + ((a * a * a - a) * m0 + (b * b * b - b) * m1) * h * h / 6.0;
        let slope = (values[i + 1] - values[i]) / h
            + (-(3.0 * a * a - 1.0) * m0 + (3.0 * b * b - 1.0) * m1) * h / 6.0;
        (value, slope, a * m0 + b * m1)
    }
}

/// Second derivatives of the natural cubic spline through `(x, y)`.
fn natural_spline(x: &[f64], y: &[f64]) -> Vec<f64> {
    let n = x.len();
    let mut m = vec![0.0; n];
    if n < 3 {
        return m;
    }
    // Tridiagonal system for the interior points (Thomas algorithm).
    let mut diagonal = vec![0.0; n];
    let mut right = vec![0.0; n];
    for i in 1..n - 1 {
        let (h0, h1) = (x[i] - x[i - 1], x[i + 1] - x[i]);
        diagonal[i] = 2.0 * (h0 + h1);
        right[i] = 6.0 * ((y[i + 1] - y[i]) / h1 - (y[i] - y[i - 1]) / h0);
        if i > 1 {
            let factor = h0 / diagonal[i - 1];
            diagonal[i] -= factor * h0;
            right[i] -= factor * right[i - 1];
        }
    }
    for i in (1..n - 1).rev() {
        let h1 = x[i + 1] - x[i];
        let next = if i + 1 < n - 1 { m[i + 1] } else { 0.0 };
        m[i] = (right[i] - h1 * next) / diagonal[i];
    }
    m
}

/// `y` at `t`, linearly between the samples, held at the ends.
fn linear(x: &[f64], y: &[f64], t: f64) -> f64 {
    let last = x.len() - 1;
    if t <= x[0] {
        return y[0];
    }
    if t >= x[last] {
        return y[last];
    }
    let i = x
        .partition_point(|&s| s <= t)
        .saturating_sub(1)
        .min(last - 1);
    let share = (t - x[i]) / (x[i + 1] - x[i]);
    y[i] + share * (y[i + 1] - y[i])
}

/// The slip reflex: watches the margin on the accepted steps of a run and,
/// the first time it falls below 1, raises the squeeze after the law's
/// latency by the ratio of the load felt to the load planned, over the
/// law's rise time (a minimum-jerk step), and keeps it. It changes only
/// when [`GripReflex::observe`] is called, so a run's derivative sees the
/// same target for the same time whatever step is being tried.
#[derive(Debug)]
pub struct GripReflex {
    latency: f64,
    rise: f64,
    fired: Cell<Option<(f64, f64)>>,
}

impl GripReflex {
    pub fn new(law: &GripLaw) -> Self {
        Self {
            latency: law.reflex_latency,
            rise: law.reflex_rise,
            fired: Cell::new(None),
        }
    }

    /// One accepted state at `time`: the margin then and the load felt over
    /// the load planned. Returns true when this observation fires the
    /// reflex.
    pub fn observe(&self, time: f64, margin: f64, ratio: f64) -> bool {
        if self.fired.get().is_none() && margin < 1.0 {
            self.fired.set(Some((time, ratio.max(1.0))));
            return true;
        }
        false
    }

    /// When the reflex fired and the factor it raises the squeeze by.
    pub fn fired(&self) -> Option<(f64, f64)> {
        self.fired.get()
    }

    /// The factor on the planned squeeze at `time`, with its first and
    /// second time derivatives.
    pub fn factor(&self, time: f64) -> (f64, f64, f64) {
        match self.fired.get() {
            None => (1.0, 0.0, 0.0),
            Some((at, ratio)) => {
                let (p, v, a) = minimum_jerk((time - at - self.latency) / self.rise);
                let step = ratio - 1.0;
                (
                    1.0 + step * p,
                    step * v / self.rise,
                    step * a / (self.rise * self.rise),
                )
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_spline_passes_through_its_samples_and_is_smooth() {
        let x: Vec<f64> = (0..11).map(|i| f64::from(i) * 0.1).collect();
        let y: Vec<f64> = x.iter().map(|t| (3.0 * t).sin()).collect();
        let m = natural_spline(&x, &y);
        let plan = GripPlan {
            law: GripLaw::default(),
            times: x.clone(),
            squeeze: y.clone(),
            curvature: m,
            across: y.clone(),
            along: y.clone(),
            closure: 0.0,
            stiffness_lever: 1.0,
            capacity: 1.0,
        };
        for (t, v) in x.iter().zip(&y) {
            assert!((plan.spline(*t).0 - v).abs() < 1e-12);
        }
        // Slope by central differences inside an interval.
        let t = 0.437;
        let h = 1e-6;
        let fd = (plan.spline(t + h).0 - plan.spline(t - h).0) / (2.0 * h);
        assert!((fd - plan.spline(t).1).abs() < 1e-6);
        let fdd = (plan.spline(t + h).1 - plan.spline(t - h).1) / (2.0 * h);
        assert!((fdd - plan.spline(t).2).abs() < 1e-5);
        // Close to the function it samples.
        assert!((plan.spline(t).0 - (3.0 * t).sin()).abs() < 1e-3);
    }

    fn handle(friction: f64) -> HandleDefinition {
        HandleDefinition {
            centre: [0.0; 3],
            normal: [1.0, 0.0, 0.0],
            radius: 0.024,
            closure: 1.0,
            friction,
            wrap: 1.22,
            stiffness: 2.7e4,
            damping: 135.0,
        }
    }

    #[test]
    fn the_grip_scales_inversely_with_friction() {
        // R19b V5 (westling1984, johansson1984): the grip at a given load
        // across the contacts is inversely proportional to the friction;
        // the part the load along the squeeze adds does not depend on it.
        let law = GripLaw::default();
        let (across, along) = (19.6, 8.0);
        let products: Vec<f64> = [0.3, 0.45, 0.8]
            .iter()
            .map(|&mu| (law.squeeze(&handle(mu), 2.0, 19.6, across, along) - along / 2.0) * mu)
            .collect();
        for product in &products {
            assert!((product - products[0]).abs() < 1e-12, "{products:?}");
        }
    }

    #[test]
    fn the_offset_rises_with_frequency_and_mass_as_white_measured() {
        // White 2015 (Figure 3B, digitised): no offset below 0.57 Hz, then
        // one growing with frequency and in proportion to the mass. Turned
        // into squeeze with the law's own gain.
        let h = handle(0.45);
        let at = |frequency: f64, mass: f64| {
            GripLaw {
                frequency,
                ..GripLaw::default()
            }
            .offset(&h, mass)
        };
        assert_eq!(at(0.5, 2.0), 0.0);
        assert_eq!(at(0.0, 2.0), 0.0);
        let gain = GripLaw::default().gain(&h);
        let expected = gain * 0.583 * (OFFSET_PER_KG_HZ * 1.33 + OFFSET_PER_KG);
        assert!((at(1.33, 0.583) - expected).abs() < 1e-12);
        assert!(at(1.66, 0.583) > at(1.33, 0.583));
        assert!((at(1.33, 1.166) - 2.0 * at(1.33, 0.583)).abs() < 1e-12);
    }

    #[test]
    fn the_static_squeeze_covers_the_worst_orientation() {
        let h = handle(0.45);
        let law = GripLaw::default();
        let weight = 19.6;
        let worst = (0..=900)
            .map(|step| {
                let angle = f64::from(step) * std::f64::consts::FRAC_PI_2 / 900.0;
                law.squeeze(&h, 2.0, weight, weight * angle.sin(), weight * angle.cos())
            })
            .fold(0.0, f64::max);
        let found = law.static_squeeze(&h, weight);
        assert!(
            found >= worst - 1e-9 && found - worst < 1e-3,
            "{found} {worst}"
        );
    }

    #[test]
    fn the_reflex_waits_its_latency_and_keeps_its_raise() {
        let law = GripLaw::default();
        let reflex = GripReflex::new(&law);
        assert!(!reflex.observe(0.1, 1.2, 1.0));
        assert!(reflex.observe(0.2, 0.8, 1.5));
        assert!(!reflex.observe(0.21, 0.5, 3.0));
        assert_eq!(reflex.factor(0.2 + 0.069).0, 1.0);
        // Half-way through the 150 ms rise, half the step (minimum jerk).
        assert!((reflex.factor(0.2 + 0.07 + 0.075).0 - 1.25).abs() < 1e-12);
        assert!(reflex.factor(0.2 + 0.07 + 0.149).0 < 1.5);
        assert!((reflex.factor(0.2 + 0.07 + 0.15).0 - 1.5).abs() < 1e-12);
        assert!((reflex.factor(5.0).0 - 1.5).abs() < 1e-12);
    }

    #[test]
    fn the_guard_never_sets_the_squeeze_of_a_held_weight() {
        // A numerical guard, not physiology: for a still weight in any
        // orientation the law asks at least W/2 (the weight along the
        // squeeze), three times the guard, so the guard never binds.
        let h = handle(0.45);
        let law = GripLaw::default();
        let unguarded = GripLaw { guard: 0.0, ..law };
        let weight = 19.6;
        assert!(law.guard * law.gain(&h) * weight < weight / 2.0 / 3.0);
        for step in 0..=900 {
            let angle = f64::from(step) * std::f64::consts::FRAC_PI_2 / 900.0;
            let (across, along) = (weight * angle.sin(), weight * angle.cos());
            assert_eq!(
                law.squeeze(&h, 2.0, weight, across, along),
                unguarded.squeeze(&h, 2.0, weight, across, along)
            );
        }
        // With no load at all, the guard keeps the squeeze positive.
        assert!(law.squeeze(&h, 2.0, weight, 0.0, 0.0) > 0.0);
    }
}
