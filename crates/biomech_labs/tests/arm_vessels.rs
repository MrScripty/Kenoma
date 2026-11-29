//! The chapter "Arteries and veins" (`book/src/arm/vessels.md`) and its lab
//! `vein-tube-law`.
//!
//! Every number the chapter quotes about the model outside its section "The
//! veins in the tissue" is measured here from the model itself, so that a
//! change to the model shows which sentence has to change with it:
//! - the vessels' sizes, read from the repaired vessel set's manifest
//!   (`models/atlas/bodyparts3d/vessels_interim/manifest.json`, written by
//!   `tools/meshes/repair_bp3d_vessels.py`);
//! - the veins' tube law, the blood column and the veins' filling, from
//!   `biomech::vessel` and `biomech_arm::veins`;
//! - the artery's slack under pressure, from `biomech::vessel::wall`.
//!
//! All of it is cheap: no tissue is solved. The section "The veins in the
//! tissue" (vessels rounds 3 to 5, neurovascular rounds 2 and 3) does quote numbers
//! that only a tissue run gives: the channels' room at rest, the walls'
//! holding pressures in contraction, the free walls' recovered push on 8, 6
//! and 4 mm cubes, the push back's effect and the still state's creep. They
//! are not checked here. They are the printed output of the ignored
//! measurements in `crates/biomech_arm/tests/veins.rs` (on the channel
//! walls, pushing on the walls, and the wall traction as the cubes shrink)
//! and of `crates/biomech/tests/tissue_channel_walls.rs` (the thick tube),
//! as their reports record them; a change to the tissue arm needs those
//! measurements re-run and the section re-read.

#![allow(clippy::indexing_slicing)] // see the biomech crate root

use biomech::vessel::channel::{hanging_elbow_depth, VenousPressure};
use biomech::vessel::hydrostatic::{gradient, MMHG};
use biomech::vessel::tube_law::{
    VenousTubeLaw, CMH2O, HALLIWILL_OFFSET_MMHG, HALLIWILL_SLOPE, REFERENCE_VENOUS_PRESSURE_MMHG,
    TISSUE_PRESSURE,
};
use biomech::vessel::wall::{calibrate_k2, GohWall, ThinTube};
use biomech_arm::veins::VeinSet;
use biomech_labs::create;
use biomech_labs::view::{Frame, SeriesKind};
use serde_json::Value;

type Failure = Box<dyn std::error::Error>;
type TestResult = Result<(), Failure>;

/// One square millimetre in square metres.
const MM2: f64 = 1e-6;

fn repository(relative: &str) -> Result<String, Failure> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(relative);
    Ok(std::fs::read_to_string(&path).map_err(|error| format!("{}: {error}", path.display()))?)
}

fn chapter() -> Result<String, Failure> {
    repository("book/src/arm/vessels.md")
}

/// `value` with `decimals` decimals and the minus sign the chapters print.
fn fixed(value: f64, decimals: usize) -> String {
    format!("{value:.decimals$}").replace('-', "−")
}

/// A number as the book's viewer prints a readout (`formatNumber` in
/// `book/src/labs/lab.js`).
fn shown(value: f64) -> String {
    let magnitude = value.abs();
    let decimals = if magnitude >= 100.0 {
        1
    } else if magnitude >= 10.0 {
        2
    } else {
        3
    };
    fixed(value, decimals)
}

fn assert_quotes(text: &str, quote: &str) {
    assert!(text.contains(quote), "the chapter does not say `{quote}`");
}

// ---------------------------------------------------------------------------
// The vessel set

fn manifest() -> Result<Value, Failure> {
    Ok(serde_json::from_str(&repository(
        "models/atlas/bodyparts3d/vessels_interim/manifest.json",
    )?)?)
}

fn file<'a>(manifest: &'a Value, name: &str) -> Result<&'a Value, Failure> {
    manifest["files"]
        .as_array()
        .ok_or("the manifest has no file list")?
        .iter()
        .find(|f| f["file"] == name)
        .ok_or_else(|| format!("the manifest has no `{name}`").into())
}

fn number(value: &Value) -> Result<f64, Failure> {
    value
        .as_f64()
        .ok_or_else(|| format!("{value} is not a number").into())
}

