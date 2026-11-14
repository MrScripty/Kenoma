//! [`share_load`] against the routine it replaced
//! ([`share_load_by_coordinate_descent`]) and against the conditions that
//! define its answer.
//!
//! Agreement with the old routine shows that nothing changed; it cannot show
//! that either is right. So each answer is also held to conditions of the
//! problem itself, which need no solver to check:
//!
//! - **Least effort.** Activations of the form `clip(Mᵀλ)` have the least
//!   effort of all activations within the limits that deliver the same joint
//!   forces ([`clipped_multipliers_give_the_least_effort_for_what_they_deliver`]).
//!   An answer of that form which delivers the request is therefore the
//!   answer.
//! - **Least shortfall.** With `g = Mᵀ(Ma − b)`, the mismatch `Ma − b` is the
//!   smallest the limits allow exactly when `g` is not negative at every
//!   muscle at 0, not positive at every muscle at 1 and nothing in between:
//!   no muscle can then change in a direction that shrinks the mismatch.
//!
//! What the comparison finds, in short. Where the request can be met, the
//! present routine meets it to rounding, and so does the reference except
//! near the edge of the muscles' strength, where it stops short or gives
//! up. (A few requests at the very edge, 3 in 15,000 of the larger set and
//! 18 in 1500 exactly at the edge, defeat the present routine's direct step
//! too; they go to the rounds.) Where the request cannot be met, both run
//! the same rounds of the method of multipliers. Where the reference's rule
//! for stopping them stops at the least shortfall, the two agree. That rule
//! can also stop early, or the rounds run out; the present routine then
//! goes on to the least shortfall, and its answer is held to the condition
//! for it and to a mismatch no larger than the reference's.
//!
//! The problems are random ones of the sizes that occur (1–7 joints, 2–45
//! muscles) and a sample of those the whole-arm task hands to the routine.

use nalgebra::{DMatrix, DVector};

use super::reference::share_load_by_coordinate_descent;
use super::{
    least_effort, least_shortfall_failure, method_of_multipliers, scaled_by_joint_strength,
    share_load, ClippedEquations, LoadSharing, Shared, LEAST, MET, OUTER_ITERATIONS, PENALTY,
    STALLED,
};

/// A repeatable stream of numbers (SplitMix64).
struct Numbers(u64);

impl Numbers {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Uniform in [0, 1).
    fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1_u64 << 53) as f64
    }

    fn between(&mut self, low: f64, high: f64) -> f64 {
        low + (high - low) * self.unit()
    }

    /// Uniform in `0..count`.
    fn below(&mut self, count: usize) -> usize {
        (self.next() % count.max(1) as u64) as usize
    }

    fn chance(&mut self, probability: f64) -> bool {
        self.unit() < probability
    }
}

/// How a generated request relates to what the muscles can deliver.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Request {
    /// Deliverable. Three in ten are a fraction of the most the muscles can
    /// deliver in some direction, down to a millionth short of it.
    Within,
    /// Exactly the most the muscles can deliver in some direction.
    AtTheEdge,
    /// Further than that in the same direction.
    Beyond,
}

struct Problem {
    capacity: DMatrix<f64>,
    passive: DVector<f64>,
    wanted: DVector<f64>,
}

impl Problem {
    /// The problem as the routine works on it: capacities and the joint
    /// forces needed, each joint in units of its strongest muscle.
    fn scaled(&self) -> (DMatrix<f64>, DVector<f64>) {
        scaled_by_joint_strength(&self.capacity, &self.wanted - &self.passive)
    }

    /// A shortfall in the same units.
    fn scaled_shortfall(&self, shortfall: &DVector<f64>) -> DVector<f64> {
        scaled_by_joint_strength(&self.capacity, shortfall.clone()).1
    }
}

