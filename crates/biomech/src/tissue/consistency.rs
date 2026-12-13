//! Round SOLVE3: a diagnostic of whether the search's three quantities agree
//! with each other in the arm's own shapes: the forces with the energy's
//! derivative, and the stiffness with the forces' derivative, along the
//! step each Newton iteration takes. It changes no result; it is run only
//! when `KENOMA_CONSISTENCY` names a file, on the CPU back end, and each
//! check costs several evaluations.
//!
//! Newton's method converges quadratically near a balance only when the
//! stiffness is the forces' derivative, and a line search on the potential
//! can accept a step only when the slope it is given is the potential's
//! (`nocedal-wright-2006` chapters 3 and 11; Dennis & Schnabel's
//! derivative checks, `dennis-schnabel-1996` section 4.3 and appendix A).
//! Central differences along the step `d`:
//!
//! - slope: `(Π(x + εd) − Π(x − εd)) / 2ε` against `rᵀd`;
//! - curvature: `(r(x + εd) − r(x − εd))ᵀd / 2ε` against `dᵀKd`, and the
//!   vector `(r(x + εd) − r(x − εd)) / 2ε` against `Kd`;
//!
//! for the whole system as the search sees it, and for each part (each
//! body's bricks, each term) alone, so that a part whose derivatives do not
//! match its energy shows itself. Two lengths `ε` (a largest move of 1 and
//! 0.1 µm) separate rounding, which grows as `ε` falls, from a kink in the
//! energy, which does not shrink as `ε` falls.

use std::io::Write as _;
use std::sync::Mutex;

use nalgebra::Vector3;

use super::sparse::{BlockMatrix, Held};
use super::system::System;

/// Largest moves of a node along the step at which the differences are
/// taken, in metres.
const MOVES: [f64; 2] = [1e-6, 1e-7];

/// Where the records go, and how many checks are still to be made.
struct Sink {
    file: std::fs::File,
    left: usize,
    every: usize,
    skip: usize,
    seen: usize,
}

static SINK: Mutex<Option<Sink>> = Mutex::new(None);

fn sink() -> std::sync::MutexGuard<'static, Option<Sink>> {
    let mut guard = SINK.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    if guard.is_none() {
        if let Ok(path) = std::env::var("KENOMA_CONSISTENCY") {
            let left = std::env::var("KENOMA_CONSISTENCY_CHECKS")
                .ok()
                .and_then(|text| text.parse().ok())
                .unwrap_or(400);
            let every = std::env::var("KENOMA_CONSISTENCY_EVERY")
                .ok()
                .and_then(|text| text.parse().ok())
                .unwrap_or(1)
                .max(1);
            let skip = std::env::var("KENOMA_CONSISTENCY_SKIP")
                .ok()
                .and_then(|text| text.parse().ok())
                .unwrap_or(0);
            if let Ok(file) = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(path)
            {
                *guard = Some(Sink {
                    file,
                    left,
                    every,
                    skip,
                    seen: 0,
                });
            }
        }
    }
    guard
}

/// Whether this iteration is to be checked (`KENOMA_CONSISTENCY`).
pub(super) fn wanted() -> bool {
    if std::env::var_os("KENOMA_CONSISTENCY").is_none() {
        return false;
    }
    let mut guard = sink();
    let Some(sink) = guard.as_mut() else {
        return false;
    };
    sink.seen += 1;
    if sink.seen <= sink.skip || sink.left == 0 || (sink.seen - 1) % sink.every != 0 {
        return false;
    }
    sink.left -= 1;
    true
}

/// The free coordinates' dot product.
fn dot(a: &[Vector3<f64>], b: &[Vector3<f64>]) -> f64 {
    a.iter().zip(b).map(|(a, b)| a.dot(b)).sum()
}

