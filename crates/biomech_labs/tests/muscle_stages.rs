//! The labs of the two stage chapters: one muscle on bone, then the same
//! muscle with a tendon that stretches. Each lab is checked twice: its
//! readouts must reproduce the worked example of its chapter, and its results
//! must agree with something worked out without the lab's own code: a closed
//! form, the conservation of energy, the simulator's separate balance solver,
//! or a published measurement read from `reference/measurements/`.

use std::collections::HashMap;
use std::error::Error;
use std::path::Path;

use biomech::integrate::{dopri5, euler_step, tr_bdf2, Tolerance};
use biomech::muscle::unit::{MuscleError, MuscleParameters};
use biomech_labs::view::Frame;
use biomech_labs::{create, Lab};
use nalgebra::DVector;

type TestResult = Result<(), Box<dyn Error>>;

// The arm of both chapters, as the chapters state it.
/// Elbow to the muscle's origin and to its insertion, in metres.
const ORIGIN: f64 = 0.37;
const INSERTION: f64 = 0.047;
/// Forearm and hand together: mass (kg), centre of mass from the elbow (m)
/// and rotational inertia about the elbow (kg·m²), from de Leva's table 4
/// for a man 1.741 m tall weighing 73.0 kg.
const FOREARM_MASS: f64 = 1.6279;
const FOREARM_COM: f64 = 0.18154;
const FOREARM_INERTIA: f64 = 0.075_34;
/// Elbow to the hand's centre of mass, where the load is held, in metres.
const LOAD_DISTANCE: f64 = 0.3370;
const GRAVITY: f64 = 9.81;

fn readout(frame: &Frame, label: &str) -> Result<f64, String> {
    frame
        .readouts
        .iter()
        .find(|r| r.label == label)
        .map(|r| r.value)
        .ok_or_else(|| format!("no readout named {label}"))
}

fn close(what: &str, actual: f64, expected: f64, tolerance: f64) -> TestResult {
    if (actual - expected).abs() > tolerance || !actual.is_finite() {
        return Err(
            format!("{what}: expected {expected} within {tolerance}, found {actual}").into(),
        );
    }
    Ok(())
}

/// Checks one readout of the lab's current frame against an expected value.
fn expect(lab: &dyn Lab, label: &str, expected: f64, tolerance: f64) -> TestResult {
    close(label, readout(&lab.frame(), label)?, expected, tolerance)
}

fn set_all(lab: &mut dyn Lab, values: &[(&str, f64)]) -> TestResult {
    for (name, value) in values {
        lab.set(name, *value)?;
    }
    Ok(())
}

/// Plays a lab for `seconds` of watching, a sixtieth of a second at a time.
fn watch(lab: &mut dyn Lab, seconds: f64) -> TestResult {
    for _ in 0..(seconds * 60.0).round() as usize {
        lab.advance(1.0 / 60.0)?;
    }
    Ok(())
}

/// A lab with its controls set, played until it stops by itself.
fn played(name: &str, values: &[(&str, f64)]) -> Result<Box<dyn Lab>, Box<dyn Error>> {
    let mut lab = create(name)?;
    set_all(lab.as_mut(), values)?;
    watch(lab.as_mut(), 20.0)?;
    if lab.frame().notice.is_empty() {
        return Err(format!("{name} was still running after 20 s of watching").into());
    }
    Ok(lab)
}

/// The points of the first series of one of a lab's plots.
fn plotted(frame: &Frame, plot: &str, series: usize) -> Result<Vec<[f64; 2]>, String> {
    frame
        .plots
        .iter()
        .find(|p| p.name == plot)
        .and_then(|p| p.series.get(series))
        .map(|s| s.points.clone())
        .ok_or_else(|| format!("no series {series} in plot {plot}"))
}

/// The value of a plotted curve at `x`, by straight lines between its points.
fn along(points: &[[f64; 2]], x: f64) -> Result<f64, String> {
    points
        .windows(2)
        .find_map(|pair| match pair {
            [[x0, y0], [x1, y1]] if (*x0..=*x1).contains(&x) && x1 > x0 => {
                Some(y0 + (y1 - y0) * (x - x0) / (x1 - x0))
            }
            _ => None,
        })
        .ok_or_else(|| format!("the curve does not reach x = {x}"))
}

// ------------------------------------------------- published measurements

/// One table of `reference/measurements/` as rows of column name → text.
fn table(file: &str) -> Result<Vec<HashMap<String, String>>, Box<dyn Error>> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../reference/measurements")
        .join(file);
    let text = std::fs::read_to_string(path)?;
    // Fields may be quoted and may then hold commas and doubled quotes.
    let mut records: Vec<Vec<String>> = vec![vec![String::new()]];
    let mut quoted = false;
    let mut characters = text.chars().peekable();
    while let Some(character) = characters.next() {
        let record = records.last_mut().ok_or("no record")?;
        let field = record.last_mut().ok_or("no field")?;
        match character {
            '"' if quoted && characters.peek() == Some(&'"') => {
                field.push('"');
                characters.next();
            }
            '"' => quoted = !quoted,
            ',' if !quoted => record.push(String::new()),
            '\n' if !quoted => records.push(vec![String::new()]),
            '\r' if !quoted => {}
            other => field.push(other),
        }
    }
    let mut records = records.into_iter();
    let header = records.next().ok_or("empty table")?;
    Ok(records
        .filter(|record| record.len() == header.len())
        .map(|record| header.iter().cloned().zip(record).collect())
        .collect())
}

/// The number in `column` of the only row for which `chosen` holds.
fn published(
    file: &str,
    column: &str,
    chosen: impl Fn(&HashMap<String, String>) -> bool,
) -> Result<f64, Box<dyn Error>> {
    let rows = table(file)?;
    let mut matching = rows.iter().filter(|row| chosen(row));
    let row = matching
        .next()
        .ok_or_else(|| format!("{file}: no row matches"))?;
    if matching.next().is_some() {
        return Err(format!("{file}: more than one row matches").into());
    }
    Ok(row
        .get(column)
        .ok_or_else(|| format!("{file}: no column {column}"))?
        .parse()?)
}

fn is(row: &HashMap<String, String>, column: &str, text: &str) -> bool {
    row.get(column).is_some_and(|cell| cell == text)
}

fn starts(row: &HashMap<String, String>, column: &str, text: &str) -> bool {
    row.get(column).is_some_and(|cell| cell.starts_with(text))
}

/// The long head of the biceps as Holzbaur et al. (2005) list it in table 1:
/// maximum isometric force (N), optimal fibre length (m), tendon slack length (m).
fn biceps_long_head() -> Result<[f64; 3], Box<dyn Error>> {
    let file = "b_holzbaur2005_table1_muscle_parameters.csv";
    let cell = |column: &str| published(file, column, |row| is(row, "abbreviation", "BIClong"));
    assert_eq!(cell("pennation_rad")?, 0.0);
    Ok([
        cell("peak_force_N")?,
        cell("optimal_fiber_length_m")?,
        cell("tendon_slack_length_m")?,
    ])
}

// ------------------------------------------------ stage 1: muscle on bone

/// Length of the straight muscle at an elbow angle, by the law of cosines.
fn muscle_length(angle: f64) -> f64 {
    (ORIGIN * ORIGIN + INSERTION * INSERTION + 2.0 * ORIGIN * INSERTION * angle.cos()).sqrt()
}

