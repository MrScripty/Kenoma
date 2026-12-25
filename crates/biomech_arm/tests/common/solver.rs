//! The tissue solver's settings and work, for the measurements: the ways of
//! reaching a balance named in `TISSUE_PATH`, the counts of the solver's
//! work, and the curvature probes (rounds P2 and P3).

use std::error::Error;

use biomech::tissue::counters::{self, Counts, ProbeKind};
use biomech::tissue::coupled::{
    ContactInTime, CoupledTissue, EnergyStep, TissuePath, LEDGER_CSV_HEADER,
};
use biomech::tissue::fallback::{self, Continuation};
use biomech::tissue::indefinite;
use biomech::tissue::interface::{InterfaceLaw, SharedInterfaces, Tangential};
use biomech::tissue::near_balance::{self, StepKind};
use biomech::tissue::newton::{LinearSolver, Shift, ShiftMetric};
use biomech::tissue::semismooth::{self, Semismooth};
use biomech_arm::tissue_damping::TissueDamping;
use biomech_arm::tissue_defaults;
use biomech_arm::tissue_definition::TissueDefinition;
use biomech_arm::tissue_elbow::{BalanceCap, Forearm, StepControl, Wrist, ACTIVE};
use biomech_arm::tissue_mass::TissueMass;
use biomech_arm::tissue_surfaces::TissueSurfaces;
use biomech_arm::veins::Veins;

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
/// - round P11: `why` (diagnose each failure of the exact stiffness:
///   which bricks and parts are indefinite, what the positive stiffness
///   adds; changes no result), `ncg` (Newton–CG on the exact stiffness
///   preconditioned by the positive one), `trust` (the same within a
///   Steihaug–Toint radius), `negcurv` (the curvilinear search along a
///   direction of negative curvature), `partial` (clamp only the most
///   indefinite bricks first), `blend` (step with a fraction of the clamp,
///   the smallest of a ladder that factorises), `lm=S` (`K + σI` at every iteration, `σ` =
///   S N/m times the force over the search's first force), `ptc=T` (the
///   same with the lumped mass over T², T in seconds).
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
/// - round P16: `near` (record every iteration and search, and where each
///   search began; changes no result; with `NEAR_BALANCE_CSV` naming a file
///   the records are appended to it), `loose=F` (searches that the contact
///   pressures will be updated after stop at F N, then one search to the
///   tolerance), `estop=E` (stop near the balance when a Newton step
///   promises less than E J), `merit` (near the balance, a Newton step must
///   also lower the forces' sum of squares), `exact-near` (with `lm=` or
///   `ptc=`, try the exact stiffness first below 1 N), `stretch` (below 1 N,
///   lengthen a shifted or positive step to the exact model's minimum along
///   it).
/// - round P17: `balance-cap=F` (the energy stop taken only while no node's
///   force exceeds F times the smallest active muscle pull, read by
///   [`balance_cap`]), `volume-tolerance` or `volume-tolerance:floor` (the
///   force test per unit of node volume, each node's share of the
///   tolerance at least `floor`, [`VOLUME_FLOOR`] unless given).
/// - round P19 (`biomech::tissue::economy`): `cubic` (the line search
///   shortens a rejected step to the minimum of the cubic through the start
///   and the last two trials), `predict-carry` and `predict-start` (the carried searches, or every
///   step's first search, start from the tangent prediction of the bound
///   nodes' move, `biomech::tissue::economy::bound_predictor`),
///   `hold-shift` (with `lm=`, each iteration's shift starts from the raise
///   that last factorised, not a quarter of it), `mend-start` (a
///   prediction that turns bricks inside out is mended there instead of
///   being shortened or dropped); with
///   `near`, the records also say how each search ended and how far its
///   bound nodes moved.
/// - round SOLVE1: `carry-loose=F` (the searches of a carried move's
///   intermediate shapes stop at F newtons; the move's last search goes to
///   the tolerance), `lm-retry=H` (with `lm=`, a new factor's step is tried
///   at H lengths at most, then the iteration made again with a larger
///   shift).
/// - round SOLVE2: `shift-certify` (with `lm=`, the shift's rungs searched
///   from a predicted one, rungs below a factorised one ruled out by a
///   Lanczos bound on the lowest eigenvalue: the same rung, fewer failed
///   factorisations).
/// - round SOLVE3: `relax=F` (nonlinear elimination: at every shape the
///   line search tries, the free nodes held only by bricks filled less than
///   F are first put where their own bricks balance them).
/// - round P20: `force-tolerance=F` (the searches' force tolerance, F
///   newtons, instead of `SolveSettings::default`'s 10 mN; also the floor
///   of `balance-cap`; read by [`force_tolerance`]).
/// - tissue round 15: `line-muscles=omit` leaves out the forearm's muscles
///   without bodies, which otherwise pull on the bones as line muscles
///   beside the bodies (read by [`line_muscles`]; the model's anatomy, so
///   `legacy` keeps them).
/// - tissue round 16: `wrist=held|balanced`, the wrist in the controller's
///   model (read by [`wrist`]; the model's control, so `legacy` keeps it).
/// - tissue round 22: `forearm=held|balanced`, the forearm's rotation in the
///   controller's model (read by [`forearm`]).
///
/// Since round P17 the list is [`items`]: the defaults of
/// `biomech_arm::tissue_defaults` with the named items over them, or with
/// `legacy` the named items alone (the path before round P17).
pub fn tissue_path() -> Result<TissuePath, Box<dyn Error>> {
    let mut path = TissuePath::default();
    let list = items();
    if list.is_empty() {
        return Ok(path);
    }
    let (mut adapt, mut remember) = (false, false);
    let mut interface_reach = 2.0e-3;
    let mut interface_inside = false;
    let mut interface_repairings = 0;
    let (_, others) = TissueMass::from_items(list.iter().map(String::as_str))?;
    let (_, others) = TissueDamping::from_items(others)?;
    let (_, others) = TissueSurfaces::from_items(others)?;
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
            Some(("lm", size)) => {
                path.newton.fallback.continuation = Some(Continuation {
                    metric: ShiftMetric::Identity,
                    size: size.parse()?,
                })
            }
            Some(("ptc", time)) => {
                let time: f64 = time.parse()?;
                path.newton.fallback.continuation = Some(Continuation {
                    metric: ShiftMetric::LumpedMass,
                    size: 1.0 / (time * time),
                })
            }
            None if item == "why" => path.newton.fallback.why = true,
            None if item == "near" => path.newton.near.observe = true,
            None if item == "merit" => path.newton.near.force_merit = true,
            None if item == "exact-near" => path.newton.near.exact_first = true,
            None if item == "stretch" => path.newton.near.stretch = true,
            Some(("loose", force)) => path.newton.near.loose_updates = Some(force.parse()?),
            Some(("estop", energy)) => path.newton.near.energy_stop = Some(energy.parse()?),
            Some(("balance-cap", _)) => {}
            Some(("force-tolerance", _)) => {}
            Some(("line-muscles", _)) => {}
            Some(("wrist", _)) => {}
            Some(("forearm", _)) => {}
            Some(("veins", _)) => {}
            None if item == "volume-tolerance" => {
                path.newton.near.volume_scaled = Some(VOLUME_FLOOR)
            }
            Some(("volume-tolerance", floor)) => {
                path.newton.near.volume_scaled = Some(floor.parse()?)
            }
            None if item == "cubic" => path.newton.economy.cubic = true,
            None if item == "predict-carry" => path.newton.economy.predict_carry = true,
            None if item == "predict-start" => path.newton.economy.predict_start = true,
            None if item == "mend-start" => path.newton.economy.mend_start = true,
            None if item == "hold-shift" => path.newton.economy.hold_shift = true,
            None if item == "shift-certify" => path.newton.economy.certify_shift = true,
            Some(("lm-retry", halvings)) => path.newton.economy.retry = Some(halvings.parse()?),
            Some(("carry-loose", force)) => path.newton.economy.carry_loose = Some(force.parse()?),
            Some(("relax", fill)) => path.newton.economy.relax = Some(fill.parse()?),
            None if item == "ncg" => path.newton.fallback.newton_cg = true,
            None if item == "trust" => path.newton.fallback.trust = true,
            None if item == "negcurv" => path.newton.fallback.negative_curvature = true,
            None if item == "partial" => path.newton.fallback.partial = true,
            None if item == "blend" => path.newton.fallback.blend = true,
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
    let list = items();
    let (mass, _) = TissueMass::from_items(list.iter().map(String::as_str))?;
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
    let list = items();
    let (damping, _) = TissueDamping::from_items(list.iter().map(String::as_str))?;
    if damping.any() {
        println!("tissue damping: {damping:?}");
    }
    Ok(damping)
}