/// A random problem. Joints differ in strength by up to four orders of
/// magnitude; most muscles cross one to three joints and a fifth cross all;
/// a quarter of the problems have two identical muscles, a quarter a muscle
/// with no leverage, and one in seven (of those with several joints) a joint
/// no muscle acts on.
fn generated(numbers: &mut Numbers, joints: usize, muscles: usize, request: Request) -> Problem {
    let strength: Vec<f64> = (0..joints)
        .map(|_| 10.0_f64.powf(numbers.between(-2.0, 2.0)))
        .collect();
    let mut capacity = DMatrix::zeros(joints, muscles);
    for muscle in 0..muscles {
        let crossed = if numbers.chance(0.2) {
            joints
        } else {
            1 + numbers.below(joints.min(3))
        };
        for _ in 0..crossed {
            let joint = numbers.below(joints);
            capacity[(joint, muscle)] = strength[joint] * numbers.between(-1.0, 1.0);
        }
    }
    if numbers.chance(0.25) {
        let (from, to) = (numbers.below(muscles), numbers.below(muscles));
        let column = capacity.column(from).into_owned();
        capacity.set_column(to, &column);
    }
    if numbers.chance(0.25) {
        let muscle = numbers.below(muscles);
        capacity.column_mut(muscle).fill(0.0);
    }
    if joints >= 2 && numbers.chance(0.15) {
        let joint = numbers.below(joints);
        capacity.row_mut(joint).fill(0.0);
    }
    let passive = DVector::from_fn(joints, |joint, _| {
        strength[joint] * numbers.between(-0.2, 0.2)
    });
    // The activations that deliver the most in a random direction: every
    // muscle that helps in that direction fully on, the others off.
    let direction = DVector::from_fn(joints, |_, _| numbers.between(-1.0, 1.0));
    let most = capacity
        .tr_mul(&direction)
        .map(|along| if along > 0.0 { 1.0 } else { 0.0 });
    let wanted = match request {
        Request::Within if numbers.chance(0.3) => {
            // The nearer the edge, the more muscles the answer has at 1.
            let short = 10.0_f64.powf(numbers.between(-6.0, -0.3));
            &passive + &capacity * &most * (1.0 - short)
        }
        Request::Within => {
            let activations = DVector::from_fn(muscles, |_, _| {
                let draw = numbers.unit();
                if draw < 0.2 {
                    0.0
                } else if draw < 0.35 {
                    1.0
                } else {
                    numbers.unit()
                }
            });
            let share = if numbers.chance(0.5) {
                1.0
            } else {
                numbers.unit()
            };
            &passive + &capacity * activations * share
        }
        Request::AtTheEdge => &passive + &capacity * &most,
        Request::Beyond => {
            let further = numbers.between(0.01, 2.0);
            let outward = DVector::from_fn(joints, |joint, _| strength[joint] * direction[joint]);
            &passive + &capacity * &most + outward * further
        }
    };
    Problem {
        capacity,
        passive,
        wanted,
    }
}

/// What a set of problems showed. Differences are the largest over the
/// problems counted beside them; shortfalls and mismatches are in units of
/// each joint's strongest muscle.
#[derive(Default)]
struct Found {
    problems: usize,
    /// Answers with a muscle at 0 and with a muscle at 1.
    with_muscle_off: usize,
    with_muscle_full: usize,

    /// Requests the present routine met by its direct step.
    direct: usize,
    /// Of those, the ones the reference met too (to [`MET`]).
    reference_met: usize,
    activation: f64,
    shortfall: f64,
    /// The ones the reference stopped at with a mismatch of up to 1e-9.
    reference_stalled: usize,
    activation_stalled: f64,
    /// The ones it left with a larger mismatch, or gave up on.
    reference_short: usize,
    mismatch_short: f64,

    /// Problems both routines took through the rounds of the method of
    /// multipliers.
    rounds: usize,
    /// Of those, the ones the old rule for stopping stopped at the least
    /// shortfall (to [`LEAST`]), where the present answer is the old one:
    /// the largest difference from the reference in activation, and how
    /// many stopped a round apart from it.
    old_rule_right: usize,
    activation_rounds: f64,
    a_round_apart: usize,
    /// The ones on which the old rule stopped before the least shortfall,
    /// with the largest failure of the condition there (in scaled units),
    /// and those on which the old rounds ran out.
    stopped_early: usize,
    early_failure: f64,
    /// Of those, the ones on which it failed by more than 1e-6.
    early_by_much: usize,
    rounds_ran_out: usize,
    /// On those two kinds together: the largest difference of the present
    /// answer from the reference in activation, the largest amount by which
    /// it shrank the scaled mismatch, how many present answers were found
    /// exactly from the mismatch reached, and how many do not meet the
    /// condition.
    activation_changed: f64,
    mismatch_shrunk: f64,
    finished: usize,
    not_least: usize,
    /// Problems whose scaled request is not finite (muscles without
    /// capacity), which have no answer.
    overflowed: usize,