#[test]
fn geometry_lab_reproduces_the_worked_example() -> TestResult {
    // Elbow at 90°, full activation, 2 kg in the hand. Every line below is a
    // line of the chapter's worked example.
    let [max_force, optimal_length, slack_length] = biceps_long_head()?;
    let length = (ORIGIN * ORIGIN + INSERTION * INSERTION).sqrt(); // 0.3730 m
    let moment_arm = ORIGIN * INSERTION / length; // 0.04663 m
    let fibre = length - slack_length; // 0.1010 m
    let (active, passive) = (0.908, 0.0076); // read from the force–length curves
    let force = max_force * (active + passive); // 571.6 N
    let torque = force * moment_arm; // 26.65 N·m
    let holding = (FOREARM_MASS * FOREARM_COM + 2.0 * LOAD_DISTANCE) * GRAVITY; // 9.511 N·m
    let needed = (holding / moment_arm / max_force - passive) / active; // 0.351
    close("length by hand", length, 0.3730, 5e-5)?;
    close("moment arm by hand", moment_arm, 0.04663, 5e-6)?;
    close("torque by hand", torque, 26.65, 0.02)?;
    close("holding torque by hand", holding, 9.511, 5e-4)?;
    close("activation by hand", needed, 0.351, 1e-3)?;

    let lab = create("muscle-on-bone-geometry")?;
    let lab = lab.as_ref();
    expect(lab, "Muscle length", 100.0 * length, 1e-9)?;
    expect(lab, "Fibre length", 100.0 * fibre, 1e-9)?;
    expect(
        lab,
        "Fibre length ÷ optimal fibre length",
        fibre / optimal_length,
        1e-9,
    )?;
    expect(lab, "Active force–length factor", active, 5e-4)?;
    expect(lab, "Passive force–length factor", passive, 5e-5)?;
    expect(lab, "Muscle force", force, 0.05)?;
    expect(
        lab,
        "Moment arm: perpendicular distance",
        100.0 * moment_arm,
        1e-9,
    )?;
    expect(
        lab,
        "Moment arm: shortening per radian",
        100.0 * moment_arm,
        1e-9,
    )?;
    expect(lab, "Muscle torque", torque, 5e-3)?;
    expect(
        lab,
        "Torque needed to hold forearm, hand and load",
        holding,
        5e-4,
    )?;
    expect(lab, "Activation needed to hold still", needed, 5e-4)?;
    Ok(())
}

#[test]
fn moment_arm_is_the_perpendicular_distance_and_the_shortening_per_radian() -> TestResult {
    // Three routes to one number at every angle: the triangle's height
    // a·b·sin θ / L, the model's joint torque per newton of tension, and the
    // rate at which the law-of-cosines length falls as the elbow bends.
    let mut lab = create("muscle-on-bone-geometry")?;
    for degrees in [0.0, 1.0, 20.0, 45.0, 73.0, 90.0, 97.0, 110.0, 130.0] {
        let angle = f64::to_radians(degrees);
        lab.set("angle", degrees)?;
        let triangle = ORIGIN * INSERTION * angle.sin() / muscle_length(angle);
        let step = 1e-6;
        let shortening = (muscle_length(angle - step) - muscle_length(angle + step)) / (2.0 * step);
        expect(
            lab.as_ref(),
            "Muscle length",
            100.0 * muscle_length(angle),
            1e-9,
        )?;
        expect(
            lab.as_ref(),
            "Moment arm: perpendicular distance",
            100.0 * triangle,
            1e-9,
        )?;
        expect(
            lab.as_ref(),
            "Moment arm: shortening per radian",
            100.0 * triangle,
            1e-9,
        )?;
        close("shortening per radian", shortening, triangle, 1e-9)?;
    }
    // The moment arm is greatest where the muscle meets the forearm at a
    // right angle, cos θ = −b/a, and there it equals the insertion distance.
    lab.set("angle", f64::to_degrees((-INSERTION / ORIGIN).acos()))?;
    expect(
        lab.as_ref(),
        "Moment arm: perpendicular distance",
        100.0 * INSERTION,
        1e-9,
    )?;
    Ok(())
}

#[test]
fn the_straight_muscle_has_the_measured_leverage_and_excursion_of_the_biceps() -> TestResult {
    // Murray et al. (2000) measured the biceps on cadaver arms: peak moment
    // arm, the average over 20°–120°, and how far the long head's fascicles
    // change length over those 100° as a fraction of their optimal length.
    let file = "a_murray2000_table2_elbow_muscle_summary.csv";
    let whole = |row: &HashMap<String, String>| is(row, "muscle", "biceps brachii");
    let peak = published(file, "peak_moment_arm_mean_m", whole)?;
    let average = published(file, "average_moment_arm_mean_m", whole)?;
    let spread = published(file, "average_moment_arm_sd_m", whole)?;
    let excursion = published("a_murray2000_text_values.csv", "value_other", |row| {
        starts(
            row,
            "quantity",
            "fascicle length change relative to optimal length over 100 deg",
        ) && is(row, "muscle", "biceps brachii long head")
    })? / 100.0;
    let [_, optimal_length, _] = biceps_long_head()?;
    // The insertion distance is the measured peak, by construction.
    close("peak moment arm", INSERTION, peak, 1e-12)?;
    // The average moment arm is the shortening divided by the angle turned.
    let shortening = muscle_length(f64::to_radians(20.0)) - muscle_length(f64::to_radians(120.0));
    let model_average = shortening / f64::to_radians(100.0);
    close("average moment arm", model_average, 0.0376, 5e-5)?;
    assert!(
        (model_average - average).abs() < spread,
        "average moment arm {model_average} m against {average} ± {spread} m"
    );
    close("fibre excursion", shortening / optimal_length, 0.565, 5e-4)?;
    close(
        "fibre excursion against Murray",
        shortening / optimal_length,
        excursion,
        0.01,
    )?;
    // The lab reports the same lengths.
    let mut lab = create("muscle-on-bone-geometry")?;
    lab.set("angle", 20.0)?;
    let long = readout(&lab.frame(), "Fibre length")?;
    lab.set("angle", 120.0)?;
    let short = readout(&lab.frame(), "Fibre length")?;
    close(
        "fibre shortening in the lab",
        (long - short) / 100.0,
        shortening,
        1e-12,
    )?;
    Ok(())
}