/// The tissue definition named in `TISSUE_PATH` (round P13,
/// `biomech_arm::tissue_surfaces::TissueSurfaces::from_items`):
/// `surfaces=volume` builds the bodies on the labelled volume's shared
/// surfaces (`models/arm/tissue-volume.json`); `surfaces=atlas`, or nothing,
/// on the atlas's (`models/arm/tissue.json`).
pub fn tissue_definition() -> Result<TissueDefinition, Box<dyn Error>> {
    let list = items();
    let (surfaces, _) = TissueSurfaces::from_items(list.iter().map(String::as_str))?;
    if surfaces != TissueSurfaces::Atlas {
        println!("tissue surfaces: {surfaces:?}");
    }
    staged_forearm(surfaces.definition()?)
}

/// Lane T, stage F0's toggle `TISSUE_FOREARM`: the staged forearm bodies
/// (`models/arm/tissue-forearm.json`) added to `definition`, by name
/// (separated by commas), or `all`; unset or `none`, the definition as it
/// is. With them come the interface laws of their pairs. A body on by
/// default (since tissue round 24, extensor carpi radialis brevis) is
/// already in the default definition; naming it replaces it with the named
/// file's body (`TissueDefinition::with_staged`).
pub fn staged_forearm(definition: TissueDefinition) -> Result<TissueDefinition, Box<dyn Error>> {
    let wanted = std::env::var("TISSUE_FOREARM").unwrap_or_default();
    if wanted.is_empty() || wanted == "none" {
        return Ok(definition);
    }
    // `TISSUE_FOREARM_JSON` names another staged file (round 20: an earlier
    // build of it, for a like-for-like measurement).
    let path = std::env::var("TISSUE_FOREARM_JSON").map_or_else(
        |_| {
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../models/arm/tissue-forearm.json")
        },
        std::path::PathBuf::from,
    );
    let text =
        std::fs::read_to_string(&path).map_err(|error| format!("{}: {error}", path.display()))?;
    let staged = biomech_arm::tissue_definition::StagedBodies::from_json(&text)?;
    let names: Vec<&str> = if wanted == "all" {
        staged.muscles.iter().map(|m| m.name.as_str()).collect()
    } else {
        wanted.split(',').map(str::trim).collect()
    };
    println!("staged forearm bodies: {}", names.join(", "));
    let mut definition = definition.with_staged(&staged, &names)?;
    // Lane T, round 20 (a diagnosis, not a model): `TISSUE_ORIGIN_PATCH=
    // x,y,z,r` (millimetres, the atlas pose) keeps of each staged body's
    // origin only the vertices within `r` of the point, to see how the
    // origin's extent sets the body's elbow moment.
    let patch: Vec<f64> = std::env::var("TISSUE_ORIGIN_PATCH")
        .ok()
        .map(|text| {
            text.split(',')
                .filter_map(|a| a.trim().parse().ok())
                .collect()
        })
        .unwrap_or_default();
    // Lane T, round 20 (diagnoses of the staged body's cost):
    // `TISSUE_FOREARM_CUBES=arm` builds the staged bodies on the arm's
    // cubes, not their own; `TISSUE_FOREARM_LAWS=none` leaves their pairs
    // in contact, without the table's interface laws.
    if std::env::var("TISSUE_FOREARM_CUBES").as_deref() == Ok("arm") {
        for muscle in definition
            .muscles
            .iter_mut()
            .filter(|m| names.contains(&m.name.as_str()))
        {
            muscle.cube_edge = None;
        }
        println!("staged bodies on the arm's cubes");
    }
    if std::env::var("TISSUE_FOREARM_LAWS").as_deref() == Ok("none") {
        definition.interfaces.clear();
        println!("staged pairs in contact, without their interface laws");
    }
    if let [x, y, z, r] = patch[..] {
        let centre = nalgebra::Vector3::new(x, y, z) * 1e-3;
        for muscle in definition
            .muscles
            .iter_mut()
            .filter(|m| names.contains(&m.name.as_str()))
        {
            let vertices = &muscle.surface.vertices;
            let before = muscle.origin.vertices.len();
            muscle.origin.vertices.retain(|&v| {
                vertices.get(v as usize).is_some_and(|p| {
                    (nalgebra::Vector3::new(p[0], p[1], p[2]) - centre).norm() <= r * 1e-3
                })
            });
            println!(
                "{}: origin kept within {r} mm of ({x}, {y}, {z}) mm: {} of {before} vertices",
                muscle.name,
                muscle.origin.vertices.len()
            );
        }
    }
    Ok(definition)
}

