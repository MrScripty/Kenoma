//! The labs of the chapters on the retinacula, the two-row wrist, the
//! grasp, the moving shoulder girdle, how much a bone bends, and the line
//! muscles beside the tissue's bodies.
//!
//! Every number those chapters quote about the model is held here as the
//! lab shows it (the chapter's worked example and the steps of its "Try
//! it"), beside an independent check: a closed form, a conservation or
//! linearity property, or a published measurement.

#![allow(clippy::indexing_slicing)] // see the biomech crate root

use biomech_labs::view::{Frame, PlotData};
use biomech_labs::{create, Lab};

type Failure = Box<dyn std::error::Error>;
type TestResult = Result<(), Failure>;

const GRAVITY: f64 = 9.80665;

fn readout(frame: &Frame, label: &str) -> Result<f64, Failure> {
    frame
        .readouts
        .iter()
        .find(|readout| readout.label == label)
        .map(|readout| readout.value)
        .ok_or_else(|| format!("no readout `{label}`").into())
}

fn plot<'a>(frame: &'a Frame, name: &str) -> Result<&'a PlotData, Failure> {
    frame
        .plots
        .iter()
        .find(|plot| plot.name == name)
        .ok_or_else(|| format!("no plot `{name}`").into())
}

fn lab_with(name: &str, settings: &[(&str, f64)]) -> Result<Box<dyn Lab>, Failure> {
    let mut lab = create(name)?;
    for (control, value) in settings {
        lab.set(control, *value)?;
    }
    let frame = lab.frame();
    assert!(frame.notice.is_empty(), "{name}: {}", frame.notice);
    println!("--- {name} {settings:?}");
    for item in &frame.readouts {
        println!("{}: {:.4} {}", item.label, item.value, item.unit);
    }
    Ok(lab)
}

/// `found` rounds to `printed` at the chapter's last digit (`unit`).
fn quoted(found: f64, printed: f64, unit: f64) -> bool {
    (found - printed).abs() <= 0.5 * unit + 1e-9
}

// ---------------------------------------------------------------- held-tendons

#[test]
fn held_tendons_reproduces_the_worked_example() -> TestResult {
    // muscle/retinacula.md: ECRB with the wrist bent back 45°.
    let lab = lab_with("held-tendons", &[])?;
    let frame = lab.frame();
    // Re-measured in the cleanup pass of 2026-11-19 (before it: 9.9, 16.2 and 10.6 mm, 0.97 and 1.46; FCR 12.9 and 17.4 mm).
    // Re-pinned in the book pass 2026-11-28 on joint rounds 13 to 16's
    // shortened and seated ulna and re-seated carpus (before: 10.8, 17.5 and
    // 10.9 mm, 1.04 and 1.48; FCR held 13.8 mm).
    assert!(quoted(readout(&frame, "Moment arm, held")?, 10.7, 0.1));
    assert!(quoted(readout(&frame, "Moment arm, cut free")?, 18.1, 0.1));
    assert!(quoted(
        readout(&frame, "Radius of the curve it is held on")?,
        10.8,
        0.1
    ));
    assert!(quoted(
        readout(
            &frame,
            "Held: moment arm ÷ moment arm with the wrist straight"
        )?,
        1.03,
        0.01
    ));
    assert!(quoted(
        readout(
            &frame,
            "Cut: moment arm ÷ moment arm with the wrist straight"
        )?,
        1.54,
        0.01
    ));
    // Step 2: with the hand bent back 60° the held moment arm is 10.8 mm,
    // just under the curve's radius (book pass 2026-11-28; 11.0 mm, just
    // past it, before).
    let lab = lab_with("held-tendons", &[("wrist", -60.0)])?;
    let frame = lab.frame();
    assert!(quoted(readout(&frame, "Moment arm, held")?, 10.8, 0.1));
    // Step 3: FCR bent 40° toward the palm.
    let lab = lab_with("held-tendons", &[("tendon", 3.0), ("wrist", 40.0)])?;
    let frame = lab.frame();
    assert!(quoted(readout(&frame, "Moment arm, held")?, 13.7, 0.1));
    assert!(quoted(readout(&frame, "Moment arm, cut free")?, 18.0, 0.1));
    Ok(())
}

/// The two-joint terms of the restated pulley check (carpus round 3): the
/// proximal row's share of wrist flexion, `a` (measured by 4-D CT,
/// `andreassen2026data`, R19a), and the distance, across the flexion axis,
/// between the radiocarpal centre the row turns about and the midcarpal
/// centre the wrist's cylinders are centred on (R19a 3.5), in mm.
fn series_terms() -> Result<(f64, f64), Failure> {
    let arm = biomech_arm::Arm::atlas(biomech::model::Tendon::Rigid)?;
    let carpus = arm.definition.carpus.as_ref().ok_or("no carpus")?;
    if !carpus.series {
        return Ok((0.0, 0.0));
    }
    let axis = nalgebra::Vector3::from(carpus.flexion_axis).normalize();
    let offset = nalgebra::Vector3::from(carpus.midcarpal_centre)
        - nalgebra::Vector3::from(carpus.radiocarpal_centre);
    let across = offset - axis * offset.dot(&axis);
    Ok((carpus.coupling.fe_per_fe, 1e3 * across.norm()))
}

