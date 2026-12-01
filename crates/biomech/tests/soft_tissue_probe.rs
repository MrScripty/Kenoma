//! T-F3 like for like (soft-tissue round ST4; R47a section 4.4): the MULTIS
//! probe pressed on a three-dimensional block of the solver's own skin,
//! fat and muscle (`soft_tissue_block`), against the in vivo indentation
//! trials (`neumann2018`; R25b's per-trial table
//! `tools/research/r25b/out/r25b_indent_trials.csv` and ST4's preloads
//! `tools/research/st4/out/st4_probe_preload.csv`, both derived from the
//! CC BY archive).
//!
//! As the trials were run and read:
//! - the probe is rigid, flat and frictionless (gel), its face 45 × 8 mm
//!   (14L5) or 45 × 15 mm (9L4), its long axis along the limb;
//! - it is first pressed to the force already on it at MULTIS's first
//!   analysed frame (the preload, 0.6–0.8 N normal at the site medians),
//!   then to the trial's peak force above that;
//! - each layer's compliance is its thinning on the probe's centre line
//!   from the preloaded state, regressed through zero on the probe's
//!   pressure above the preload, up to the peak (R25b's `indent_table.py`).
//!
//! The fat is ST4's design (R47a 2.4): the superficial fat (0.13 of the
//! fat, `yamada2024`, derived) bonded to the skin, sliding on the deep fat
//! by S T1 at the membranous layer; the deep fat bonded to the muscle's
//! fascia. Brackets by the environment (`ST4_*`, see [`Case`]).
//!
//! - `the_probe_block_matches_each_sites_measured_compliance` (T-F3,
//!   ignored for its length): each site's median trial in three dimensions
//!   at the default moduli, within the site's measured mean ± SD (sexes
//!   weighted equally), for the fat and for fat and muscle together.
//! - `measure_the_site_medians` (ignored): the same with the brackets
//!   printed.
//! - `measure_every_trial` (ignored): every arm trial, written to a file for
//!   the pooled fit (`tools/research/st4/fit_probe.py`).

#![allow(clippy::indexing_slicing, clippy::unwrap_used, clippy::expect_used)]

mod soft_tissue_block;

use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

use biomech::tissue::interface::{InterfaceLaw, Tangential};
use biomech::tissue::prism::ARM_FAT_SHEAR_MODULUS;
use biomech::tissue::skin::{prestretch_bracket, ARM_SKIN};
use biomech::tissue::solid::NewtonOptions;
use soft_tissue_block::{indent, Block, BlockSpec, Compliance, Loading, Section, SkinEdges};

/// The skin's fibres on the arm: 39.4° from the limb's axis (derived, ST3).
pub const FIBRE_ANGLE_DEGREES: f64 = 39.4;
/// The superficial fat's share of the fat: 0.5 at the four central sites
/// (derived, R48b: the membranous line in the MULTIS cines of 95 subjects,
/// 0.49 with the sexes weighted equally; men 0.44, women 0.53). Range
/// 0.3–0.7 (`ST4_SHARE`).
pub const SUPERFICIAL_SHARE: f64 = 0.5;

/// One arm trial.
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
    /// Force above the preload at the peak, newtons.
    peak: f64,
    /// Normal force at the first analysed frame, newtons.
    preload: f64,
    side: f64,
    c_fat: f64,
    c_muscle: f64,
}