/// The floor of each node's share of the force tolerance under
/// `volume-tolerance` (round P17): a node with less than a tenth of a whole
/// cube's tissue is held to a tenth of the tolerance (1 mN of 10 mN), not
/// to less, so that a nearly empty corner of a cut cube can still meet it
/// (a choice).
pub const VOLUME_FLOOR: f64 = 0.1;

/// The items of the tissue's path, physics and stopping rule a run takes
/// (round P17, `biomech_arm::tissue_defaults::resolve`): the defaults with
/// the items `TISSUE_PATH` names over them, or with `legacy` among them the
/// named items alone. Printed once.
pub fn items() -> Vec<String> {
    let named = std::env::var("TISSUE_PATH").ok();
    let items = tissue_defaults::resolve(named.as_deref());
    static PRINTED: std::sync::Once = std::sync::Once::new();
    PRINTED.call_once(|| println!("tissue items: {}", items.join(",")));
    items
}

/// Whether the forearm's muscles without bodies pull on the bones as line
/// muscles beside the bodies (tissue round 15,
/// `biomech_arm::tissue_elbow::ElbowSettings::line_muscles`): on unless
/// `TISSUE_PATH` names `line-muscles=omit` (`line-muscles=on` names the
/// default). It is the model's anatomy, not the solver's path, so `legacy`
/// does not turn it off.
pub fn line_muscles() -> Result<bool, Box<dyn Error>> {
    let mut on = true;
    for item in items() {
        match item.split_once('=') {
            Some(("line-muscles", "omit")) => on = false,
            Some(("line-muscles", "on")) => on = true,
            Some(("line-muscles", other)) => {
                return Err(format!("TISSUE_PATH: line-muscles={other}: omit or on").into())
            }
            _ => {}
        }
    }
    if !on {
        println!("line muscles beside the bodies: omitted");
    }
    Ok(on)
}