    reference_seconds: f64,
    seconds: f64,
}

impl Found {
    fn report(&self, label: &str) {
        println!(
            "{label}: {} problems ({} answers with a muscle at 0, {} with one at 1). \
             Met directly: {}. Of these the reference met {} (largest difference {:.1e} in \
             activation, {:.1e} in shortfall), stopped within 1e-9 of {} (difference in \
             activation up to {:.1e}) and fell short of {} (by up to {:.1e}). \
             By rounds of the method of multipliers: {}. Of these the old rule stopped {} at \
             the least shortfall (largest difference from the reference in activation {:.1e}; \
             {} stopped a round apart), {} before it (the condition failing by up to {:.1e}, \
             by more than 1e-6 on {}), \
             and the old rounds ran out on {}; on those two the present answer differs from \
             the reference by up to {:.1e} in activation and shrinks the mismatch by up to \
             {:.1e}, {} were finished exactly from the mismatch reached, and {} do not meet the \
             condition. Reference {:.2} s, present routine {:.4} s.",
            self.problems,
            self.with_muscle_off,
            self.with_muscle_full,
            self.direct,
            self.reference_met,
            self.activation,
            self.shortfall,
            self.reference_stalled,
            self.activation_stalled,
            self.reference_short,
            self.mismatch_short,
            self.rounds,
            self.old_rule_right,
            self.activation_rounds,
            self.a_round_apart,
            self.stopped_early,
            self.early_failure,
            self.early_by_much,
            self.rounds_ran_out,
            self.activation_changed,
            self.mismatch_shrunk,
            self.finished,
            self.not_least,
            self.reference_seconds,
            self.seconds
        );
    }
}

/// The rounds of the method of multipliers stopped by the old rule: when
/// the request is met, or when the size of the mismatch changes by no more
/// than [`STALLED`] from one round to the next. Returns the last round's
/// result and whether the rule stopped the rounds.
fn old_rounds(matrix: &DMatrix<f64>, needed: &DVector<f64>) -> (Shared, bool) {
    let mut multiplier = DVector::zeros(needed.len());
    let mut shared = Shared {
        multipliers: DVector::zeros(needed.len()),
        activations: DVector::zeros(matrix.ncols()),
    };
    let mut last_mismatch = f64::INFINITY;
    for _ in 0..OUTER_ITERATIONS {
        let target = needed * PENALTY - &multiplier;
        let round = ClippedEquations {
            matrix,
            weight: PENALTY,
            ridge: 1.0,
            target: &target,
        };
        let Some(found) = round.solve(Some(&shared.multipliers)) else {
            return (shared, false);
        };
        shared = found;
        let mismatch = matrix * &shared.activations - needed;
        let size = mismatch.norm();
        if size <= MET || (last_mismatch - size).abs() <= STALLED {
            return (shared, true);
        }
        last_mismatch = size;
        multiplier += mismatch * PENALTY;
    }
    (shared, false)
}

/// The activations after each of the first `count` rounds of the method of
/// multipliers, without its rule for stopping.
fn rounds(matrix: &DMatrix<f64>, needed: &DVector<f64>, count: usize) -> Vec<DVector<f64>> {
    let mut multiplier = DVector::zeros(needed.len());
    let mut start = DVector::zeros(needed.len());
    let mut activations = Vec::new();
    for _ in 0..count {
        let target = needed * PENALTY - &multiplier;
        let round = ClippedEquations {
            matrix,
            weight: PENALTY,
            ridge: 1.0,
            target: &target,
        };
        let Some(found) = round.solve(Some(&start)) else {
            break;
        };
        multiplier += (matrix * &found.activations - needed) * PENALTY;
        start = found.multipliers;
        activations.push(found.activations);
    }
    activations
}

