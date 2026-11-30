//! The chapter "Fitting bones to CT scans" (`book/src/joints/fitting-to-ct.md`)
//! and its laboratory `weighted-fit`.
//!
//! Every number the chapter quotes about the model is read here from what
//! the model is built from and measured on what it is built into, formatted
//! as the chapter prints it, and looked for in the chapter's text:
//!
//! - the joint fit's committed outputs (`tools/research/jr15/out_joint_fit.json`
//!   and its printouts, joint rounds 15 and 16), which the builder holds the
//!   ulna to;
//! - the seating file the arm builder reads
//!   (`models/atlas/bodyparts3d/carpus_seating_cr7.json`, joint round 15's with the pisiform re-seated by carpus round 7; the ulna is joint round 15's) and the model's
//!   own constants (`biomech_arm::forearm_paths`), which must agree with it;
//! - the model's bone surfaces (`models/arm/bones/ulna.obj`, the atlas
//!   radius), whose lengths are measured here;
//! - the laboratory's readouts.
//!
//! ```text
//! cargo test -p biomech_labs --test joints_ct_fit -- --nocapture
//! ```

#![allow(clippy::indexing_slicing)] // see the biomech crate root

use std::error::Error;

use biomech::geometry::obj::parse_obj;
use biomech_arm::bone_surfaces::ULNA_OBJ;
use biomech_arm::forearm_paths::{OLECRANON_EXTENSION, ULNAR_VARIANCE_CORRECTION};
use biomech_labs::view::Frame;
use biomech_labs::{create, Lab};
use nalgebra::{Matrix3, SymmetricEigen, Vector3};

type Found<T> = Result<T, Box<dyn Error>>;
type TestResult = Found<()>;

const FIT_JSON: &str = include_str!("../../../tools/research/jr15/out_joint_fit.json");
const FIT_JR15: &str = include_str!("../../../tools/research/jr15/out_joint_fit.txt");
const FIT_JR16: &str = include_str!("../../../tools/research/jr16/out_joint_fit_r24b.txt");
const SEATING_OUT: &str = include_str!("../../../tools/research/jr16/out_write_seating.txt");
const DRUJ: &str = include_str!("../../../tools/research/jr16/out_druj_rotation.txt");
const STOP: &str = include_str!("../../../tools/research/jr16/out_olecranon_stop.txt");
const STOP_JR17: &str = include_str!("../../../tools/research/jr17/out_olecranon_contact.txt");
const STYLOID: &str = include_str!("../../../tools/research/jr16/out_styloid_axes.txt");
const SEATING: &str = include_str!("../../../models/atlas/bodyparts3d/carpus_seating_cr7.json");
const ATLAS_RADIUS: &str =
    include_str!("../../../models/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ3349.obj");
const ATLAS_ULNA: &str =
    include_str!("../../../models/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ3391.obj");

/// The text of a chapter of the book.
fn chapter(path: &str) -> Found<String> {
    let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../book/src")
        .join(path);
    Ok(std::fs::read_to_string(file)?)
}

/// A number as the chapters print it: fixed decimals and the minus sign.
fn fixed(value: f64, decimals: usize) -> String {
    format!("{value:.decimals$}").replace('-', "−")
}

/// The same with a sign always shown.
fn signed(value: f64, decimals: usize) -> String {
    let text = fixed(value, decimals);
    if value >= 0.0 {
        format!("+{text}")
    } else {
        text
    }
}

/// Asserts that every quote is in the chapter; prints them all first.
fn check_quotes(path: &str, quotes: &[(String, String)]) -> TestResult {
    let text = chapter(path)?;
    for (what, quote) in quotes {
        println!("{what:70} {quote}");
    }
    let missing: Vec<String> = quotes
        .iter()
        .filter(|(_, quote)| !text.contains(quote.as_str()))
        .map(|(what, quote)| format!("{what}: `{quote}`"))
        .collect();
    assert!(
        missing.is_empty(),
        "{path} does not quote:\n{}",
        missing.join("\n")
    );
    Ok(())
}

