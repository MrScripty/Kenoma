//! Tissue whose fibre force depends on speed, stepped through time: checked
//! against the one-dimensional muscle model and against the static solver.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

use std::error::Error;

use biomech::muscle::curves::{active_force_length, force_velocity};
use biomech::muscle::unit::MuscleParameters;
use biomech::tissue::element::{Brick, ElementMaterial, FibreStep};
use biomech::tissue::fibre::MuscleFibre;
use biomech::tissue::material::{FibreLaw, FibreResponse};
use biomech::tissue::newton::minimise;
use biomech::tissue::rate::{step, RateMuscleFibre};
use biomech::tissue::solid::{equilibrium, Material, NewtonOptions, Solid};
use biomech::tissue::sparse::{conjugate_gradient, Held};
use biomech::tissue::system::{NodeSpring, NodeSprings, System};
use nalgebra::Vector3;

type TestResult = Result<(), Box<dyn Error>>;

const PEAK_STRESS: f64 = 3.0e5;
const SHEAR: f64 = 3.0e3;
const BULK: f64 = 1.0e8;
/// Maximum shortening velocity, in optimal lengths per second (the
/// one-dimensional model's default).
const MAX_VELOCITY: f64 = 10.0;
const SIZE: [f64; 3] = [0.02, 0.02, 0.06];
const DIVISIONS: [usize; 3] = [2, 2, 3];

fn law(reference_norm_length: f64, max_shortening_velocity: f64) -> RateMuscleFibre {
    RateMuscleFibre {
        fibre: MuscleFibre {
            peak_stress: PEAK_STRESS,
            reference_norm_length,
            passive_strain_at_peak: 0.6,
            velocity_multiplier: 1.0,
        },
        max_shortening_velocity,
    }
}

/// A block of muscle 20 × 20 × 60 mm with fibres along z.
struct Block {
    solid: Solid,
}

impl Block {
    fn new(law: RateMuscleFibre) -> Result<Self, Box<dyn Error>> {
        let material = Material {
            shear_modulus: SHEAR,
            bulk_modulus: BULK,
            fibre_law: Some(Box::new(law)),
        };
        let solid = Solid::block(
            Vector3::zeros(),
            Vector3::new(SIZE[0], SIZE[1], SIZE[2]),
            DIVISIONS,
            material,
            Vector3::z(),
        )?;
        Ok(Self { solid })
    }

    fn node(i: usize, j: usize, k: usize) -> usize {
        let [nx, ny, _] = DIVISIONS;
        i + (nx + 1) * (j + (ny + 1) * k)
    }

    fn top() -> Vec<usize> {
        let [nx, ny, nz] = DIVISIONS;
        let mut nodes = Vec::new();
        for j in 0..=ny {
            for i in 0..=nx {
                nodes.push(Self::node(i, j, nz));
            }
        }
        nodes
    }

    /// Rollers on the three faces through the origin; with `top_held`, the
    /// top face is held along z as well.
    fn rollers(&self, top_held: bool) -> Vec<Held> {
        self.solid
            .reference()
            .iter()
            .map(|p| {
                [
                    p.x == 0.0,
                    p.y == 0.0,
                    p.z == 0.0 || (top_held && p.z == SIZE[2]),
                ]
            })
            .collect()
    }

    fn area() -> f64 {
        SIZE[0] * SIZE[1]
    }

    /// The reference shape stretched to `stretch` along z at constant volume.
    fn stretched(&self, stretch: f64) -> Vec<Vector3<f64>> {
        let side = stretch.powf(-0.5);
        self.solid
            .reference()
            .iter()
            .map(|p| Vector3::new(side * p.x, side * p.y, stretch * p.z))
            .collect()
    }

    /// Share of the top face's area that belongs to each of its nodes.
    fn top_shares() -> Vec<(usize, f64)> {
        let [nx, ny, nz] = DIVISIONS;
        let mut shares = vec![0.0; (nx + 1) * (ny + 1)];
        for j in 0..ny {
            for i in 0..nx {
                for (di, dj) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                    shares[(i + di) + (nx + 1) * (j + dj)] += 0.25 / (nx * ny) as f64;
                }
            }
        }
        shares
            .into_iter()
            .enumerate()
            .map(|(slot, share)| (Self::node(slot % (nx + 1), slot / (nx + 1), nz), share))
            .collect()
    }
}