#[test]
fn one_muscle_against_measured_elbow_flexion_strength() -> TestResult {
    // Buchanan (1995): flexion strength of five men pooled peaks at 97° (90°
    // for a typical subject) and is half its peak at 30°. Holzbaur et al.
    // (2007): maximum flexion moment at 90°, mean of five men.
    let strength = "c_buchanan1995_text_values.csv";
    let pooled_peak = published(strength, "value", |row| {
        starts(
            row,
            "quantity",
            "elbow angle of peak maximum isometric moment, five subjects pooled",
        ) && is(row, "group", "flexion")
    })?;
    let typical_peak = published(strength, "value", |row| {
        starts(
            row,
            "quantity",
            "elbow angle of peak maximum isometric moment, typical subject",
        ) && is(row, "group", "flexion")
    })?;
    let at_thirty = published(strength, "si_value", |row| {
        starts(
            row,
            "quantity",
            "maximum moment at 30 deg flexion relative to the peak value",
        )
    })?;
    assert_eq!((pooled_peak, typical_peak, at_thirty), (97.0, 90.0, 0.5));
    let moments = "c_holzbaur2007mom_table1_max_isometric_moments.csv";
    let men = published(moments, "elbow_flexion_moment_Nm", |row| {
        is(row, "subject", "mean male") && is(row, "statistic", "mean")
    })?;
    assert_eq!(men, 79.5);

    let lab = create("muscle-on-bone-geometry")?;
    let shape = plotted(&lab.frame(), "shape", 0)?;
    let (peak_angle, peak) =
        shape.iter().fold(
            (0.0, 0.0),
            |best, [x, y]| if *y > best.1 { (*x, *y) } else { best },
        );
    close("peak of the normalised curve", peak, 1.0, 1e-12)?;
    // The model's one muscle peaks 10°–17° earlier than the measured group,
    // and has fallen further by 30°.
    close("angle of peak torque", peak_angle, 80.0, 2.0)?;
    close("torque at 30° over peak", along(&shape, 30.0)?, 0.41, 0.01)?;
    assert!(peak_angle < typical_peak && along(&shape, 30.0)? < at_thirty);
    // In size it supplies a third of what five men's whole flexor groups did.
    let torque = readout(&lab.frame(), "Muscle torque")?;
    close("share of measured strength", torque / men, 0.335, 0.005)?;
    Ok(())
}

#[test]
fn the_activation_the_lab_asks_for_balances_the_load() -> TestResult {
    // Static balance: at the activation the lab reports as needed, muscle
    // torque equals the torque of gravity on forearm, hand and load.
    let mut lab = create("muscle-on-bone-geometry")?;
    for (degrees, load) in [(90.0, 2.0), (30.0, 0.0), (60.0, 5.0), (110.0, 1.0)] {
        set_all(lab.as_mut(), &[("angle", degrees), ("load", load)])?;
        let frame = lab.frame();
        let needed = readout(&frame, "Activation needed to hold still")?;
        let holding = readout(&frame, "Torque needed to hold forearm, hand and load")?;
        let by_hand = (FOREARM_MASS * FOREARM_COM + load * LOAD_DISTANCE)
            * GRAVITY
            * f64::to_radians(degrees).sin();
        close("holding torque", holding, by_hand, 2e-4)?;
        assert!(
            needed > 0.0 && needed < 1.0,
            "{degrees}°, {load} kg needs {needed}"
        );
        lab.set("activation", needed)?;
        expect(lab.as_ref(), "Muscle torque", holding, 1e-9)?;
    }
    // With the arm straight nothing needs holding, and the muscle has no leverage.
    set_all(lab.as_mut(), &[("angle", 0.0), ("activation", 1.0)])?;
    expect(lab.as_ref(), "Muscle torque", 0.0, 1e-9)?;
    expect(lab.as_ref(), "Activation needed to hold still", 0.0, 0.0)?;
    Ok(())
}

#[test]
fn lift_lab_reproduces_the_worked_example() -> TestResult {
    // Released at 20° with 2 kg in the hand and the muscle at rest.
    let [max_force, _, _] = biceps_long_head()?;
    let inertia = FOREARM_INERTIA + 2.0 * LOAD_DISTANCE * LOAD_DISTANCE; // 0.3025 kg·m²
    let weight_moment = (FOREARM_MASS * FOREARM_COM + 2.0 * LOAD_DISTANCE) * GRAVITY; // 9.511 N·m
    let start = f64::to_radians(20.0);
    let moment_arm = ORIGIN * INSERTION * start.sin() / muscle_length(start); // 0.01435 m
    let force = max_force * (0.01 * 0.736 + 0.0838); // 56.9 N at the resting activation
    let acceleration = (force * moment_arm - weight_moment * start.sin()) / inertia; // −8.05 rad/s²
    close("inertia by hand", inertia, 0.3025, 5e-5)?;
    close("acceleration by hand", acceleration, -8.05, 0.01)?;

    let mut lab = create("muscle-on-bone-lift")?;
    expect(lab.as_ref(), "Elbow angle", 20.0, 1e-12)?;
    expect(lab.as_ref(), "Muscle force", force, 0.05)?;
    expect(lab.as_ref(), "Muscle torque", force * moment_arm, 1e-3)?;
    expect(lab.as_ref(), "Angular acceleration", acceleration, 5e-3)?;

    // Full excitation carries the forearm to 130° in 0.524 s.
    watch(lab.as_mut(), 20.0)?;
    let frame = lab.frame();
    assert!(frame.notice.contains("130°"), "{}", frame.notice);
    close("time of arrival", frame.time, 0.524, 5e-4)?;
    expect(lab.as_ref(), "Elbow angle", 130.0, 1e-9)?;
    let speed = readout(&frame, "Angular velocity")?;
    close("angular velocity", speed, 6.66, 5e-3)?;
    // The energy account of the chapter, line by line.
    let raised = weight_moment * (start.cos() - f64::to_radians(130.0).cos()); // 15.05 J
    expect(lab.as_ref(), "Gravitational energy gained", raised, 2e-3)?;
    close("gravitational energy by hand", raised, 15.05, 5e-3)?;
    expect(
        lab.as_ref(),
        "Kinetic energy gained",
        0.5 * inertia * speed * speed,
        2e-3,
    )?;
    expect(lab.as_ref(), "Kinetic energy gained", 6.71, 5e-3)?;
    expect(lab.as_ref(), "Passive fibre energy gained", -0.89, 5e-3)?;
    expect(lab.as_ref(), "Work done by the active fibres", 20.87, 5e-3)?;
    Ok(())
}

#[test]
fn work_of_the_active_fibres_equals_the_energy_the_arm_gains() -> TestResult {
    // Nothing else gives or takes energy in either stage, so what the arm, the
    // passive fibres and the tendon gain must be what the active fibres did.
    // The work is added up along the way from force times shortening speed;
    // the energies are read from the state at the end.
    let cases: [&[(&str, f64)]; 5] = [
        &[],
        &[("excitation", 0.45)],
        &[("excitation", 0.2), ("load", 0.0)],
        &[("excitation", 1.0), ("load", 6.0)],
        &[("excitation", 0.3)],
    ];
    for (name, parts) in [
        (
            "muscle-on-bone-lift",
            vec![
                "Kinetic energy gained",
                "Gravitational energy gained",
                "Passive fibre energy gained",
            ],
        ),
        (
            "muscle-tendon-lift",
            vec![
                "Kinetic energy gained",
                "Gravitational energy gained",
                "Passive fibre energy gained",
                "Tendon energy gained",
            ],
        ),
    ] {
        for values in cases {
            let lab = played(name, values)?;
            let frame = lab.frame();
            let work = readout(&frame, "Work done by the active fibres")?;
            let mut gained = 0.0;
            for part in &parts {
                gained += readout(&frame, part)?;
            }
            assert!(
                (gained - work).abs() < 1e-6 * work.abs().max(1.0),
                "{name} {values:?}: gained {gained} J, work {work} J"
            );
            expect(
                lab.as_ref(),
                "Energy gained minus work done",
                0.0,
                1e-6 * work.abs().max(1.0),
            )?;
        }
    }
    Ok(())
}