/// The tendons of the held-tendons laboratory, in its order.
const HELD_IN_THE_LAB: [&str; 5] = [
    "extensor_carpi_radialis_brevis",
    "extensor_carpi_radialis_longus",
    "extensor_digitorum",
    "flexor_carpi_radialis",
    "flexor_digitorum_superficialis",
];

#[test]
fn a_held_tendon_keeps_its_leverage_like_a_pulley_and_a_cut_one_bowstrings() -> TestResult {
    // The held cord's moment arm is that of a pulley: constant to within the
    // tilt of the curve's axis from the joint's (horii1993: measured moment
    // arms consistent over the range). Cut, the extensor's leverage grows
    // as the wrist bends back (brody2015, bowstringing once the
    // retinaculum is removed).
    //
    // Restated for two joints in series (carpus round 3). The cylinder is
    // centred on the midcarpal joint and carried by the proximal row, which
    // turns a share `a` of the wrist's bend about the radiocarpal centre,
    // `e` across the axis from the cylinder's. About its own axis the held
    // cord is still a pulley of radius r: the hand's turn on the row and the
    // row's turn both wind it by r per radian. The row's turn also carries
    // the cylinder, and the hand with it, sideways by a·e per radian, which
    // lengthens or shortens the free span from the radius by up to that.
    // So, with `a` and `e` measured (R19a), the moment arm about the
    // wrist's coordinate is r + a·e·cos β, β the angle between the carry
    // and that span, which turns by a·θ as the wrist bends θ:
    // - it never exceeds r + a·e (one joint: e = 0, the radius itself);
    // - over ±45° it changes by no more than the pulley's 4 % (the curve's
    //   tilt, as before) plus the carry's change, a·e·2|sin(aθ/2)|.
    // Beside the row (one joint) the original statement holds unchanged
    // (`carpus_round3.rs`), and against the measurement itself the change
    // from straight to 45° is held within R18d's ±10 % (T-W1: horii1993,
    // gonzalez1997's +2 and +10 %) in the next test.
    //
    // Hand round H2s (the lead's decision after H2r): a check of the
    // model's own construction, not of a measurement. Since hand H2r FDS's
    // held cylinder carries a cam that gives it its measured levers
    // (`armstrong1978`, `rolecki1978`), so its radius r is the cam's at each
    // angle (`Arm::held_radius`, the laboratory's third curve). The pulley's
    // statement is restated against that radius: the lever, less what the
    // cam adds beyond its straight radius, r(θ) − r(0), changes from
    // straight by no more than the 4 % and the carry, and never exceeds
    // r(θ) + a·e. Without a cam r is constant and the check is the
    // original one unchanged.
    //
    // A cammed cylinder is also left on the radius rather than carried by
    // the row (hand H2r, `carpus::carry_wraps`: on the row the cam's angle
    // followed the wrist's deviation). The hand then turns about the
    // radius-fixed cylinder through an instantaneous centre (1 − a)·R(aθ)·m
    // from the radiocarpal centre, m the radiocarpal-to-midcarpal offset
    // across the axis (|m| = e): a·e from the cylinder's axis with the wrist
    // straight, as before, and e·√(1 + (1 − a)² − 2(1 − a) cos aθ) at θ
    // (derived). That distance is its bound in place of a·e. Its lever is
    // r + d(θ)·n(θ), n the free span's normal, which turns with the hand by
    // the whole θ against the cylinder, so its change from straight is at
    // most |d(θ) − d(0)| + |d(0)|·|n(θ) − n(0)|: (1 − a)·e·2|sin(aθ/2)| +
    // a·e·2|sin(θ/2)| (derived) in place of the row's carry.
    let (share, offset) = series_terms()?;
    let atlas = biomech_arm::Arm::atlas(biomech::model::Tendon::Rigid)?;
    let on_the_radius = |muscle: &str| -> bool {
        atlas
            .definition
            .muscles
            .iter()
            .find(|m| m.name == muscle)
            .is_some_and(|m| {
                m.wraps.iter().any(|wrap| {
                    matches!(
                        wrap.surface,
                        biomech_arm::definition::Surface::Cylinder {
                            held: true,
                            cam: Some(_),
                            ..
                        }
                    )
                })
            })
    };
    for (tendon, name) in (0..5).zip(HELD_IN_THE_LAB) {
        let radius_borne = on_the_radius(name);
        let reach = |angle: f64| -> f64 {
            if radius_borne {
                let turn = share * angle.to_radians();
                offset * (1.0 + (1.0 - share).powi(2) - 2.0 * (1.0 - share) * turn.cos()).sqrt()
            } else {
                share * offset
            }
        };
        let lab = lab_with("held-tendons", &[("tendon", f64::from(tendon))])?;
        let frame = lab.frame();
        let series = &plot(&frame, "lever")?.series;
        let (held, cut, radii) = (&series[0].points, &series[1].points, &series[2].points);
        let radius_at = |angle: f64| -> Result<f64, Failure> {
            Ok(radii
                .iter()
                .find(|point| (point[0] - angle).abs() < 1e-9)
                .ok_or("no radius at that angle")?[1])
        };
        let radius = radius_at(0.0)?;
        let straight = held
            .iter()
            .find(|point| point[0].abs() < 1e-9)
            .ok_or("no straight wrist")?[1];
        let highest = held.iter().map(|p| p[1]).fold(0.0, f64::max);
        println!(
            "tendon {tendon}: r {radius:.2} mm straight, a·e {:.2} mm, straight {straight:.2}, \
             highest {highest:.2}",
            share * offset
        );
        for (h, c) in held.iter().zip(cut) {
            let here = radius_at(h[0])?;
            // The lever less what the cam adds there: the spool's own part.
            let scaled = h[1] - (here - radius);
            if h[0].abs() <= 45.0 {
                // The centre's move from straight: the row's carry a·m
                // turned by aθ; radius-borne, (1 − a)·m turned by aθ, and
                // the straight offset a·e seen from a span that turns with
                // the hand by the whole θ against the radius-fixed cylinder.
                let half = |turn: f64| 2.0 * (turn.to_radians() / 2.0).sin().abs();
                let carry = if radius_borne {
                    (1.0 - share) * offset * half(share * h[0]) + share * offset * half(h[0])
                } else {
                    share * offset * half(share * h[0])
                };
                println!(
                    "  {:+.0}°: r {here:.2} mm, change {:.3} mm, allowed {:.3} (4 % {:.3} + carry {carry:.3})",
                    h[0],
                    (scaled - straight).abs(),
                    0.04 * straight + carry,
                    0.04 * straight
                );
                assert!(
                    (scaled - straight).abs() < 0.04 * straight + carry,
                    "{tendon} at {}: {} on r {here:.2} (carry {carry:.3} mm)",
                    h[0],
                    h[1]
                );
            }
            assert!(
                h[1] <= (here + reach(h[0])) * 1.0001,
                "held {:.3} mm beyond its radius {here:.3} and the row's carry at {}",
                h[1],
                h[0]
            );
            assert!(c[1] > 0.0);
        }
        let largest_cut = cut.iter().map(|p| p[1]).fold(0.0, f64::max);
        assert!(
            largest_cut > 1.15 * straight,
            "tendon {tendon}: {largest_cut}"
        );
    }
    Ok(())
}