/// The numbers in a piece of text, in order, with their signs; digits that
/// are part of a word ("M1", "R24b") are not numbers.
fn numbers(text: &str) -> Vec<f64> {
    let chars: Vec<char> = text.chars().collect();
    let mut found = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let previous = if i > 0 { chars[i - 1] } else { ' ' };
        let signed = (c == '-' || c == '+') && chars.get(i + 1).is_some_and(char::is_ascii_digit);
        if (c.is_ascii_digit() || signed) && !previous.is_alphanumeric() && previous != '.' {
            let mut j = i + 1;
            while j < chars.len() && (chars[j].is_ascii_digit() || chars[j] == '.') {
                j += 1;
            }
            let token: String = chars[i..j].iter().collect();
            if let Ok(v) = token.trim_end_matches('.').parse::<f64>() {
                found.push(v);
            }
            i = j;
        } else {
            i += 1;
        }
    }
    found
}

/// A number as it is written inside the chapters' mathematics.
fn plain(value: f64, decimals: usize) -> String {
    format!("{value:.decimals$}")
}

/// The first line of `text` that starts with `start`.
fn line_starting<'a>(text: &'a str, start: &str) -> Found<&'a str> {
    text.lines()
        .find(|l| l.starts_with(start))
        .ok_or_else(|| format!("no line starting `{start}`").into())
}

/// A row of a `|`-separated table: its cells after the first, trimmed.
fn cells<'a>(text: &'a str, start: &str) -> Found<Vec<&'a str>> {
    Ok(line_starting(text, start)?
        .split('|')
        .skip(1)
        .map(str::trim)
        .collect())
}

/// The residual and the value of a relation in joint round 16's table:
/// `(none, chosen, chosen value)`.
fn residual(relation: &str) -> Found<(f64, f64, f64)> {
    let row = cells(FIT_JR16, relation)?;
    let none = numbers(row[1])[0];
    let chosen = numbers(row[5]);
    Ok((none, chosen[0], chosen[1]))
}

/// A bone's extent along its long axis (mm): the axis of the surface's
/// area-weighted second moment, as the fit's rule takes the axis of
/// evenly spaced samples of the surface.
fn extent(obj: &str) -> Found<f64> {
    let mesh = parse_obj(obj)?;
    let (v, t) = (mesh.vertices(), mesh.triangles());
    let (mut area, mut centre) = (0.0, Vector3::zeros());
    for [a, b, c] in t {
        let (a, b, c) = (v[*a as usize], v[*b as usize], v[*c as usize]);
        let w = 0.5 * (b - a).cross(&(c - a)).norm();
        area += w;
        centre += w * (a + b + c) / 3.0;
    }
    centre /= area;
    let mut moment = Matrix3::zeros();
    for [a, b, c] in t {
        let (a, b, c) = (
            v[*a as usize] - centre,
            v[*b as usize] - centre,
            v[*c as usize] - centre,
        );
        let w = 0.5 * (b - a).cross(&(c - a)).norm();
        let s = a + b + c;
        moment += w / 12.0
            * (a * a.transpose() + b * b.transpose() + c * c.transpose() + s * s.transpose());
    }
    let eigen = SymmetricEigen::new(moment);
    let (largest, _) =
        eigen
            .eigenvalues
            .iter()
            .enumerate()
            .fold((0, f64::NEG_INFINITY), |best, (i, &e)| {
                if e > best.1 {
                    (i, e)
                } else {
                    best
                }
            });
    let axis = eigen.eigenvectors.column(largest).into_owned();
    let (low, high) = v
        .iter()
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), p| {
            let s = (p - centre).dot(&axis);
            (l.min(s), h.max(s))
        });
    Ok(high - low)
}

/// Where a table of `flexion | least space` first crosses zero going into
/// extension, by straight interpolation, degrees.
fn crossing(table: &str) -> Found<f64> {
    let rows: Vec<(f64, f64)> = table
        .lines()
        .filter_map(|l| {
            let n = numbers(l);
            (l.contains('|') && n.len() >= 2).then(|| (n[0], n[1]))
        })
        .collect();
    rows.windows(2)
        .find(|w| w[0].1 > 0.0 && w[1].1 <= 0.0)
        .map(|w| w[0].0 + (w[1].0 - w[0].0) * w[0].1 / (w[0].1 - w[1].1))
        .ok_or_else(|| "the space never closes".into())
}