/// The model's value of the comparison row whose `what` starts with
/// `what`: the first number of its `model` text, as written there.
fn compared(manifest: &Value, what: &str) -> Result<String, Failure> {
    let row = manifest["comparison_with_measurements"]
        .as_array()
        .ok_or("the manifest has no comparisons")?
        .iter()
        .find(|row| row["what"].as_str().is_some_and(|w| w.starts_with(what)))
        .ok_or_else(|| format!("no comparison `{what}`"))?;
    let model = row["model"]
        .as_str()
        .ok_or("a comparison without a model")?;
    Ok(model
        .split_whitespace()
        .next()
        .ok_or("an empty model value")?
        .to_string())
}

#[test]
fn the_vessel_set_is_the_chapters() -> TestResult {
    let text = chapter()?;
    let manifest = manifest()?;
    let files = manifest["files"].as_array().ok_or("no file list")?;
    let kind = |f: &Value, k: &str| f["kind"] == k;
    let atlas: Vec<&Value> = files
        .iter()
        .filter(|f| f["atlas_file_id"].as_str().is_some())
        .collect();
    let arteries = files.iter().filter(|f| kind(f, "artery")).count();
    let veins = files.iter().filter(|f| kind(f, "vein")).count();
    let atlas_arteries = atlas.iter().filter(|f| kind(f, "artery")).count();
    let atlas_veins = atlas.iter().filter(|f| kind(f, "vein")).count();
    assert_eq!(atlas.len(), 15);
    assert_quotes(&text, "Fifteen of its arm vessels");
    assert_quotes(
        &text,
        &format!("{atlas_arteries} arteries and {atlas_veins} veins"),
    );
    assert_quotes(
        &text,
        &format!(
            "{} vessels in all, {arteries} arteries and {veins} veins",
            files.len()
        ),
    );
    assert_quotes(&text, &format!("The model has {} vessels", files.len()));
    // the wall-to-wall gap of the moved and added venae comitantes
    let gap = number(
        &file(&manifest, "FJ2341_medial_brachial_vein.obj")?["position_correction"]["gap_mm"],
    )?;
    assert_quotes(
        &text,
        &format!("artery's is {} mm, a judged value", fixed(gap, 1)),
    );
    Ok(())
}

#[test]
fn the_resized_vessels_are_the_chapters() -> TestResult {
    let text = chapter()?;
    let manifest = manifest()?;
    let correction = |name: &str| -> Result<Value, Failure> {
        Ok(file(&manifest, name)?["size_correction"].clone())
    };
    // radial and ulnar arteries: opened toward the wrist
    for (name, row) in [
        (
            "FJ2294_radial_artery.obj",
            "Radial artery, 2 cm above the wrist",
        ),
        ("FJ2310_ulnar_artery.obj", "Ulnar artery, the same place"),
    ] {
        let c = correction(name)?;
        let line = format!(
            "| {row}, outer | {} mm | {} mm |",
            fixed(number(&c["site_before_mm"])?, 2),
            fixed(number(&c["site_after_mm"])?, 2)
        );
        assert_quotes(&text, &line);
    }
    let radial = number(&correction("FJ2294_radial_artery.obj")?["scale_at_wrist_end"])?;
    let ulnar = number(&correction("FJ2310_ulnar_artery.obj")?["scale_at_wrist_end"])?;
    assert_quotes(
        &text,
        &format!(
            "to {} (radial) and {} (ulnar)",
            fixed(radial, 3),
            fixed(ulnar, 3)
        ),
    );
    // the deep brachial artery: calibre and length
    let deep = correction("FJ2277_deep_brachial_artery.obj")?;
    assert_quotes(
        &text,
        &format!(
            "| Deep brachial artery, its first 10 mm, outer | {} mm | {} mm |",
            fixed(number(&deep["first_10mm_before_mm"])?, 2),
            compared(&manifest, "deep brachial artery, first 10 mm")?
        ),
    );
    assert_quotes(
        &text,
        &format!(
            "| Deep brachial artery, length | {} mm | {} mm |",
            fixed(number(&deep["length_before_mm"])?, 1),
            fixed(number(&deep["length_after_mm"])?, 1)
        ),
    );
    // the cephalic vein
    let cephalic = correction("FJ2272_cephalic_vein.obj")?;
    assert_quotes(
        &text,
        &format!(
            "| Cephalic vein, middle of its length | {} mm | {} mm | {} mm,",
            fixed(number(&cephalic["median_before_mm"])?, 2),
            compared(&manifest, "cephalic vein, median of stations")?,
            fixed(number(&cephalic["target_mm"])?, 2)
        ),
    );
    // the brachial venae comitantes
    let brachial = correction("FJ2341_medial_brachial_vein.obj")?;
    let at_site = fixed(number(&brachial["atlas_at_site_mm"])?, 2);
    let target = fixed(number(&brachial["target_mm"])?, 2);
    let spread = fixed(number(&brachial["target_sd_mm"])?, 2);
    assert_quotes(
        &text,
        &format!(
            "| Brachial veins, 5 cm above the elbow | {at_site} mm | {target} mm | {target} ± {spread} mm |"
        ),
    );
    assert_quotes(
        &text,
        &format!(
            "{at_site} mm across 5 cm above the elbow and {} mm across at the middle",
            fixed(number(&brachial["atlas_median_mm"])?, 2)
        ),
    );
    assert_quotes(
        &text,
        &format!(
            "one factor, {}, along its whole length",
            fixed(number(&brachial["scale"])?, 3)
        ),
    );
    assert_eq!(number(&brachial["subjects"])?, 69.0);
    assert_quotes(&text, &format!("= \\frac{{194.3}}{{69}} = {target}"));
    assert_quotes(&text, &format!("Its spread, {spread} mm"));
    assert_quotes(
        &text,
        &format!("the brachial veins are {target} mm, the subject-weighted mean of 69"),
    );
    assert_quotes(&text, &format!("not the atlas's {at_site} mm"));
    // the added veins
    assert_eq!(
        compared(&manifest, "lateral brachial vein (generated")?,
        target
    );
    assert_quotes(
        &text,
        &format!(
            "| Second radial vein | none | {} mm |",
            compared(&manifest, "lateral radial vein (generated")?
        ),
    );
    assert_quotes(
        &text,
        &format!(
            "| Second ulnar vein | none | {} mm |",
            compared(&manifest, "medial ulnar vein (generated")?
        ),
    );
    Ok(())
}