/// Solves `problem` both ways, holds the present routine's answer to the
/// conditions of the problem and the two answers to each other, and adds
/// what was seen to `found`.
fn check(problem: &Problem, label: &str, found: &mut Found) -> (LoadSharing, LoadSharing) {
    let started = std::time::Instant::now();
    let reference =
        share_load_by_coordinate_descent(&problem.capacity, &problem.passive, &problem.wanted);
    found.reference_seconds += started.elapsed().as_secs_f64();
    let started = std::time::Instant::now();
    let present = share_load(&problem.capacity, &problem.passive, &problem.wanted);
    found.seconds += started.elapsed().as_secs_f64();
    let (joints, muscles) = problem.capacity.shape();
    let label = format!("{label}, problem {} ({joints} x {muscles})", found.problems);
    found.problems += 1;
    found.with_muscle_off += usize::from(present.activations.iter().any(|a| *a == 0.0));
    found.with_muscle_full += usize::from(present.activations.iter().any(|a| *a == 1.0));

    // The answer is that of one of the two steps, on the scaled problem.
    let (matrix, needed) = problem.scaled();
    let direct = least_effort(&matrix, &needed);
    let (shared, settled) = match &direct {
        Some(shared) => (shared.clone(), true),
        None => method_of_multipliers(&matrix, &needed),
    };
    assert_eq!(present.activations, shared.activations, "{label}");
    assert_eq!(present.converged, settled, "{label}");
    assert_eq!(
        present.shortfall,
        (&problem.wanted - &problem.passive) - &problem.capacity * &present.activations,
        "{label}"
    );
    // Whichever step answered, the answer lies within the limits and is
    // `clip(Mᵀλ)` of its multipliers: the least effort for the joint forces
    // it delivers. An answer finished exactly from the mismatch of the
    // rounds is that of the muscles the least shortfall leaves free; the
    // others are at a limit their slope does not push them off.
    assert!(
        present.activations.iter().all(|a| (0.0..=1.0).contains(a)),
        "{label}: an activation outside 0 to 1"
    );
    let slopes = matrix.tr_mul(&(&matrix * &shared.activations - &needed));
    let mut held_at_a_limit = false;
    for ((&activation, pull), &slope) in shared
        .activations
        .iter()
        .zip(matrix.tr_mul(&shared.multipliers).iter())
        .zip(slopes.iter())
    {
        if activation != pull.clamp(0.0, 1.0) {
            held_at_a_limit = true;
            assert!(
                (activation == 1.0 && slope <= LEAST) || (activation == 0.0 && slope >= -LEAST),
                "{label}: activation {activation} is neither clip(Mᵀλ) nor held at a limit"
            );
        }
    }

    let mismatch = (&matrix * &present.activations - &needed).norm();
    let reference_mismatch = (&matrix * &reference.activations - &needed).norm();
    let failure = least_shortfall_failure(&matrix, &needed, &present.activations);
    let activation = (&present.activations - &reference.activations).amax();
    let shortfall = (problem.scaled_shortfall(&present.shortfall)
        - problem.scaled_shortfall(&reference.shortfall))
    .amax();
    if direct.is_some() {
        // The direct step delivers the request, so its answer is the answer.
        found.direct += 1;
        assert!(mismatch <= MET, "{label}: mismatch {mismatch:e}");
        assert!(
            failure < 1e-11,
            "{label}: least shortfall fails by {failure:e}"
        );
        if reference_mismatch <= MET {
            assert!(
                reference.converged && activation < 1e-9 && shortfall < 1e-11,
                "{label}: differs from the reference by {activation:e} in activation and \
                 {shortfall:e} in scaled shortfall"
            );
            found.reference_met += 1;
            found.activation = found.activation.max(activation);
            found.shortfall = found.shortfall.max(shortfall);
        } else if reference_mismatch <= 1e-9 {
            // The reference's rounds stalled just short of the request. A
            // muscle with little leverage is then left well short of its
            // activation, since it changes the mismatch so little.
            assert!(
                activation < 1e-6,
                "{label}: differs from the reference by {activation:e} in activation"
            );
            found.reference_stalled += 1;
            found.activation_stalled = found.activation_stalled.max(activation);
        } else {
            // The reference stopped well short of a request that can be
            // met, or ran out of rounds on the way.
            found.reference_short += 1;
            found.mismatch_short = found.mismatch_short.max(reference_mismatch);
        }
    } else {
        // The same rounds as the reference. Where the old rule stopped them
        // at the least shortfall, the answer is the old one.
        found.rounds += 1;
        let (old, old_stopped) = old_rounds(&matrix, &needed);
        let old_failure = least_shortfall_failure(&matrix, &needed, &old.activations);
        let old_mismatch = (&matrix * &old.activations - &needed).norm();
        if old_stopped && (old_mismatch <= MET || old_failure <= LEAST) {
            assert_eq!(present.activations, old.activations, "{label}");
            assert!(present.converged, "{label}");
            found.old_rule_right += 1;
            if reference.converged && activation >= 1e-10 {
                // The rule compares a change with 1e-13, and rounding can
                // decide it a round apart in the two routines. The
                // reference's answer is then the next or the last of the
                // present routine's rounds.
                let rounds = rounds(&matrix, &needed, OUTER_ITERATIONS);
                let nearest = |activations: &DVector<f64>| {
                    rounds
                        .iter()
                        .map(|round| (round - activations).amax())
                        .enumerate()
                        .min_by(|a, b| a.1.total_cmp(&b.1))
                        .unwrap_or((0, f64::INFINITY))
                };
                let (stopped, exact) = nearest(&present.activations);
                let (reference_stopped, near) = nearest(&reference.activations);
                assert!(
                    exact == 0.0 && near < 1e-10 && stopped.abs_diff(reference_stopped) == 1,
                    "{label}: differs from the reference by {activation:e} in activation; the \
                     present routine stopped at round {stopped}, the reference is {near:e} \
                     from round {reference_stopped}"
                );
                found.a_round_apart += 1;
            } else {
                assert_eq!(reference.converged, present.converged, "{label}");
            }
            found.activation_rounds = found.activation_rounds.max(activation);
        } else {
            // The old rule stopped before the least shortfall, or the old
            // rounds ran out. The present answer meets the condition for the
            // least shortfall when it says it converged, and its mismatch is
            // no larger than the old answer's or the reference's.
            if old_stopped {
                found.stopped_early += 1;
                found.early_failure = found.early_failure.max(old_failure);
                found.early_by_much += usize::from(old_failure > 1e-6);
            } else {
                found.rounds_ran_out += 1;
            }
            if !(&matrix * &present.activations - &needed)
                .iter()
                .all(|value| value.is_finite())
            {
                // Muscles without capacity, whose scaled request overflows:
                // no answer exists.
                assert!(!present.converged, "{label}");
                found.overflowed += 1;
                return (reference, present);
            }
            if present.converged {
                assert!(
                    failure <= LEAST || mismatch <= MET,
                    "{label}: converged, but the condition fails by {failure:e}"
                );
            } else {
                println!("{label}: not converged; the condition fails by {failure:e}");
                found.not_least += 1;
            }
            for (other, by) in [
                (old_mismatch, "the old rule"),
                (reference_mismatch, "the reference"),
            ] {
                assert!(
                    !other.is_finite() || mismatch <= other + 1e-12,
                    "{label}: mismatch {mismatch:e} against {other:e} by {by}"
                );
            }
            found.finished +=
                usize::from(held_at_a_limit || present.activations != old.activations);
            found.activation_changed = found.activation_changed.max(activation);
            found.mismatch_shrunk = found.mismatch_shrunk.max(reference_mismatch - mismatch);
        }
    }
    (reference, present)
}