#[test]
fn the_held_radial_extensors_keep_their_leverage_within_the_measured_band() -> TestResult {
    // R18d's target T-W1: ECRB's and ECRL's moment arms with the wrist bent
    // back 45° within ±10 % of those with it straight. Measured moment arms
    // are "consistent throughout a full range" (horii1993, abstract); the
    // published wrist model gives +2 and +10 % (gonzalez1997, computed in
    // R18d). This holds the whole wrist, both joints in series, to the
    // measurement, not to a construction.
    for tendon in 0..2 {
        let lab = lab_with("held-tendons", &[("tendon", f64::from(tendon))])?;
        let frame = lab.frame();
        let held = &plot(&frame, "lever")?.series[0].points;
        let at = |angle: f64| -> Result<f64, Failure> {
            Ok(held
                .iter()
                .find(|point| (point[0] - angle).abs() < 1e-9)
                .ok_or("angle not plotted")?[1])
        };
        let ratio = at(-45.0)? / at(0.0)?;
        assert!((ratio - 1.0).abs() <= 0.10, "tendon {tendon}: {ratio:.3}");
    }
    Ok(())
}

// ---------------------------------------------------------------- two-row-wrist

#[test]
fn two_row_wrist_reproduces_the_worked_example() -> TestResult {
    let lab = lab_with("two-row-wrist", &[])?;
    let frame = lab.frame();
    assert!(quoted(
        readout(&frame, "Proximal row: bent toward the palm")?,
        24.4,
        0.1
    ));
    assert!(quoted(
        readout(&frame, "Hand on the row (the midcarpal joint): bend")?,
        15.6,
        0.1
    ));
    let lab = lab_with("two-row-wrist", &[("flexion", 0.0), ("deviation", 20.0)])?;
    let frame = lab.frame();
    assert!(quoted(
        readout(&frame, "Proximal row: bent toward the palm")?,
        -14.0,
        0.1
    ));
    assert!(quoted(
        readout(&frame, "Proximal row: tilted toward the little finger")?,
        6.4,
        0.1
    ));
    assert!(quoted(
        readout(&frame, "Hand on the row (the midcarpal joint): tilt")?,
        13.6,
        0.1
    ));
    Ok(())
}

