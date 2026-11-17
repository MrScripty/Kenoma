//! The tissue solver's settings and work, for the measurements: the ways of
//! reaching a balance named in `TISSUE_PATH`, the counts of the solver's
//! work, and the curvature probes (rounds P2 and P3).

use std::error::Error;

use biomech::tissue::counters::{self, Counts, ProbeKind};
use biomech::tissue::coupled::{CoupledTissue, EnergyStep, TissuePath, LEDGER_CSV_HEADER};
use biomech::tissue::newton::{LinearSolver, Shift, ShiftMetric};
use biomech_arm::tissue_elbow::StepControl;
use biomech_arm::tissue_damping::TissueDamping;
use biomech_arm::tissue_mass::TissueMass;

/// The ways of reaching the tissue's balance that change its path, named in
/// `TISSUE_PATH` as a comma-separated list, each off unless named
/// ([`TissuePath`]):
///
/// - round P2: `positive=N` (N steps with the positive stiffness after the
///   exact one fails), `absolute` (the absolute-value eigenvalue filter),
///   `predictor`, `pressures=F` (stop the pressure updates below a relative
///   change F);
/// - round P3: `shift=S` (try the exact stiffness plus S N/m on every free
///   coordinate, raised until it factorises, before the positive
///   stiffness), `inertia=T` (the same with the lumped mass over T squared,
///   T in seconds), `adapt` (keep and adapt that shift from one iteration
///   to the next), `remember` (start the shifts from the last that worked), `interpolate` (the line search by interpolation),
///   `reuse=N` (up to N steps with a kept factor), `pshift=S` (S N/m added
///   to the positive stiffness), `nd` (nested-dissection
///   order), `diagnose` (probe the curvature; changes no result);
/// - round P4: `multigrid` (the steps by the multigrid), `multigrid-shadow`
///   (the direct steps, each system also solved by the multigrid and
///   logged);
/// - round P5: the tissue's weight and inertia, read by [`tissue_mass`];
/// - round P9: the tissue's damping and energy ledger, read by
///   [`tissue_damping`].
pub fn tissue_path() -> Result<TissuePath, Box<dyn Error>> {
    let mut path = TissuePath::default();
    let Ok(list) = std::env::var("TISSUE_PATH") else {
        return Ok(path);
    };
    let (mut adapt, mut remember) = (false, false);
    let (_, others) = TissueMass::from_items(list.split(',').filter(|item| !item.is_empty()))?;
    let (_, others) = TissueDamping::from_items(others)?;
    for item in others {
        match item.split_once('=') {
            Some(("positive", steps)) => {
                path.newton.positive_steps_after_failure = steps.parse()?
            }
            Some(("pressures", fraction)) => path.pressure_change = Some(fraction.parse()?),
            Some(("shift", size)) => {
                path.newton.shift = Some(Shift {
                    metric: ShiftMetric::Identity,
                    size: size.parse()?,
                    adapt: false,
                    remember: false,
                })
            }
            Some(("inertia", time)) => {
                let time: f64 = time.parse()?;
                path.newton.shift = Some(Shift {
                    metric: ShiftMetric::LumpedMass,
                    size: 1.0 / (time * time),
                    adapt: false,
                    remember: false,
                })
            }
            Some(("reuse", steps)) => path.newton.reuse = steps.parse()?,
            Some(("pshift", size)) => path.newton.positive_shift = Some(size.parse()?),
            None if item == "absolute" => path.newton.absolute_eigenvalues = true,
            None if item == "predictor" => path.newton.predictor = true,
            None if item == "adapt" => adapt = true,
            None if item == "remember" => remember = true,
            None if item == "interpolate" => path.newton.interpolate = true,
            None if item == "nd" => path.newton.nested_dissection = true,
            None if item == "diagnose" => path.newton.diagnose = true,
            None if item == "multigrid" => path.newton.linear_solver = LinearSolver::Multigrid,
            None if item == "multigrid-shadow" => {
                path.newton.linear_solver = LinearSolver::MultigridShadow
            }
            _ => return Err(format!("TISSUE_PATH: {item} is not a known way").into()),
        }
    }
    match &mut path.newton.shift {
        Some(shift) => {
            shift.adapt = adapt;
            shift.remember = remember;
        }
        None if adapt || remember => {
            return Err("TISSUE_PATH: adapt and remember need shift= or inertia=".into())
        }
        None => {}
    }
    println!("path-changing ways: {path:?}");
    Ok(path)
}

