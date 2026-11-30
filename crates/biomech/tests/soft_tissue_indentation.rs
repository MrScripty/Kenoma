//! T-F3 (R25a section 4, R25b section 4): the MULTIS probe pressed on skin,
//! fat and muscle, modelled with the solver's own soft-tissue parts
//! (`soft_tissue_strip`), against the in vivo indentation trials
//! (`neumann2018`; R25b's per-trial table
//! `tools/research/r25b/out/r25b_indent_trials.csv`, derived from the CC BY
//! archive).
//!
//! The probe is rigid, flat and frictionless (gel), pressed over its
//! half-width on the symmetry plane; the arm lies straight and relaxed.
//! Each layer's *compliance* is its thinning on the probe's centre line
//! regressed on the probe's pressure through zero, up to the trial's peak
//! pressure, as R25b read the trials.
//!
//! - `measure_the_trials_compliance_in_the_solvers_law` (ignored, a
//!   measurement): every arm trial at given moduli, written to a file for
//!   the pooled fit (`tools/research/st3/fit_fat.py`).
//! - `the_default_fat_matches_each_sites_measured_compliance`: the fitted
//!   default at each site's median trial lies within the site's measured
//!   spread.

#![allow(clippy::indexing_slicing, clippy::unwrap_used, clippy::expect_used)]

mod soft_tissue_strip;

use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

use biomech::tissue::interface::{InterfaceLaw, Tangential};
use biomech::tissue::skin::{ARM_SKIN, SKIN_PRESTRETCH};
use biomech::tissue::solid::NewtonOptions;
use soft_tissue_strip::{Strip, StripSpec};

/// The skin's fibres on the arm: 39.4° from the limb's axis (derived): the
/// mean, sexes weighted equally, of the studies at the model's reference
/// posture, `lakhani2021` (12 men, 69.7°) and `elouneg2025` (7 men 35.6°,
/// 23 women 21.7°) (R39a A1–A3; `tools/research/st3/st3_checks.py`).
pub const FIBRE_ANGLE_DEGREES: f64 = 39.4;

/// One arm trial of R25b's table.
#[derive(Clone, Debug)]
struct Trial {
    trial: String,
    subject: String,
    site: String,
    sex: String,
    half_width: f64,
    skin: f64,
    fat: f64,
    muscle: f64,
    peak_pressure: f64,
    c_fat: f64,
    c_muscle: f64,
    c_bulk: f64,
}

fn trials() -> Vec<Trial> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tools/research/r25b/out/r25b_indent_trials.csv"
    );
    let text = std::fs::read_to_string(path).expect("R25b's trial table");
    let mut lines = text.lines();
    let header: Vec<&str> = lines.next().unwrap().split(',').collect();
    let column = |name: &str| header.iter().position(|h| *h == name).unwrap();
    let (cohort, trial, subject, site, sex) = (
        column("cohort"),
        column("trial"),
        column("subject"),
        column("site"),
        column("sex"),
    );
    let (half, skin, fat, muscle) = (
        column("half_width_mm"),
        column("skin0_mm"),
        column("fat0_mm"),
        column("muscle0_mm"),
    );
    let (peak, cf, cm, cb) = (
        column("P_peak_kPa"),
        column("c_fat_mm_per_MPa"),
        column("c_muscle_mm_per_MPa"),
        column("c_bulk_mm_per_MPa"),
    );
    lines
        .filter_map(|line| {
            let f: Vec<&str> = line.split(',').collect();
            if f[cohort] != "in vivo" || !(f[site].starts_with("UA") || f[site].starts_with("LA")) {
                return None;
            }
            let num = |k: usize| f[k].parse::<f64>().ok();
            Some(Trial {
                trial: f[trial].to_string(),
                subject: f[subject].to_string(),
                site: f[site].to_string(),
                sex: f[sex].to_string(),
                half_width: num(half)? * 1e-3,
                skin: num(skin)? * 1e-3,
                fat: num(fat)? * 1e-3,
                muscle: num(muscle)? * 1e-3,
                peak_pressure: num(peak)? * 1e3,
                c_fat: num(cf)?,
                c_muscle: num(cm)?,
                c_bulk: num(cb)?,
            })
        })
        .collect()
}