fn options(force_tolerance: f64) -> NewtonOptions {
    NewtonOptions {
        force_tolerance,
        max_iterations: 60,
        linear_tolerance: 1e-10,
        max_linear_iterations: 20_000,
    }
}

/// Force of the one-dimensional model with the block's parameters at fibre
/// stretch `stretch` (of optimal length), normalised velocity `velocity` and
/// `activation`, plus the ground substance's μ(λ − λ⁻²) × area.
fn one_dimensional_force(
    stretch: f64,
    velocity: f64,
    activation: f64,
    max_velocity: f64,
) -> Result<f64, Box<dyn Error>> {
    // A short, effectively rigid tendon makes the unit's length the fibre
    // length plus a constant.
    let slack = 0.01;
    let mut unit = MuscleParameters::new(PEAK_STRESS * Block::area(), SIZE[2], slack, 0.0);
    unit.max_contraction_velocity = max_velocity;
    let state = unit.rigid_tendon(
        slack + stretch * SIZE[2],
        velocity * max_velocity * SIZE[2],
        activation,
    )?;
    Ok(state.tendon_force + Block::area() * SHEAR * (stretch - stretch.powi(-2)))
}

#[test]
fn the_step_tangent_of_an_element_includes_the_velocity_term() -> TestResult {
    // Finite differences of one brick evaluated over a time step: the
    // gradient is the derivative of the step's energy and the Hessian the
    // derivative of the gradient (both within 1e-5 of their norms), for a
    // step that shortens the fibres at about a fifth of the maximum
    // velocity. The Hessian must differ from the static one by the velocity
    // term, which at a 10 ms step is more than a tenth of it in norm.
    let law = law(0.9, MAX_VELOCITY);
    let brick = Brick::axis_aligned(&Vector3::new(0.01, 0.012, 0.008))?;
    let material = ElementMaterial {
        shear_modulus: SHEAR,
        bulk_modulus: 1.0e6,
        fibre: Some((Vector3::new(0.0, 0.6, 0.8), &law, 0.8)),
    };
    let mut x = [Vector3::zeros(); 8];
    for (n, point) in x.iter_mut().enumerate() {
        let corner = Vector3::new(
            (n & 1) as f64 * 0.01,
            ((n >> 1) & 1) as f64 * 0.012,
            ((n >> 2) & 1) as f64 * 0.008,
        );
        let wobble = Vector3::new(
            (n as f64 * 1.7).sin(),
            (n as f64 * 2.3).cos(),
            (n as f64 * 0.9).sin(),
        ) * 1.0e-4;
        *point = Vector3::new(1.02 * corner.x, 1.01 * corner.y, 0.97 * corner.z) + wobble;
    }
    let previous = [1.0; 8];
    let time_step = 0.01;
    let step = FibreStep {
        previous_stretch: &previous,
        time_step,
    };
    let evaluate = |x: &[Vector3<f64>; 8]| brick.evaluate_over_step(x, &material, Some(&step));
    let exact = evaluate(&x)?;
    // The fibres have shortened by roughly 2% in 10 ms.
    let velocity = law.norm_velocity(exact.fibre_stretch, 1.0, time_step);
    assert!(velocity < -0.05 && velocity > -0.5, "velocity {velocity}");
    let h = 1e-8;
    for index in 0..24 {
        let (mut plus, mut minus) = (x, x);
        plus[index / 3][index % 3] += h;
        minus[index / 3][index % 3] -= h;
        let (high, low) = (evaluate(&plus)?, evaluate(&minus)?);
        let slope = (high.energy - low.energy) / (2.0 * h);
        assert!(
            (slope - exact.gradient[index]).abs() < 1e-5 * exact.gradient.norm(),
            "dof {index}: energy slope {slope}, gradient {}",
            exact.gradient[index]
        );
        let column = (high.gradient - low.gradient) / (2.0 * h);
        for row in 0..24 {
            assert!(
                (column[row] - exact.hessian[(row, index)]).abs() < 1e-5 * exact.hessian.norm(),
                "K[{row}][{index}]: gradient slope {}, Hessian {}",
                column[row],
                exact.hessian[(row, index)]
            );
        }
    }
    let held_still = brick.evaluate(&x, &material)?;
    let difference = (exact.hessian - held_still.hessian).norm() / held_still.hessian.norm();
    assert!(
        difference > 0.1,
        "velocity term is {difference} of the static Hessian"
    );
    Ok(())
}