#[test]
fn the_vessels_compared_with_measurements_are_the_chapters() -> TestResult {
    let text = chapter()?;
    let manifest = manifest()?;
    for (what, row) in [
        (
            "brachial artery 10 mm above its lower end",
            "| Brachial artery, 10 mm above where it divides, outer |",
        ),
        (
            "brachial artery lower end below the epicondyle midpoint",
            "| Where the brachial artery divides, below the elbow's bony knobs |",
        ),
        (
            "basilic vein 2-4 cm",
            "| Basilic vein, 2 to 4 cm above the elbow |",
        ),
        (
            "median cubital vein",
            "| Median cubital vein, across the front of the elbow |",
        ),
        (
            "cephalic vein at the epicondyle level",
            "| Cephalic vein at the elbow |",
        ),
        (
            "medial brachial vein on the epicondylar line",
            "| Brachial vein on the line of the elbow's knobs |",
        ),
    ] {
        assert_quotes(&text, &format!("{row} {} mm |", compared(&manifest, what)?));
    }
    let axillary = compared(&manifest, "axillary vein, 20 mm")?;
    assert_quotes(
        &text,
        &format!("axillary vein in the armpit is {axillary} mm"),
    );
    let at_4 = compared(
        &manifest,
        "radial vein (the atlas's, medial of the artery) 4 cm",
    )?;
    let at_6 = compared(
        &manifest,
        "radial vein (the atlas's, medial of the artery) 6 cm",
    )?;
    assert_quotes(
        &text,
        &format!("radial vein is {at_4} and {at_6} mm across at 4 and 6 cm"),
    );
    let ulnar = compared(&manifest, "ulnar vein (the atlas's)")?;
    assert_quotes(
        &text,
        &format!("ulnar vein is {ulnar} mm (middle of its length)"),
    );
    Ok(())
}

// ---------------------------------------------------------------------------
// The tube law

fn area_mm2(law: &VenousTubeLaw, mmhg: f64) -> f64 {
    law.area(mmhg * MMHG) / MM2
}

fn width_mm(area_mm2: f64) -> f64 {
    2.0 * (area_mm2 / std::f64::consts::PI).sqrt()
}