#[test]
fn the_rows_shares_of_the_wrists_motion_are_inside_the_measured_ranges() -> TestResult {
    // The radiocarpal joint's share of flexion, 0.46 to 0.70 (wolfe2000,
    // rainbow2012, stoesser2016, as R18d gathers them), and the midcarpal
    // joint's share of deviation, 60 to 86 per cent (kaufmann2005).
    let lab = lab_with("two-row-wrist", &[("flexion", 30.0), ("deviation", 0.0)])?;
    let share = readout(&lab.frame(), "Proximal row: bent toward the palm")? / 30.0;
    assert!((0.46..=0.70).contains(&share), "{share}");
    let lab = lab_with("two-row-wrist", &[("flexion", 0.0), ("deviation", 25.0)])?;
    let midcarpal = readout(&lab.frame(), "Hand on the row (the midcarpal joint): tilt")? / 25.0;
    assert!((0.60..=0.86).contains(&midcarpal), "{midcarpal}");
    // With the row turning with the hand, the midcarpal joint does nothing.
    let lab = lab_with("two-row-wrist", &[("row", 1.0)])?;
    let frame = lab.frame();
    assert!(readout(&frame, "Hand on the row (the midcarpal joint): bend")?.abs() < 1e-9);
    Ok(())
}

// ---------------------------------------------------------------- grasp

#[test]
fn grasp_reproduces_the_worked_example() -> TestResult {
    // arm/grasp.md: 2 kg, the arm's friction 0.45 (0.29 until grasp round
    // 3), the least squeeze that holds.
    let lab = lab_with("grasp", &[])?;
    let frame = lab.frame();
    let weight = 2.0 * GRAVITY;
    // The slip limit is the closed form N = W / (2 μ).
    assert!((readout(&frame, "Least squeeze that holds it")? - weight / 0.90).abs() < 1e-9);
    // Re-measured in the cleanup pass of 2026-11-19 at μ 0.45 (at 0.29:
    // 33.8 N, 1.14 N·m, 42.1, 41.1 and 22.5 N, 4.24; strongest 293 N).
    // The sharing and the strength re-measured again in the line-model
    // forearm share round, when the forearm muscles took their measured
    // shares (FDS 27.2, FDP 26.5 and the interossei 14.5 N, 2.74, strongest
    // 326 N before it, on joint round 15's model; quoted 27.1, 26.4, 2.73, 327).
    // R26a (the forearm's fibre lengths pooled over the sarcomere-normalised
    // cadaver series): FDS 18.3, FDP 38.9, the interossei 9.6 N, 2.92 and
    // strongest 384 N before it. Hand H2p (H1's lumped interossei on H2's rule,
    // 6.71 -> 9.20 cm2 and 25 -> 32.0 mm; model-own values, re-pinned): FDS
    // 17.1, FDP 39.3, the interossei 11.2 N, 2.88 and strongest 363 N before it.
    // Hand H2s (the lumped interossei on H2's measured MCP levers by PCSA,
    // 6.6 -> 2.57 mm; model-own values, re-pinned): FDS 15.7, FDP 36.1, the
    // interossei 19.4 N, 2.64 and strongest 354 N before it.
    assert!(quoted(readout(&frame, "Squeeze")?, 21.8, 0.1));
    assert!(quoted(
        readout(&frame, "Closing moment at the knuckles")?,
        0.74,
        0.01
    ));
    assert!(quoted(readout(&frame, "FDS (both parts)")?, 18.4, 0.1));
    assert!(quoted(readout(&frame, "FDP")?, 42.4, 0.1));
    assert!(quoted(readout(&frame, "Interossei (lumped)")?, 8.8, 0.1));
    assert!(quoted(
        readout(&frame, "FDS + FDP per newton held")?,
        3.10,
        0.01
    ));
    assert!(quoted(
        readout(&frame, "Strongest squeeze in this posture")?,
        295.0, // 354 N before hand H2s; 392 N before hand H2r; 363 N before hand H2p; 400 N at full activation before R26a, without round 4's ceiling of 0.96
        1.0
    ));
    // Step 4: R19b's margin, 1.67, at the arm's friction; step 5: the
    // sliding fingertip's 0.29, used until grasp round 3.
    let lab = lab_with("grasp", &[("safety", 1.67)])?;
    assert!(quoted(readout(&lab.frame(), "Squeeze")?, 36.4, 0.1));
    // 4.55 before the forearm share round, on the model before joint round 15 (quoted 4.56);
    // 4.87 before R26a; 4.80 before hand H2p; 4.41 before hand H2s (model-own,
    // re-pinned).
    assert!(quoted(
        readout(&lab.frame(), "FDS + FDP per newton held")?,
        5.17,
        0.01
    ));
    let lab = lab_with("grasp", &[("friction", 0.29)])?;
    assert!(quoted(readout(&lab.frame(), "Squeeze")?, 33.8, 0.1));
    Ok(())
}