#[test]
fn a_block_moved_at_constant_speed_pulls_like_the_one_dimensional_model() -> TestResult {
    // A uniform block with fibres along z, cross-section 4 cm², peak stress
    // 300 kPa and reference length equal to optimal length is a muscle of
    // maximum isometric force 120 N. Its far end is moved at constant speed
    // in steps of 10 ms; at the second and third steps the pull on that end
    // must equal the one-dimensional model's force at the same length,
    // speed and activation (plus the ground substance's small share) within
    // 0.5% of the maximum isometric force. Covered: shortening and
    // lengthening at 2% to 60% of the maximum velocity, starting below, at
    // and above optimal length (rising side, plateau and falling side of
    // the force–length curve), at full and half activation.
    //
    // The first step is not compared. In it the activation jumps from 0 to
    // 1, the pressure that balances the new fibre stress squeezes the
    // (slightly compressible) tissue by about a part in a thousand, and the
    // fibre stretch, which is measured with the volume change taken out,
    // moves by a third of that within the step: a spurious fibre velocity
    // of a few thousandths of the maximum, worth up to 1% of the force. It
    // is an artefact of switching activation on within one step, bounded by
    // (fibre stress / bulk modulus) / (3 Δt v_max), and absent thereafter.
    let block = Block::new(law(1.0, MAX_VELOCITY))?;
    let held = block.rollers(true);
    let loads = vec![Vector3::zeros(); block.solid.node_count()];
    let time_step = 0.01;
    let mut worst: f64 = 0.0;
    let mut most_iterations = 0;
    for start in [0.8, 1.0, 1.2] {
        for velocity in [-0.6, -0.3, -0.1, -0.02, 0.02, 0.1, 0.3, 0.6] {
            for activation in [1.0, 0.5] {
                // Begin at rest in the passive equilibrium at the starting length.
                let mut x = block.stretched(start);
                let report =
                    equilibrium(&block.solid, &mut x, &held, &loads, &[0.0], &options(1e-8))?;
                assert!(report.converged, "{report:?}");
                let mut stretch: f64 = start;
                for count in 0..3 {
                    let history = block.solid.fibre_history(&x, time_step)?;
                    let next = stretch + velocity * MAX_VELOCITY * time_step;
                    // First guess: the previous shape drawn out to the new
                    // length at constant volume.
                    let (along, across) = (next / stretch, (stretch / next).sqrt());
                    for p in &mut x {
                        *p = Vector3::new(across * p.x, across * p.y, along * p.z);
                    }
                    stretch = next;
                    let report = step(
                        &block.solid,
                        &history,
                        &mut x,
                        &held,
                        &loads,
                        &[activation],
                        &options(1e-8),
                    )?;
                    assert!(
                        report.converged,
                        "start {start}, velocity {velocity}, activation {activation}: {report:?}"
                    );
                    most_iterations = most_iterations.max(report.iterations);
                    let state =
                        block
                            .solid
                            .assemble_over_step(&x, &[activation], &history, None)?;
                    let pull: f64 = Block::top().iter().map(|&n| state.gradient[n].z).sum();
                    let expected =
                        one_dimensional_force(stretch, velocity, activation, MAX_VELOCITY)?;
                    let difference = (pull - expected).abs() / (PEAK_STRESS * Block::area());
                    if count == 0 {
                        // Within 1.5% even with the activation jump.
                        assert!(difference < 1.5e-2, "first step differs by {difference}");
                    } else {
                        worst = worst.max(difference);
                    }
                }
            }
        }
    }
    assert!(
        worst < 5e-3,
        "largest difference {worst} of the maximum isometric force"
    );
    // Each step is a handful of Newton iterations.
    assert!(most_iterations <= 8, "{most_iterations} iterations");
    Ok(())
}