fn trials() -> Vec<Trial> {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tools/research/");
    let preload_text = std::fs::read_to_string(format!("{root}st4/out/st4_probe_preload.csv"))
        .expect("ST4's preloads");
    let mut preloads: HashMap<String, (f64, f64)> = HashMap::new();
    let mut lines = preload_text.lines();
    let header: Vec<&str> = lines.next().unwrap().split(',').collect();
    let col = |name: &str| header.iter().position(|h| *h == name).unwrap();
    let (t, p, s) = (
        col("trial"),
        col("preload_normal_N"),
        col("side_over_normal_at_peak"),
    );
    for line in lines {
        let f: Vec<&str> = line.split(',').collect();
        preloads.insert(
            f[t].to_string(),
            (f[p].parse().unwrap(), f[s].parse().unwrap_or(0.0)),
        );
    }
    let text = std::fs::read_to_string(format!("{root}r25b/out/r25b_indent_trials.csv"))
        .expect("R25b's trial table");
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
    let (half, skin, fat, muscle, peak) = (
        column("half_width_mm"),
        column("skin0_mm"),
        column("fat0_mm"),
        column("muscle0_mm"),
        column("F_peak_N"),
    );
    let (cf, cm) = (column("c_fat_mm_per_MPa"), column("c_muscle_mm_per_MPa"));
    lines
        .filter_map(|line| {
            let f: Vec<&str> = line.split(',').collect();
            if f[cohort] != "in vivo" || !(f[site].starts_with("UA") || f[site].starts_with("LA")) {
                return None;
            }
            let num = |k: usize| f[k].parse::<f64>().ok();
            let (preload, side) = *preloads.get(f[trial])?;
            Some(Trial {
                trial: f[trial].to_string(),
                subject: f[subject].to_string(),
                site: f[site].to_string(),
                sex: f[sex].to_string(),
                half_width: num(half)? * 1e-3,
                skin: num(skin)? * 1e-3,
                fat: num(fat)? * 1e-3,
                muscle: num(muscle)? * 1e-3,
                peak: num(peak)?,
                preload,
                side,
                c_fat: num(cf)?,
                c_muscle: num(cm)?,
            })
        })
        .collect()
}

/// The fat's and the relaxed muscle's shear moduli of the probe model:
/// the fat's default ([`ARM_FAT_SHEAR_MODULUS`]) and the muscle's per site,
/// both refitted by ST4 in the solver's own law
/// (`tools/research/st4/fit_probe.py`; report `soft-tissue-st4.md`).
pub const FITTED_MUSCLE_SHEAR: [(&str, f64); 4] = [
    ("UA_A", 2.923e3),
    ("UA_P", 2.950e3),
    ("LA_A", 3.658e3),
    ("LA_P", 5.532e3),
];

fn env_f64(name: &str) -> Option<f64> {
    std::env::var(name).ok().and_then(|v| v.parse().ok())
}

fn env_str(name: &str, otherwise: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| otherwise.into())
}

/// A modelling case, from the environment:
/// - `ST4_SECTION`: `full` (default) or `plane` (plane strain);
/// - `ST4_SHARE` (the superficial share, 0.5) and `ST4_POSTERIOR_TWO` (two
///   layers at the posterior forearm too; one by default, judged);
/// - `ST4_LAYERS`: `two` (default) or `one` (ST3: one layer sliding on the
///   muscle by S T1);
/// - `ST4_PRESTRETCH`: `mid` (default), `low`, `high` or `unstretched`;
/// - `ST4_EDGE` (m): the probe's edge radius, 0 (a flat face held, as R25b and
///   ST3; a rounded edge by penalty contact stalls Newton's method in about
///   half the trials, so it is a sensitivity only);
/// - `ST4_EDGES`: `held` (default) or `dead` (the skin drawn in against a
///   dead load equal to its pre-tension);
/// - `ST4_SIDE`: `none` (default) or `measured` (the probe moved across
///   until its side force is the trial's measured share);
/// - `ST4_FINE`, `ST4_ALONG` (m): spacing at the probe's edges and inside
///   its face along the limb (0.5 mm and 2 mm);
/// - `ST4_MU_FAT` (Pa), `ST4_MU_DEEP_SCALE` (the deep fat's μ over the
///   superficial's, 1), `ST4_MU_MUSCLE` (`UA_A=…,…`, Pa);
/// - `ST4_EXTENT` (×, the block's extents, 1).
#[derive(Clone, Debug)]
struct Case {
    section: Section,
    two_layers: bool,
    share: f64,
    posterior_two: bool,
    prestretch: (f64, f64),
    edges: SkinEdges,
    side: bool,
    fine: f64,
    along: f64,
    fat_shear: f64,
    deep_scale: f64,
    muscle: HashMap<String, f64>,
    extent: f64,
}