/// The tissue's weight and inertia named in `TISSUE_PATH` (round P5,
/// `biomech_arm::tissue_mass::TissueMass::from_items`): `gravity`,
/// `dynamics=euler|trapezoidal|bdf2|bossak:R`, `consistent`; off unless
/// named.
pub fn tissue_mass() -> Result<TissueMass, Box<dyn Error>> {
    let Ok(list) = std::env::var("TISSUE_PATH") else {
        return Ok(TissueMass::default());
    };
    let (mass, _) = TissueMass::from_items(list.split(',').filter(|item| !item.is_empty()))?;
    if mass.any() {
        println!("tissue mass: {mass:?}");
    }
    Ok(mass)
}

/// The tissue's damping and energy ledger named in `TISSUE_PATH` (round
/// P9, `biomech_arm::tissue_damping::TissueDamping::from_items`):
/// `damping=voigt` or `damping=voigt:η` (Pa·s) and `ledger`; off unless
/// named.
pub fn tissue_damping() -> Result<TissueDamping, Box<dyn Error>> {
    let Ok(list) = std::env::var("TISSUE_PATH") else {
        return Ok(TissueDamping::default());
    };
    let (damping, _) = TissueDamping::from_items(list.split(',').filter(|item| !item.is_empty()))?;
    if damping.any() {
        println!("tissue damping: {damping:?}");
    }
    Ok(damping)
}

/// Writes the tissue's energy ledger to the file `TISSUE_LEDGER_OUT` names,
/// when it does and the ledger is kept, and prints its totals.
pub fn write_ledger(tissue: &CoupledTissue) -> Result<(), Box<dyn Error>> {
    let Some(ledger) = &tissue.ledger else {
        return Ok(());
    };
    // The time steps alone: a balance without a step (the setup's) moves
    // the shape far with no previous forces to average, so its numerical
    // line is the quadrature's, not an integrator's.
    let steps: Vec<EnergyStep> = ledger
        .iter()
        .filter(|line| line.time_step.is_some())
        .copied()
        .collect();
    let total = EnergyStep::total(&steps);
    println!(
        "energy ledger over {} time steps (and {} balances without one, left out) (J): in — muscles {:+.5}, bones (bound) {:+.5}, bones \
         (contact) {:+.5}, contact updates {:+.5} (in the solves' own record {:+.5}); changes — \
         kinetic {:+.5}, elastic {:+.5}, contact {:+.5}, gravitational {:+.5}; lost — viscous \
         {:.5}, numerical {:+.5} (inertia {:+.5}, elastic {:+.5}, contact {:+.5}); residual \
         {:+.2e} (unbalanced forces {:+.2e})",
        steps.len(),
        ledger.len() - steps.len(),
        total.muscle_work,
        total.bone_work_bound,
        total.bone_work_contact,
        total.contact_update,
        total.contact_update_in_solve,
        total.d_kinetic,
        total.d_elastic,
        total.d_contact,
        total.d_gravitational,
        total.viscous,
        total.numerical,
        total.numerical_inertia,
        total.numerical_elastic,
        total.numerical_contact,
        total.residual,
        total.newton
    );
    if let Ok(path) = std::env::var("TISSUE_LEDGER_OUT") {
        let mut text = format!("{LEDGER_CSV_HEADER}\n");
        for (index, line) in ledger.iter().enumerate() {
            text.push_str(&line.csv_row(index));
            text.push('\n');
        }
        std::fs::write(&path, text)?;
        println!("energy ledger written to {path}");
    }
    Ok(())
}