/// Whether the stiffness of the block, in shape `x` over the step that
/// began in the same shape, is positive definite on the free coordinates:
/// conjugate gradients on an arbitrary right-hand side meet no direction of
/// negative curvature.
fn step_stiffness_is_positive(
    block: &Block,
    x: &[Vector3<f64>],
    activation: f64,
    time_step: f64,
) -> Result<bool, Box<dyn Error>> {
    let history = block.solid.fibre_history(x, time_step)?;
    let mut stiffness = block.solid.stiffness_pattern();
    block
        .solid
        .assemble_over_step(x, &[activation], &history, Some(&mut stiffness))?;
    let held = block.rollers(true);
    let rhs: Vec<Vector3<f64>> = (0..x.len())
        .map(|n| {
            let n = n as f64;
            Vector3::new((1.3 * n).sin(), (2.1 * n).cos(), (0.7 * n).sin())
        })
        .collect();
    let (_, report) = conjugate_gradient(&stiffness, &rhs, &held, 1e-12, 5_000);
    Ok(!report.truncated)
}

/// The longest step for which [`step_stiffness_is_positive`] holds, by bisection.
fn longest_stable_step(
    block: &Block,
    x: &[Vector3<f64>],
    activation: f64,
) -> Result<f64, Box<dyn Error>> {
    let (mut low, mut high) = (1e-4, 10.0);
    assert!(step_stiffness_is_positive(block, x, activation, low)?);
    assert!(!step_stiffness_is_positive(block, x, activation, high)?);
    for _ in 0..30 {
        let middle = (low * high).sqrt();
        if step_stiffness_is_positive(block, x, activation, middle)? {
            low = middle;
        } else {
            high = middle;
        }
    }
    Ok(low)
}