/// The fat's inner face on the muscle: R25a's S T1 (R14i's loose tissue,
/// k_t 2 × 10⁶ Pa/m, τ 300 Pa), saturated under the probe.
fn fat_on_muscle() -> InterfaceLaw {
    InterfaceLaw::Sliding(Tangential::loose_tissue())
}

/// `ST3_SKIN`: `on` (the default), `none` (no skin) or `unstretched`
/// (built without its pre-stretch), for the measurement's decomposition.
fn skin_case() -> String {
    std::env::var("ST3_SKIN").unwrap_or_else(|_| "on".into())
}

fn spec(trial: &Trial, fat_shear: f64, muscle_shear: f64, fine: f64) -> StripSpec {
    let per_mm = |name: &str, otherwise: f64| -> f64 {
        std::env::var(name)
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(otherwise)
            * 1000.0
    };
    let case = skin_case();
    StripSpec {
        muscle: trial.muscle,
        fat: trial.fat.max(0.2e-3),
        skin: if case == "none" { 0.0 } else { trial.skin },
        muscle_shear,
        fat_shear,
        skin_law: ARM_SKIN,
        fibre_angle: FIBRE_ANGLE_DEGREES.to_radians(),
        prestretch: if case == "unstretched" {
            (1.0, 1.0)
        } else {
            SKIN_PRESTRETCH
        },
        fat_on_muscle: fat_on_muscle(),
        half_width: trial.half_width,
        fine,
        muscle_per_metre: per_mm("ST3_MUSCLE_PER_MM", 1.0),
        fat_per_metre: per_mm("ST3_FAT_PER_MM", 2.0),
        full_width: false,
    }
}

fn options() -> NewtonOptions {
    NewtonOptions {
        force_tolerance: 1e-9,
        max_iterations: 50,
        linear_tolerance: 1e-10,
        max_linear_iterations: 20_000,
    }
}

/// Compliances (fat, muscle, bulk; mm/MPa) of one trial's geometry pressed
/// to its peak pressure in `steps` equal pushes.
fn compliance(
    spec: &StripSpec,
    peak: f64,
    steps: usize,
    budget: f64,
) -> Result<(f64, f64, f64, usize), String> {
    let started = std::time::Instant::now();
    let mut strip = Strip::build(spec)?;
    let (fat0, muscle0) = strip.thicknesses();
    let probe = |strip: &mut Strip, push: f64| -> Result<(f64, f64, f64), String> {
        let pressure = strip.press(push, spec.half_width, &options())?;
        let (fat, muscle) = strip.thicknesses();
        Ok((pressure, fat0 - fat, muscle0 - muscle))
    };
    // A first small push gives the starting stiffness, and with it the push
    // that reaches the peak.
    let small = 0.02e-3;
    let (p_small, _, _) = probe(&mut strip, small)?;
    let total = 1.15 * peak / (p_small / small);
    let mut points = Vec::new();
    let mut push = 0.0;
    let mut step = total / steps as f64;
    while points.len() < 3 * steps {
        // A push that fails (a wedge turned inside out on the way) is
        // taken again in halves from the last balance.
        if started.elapsed().as_secs_f64() > budget {
            return Err(format!(
                "over the budget of {budget} s at {} points",
                points.len()
            ));
        }
        let mut tries = 0;
        let point = loop {
            let saved = (strip.x.clone(), strip.interface.clone());
            match probe(&mut strip, push + step) {
                Ok(point) => break point,
                Err(_) if tries < 3 => {
                    (strip.x, strip.interface) = saved;
                    step *= 0.5;
                    tries += 1;
                }
                Err(error) => return Err(error),
            }
        };
        push += step;
        if point.0 > peak {
            // Close on the peak itself and stop.
            let (last_p, last_push) = points
                .last()
                .map_or((p_small * 0.0, 0.0), |&(p, _, _, q)| (p, q));
            let back = last_push + (push - last_push) * (peak - last_p) / (point.0 - last_p);
            let point = probe(&mut strip, back)?;
            points.push((point.0, point.1, point.2, back));
            break;
        }
        points.push((point.0, point.1, point.2, push));
        if points.len() == steps && point.0 < 0.7 * peak {
            step *= 2.0;
        }
    }
    let through_zero = |k: usize| -> f64 {
        let (mut sxy, mut sxx) = (0.0, 0.0);
        for p in &points {
            let y = match k {
                0 => p.1,
                1 => p.2,
                _ => p.1 + p.2,
            };
            sxy += p.0 * y;
            sxx += p.0 * p.0;
        }
        // metres per pascal into mm per MPa.
        sxy / sxx * 1e9
    };
    Ok((
        through_zero(0),
        through_zero(1),
        through_zero(2),
        points.len(),
    ))
}