#[test]
fn the_tube_law_and_its_worked_example_are_the_chapters() -> TestResult {
    let text = chapter()?;
    let law = VenousTubeLaw::oue2017_brachial();
    // the constants
    let a0 = law.fit.area_at_zero / MM2;
    let span = law.fit.span / MM2;
    let scale = law.fit.scale / MMHG;
    let stiff = law.fit.stiff_compliance / MM2 * MMHG;
    let cuff_area = |c: f64| law.fit.area(c * MMHG) / MM2;
    assert_quotes(&text, &format!("A_0 = {}", fixed(a0, 4)));
    assert_quotes(&text, &format!("\\Delta A = {}", fixed(span, 4)));
    assert_quotes(&text, &format!("p_c = {}", fixed(scale, 3)));
    assert_quotes(&text, &format!("c_s = {}", fixed(stiff, 5)));
    assert_quotes(&text, &format!("the vein starts at {} mm²", fixed(a0, 2)));
    assert_quotes(&text, &format!("gains up to {} mm² more", fixed(span, 2)));
    assert_quotes(&text, &format!("only {} mm² for each", fixed(stiff, 5)));
    // how closely it follows the pooled curve it is fitted to
    let csv = repository("reference/measurements/k_oue2017_brachial_vein_pressure_area.csv")?;
    let pooled = pooled_oue2017(&csv)?;
    assert_eq!(pooled.len(), 13);
    let rms = (pooled
        .iter()
        .map(|&[c, a]| (cuff_area(c) - a).powi(2))
        .sum::<f64>()
        / pooled.len() as f64)
        .sqrt();
    assert_quotes(&text, &format!("within {} mm² on average", fixed(rms, 3)));
    let (first, last) = (pooled[0], pooled[pooled.len() - 1]);
    assert_quotes(
        &text,
        &format!(
            "from {} mm² at {:.0} mmHg to {} mm² at {:.0} mmHg",
            fixed(first[1], 2),
            first[0],
            fixed(last[1], 2),
            last[0]
        ),
    );
    // the axis: intravenous from cuff (halliwill1999), less the tissue
    // pressure (ryder1944)
    let tissue = TISSUE_PRESSURE / MMHG;
    assert_quotes(
        &text,
        &format!("27.6 mmH₂O, which is {} mmHg", fixed(tissue, 2)),
    );
    assert_quotes(
        &text,
        &format!(
            "c = \\frac{{p_t + {} + {}}}{{{}}}",
            fixed(tissue, 2),
            fixed(-HALLIWILL_OFFSET_MMHG, 1),
            fixed(HALLIWILL_SLOPE, 2)
        ),
    );
    let zero_cuff = law.cuff_at(0.0) / MMHG;
    let zero = area_mm2(&law, 0.0);
    assert_quotes(
        &text,
        &format!(
            "a cuff pressure of {} mmHg, where the fit gives {} mm²",
            fixed(zero_cuff, 2),
            fixed(zero, 3)
        ),
    );
    // the collapse stiffness, derived
    let one_sd = 3.5 * CMH2O / MMHG;
    let k_p = law.collapse_stiffness / MMHG;
    assert_quotes(&text, &format!("which is {} mmHg", fixed(one_sd, 2)));
    assert_quotes(
        &text,
        &format!("0.1^{{-3/2}} = {}", fixed(0.1f64.powf(-1.5), 1)),
    );
    assert_quotes(
        &text,
        &format!("K_p = \\frac{{2.57}}{{31.6 - 1}} = {}", fixed(k_p, 4)),
    );
    assert!((area_mm2(&law, -one_sd) / zero - 0.1).abs() < 1e-9);
    assert_quotes(
        &text,
        &format!("collapses within about {} mmHg", fixed(one_sd, 1)),
    );

    // the worked example: lying, at the reference pressure
    let rest_p = law.reference_pressure / MMHG;
    let rest_c = law.cuff_at(law.reference_pressure) / MMHG;
    let ratio = rest_c / scale;
    let t = ratio.tanh();
    let rest = area_mm2(&law, rest_p);
    assert_quotes(
        &text,
        &format!("p_t = 11.3 - {} = {}", fixed(tissue, 2), fixed(rest_p, 2)),
    );
    assert_quotes(
        &text,
        &format!(
            "c = ({} + {} + 0.3)/0.95 = {}",
            fixed(rest_p, 2),
            fixed(tissue, 2),
            fixed(rest_c, 2)
        ),
    );
    assert_quotes(
        &text,
        &format!("c/p_c = {}/21.552 = {}", fixed(rest_c, 2), fixed(ratio, 3)),
    );
    assert_quotes(
        &text,
        &format!("\\tanh {} = {}", fixed(ratio, 3), fixed(t, 4)),
    );
    assert_quotes(
        &text,
        &format!(
            "= 3.6092 + {} + {} = {}",
            fixed(span * t, 4),
            fixed(stiff * rest_c, 4),
            fixed(rest, 3)
        ),
    );
    assert_quotes(
        &text,
        &format!(
            "2\\sqrt{{{}/\\pi}} = {}$ mm",
            fixed(rest, 3),
            fixed(width_mm(rest), 2)
        ),
    );
    // hanging: the column of 23 mmHg (cappelletti2022)
    let hang_p = rest_p + 23.0;
    let hang_c = law.cuff_at(hang_p * MMHG) / MMHG;
    let t2 = (hang_c / scale).tanh();
    let hang = area_mm2(&law, hang_p);
    let rise = law.area_ratio(hang_p * MMHG);
    assert_quotes(&text, &format!("p_t = {}$ mmHg", fixed(hang_p, 2)));
    assert_quotes(
        &text,
        &format!(
            "\\tanh({}/21.552) = \\tanh {} = {}",
            fixed(hang_c, 2),
            fixed(hang_c / scale, 3),
            fixed(t2, 4)
        ),
    );
    assert_quotes(&text, &format!("so $c = {}$", fixed(hang_c, 2)));
    assert_quotes(
        &text,
        &format!(
            "A = 3.6092 + {} + {} = {}",
            fixed(span * t2, 4),
            fixed(stiff * hang_c, 4),
            fixed(hang, 3)
        ),
    );
    assert_quotes(
        &text,
        &format!("{}/{} = {}", fixed(hang, 3), fixed(rest, 3), fixed(rise, 3)),
    );
    assert_quotes(
        &text,
        &format!("holds {} % more blood", fixed(100.0 * (rise - 1.0), 1)),
    );
    // squeezed by 2 mmHg
    let base = 1.0 + 2.0 / k_p;
    let factor = base.powf(-2.0 / 3.0);
    let squeezed = area_mm2(&law, -2.0);
    assert_quotes(&text, &format!("1 + 2/0.0841 = {}", fixed(base, 1)));
    assert_quotes(&text, &format!("24.8^{{-2/3}} = {}", fixed(factor, 3)));
    assert_quotes(
        &text,
        &format!("{} \\times 0.118 = {}", fixed(zero, 3), fixed(squeezed, 3)),
    );
    assert_quotes(
        &text,
        &format!(
            "{} % of its resting area",
            fixed(100.0 * squeezed / rest, 1)
        ),
    );
    Ok(())
}