#[test]
fn a_stretched_active_block_stays_uniform_under_time_stepping() -> TestResult {
    // Issue I7: a uniform block held at 1.3 times optimal length and fully
    // activated. Statically the uniform state is not a minimum (the active
    // fibres are on the falling side of the force–length curve and have
    // negative stiffness); stepped through time with the force–velocity
    // term it is.
    let stretch = 1.3;
    let law = law(1.0, MAX_VELOCITY);
    let block = Block::new(law)?;
    let held = block.rollers(true);
    let loads = vec![Vector3::zeros(); block.solid.node_count()];
    // Passive equilibrium at the stretched length: uniform.
    let mut x = block.stretched(stretch);
    let report = equilibrium(&block.solid, &mut x, &held, &loads, &[0.0], &options(1e-8))?;
    assert!(report.converged, "{report:?}");

    // The static stiffness of the activated block in this shape has
    // negative curvature.
    let mut stiffness = block.solid.stiffness_pattern();
    block.solid.assemble(&x, &[1.0], Some(&mut stiffness))?;
    let rhs: Vec<Vector3<f64>> = (0..x.len())
        .map(|n| Vector3::new((1.3 * n as f64).sin(), 0.3, (0.7 * n as f64).cos()))
        .collect();
    assert!(
        conjugate_gradient(&stiffness, &rhs, &held, 1e-12, 5_000)
            .1
            .truncated
    );

    // Twenty steps of 10 ms at full activation. Every step converges; after
    // the first (in which the activation jumps from 0 to 1 and the starting
    // shape is far from balance) every iteration uses the exact stiffness,
    // with no positive-stiffness fallback; the fibre stretch stays the same
    // at every Gauss point to 1e-9; and once the tissue has settled the
    // pull is the one-dimensional model's isometric force at this length
    // within 0.3% of the maximum isometric force.
    let time_step = 0.01;
    let mut pull = 0.0;
    for count in 0..20 {
        let history = block.solid.fibre_history(&x, time_step)?;
        let report = step(
            &block.solid,
            &history,
            &mut x,
            &held,
            &loads,
            &[1.0],
            &options(1e-8),
        )?;
        assert!(report.converged, "step {count}: {report:?}");
        assert!(
            count == 0 || report.positive_steps == 0,
            "step {count}: {report:?}"
        );
        let after = block.solid.fibre_history(&x, time_step)?;
        let stretches: Vec<f64> = after.stretches().iter().flatten().copied().collect();
        let (low, high) = stretches
            .iter()
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), &s| {
                (low.min(s), high.max(s))
            });
        assert!(
            high - low < 1e-9,
            "fibre stretch ranges over {}",
            high - low
        );
        let state = block.solid.assemble_over_step(&x, &[1.0], &history, None)?;
        pull = Block::top().iter().map(|&n| state.gradient[n].z).sum();
    }
    let expected = one_dimensional_force(stretch, 0.0, 1.0, MAX_VELOCITY)?;
    assert!(
        (pull - expected).abs() < 3e-3 * PEAK_STRESS * Block::area(),
        "pull {pull} N, one-dimensional model {expected} N"
    );

    // The largest stable step. For the fibres alone it is
    // a f_act f_v' / (v_max · −(a f_act' + f_pas')) (`critical_time_step`):
    // 0.114 s here. The block's own limit, found by bisection on whether its
    // step stiffness is positive definite, is the same to within 10% (the
    // stresses already in the tissue and the ground substance change the
    // stiffness a little either way).
    let Some(fibre_limit) = law.critical_time_step(stretch, 0.0, 1.0) else {
        panic!("no limit on the falling side");
    };
    let block_limit = longest_stable_step(&block, &x, 1.0)?;
    assert!(
        (0.9..1.1).contains(&(block_limit / fibre_limit)),
        "block {block_limit} s, fibres {fibre_limit} s"
    );
    assert!(
        (0.1..0.13).contains(&fibre_limit),
        "fibre limit {fibre_limit} s"
    );
    // It is inversely proportional to the maximum shortening velocity ...
    let faster = Block::new(self::law(1.0, 2.0 * MAX_VELOCITY))?;
    let faster_limit = longest_stable_step(&faster, &x, 1.0)?;
    assert!(
        (faster_limit / block_limit - 0.5).abs() < 0.02,
        "limit {faster_limit} s at twice the velocity, {block_limit} s before"
    );
    // ... and follows the fibre formula as the activation changes: at half
    // activation the passive fibres carry more of the stiffness and the
    // limit is four times longer. (Measured in the shape the block settles
    // into at that activation; away from balance the stiffness says
    // nothing about the step.)
    let Some(half_fibre_limit) = law.critical_time_step(stretch, 0.0, 0.5) else {
        panic!("no limit on the falling side at half activation");
    };
    assert!(half_fibre_limit > 3.0 * fibre_limit);
    let mut half = block.stretched(stretch);
    let report = equilibrium(
        &block.solid,
        &mut half,
        &held,
        &loads,
        &[0.0],
        &options(1e-8),
    )?;
    assert!(report.converged, "{report:?}");
    for _ in 0..20 {
        let history = block.solid.fibre_history(&half, time_step)?;
        let report = step(
            &block.solid,
            &history,
            &mut half,
            &held,
            &loads,
            &[0.5],
            &options(1e-8),
        )?;
        assert!(report.converged, "{report:?}");
    }
    let half_limit = longest_stable_step(&block, &half, 0.5)?;
    // There the fibres' static tangent is only slightly negative (about
    // −40 kPa), so the ground substance's own stiffness (3μ = 9 kPa) counts
    // for more: the block's limit is up to 25% longer than the fibres'.
    assert!(
        (1.0..1.25).contains(&(half_limit / half_fibre_limit)),
        "block {half_limit} s, fibres {half_fibre_limit} s at half activation"
    );
    Ok(())
}

/// Springs along z on the top face of the block, of total stiffness
/// `stiffness` N/m, shared among the nodes by area, unstretched in the
/// reference shape.
fn top_springs(block: &Block, stiffness: f64) -> NodeSprings {
    NodeSprings {
        springs: Block::top_shares()
            .into_iter()
            .map(|(node, share)| NodeSpring {
                node,
                anchor: block.solid.reference()[node],
                stiffness: Vector3::new(0.0, 0.0, stiffness * share),
            })
            .collect(),
    }
}