#[test]
fn the_forearm_comes_to_rest_where_the_static_balance_says() -> TestResult {
    // At excitation 0.45 with 2 kg the forearm rises past the balance angle,
    // swings back and settles. Held-still statics (the first lab) must give
    // the same angle: the one at which 0.45 is the activation needed to hold.
    let lift = played("muscle-on-bone-lift", &[("excitation", 0.45)])?;
    let frame = lift.frame();
    assert!(frame.notice.contains("4 s"), "{}", frame.notice);
    let settled = readout(&frame, "Elbow angle")?;
    assert!(readout(&frame, "Angular velocity")?.abs() < 0.1);
    let mut statics = create("muscle-on-bone-geometry")?;
    // Find the balance angle beyond the peak of the torque curve by halving.
    let (mut low, mut high) = (90.0, 130.0);
    for _ in 0..40 {
        let middle = 0.5 * (low + high);
        statics.set("angle", middle)?;
        if readout(&statics.frame(), "Activation needed to hold still")? < 0.45 {
            low = middle;
        } else {
            high = middle;
        }
    }
    close("balance angle from statics", low, 114.5, 0.05)?;
    close("angle the lift settles at", settled, low, 0.5)?;
    // Below the activation needed at the start, the forearm falls instead.
    let fallen = played("muscle-on-bone-lift", &[("excitation", 0.36)])?;
    assert!(fallen.frame().notice.contains("straight"));
    statics.set("angle", 20.0)?;
    expect(
        statics.as_ref(),
        "Activation needed to hold still",
        0.380,
        5e-4,
    )?;
    Ok(())
}

#[test]
fn stage_one_chapter_states_what_its_labs_show() -> TestResult {
    // The table of the chapter: full activation, held still at seven angles.
    // Columns: angle, muscle length (cm), fibre length ÷ optimal, active
    // factor, passive factor, force (N), moment arm (cm), torque (N·m).
    let rows = [
        [0.0, 41.70, 1.250, 0.690, 0.097, 491.0, 0.0, 0.0],
        [30.0, 41.14, 1.202, 0.791, 0.070, 537.4, 2.114, 11.36],
        [60.0, 39.56, 1.066, 0.984, 0.028, 631.8, 3.807, 24.05],
        [80.0, 38.10, 0.940, 0.971, 0.012, 613.9, 4.495, 27.60],
        [90.0, 37.30, 0.870, 0.908, 0.008, 571.6, 4.663, 26.65],
        [120.0, 34.89, 0.663, 0.570, 0.002, 356.9, 4.317, 15.41],
        [130.0, 34.17, 0.601, 0.306, 0.001, 191.5, 3.899, 7.47],
    ];
    let mut lab = create("muscle-on-bone-geometry")?;
    for [angle, length, ratio, active, passive, force, arm, torque] in rows {
        lab.set("angle", angle)?;
        let lab = lab.as_ref();
        expect(lab, "Muscle length", length, 5e-3)?;
        expect(lab, "Fibre length ÷ optimal fibre length", ratio, 5e-4)?;
        expect(lab, "Active force–length factor", active, 5e-4)?;
        expect(lab, "Passive force–length factor", passive, 5e-4)?;
        expect(lab, "Muscle force", force, 0.05)?;
        expect(lab, "Moment arm: perpendicular distance", arm, 5e-4)?;
        expect(lab, "Muscle torque", torque, 5e-3)?;
    }
    // The fibres are at their optimal length near 71°; the moment arm is
    // greatest, and equal to the insertion distance, at 97°.
    lab.set("angle", 71.0)?;
    expect(
        lab.as_ref(),
        "Fibre length ÷ optimal fibre length",
        1.0,
        2e-3,
    )?;
    lab.set("angle", 97.0)?;
    expect(
        lab.as_ref(),
        "Moment arm: perpendicular distance",
        4.700,
        5e-4,
    )?;
    // The heaviest load: 7 kg can be held at 90°, 7.5 kg cannot.
    set_all(lab.as_mut(), &[("angle", 90.0), ("load", 7.0)])?;
    expect(lab.as_ref(), "Activation needed to hold still", 0.977, 5e-4)?;
    lab.set("load", 7.5)?;
    expect(lab.as_ref(), "Activation needed to hold still", 1.039, 5e-4)?;
    // With 2 kg and activation 0.35 the muscle wins between about 40° and 89°.
    set_all(lab.as_mut(), &[("load", 2.0), ("activation", 0.35)])?;
    let frame = lab.frame();
    let muscle = plotted(&frame, "torque", 0)?;
    let needed = plotted(&frame, "torque", 1)?;
    let wins = |angle: f64| -> Result<bool, String> {
        Ok(along(&muscle, angle)? > along(&needed, angle)?)
    };
    assert!(!wins(38.0)? && wins(42.0)? && wins(87.0)? && !wins(91.0)?);

    // The lift without a load, and the lift that just succeeds.
    let unloaded = played("muscle-on-bone-lift", &[("load", 0.0)])?;
    close("unloaded arrival", unloaded.frame().time, 0.237, 5e-4)?;
    expect(unloaded.as_ref(), "Angular velocity", 14.49, 5e-3)?;
    expect(unloaded.as_ref(), "Kinetic energy gained", 7.912, 5e-4)?;
    expect(
        unloaded.as_ref(),
        "Gravitational energy gained",
        4.588,
        5e-4,
    )?;
    let loaded = played("muscle-on-bone-lift", &[])?;
    expect(loaded.as_ref(), "Force–velocity factor", 0.508, 5e-4)?;
    expect(
        loaded.as_ref(),
        "Fibre length ÷ optimal fibre length",
        0.601,
        5e-4,
    )?;
    let slow = played("muscle-on-bone-lift", &[("excitation", 0.45)])?;
    let frame = slow.frame();
    let highest = plotted(&frame, "angle", 0)?
        .iter()
        .fold(0.0, |best: f64, [_, angle]| best.max(*angle));
    assert!(highest > 120.0 && highest < 130.0, "swung to {highest}°");
    expect(slow.as_ref(), "Elbow angle", 114.6, 0.1)?;
    expect(slow.as_ref(), "Kinetic energy gained", 0.0, 1e-3)?;

    // The four elbow flexors of Holzbaur et al. (2005): maximum isometric
    // force times average moment arm, and the long head's part of the sum.
    let file = "b_holzbaur2005_table1_muscle_parameters.csv";
    let mut products = Vec::new();
    for muscle in ["BIClong", "BICshort", "BRA", "BRD"] {
        let cell = |column: &str| published(file, column, |row| is(row, "abbreviation", muscle));
        products.push(cell("peak_force_N")? * cell("average_moment_arm_m")?);
    }
    for (product, printed) in products.iter().zip([22.5, 15.7, 17.8, 14.9]) {
        close("force times average moment arm", *product, printed, 0.05)?;
    }
    let total: f64 = products.iter().sum();
    close("the four flexors together", total, 71.0, 0.5)?;
    close(
        "the long head's part",
        products.first().map_or(0.0, |long| long / total),
        0.32,
        5e-3,
    )?;
    Ok(())
}