/// How the controller treats the wrist (tissue round 16,
/// `biomech_arm::tissue_elbow::Wrist`): `wrist=held` or `wrist=balanced`
/// in `TISSUE_PATH`; the default otherwise. The model's anatomy and
/// control, not the solver's path, so `legacy` does not change it.
pub fn wrist() -> Result<Wrist, Box<dyn Error>> {
    let mut wrist = Wrist::default();
    for item in items() {
        match item.split_once('=') {
            Some(("wrist", "held")) => wrist = Wrist::Held,
            Some(("wrist", "balanced")) => wrist = Wrist::Balanced,
            Some(("wrist", other)) => {
                return Err(format!("TISSUE_PATH: wrist={other}: held or balanced").into())
            }
            _ => {}
        }
    }
    println!("wrist in the controller: {wrist:?}");
    Ok(wrist)
}

/// How the controller treats the forearm's rotation (tissue round 22,
/// `biomech_arm::tissue_elbow::Forearm`): `forearm=held`,
/// `forearm=balanced` or (tissue round 23) `forearm=free` in `TISSUE_PATH`;
/// the default otherwise. Anatomy and
/// control, as the wrist.
pub fn forearm() -> Result<Forearm, Box<dyn Error>> {
    let mut forearm = Forearm::default();
    for item in items() {
        match item.split_once('=') {
            Some(("forearm", "held")) => forearm = Forearm::Held,
            Some(("forearm", "balanced")) => forearm = Forearm::Balanced,
            // Tissue round 23: balanced in the controller and free in the
            // skeleton the tissue moves too.
            Some(("forearm", "free")) => forearm = Forearm::Free,
            Some(("forearm", other)) => {
                return Err(format!("TISSUE_PATH: forearm={other}: held, balanced or free").into())
            }
            _ => {}
        }
    }
    println!("forearm's rotation in the controller: {forearm:?}");
    Ok(forearm)
}