/// (cuff pressure mmHg, area mm²) of the pooled rows of the digitised
/// `oue2017` curves.
fn pooled_oue2017(csv: &str) -> Result<Vec<[f64; 2]>, Failure> {
    csv.lines()
        .filter(|line| {
            line.starts_with("brachial vein CSA at cuff pressure ")
                && line.contains(",pooled by subjects,")
        })
        .map(|line| {
            let fields: Vec<&str> = line.split(',').collect();
            let p: f64 = fields[0]
                .trim_start_matches("brachial vein CSA at cuff pressure ")
                .trim_end_matches(" mmHg")
                .parse()?;
            Ok([p, fields[2].parse()?])
        })
        .collect()
}

#[test]
fn the_tube_law_checks_are_the_chapters() -> TestResult {
    let text = chapter()?;
    let law = VenousTubeLaw::oue2017_brachial();
    let tissue = TISSUE_PRESSURE / MMHG;
    let lying = width_mm(area_mm2(&law, REFERENCE_VENOUS_PRESSURE_MMHG - tissue));
    let upright = width_mm(area_mm2(&law, 4.55 - tissue));
    // the measured lumen they are compared with, shima1992: 2.7 ± 0.75 mm
    for width in [lying, upright] {
        assert!((2.7 - 0.75..=2.7 + 0.75).contains(&width), "{width}");
    }
    assert_quotes(
        &text,
        &format!("11.3 mmHg | {} mm | 2.7 ± 0.75 mm", fixed(lying, 2)),
    );
    assert_quotes(&text, &format!("4.55 mmHg | {} mm |", fixed(upright, 2)));
    assert_quotes(
        &text,
        &format!("{} mm against 2.7 ± 0.75 mm", fixed(lying, 2)),
    );
    // hanging: between the basilic's 27.2 % and the cephalic's 41.8 %
    let rise = 100.0 * (law.area_ratio(law.reference_pressure + 23.0 * MMHG) - 1.0);
    assert!((27.2..=41.8).contains(&rise), "{rise}");
    assert_quotes(&text, &format!("(+23 mmHg) | {} % |", fixed(rise, 1)));
    // like for like with the probe "above the elbow": 0 to 6 cm above it
    // in a 30 cm arm (cappelletti2022's own column, rho 1060 kg/m3)
    let probe = |above: f64| {
        let column = 1060.0 * 9.80665 * (0.30 - above);
        100.0 * (law.area_ratio(law.reference_pressure + column) - 1.0)
    };
    let (near, far) = (probe(0.0), probe(0.06));
    for r in [near, far] {
        assert!((27.2..=41.8).contains(&r), "{r}");
    }
    assert_quotes(&text, &format!("{} to {} %", fixed(far, 1), fixed(near, 1)));
    assert_quotes(
        &text,
        &format!("{} % between 27.2 % and 41.8 %", fixed(rise, 1)),
    );
    // the two chamber leads it fails
    let widening = |from: f64, to: f64| {
        100.0 * (width_mm(area_mm2(&law, to)) / width_mm(area_mm2(&law, from)) - 1.0)
    };
    assert_quotes(
        &text,
        &format!(
            "the law gives {} % and {} %",
            fixed(widening(60.0, 140.0), 1),
            fixed(widening(30.0, 180.0), 1)
        ),
    );
    Ok(())
}