// ------------------------------------------- stage 2: muscle, tendon, bone

/// The muscle of both chapters, built from the published table.
fn muscle() -> Result<MuscleParameters, Box<dyn Error>> {
    let [max_force, optimal_length, slack_length] = biceps_long_head()?;
    Ok(MuscleParameters::new(
        max_force,
        optimal_length,
        slack_length,
        0.0,
    ))
}

#[test]
fn fixed_end_lab_reproduces_the_worked_example() -> TestResult {
    // Elbow locked at 70°, excitation stepped from rest to 1.
    let [max_force, optimal_length, slack_length] = biceps_long_head()?;
    let length = muscle_length(f64::to_radians(70.0)); // 0.3886 m
    close("muscle length by hand", length, 0.3886, 5e-5)?;
    let mut lab = create("fixed-end-contraction")?;
    expect(lab.as_ref(), "Fibre length", 11.56, 5e-3)?;
    expect(lab.as_ref(), "Tendon length", 27.30, 5e-3)?;
    watch(lab.as_mut(), 20.0)?;
    let frame = lab.frame();
    expect(lab.as_ref(), "Activation", 1.0, 1e-6)?;
    expect(lab.as_ref(), "Force on the bones", 586.7, 0.05)?;
    expect(
        lab.as_ref(),
        "Force with a tendon that cannot stretch",
        636.5,
        0.05,
    )?;
    expect(
        lab.as_ref(),
        "Fibres shorter than at the start by",
        11.98,
        5e-3,
    )?;
    expect(lab.as_ref(), "Tendon strain", 4.76, 5e-3)?;
    // Fibre and tendon share the fixed length between them.
    let fibre = readout(&frame, "Fibre length")? / 100.0;
    let tendon = readout(&frame, "Tendon length")? / 100.0;
    close("fibre plus tendon", fibre + tendon, length, 1e-12)?;
    // The balance can be checked by hand from the lab's own numbers. Tendon:
    // F = F0 · 0.2 · (e^(k·strain) − 1) with k = ln 6 / 0.049.
    let strain = tendon / slack_length - 1.0;
    let stiffness = 6.0_f64.ln() / 0.049;
    let tendon_force = max_force * 0.2 * ((stiffness * strain).exp() - 1.0);
    // Fibres, at rest in the end: F = F0 · (activation × active factor + passive factor).
    let fibre_force = max_force
        * (readout(&frame, "Active force–length factor")?
            + readout(&frame, "Passive force–length factor")?);
    close("tendon force by hand", tendon_force, 586.7, 0.05)?;
    close("fibre force by hand", fibre_force, 586.7, 0.05)?;
    expect(lab.as_ref(), "Force–velocity factor", 1.0, 1e-6)?;
    // With the chapter's rounded numbers: strain 4.76 %, factors 0.931 and 0.0089.
    close(
        "tendon force from rounded numbers",
        max_force * 0.2 * ((36.57_f64 * 0.0476).exp() - 1.0),
        586.7,
        0.5,
    )?;
    close(
        "fibre force from rounded numbers",
        max_force * (0.931 + 0.0089),
        586.7,
        0.2,
    )?;
    close(
        "shortening over optimal length",
        readout(&frame, "Fibres shorter than at the start by")? / 1000.0 / optimal_length,
        0.103,
        5e-4,
    )?;
    Ok(())
}

#[test]
fn the_contraction_ends_at_the_balance_found_by_a_separate_search() -> TestResult {
    // The lab reaches its steady state by stepping the tendon force through
    // time. The simulator also has a solver that searches for the balance
    // directly, by halving an interval of tendon force. They must agree.
    let muscle = muscle()?;
    let mut lab = create("fixed-end-contraction")?;
    for (degrees, excitation) in [
        (70.0, 1.0),
        (30.0, 1.0),
        (110.0, 0.6),
        (5.0, 0.3),
        (130.0, 1.0),
    ] {
        set_all(
            lab.as_mut(),
            &[("angle", degrees), ("excitation", excitation)],
        )?;
        watch(lab.as_mut(), 20.0)?;
        let balance =
            muscle.equilibrium(muscle_length(f64::to_radians(degrees)), 0.0, excitation)?;
        expect(
            lab.as_ref(),
            "Force on the bones",
            balance.tendon_force,
            1e-4,
        )?;
        expect(
            lab.as_ref(),
            "Fibre length",
            100.0 * balance.fiber_length,
            1e-6,
        )?;
        expect(
            lab.as_ref(),
            "Tendon strain",
            100.0 * balance.tendon_strain,
            1e-6,
        )?;
        // The steady torque curve is drawn from the same balance.
        let frame = lab.frame();
        let curve = plotted(&frame, "torque", 0)?;
        close(
            "torque on the plotted curve",
            along(&curve, degrees)?,
            readout(&frame, "Muscle torque")?,
            1e-4,
        )?;
    }
    Ok(())
}

#[test]
fn energy_stored_in_the_tendon_was_work_done_by_the_active_fibres() -> TestResult {
    // With both ends held, the active fibres' work can only go into the two
    // springs. The tendon's share has a closed form: the area under
    // F0 · 0.2 · (e^(k·s) − 1) between the strains at the start and the end.
    let [max_force, _, slack_length] = biceps_long_head()?;
    let mut lab = create("fixed-end-contraction")?;
    let before = readout(&lab.frame(), "Tendon strain")? / 100.0;
    watch(lab.as_mut(), 20.0)?;
    let frame = lab.frame();
    let after = readout(&frame, "Tendon strain")? / 100.0;
    let k = 6.0_f64.ln() / 0.049;
    let area = |strain: f64| 0.2 * ((k * strain).exp() / k - strain);
    let stored = max_force * slack_length * (area(after) - area(before));
    close("tendon energy by the closed form", stored, 2.74, 5e-3)?;
    expect(lab.as_ref(), "Tendon energy gained", stored, 1e-6)?;
    let work = readout(&frame, "Work done by the active fibres")?;
    let passive = readout(&frame, "Passive fibre energy gained")?;
    close("work against stored energy", work, stored + passive, 1e-6)?;
    close("work done", work, 2.64, 5e-3)?;
    // Relax again: the tendon gives its energy back, and the fibres, still
    // partly active while they are stretched, take it in as negative work.
    lab.reset();
    watch(lab.as_mut(), 6.0)?;
    lab.set("excitation", 0.01)?;
    watch(lab.as_mut(), 9.0)?;
    expect(lab.as_ref(), "Tendon energy gained", 0.0, 2e-3)?;
    expect(lab.as_ref(), "Work done by the active fibres", 0.0, 2e-3)?;
    expect(
        lab.as_ref(),
        "Fibres shorter than at the start by",
        0.0,
        0.02,
    )?;
    Ok(())
}