/// The lab's grip curve: its strongest squeeze, the wrist angle where it
/// is, and the squeeze with the wrist bent 40° toward the palm.
fn grip_curve() -> Result<(f64, f64, f64), Failure> {
    let lab = lab_with("grasp", &[])?;
    let frame = lab.frame();
    let curve = &plot(&frame, "grip")?.series[0].points;
    let strongest = curve.iter().map(|p| p[1]).fold(0.0, f64::max);
    let flexed = curve
        .iter()
        .find(|p| (p[0] - 40.0).abs() < 1e-9)
        .ok_or("no 40°")?[1];
    let at = curve
        .iter()
        .find(|p| p[1] == strongest)
        .map_or(f64::NAN, |p| p[0]);
    println!("strongest {strongest:.0} N at {at}°; at 40° {flexed:.0} N");
    Ok((strongest, at, flexed))
}

/// The lab's grip at one wrist angle of its curve (5° steps).
fn grip_at(wrist: f64) -> Result<f64, Failure> {
    let lab = lab_with("grasp", &[])?;
    let frame = lab.frame();
    let curve = &plot(&frame, "grip")?.series[0].points;
    Ok(curve
        .iter()
        .find(|p| (p[0] - wrist).abs() < 1e-9)
        .ok_or("no such wrist angle")?[1])
}

#[test]
fn grip_strength_against_measurement_and_the_flexed_wrist() -> TestResult {
    // Hand H2m (like for like; the test before compared the strongest
    // squeeze over the lab's range, at 80° of extension, with "27 per cent
    // weaker in flexion", which mcfarland2023 measured at 15° of extension
    // against 35°: O'Driscoll's subjects bent no wrist into flexion).
    // The lab's curve leaves the wrist's balance out, as if the wrist were
    // splinted (the grasp lab: the closing moment alone).
    // - At the self-selected posture, 35° of extension (7° of ulnar
    //   deviation, left out), within one SD of 402.1 (131.4) N, men and
    //   women together (odriscoll1992grip via mcfarland2023; the sexes'
    //   split is not given).
    // - Splinted, the grip at 30° of flexion 46.3 per cent below the grip
    //   at neutral (bhardwaj2011, full: 100 adults, 60 M and 40 F, 19-56 y,
    //   Jamar, elbow 90°, forearm neutral, a thermoplastic splint; right
    //   hands 25.88 kg neutral, 13.89 kg at 30° of flexion; the left 46.2;
    //   not split by sex, so the sexes cannot be weighted equally), within
    //   10 points (judged: no spread of the loss is printed).
    // The wrist held by the muscles is tested against mogk2003 in
    // biomech_arm's `grasp.rs`. Before H2m (Q1 to H2l) the old check failed
    // at 18 per cent.
    let self_selected = grip_at(-35.0)?;
    let (neutral, flexed) = (grip_at(0.0)?, grip_at(30.0)?);
    let loss = 1.0 - flexed / neutral;
    println!(
        "at 35° of extension {self_selected:.0} N ({:+.2} SD); neutral {neutral:.0} N, 30° of flexion {flexed:.0} N, {:.1} per cent less (bhardwaj2011 46.3)",
        (self_selected - 402.1) / 131.4,
        100.0 * loss
    );
    assert!(((self_selected - 402.1) / 131.4).abs() < 1.0);
    assert!((loss - 0.463).abs() <= 0.10, "{loss}");
    Ok(())
}

#[test]
fn grip_strength_as_the_grasp_chapter_quotes_it() -> TestResult {
    // Quotes, re-measured in the cleanup pass of 2026-11-19 (341 and 253 N
    // before it, at 50.8 N/cm²). Since round 4 the lab's curve is at the
    // voluntary ceiling, 0.96 (arney2025): 394 and 296 N fully active.
    // Re-measured in the line-model forearm share round, when the forearm
    // muscles took their measured shares (377 and 284 N before it, on joint
    // round 15's model; quoted 379 and 285). R26a (the forearm's fibre
    // lengths pooled over the sarcomere-normalised cadaver series): 444 and
    // 337 N before it. Passive round M1 (re-pinned in Q1, 2026-11-29): 412
    // and 328 N before it. Hand H2p (H1's lumped interossei on H2's rule; model-own
    // values, re-pinned): 406 and 332 N before it. Hand H2r (the long finger
    // flexors' measured wrist levers, their operating length at maximal
    // effort and H1's PIP and DIP excursion; model-own values, re-pinned):
    // 434 and 360 N before it. Hand H2s (the lumped interossei on H2's
    // measured MCP levers by PCSA, 6.6 -> 2.57 mm; model-own values,
    // re-pinned): 411 and 253 N before it.
    let (strongest, at, flexed) = grip_curve()?;
    assert!(quoted(strongest, 353.0, 1.0));
    assert!((at + 80.0).abs() < 1e-9, "{at}");
    assert!(quoted(flexed, 195.0, 1.0));
    // The flexors' load is linear in the weight.
    let one = lab_with("grasp", &[("mass", 1.0)])?;
    let two = lab_with("grasp", &[("mass", 2.0)])?;
    let pull = |lab: &dyn Lab| -> Result<f64, Failure> {
        let frame = lab.frame();
        Ok(readout(&frame, "FDS (both parts)")? + readout(&frame, "FDP")?)
    };
    assert!((pull(two.as_ref())? / pull(one.as_ref())? - 2.0).abs() < 1e-9);
    Ok(())
}