#[test]
fn a_block_released_against_a_spring_settles_where_the_static_solver_puts_it() -> TestResult {
    // The block (fibres at 0.85 of optimal length in the reference shape,
    // on the rising side, where the static problem is well posed) pulls on
    // a spring of 16 kN/m attached to its free end. Activated fully at time
    // zero and stepped at 10 ms for 0.6 s, it must come to rest in the shape
    // the static solver finds for the same problem, within 0.1 µm at every
    // node; and it must take its time: after the first step it has covered
    // less than 60% of the way.
    let block = Block::new(law(0.85, MAX_VELOCITY))?;
    let springs = top_springs(&block, 1.6e4);
    let held = block.rollers(false);
    let loads = vec![Vector3::zeros(); block.solid.node_count()];
    let activations = [1.0];
    let top_height = |x: &[Vector3<f64>]| -> f64 {
        Block::top_shares()
            .iter()
            .map(|&(node, share)| x[node].z * share)
            .sum()
    };

    let mut settled = block.solid.reference().to_vec();
    let mut system = System::new();
    system.add_body(&block.solid, &activations, None);
    system.add_term(&springs);
    let report = minimise(&system, &mut settled, &held, &loads, &options(1e-9))?;
    assert!(report.converged, "{report:?}");
    let shortening = SIZE[2] - top_height(&settled);
    assert!(
        shortening > 0.003 && shortening < 0.01,
        "static shortening {shortening} m"
    );

    let time_step = 0.01;
    let mut x = block.solid.reference().to_vec();
    let mut after_first_step = 0.0;
    for count in 0..60 {
        let history = block.solid.fibre_history(&x, time_step)?;
        let mut system = System::new();
        system.add_body(&block.solid, &activations, Some(&history));
        system.add_term(&springs);
        let report = minimise(&system, &mut x, &held, &loads, &options(1e-9))?;
        assert!(report.converged, "step {count}: {report:?}");
        if count == 0 {
            after_first_step = SIZE[2] - top_height(&x);
        }
    }
    assert!(
        after_first_step > 0.0 && after_first_step < 0.6 * shortening,
        "first step covered {after_first_step} m of {shortening} m"
    );
    let apart = x
        .iter()
        .zip(&settled)
        .map(|(a, b)| (a - b).norm())
        .fold(0.0, f64::max);
    assert!(
        apart < 1e-7,
        "stepped and static shapes differ by {apart} m"
    );

    // One very long step is the static solve: with a step of 10⁷ s from the
    // reference shape the fibre velocity is negligible, and the shape is
    // the static one within 1 nm.
    let mut x = block.solid.reference().to_vec();
    let history = block.solid.fibre_history(&x, 1e7)?;
    let mut system = System::new();
    system.add_body(&block.solid, &activations, Some(&history));
    system.add_term(&springs);
    let report = minimise(&system, &mut x, &held, &loads, &options(1e-9))?;
    assert!(report.converged, "{report:?}");
    let apart = x
        .iter()
        .zip(&settled)
        .map(|(a, b)| (a - b).norm())
        .fold(0.0, f64::max);
    assert!(
        apart < 1e-9,
        "long step and static shapes differ by {apart} m"
    );
    Ok(())
}

/// The rate-dependent law with the velocity term left out of its tangent:
/// the stress is right, the stiffness is not its derivative.
struct WithoutVelocityTangent(RateMuscleFibre);

impl FibreLaw for WithoutVelocityTangent {
    fn response(&self, stretch: f64, activation: f64) -> FibreResponse {
        self.0.response(stretch, activation)
    }

    fn response_over_step(
        &self,
        stretch: f64,
        activation: f64,
        previous_stretch: f64,
        time_step: f64,
    ) -> FibreResponse {
        let exact = self
            .0
            .response_over_step(stretch, activation, previous_stretch, time_step);
        let fibre = &self.0.fibre;
        let velocity = self.0.norm_velocity(stretch, previous_stretch, time_step);
        let velocity_term = fibre.peak_stress
            * fibre.reference_norm_length
            * activation
            * active_force_length(stretch * fibre.reference_norm_length).0
            * force_velocity(velocity).1
            / (time_step * self.0.max_shortening_velocity);
        FibreResponse {
            stiffness: exact.stiffness - velocity_term,
            ..exact
        }
    }
}