#[test]
fn a_stiffer_tendon_brings_back_the_muscle_on_bone() -> TestResult {
    // As the tendon's stretch at maximum force shrinks, the fixed-end
    // contraction approaches the one with a tendon that cannot stretch.
    let mut gaps = Vec::new();
    for strain in [10.0, 4.9, 2.0, 1.0] {
        let lab = played("fixed-end-contraction", &[("strain", strain)])?;
        let frame = lab.frame();
        let rigid = readout(&frame, "Force with a tendon that cannot stretch")?;
        gaps.push((rigid - readout(&frame, "Force on the bones")?).abs() / rigid);
    }
    assert!(
        gaps.windows(2)
            .all(|pair| matches!(pair, [wide, narrow] if narrow < wide)),
        "{gaps:?}"
    );
    assert!(gaps.last().is_some_and(|gap| *gap < 0.01), "{gaps:?}");
    // The same holds for the lift: its time of arrival closes in on stage 1.
    let rigid = played("muscle-on-bone-lift", &[])?.frame().time;
    let mut late = Vec::new();
    for strain in [4.9, 2.0, 1.0] {
        late.push(
            (played("muscle-tendon-lift", &[("strain", strain)])?
                .frame()
                .time
                - rigid)
                .abs(),
        );
    }
    assert!(
        late.windows(2)
            .all(|pair| matches!(pair, [far, near] if near < far)),
        "{late:?}"
    );
    assert!(late.last().is_some_and(|gap| *gap < 0.01), "{late:?}");
    Ok(())
}

#[test]
fn tendon_lift_lab_reproduces_the_worked_example() -> TestResult {
    // The lift of stage 1 with the tendon as a spring: the forearm arrives at
    // 130° 24 ms sooner and a little slower.
    let mut lab = create("muscle-tendon-lift")?;
    expect(
        lab.as_ref(),
        "Tendon stretch at maximum force ÷ optimal fibre length",
        0.115,
        5e-4,
    )?;
    close("stretch ratio by hand", 0.049 * 0.272 / 0.116, 0.115, 5e-4)?;
    // Before anything moves the resting fibres already hold the tendon stretched.
    expect(lab.as_ref(), "Tendon strain", 0.92, 5e-3)?;
    watch(lab.as_mut(), 20.0)?;
    let frame = lab.frame();
    assert!(frame.notice.contains("130°"), "{}", frame.notice);
    close("time of arrival", frame.time, 0.500, 5e-4)?;
    expect(lab.as_ref(), "Elbow angle", 130.0, 1e-9)?;
    expect(
        lab.as_ref(),
        "Elbow angle with a tendon that cannot stretch",
        120.6,
        0.05,
    )?;
    expect(lab.as_ref(), "Angular velocity", 6.56, 5e-3)?;
    let raised = (FOREARM_MASS * FOREARM_COM + 2.0 * LOAD_DISTANCE)
        * GRAVITY
        * (f64::to_radians(20.0).cos() - f64::to_radians(130.0).cos());
    expect(lab.as_ref(), "Gravitational energy gained", raised, 2e-3)?;
    expect(lab.as_ref(), "Kinetic energy gained", 6.52, 5e-3)?;
    expect(lab.as_ref(), "Tendon energy gained", 0.06, 5e-3)?;
    expect(lab.as_ref(), "Passive fibre energy gained", -0.77, 5e-3)?;
    expect(lab.as_ref(), "Work done by the active fibres", 20.85, 5e-3)?;
    // On the way the tendon held far more than it ends with: it was loaded
    // early, while the forearm had barely moved, and gave the energy back.
    let stored = plotted(&frame, "energy", 2)?;
    let (when, most) = stored.iter().fold(
        (0.0, 0.0),
        |best, [t, e]| if *e > best.1 { (*t, *e) } else { best },
    );
    close("most energy in the tendon", most, 2.63, 0.01)?;
    close("when the tendon held most", when, 0.133, 0.005)?;
    Ok(())
}

#[test]
fn tendon_strain_and_stretch_against_measurement() -> TestResult {
    // Strain at maximum isometric force. The model's tendon reaches 4.9 % at
    // one maximum isometric force; at 70° the fibres, having shortened, give
    // a little less and the tendon stops at 4.76 %.
    let lab = played("fixed-end-contraction", &[])?;
    let strain = readout(&lab.frame(), "Tendon strain")? / 100.0;
    let tendons = "d_multi_tendon_properties.csv";
    let measured = |source: &'static str, condition: &'static str, tendon: &'static str| {
        published(tendons, "strain_frac", move |row| {
            is(row, "source_id", source)
                && starts(row, "condition", condition)
                && starts(row, "tendon", tendon)
        })
    };
    // Calf: aponeurosis and Achilles tendon at maximal voluntary effort
    // (Magnusson et al. 2001), two measuring sites.
    let calf = [
        measured(
            "magnusson2001",
            "maximal",
            "triceps surae aponeurosis and Achilles tendon, proximal",
        )?,
        measured(
            "magnusson2001",
            "maximal",
            "triceps surae aponeurosis and Achilles tendon, distal",
        )?,
    ];
    assert_eq!(calf, [0.044, 0.056]);
    // Shin: tibialis anterior tendon at the greatest stimulated load (Maganaris & Paul 1999).
    let shin = measured("maganaris1999", "stimulation at 150 V", "tibialis anterior")?;
    // Fingers: flexor tendons at the predicted maximum muscle tension (Ward et al. 2006).
    let fingers = measured(
        "ward2006",
        "loaded to predicted maximum",
        "flexor digitorum",
    )?;
    assert_eq!((shin, fingers), (0.025, 0.012));
    assert!(calf.iter().any(|low| *low < strain) && calf.iter().any(|high| strain < *high));
    assert!(strain > shin && strain > fingers);

    // Stretch of the distal biceps tendon in steady isometric contractions at
    // 70° (Smart et al. 2021), against the model's curve at the same angle.
    let curve = plotted(&lab.frame(), "elongation", 0)?;
    let stretch = "d_smart2021_text_elongation_force.csv";
    let smart = |group: &'static str, level: &'static str, column: &'static str| {
        published(stretch, column, move |row| {
            is(row, "group", group) && is(row, "force_level", level)
        })
    };
    for (group, level, percent, model, deviations) in [
        ("young males", "60% MVC", 60.0, 9.0, 1.18),
        ("young males", "80% MVC", 80.0, 10.6, 1.10),
        (
            "all three groups (did not differ)",
            "5% MVC",
            5.0,
            0.6,
            1.13,
        ),
        (
            "all three groups (did not differ)",
            "10% MVC",
            10.0,
            1.9,
            0.86,
        ),
    ] {
        let mean = 1000.0 * smart(group, level, "elongation_m")?;
        let spread = 1000.0 * smart(group, level, "elongation_sd_m")?;
        let ours = along(&curve, percent)?;
        close(level, ours, model, 0.05)?;
        // The model's tendon stretches less than the measured one, by about
        // one standard deviation of the measured group.
        close(level, (mean - ours) / spread, deviations, 0.02)?;
    }
    // The lab plots the same published points.
    let shown = plotted(&lab.frame(), "elongation", 1)?;
    assert_eq!(
        shown,
        vec![[5.0, 2.78], [10.0, 3.98], [60.0, 13.88], [80.0, 15.47]]
    );
    Ok(())
}