// ---------------------------------------------------------------- shoulder-girdle

#[test]
fn shoulder_girdle_reproduces_the_worked_example() -> TestResult {
    // At the atlas's own elevation the girdle stands in the adopted resting
    // posture (spec `[girdle.rest]`).
    let lab = lab_with(
        "shoulder-girdle",
        &[("abduction", 0.1917272054_f64.to_degrees())],
    )?;
    let frame = lab.frame();
    for (label, printed) in [
        ("Shoulder blade: protraction", 22.9),
        ("Shoulder blade: upward rotation", 9.4),
        ("Shoulder blade: posterior tilt", -12.8),
        ("Collar bone: retraction", 15.1),
        ("Collar bone: elevation", 9.7),
    ] {
        assert!(quoted(readout(&frame, label)?, printed, 0.1), "{label}");
    }
    let lab = lab_with("shoulder-girdle", &[])?;
    let frame = lab.frame();
    assert!(quoted(
        readout(&frame, "Shoulder blade: upward rotation")?,
        34.7,
        0.1
    ));
    assert!(quoted(
        readout(&frame, "Collar bone: retraction")?,
        26.9,
        0.1
    ));
    // Re-measured in the cleanup pass of 2026-11-19: 25.0 mm since shoulder
    // round 3's posterior tilt of 0.20 °/° (25.5 mm with 0.10 °/°).
    assert!(quoted(
        readout(&frame, "Head of the humerus moved from rest")?,
        25.0,
        0.1
    ));
    let lab = lab_with("shoulder-girdle", &[("abduction", 150.0)])?;
    let frame = lab.frame();
    assert!(quoted(
        readout(&frame, "Shoulder blade: upward rotation")?,
        53.9,
        0.1
    ));
    assert!(quoted(
        readout(&frame, "Head of the humerus moved from rest")?,
        50.4, // re-measured in the cleanup pass of 2026-11-19 (48.8 before shoulder round 3)
        0.1
    ));
    Ok(())
}

#[test]
fn the_rhythm_is_near_the_measured_ratio_and_the_capsule_is_silent_mid_range() -> TestResult {
    // Ludewig et al. measured 2.2 degrees at the shoulder joint for each
    // degree of the shoulder blade's upward rotation (scapular-plane
    // abduction): 0.31 of the arm's elevation. The model's slope over the
    // range lies within the composite's 0.28 to 0.40.
    let lab = lab_with("shoulder-girdle", &[])?;
    let frame = lab.frame();
    let rhythm = &plot(&frame, "rhythm")?.series[0].points;
    let (first, last) = (rhythm[0], rhythm[rhythm.len() - 1]);
    let slope = (last[1] - first[1]) / (last[0] - first[0]);
    println!("upward rotation per degree raised: {slope:.3}");
    assert!((0.28..=0.40).contains(&slope), "{slope}");
    // The capsule pulls only towards the ends of the turn.
    let lab = lab_with(
        "shoulder-girdle",
        &[("abduction", 45.0), ("rotation", 30.0)],
    )?;
    assert!(readout(&lab.frame(), "Capsule's torque about the turn")?.abs() < 1e-9);
    let lab = lab_with(
        "shoulder-girdle",
        &[("abduction", 45.0), ("rotation", -80.0)],
    )?;
    assert!(readout(&lab.frame(), "Capsule's torque about the turn")? > 1.0);
    Ok(())
}

// ---------------------------------------------------------------- bone-bending