/// `count` random problems of one kind of request, from 1 to 7 joints and
/// 2 to 45 muscles.
fn random_problems(request: Request, seed: u64, count: usize) -> Found {
    let mut numbers = Numbers(seed + request as u64);
    let mut found = Found::default();
    for _ in 0..count {
        let joints = 1 + numbers.below(7);
        let muscles = 2 + numbers.below(44);
        let problem = generated(&mut numbers, joints, muscles, request);
        check(&problem, &format!("{request:?}"), &mut found);
    }
    found.report(&format!("{request:?}"));
    found
}

#[test]
fn requests_within_strength_are_met_exactly_and_agree_with_the_reference_where_it_meets_them() {
    let found = random_problems(Request::Within, 0x5EED, 1500);
    assert_eq!(
        found.direct, found.problems,
        "a request within strength was not met"
    );
    // The cases meant to be covered are.
    assert!(found.reference_met * 10 > found.problems * 7);
    assert!(found.reference_short > 0 && found.reference_stalled > 0);
    assert!(found.with_muscle_off * 10 > found.problems * 8);
    assert!(found.with_muscle_full * 10 > found.problems * 2);
}

#[test]
fn requests_beyond_strength_get_the_least_shortfall() {
    let found = random_problems(Request::Beyond, 0x5EED, 1500);
    assert_eq!(found.direct, 0, "a request beyond strength was met");
    assert!(found.with_muscle_full * 10 > found.problems * 9);
    assert_eq!(
        found.not_least, 0,
        "a request did not get the least shortfall"
    );
    // The cases meant to be covered are: the old rule stopping early.
    assert!(found.stopped_early > 0);
}