#[test]
fn fibre_lengths_against_measurements_in_living_arms() -> TestResult {
    // Resting fibre length at the three elbow angles of Nelson et al. (2016),
    // who measured the long head's fascicles by ultrasound in relaxed arms.
    let mut lab = create("fixed-end-contraction")?;
    lab.set("excitation", 0.01)?;
    let mut resting = |degrees: f64| -> Result<f64, Box<dyn Error>> {
        lab.set("angle", degrees)?;
        Ok(readout(&lab.frame(), "Fibre length")? / 100.0)
    };
    let (extended, neutral, flexed) = (resting(25.0)?, resting(55.0)?, resting(80.0)?);
    let nelson = "f_nelson2016_fascicle_length_vs_elbow.csv";
    let long_head = |row: &HashMap<String, String>| is(row, "muscle", "biceps brachii long head");
    let change = published(
        nelson,
        "fascicle_length_change_with_elbow_extension_mean_m",
        |row| long_head(row) && starts(row, "statistic", "mean change"),
    )?;
    let shortest = published(nelson, "fascicle_length_min_m", |row| {
        long_head(row) && starts(row, "statistic", "range")
    })?;
    let longest = published(nelson, "fascicle_length_max_m", |row| {
        long_head(row) && starts(row, "statistic", "range")
    })?;
    assert_eq!(change, 0.025);
    for (length, printed) in [(extended, 0.1387), (neutral, 0.1254), (flexed, 0.1082)] {
        close("resting fibre length", length, printed, 5e-5)?;
    }
    for length in [extended, neutral, flexed] {
        assert!(
            shortest < length && length < longest,
            "{length} m outside {shortest}–{longest} m"
        );
    }
    // The model's fibres change length by 3.0 cm where 2.5 cm was measured.
    close(
        "fibre length change, 80° to 25°",
        extended - flexed,
        0.0305,
        1e-4,
    )?;
    close(
        "model over measured",
        (extended - flexed) / change,
        1.22,
        0.01,
    )?;

    // Shortening during elbow flexion from 7° to 86° under light loads
    // (Pappas et al. 2002), measured by MRI along the muscle's centreline at
    // its middle, as a fraction of the starting length.
    let pappas = "f_pappas2002_biceps_shortening.csv";
    for (level, model) in [("0.05", 0.277), ("0.15", 0.284)] {
        let middle = |row: &HashMap<String, String>| {
            is(row, "measurement_line", "centerline")
                && is(row, "load_level_frac", level)
                && is(row, "position_from_distal_tendon_frac", "0.5")
        };
        let mean = published(pappas, "shortening_mean_frac", middle)?;
        let spread = published(pappas, "shortening_sd_frac", middle)?;
        let start = published(pappas, "elbow_angle_start_rad", middle)?;
        let end = published(pappas, "elbow_angle_end_rad", middle)?;
        lab.set("excitation", level.parse()?)?;
        let mut steady = |angle: f64| -> Result<f64, Box<dyn Error>> {
            lab.set("angle", f64::to_degrees(angle))?;
            watch(lab.as_mut(), 20.0)?;
            Ok(readout(&lab.frame(), "Fibre length")?)
        };
        let shortening = 1.0 - steady(end)? / steady(start)?;
        close("fibre shortening, 7° to 86°", shortening, model, 2e-3)?;
        assert!(
            (shortening - mean).abs() < spread,
            "{shortening} against {mean} ± {spread}"
        );
    }
    Ok(())
}

/// Rate of change of the normalised tendon force with the elbow locked at 70°.
fn tendon_force_rate(
    muscle: &MuscleParameters,
    activation: f64,
    force: f64,
) -> Result<f64, MuscleError> {
    let length = muscle_length(f64::to_radians(70.0));
    Ok(muscle.tendon_force_rate(length, 0.0, activation, force)?.0)
}

#[test]
fn a_resting_muscle_on_a_stretchy_tendon_is_stiff_to_step() -> TestResult {
    // The numbers of the chapter's section on stiffness. With the elbow
    // locked, a small error in the tendon force dies away at a rate λ: the
    // slope of the force's rate of change against the force itself.
    let muscle = muscle()?;
    let length = muscle_length(f64::to_radians(70.0));
    let decay = |activation: f64| -> Result<(f64, f64), MuscleError> {
        let balance =
            muscle.equilibrium(length, 0.0, activation)?.tendon_force / muscle.max_isometric_force;
        let step = 1e-7;
        let slope = (tendon_force_rate(&muscle, activation, balance + step)?
            - tendon_force_rate(&muscle, activation, balance - step)?)
            / (2.0 * step);
        Ok((balance, -slope))
    };
    let (rest, fast) = decay(0.01)?;
    let (_, slow) = decay(1.0)?;
    close("decay rate at rest", fast, 1500.0, 5.0)?;
    close("decay rate fully active", slow, 82.4, 0.5)?;

    // Explicit Euler multiplies an error by (1 − hλ) each step, so it needs
    // h < 2/λ = 1.3 ms at rest. Start 1 % away from the balance.
    let mut rate = |_: f64, y: &DVector<f64>| -> Result<DVector<f64>, MuscleError> {
        let force = y.get(0).copied().unwrap_or(f64::NAN);
        Ok(DVector::from_element(
            1,
            tendon_force_rate(&muscle, 0.01, force)?,
        ))
    };
    let mut error_after = |step: f64, steps: usize| -> Result<f64, MuscleError> {
        let mut state = DVector::from_element(1, rest * 1.01);
        for _ in 0..steps {
            state = euler_step(&mut rate, 0.0, &state, step)?;
        }
        Ok((state.get(0).copied().unwrap_or(f64::NAN) - rest).abs())
    };
    close("limit on the Euler step", 2.0 / fast, 0.0013, 5e-5)?;
    assert!(
        error_after(0.001, 20)? < 1e-6 * rest,
        "a 1 ms step should settle"
    );
    // A 2 ms step is past the limit: the error grows until the tendon force
    // leaves the range in which the curves are defined.
    let unstable = match error_after(0.002, 200) {
        Err(_) => true,
        Ok(error) => error.is_nan() || error >= rest,
    };
    assert!(unstable, "a 2 ms step should not settle");

    // Over one second of rest an adaptive explicit rule is held to short
    // steps by stability; an implicit rule is not.
    let tolerance = Tolerance {
        absolute: 1e-6,
        relative: 1e-6,
    };
    let start = DVector::from_element(1, rest);
    let mut explicit = 0;
    dopri5(&mut rate, 0.0, 1.0, &start, tolerance, &mut |_, _| {
        explicit += 1
    })?;
    let (_, implicit) = tr_bdf2(&mut rate, 0.0, 1.0, &start, tolerance, &mut |_, _| {})?;
    assert!(
        (430..=460).contains(&explicit),
        "explicit steps: {explicit}"
    );
    assert_eq!(implicit.accepted_steps, 4);
    // Fully active, the same explicit rule needs far fewer.
    let mut active_rate = |_: f64, y: &DVector<f64>| -> Result<DVector<f64>, MuscleError> {
        let force = y.get(0).copied().unwrap_or(f64::NAN);
        Ok(DVector::from_element(
            1,
            tendon_force_rate(&muscle, 1.0, force)?,
        ))
    };
    let full = muscle.equilibrium(length, 0.0, 1.0)?.tendon_force / muscle.max_isometric_force;
    let mut relaxed = 0;
    dopri5(
        &mut active_rate,
        0.0,
        1.0,
        &DVector::from_element(1, full),
        tolerance,
        &mut |_, _| relaxed += 1,
    )?;
    assert!(
        (15..20).contains(&relaxed),
        "explicit steps when fully active: {relaxed}"
    );
    // A tendon five times as stiff corrects its errors five times as fast.
    let mut stiff = muscle;
    stiff.tendon_strain_at_one_norm_force = 0.01;
    let balance = stiff.equilibrium(length, 0.0, 0.01)?.tendon_force / stiff.max_isometric_force;
    let slope = (stiff
        .tendon_force_rate(length, 0.0, 0.01, balance + 1e-7)?
        .0
        - stiff
            .tendon_force_rate(length, 0.0, 0.01, balance - 1e-7)?
            .0)
        / 2e-7;
    close("decay rate at rest, stiff tendon", -slope, 7200.0, 50.0)?;
    close(
        "limit on the Euler step, stiff tendon",
        -2.0 / slope,
        0.00028,
        5e-6,
    )?;
    Ok(())
}