#[test]
fn bone_bending_reproduces_the_worked_example() -> TestResult {
    let lab = lab_with("bone-bending", &[])?;
    let frame = lab.frame();
    // Re-measured in the cleanup pass of 2026-11-19 (the humerus's wall
    // 3.86 mm from MULTIS CT, the forearm's measured walls): before it 662
    // and 789 µε, 8.4 mm, 0.82° and 1.37°; soft 921, 1272 µε and 14.3 mm,
    // stiff 521, 604 µε and 5.4 mm; the arm's own weight 11.5 mm. Bone
    // round 4: the lab bends the model's ulna since joint round 14, and
    // the forearm's strains take the joined frame's share of the torque:
    // forearm 771.7 µε (771.6 as tubes; 767 before joint round 14), hand
    // 8.55 mm and the forearm's turn 1.42° (were 8.5 and 1.41); soft
    // forearm 1083 µε (was 1077), stiff 613 µε (was 609); own weight
    // 11.75 mm (was 11.7). Re-pinned in the book pass 2026-11-28, after
    // joint rounds 15-16 shortened and seated the ulna and extended its
    // olecranon: humerus 694 → 693 µε, forearm 772 → 777 µε, hand 8.6 →
    // 8.9 mm, the forearm's turn 1.42 → 1.50°; soft 1092 / 1083 µε and
    // 14.6 mm → 1091 / 1090 µε and 15.3 mm; stiff 530 / 613 µε and 5.5 mm →
    // 529 / 617 µε and 5.7 mm; own weight 11.8 → 12.2 mm.
    assert!(quoted(
        readout(&frame, "Humerus: largest shaft strain")?,
        693.0,
        1.0
    ));
    assert!(quoted(
        readout(&frame, "Forearm: largest shaft strain")?,
        777.0,
        1.0
    ));
    assert!(quoted(
        readout(&frame, "Hand moved by the bending and twisting")?,
        8.9,
        0.1
    ));
    assert!(quoted(
        readout(&frame, "Humerus: turn of its lower end on its upper end")?,
        0.86,
        0.01
    ));
    assert!(quoted(
        readout(&frame, "Forearm: turn of the wrist end on the elbow end")?,
        1.50,
        0.01
    ));
    // Bone round 3: the humerus's soft and stiff walls are the CT donors' thinnest
    // and thickest (2.46 and 5.07 mm; Tingart's 3.4 and 5.4 mm before: humerus 930
    // and 526 µε, hand 13.6 and 5.5 mm), and the forearm twists as a joined frame
    // (its turn 1.31° as parallel tubes).
    for (set, humerus, forearm, hand) in [(1.0, 1091.0, 1090.0, 15.3), (2.0, 529.0, 617.0, 5.7)] {
        let lab = lab_with("bone-bending", &[("bone", set)])?;
        let frame = lab.frame();
        assert!(quoted(
            readout(&frame, "Humerus: largest shaft strain")?,
            humerus,
            1.0
        ));
        assert!(quoted(
            readout(&frame, "Forearm: largest shaft strain")?,
            forearm,
            1.0
        ));
        assert!(quoted(
            readout(&frame, "Hand moved by the bending and twisting")?,
            hand,
            0.1
        ));
    }
    let lab = lab_with("bone-bending", &[("load", 1.0)])?;
    let frame = lab.frame();
    assert!(quoted(
        readout(&frame, "Hand moved by the bending and twisting")?,
        12.2,
        0.1
    ));
    Ok(())
}

#[test]
fn bone_strain_is_linear_in_the_load_and_the_elbow_carries_the_weight() -> TestResult {
    // With only the weight loading the arm, the force through the elbow is
    // the weight, and beam theory is linear: twice the weight, twice the
    // strain and twice the hand's displacement.
    let two = lab_with("bone-bending", &[("mass", 2.0)])?;
    let four = lab_with("bone-bending", &[("mass", 4.0)])?;
    let (a, b) = (two.frame(), four.frame());
    assert!((readout(&a, "Force through the elbow")? - 2.0 * GRAVITY).abs() < 1e-3);
    for label in [
        "Humerus: largest shaft strain",
        "Forearm: largest shaft strain",
        "Hand moved by the bending and twisting",
    ] {
        assert!(
            (readout(&b, label)? / readout(&a, label)? - 2.0).abs() < 1e-6,
            "{label}"
        );
    }
    Ok(())
}

// ---------------------------------------------------------------- beside-the-bodies