/// Whether the deep veins are read from each recorded state as
/// compressible channels (vessels round 3, `biomech_arm::veins::Veins`):
/// `veins=channels` (the default since vessels round 4), `veins=two-way` or `veins=off` in `TISSUE_PATH`. The
/// model's anatomy, not the solver's path, so `legacy` does not change it;
/// it changes nothing in the run.
pub fn veins() -> Result<Veins, Box<dyn Error>> {
    let list = items();
    let (veins, _) = Veins::from_items(list.iter().map(String::as_str))?;
    Ok(veins)
}

/// The cap on what a balance stopped by its energy test may leave
/// unbalanced (`balance-cap=F`, round P17,
/// `biomech_arm::tissue_elbow::BalanceCap`); `None` when not named.
pub fn balance_cap() -> Result<Option<BalanceCap>, Box<dyn Error>> {
    for item in items() {
        if let Some(("balance-cap", fraction)) = item.split_once('=') {
            let fraction: f64 = fraction.parse()?;
            if !(fraction.is_finite() && fraction > 0.0) {
                return Err(format!("TISSUE_PATH: {item}: the share must be positive").into());
            }
            return Ok(Some(BalanceCap {
                fraction,
                active: ACTIVE,
            }));
        }
    }
    Ok(None)
}

/// The searches' force tolerance named in `TISSUE_PATH` as
/// `force-tolerance=F` (round P20, newtons), or `None` for
/// `biomech_arm::tissue_arm::SolveSettings::default`'s. Round P20 tightens
/// it with the energy stop and the balance cap to ask whether the default
/// curl's spread under negligible perturbations comes from where the
/// searches stop.
pub fn force_tolerance() -> Result<Option<f64>, Box<dyn Error>> {
    for item in items() {
        if let Some(("force-tolerance", force)) = item.split_once('=') {
            let force: f64 = force.parse()?;
            if !(force.is_finite() && force > 0.0) {
                return Err(format!("TISSUE_PATH: {item}: the force must be positive").into());
            }
            return Ok(Some(force));
        }
    }
    Ok(None)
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
         {:+.2e} (unbalanced forces {:+.2e}); Prony laws — stored {:+.5}, dissipated {:.5}",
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
        total.newton,
        total.d_prony_stored,
        total.prony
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
    // This round's fallback work (P11), since the last call.
    static LAST_FALLBACK: std::sync::Mutex<Option<[u64; fallback::WORKS]>> =
        std::sync::Mutex::new(None);
    let fallback_now = fallback::work();
    let fallback_line = match LAST_FALLBACK.lock() {
        Ok(mut last) => {
            let line = fallback::describe_work(&fallback_now, &last.unwrap_or_default());
            *last = Some(fallback_now);
            line
        }
        Err(_) => fallback::describe_work(&fallback_now, &[0; fallback::WORKS]),
    };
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
             semismooth updates {} (solves {}, active readings {}, cut back {}); {}",
            now.since(earlier),
            semismooth::SMALL_FORCE,
            since.small_force_iterations,
            since.switching_near_balance,
            since.updates,
            since.inner_solves,
            since.active_readings,
            since.cut_back,
            fallback_line
        ) + &gpu_work(),
        now,
    )
}