#[test]
fn the_blood_column_and_the_hanging_veins_are_the_chapters() -> TestResult {
    let text = chapter()?;
    assert_quotes(
        &text,
        &format!(
            "that is {} mmHg for each centimetre",
            fixed(gradient() * 0.01 / MMHG, 2)
        ),
    );
    assert_quotes(
        &text,
        &format!("that is {} m of blood", fixed(hanging_elbow_depth(), 3)),
    );
    let hanging = VenousPressure::upright().at_depth(hanging_elbow_depth()) / MMHG;
    assert_quotes(&text, &format!("4.55 + 23 = {}", fixed(hanging, 2)));
    // the six deep veins with nothing outside, upright, the arm hanging
    let set = VeinSet::atlas()?;
    let ratios: Vec<f64> = set
        .free()?
        .iter()
        .map(|s| s.volume / s.reference_volume)
        .collect();
    assert_eq!(ratios.len(), 6);
    assert_quotes(
        &text,
        &format!(
            "brachial pair to {} and {} times",
            fixed(ratios[0], 2),
            fixed(ratios[1], 2)
        ),
    );
    let forearm = &ratios[2..];
    let lo = forearm.iter().copied().fold(f64::INFINITY, f64::min);
    let hi = forearm.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    assert_quotes(
        &text,
        &format!(
            "forearm pairs to {} to {} times",
            fixed(lo, 2),
            fixed(hi, 2)
        ),
    );
    let stations: usize = set.veins.iter().map(|v| v.channel.stations.len()).sum();
    assert_quotes(
        &text,
        &format!("six deep veins, as {stations} cross-sections"),
    );
    // the channel kept round each deep vein: its radius plus the sheath
    assert_quotes(
        &text,
        &format!(
            "a sheath of loose tissue {} mm thick (a judged value)",
            fixed(biomech_arm::veins::SHEATH * 1e3, 1)
        ),
    );
    Ok(())
}

// ---------------------------------------------------------------------------
// The artery