/// Unbalanced force after 0, 1, 2 … Newton iterations of one 10 ms step in
/// which a block starting at rest at 0.8 of optimal length, fully active,
/// is shortened at a tenth of the maximum velocity.
fn residuals_of_a_step(block: &Block) -> Result<Vec<f64>, Box<dyn Error>> {
    let held = block.rollers(true);
    let loads = vec![Vector3::zeros(); block.solid.node_count()];
    let (start, next) = (0.8, 0.79);
    let mut rest = block.stretched(start);
    let report = equilibrium(
        &block.solid,
        &mut rest,
        &held,
        &loads,
        &[0.0],
        &options(1e-9),
    )?;
    assert!(report.converged, "{report:?}");
    let history = block.solid.fibre_history(&rest, 0.01)?;
    let mut residuals = Vec::new();
    for iterations in 0..25 {
        let mut x = rest.clone();
        for p in &mut x {
            p.z *= next / start;
        }
        let report = step(
            &block.solid,
            &history,
            &mut x,
            &held,
            &loads,
            &[1.0],
            &NewtonOptions {
                force_tolerance: 0.0,
                max_iterations: iterations,
                linear_tolerance: 1e-12,
                max_linear_iterations: 20_000,
            },
        )?;
        residuals.push(report.residual);
    }
    Ok(residuals)
}

#[test]
fn a_time_step_converges_quadratically_because_the_tangent_has_the_velocity_term() -> TestResult {
    // Stopping the solve after 0, 1, 2 … iterations gives the unbalanced
    // force after each. With the exact tangent the error is squared at every
    // iteration: the order estimated from the first three residuals,
    // ln(r₂/r₁) / ln(r₁/r₀), must exceed 1.8, and three iterations must
    // take the force below 1e-10 of where it started. With the velocity
    // term left out of the tangent (stress unchanged) the same step creeps:
    // after ten iterations the force is still above 1e-8 of where it
    // started.
    let residuals = residuals_of_a_step(&Block::new(law(1.0, MAX_VELOCITY))?)?;
    let order = (residuals[2] / residuals[1]).ln() / (residuals[1] / residuals[0]).ln();
    assert!(order > 1.8, "order {order}; residuals {residuals:?}");
    assert!(
        residuals[3] < 1e-10 * residuals[0],
        "residuals {residuals:?}"
    );

    let material = Material {
        shear_modulus: SHEAR,
        bulk_modulus: BULK,
        fibre_law: Some(Box::new(WithoutVelocityTangent(law(1.0, MAX_VELOCITY)))),
    };
    let inexact = Block {
        solid: Solid::block(
            Vector3::zeros(),
            Vector3::new(SIZE[0], SIZE[1], SIZE[2]),
            DIVISIONS,
            material,
            Vector3::z(),
        )?,
    };
    let slow = residuals_of_a_step(&inexact)?;
    assert!(slow[10] > 1e-8 * slow[0], "residuals {slow:?}");
    Ok(())
}

#[test]
fn an_unusable_time_step_is_a_typed_error() -> TestResult {
    let block = Block::new(law(1.0, MAX_VELOCITY))?;
    let x = block.solid.reference().to_vec();
    for time_step in [0.0, -0.01, f64::NAN, f64::INFINITY] {
        assert_eq!(
            block.solid.fibre_history(&x, time_step).err(),
            Some(biomech::tissue::solid::SolidError::InvalidTimeStep)
        );
    }
    assert!(block.solid.fibre_history(&x[1..], 0.01).is_err());
    let history = block.solid.fibre_history(&x, 0.01)?;
    assert_eq!(history.time_step(), 0.01);
    assert!(history
        .stretches()
        .iter()
        .flatten()
        .all(|&stretch| (stretch - 1.0).abs() < 1e-12));
    Ok(())
}

/// Muscle fibres whose energy is one eight-point rule over the whole
/// stretch from the reference length, as `MuscleFibre` had it before its
/// energy was made consistent with its stress.
struct OneRuleEnergy(MuscleFibre);

impl FibreLaw for OneRuleEnergy {
    fn response(&self, stretch: f64, activation: f64) -> FibreResponse {
        // Nodes and weights of the eight-point Gauss–Legendre rule.
        const GAUSS: [(f64, f64); 4] = [
            (0.183_434_642_495_649_8, 0.362_683_783_378_362),
            (0.525_532_409_916_329, 0.313_706_645_877_887_3),
            (0.796_666_477_413_626_7, 0.222_381_034_453_374_48),
            (0.960_289_856_497_536_3, 0.101_228_536_290_376_26),
        ];
        let exact = self.0.response(stretch, activation);
        let (centre, half) = (0.5 * (stretch + 1.0), 0.5 * (stretch - 1.0));
        let mut energy = 0.0;
        for (node, weight) in GAUSS {
            for sign in [-1.0, 1.0] {
                energy += weight
                    * self
                        .0
                        .response(centre + sign * half * node, activation)
                        .stress;
            }
        }
        FibreResponse {
            energy: energy * half,
            ..exact
        }
    }
}