#[test]
fn requests_at_the_edge_of_strength_are_met_exactly() {
    // At the edge the multipliers of the answer are very large or without
    // bound. The method of multipliers creeps towards them, and the
    // reference mostly stops short or runs out of rounds.
    let found = random_problems(Request::AtTheEdge, 0x5EED, 150);
    assert!(found.direct * 10 >= found.problems * 9);
    assert!(found.reference_short * 10 > found.problems);
}

#[test]
#[ignore = "ten times the random problems of the tests above; run with --ignored"]
fn many_more_random_problems_agree_with_the_reference() {
    let within = random_problems(Request::Within, 0xA11, 15_000);
    assert_eq!(within.not_least, 0);
    let beyond = random_problems(Request::Beyond, 0xA11, 15_000);
    assert_eq!(beyond.not_least, 0);
    random_problems(Request::AtTheEdge, 0xA11, 1_500);
}

#[test]
fn problems_of_the_size_of_the_whole_arm_agree_with_the_reference() {
    // Seven joints and 45 muscles throughout.
    let mut found = Found::default();
    for request in [Request::Within, Request::Beyond] {
        let mut numbers = Numbers(0x745 + request as u64);
        for _ in 0..100 {
            let problem = generated(&mut numbers, 7, 45, request);
            check(&problem, &format!("{request:?} at 7 x 45"), &mut found);
        }
    }
    found.report("7 joints and 45 muscles");
    assert_eq!((found.direct, found.rounds), (100, 100));
}

/// The problems of a recording: see the head of `whole_arm_problems.txt`.
fn recorded(text: &str) -> Vec<Problem> {
    let mut lines = text.lines().filter(|line| !line.starts_with('#'));
    let mut problems = Vec::new();
    while let Some(head) = lines.next() {
        let sizes: Vec<usize> = head
            .split_whitespace()
            .filter_map(|word| word.parse().ok())
            .collect();
        let [joints, muscles] = sizes[..] else {
            panic!("not the head of a problem: {head}");
        };
        let mut row = |length: usize| -> Vec<f64> {
            let values: Vec<f64> = lines
                .next()
                .unwrap_or_default()
                .split_whitespace()
                .filter_map(|word| word.parse().ok())
                .collect();
            assert_eq!(values.len(), length, "a line of the wrong length");
            values
        };
        let rows: Vec<f64> = (0..joints).flat_map(|_| row(muscles)).collect();
        problems.push(Problem {
            capacity: DMatrix::from_row_slice(joints, muscles, &rows),
            passive: DVector::from_vec(row(joints)),
            wanted: DVector::from_vec(row(joints)),
        });
    }
    problems
}

#[test]
fn problems_recorded_from_the_whole_arm_task_agree_with_the_reference() {
    let problems = recorded(include_str!("whole_arm_problems.txt"));
    assert_eq!(problems.len(), 12);
    let mut found = Found::default();
    for problem in &problems {
        assert_eq!(problem.capacity.shape(), (7, 45));
        check(problem, "whole arm", &mut found);
    }
    found.report("recorded from the whole-arm task");
    // The task is within the muscles' strength throughout, the reference
    // met every request, and the two agree more closely than is asked of
    // random problems.
    assert_eq!(found.reference_met, problems.len());
    assert!(found.activation < 1e-10);
}

/// Every problem of a recording named by the environment variable
/// `KENOMA_LOAD_SHARING_RECORDING`, in the format of
/// `whole_arm_problems.txt`: for checking a whole run, which is too large
/// to keep in the repository.
#[test]
#[ignore = "needs a recording; see the comment"]
fn every_problem_of_a_recording_agrees_with_the_reference() {
    let Ok(path) = std::env::var("KENOMA_LOAD_SHARING_RECORDING") else {
        panic!("set KENOMA_LOAD_SHARING_RECORDING to the recording's path");
    };
    let text = std::fs::read_to_string(&path).unwrap_or_default();
    let problems = recorded(&text);
    assert!(!problems.is_empty(), "no problems in {path}");
    let mut found = Found::default();
    for problem in &problems {
        check(problem, "recording", &mut found);
    }
    found.report(&path);
}