impl Case {
    fn from_env() -> Self {
        let mut muscle: HashMap<String, f64> = FITTED_MUSCLE_SHEAR
            .iter()
            .map(|(s, m)| (s.to_string(), *m))
            .collect();
        if let Ok(text) = std::env::var("ST4_MU_MUSCLE") {
            for part in text.split(',') {
                if let Some((site, value)) = part.split_once('=') {
                    if let Ok(value) = value.trim().parse() {
                        muscle.insert(site.trim().to_string(), value);
                    }
                }
            }
        }
        Self {
            section: if env_str("ST4_SECTION", "full") == "plane" {
                Section::PlaneStrain
            } else {
                Section::Full
            },
            two_layers: env_str("ST4_LAYERS", "two") != "one",
            share: env_f64("ST4_SHARE").unwrap_or(SUPERFICIAL_SHARE),
            posterior_two: std::env::var("ST4_POSTERIOR_TWO").is_ok(),
            prestretch: prestretch_bracket(&env_str("ST4_PRESTRETCH", "mid"))
                .expect("ST4_PRESTRETCH: low, mid, high or unstretched"),
            edges: if env_str("ST4_EDGES", "held") == "dead" {
                SkinEdges::DeadLoad
            } else {
                SkinEdges::Held
            },
            side: env_str("ST4_SIDE", "none") == "measured",
            fine: env_f64("ST4_FINE").unwrap_or(0.5e-3),
            along: env_f64("ST4_ALONG").unwrap_or(2.0e-3),
            fat_shear: env_f64("ST4_MU_FAT").unwrap_or(ARM_FAT_SHEAR_MODULUS),
            deep_scale: env_f64("ST4_MU_DEEP_SCALE").unwrap_or(1.0),
            muscle,
            extent: env_f64("ST4_EXTENT").unwrap_or(1.0),
        }
    }

    fn describe(&self) -> String {
        format!(
            "{:?}, {} fat layer(s) (share {}; posterior forearm two: {}), pre-stretch {:?}, skin edges {:?}, side load {}, fine {:.2} mm, along {:.1} mm, \
             μ fat {:.0} Pa (deep ×{}), extent ×{}",
            self.section,
            if self.two_layers { 2 } else { 1 },
            self.share,
            self.posterior_two,
            self.prestretch,
            self.edges,
            self.side,
            self.fine * 1e3,
            self.along * 1e3,
            self.fat_shear,
            self.deep_scale,
            self.extent
        )
    }

    fn spec(&self, trial: &Trial) -> BlockSpec {
        let sliding = InterfaceLaw::Sliding(Tangential::loose_tissue());
        // The posterior forearm's fat is one layer (judged, R48b: no line in
        // 0.75 of its images), sliding on the fascia by S T1 as ST3's.
        let two_layers = self.two_layers && (trial.site != "LA_P" || self.posterior_two);
        BlockSpec {
            muscle: trial.muscle,
            fat: trial.fat.max(0.2e-3),
            skin: trial.skin,
            superficial_share: two_layers.then_some(self.share),
            muscle_shear: self.muscle[&trial.site],
            fat_shear: self.fat_shear,
            deep_fat_shear: self.fat_shear * self.deep_scale,
            skin_law: ARM_SKIN,
            fibre_angle: FIBRE_ANGLE_DEGREES.to_radians(),
            prestretch: self.prestretch,
            fat_on_muscle: if two_layers {
                InterfaceLaw::Bonded
            } else {
                sliding
            },
            membranous: sliding,
            half_width: trial.half_width,
            half_length: 22.5e-3,
            fine: self.fine,
            along: self.along,
            fat_per_metre: env_f64("ST4_FAT_PER_MM").unwrap_or(2.0) * 1e3,
            muscle_top_cell: env_f64("ST4_MUSCLE_TOP").unwrap_or(1.0e-3),
            muscle_growth: 1.3,
            across_extent: (2.0 * self.extent, 4.0 * self.extent),
            along_extent: 4.0 * self.extent,
            section: self.section,
            skin_edges: self.edges,
            crossed: std::env::var("ST4_CROSSED").is_ok(),
            edge_radius: env_f64("ST4_EDGE").unwrap_or(0.0),
        }
    }

    fn loading(&self, trial: &Trial, budget: f64) -> Loading {
        Loading {
            preload: trial.preload,
            peak: trial.peak,
            steps: 8,
            side: self.side.then_some(trial.side),
            budget,
        }
    }
}

fn options() -> NewtonOptions {
    NewtonOptions {
        // The penalty contact of the rounded probe sets a floor near 2e-8 N
        // on the reachable residual; 1e-7 N is 3e-5 of a node's share of the
        // peak force.
        force_tolerance: 1e-7,
        max_iterations: env_f64("ST4_MAX_IT").map_or(60, |v| v as usize),
        linear_tolerance: 1e-10,
        max_linear_iterations: 20_000,
    }
}