/// A block of 4 × 2 × 2 bricks of fully active muscle (40 × 20 × 20 mm,
/// fibres along x, reference at optimal length) fixed at one end and
/// lifting `weight` newtons hung on the other. Returns the solver's report
/// and the mean fibre stretch.
fn lift(
    law: Box<dyn FibreLaw + Send + Sync>,
    weight: f64,
    max_iterations: usize,
) -> Result<(biomech::tissue::solid::NewtonReport, f64), Box<dyn Error>> {
    let material = Material {
        shear_modulus: SHEAR,
        bulk_modulus: BULK,
        fibre_law: Some(law),
    };
    let size = Vector3::new(0.04, 0.02, 0.02);
    let solid = Solid::block(Vector3::zeros(), size, [4, 2, 2], material, Vector3::x())?;
    let held: Vec<Held> = solid.reference().iter().map(|p| [p.x == 0.0; 3]).collect();
    // The weight pulls the far face along +x, shared by area.
    let mut loads = vec![Vector3::zeros(); solid.node_count()];
    let far: Vec<usize> = (0..solid.node_count())
        .filter(|&node| solid.reference()[node].x == size.x)
        .collect();
    for &node in &far {
        let p = solid.reference()[node];
        let edge = |value: f64, length: f64| {
            if value == 0.0 || value == length {
                0.5
            } else {
                1.0
            }
        };
        loads[node].x = weight * edge(p.y, size.y) * edge(p.z, size.z) / 4.0;
    }
    let mut x = solid.reference().to_vec();
    let mut report = None;
    // The activation is brought up in ten steps so that each solve starts
    // near its answer.
    for stage in 1..=10 {
        report = Some(equilibrium(
            &solid,
            &mut x,
            &held,
            &loads,
            &[f64::from(stage) / 10.0],
            &NewtonOptions {
                max_iterations,
                ..options(1e-9)
            },
        )?);
    }
    let length = far.iter().map(|&node| x[node].x).sum::<f64>() / far.len() as f64;
    Ok((report.ok_or("no stage was run")?, length / size.x))
}

#[test]
fn a_block_lifting_a_light_weight_reaches_balance_at_short_fibre_lengths() -> TestResult {
    // Reported stall: a 4 × 2 × 2 block of fully active muscle lifting a
    // weight below about 4 N shortens its fibres below 0.52 of optimal
    // length, and the equilibrium search stopped with 2e-5 to 5e-3 N out of
    // balance. The cause was the fibre energy: one eight-point rule over the
    // whole stretch from the reference length, whose derivative differs
    // from the stress by 5e-4 of the peak stress between 0.45 and 0.52 of
    // optimal length and by 1.6% below 0.45, so that the line search (which
    // compares energies) refused the steps the forces asked for.
    //
    // With the energy consistent with the stress, weights of 8, 3 and 1 N
    // are balanced to 1e-9 N in at most 8 iterations of the last stage, at
    // fibre lengths of 0.52, 0.49 and 0.47 of optimal length. With the old
    // energy (reproduced here around the same stress) the 3 N case is still
    // more than 1e-5 N out of balance after 15 iterations.
    let fibre = MuscleFibre {
        peak_stress: PEAK_STRESS,
        reference_norm_length: 1.0,
        passive_strain_at_peak: 0.6,
        velocity_multiplier: 1.0,
    };
    for (weight, expected) in [(8.0, 0.52), (3.0, 0.49), (1.0, 0.47)] {
        let (report, stretch) = lift(Box::new(fibre), weight, 60)?;
        assert!(
            report.converged && report.iterations <= 8,
            "{weight} N: {report:?}"
        );
        assert!(
            (stretch - expected).abs() < 0.01,
            "{weight} N: fibres at {stretch} of optimal length"
        );
    }
    let (report, stretch) = lift(Box::new(OneRuleEnergy(fibre)), 3.0, 15)?;
    assert!(
        !report.converged && report.residual > 1e-5,
        "the old energy no longer stalls: {report:?}"
    );
    assert!(stretch < 0.52);
    Ok(())
}
