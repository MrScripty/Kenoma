//! The tissue solver's settings and work, for the measurements: the ways of
//! reaching a balance named in `TISSUE_PATH`, the counts of the solver's
//! work, and the curvature probes (rounds P2 and P3).

use std::error::Error;

use biomech::tissue::counters::{self, Counts, ProbeKind};
use biomech::tissue::coupled::{
    ContactInTime, CoupledTissue, EnergyStep, TissuePath, LEDGER_CSV_HEADER,
};
use biomech::tissue::interface::{InterfaceLaw, SharedInterfaces, Tangential};
use biomech::tissue::newton::{LinearSolver, Shift, ShiftMetric};
use biomech::tissue::semismooth::{self, Semismooth};
use biomech_arm::tissue_damping::TissueDamping;
use biomech_arm::tissue_elbow::StepControl;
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
/// - round P7: `semismooth` (the contact pressures solved with the
///   displacements by semismooth Newton, the gaps closed exactly),
///   `switching` (only count, contact by contact, the points that switch
///   in and out of contact between iterations; changes no result).
///   With `semismooth` the switching is counted too.
/// - round P9: the tissue's damping and energy ledger, read by
///   [`tissue_damping`].
/// - round P10: `interfaces=shared` (each pair of bodies held by one
///   permanent interface with the saturating shear of loose tissue instead
///   of contact), `interfaces=shared-free` (frictionless),
///   `interfaces=shared-bonded`; `interface-reach=MM` (the pairing's reach
///   at rest, in millimetres; 2 unless named); `interface-inside` (the
///   closest point searched inside the energy instead of held through each
///   search and renewed at the start of each solve); `interface-repair=N`
///   (pair again and solve again up to N times within a solve while points
///   change triangle; 0 unless named).
/// - round P15: `contact=lagged` (the contact state updated once between
///   time steps and held within each), `contact=lagged-limited` (each such
///   update taken only as far as it creates no energy),
///   `contact=lagged-relaxed:F` (each taken only as far as it creates at
///   most F times the tissue's kinetic energy), `start=consistent`
///   (a step from rest begins with the acceleration of the forces at its
///   start).
pub fn tissue_path() -> Result<TissuePath, Box<dyn Error>> {
    let mut path = TissuePath::default();
    let Ok(list) = std::env::var("TISSUE_PATH") else {
        return Ok(path);
    };
    let (mut adapt, mut remember) = (false, false);
    let mut interface_reach = 2.0e-3;
    let mut interface_inside = false;
    let mut interface_repairings = 0;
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
            None if item == "semismooth" => path.newton.semismooth = Some(Semismooth::default()),
            None if item == "switching" => {
                if path.newton.semismooth.is_none() {
                    path.newton.semismooth = Some(Semismooth { observe_only: true })
                }
            }
            Some(("interfaces", kind)) => {
                let law = match kind {
                    "shared" => InterfaceLaw::Sliding(Tangential::loose_tissue()),
                    "shared-free" => InterfaceLaw::Sliding(Tangential::Free),
                    "shared-bonded" => InterfaceLaw::Bonded,
                    _ => return Err(format!("TISSUE_PATH: interfaces={kind} is not known").into()),
                };
                path.interfaces = Some(SharedInterfaces {
                    law,
                    reach: 0.0,
                    held: true,
                    repairings: 0,
                });
            }
            Some(("interface-reach", millimetres)) => {
                interface_reach = millimetres.parse::<f64>()? * 1e-3
            }
            Some(("contact", "lagged")) => path.contact_in_time = ContactInTime::Lagged,
            Some(("contact", "lagged-limited")) => {
                path.contact_in_time = ContactInTime::LaggedLimited
            }
            Some(("contact", kind)) if kind.starts_with("lagged-relaxed:") => {
                let fraction = kind.trim_start_matches("lagged-relaxed:").parse()?;
                path.contact_in_time = ContactInTime::LaggedRelaxed { fraction };
            }
            Some(("start", "consistent")) => path.consistent_start = true,
            None if item == "interface-inside" => interface_inside = true,
            Some(("interface-repair", count)) => interface_repairings = count.parse()?,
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
    if let Some(interfaces) = &mut path.interfaces {
        interfaces.reach = interface_reach;
        interfaces.held = !interface_inside;
        interfaces.repairings = interface_repairings;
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
    lagged_summary(tissue);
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

/// Prints the contact updates made between steps (`contact=lagged` or
/// `contact=lagged-limited`, round P15): how many, their energy, the
/// overlap each step left, and how many a limited update took in part or
/// refused. Nothing when there were none.
fn lagged_summary(tissue: &CoupledTissue) {
    let updates = tissue.lagged_updates();
    if updates.is_empty() {
        return;
    }
    let energy: f64 = updates.iter().map(|u| u.energy).sum();
    let proposed: f64 = updates.iter().map(|u| u.proposed).sum();
    let positive: f64 = updates.iter().map(|u| u.energy.max(0.0)).sum();
    let mut deepest: Vec<f64> = updates.iter().map(|u| u.deepest).collect();
    deepest.sort_by(f64::total_cmp);
    let quantile = |q: f64| {
        deepest
            .get(((deepest.len() - 1) as f64 * q).round() as usize)
            .copied()
            .unwrap_or(f64::NAN)
    };
    let full = updates.iter().filter(|u| u.share == Some(1.0)).count();
    let refused = updates.iter().filter(|u| u.share.is_none()).count();
    let planes_only = updates.iter().filter(|u| u.share == Some(0.0)).count();
    let largest = updates
        .iter()
        .map(|u| u.energy)
        .fold(f64::NEG_INFINITY, f64::max);
    println!(
        "contact updated between steps: {} updates, energy {energy:+.5} J (positive parts \
         {positive:+.5} J, largest {largest:+.4} J; full updates would have made {proposed:+.5} \
         J); full {full}, planes alone {planes_only}, refused {refused}, in part {}; overlap left \
         by the steps (mm): median {:.3}, 90 % {:.3}, largest {:.3}",
        updates.len(),
        updates.len() - full - refused - planes_only,
        quantile(0.5) * 1e3,
        quantile(0.9) * 1e3,
        quantile(1.0) * 1e3
    );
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

/// The points that switched in and out of contact since the last call,
/// contact by contact, as lines of text, the busiest first; `bodies` and
/// `obstacles` name them. Nothing unless `TISSUE_PATH` names `switching` or
/// `semismooth` (round P7).
pub fn switching(bodies: &[String], obstacles: &[String]) -> Vec<String> {
    let mut found = semismooth::take_switching();
    if found.is_empty() {
        return Vec::new();
    }
    found.sort_by_key(|(_, counted)| std::cmp::Reverse(counted.entries + counted.exits));
    let total: u64 = found.iter().map(|(_, c)| c.entries + c.exits).sum();
    let near: u64 = found.iter().map(|(_, c)| c.near_balance).sum();
    let mut lines = vec![format!(
        "switching: {total} switches, {near} of them arriving below {} N",
        semismooth::SMALL_FORCE
    )];
    let name = |list: &[String], index: usize| {
        list.get(index)
            .cloned()
            .unwrap_or_else(|| format!("#{index}"))
    };
    for (label, counted) in found {
        if counted.entries + counted.exits == 0 {
            continue;
        }
        let other = if label.bone {
            format!("bone {}", name(obstacles, label.other))
        } else {
            name(bodies, label.other)
        };
        lines.push(format!(
            "switching {} | {}: entries {}, exits {}, near balance {} (in {} iterations), mean \
             active {:.1} over {} readings of the active set",
            name(bodies, label.body),
            other,
            counted.entries,
            counted.exits,
            counted.near_balance,
            counted.near_balance_iterations,
            counted.active as f64 / counted.observations.max(1) as f64,
            counted.observations
        ));
    }
    lines
}

/// The tissue solver's work since `earlier`, as one line, and the counts
/// now.
pub fn solver_work(earlier: &Counts) -> (String, Counts) {
    let now = counters::snapshot();
    // The iterations near the balance and the semismooth updates (round
    // P7), since the last call.
    static LAST: std::sync::Mutex<Option<semismooth::Work>> = std::sync::Mutex::new(None);
    let contact = semismooth::work();
    let since = match LAST.lock() {
        Ok(mut last) => {
            let since = contact.since(&last.unwrap_or_default());
            *last = Some(contact);
            since
        }
        Err(_) => contact,
    };
    (
        format!(
            "work: {}; iterations below {} N {} (shapes below it reached by a switch {}), \
             semismooth updates {} (solves {}, active readings {}, cut back {})",
            now.since(earlier),
            semismooth::SMALL_FORCE,
            since.small_force_iterations,
            since.switching_near_balance,
            since.updates,
            since.inner_solves,
            since.active_readings,
            since.cut_back
        ),
        now,
    )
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