/// The GPU back end's work since the process began, when it is selected
/// (`KENOMA_SOLVER=cuda`, lane GPU1); nothing on the CPU.
fn gpu_work() -> String {
    use biomech::tissue::backend::{self, SolverBackend};
    match (backend::selected(), backend::cuda_work()) {
        (SolverBackend::Cuda, Some(work)) => format!("; GPU back end since the start: {work}"),
        _ => String::new(),
    }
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

/// The diagnoses of the exact stiffness's failures since the last call
/// (`TISSUE_PATH=why`, round P11), summarised as lines of text; `bodies`
/// names the system's bodies.
pub fn why(bodies: &[String]) -> Vec<String> {
    let records = indefinite::take_records();
    if records.is_empty() {
        return Vec::new();
    }
    let mut lines = Vec::new();
    let count = records.len();
    let share = |n: usize| 100.0 * n as f64 / count.max(1) as f64;
    let bands = [
        records.iter().filter(|r| r.residual > 10.0).count(),
        records
            .iter()
            .filter(|r| r.residual > 1.0 && r.residual <= 10.0)
            .count(),
        records.iter().filter(|r| r.residual <= 1.0).count(),
    ];
    let no_terms = records
        .iter()
        .filter(|r| r.without_term_curvature == Some(true))
        .count();
    let no_bricks = records
        .iter()
        .filter(|r| r.without_brick_curvature == Some(true))
        .count();
    lines.push(format!(
        "why: {count} failures of the exact stiffness examined ({} above 10 N, {} at 1–10 N, {} \
         below 1 N); positive definite without the terms' curvature {no_terms} ({:.0} %), with \
         the bricks clamped and the terms exact {no_bricks} ({:.0} %)",
        bands[0],
        bands[1],
        bands[2],
        share(no_terms),
        share(no_bricks)
    ));
    // The curvature the positive stiffness gives its own step, against the
    // exact stiffness's, by band.
    for (band, (low, high)) in [(10.0, f64::INFINITY), (1.0, 10.0), (0.0, 1.0)]
        .into_iter()
        .map(|(low, high)| (format!("{low}–{high} N"), (low, high)))
    {
        let mut ratios: Vec<f64> = records
            .iter()
            .filter(|r| r.residual > low && r.residual <= high && r.step_positive > 0.0)
            .map(|r| r.step_exact / r.step_positive)
            .collect();
        if ratios.is_empty() {
            continue;
        }
        ratios.sort_by(f64::total_cmp);
        let negative = ratios.iter().filter(|&&q| q < 0.0).count();
        let q = |f: f64| ratios[((ratios.len() - 1) as f64 * f).round() as usize];
        let mut promised: Vec<f64> = records
            .iter()
            .filter(|r| r.residual > low && r.residual <= high && r.step_positive > 0.0)
            .map(|r| r.step_positive / r.step_slope.max(f64::MIN_POSITIVE))
            .collect();
        promised.sort_by(f64::total_cmp);
        lines.push(format!(
            "why, {band}: along the positive stiffness's step dᵀKd / dᵀK₊d: 10 % {:.3}, median \
             {:.3}, 90 % {:.3}; negative in {negative} of {}; dᵀK₊d / (−gᵀd) median {:.3}",
            q(0.1),
            q(0.5),
            q(0.9),
            ratios.len(),
            promised[(promised.len() - 1) / 2]
        ));
    }
    let bodies_count = records.iter().map(|r| r.bodies.len()).max().unwrap_or(0);
    for body in 0..bodies_count {
        let found: Vec<_> = records.iter().filter_map(|r| r.bodies.get(body)).collect();
        let with = found.iter().filter(|b| b.indefinite > 0).count();
        let bricks = found.first().map_or(0, |b| b.bricks);
        let indefinite: usize = found.iter().map(|b| b.indefinite).sum();
        let sum = |f: &dyn Fn(&indefinite::BodyCurvature) -> usize| -> usize {
            found.iter().map(|b| f(b)).sum()
        };
        let discarded: f64 = found.iter().map(|b| b.discarded).sum();
        let trace: f64 = found.iter().map(|b| b.trace).sum();
        let most = found.iter().map(|b| b.most_negative).fold(0.0, f64::min);
        let per = |n: usize| 100.0 * n as f64 / indefinite.max(1) as f64;
        let name = bodies
            .get(body)
            .cloned()
            .unwrap_or_else(|| format!("#{body}"));
        lines.push(format!(
            "why {name}: indefinite in {with} of {} failures, {:.1} of {bricks} bricks on average; \
             discarded trace {:.2e} of {:.2e} ({:.3} %), most negative {:.3e} N/m; parts \
             negative alone: shear {:.0} %, fibres {:.0} %, volume {:.0} %; most negative part: \
             shear {:.0} %, fibres {:.0} %, volume {:.0} %; compressed {:.0} %, fibres short {:.0} \
             %, active {:.0} %",
            found.len(),
            indefinite as f64 / found.len().max(1) as f64,
            -discarded,
            trace,
            100.0 * -discarded / trace.max(f64::MIN_POSITIVE),
            most,
            per(sum(&|b| b.shear_negative)),
            per(sum(&|b| b.fibre_negative)),
            per(sum(&|b| b.volume_negative)),
            per(sum(&|b| b.dominant[0])),
            per(sum(&|b| b.dominant[1])),
            per(sum(&|b| b.dominant[2])),
            per(sum(&|b| b.compressed)),
            per(sum(&|b| b.fibre_short)),
            per(sum(&|b| b.active)),
        ));
        let strong = sum(&|b| b.strong);
        if strong > 0 {
            let strong_discarded: f64 = found.iter().map(|b| b.strong_discarded).sum();
            let (low, high) = found.iter().filter(|b| b.strong > 0).fold(
                (f64::INFINITY, 0.0_f64),
                |(l, h), b| {
                    (
                        l.min(b.strong_volume_ratio.0),
                        h.max(b.strong_volume_ratio.1),
                    )
                },
            );
            let of = |n: usize| 100.0 * n as f64 / strong as f64;
            lines.push(format!(
                "why {name}, strongly indefinite (below −0.1 of the mean diagonal): {:.2} bricks a \
                 failure, {:.1} % of the discarded trace; most negative part: shear {:.0} %, \
                 fibres {:.0} %, volume {:.0} %; compressed {:.0} %; volume ratio {low:.4}–{high:.4}",
                strong as f64 / found.len().max(1) as f64,
                100.0 * strong_discarded / discarded.min(-f64::MIN_POSITIVE),
                of(sum(&|b| b.strong_dominant[0])),
                of(sum(&|b| b.strong_dominant[1])),
                of(sum(&|b| b.strong_dominant[2])),
                of(sum(&|b| b.strong_compressed)),
            ));
        }
    }
    lines
}

/// The iteration and search records kept since the last call
/// (`TISSUE_PATH=near`, round P16), as summary lines; with
/// `NEAR_BALANCE_CSV` naming a file, every record is appended to it, each
/// line headed by `label`.
pub fn near_balance(label: &str) -> Vec<String> {
    let iterations = near_balance::take_iterations();
    let searches = near_balance::take_searches();
    if iterations.is_empty() && searches.is_empty() {
        return Vec::new();
    }
    if let Ok(file) = std::env::var("NEAR_BALANCE_CSV") {
        use std::io::Write;
        if let Ok(mut out) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(file)
        {
            for r in &iterations {
                let _ = writeln!(
                    out,
                    "I,{label},{},{},{},{:e},{:e},{:e},{},{},{:e},{},{},{},{:e},{},{:e},{:e},{:e},{:e},{:e},{:e},{},{:e}",
                    r.search,
                    r.origin.label(),
                    r.iteration,
                    r.residual,
                    r.residual_norm,
                    r.start_residual,
                    r.node,
                    r.body,
                    r.node_volume,
                    u8::from(r.same_node),
                    u8::from(r.switched),
                    r.kind.letter(),
                    r.scale,
                    r.trials,
                    r.slope,
                    r.curvature,
                    r.step_largest,
                    r.potential,
                    r.change,
                    r.next_residual,
                    u8::from(r.switched_after),
                    r.distance_to_end,
                );
            }
            for r in &searches {
                let _ = writeln!(
                    out,
                    "S,{label},{},{},{:e},{:e},{},{},{},{:e},{},{:e}",
                    r.search,
                    r.origin.label(),
                    r.start_residual,
                    r.end_residual,
                    r.iterations,
                    r.near,
                    u8::from(r.converged),
                    r.tolerance,
                    r.end.label(),
                    r.bound_move
                );
            }
        }
    }
    let near: Vec<_> = iterations
        .iter()
        .filter(|r| r.residual < near_balance::NEAR)
        .collect();
    let count = near.len();
    let mut lines = vec![format!(
        "near ({label}): {} searches, {} iterations, {count} begun below {} N; steps \
         lengthened so far {}",
        searches.len(),
        iterations.len(),
        near_balance::NEAR,
        near_balance::stretched()
    )];
    // By where the search began.
    let mut origins: Vec<String> = searches.iter().map(|s| s.origin.label()).collect();
    origins.sort();
    origins.dedup();
    for origin in &origins {
        let of: Vec<_> = searches
            .iter()
            .filter(|s| &s.origin.label() == origin)
            .collect();
        let begun_near = of
            .iter()
            .filter(|s| s.start_residual < near_balance::NEAR)
            .count();
        let near_in: usize = of.iter().map(|s| s.near).sum();
        let all: usize = of.iter().map(|s| s.iterations).sum();
        // How they ended (round P19).
        let mut ends: Vec<&str> = of.iter().map(|s| s.end.label()).collect();
        ends.sort_unstable();
        let mut ended = String::new();
        for end in ends
            .iter()
            .copied()
            .collect::<std::collections::BTreeSet<_>>()
        {
            let n = ends.iter().filter(|e| **e == end).count();
            ended.push_str(&format!(" {end} {n};"));
        }
        lines.push(format!(
            "near ({label}) {origin}: {} searches ({begun_near} begun below 1 N), {all} \
             iterations, {near_in} below 1 N; ended:{ended}",
            of.len()
        ));
    }
    let share = |n: usize| 100.0 * n as f64 / count.max(1) as f64;
    let by =
        |f: &dyn Fn(&near_balance::IterationRecord) -> bool| near.iter().filter(|r| f(r)).count();
    for kind in [
        StepKind::Exact,
        StepKind::Shifted,
        StepKind::Positive,
        StepKind::PositiveCg,
        StepKind::Reused,
        StepKind::Steepest,
    ] {
        let n = by(&|r| r.kind == kind);
        if n > 0 {
            lines.push(format!(
                "near ({label}) steps {kind:?}: {n} ({:.0} %)",
                share(n)
            ));
        }
    }
    let fast = by(&|r| r.next_residual < 0.1 * r.residual);
    let slow = by(&|r| r.next_residual >= 0.1 * r.residual && r.next_residual < r.residual);
    let rise = by(&|r| r.next_residual >= r.residual);
    let cut = by(&|r| r.scale < 1.0);
    let switched = by(&|r| r.switched_after);
    let by_slope = by(&|r| {
        let noise = 8.0 * f64::EPSILON * r.potential.abs();
        r.change > 1e-4 * r.scale * r.slope + noise
    });
    let unresolved = by(&|r| r.predicted().abs() < 1e-12 * r.potential.abs());
    lines.push(format!(
        "near ({label}): force after the step below a tenth {fast} ({:.0} %), a tenth to one {slow} \
         ({:.0} %), not lower {rise} ({:.0} %); step cut {cut} ({:.0} %); a contact switched over \
         the step {switched} ({:.0} %); accepted by the slope, not the potential {by_slope}; \
         predicted change below the potential's resolution {unresolved}",
        share(fast),
        share(slow),
        share(rise),
        share(cut),
        share(switched)
    ));
    lines
}