/// The moduli asked for by the environment: `ST3_MU_FAT` (Pa) and
/// `ST3_MU_MUSCLE` as `UA_A=…,UA_P=…,LA_A=…,LA_P=…` (Pa).
fn moduli() -> (f64, HashMap<String, f64>) {
    let fat = std::env::var("ST3_MU_FAT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(FITTED_FAT_SHEAR);
    let mut muscle: HashMap<String, f64> = FITTED_MUSCLE_SHEAR
        .iter()
        .map(|(s, m)| (s.to_string(), *m))
        .collect();
    if let Ok(text) = std::env::var("ST3_MU_MUSCLE") {
        for part in text.split(',') {
            if let Some((site, value)) = part.split_once('=') {
                if let Ok(value) = value.trim().parse() {
                    muscle.insert(site.trim().to_string(), value);
                }
            }
        }
    }
    (fat, muscle)
}

/// The fat's default shear modulus (`biomech::tissue::prism::ARM_FAT_SHEAR_MODULUS`,
/// all 95 subjects, sexes weighted equally) and the relaxed muscle's per
/// site from the same fit (`tools/research/st3/fit_fat.py linear:0.16`).
pub const FITTED_FAT_SHEAR: f64 = biomech::tissue::prism::ARM_FAT_SHEAR_MODULUS;
pub const FITTED_MUSCLE_SHEAR: [(&str, f64); 4] = [
    ("UA_A", 2.923e3),
    ("UA_P", 2.950e3),
    ("LA_A", 3.658e3),
    ("LA_P", 5.532e3),
];

#[test]
#[ignore = "a measurement: every arm trial (379), a few minutes on 8 threads"]
fn measure_the_trials_compliance_in_the_solvers_law() {
    let (fat_shear, muscle) = moduli();
    let fine = std::env::var("ST3_FINE")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(0.5e-3);
    let only: Option<usize> = std::env::var("ST3_ONLY").ok().and_then(|v| v.parse().ok());
    let mut list = trials();
    if let Some(n) = only {
        list.truncate(n);
    }
    let out = std::env::var("ST3_OUT").unwrap_or_else(|_| "target/st3/compliance.csv".into());
    let budget = std::env::var("ST3_BUDGET")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(300.0);
    if let Some(parent) = std::path::Path::new(&out).parent() {
        std::fs::create_dir_all(parent).unwrap();
    }
    // Each trial's row is written as it is finished (in the order they
    // finish), so that a long run can be followed and its rows used.
    let file = Mutex::new(std::fs::File::create(&out).unwrap());
    {
        use std::io::Write as _;
        writeln!(
            file.lock().unwrap(),
            "trial,subject,site,sex,mu_fat_Pa,mu_muscle_Pa,fine_m,c_fat_model,c_muscle_model,c_bulk_model,points,c_fat,c_muscle,c_bulk,seconds,error"
        )
        .unwrap();
    }
    let next = AtomicUsize::new(0);
    let failed = AtomicUsize::new(0);
    let threads = std::thread::available_parallelism()
        .map_or(4, |n| n.get())
        .min(8);
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| loop {
                let index = next.fetch_add(1, Ordering::Relaxed);
                let Some(t) = list.get(index) else {
                    break;
                };
                let m = muscle[&t.site];
                let spec = spec(t, fat_shear, m, fine);
                let scale: f64 = std::env::var("ST3_PEAK_SCALE").ok().and_then(|v| v.parse().ok()).unwrap_or(1.0);
                let started = std::time::Instant::now();
                let result = compliance(&spec, t.peak_pressure * scale, 8, budget);
                let seconds = started.elapsed().as_secs_f64();
                let row = match result {
                    Ok((cf, cm, cb, n)) => format!(
                        "{},{},{},{},{fat_shear},{m},{fine},{cf:.6},{cm:.6},{cb:.6},{n},{},{},{},{seconds:.1},",
                        t.trial, t.subject, t.site, t.sex, t.c_fat, t.c_muscle, t.c_bulk
                    ),
                    Err(e) => {
                        failed.fetch_add(1, Ordering::Relaxed);
                        format!(
                            "{},{},{},{},{fat_shear},{m},{fine},,,,,{},{},{},{seconds:.1},{}",
                            t.trial, t.subject, t.site, t.sex, t.c_fat, t.c_muscle, t.c_bulk, e.replace(',', ";")
                        )
                    }
                };
                use std::io::Write as _;
                let mut file = file.lock().unwrap();
                writeln!(file, "{row}").unwrap();
                file.flush().unwrap();
            });
        }
    });
    println!(
        "wrote {out}: {} trials, {} failed",
        list.len(),
        failed.load(Ordering::Relaxed)
    );
}