fn run(case: &Case, trial: &Trial, budget: f64) -> Result<(Compliance, usize), String> {
    let mut block = Block::build(&case.spec(trial))?;
    let nodes = block.node_count();
    if std::env::var("ST4_VERBOSE").is_ok() {
        eprintln!(
            "{}: {nodes} nodes, {} per face, {} faces",
            trial.trial, block.per_face, block.faces
        );
    }
    let c = indent(&mut block, &case.loading(trial, budget), &options())?;
    Ok((c, nodes))
}

/// Mean and SD of a site's measured values, the sexes weighted equally
/// (the mean of the two sexes' means; the SD about it over all trials).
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

/// Each site's median trial: the median of every quantity over its trials.
fn median_trial(list: &[Trial], site: &str) -> Trial {
    let here: Vec<&Trial> = list.iter().filter(|t| t.site == site).collect();
    let median = |f: &dyn Fn(&Trial) -> f64| -> f64 {
        let mut v: Vec<f64> = here.iter().map(|t| f(t)).collect();
        v.sort_by(f64::total_cmp);
        v[v.len() / 2]
    };
    Trial {
        trial: format!("{site} median"),
        subject: String::new(),
        site: site.to_string(),
        sex: String::new(),
        half_width: median(&|t| t.half_width),
        skin: median(&|t| t.skin),
        fat: median(&|t| t.fat),
        muscle: median(&|t| t.muscle),
        peak: median(&|t| t.peak),
        preload: median(&|t| t.preload),
        side: median(&|t| t.side),
        c_fat: 0.0,
        c_muscle: 0.0,
    }
}

const SITES: [&str; 4] = ["UA_A", "UA_P", "LA_A", "LA_P"];

/// One site's run: its name, its compliances and node count (or why not),
/// and its wall time in seconds.
type SiteRun = (String, Result<(Compliance, usize), String>, f64);

/// Runs each site's median trial (in parallel) and prints it against the
/// site's measured spread; the sites outside it.
fn site_medians(case: &Case) -> Vec<String> {
    let list = trials();
    println!("{}", case.describe());
    let results: Vec<SiteRun> = std::thread::scope(|scope| {
        let only = env_str("ST4_SITES", "UA_A,UA_P,LA_A,LA_P");
        let handles: Vec<_> = SITES
            .iter()
            .filter(|site| only.split(',').any(|s| s == **site))
            .map(|site| {
                let list = &list;
                scope.spawn(move || {
                    let started = std::time::Instant::now();
                    let trial = median_trial(list, site);
                    let r = run(case, &trial, f64::INFINITY);
                    // Each site as it finishes (the summary follows when all have).
                    if let Ok((c, nodes)) = &r {
                        eprintln!(
                            "  {site} done: fat {:.1}, fat + muscle {:.1} mm/MPa, {nodes} nodes, {:.0} s",
                            c.fat,
                            c.bulk,
                            started.elapsed().as_secs_f64()
                        );
                    }
                    (site.to_string(), r, started.elapsed().as_secs_f64())
                })
            })
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).collect()
    });
    let mut outside = Vec::new();
    for (site, result, seconds) in results {
        let (fat_mean, fat_sd) = site_spread(&list, &site, |t| t.c_fat);
        let (bulk_mean, bulk_sd) = site_spread(&list, &site, |t| t.c_fat + t.c_muscle);
        match result {
            Ok((c, nodes)) => {
                println!(
                    "{site}: fat {:.1} (superficial {:.1}, deep {:.1}) against {fat_mean:.1} ± {fat_sd:.1}; \
                     fat + muscle {:.1} against {bulk_mean:.1} ± {bulk_sd:.1} mm/MPa; muscle {:.1}; \
                     side/normal {:.3}; {} points, pushes {:.2}/{:.2} mm, {nodes} nodes, {seconds:.0} s",
                    c.fat,
                    c.superficial,
                    c.deep,
                    c.bulk,
                    c.muscle,
                    c.side_ratio,
                    c.points,
                    c.preload_push * 1e3,
                    c.peak_push * 1e3
                );
                if (c.fat - fat_mean).abs() > fat_sd {
                    outside.push(format!(
                        "{site} fat {:.1} against {fat_mean:.1} ± {fat_sd:.1}",
                        c.fat
                    ));
                }
                if (c.bulk - bulk_mean).abs() > bulk_sd {
                    outside.push(format!(
                        "{site} fat + muscle {:.1} against {bulk_mean:.1} ± {bulk_sd:.1}",
                        c.bulk
                    ));
                }
            }
            Err(e) => {
                println!("{site}: no result ({e}), {seconds:.0} s");
                outside.push(format!("{site}: no result"));
            }
        }
    }
    outside
}