#[test]
fn the_pressurised_artery_goes_slack_as_the_chapter_says() -> TestResult {
    let text = chapter()?;
    // R18b's nominal 120/80 mmHg: mean 93.3 mmHg; brachial-sized tube,
    // mid-wall radius 2.0 mm, Laplace hoop stress 62 kPa, prestretch 1.2
    let p = (80.0 + 40.0 / 3.0) * MMHG;
    let (lambda, radius, hoop) = (1.2, 2.0e-3, 62e3);
    assert_quotes(
        &text,
        &format!("mean pressure of {} mmHg", fixed(p / MMHG, 1)),
    );
    let femoral = GohWall::jadidi2021_young_femoral();
    // the distal brachial's 15 ×10⁻³ per kPa (bjarnegard2010, abstract)
    let k2 = calibrate_k2(femoral, p, lambda, radius, hoop, 15e-6)?;
    assert_quotes(
        &text,
        &format!(
            "from that artery's {} to {}",
            fixed(femoral.k2, 2),
            fixed(k2, 1)
        ),
    );
    let slack_of = |wall: GohWall| -> Result<(ThinTube, f64), Failure> {
        let tube = ThinTube::matching(wall, p, lambda, radius, hoop)?;
        let (mut lo, mut hi) = (1.0, lambda);
        assert!(tube.effective_axial_force(p, lo)? < 0.0);
        assert!(tube.effective_axial_force(p, hi)? > 0.0);
        for _ in 0..100 {
            let mid = 0.5 * (lo + hi);
            if tube.effective_axial_force(p, mid)? < 0.0 {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        Ok((tube, 0.5 * (lo + hi)))
    };
    let (tube, slack) = slack_of(femoral.with_k2(k2))?;
    let wall = tube.wall_axial_force(p, lambda)?;
    let effective = tube.effective_axial_force(p, lambda)?;
    assert_quotes(
        &text,
        &format!(
            "the wall pulls with {} N, the pressure takes {} N of it, and {} N is left",
            fixed(wall, 2),
            fixed(wall - effective, 2),
            fixed(effective, 2)
        ),
    );
    assert_quotes(
        &text,
        &format!("goes slack at a stretch of {}", fixed(slack, 3)),
    );
    assert_quotes(
        &text,
        &format!(
            "1 - \\frac{{{}}}{{1.2}} = {}\\ \\%",
            fixed(slack, 3),
            fixed(100.0 * (1.0 - slack / lambda), 1)
        ),
    );
    assert_quotes(
        &text,
        &format!(
            "give up {} % of its length before it folds",
            fixed(100.0 * (1.0 - slack / lambda), 1)
        ),
    );
    assert_quotes(
        &text,
        &format!("1 - 1/1.2 = {}", fixed(100.0 * (1.0 - 1.0 / lambda), 1)),
    );
    let (_, own) = slack_of(femoral)?;
    assert_quotes(&text, &format!("go slack sooner, at {}", fixed(own, 2)));
    Ok(())
}

// ---------------------------------------------------------------------------
// The lab

fn readout(frame: &Frame, label: &str) -> Result<f64, Failure> {
    frame
        .readouts
        .iter()
        .find(|readout| readout.label == label)
        .map(|readout| readout.value)
        .ok_or_else(|| format!("no readout `{label}`").into())
}

const AREA: &str = "Lumen area";
const WIDTH: &str = "Diameter of a circle of that area";
const SHARE: &str = "Share of the resting area (9.27 mmHg across the wall)";

#[test]
fn the_tube_law_lab_reproduces_the_worked_example() -> TestResult {
    let text = chapter()?;
    assert_quotes(&text, "<kenoma-lab name=\"vein-tube-law\"></kenoma-lab>");
    let mut lab = create("vein-tube-law")?;
    let law = VenousTubeLaw::oue2017_brachial();
    // step 1: the default is the worked example's resting vein
    let frame = lab.frame();
    let rest_p = law.reference_pressure / MMHG;
    let rest = area_mm2(&law, rest_p);
    assert!((readout(&frame, "Transmural pressure")? - rest_p).abs() < 1e-12);
    assert!((readout(&frame, AREA)? - rest).abs() < 1e-12);
    assert_quotes(
        &text,
        &format!(
            "the lumen is {} mm², a circle {} mm across, {} % of the resting area",
            shown(readout(&frame, AREA)?),
            shown(readout(&frame, WIDTH)?),
            shown(readout(&frame, SHARE)?)
        ),
    );
    assert!(frame.notice.is_empty());
    // step 2: hanging
    lab.set("pressure", 32.27)?;
    let frame = lab.frame();
    assert_quotes(
        &text,
        &format!(
            "It reads {} %, and the area {} mm²",
            shown(readout(&frame, SHARE)?),
            shown(readout(&frame, AREA)?)
        ),
    );
    // step 3: squeezed
    lab.set("pressure", -2.0)?;
    let frame = lab.frame();
    assert!((readout(&frame, AREA)? - area_mm2(&law, -2.0)).abs() < 1e-12);
    assert_quotes(
        &text,
        &format!(
            "The lumen is {} mm², {} % of resting",
            shown(readout(&frame, AREA)?),
            shown(readout(&frame, SHARE)?)
        ),
    );
    assert!(frame.notice.contains("not measured in the arm"));
    // step 5: the compliance falls past about 25 mmHg
    let mut compliance = Vec::new();
    for p in [5.0, 25.0, 50.0] {
        lab.set("pressure", p)?;
        compliance.push(readout(&lab.frame(), "Compliance: area gained per mmHg")?);
    }
    assert!(compliance[0] > compliance[1] && compliance[1] > compliance[2]);
    assert!(compliance[2] < 0.25 * compliance[0], "{compliance:?}");
    // Play sweeps the pressure, Reset returns it
    lab.set("pressure", rest_p)?;
    lab.advance(2.0)?;
    assert!(readout(&lab.frame(), "Transmural pressure")? > rest_p + 1.0);
    lab.reset();
    assert!((readout(&lab.frame(), "Transmural pressure")? - rest_p).abs() < 1e-12);
    Ok(())
}

/// The lab against published data: its measured points are the committed
/// digitisation of `oue2017`, its cadaver point is `shima1992`'s lumen, and
/// the law it draws passes within the measured spread of both and within
/// the posture change measured in the arm's superficial veins
/// (`cappelletti2022`), which it was not fitted to.
#[test]
fn the_tube_law_lab_agrees_with_the_measured_veins() -> TestResult {
    let lab = create("vein-tube-law")?;
    let frame = lab.frame();
    let plot = frame
        .plots
        .iter()
        .find(|plot| plot.name == "area")
        .ok_or("no plot `area`")?;
    let csv = repository("reference/measurements/k_oue2017_brachial_vein_pressure_area.csv")?;
    let pooled = pooled_oue2017(&csv)?;
    let measured: Vec<_> = plot
        .series
        .iter()
        .filter(|s| s.kind == SeriesKind::Measured)
        .collect();
    let oue = measured
        .iter()
        .find(|s| s.source.as_deref() == Some("oue2017"))
        .ok_or("no oue2017 series")?;
    // the cuff pressures, plotted at the transmural pressure the law gives
    // them (halliwill1999, ryder1944)
    let law = VenousTubeLaw::oue2017_brachial();
    let converted: Vec<[f64; 2]> = pooled
        .iter()
        .map(|&[c, a]| [law.transmural_at_cuff(c * MMHG) / MMHG, a])
        .collect();
    assert_eq!(oue.points, converted);
    let model = plot
        .series
        .iter()
        .find(|s| s.kind == SeriesKind::Model)
        .ok_or("no model series")?;
    // the drawn curve, read between its samples
    let drawn_at = |p: f64| -> Result<f64, Failure> {
        let pair = model
            .points
            .windows(2)
            .find(|w| w[0][0] <= p && p <= w[1][0])
            .ok_or_else(|| format!("no model point near {p} mmHg"))?;
        let t = (p - pair[0][0]) / (pair[1][0] - pair[0][0]);
        Ok(pair[0][1] + t * (pair[1][1] - pair[0][1]))
    };
    for [p, a] in &converted {
        // the digitisation's standard error is about 1 mm²
        let drawn = drawn_at(*p)?;
        assert!((drawn - a).abs() < 0.1, "{p} mmHg: {drawn} against {a}");
    }
    let cadaver = measured
        .iter()
        .find(|s| s.source.as_deref() == Some("shima1992"))
        .ok_or("no shima1992 point")?;
    let [[p, a]] = cadaver.points.as_slice() else {
        return Err("the cadaver series is one point".into());
    };
    let band = |d: f64| std::f64::consts::PI * (0.5 * d).powi(2);
    let drawn = drawn_at(*p)?;
    assert!((band(2.7) - a).abs() < 1e-12);
    assert!((band(2.7 - 0.75)..=band(2.7 + 0.75)).contains(&drawn));
    assert!((p - law.reference_pressure / MMHG).abs() < 1e-12);
    let rise = law.area_ratio(law.reference_pressure + 23.0 * MMHG) - 1.0;
    assert!((0.272..=0.418).contains(&rise), "{rise}");
    Ok(())
}