/// Mean and SD of a site's measured compliances, the sexes weighted equally.
fn site_spread(list: &[Trial], site: &str, value: impl Fn(&Trial) -> f64) -> (f64, f64) {
    let mut by_sex: HashMap<&str, Vec<f64>> = HashMap::new();
    for t in list.iter().filter(|t| t.site == site) {
        by_sex.entry(t.sex.as_str()).or_default().push(value(t));
    }
    let means: Vec<f64> = by_sex
        .values()
        .map(|v| v.iter().sum::<f64>() / v.len() as f64)
        .collect();
    let mean = means.iter().sum::<f64>() / means.len() as f64;
    let all: Vec<f64> = list.iter().filter(|t| t.site == site).map(value).collect();
    let sd = (all.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / (all.len() - 1) as f64).sqrt();
    (mean, sd)
}

#[test]
fn the_default_fat_matches_each_sites_measured_compliance() {
    let list = trials();
    let (fat_shear, muscle) = moduli();
    let mut outside = Vec::new();
    for site in ["UA_A", "UA_P", "LA_A", "LA_P"] {
        let mut here: Vec<&Trial> = list.iter().filter(|t| t.site == site).collect();
        let median = |f: &dyn Fn(&Trial) -> f64| -> f64 {
            let mut v: Vec<f64> = here.iter().map(|t| f(t)).collect();
            v.sort_by(f64::total_cmp);
            v[v.len() / 2]
        };
        let typical = Trial {
            trial: format!("{site} median"),
            subject: String::new(),
            site: site.to_string(),
            sex: String::new(),
            half_width: median(&|t| t.half_width),
            skin: median(&|t| t.skin),
            fat: median(&|t| t.fat),
            muscle: median(&|t| t.muscle),
            peak_pressure: median(&|t| t.peak_pressure),
            c_fat: 0.0,
            c_muscle: 0.0,
            c_bulk: 0.0,
        };
        here.clear();
        let (cf, _, cb, _) = compliance(
            &spec(&typical, fat_shear, muscle[site], 0.5e-3),
            typical.peak_pressure,
            8,
            f64::INFINITY,
        )
        .unwrap();
        let (fat_mean, fat_sd) = site_spread(&list, site, |t| t.c_fat);
        let (bulk_mean, bulk_sd) = site_spread(&list, site, |t| t.c_fat + t.c_muscle);
        println!(
            "{site}: fat {cf:.1} against {fat_mean:.1} ± {fat_sd:.1}; fat + muscle {cb:.1} against {bulk_mean:.1} ± {bulk_sd:.1} mm/MPa"
        );
        if (cf - fat_mean).abs() > fat_sd {
            outside.push(format!(
                "{site} fat {cf:.1} against {fat_mean:.1} ± {fat_sd:.1}"
            ));
        }
        if (cb - bulk_mean).abs() > bulk_sd {
            outside.push(format!(
                "{site} fat + muscle {cb:.1} against {bulk_mean:.1} ± {bulk_sd:.1}"
            ));
        }
    }
    assert!(
        outside.is_empty(),
        "outside the measured spread: {outside:?}"
    );
}