/// The growing steps named in `TISSUE_STEP_CONTROL` as `tolerance,rung`
/// (radians, and the longest rung of
/// `biomech_arm::tissue_elbow::StepControl::LADDER`); `None` when unset.
pub fn step_control() -> Result<Option<StepControl>, Box<dyn Error>> {
    let Ok(text) = std::env::var("TISSUE_STEP_CONTROL") else {
        return Ok(None);
    };
    let (tolerance, longest) = text
        .split_once(',')
        .ok_or("TISSUE_STEP_CONTROL: tolerance,rung")?;
    let control = StepControl {
        tolerance: tolerance.parse()?,
        longest: longest.parse()?,
    };
    println!("growing steps: {control:?}");
    Ok(Some(control))
}

/// The tissue solver's work since `earlier`, as one line, and the counts
/// now.
pub fn solver_work(earlier: &Counts) -> (String, Counts) {
    let now = counters::snapshot();
    (format!("work: {}", now.since(earlier)), now)
}

/// The curvature probes and factor sizes kept since the last call
/// (`TISSUE_PATH=diagnose`), summarised as lines of text, every probe
/// listed after its summary.
pub fn diagnosis() -> Vec<String> {
    let mut lines = Vec::new();
    let probes = counters::take_probes();
    for kind in [ProbeKind::Failure, ProbeKind::Balance] {
        let of_kind: Vec<_> = probes.iter().filter(|p| p.kind == kind).collect();
        if of_kind.is_empty() {
            continue;
        }
        let definite = of_kind.iter().filter(|p| p.positive_definite).count();
        let cured = of_kind.iter().filter(|p| p.cured_by_mass).count();
        let mut shifts: Vec<f64> = of_kind
            .iter()
            .filter(|p| !p.positive_definite)
            .map(|p| p.shift)
            .collect();
        shifts.sort_by(f64::total_cmp);
        let quantile = |q: f64| {
            shifts
                .get(((shifts.len().max(1) - 1) as f64 * q).round() as usize)
                .copied()
                .unwrap_or(f64::NAN)
        };
        lines.push(format!(
            "probes at {kind:?}: {} probes, {definite} positive definite, {cured} positive \
             definite with M/(5 ms)²; smallest shift making K + σI positive definite (N/m): \
             min {:.3e}, 10 % {:.3e}, median {:.3e}, 90 % {:.3e}, max {:.3e}",
            of_kind.len(),
            quantile(0.0),
            quantile(0.1),
            quantile(0.5),
            quantile(0.9),
            quantile(1.0),
        ));
        for probe in &of_kind {
            lines.push(format!(
                "  probe {:?}: residual {:.3e} N, definite {}, shift {:.3e} N/m, definite with \
                 the mass {}",
                probe.kind,
                probe.residual,
                probe.positive_definite,
                probe.shift,
                probe.cured_by_mass
            ));
        }
    }
    let steps = counters::take_steps();
    if !steps.is_empty() {
        // Each search's steps on one line: the largest unbalanced force
        // before each step, the fraction of it taken, and P for a step of
        // the positive stiffness.
        let mut line = String::new();
        for step in &steps {
            if step.iteration == 0 && !line.is_empty() {
                lines.push(std::mem::take(&mut line));
            }
            line.push_str(&format!(
                " {:.1e}{}{:.2}",
                step.residual,
                if step.positive { "P" } else { "/" },
                step.scale
            ));
        }
        lines.push(line);
        let full = steps.iter().filter(|s| s.scale >= 1.0).count();
        let positive = steps.iter().filter(|s| s.positive).count();
        let positive_full = steps
            .iter()
            .filter(|s| s.positive && s.scale >= 1.0)
            .count();
        lines.push(format!(
            "steps recorded {}: full {full}; positive {positive}, of them full {positive_full}",
            steps.len()
        ));
    }
    for sizes in counters::take_factor_sizes() {
        lines.push(format!(
            "factor: {} free coordinates, {} entries in the matrix's lower triangle, {} in L \
             with minimum degree, {} with nested dissection; {} interface nodes",
            sizes.free,
            sizes.matrix,
            sizes.minimum_degree,
            sizes.nested_dissection,
            sizes.interface_nodes
        ));
    }
    lines
}