#[test]
fn the_chapter_quotes_the_fit_and_the_built_model() -> TestResult {
    let mut q: Vec<(String, String)> = Vec::new();
    let mut quote = |what: &str, text: String| q.push((what.to_string(), text));

    // The atlas's surfaces.
    let corners = |obj: &str| obj.lines().filter(|l| l.starts_with("v ")).count();
    quote(
        "ulna corners",
        format!("ulna's surface has {} corners", corners(ATLAS_ULNA)),
    );
    quote(
        "radius corners",
        format!("radius's {}", corners(ATLAS_RADIUS)),
    );

    // The three living wrists' variance, its mean and standard deviation.
    let inputs = line_starting(FIT_JR16, "variance at no correction")?;
    let n = numbers(inputs);
    let (atlas_variance, wrists) = (n[0], [n[1], n[2], n[3]]);
    let mean = wrists.iter().sum::<f64>() / 3.0;
    let sd = (wrists.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / 2.0).sqrt();
    quote(
        "the three wrists",
        format!(
            "{}, {} and {} mm",
            fixed(wrists[0], 2),
            fixed(wrists[1], 2),
            fixed(wrists[2], 2)
        ),
    );
    quote("their mean", format!("= {}$ mm", plain(mean, 2)));
    quote("their SD", format!("is {} mm", fixed(sd, 2)));
    quote(
        "atlas variance",
        format!("is +{} mm", fixed(atlas_variance, 2)),
    );
    let (none, chosen, value) = residual("ulnar variance")?;
    quote("variance residual, atlas", format!("= {}", signed(none, 1)));
    quote(
        "variance residual, now",
        format!("{} SD ({} mm)", signed(chosen, 1), fixed(value, 2)),
    );

    // The styloid along three axes.
    let along = |start: &str| -> Found<f64> { Ok(numbers(line_starting(STYLOID, start)?)[0]) };
    quote(
        "styloid along the radius's shaft",
        format!(
            "{} mm beyond its dome along the radius's shaft",
            fixed(along("the radius's distal-shaft axis")?, 2)
        ),
    );
    quote(
        "styloid along the ulna's axis",
        format!(
            "{} mm along the ulna's own axis",
            fixed(along("the ulna's principal axis")?, 2)
        ),
    );
    assert!(
        along("the seated forearm axis")?.abs() < 0.005,
        "nothing along the forearm's axis"
    );

    // The span and the difference before the olecranon.
    let span = atlas_span()?;
    quote("atlas span", format!("atlas's {} mm", fixed(span, 2)));
    let shortened = numbers(
        line_starting(FIT_JR15, "ulna minus radius (M1)")?
            .rsplit('(')
            .next()
            .ok_or("no value")?,
    )[0];
    let difference = numbers(
        line_starting(FIT_JR16, "radius M1")?
            .split_once("difference")
            .ok_or("no difference")?
            .1,
    )[0];
    let jr15_c = numbers(line_starting(FIT_JR15, "   c +")?)[0];
    quote(
        "difference after the first fit",
        format!("{} mm", fixed(shortened, 2)),
    );
    quote(
        "atlas difference",
        format!("atlas's {} mm", fixed(difference, 1)),
    );
    quote(
        "first shortening",
        format!("the {} mm by which", fixed(jr15_c, 2)),
    );

    // The worked example, from these values.
    let (s1, s2) = (1.52, 3.17);
    let (m1, m2) = (27.46, 17.2);
    let (r1, r2) = ((span - m1) / s1, (shortened - m2) / s2);
    let keep = r1 * r1 + r2 * r2;
    let best = ((m1 - span) / (s1 * s1) + (m2 - shortened) / (s2 * s2))
        / (1.0 / (s1 * s1) + 1.0 / (s2 * s2));
    quote("worked residuals", format!("= {}$ and", plain(r1, 2)));
    quote(
        "worked residuals",
        format!("= {}$. The misfit", plain(r2, 2)),
    );
    quote("worked misfit", format!("= {}.", fixed(keep, 2)));
    quote(
        "worked best",
        format!("= {}\\ \\text{{mm}}", fixed(best, 2)),
    );
    quote("worked AIC keep", format!("AIC = {}.", fixed(keep, 2)));

    // Joint round 15's candidates (its relations).
    let jr15_row = |name: &str| -> Found<String> {
        let c = cells(FIT_JR15, name)?;
        Ok(format!("| {} | {} | {} |", c[0], c[1], c[2]))
    };
    for name in [
        "none (carpus round 1's seat",
        "re-place the carpus on the radius |",
        "shorten the ulna + carpus |",
        "lengthen the radius + carpus |",
        "seat the ulnar head + carpus |",
        "shorten the ulna + seat the head + carpus |",
        "lengthen the radius + seat the head + carpus |",
    ] {
        quote("joint round 15 candidate", jr15_row(name)?);
    }
    quote(
        "joint round 13's misfit",
        format!(
            "against {} for the model",
            cells(FIT_JR15, "joint round 13 (c 1.70")?[0]
        ),
    );
    quote(
        "the first solution's misfit",
        format!(
            "rose to {}",
            cells(FIT_JR15, "joint round 15 first solution")?[0]
        ),
    );

    // Joint round 16's candidates, from the fit's own output, AIC = misfit + 2k.
    let fit: serde_json::Value = serde_json::from_str(FIT_JSON)?;
    let candidates = fit["candidates"].as_array().ok_or("no candidates")?;
    let mut best_aic = f64::INFINITY;
    for c in candidates {
        let misfit = c["misfit"].as_f64().ok_or("no misfit")?;
        let k = c["unknowns"].as_f64().ok_or("no unknowns")?;
        let aic = misfit + 2.0 * k;
        best_aic = best_aic.min(aic);
        let name = c["name"].as_str().ok_or("no name")?;
        let bold = name.contains("olecranon") && !name.contains("styloid");
        let text = if bold {
            format!(
                "| **{}** | {} | **{}** |",
                fixed(misfit, 1),
                k,
                fixed(aic, 1)
            )
        } else {
            format!("| {} | {} | {} |", fixed(misfit, 1), k, fixed(aic, 1))
        };
        quote("joint round 16 candidate", text);
    }
    let chosen = fit["candidates"]
        .as_array()
        .and_then(|cs| {
            cs.iter().find(|c| {
                c["misfit"]
                    .as_f64()
                    .zip(c["unknowns"].as_f64())
                    .map(|(m, k)| m + 2.0 * k)
                    == Some(best_aic)
            })
        })
        .ok_or("no chosen")?;
    assert_eq!(chosen["name"], fit["chosen"]);
    let scalar = |name: &str| fit["scalars_mm"][name].as_f64().ok_or("no scalar");
    quote(
        "shortening",
        format!("the ulna shortened {} mm", fixed(scalar("c")?, 2)),
    );
    quote(
        "seat",
        format!(
            "its head seated {} mm towards the radius and {} mm towards the palm",
            fixed(scalar("dr")?, 2),
            fixed(scalar("dv")?, 2)
        ),
    );
    quote(
        "olecranon",
        format!("olecranon's tip extended {} mm", fixed(scalar("o")?, 2)),
    );
    quote(
        "olecranon in the summary",
        format!("extended {} mm;", fixed(scalar("o")?, 2)),
    );
    quote(
        "full fit's olecranon",
        format!("extends the olecranon {} mm", fixed(scalar("o")?, 2)),
    );

    // The builder's file and the model's constants hold the fit's numbers.
    let seating: serde_json::Value = serde_json::from_str(SEATING)?;
    let ulna = &seating["ulna"];
    let held = |name: &str| ulna[name].as_f64().ok_or("no value");
    assert!((held("shortening_mm")? - scalar("c")?).abs() < 1e-9);
    assert!((held("olecranon_mm")? - scalar("o")?).abs() < 1e-9);
    assert!((ULNAR_VARIANCE_CORRECTION * 1e3 - scalar("c")?).abs() < 1e-9);
    assert!((OLECRANON_EXTENSION * 1e3 - scalar("o")?).abs() < 1e-9);

    // The relations, before and now.
    let row = |relation: &str| -> Found<(String, String)> {
        let (none, now, value) = residual(relation)?;
        Ok((
            signed(none, 1),
            format!("{} SD", signed(now, 1)).to_string() + &format!(" ({}", fixed(value, 2)),
        ))
    };
    for (relation, label) in [
        ("distal radio-ulnar space", "Distal radio-ulnar joint space"),
        ("ulna minus radius (M1)", "Ulna − radius, M1"),
        (
            "olecranon tip to coronoid tip, ulna's axis",
            "Span, olecranon to coronoid",
        ),
        (
            "ulnar styloid beyond the head's dome",
            "Styloid beyond the dome, along the ulna",
        ),
        (
            "coronoid against the radial head",
            "Coronoid's tip against the radial head",
        ),
    ] {
        let (none, now) = row(relation)?;
        quote(label, format!("{none} SD | {now}"));
    }
    let (none, now, _) = residual("ulnar head on the radius, x")?;
    quote(
        "ulnar head",
        format!("| {} SD | {} SD |", signed(none, 1), signed(now, 1)),
    );
    quote(
        "ulnar head in the text",
        format!("still sits {} SD", fixed(now, 1)),
    );

    // Reported, not weighed.
    let reported = |start: &str| -> Found<Vec<f64>> { Ok(numbers(cells(FIT_JR16, start)?[1])) };
    let projection = reported("olecranon tip beyond the radial head's top")?;
    quote(
        "olecranon projection",
        format!(
            "reads {} mm against the nine arms' 29.78 ± 1.65, {} SD",
            fixed(projection[0], 2),
            fixed(projection[1], 2)
        ),
    );
    let coronoid = reported("coronoid tip beyond the radial head's top")?;
    quote(
        "coronoid against the head",
        format!("{} SD against the nine arms", signed(coronoid[1], 2)),
    );

    // The built bones' lengths.
    let ulna_m1 = extent(ULNA_OBJ)?;
    let radius_m1 = extent(ATLAS_RADIUS)?;
    quote(
        "built lengths",
        format!(
            "the ulna is {} mm and the radius {} mm long, a difference of {} mm",
            fixed(ulna_m1, 1),
            fixed(radius_m1, 1),
            fixed(ulna_m1 - radius_m1, 1)
        ),
    );

    // The carpus and the distal radio-ulnar joint as built.
    let count = SEATING_OUT
        .lines()
        .find(|l| l.contains(" of 17 inside"))
        .ok_or("no count")?;
    quote(
        "spaces inside",
        format!("{} of the 17 joint spaces", numbers(count)[0]),
    );
    let pair = |name: &str| -> Found<f64> { Ok(numbers(cells(SEATING_OUT, name)?[1])[0]) };
    quote(
        "lunate–radius",
        format!("against the radius {} mm", fixed(pair("Lunate-Radius")?, 2)),
    );
    quote(
        "lunate–ulna",
        format!("against the ulna {} mm", fixed(pair("Lunate-Ulna")?, 2)),
    );
    let druj = numbers(line_starting(SEATING_OUT, "distal radio-ulnar space")?)[0];
    quote(
        "DRUJ space as built",
        format!("space measures {} mm", fixed(druj, 2)),
    );
    let hand = SEATING_OUT
        .rsplit("hand ")
        .next()
        .map(numbers)
        .and_then(|n| n.first().copied())
        .ok_or("no hand")?;
    quote("hand", format!("hand sits {} mm", fixed(hand, 2)));
    let least = numbers(line_starting(DRUJ, "least space over the range")?)[0];
    quote("DRUJ overlap", format!("up to {} mm", fixed(-least, 2)));

    // Where the extended olecranon meets the humerus: joint round 17's
    // finer sampling of the built bones, which joint round 16's coarser table
    // agrees with to half a degree.
    let meets = numbers(
        STOP_JR17
            .split_once("bone meets bone at")
            .ok_or("no meeting angle")?
            .1,
    )[0];
    let (_, extended) = STOP
        .split_once("olecranon extended 3.56")
        .ok_or("no extended table")?;
    assert!((crossing(extended)? - meets).abs() < 0.5);
    // The sentence as the book lane's rewording gives it (58f4c1f8, which
    // separated this rigid-hinge geometry from the first-force reading);
    // the number is unchanged.
    quote(
        "extension stop",
        format!(
            "turned rigidly on the hinge, bone meets bone {}° beyond straight",
            fixed(-meets, 2)
        ),
    );

    check_quotes("joints/fitting-to-ct.md", &q)
}