#[test]
fn stage_two_chapter_states_what_its_labs_show() -> TestResult {
    // The delay: 0.05 s after the step.
    let mut lab = create("fixed-end-contraction")?;
    for _ in 0..10 {
        lab.advance(0.05)?; // ten presses of Step
    }
    close("time after ten steps", lab.frame().time, 0.05, 1e-9)?;
    expect(lab.as_ref(), "Force on the bones", 435.5, 0.05)?;
    expect(
        lab.as_ref(),
        "Force with a tendon that cannot stretch",
        545.2,
        0.05,
    )?;
    expect(lab.as_ref(), "Force–velocity factor", 0.852, 5e-4)?;
    // Elbow locked at 30°, where the fibres of stage 1 are too long.
    let long = played("fixed-end-contraction", &[("angle", 30.0)])?;
    expect(long.as_ref(), "Force on the bones", 623.9, 0.05)?;
    expect(
        long.as_ref(),
        "Force with a tendon that cannot stretch",
        537.4,
        0.05,
    )?;
    expect(
        long.as_ref(),
        "Fibres shorter than at the start by",
        11.09,
        5e-3,
    )?;
    expect(
        long.as_ref(),
        "Fibre length ÷ optimal fibre length",
        1.087,
        5e-4,
    )?;
    // The steady torque curves: the table of the chapter, their crossing and their peaks.
    let frame = long.frame();
    let stretchy = plotted(&frame, "torque", 0)?;
    let rigid = plotted(&frame, "torque", 1)?;
    for (angle, cord, spring) in [
        (30.0, 11.36, 13.19),
        (60.0, 24.05, 23.59),
        (75.0, 27.43, 24.74),
        (90.0, 26.65, 23.40),
        (110.0, 21.45, 14.73),
    ] {
        close("torque with a cord", along(&rigid, angle)?, cord, 5e-3)?;
        close(
            "torque with a spring",
            along(&stretchy, angle)?,
            spring,
            5e-3,
        )?;
    }
    assert!(along(&stretchy, 55.0)? > along(&rigid, 55.0)?);
    assert!(along(&stretchy, 60.0)? < along(&rigid, 60.0)?);
    let peak = |curve: &[[f64; 2]]| {
        curve.iter().fold(
            [0.0, 0.0],
            |best, point| if point[1] > best[1] { *point } else { best },
        )
    };
    assert_eq!(
        peak(&stretchy).map(|v| (v * 10.0).round() / 10.0),
        [75.0, 24.7]
    );
    assert_eq!(
        peak(&rigid).map(|v| (v * 10.0).round() / 10.0),
        [80.0, 27.6]
    );
    // Stiffer and softer tendons at 70°.
    for (strain, shortening, force) in [(1.0, 2.53, 631.3), (10.0, 22.98, 518.8)] {
        let lab = played("fixed-end-contraction", &[("strain", strain)])?;
        expect(
            lab.as_ref(),
            "Fibres shorter than at the start by",
            shortening,
            5e-3,
        )?;
        expect(lab.as_ref(), "Force on the bones", force, 0.05)?;
    }

    // Tendon against fibre for the two muscles of the chapter's table.
    let file = "b_holzbaur2005_table1_muscle_parameters.csv";
    for (muscle, ratio, stretch) in [("BIClong", 2.34, 0.115), ("BRA", 0.63, 0.031)] {
        let cell = |column: &str| published(file, column, |row| is(row, "abbreviation", muscle));
        let found = cell("tendon_slack_length_m")? / cell("optimal_fiber_length_m")?;
        close("tendon-to-fibre ratio", found, ratio, 5e-3)?;
        close(
            "stretch over optimal fibre length",
            0.049 * found,
            stretch,
            5e-4,
        )?;
    }

    // The lift: a tenth of a second in, the fibres have shortened and the
    // forearm has hardly moved.
    let lift = played("muscle-tendon-lift", &[])?;
    let frame = lift.frame();
    let at =
        |series: usize| -> Result<f64, String> { along(&plotted(&frame, "lengths", series)?, 0.1) };
    close("muscle shorter by, at 0.1 s", -at(0)?, 0.3, 0.05)?;
    close("fibres shorter by, at 0.1 s", -at(1)?, 10.5, 0.05)?;
    close("tendon longer by, at 0.1 s", at(2)?, 10.2, 0.05)?;
    let greatest = |series: usize| -> Result<f64, String> {
        Ok(plotted(&frame, "force", series)?
            .iter()
            .fold(0.0, |best: f64, [_, force]| best.max(*force)))
    };
    close("greatest force with a spring", greatest(0)?, 577.0, 0.5)?;
    close("greatest force with a cord", greatest(1)?, 493.5, 0.5)?;
    let stiff = played("muscle-tendon-lift", &[("strain", 1.0)])?;
    close("arrival with a 1 % tendon", stiff.frame().time, 0.516, 5e-4)?;
    let held = played("muscle-tendon-lift", &[("excitation", 0.5)])?;
    expect(held.as_ref(), "Elbow angle", 110.0, 0.5)?;
    expect(
        held.as_ref(),
        "Elbow angle with a tendon that cannot stretch",
        130.0,
        1e-6,
    )?;
    expect(held.as_ref(), "Tendon energy gained", 0.49, 5e-3)?;
    Ok(())
}

#[test]
fn stage_labs_run_at_every_corner_of_their_controls() -> TestResult {
    // Every combination of the lowest and highest setting of every control
    // must play to the end without the model failing.
    for name in [
        "muscle-on-bone-geometry",
        "muscle-on-bone-lift",
        "fixed-end-contraction",
        "muscle-tendon-lift",
    ] {
        let controls = create(name)?.describe().controls;
        for corner in 0..(1_usize << controls.len()) {
            let mut lab = create(name)?;
            for (bit, control) in controls.iter().enumerate() {
                let biomech_labs::view::ControlKind::Range { min, max, .. } = control.kind else {
                    continue;
                };
                lab.set(
                    &control.name,
                    if corner & (1 << bit) == 0 { min } else { max },
                )?;
            }
            watch(lab.as_mut(), 17.0)
                .map_err(|error| format!("{name}, corner {corner}: {error}"))?;
            let frame = lab.frame();
            assert!(
                frame.readouts.iter().all(|r| r.value.is_finite()),
                "{name}, corner {corner}: a readout is not a number"
            );
        }
    }
    Ok(())
}