#[test]
#[ignore = "T-F3 in three dimensions: 13 to 124 minutes a site at 45 W (soft-tissue round ST4)"]
fn the_probe_block_matches_each_sites_measured_compliance() {
    let outside = site_medians(&Case::from_env());
    assert!(
        outside.is_empty(),
        "outside the measured spread: {outside:?}"
    );
}

/// T-F3 in the block's plane-strain section, every default as the 3-D
/// test's (its compliances lie within −10 to +8 % of the full block's at
/// the default moduli, `tools/research/st4/out/site_medians_default.txt`),
/// in seconds: the workspace's standing check of the probe. It replaces
/// ST3's strip test (`soft_tissue_indentation.rs`, one fat layer, no
/// preload, before the pre-stretch was turned).
#[test]
fn the_probe_section_matches_each_sites_measured_compliance() {
    let case = Case {
        section: Section::PlaneStrain,
        ..Case::from_env()
    };
    let outside = site_medians(&case);
    assert!(
        outside.is_empty(),
        "outside the measured spread: {outside:?}"
    );
}

#[test]
#[ignore = "a measurement: the site medians under the case the environment names"]
fn measure_the_site_medians() {
    let outside = site_medians(&Case::from_env());
    println!("outside: {outside:?}");
}

#[test]
#[ignore = "a measurement: every arm trial (379) under the case the environment names"]
fn measure_every_trial() {
    let case = Case::from_env();
    let mut list = trials();
    // `ST4_TRIAL`: the trials whose names contain any of these
    // (comma-separated).
    if let Ok(names) = std::env::var("ST4_TRIAL") {
        list.retain(|t| names.split(',').any(|name| t.trial.contains(name.trim())));
    }
    if let Some(n) = env_f64("ST4_ONLY") {
        list.truncate(n as usize);
    }
    let out = env_str("ST4_OUT", "target/st4/trials.csv");
    let budget = env_f64("ST4_BUDGET").unwrap_or(600.0);
    if let Some(parent) = std::path::Path::new(&out).parent() {
        std::fs::create_dir_all(parent).unwrap();
    }
    let file = Mutex::new(std::fs::File::create(&out).unwrap());
    {
        use std::io::Write as _;
        writeln!(
            file.lock().unwrap(),
            "trial,subject,site,sex,mu_fat_Pa,mu_muscle_Pa,c_fat_model,c_superficial_model,c_deep_model,c_muscle_model,c_bulk_model,points,c_fat,c_muscle,seconds,error"
        )
        .unwrap();
    }
    let next = AtomicUsize::new(0);
    let threads = env_f64("ST4_THREADS").map_or(8, |v| v as usize);
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| loop {
                let index = next.fetch_add(1, Ordering::Relaxed);
                let Some(t) = list.get(index) else {
                    break;
                };
                let started = std::time::Instant::now();
                let result = run(&case, t, budget);
                let seconds = started.elapsed().as_secs_f64();
                let m = case.muscle[&t.site];
                let row = match result {
                    Ok((c, _)) => format!(
                        "{},{},{},{},{},{m},{:.6},{:.6},{:.6},{:.6},{:.6},{},{},{},{seconds:.1},",
                        t.trial,
                        t.subject,
                        t.site,
                        t.sex,
                        case.fat_shear,
                        c.fat,
                        c.superficial,
                        c.deep,
                        c.muscle,
                        c.bulk,
                        c.points,
                        t.c_fat,
                        t.c_muscle
                    ),
                    Err(e) => format!(
                        "{},{},{},{},{},{m},,,,,,,{},{},{seconds:.1},{}",
                        t.trial,
                        t.subject,
                        t.site,
                        t.sex,
                        case.fat_shear,
                        t.c_fat,
                        t.c_muscle,
                        e.replace(',', ";")
                    ),
                };
                use std::io::Write as _;
                let mut file = file.lock().unwrap();
                writeln!(file, "{row}").unwrap();
                file.flush().unwrap();
            });
        }
    });
    println!("wrote {out}: {} trials ({})", list.len(), case.describe());
}