/// The atlas's span from the olecranon's tip to the coronoid's tip, mm, as
/// the fit read it.
fn atlas_span() -> Found<f64> {
    let line = line_starting(FIT_JR16, "olecranon tip to coronoid tip (ulna's axis")?;
    Ok(numbers(line.split_once("atlas").ok_or("no atlas value")?.1)[0])
}

/// The lab's readout `label`.
fn readout(frame: &Frame, label: &str) -> Found<f64> {
    frame
        .readouts
        .iter()
        .find(|r| r.label == label)
        .map(|r| r.value)
        .ok_or_else(|| format!("no readout `{label}`").into())
}

fn lab(settings: &[(&str, f64)]) -> Found<Box<dyn Lab>> {
    let mut lab = create("weighted-fit")?;
    for (control, value) in settings {
        lab.set(control, *value)?;
    }
    Ok(lab)
}

#[test]
fn the_lab_reproduces_the_worked_example() -> TestResult {
    let frame = lab(&[])?.frame();
    for r in &frame.readouts {
        println!("{:60} {:.4} {}", r.label, r.value, r.unit);
    }
    let r = |label: &str| readout(&frame, label);
    // The lab's model values are the fit's.
    assert!((r("Model's span, olecranon tip to coronoid tip")? - atlas_span()?).abs() < 1e-9);
    let mut q: Vec<(String, String)> = Vec::new();
    q.push((
        "residuals".into(),
        format!(
            "the residuals are {} and {} SD",
            fixed(r("Residual of the span, olecranon tip to coronoid tip")?, 2),
            fixed(r("Residual of the ulna − radius")?, 2)
        ),
    ));
    q.push((
        "misfit".into(),
        format!(
            "misfit {}",
            fixed(r("Misfit: the sum of the squared residuals")?, 2)
        ),
    ));
    let best = r("Extension with the least misfit")?;
    q.push((
        "best".into(),
        format!("least misfit is {} mm", fixed(best, 2)),
    ));
    q.push((
        "AICs".into(),
        format!(
            "AIC is {} keeping the atlas's olecranon against {} extending it",
            fixed(r("AIC keeping the atlas's olecranon (no unknown)")?, 2),
            fixed(r("AIC extending it by the best amount (one unknown)")?, 2)
        ),
    ));
    let wide = lab(&[("span_sd", 4.0)])?.frame();
    let keep = readout(&wide, "AIC keeping the atlas's olecranon (no unknown)")?;
    let extend = readout(&wide, "AIC extending it by the best amount (one unknown)")?;
    assert!(keep < extend);
    q.push((
        "wide span".into(),
        format!(
            "scores {}, below the {} of extending it",
            fixed(keep, 2),
            fixed(extend, 2)
        ),
    ));
    let at_best = lab(&[("extension", (best * 100.0).round() / 100.0)])?.frame();
    assert!(readout(&at_best, "Misfit: the sum of the squared residuals")? < 1e-3);
    check_quotes("joints/fitting-to-ct.md", &q)
}

#[test]
fn the_lab_finds_the_least_misfit_by_trying_every_extension() -> TestResult {
    // Independent of the closed form: the least of the misfit over a fine
    // grid of extensions is where the lab says it is.
    let mut least = (f64::INFINITY, 0.0);
    for i in 0..=800 {
        let o = f64::from(i) / 100.0;
        let frame = lab(&[("extension", o)])?.frame();
        let misfit = readout(&frame, "Misfit: the sum of the squared residuals")?;
        if misfit < least.0 {
            least = (misfit, o);
        }
    }
    let best = readout(&lab(&[])?.frame(), "Extension with the least misfit")?;
    assert!(
        (least.1 - best).abs() <= 0.005 + 1e-9,
        "{least:?} against {best}"
    );
    Ok(())
}