#[test]
fn beside_the_bodies_reproduces_the_worked_example() -> TestResult {
    let lab = lab_with("beside-the-bodies", &[])?;
    let frame = lab.frame();
    assert!(quoted(
        readout(
            &frame,
            "The muscles with bodies, fully active: bending moment"
        )?,
        // Re-pinned in the book pass 2026-11-28 (tissue rounds 16-19's
        // measured sizes and the forearm share rule; joint rounds 13-16's
        // ulna and carpus): 46.2, 13.3 and 2.0 before it. Re-measured in
        // the cleanup pass of 2026-11-19 (bodies at the line muscles'
        // measured sizes, 58.7 N/cm²): 40.5, 11.8, 7.13 and 1.7 before it.
        // 52.3 before R26a's forearm fibre lengths (merged later the same
        // day), 12.5 and 2.2 for the lines.
        // 52.0 before R26b's pronator teres. 51.7 before passive round M1
        // (re-pinned in Q1, 2026-11-29: the bodies are built from the line
        // muscles' re-derived slack lengths).
        // 54.8 before own-mesh stage 4b (re-pinned in quotes lane Q2,
        // 2026-11-30: the bodies' biceps, pronator teres and triceps follow
        // the measured attachments' line paths).
        // 57.2 before tissue round 24 (2026-12-01): extensor carpi radialis
        // brevis is a body by default, so its bending moment moves from the
        // lines to the bodies (58.11 now; model-own, re-pinned).
        // 58.1 before own-mesh stage 11 (2026-12-02): the biceps's measured
        // scapular origins (`arm_origins`) leave the long head's fibres
        // shorter at 110° (54.67 now; model-own, re-pinned).
        // 54.7 before issue I54 (2026-12-23): the biceps's long head led
        // over the humeral head and both tendons set with the shoulder blade
        // turning leave their fibres longer (57.41 now; model-own).
        57.4,
        0.1
    ));
    assert!(quoted(
        readout(
            &frame,
            "The line muscles beside them, fully active: bending moment"
        )?,
        // 12.5 before carpus round 4 moved ECU into its groove (12.553 now;
        // re-pinned by integration lane I1, 2026-11-28). 12.6 before passive
        // round M1 (re-pinned in Q1, 2026-11-29). 12.4 before carpus round 7
        // turned the pisiform as measured and re-seated it, which re-set the
        // tendon of flexor carpi ulnaris, one of the lines (12.604 now).
        // 12.6 before hand round H2r (FDS, a line that crosses the elbow, at
        // its operating length at maximal effort; 12.537 now; re-pinned).
        // 12.5 before own-mesh stage 4b (re-pinned in quotes lane Q2,
        // 2026-11-30): ECRB and ED, two of the lines, arise from
        // `bernholt2020`'s footprints and now extend the elbow at 110°, so
        // they subtract from the lines' bending moment.
        // 6.4 before elbow round E2 (2026-11-30): ECRB's line arises at the
        // proximal point of its measured footprint and bends the elbow at
        // 110° again (7.27 now; model-own, re-pinned).
        // 7.3 before tissue round 24 (2026-12-01): ECRB is a body by
        // default, no longer one of the lines (6.40 now; model-own,
        // re-pinned).
        6.4,
        0.1
    ));
    assert!(quoted(
        readout(&frame, "Moment that holds the forearm, hand and 2 kg still")?,
        7.15,
        0.01
    ));
    // Step 3: the three lines with the most leverage (newly pinned in Q1,
    // 2026-11-29; the chapter printed 17.8 mm for the first). Until own-mesh
    // stage 4b they were ECRB 17.7, FCR 11.1 and ED 9.7 mm; since it ECRB
    // and ED extend the elbow at 110° (`bernholt2020`'s origins), and the
    // three are FCR, FCU and FDS (re-pinned in quotes lane Q2, 2026-11-30).
    for (line, lever) in [
        ("flexor carpi radialis", 11.1),
        ("flexor carpi ulnaris", 8.4),
        ("flexor digitorum superficialis", 3.9),
    ] {
        let found = readout(&frame, &format!("{line}: moment arm"))?;
        assert!(quoted(found, lever, 0.1), "{line}: {found}");
    }
    // Step 2 at 20°: 2.4 against 31.2 N·m before passive round M1
    // (re-pinned in Q1, 2026-11-29; the bodies' value is newly pinned).
    // 2.3 against 28.5 N·m before own-mesh stage 4b (re-pinned in quotes
    // lane Q2, 2026-11-30): the biceps's measured insertion has a smaller
    // lever near the straight elbow.
    // 2.9 before elbow round E2 (2026-11-30): from its footprint's proximal
    // point ECRB's line bends the elbow less near the straight arm (2.59
    // now; model-own, re-pinned).
    // 2.6 and 25.6 before tissue round 24 (2026-12-01): ECRB is a body by
    // default, no longer a line (2.30 and 25.86 now; model-own, re-pinned).
    let lab = lab_with("beside-the-bodies", &[("elbow", 20.0)])?;
    let frame = lab.frame();
    assert!(quoted(
        readout(
            &frame,
            "The line muscles beside them, fully active: bending moment"
        )?,
        2.3,
        0.1
    ));
    assert!(quoted(
        readout(
            &frame,
            "The muscles with bodies, fully active: bending moment"
        )?,
        // 25.9 before own-mesh stage 11 (2026-12-02): with the biceps's
        // measured scapular origins (`arm_origins`) the long head's fibres
        // are shorter, nearer their optimum near the straight elbow (26.35
        // now; model-own, re-pinned).
        // 26.4 before issue I54 (2026-12-23): longer fibres, further past
        // their optimum near the straight elbow (25.49 now; model-own).
        25.5,
        0.1
    ));
    Ok(())
}

#[test]
fn the_two_groups_share_no_muscle_and_the_lines_are_the_forearms() -> TestResult {
    // Nine bodies and 22 line muscles, as tissue round 15 counts them; since
    // tissue round 24 ten and 21 (extensor carpi radialis brevis a body by
    // default; model counts). The summary names both counts, and no muscle
    // is in both groups (the plot's series are the two groups' sums).
    let lab = lab_with("beside-the-bodies", &[])?;
    let summary = lab.describe().summary;
    assert!(summary.contains("with 10 muscles"), "{summary}");
    assert!(summary.contains("and 21 forearm muscles"), "{summary}");
    Ok(())
}