/// One check along the step of one iteration: `x` the shape, `step` the
/// step as the line search takes it (tied nodes placed), `unplaced` the
/// same before the tied nodes were placed, `stiffness` the matrix the
/// search assembled at `x` (exact, without its shift), `loads` and `held`
/// the search's (carried, tied nodes held). `label` heads each line.
#[allow(clippy::too_many_arguments)]
pub(super) fn check(
    system: &System<'_>,
    x: &[Vector3<f64>],
    step: &[Vector3<f64>],
    unplaced: &[Vector3<f64>],
    stiffness: &BlockMatrix,
    loads: &[Vector3<f64>],
    held: &[Held],
    label: &str,
) {
    let mut lines = Vec::new();
    // Once: which nodes are held only by nearly empty bricks.
    static CENSUS: std::sync::Once = std::sync::Once::new();
    CENSUS.call_once(|| {
        for line in system.node_census(&[1682, 2031, 2121, 2122, 2123, 2124, 2125, 2137, 2235]) {
            lines.push(format!("{label},{line}"));
        }
    });
    let free = |gradient: &[Vector3<f64>]| -> Vec<Vector3<f64>> {
        gradient
            .iter()
            .zip(loads)
            .zip(held)
            .map(|((g, load), flags)| {
                let mut r = g - load;
                for axis in 0..3 {
                    if flags[axis] {
                        r[axis] = 0.0;
                    }
                }
                r
            })
            .collect()
    };
    let potential = |energy: f64, shape: &[Vector3<f64>]| -> f64 {
        energy - shape.iter().zip(loads).map(|(p, l)| p.dot(l)).sum::<f64>()
    };
    let largest = step
        .iter()
        .map(|d| d.amax())
        .fold(0.0_f64, f64::max);
    if largest.is_nan() || largest <= 0.0 {
        return;
    }
    let Ok(here) = system.evaluate(x, None, super::solid::Curvature::Exact) else {
        return;
    };
    let r0 = free(&here.gradient);
    let slope = dot(&r0, unplaced);
    let mut kd = stiffness.multiply(unplaced);
    for (v, flags) in kd.iter_mut().zip(held) {
        for axis in 0..3 {
            if flags[axis] {
                v[axis] = 0.0;
            }
        }
    }
    let curvature = dot(&kd, unplaced);
    let kd_norm = kd.iter().map(Vector3::norm_squared).sum::<f64>().sqrt();
    let parts_here = system.parts_at(x, Some(step)).ok();
    for move_size in MOVES {
        let epsilon = move_size / largest;
        let shifted = |sign: f64| -> Vec<Vector3<f64>> {
            let mut y: Vec<Vector3<f64>> = x
                .iter()
                .zip(step)
                .map(|(p, d)| p + d * (sign * epsilon))
                .collect();
            system.extension().place(&mut y);
            y
        };
        let (plus, minus) = (shifted(1.0), shifted(-1.0));
        let (Ok(at_plus), Ok(at_minus)) = (
            system.evaluate(&plus, None, super::solid::Curvature::Exact),
            system.evaluate(&minus, None, super::solid::Curvature::Exact),
        ) else {
            lines.push(format!("{label},{move_size:e},system,inverted"));
            continue;
        };
        let slope_fd = (potential(at_plus.energy, &plus) - potential(at_minus.energy, &minus))
            / (2.0 * epsilon);
        let (r_plus, r_minus) = (free(&at_plus.gradient), free(&at_minus.gradient));
        let difference: Vec<Vector3<f64>> = r_plus
            .iter()
            .zip(&r_minus)
            .map(|(a, b)| (a - b) / (2.0 * epsilon))
            .collect();
        let curvature_fd = dot(&difference, unplaced);
        let mut worst = (0.0, 0usize);
        let mut miss = 0.0;
        for (node, (fd, k)) in difference.iter().zip(&kd).enumerate() {
            let gap = (fd - k).norm_squared();
            miss += gap;
            if gap > worst.0 {
                worst = (gap, node);
            }
        }
        lines.push(format!(
            "{label},{move_size:e},system,{slope:e},{slope_fd:e},{curvature:e},{curvature_fd:e},{:e},{kd_norm:e},{},{:e},{:e}",
            miss.sqrt(),
            worst.1,
            worst.0.sqrt(),
            here.energy,
        ));
        // Each part alone, over every node.
        if let (Some(parts_here), Ok(parts_plus), Ok(parts_minus)) = (
            parts_here.as_ref(),
            system.parts_at(&plus, None),
            system.parts_at(&minus, None),
        ) {
            for ((here, plus), minus) in parts_here.iter().zip(&parts_plus).zip(&parts_minus) {
                let part_slope = dot(&here.gradient, step);
                let part_slope_fd = (plus.energy - minus.energy) / (2.0 * epsilon);
                let part_curvature = here.product.as_ref().map_or(f64::NAN, |kd| dot(kd, step));
                let part_curvature_fd = (dot(&plus.gradient, step) - dot(&minus.gradient, step))
                    / (2.0 * epsilon);
                let mut worst = (0.0, 0usize);
                let mut miss = 0.0;
                let mut norm = 0.0;
                if let Some(kd) = here.product.as_ref() {
                    for (node, ((p, m), k)) in
                        plus.gradient.iter().zip(&minus.gradient).zip(kd).enumerate()
                    {
                        let fd = (p - m) / (2.0 * epsilon);
                        let gap = (fd - k).norm_squared();
                        miss += gap;
                        norm += k.norm_squared();
                        if gap > worst.0 {
                            worst = (gap, node);
                        }
                    }
                }
                // A body whose slope misses its energy's derivative by more
                // than a percent: its bricks at the node it misses most.
                if here.name.starts_with("body")
                    && move_size == MOVES[MOVES.len() - 1]
                    && ((part_slope - part_slope_fd).abs()
                        > 1e-2 * part_slope.abs().max(part_slope_fd.abs())
                        || (part_curvature - part_curvature_fd).abs()
                            > 1e-2 * part_curvature.abs().max(part_curvature_fd.abs()))
                {
                    for brick in system.bricks_at_node(worst.1, x, step, epsilon) {
                        lines.push(format!("{label},brick,{brick}"));
                    }
                }
                lines.push(format!(
                    "{label},{move_size:e},{},{part_slope:e},{part_slope_fd:e},{part_curvature:e},{part_curvature_fd:e},{:e},{:e},{},{:e},{:e}",
                    here.name,
                    miss.sqrt(),
                    norm.sqrt(),
                    worst.1,
                    worst.0.sqrt(),
                    here.energy,
                ));
            }
        }
    }
    // Along the step itself: each part's change of energy at the lengths
    // the line search tries first, against its own quadratic model (its
    // slope and curvature at `x`), so that the part whose energy rises
    // beyond its model where a step is rejected shows itself.
    if let Some(parts_here) = parts_here.as_ref() {
        for scale in [1.0, 0.25, 1.0 / 16.0] {
            let mut y: Vec<Vector3<f64>> = x
                .iter()
                .zip(step)
                .map(|(p, d)| p + d * scale)
                .collect();
            system.extension().place(&mut y);
            let whole = system
                .evaluate(&y, None, super::solid::Curvature::Exact)
                .map(|at| potential(at.energy, &y) - potential(here.energy, x))
                .unwrap_or(f64::NAN);
            let Ok(parts_there) = system.parts_at(&y, None) else {
                lines.push(format!("{label},a{scale:e},system,inverted"));
                continue;
            };
            lines.push(format!(
                "{label},a{scale:e},system,{slope:e},{:e},{curvature:e},{:e},0,0,0,0,0",
                whole,
                scale * slope + 0.5 * scale * scale * curvature,
            ));
            let system_excess = whole
                - (scale * slope + 0.5 * scale * scale * curvature);
            for (here, there) in parts_here.iter().zip(&parts_there) {
                let part_slope = dot(&here.gradient, step);
                let part_curvature = here.product.as_ref().map_or(f64::NAN, |kd| dot(kd, step));
                let change = there.energy - here.energy;
                let model = scale * part_slope + 0.5 * scale * scale * part_curvature;
                // A body that holds a fifth or more of a full step's excess:
                // its bricks that hold most of it.
                if scale == 1.0
                    && system_excess > 0.0
                    && change - model > 0.2 * system_excess
                {
                    if let Some(index) = here
                        .name
                        .strip_prefix("body ")
                        .and_then(|n| n.parse::<usize>().ok())
                    {
                        for brick in system.brick_excess(index, x, &y, 4) {
                            lines.push(format!("{label},excess,{brick}"));
                        }
                    }
                }
                if change != 0.0 || model != 0.0 {
                    lines.push(format!(
                        "{label},a{scale:e},{},{part_slope:e},{change:e},{part_curvature:e},{model:e},0,0,0,0,0",
                        here.name
                    ));
                }
            }
        }
    }
    let mut guard = sink();
    if let Some(sink) = guard.as_mut() {
        for line in lines {
            let _ = writeln!(sink.file, "{line}");
        }
    }
}