/// A problem of a unit test: the number of joints, the capacities row by
/// row, the passive and the wanted joint forces.
type UnitCase = (usize, &'static [f64], &'static [f64], &'static [f64]);

#[test]
fn the_cases_of_the_unit_tests_agree_with_the_reference() {
    // The problems of this module's unit tests and of the tests that mirror
    // the proofs (`tests/proved_properties.rs`).
    let cases: [UnitCase; 8] = [
        (1, &[30.0, 10.0], &[0.0], &[8.0]),
        (1, &[20.0, -15.0], &[1.0], &[6.0]),
        (1, &[20.0, 10.0], &[0.0], &[50.0]),
        (
            2,
            &[40.0, 30.0, 35.0, 0.0, 0.3, 0.2, 0.1, 0.4],
            &[0.0, 0.0],
            &[12.0, 0.15],
        ),
        (2, &[20.0, 1.0], &[0.0, 0.0], &[10.0, 1.0]),
        (2, &[20.0, 10.0, 0.0, 0.0], &[0.0, 0.0], &[8.0, 3.0]),
        (1, &[30.0, 30.0, 0.0, 10.0], &[0.0], &[19.0]),
        (1, &[18.0, 18.0, 2.5, 33.0, 9.0, 27.0], &[0.0], &[45.0]),
    ];
    let mut found = Found::default();
    for (joints, capacity, passive, wanted) in cases {
        let problem = Problem {
            capacity: DMatrix::from_row_slice(joints, capacity.len() / joints, capacity),
            passive: DVector::from_column_slice(passive),
            wanted: DVector::from_column_slice(wanted),
        };
        let (reference, present) = check(&problem, "unit case", &mut found);
        assert!(reference.converged && present.converged);
    }
    found.report("cases of the unit tests");
    assert_eq!((found.reference_met, found.rounds), (5, 3));
    assert_eq!(found.a_round_apart, 0);
}

#[test]
fn clipped_multipliers_give_the_least_effort_for_what_they_deliver() {
    // For any multipliers λ, with a = clip(Mᵀλ), and any activations y
    // within the limits:
    //     ½|y|² ≥ ½|a|² + λ·(My − Ma) + ½|y − a|².
    // So when y delivers the same joint forces as a, it has more effort, by
    // at least half the squared distance between them. (Each aᵢ is the
    // point of 0–1 nearest to mᵢ·λ, so (aᵢ − mᵢ·λ)(yᵢ − aᵢ) ≥ 0; summing
    // over the muscles gives a·(y − a) ≥ λ·M(y − a), and ½|y|² − ½|a|² =
    // a·(y − a) + ½|y − a|².)
    let mut numbers = Numbers(0xC11B);
    let (mut tightest, mut clipped) = (f64::INFINITY, 0);
    for _ in 0..2000 {
        let joints = 1 + numbers.below(7);
        let muscles = 2 + numbers.below(44);
        let matrix = DMatrix::from_fn(joints, muscles, |_, _| numbers.between(-1.0, 1.0));
        let multipliers = DVector::from_fn(joints, |_, _| numbers.between(-2.0, 2.0));
        let a = matrix.tr_mul(&multipliers).map(|pull| pull.clamp(0.0, 1.0));
        clipped += a.iter().filter(|a| **a == 0.0 || **a == 1.0).count();
        for _ in 0..10 {
            let y = DVector::from_fn(muscles, |_, _| numbers.unit());
            let slack = 0.5 * y.norm_squared()
                - 0.5 * a.norm_squared()
                - multipliers.dot(&(&matrix * (&y - &a)))
                - 0.5 * (&y - &a).norm_squared();
            assert!(slack >= -1e-12, "the inequality fails by {slack:e}");
            tightest = tightest.min(slack);
        }
    }
    assert!(
        clipped > 10_000,
        "the cases should include clipped activations"
    );
    assert!(tightest < 1.0, "the cases should come near equality");
}

#[test]
fn nearly_dependent_joints_agree_with_the_reference() {
    // Two joints whose capacities are almost proportional: the muscles can
    // hardly tell them apart, the direct step's system is almost singular
    // and the multipliers are large. Whichever step answers, the answer
    // agrees with the reference where the reference met the request.
    let mut numbers = Numbers(0xDE9);
    let mut found = Found::default();
    for exponent in [-3, -6, -9, -12, -15] {
        for _ in 0..20 {
            let muscles = 4 + numbers.below(20);
            let first = DVector::from_fn(muscles, |_, _| numbers.between(-1.0, 1.0));
            let mut capacity = DMatrix::zeros(2, muscles);
            for muscle in 0..muscles {
                capacity[(0, muscle)] = 30.0 * first[muscle];
                capacity[(1, muscle)] =
                    2.0 * first[muscle] + 10.0_f64.powi(exponent) * numbers.between(-1.0, 1.0);
            }
            let activations = DVector::from_fn(muscles, |_, _| numbers.unit());
            let problem = Problem {
                wanted: &capacity * activations * 0.5,
                passive: DVector::zeros(2),
                capacity,
            };
            check(&problem, "nearly dependent joints", &mut found);
        }
    }
    found.report("nearly dependent joints");
    assert!(found.direct > 0 && found.rounds > 0);
}

#[test]
fn problems_without_muscles_joints_or_capacity_agree_with_the_reference() {
    let cases: [(usize, usize, &[f64], &[f64]); 4] = [
        // No joints: nothing is asked, and every muscle stays off.
        (0, 3, &[], &[]),
        // No muscles, or muscles that give no joint force: the whole request
        // is left unmet. Each joint is then divided by the smallest positive
        // number, so the request is kept small enough to stay finite.
        (2, 0, &[0.0, 0.0], &[1e-300, -1e-301]),
        (1, 3, &[0.0], &[1e-300]),
        (2, 4, &[0.5, 0.0], &[0.5, 1e-301]),
    ];
    let mut found = Found::default();
    for (joints, muscles, passive, wanted) in cases {
        let problem = Problem {
            capacity: DMatrix::zeros(joints, muscles),
            passive: DVector::from_column_slice(passive),
            wanted: DVector::from_column_slice(wanted),
        };
        let (reference, present) = check(&problem, "without capacity", &mut found);
        assert!(
            reference.converged && present.converged,
            "{joints} x {muscles}"
        );
        assert!(present.activations.iter().all(|a| *a == 0.0));
        assert_eq!(present.shortfall, &problem.wanted - &problem.passive);
    }
    found.report("without muscles, joints or capacity");
    assert_eq!((found.direct, found.rounds), (1, 3));
}

#[test]
fn a_request_of_muscles_without_capacity_that_overflows_the_scaling_gets_no_activation() {
    // With no capacity anywhere each joint is divided by the smallest
    // positive number, and a request of a newton-metre becomes infinite.
    // The multipliers of the rounds are then infinite and every pull is not
    // a number: no guess may be confirmed from such pulls (the reference,
    // which has no such check, returns activations that are not numbers).
    let wanted = DVector::from_vec(vec![10.0, -0.5]);
    for muscles in [3, 0] {
        let capacity = DMatrix::zeros(2, muscles);
        let present = share_load(&capacity, &DVector::zeros(2), &wanted);
        assert!(!present.converged);
        assert!(present.activations.iter().all(|a| *a == 0.0));
        assert_eq!(present.shortfall, wanted);
        let reference = share_load_by_coordinate_descent(&capacity, &DVector::zeros(2), &wanted);
        assert!(!reference.converged && reference.activations.iter().all(|a| a.is_nan()));
    }
}

#[test]
fn numbers_that_are_not_finite_end_without_an_answer() {
    for bad in [f64::NAN, f64::INFINITY] {
        let capacity = DMatrix::from_row_slice(2, 3, &[20.0, bad, 5.0, 1.0, 2.0, -3.0]);
        let wanted = DVector::from_vec(vec![4.0, 1.0]);
        let result = share_load(&capacity, &DVector::zeros(2), &wanted);
        assert!(!result.converged);
        let result = share_load(
            &DMatrix::from_row_slice(2, 3, &[20.0, 10.0, 5.0, 1.0, 2.0, -3.0]),
            &DVector::zeros(2),
            &DVector::from_vec(vec![bad, 1.0]),
        );
        assert!(!result.converged);
    }
}
