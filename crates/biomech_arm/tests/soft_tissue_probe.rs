//! T-F3 like for like (soft-tissue rounds ST4 and ST5; R47a section 4.4,
//! R49a section 4): the MULTIS probe pressed on a block of the solver's own
//! skin, fat and muscle (`soft_tissue_block`), against the in vivo
//! indentation trials (`neumann2018`; R25b's per-trial table
//! `tools/research/r25b/out/r25b_indent_trials.csv` and ST4's preloads
//! `tools/research/st4/out/st4_probe_preload.csv`, both derived from the
//! CC BY archive).
//!
//! As the trials were run and read:
//! - the probe is rigid, flat and frictionless (gel), its face 45 × 8 mm
//!   (14L5) or 45 × 15 mm (9L4), its long axis along the limb;
//! - it is first pressed to the force already on it at MULTIS's first
//!   analysed frame (the preload, 0.6–0.8 N normal at the site medians),
//!   then to the trial's peak force above that, over the trial's own ramp
//!   time (`ramp_s`, 1.0–1.1 s at the site medians); the probe was on the
//!   arm for at least 1.7–1.9 s before the first analysed frame (the site
//!   medians; `tools/research/st5/probe_hold.py`), so the solver's muscle
//!   is pressed to the preload at the ramp's rate and held there that long
//!   before the readings start (`ST5_PRELOAD`);
//! - each layer's compliance is its thinning on the probe's centre line
//!   from the preloaded state, regressed through zero on the probe's
//!   pressure above the preload, up to the peak (R25b's `indent_table.py`).
//!
//! The fat is ST4's design (R47a 2.4, R48b): the superficial fat (0.5 of the
//! fat) bonded to the skin, sliding on the deep fat by S T1 at the
//! membranous layer; the deep fat bonded to the muscle's fascia; one layer
//! at the posterior forearm.
//!
//! **The muscle is the solver's own (ST5; R49a section 4)**: bricks with the
//! tissue's bulk modulus (1.0e8 Pa), the transversely isotropic matrix
//! about fibres along the limb with the along-fibre modulus μ_L 5.23 kPa
//! (`eby2015`, measured) and each muscle's cross-fibre ratio `r` from
//! `tissue-spec.toml` (brachialis 0.2696 measured, `gennisson2010`, one
//! volunteer; biceps 0.6914 derived from the same volunteer's wave speeds;
//! every other muscle 0.2696, derived; the forearm's muscles R53a's 0.61,
//! [`FOREARM_TRANSVERSE_RATIO`], the arm's default since ST8 (the TISSUE_PATH
//! item `matrix-anisotropic:forearm`; `ST6_FOREARM=off` gives them 0.2696)), R14c's Prony series
//! (`matrix=prony`, [`matrix_series`]) run at each trial's own ramp, and the
//! arm's passive fibre curve (`persad2021`) at each muscle's relaxed length
//! in the trials' posture (supine or prone, arm abducted 45°, elbow straight,
//! forearm supinated: `multis-wiki-invivo`), from the line model. The probe
//! loads the matrix's cross-fibre shear, `r μ_L` (R49a section 2).
//! `ST5_MUSCLE=standin` runs R49a's elastic stand-in for the ramp instead,
//! `r μ_L × 0.249` (derived: R14c's series' secant over a 1.0–1.1 s ramp;
//! bracket 0.135–0.44, `ST5_STANDIN`).
//!
//! Which muscle lies under each probe is judged from the site: the front of
//! the upper arm, biceps over brachialis, half the depth each (R49a
//! section 4: each subject's split is not in the data); the back, the
//! triceps; the forearm's front, its flexors; its back, its extensors. Each
//! layer takes the mean length and ratio of the muscles named in
//! [`SITE_MUSCLES`].
//!
//! - `the_probe_block_matches_each_sites_measured_compliance` (T-F3,
//!   ignored for its length): each site's median trial in three dimensions,
//!   within the site's measured mean ± SD (sexes weighted equally), for the
//!   fat and for fat and muscle together.
//! - `the_probe_section_matches_each_sites_measured_compliance` (T-F3 in
//!   plane strain, standing).
//! - `measure_the_site_medians` (ignored): the same under the case the
//!   environment names.
//! - `measure_every_trial` (ignored): every arm trial, written to a file.

#![allow(clippy::indexing_slicing, clippy::unwrap_used, clippy::expect_used)]

mod soft_tissue_block;

use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

use biomech::model::Tendon;
use biomech::muscle::curves::PassiveForceLength;
use biomech::tissue::interface::{InterfaceLaw, Tangential};
use biomech::tissue::prism::ARM_FAT_SHEAR_MODULUS;
use biomech::tissue::skin::{prestretch_bracket, ARM_SKIN};
use biomech::tissue::solid::NewtonOptions;
use biomech_arm::tissue_definition::TissueDefinition;
use biomech_arm::tissue_fascia::{
    ANTERIOR, BOUND_REACH, CROSSED, FOREARM, POSTERIOR, RESTING_PRESSURE, SEPTUM,
};
use biomech_arm::tissue_viscoelastic::{
    matrix_series, staged_forearm_ratio, FOREARM_TRANSVERSE_RATIO, TRANSVERSE_RATIO,
};
use biomech_arm::Arm;
use nalgebra::DVector;
use soft_tissue_block::{
    axis as axis_positions, indent, Block, BlockSpec, Compliance, LimbFascia, LimbRay, LimbSection,
    Loading, MatrixRate, MuscleLayer, MuscleModel, PreloadHistory, ProbeProfile, Section,
    SkinEdges, LAYERS_CROSSED,
};

/// The skin's fibres on the arm: 39.4° from the limb's axis (derived, ST3).
pub const FIBRE_ANGLE_DEGREES: f64 = 39.4;
/// The superficial fat's share of the fat: 0.5 at the four central sites
/// (derived, R48b: the membranous line in the MULTIS cines of 95 subjects,
/// 0.49 with the sexes weighted equally; men 0.44, women 0.53). Range
/// 0.3–0.7 (`ST4_SHARE`).
pub const SUPERFICIAL_SHARE: f64 = 0.5;
/// R49a's elastic stand-in for the trials' 1.0–1.1 s ramp: the secant
/// modulus at its end over the modulus at 300 Hz, by R14c's series
/// (derived, 0.245–0.250; bracket 0.135–0.44 over R14c's power-law range).
pub const RAMP_STANDIN: f64 = 0.249;
/// The share of the muscle's depth the biceps takes over brachialis at the
/// front of the upper arm (judged, R49a section 4).
pub const BICEPS_SHARE: f64 = 0.5;

/// A site's muscle layers: each a name and the muscles it averages.
pub type SiteLayers = &'static [(&'static str, &'static [&'static str])];

/// The muscles under each site's probe, by layer from the fat down
/// (judged from the site; see the module's notes).
pub const SITE_MUSCLES: [(&str, SiteLayers); 4] = [
    (
        "UA_A",
        &[
            ("biceps", &["biceps_long", "biceps_short"]),
            ("brachialis", &["brachialis"]),
        ],
    ),
    (
        "UA_P",
        &[(
            "triceps",
            &["triceps_long", "triceps_lateral", "triceps_medial"],
        )],
    ),
    (
        "LA_A",
        &[(
            "forearm flexors",
            &[
                "flexor_digitorum_superficialis",
                "flexor_digitorum_superficialis_radial",
                "flexor_carpi_radialis",
                "palmaris_longus",
                "flexor_carpi_ulnaris",
                "flexor_digitorum_profundus",
            ],
        )],
    ),
    (
        "LA_P",
        &[(
            "forearm extensors",
            &[
                "extensor_digitorum",
                "extensor_digiti_minimi",
                "extensor_carpi_ulnaris",
                "extensor_carpi_radialis_brevis",
            ],
        )],
    ),
];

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
    /// The ramp from the first analysed frame to the peak, seconds.
    ramp: f64,
    /// The time the probe was already on the arm at the first analysed
    /// frame (the recording's start to that frame), seconds: a lower bound
    /// on the hold at the preload (measured, `st5_probe_hold.csv`; the
    /// site's median where the trial is not in it).
    hold: f64,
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
    let hold_text =
        std::fs::read_to_string(format!("{root}st5/out/st5_probe_hold.csv")).expect("ST5's holds");
    let mut holds: HashMap<String, f64> = HashMap::new();
    let mut site_holds: HashMap<String, Vec<f64>> = HashMap::new();
    for line in hold_text.lines().skip(1) {
        let f: Vec<&str> = line.split(',').collect();
        let value: f64 = f[2].parse().unwrap();
        holds.insert(f[0].to_string(), value);
        site_holds.entry(f[1].to_string()).or_default().push(value);
    }
    let site_hold = |site: &str| -> f64 {
        let mut v = site_holds.get(site).cloned().unwrap_or_default();
        v.sort_by(f64::total_cmp);
        v.get(v.len() / 2).copied().unwrap_or(0.0)
    };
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
    let (half, skin, fat, muscle, peak, ramp) = (
        column("half_width_mm"),
        column("skin0_mm"),
        column("fat0_mm"),
        column("muscle0_mm"),
        column("F_peak_N"),
        column("ramp_s"),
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
                ramp: num(ramp)?,
                hold: holds
                    .get(f[trial])
                    .copied()
                    .unwrap_or_else(|| site_hold(f[site])),
                c_fat: num(cf)?,
                c_muscle: num(cm)?,
            })
        })
        .collect()
}

fn env_f64(name: &str) -> Option<f64> {
    std::env::var(name).ok().and_then(|v| v.parse().ok())
}

fn env_str(name: &str, otherwise: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| otherwise.into())
}

/// The trials' posture on the line model (`multis-wiki-invivo`, R49a
/// section 3): the arm abducted 45° (measured), the elbow straight, the
/// forearm fully supinated (anatomical position, palms up; judged as the
/// model's range's end), every other coordinate at the reference pose.
fn trial_posture(arm: &Arm) -> DVector<f64> {
    let mut q = arm.reference_pose();
    let mut set = |name: &str, value: f64| {
        let i = arm.coordinate(name).expect(name);
        let range = arm.coordinates[i].range;
        q[i] = value.clamp(range[0], range[1]);
    };
    set("shoulder_abduction", 45_f64.to_radians());
    set("elbow_flexion", 0.0);
    set("forearm_pronation", f64::NEG_INFINITY);
    q
}

/// The solver's muscle constants for the probe: the tissue's own
/// (`tissue-spec.toml`) and the line model's relaxed lengths in the trials'
/// posture.
struct MuscleConstants {
    /// μ_L, Pa (`eby2015`, measured).
    along_shear: f64,
    /// Bulk modulus, Pa (the tissue's).
    bulk: f64,
    /// The fibres' peak stress, Pa (the specific tension).
    peak_stress: f64,
    passive: PassiveForceLength,
    /// Each named muscle's cross-fibre ratio and relaxed normalised fibre
    /// length in the trials' posture.
    muscles: HashMap<String, (f64, f64)>,
    /// The limb's sections under the sites (step 4).
    sections: LimbSections,
}

impl MuscleConstants {
    fn load() -> Self {
        let tissue = TissueDefinition::atlas().expect("the tissue definition");
        let constants = &tissue.constants;
        let arm = Arm::atlas(Tendon::Stretchy).expect("the line model");
        let q = trial_posture(&arm);
        let skeleton = arm.model.skeleton();
        let kinematics = skeleton.kinematics(&q).expect("kinematics");
        let mut muscles = HashMap::new();
        let mut passive = None;
        for muscle in arm.model.muscles() {
            let length = muscle
                .path
                .state_in(skeleton, &q, &kinematics)
                .expect("path")
                .length;
            let parameters = &muscle.parameters;
            passive.get_or_insert(parameters.passive_force_length);
            // Relaxed, the tendon stretched to carry the fibres' pull; the
            // tendon at slack length where no such balance exists (as
            // `biomech_arm::passive_range`).
            let state = parameters
                .equilibrium(length, 0.0, 0.0)
                .or_else(|_| parameters.rigid_tendon(length, 0.0, 0.0));
            let Ok(state) = state else { continue };
            let ratio = tissue
                .muscles
                .iter()
                .find(|m| m.name == muscle.name)
                .and_then(|m| m.transverse_ratio(constants))
                .or(constants.matrix_transverse_ratio.as_ref().map(|c| c.value))
                .unwrap_or(TRANSVERSE_RATIO);
            muscles.insert(muscle.name.clone(), (ratio, state.norm_fiber_length));
        }
        Self {
            along_shear: constants.muscle_shear_modulus.value,
            bulk: constants.muscle_bulk_modulus.value,
            peak_stress: constants.specific_tension.value,
            passive: passive.expect("a muscle"),
            muscles,
            sections: LimbSections::load(),
        }
    }

    /// A site's layers: each the mean ratio and length of its muscles; the
    /// ratio replaced by `ratio` when given, and each forearm muscle's by
    /// R53a's staged ratio when `forearm_staged` (round ST6).
    fn layers(
        &self,
        site: &str,
        ratio: Option<f64>,
        forearm_staged: bool,
        biceps_share: f64,
    ) -> Vec<MuscleLayer> {
        let (_, layers) = SITE_MUSCLES.iter().find(|(s, _)| *s == site).expect(site);
        layers
            .iter()
            .map(|(name, members)| {
                let values: Vec<(f64, f64)> = members
                    .iter()
                    .map(|m| {
                        let (own, length) = self.muscles[*m];
                        let staged = staged_forearm_ratio(m).filter(|_| forearm_staged);
                        (staged.unwrap_or(own), length)
                    })
                    .collect();
                let n = values.len() as f64;
                MuscleLayer {
                    name: (*name).into(),
                    share: if layers.len() == 1 {
                        1.0
                    } else if *name == "biceps" {
                        biceps_share
                    } else {
                        1.0 - biceps_share
                    },
                    shear: self.along_shear,
                    transverse_ratio: ratio
                        .unwrap_or_else(|| values.iter().map(|v| v.0).sum::<f64>() / n),
                    norm_length: values.iter().map(|v| v.1).sum::<f64>() / n,
                }
            })
            .collect()
    }
}

/// How the muscle is modelled (`ST5_MUSCLE`).
#[derive(Clone, Copy, Debug, PartialEq)]
enum MuscleCase {
    /// The solver's muscle at the trial's own rate (R14c's series).
    Prony,
    /// The solver's muscle, elastic at `r μ_L × factor`.
    StandIn(f64),
    /// ST4's isotropic wedges at the shear moduli `ST4_MU_MUSCLE` gives.
    Wedges,
}

/// A modelling case, from the environment:
/// - `ST5_MUSCLE`: `prony` (default), `standin` (factor `ST5_STANDIN`,
///   0.249) or `wedges` (ST4's isotropic wedges; `ST4_MU_MUSCLE`,
///   `UA_A=…,…` in Pa, required);
/// - `ST5_RATIO`: one cross-fibre ratio for every layer (the bracket
///   0.27–0.69), in place of each muscle's own;
/// - `ST6_FOREARM`: `staged` gives the forearm's muscles R53a's ratio, 0.61
///   (round ST6; the default since ST8, as the arm's), `off` brachialis's
///   0.2696;
/// - `ST6_CONTACT`: `present` puts a limb section's probe contact where
///   the nodes are now and reads the layers on the probe's centre line
///   (round ST6, a sensitivity; `soft_tissue_block`'s notes);
///   `ST6_REACH` (m) the interfaces' pairing reach (1 mm); `ST6_COLUMN`
///   prints the centre line's boundaries at each reading (`rows`: and the
///   boundaries near it);
/// - `ST5_FIBRES`: `off` leaves out the passive fibre law;
/// - `ST5_BICEPS_SHARE`: the biceps's share of the front of the upper arm
///   (0.5);
/// - `ST5_PRELOAD`: `held` (default: pressed to the preload at the ramp's
///   rate and held there for the time measured before the first analysed
///   frame, 1.7–1.9 s at the site medians, a lower bound) or `relaxed`
///   (held long: the branches relaxed at the preload);
/// - `ST4_SECTION`: `full` (default) or `plane` (plane strain);
/// - `ST4_SHARE` (the superficial share, 0.5) and `ST4_POSTERIOR_TWO` (two
///   layers at the posterior forearm too; one by default, judged);
/// - `ST4_LAYERS`: `two` (default) or `one`;
/// - `ST4_PRESTRETCH`: `mid` (default), `low`, `high` or `unstretched`;
/// - `ST4_EDGE` (m): the probe's edge radius, 0 (a flat face held);
/// - `ST4_EDGES`: `held` (default) or `dead`;
/// - `ST4_SIDE`: `none` (default) or `measured`;
/// - `ST4_FINE`, `ST4_ALONG` (m): spacing at the probe's edges and inside
///   its face along the limb (0.5 mm and 2 mm);
/// - `ST4_MU_FAT` (Pa), `ST4_MU_DEEP_SCALE` (1);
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
    extent: f64,
    muscle: MuscleCase,
    ratio: Option<f64>,
    /// `ST6_FOREARM=staged`: the forearm's muscles at R53a's staged ratio.
    forearm_staged: bool,
    fibres: bool,
    biceps_share: f64,
    limb: bool,
    fascia: bool,
    relaxed_preload: bool,
    wedge_shear: HashMap<String, f64>,
    /// `ST7_PROBE`: `profile` (the default), MULTIS's probe's own face
    /// (ST7; plane strain and the limb's sections only, the 3-D block keeps
    /// the flat face), or `flat`, ST3–ST6's flat face with square edges.
    profiled: bool,
    /// `ST8_PROBE`: `free` lets MULTIS's profiled probe translate across the
    /// limb with its side force at `ST8_SIDE` of its normal force above the
    /// preload (0 by default), as the freehand probe was held (ST8); `fixed`
    /// holds it on the probe's ray (ST7).
    free_across: Option<f64>,
    /// `ST8_PRESSURE` (Pa): the deep fascia's resting pressure on a limb's
    /// section (`RESTING_PRESSURE`, 8 mmHg, by default).
    pressure: f64,
    /// `ST8_SEPTA=off`: a limb's section without its septa (the fascia kept).
    septa: bool,
    /// `ST8_TABLE=off`: a limb's section without the table under its far side.
    table: bool,
    /// `ST8_LIMB3D=on`: a limb's section in three dimensions
    /// ([`Self::effective_section`]).
    limb3d: bool,
}

impl Case {
    fn from_env() -> Self {
        let mut wedge_shear = HashMap::new();
        if let Ok(text) = std::env::var("ST4_MU_MUSCLE") {
            for part in text.split(',') {
                if let Some((site, value)) = part.split_once('=') {
                    if let Ok(value) = value.trim().parse() {
                        wedge_shear.insert(site.trim().to_string(), value);
                    }
                }
            }
        }
        let muscle = match env_str("ST5_MUSCLE", "prony").as_str() {
            "prony" => MuscleCase::Prony,
            "standin" => MuscleCase::StandIn(env_f64("ST5_STANDIN").unwrap_or(RAMP_STANDIN)),
            "wedges" => MuscleCase::Wedges,
            other => panic!("ST5_MUSCLE: prony, standin or wedges, not {other}"),
        };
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
            extent: env_f64("ST4_EXTENT").unwrap_or(1.0),
            muscle,
            ratio: env_f64("ST5_RATIO"),
            // The forearm's own ratio is the arm's default since ST8
            // (`tissue_defaults`); `ST6_FOREARM=off` gives them brachialis's.
            forearm_staged: match env_str("ST6_FOREARM", "staged").as_str() {
                "staged" => true,
                "off" => false,
                other => panic!("ST6_FOREARM: staged or off, not {other}"),
            },
            fibres: env_str("ST5_FIBRES", "on") != "off",
            biceps_share: env_f64("ST5_BICEPS_SHARE").unwrap_or(BICEPS_SHARE),
            limb: env_str("ST5_LIMB", "off") == "on",
            profiled: match env_str("ST7_PROBE", "profile").as_str() {
                "profile" => true,
                "flat" => false,
                other => panic!("ST7_PROBE: profile or flat, not {other}"),
            },
            fascia: env_str("ST5_FASCIA", "on") != "off",
            free_across: match env_str("ST8_PROBE", "fixed").as_str() {
                "free" => Some(env_f64("ST8_SIDE").unwrap_or(0.0)),
                "fixed" => None,
                other => panic!("ST8_PROBE: free or fixed, not {other}"),
            },
            pressure: env_f64("ST8_PRESSURE").unwrap_or(RESTING_PRESSURE),
            septa: env_str("ST8_SEPTA", "on") != "off",
            table: env_str("ST8_TABLE", "on") != "off",
            limb3d: env_str("ST8_LIMB3D", "off") == "on",
            relaxed_preload: env_str("ST5_PRELOAD", "held") == "relaxed",
            wedge_shear,
        }
    }

    fn describe(&self) -> String {
        format!(
            "{:?}, muscle {:?} (ratio {}{}, fibres {}, biceps share {}, preload {}), {} fat layer(s) (share {}; posterior forearm two: {}), \
             pre-stretch {:?}, skin edges {:?}, side load {}, fine {:.2} mm, along {:.1} mm, μ fat {:.0} Pa (deep ×{}), extent ×{}, probe {}{}; \
             a limb's section: fascia's resting pressure {:.0} Pa, septa {}, table {}",
            self.effective_section(),
            self.muscle,
            self.ratio.map_or("each muscle's own".to_string(), |r| r.to_string()),
            if self.forearm_staged && self.ratio.is_none() {
                format!(", the forearm's staged {FOREARM_TRANSVERSE_RATIO}")
            } else {
                String::new()
            },
            if self.fibres { "on" } else { "off" },
            self.biceps_share,
            if self.relaxed_preload { "relaxed" } else { "held" },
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
            self.extent,
            if self.profiled && self.effective_section() == Section::PlaneStrain {
                "MULTIS's face (profile)"
            } else {
                "flat, square edges"
            },
            match self.free_across {
                Some(share) => format!(", free across the limb (side force {share} of the normal)"),
                None => String::new(),
            },
            self.pressure,
            if self.septa { "on" } else { "off" },
            if self.table { "on" } else { "off" },
        )
    }

    /// The section built: a limb's section in plane strain, or in three
    /// dimensions with `ST8_LIMB3D=on` (ST8: the limb's compartments free to
    /// flow along the limb, as they are; the probe then has ST3–ST6's flat
    /// face with square edges, the profile being a face across the limb);
    /// otherwise `ST4_SECTION`'s.
    fn effective_section(&self) -> Section {
        match (self.limb, self.limb3d) {
            (true, false) => Section::PlaneStrain,
            (true, true) => Section::Full,
            (false, _) => self.section,
        }
    }

    fn muscle(
        &self,
        constants: &MuscleConstants,
        trial: &Trial,
    ) -> (Vec<MuscleLayer>, MuscleModel) {
        let fibres = self
            .fibres
            .then_some((constants.passive, constants.peak_stress));
        let solver = |rate| MuscleModel::Solver {
            bulk: constants.bulk,
            rate,
            fibres,
        };
        match self.muscle {
            MuscleCase::Wedges => (
                MuscleLayer::whole(*self.wedge_shear.get(&trial.site).unwrap_or_else(|| {
                    panic!("ST5_MUSCLE=wedges needs ST4_MU_MUSCLE for {}", trial.site)
                })),
                MuscleModel::Wedges,
            ),
            MuscleCase::Prony => (
                constants.layers(
                    &trial.site,
                    self.ratio,
                    self.forearm_staged,
                    self.biceps_share,
                ),
                solver(MatrixRate::Prony {
                    series: matrix_series(),
                    ramp: trial.ramp,
                }),
            ),
            MuscleCase::StandIn(factor) => (
                constants.layers(
                    &trial.site,
                    self.ratio,
                    self.forearm_staged,
                    self.biceps_share,
                ),
                solver(MatrixRate::Elastic(factor)),
            ),
        }
    }

    fn spec(&self, constants: &MuscleConstants, trial: &Trial) -> BlockSpec {
        let sliding = InterfaceLaw::Sliding(Tangential::loose_tissue());
        // The posterior forearm's fat is one layer (judged, R48b: no line in
        // 0.75 of its images), sliding on the fascia by S T1 as ST3's.
        let two_layers = self.two_layers && (trial.site != "LA_P" || self.posterior_two);
        let (muscle_layers, muscle_model) = self.muscle(constants, trial);
        // A limb's section (step 4): the volume's shape, the probe ray's
        // depth to the core, and where the muscle's thinning is read.
        let (limb, muscle, muscle_readout) = if self.limb {
            let (mut section, depth, readout) =
                constants.sections.section(trial, self.fine, self.fascia);
            if let Some(fascia) = section.fascia.as_mut() {
                fascia.pressure = self.pressure;
            }
            if !self.septa {
                section.septa = None;
            }
            section.table = self.table;
            (Some(section), depth, readout)
        } else {
            (None, trial.muscle, None)
        };
        BlockSpec {
            muscle,
            fat: trial.fat.max(0.2e-3),
            skin: trial.skin,
            superficial_share: two_layers.then_some(self.share),
            muscle_layers,
            muscle_model,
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
            section: self.effective_section(),
            skin_edges: self.edges,
            crossed: self.muscle == MuscleCase::Wedges && std::env::var("ST4_CROSSED").is_ok(),
            edge_radius: env_f64("ST4_EDGE").unwrap_or(0.0),
            // MULTIS's 9L4 (45 × 15 mm) at the back of the upper arm, its
            // 14L5 (45 × 8 mm) elsewhere (R25b, from each trial's probe);
            // `ST7_PROFILE=shallow` takes each face fitted to its first 4 mm.
            profile: (self.profiled && self.effective_section() == Section::PlaneStrain).then(
                || {
                    let shallow = env_str("ST7_PROFILE", "deep") == "shallow";
                    match (trial.half_width > 6e-3, shallow) {
                        (true, false) => ProbeProfile::L9_4,
                        (true, true) => ProbeProfile::L9_4_SHALLOW,
                        (false, false) => ProbeProfile::L14_5,
                        (false, true) => ProbeProfile::L14_5_SHALLOW,
                    }
                },
            ),
            free_across: if self.profiled && self.effective_section() == Section::PlaneStrain {
                self.free_across
            } else {
                None
            },
            limb,
            muscle_readout,
        }
    }

    fn loading(&self, trial: &Trial, budget: f64) -> Loading {
        Loading {
            preload: trial.preload,
            peak: trial.peak,
            steps: 8,
            side: self.side.then_some(trial.side),
            budget,
            history: if self.relaxed_preload {
                PreloadHistory::Relaxed
            } else {
                // Pressed at the ramp's own rate (derived), held for the
                // time measured before the first analysed frame (a lower
                // bound).
                PreloadHistory::Held {
                    approach: trial.ramp * trial.preload / trial.peak,
                    hold: trial.hold,
                }
            },
        }
    }
}

fn options() -> NewtonOptions {
    NewtonOptions {
        // The penalty contact of the rounded probe sets a floor near 2e-8 N
        // on the reachable residual; 1e-7 N is 3e-5 of a node's share of the
        // peak force.
        force_tolerance: 1e-7,
        // 300: the posterior forearm's soft muscle takes over 60 near its peak.
        max_iterations: env_f64("ST4_MAX_IT").map_or(300, |v| v as usize),
        linear_tolerance: 1e-10,
        max_linear_iterations: 20_000,
    }
}

fn run(
    case: &Case,
    constants: &MuscleConstants,
    trial: &Trial,
    budget: f64,
) -> Result<(Compliance, usize), String> {
    let mut block = Block::build(&case.spec(constants, trial))?;
    let nodes = block.node_count();
    if std::env::var("ST4_VERBOSE").is_ok() {
        eprintln!(
            "{}: {nodes} nodes, {} per face, {} faces",
            trial.trial, block.per_face, block.faces
        );
    }
    let c = indent(&mut block, &case.loading(trial, budget), &options())?;
    // The solver's cost by counts, and any contact set taken from a cycle
    // (a limb's section; ST6).
    eprintln!(
        "{}: {} balances, {} Newton iterations; contact sets taken from a cycle {} (worst pull {:.1e} of the force, gap {:.1e} m); the probe's side walls' largest push across {:.1e} of its force; the sliding layers' pairing {:?} (held planes settled within {} solves)",
        trial.trial,
        block.balances,
        block.iterations,
        block.contact_cycles,
        block.contact_worst.0,
        block.contact_worst.1,
        block.wall_share,
        soft_tissue_block::pairing(),
        block.pairing_rounds
    );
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
        ramp: median(&|t| t.ramp),
        hold: median(&|t| t.hold),
        c_fat: 0.0,
        c_muscle: 0.0,
    }
}

const SITES: [&str; 4] = ["UA_A", "UA_P", "LA_A", "LA_P"];
/// Every site, as `ST4_SITES` names them.
const ALL_SITES: &str = "UA_A,UA_P,LA_A,LA_P";

/// Whether a site's measured muscle thickness reaches the bone the limb's
/// section is held on (judged from the volume's sections,
/// `models/arm/volume/probe-sections.json`): at the back of the upper arm
/// (the volume's 37.1 mm against the trials' median 27.3), its front (28.1
/// against 25.6) and the back of the forearm (12.7 against 13.9) the
/// trials' muscle is read to the humerus or to the forearm's bones; at the
/// front of the forearm the trials' 11.3 mm (7.8–16.7, the 10th to 90th
/// centile) is a third of the 30.6 mm the volume puts between the fascia
/// and the bones and membrane, so the trials' deep boundary there is
/// judged an echo inside the muscle (as between the superficial and deep
/// flexors), not the bone.
fn measured_to_bone(site: &str) -> bool {
    site != "LA_A"
}

/// One dense ray of a section: angle (radians) and the radii of the core,
/// the fascia and the fat's face (metres).
type DenseRay = (f64, f64, f64, f64);

/// Each radius averaged over the rays within ±2 mm of arc at the fat's
/// face (a circular moving mean): the volume's 1 mm voxels leave steps of
/// a millimetre in the radii, which the probe's flat face would meet edge
/// first (judged).
fn smoothed(rays: &[DenseRay]) -> Vec<DenseRay> {
    let n = rays.len();
    let radius = rays.iter().map(|r| r.3).sum::<f64>() / n as f64;
    let reach =
        ((SMOOTHING_ARC / radius) / (2.0 * std::f64::consts::PI / n as f64)).round() as usize;
    (0..n)
        .map(|k| {
            let window: Vec<&DenseRay> = (0..=2 * reach)
                .map(|d| &rays[(k + n + d - reach) % n])
                .collect();
            let mean = |f: &dyn Fn(&DenseRay) -> f64| {
                window.iter().map(|r| f(r)).sum::<f64>() / window.len() as f64
            };
            (rays[k].0, mean(&|r| r.1), mean(&|r| r.2), mean(&|r| r.3))
        })
        .collect()
}

/// The arc over which a section's radii are averaged either way, metres
/// (judged).
const SMOOTHING_ARC: f64 = 2.0e-3;

/// The limb's sections under the probe sites, from the volume model
/// (`models/arm/volume/probe-sections.json`,
/// `tools/research/st5/probe_sections.py`): per site, dense rays (angle,
/// radii of the core, the fascia, the fat's face; metres).
struct LimbSections {
    sites: HashMap<String, Vec<DenseRay>>,
}

impl LimbSections {
    fn load() -> Self {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../models/arm/volume/probe-sections.json"
        );
        let text = std::fs::read_to_string(path).expect("the probe sections");
        let value: serde_json::Value = serde_json::from_str(&text).expect("JSON");
        let mut sites = HashMap::new();
        for site in SITES {
            let rays: Vec<DenseRay> = value["sites"][site]["rays"]
                .as_array()
                .expect("rays")
                .iter()
                .map(|r| {
                    let get = |k: &str| r[k].as_f64().expect(k);
                    (
                        get("angle"),
                        get("core_mm") * 1e-3,
                        get("fascia_mm") * 1e-3,
                        get("fat_mm") * 1e-3,
                    )
                })
                .collect();
            sites.insert(site.to_string(), smoothed(&rays));
        }
        Self { sites }
    }

    /// The site's section for `trial`: the volume's shape with the trial's
    /// fat on the probe's ray (each ray's fat scaled by the probe ray's
    /// factor) and, where the trial's muscle is read to bone
    /// ([`measured_to_bone`]), its muscle too; on rays graded as the flat
    /// block's spacing across (arc length at the fat's face); with the deep
    /// fascia unless `fascia` is off. Returns the section, the probe ray's
    /// muscle depth and the depth the muscle's thinning is read to (none:
    /// the whole muscle).
    fn section(&self, trial: &Trial, fine: f64, fascia: bool) -> (LimbSection, f64, Option<f64>) {
        use std::f64::consts::{FRAC_PI_2, PI};
        let dense = &self.sites[&trial.site];
        let n = dense.len();
        let probe = dense[0];
        let to_bone = measured_to_bone(&trial.site);
        let (muscle0, fat0) = (probe.2 - probe.1, probe.3 - probe.2);
        let fat = trial.fat.max(0.2e-3);
        let scale_muscle = if to_bone { trial.muscle / muscle0 } else { 1.0 };
        let scale_fat = fat / fat0;
        // Radii at any angle, linear between the dense rays (closed round).
        let at = |angle: f64| -> (f64, f64, f64) {
            let u = angle.rem_euclid(2.0 * PI) / (2.0 * PI / n as f64);
            let (k, t) = (u.floor() as usize % n, u.fract());
            let (a, b) = (dense[k], dense[(k + 1) % n]);
            let mix = |p: f64, q: f64| p + t * (q - p);
            (mix(a.1, b.1), mix(a.2, b.2), mix(a.3, b.3))
        };
        // Angles: the flat block's spacing across, as arc length on the
        // probe ray's fat face, round to the far side.
        let radius = probe.1 + muscle0 * scale_muscle + fat;
        let half = axis_positions(trial.half_width, PI * radius, fine, fine);
        let mut angles: Vec<f64> = half
            .iter()
            .rev()
            .filter(|s| **s > 0.0)
            .map(|s| -s / radius)
            .chain(half.iter().map(|s| s / radius))
            .filter(|a| *a > -PI + 1e-9)
            .collect();
        angles.dedup_by(|a, b| (*a - *b).abs() < 1e-12);
        let front_site = trial.site.ends_with('A');
        let rays = angles
            .iter()
            .map(|&angle| {
                let (core, fascia, fat_face) = at(angle);
                // The fascia within 3 mm of the core is bound to it (the
                // arm's rule for the ulna's border, `BOUND_REACH`).
                let bound = fascia - core < BOUND_REACH;
                let muscle = ((fascia - core) * scale_muscle).max(1.0e-3);
                let fat = ((fat_face - fascia) * scale_fat).max(0.2e-3);
                LimbRay {
                    angle,
                    core,
                    fascia: core + muscle,
                    fat: core + muscle + fat,
                    bound,
                    front: (angle.abs() < FRAC_PI_2) == front_site,
                }
            })
            .collect();
        let upper = trial.site.starts_with("UA");
        (
            LimbSection {
                rays,
                fascia: fascia.then_some(LimbFascia {
                    front: if upper { ANTERIOR } else { FOREARM },
                    back: if upper { POSTERIOR } else { FOREARM },
                    families: [(CROSSED, 0.5), (-CROSSED, 0.5)],
                    pressure: RESTING_PRESSURE,
                }),
                // The septa with the fascia: the arm's law for them
                // (`tubbs2009` 1.0 mm; one family along the limb, 0.8, and
                // one across, 0.2; R14g table 3.2).
                septa: fascia.then_some((SEPTUM, [(0.0, 0.8), (FRAC_PI_2, 0.2)])),
                table: true,
            },
            muscle0 * scale_muscle,
            (!to_bone).then_some(trial.muscle),
        )
    }
}

/// One site's run: its name, its compliances and node count (or why not),
/// and its wall time in seconds.
type SiteRun = (String, Result<(Compliance, usize), String>, f64);

/// Runs each site's median trial (in parallel) and prints it against the
/// site's measured spread (T-F3's target, at every site); the sites
/// outside it.
fn site_medians(case: &Case, sites: &str) -> Vec<String> {
    let list = trials();
    let constants = MuscleConstants::load();
    println!("{}", case.describe());
    let results: Vec<SiteRun> = std::thread::scope(|scope| {
        let only = env_str("ST4_SITES", sites);
        let handles: Vec<_> = SITES
            .iter()
            .filter(|site| only.split(',').any(|s| s == **site))
            .map(|site| {
                let (list, constants) = (&list, &constants);
                scope.spawn(move || {
                    let started = std::time::Instant::now();
                    let trial = median_trial(list, site);
                    let r = run(case, constants, &trial, f64::INFINITY);
                    // Each site as it finishes (the summary follows when all have).
                    if let Ok((c, nodes)) = &r {
                        eprintln!(
                            "{site} done: fat {:.1}, fat + muscle {:.1} mm/MPa, {nodes} nodes, {:.0} s",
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
        let trial = median_trial(&list, &site);
        let layers: Vec<String> = case
            .muscle(&constants, &trial)
            .0
            .iter()
            .map(|l| {
                format!(
                    "{} {:.2} of depth, r {:.4}, l {:.3}, r μ_L {:.2} kPa (×{RAMP_STANDIN}: {:.2})",
                    l.name,
                    l.share,
                    l.transverse_ratio,
                    l.norm_length,
                    l.transverse_ratio * l.shear * 1e-3,
                    l.transverse_ratio * l.shear * 1e-3 * RAMP_STANDIN
                )
            })
            .collect();
        println!(
            "{site} (median trial: skin {:.2}, fat {:.2}, muscle {:.2} mm, peak {:.2} N above {:.2} N, ramp {:.2} s, held {:.2} s before); muscle: {}",
            trial.skin * 1e3,
            trial.fat * 1e3,
            trial.muscle * 1e3,
            trial.peak,
            trial.preload,
            trial.ramp,
            trial.hold,
            layers.join("; ")
        );
        match result {
            Ok((c, nodes)) => {
                println!(
                    "{site}: fat {:.1} (superficial {:.1}, deep {:.1}) against T-F3 {fat_mean:.1} ± {fat_sd:.1}; \
                     fat + muscle {:.1} against T-F3 {bulk_mean:.1} ± {bulk_sd:.1} mm/MPa; muscle {:.1}; \
                     side/normal {:.3}, probe across {:.2} mm; {} points, pushes {:.2}/{:.2} mm, ramp {:.2} s, layers crossed {:.2} mm, {nodes} nodes, {seconds:.0} s",
                    c.fat,
                    c.superficial,
                    c.deep,
                    c.bulk,
                    c.muscle,
                    c.side_ratio,
                    c.probe_offset * 1e3,
                    c.points,
                    c.preload_push * 1e3,
                    c.peak_push * 1e3,
                    c.ramp_time,
                    c.crossed * 1e3
                );
                if c.crossed > LAYERS_CROSSED {
                    // The membranous layer's two sides passed through each
                    // other: a fault of the solver, not a reading (ST6).
                    outside.push(format!(
                        "{site}: not counted, the fat's layers passed through each other by {:.2} mm",
                        c.crossed * 1e3
                    ));
                    continue;
                }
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
                } else if !case.limb && !measured_to_bone(&site) {
                    // A pass on a floor the arm does not have is not a pass
                    // (the owner's rule on fault passes; ST5 section 4.3).
                    outside.push(format!(
                        "{site} fat + muscle {:.1}: not counted, the flat block's floor at the trials' \
                         {:.1} mm is not the bone",
                        c.bulk,
                        trial.muscle * 1e3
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

/// MULTIS's probe faces as the model holds them (ST7): tangent-continuous,
/// the gap zero on the face, positive below it (the skin's side) and
/// negative inside, and the 14L5's chord at its measured depths
/// (`tools/research/st7/out/probe_face.txt`: half-chords 4.66, 6.53 and
/// 7.96 mm at 0.5, 2 and 4 mm below the apex, from MULTIS's mesh; the
/// fitted profile within 0.25 mm of each).
#[test]
fn multis_probe_faces_are_smooth_and_hold_the_measured_chord() {
    for profile in [ProbeProfile::L14_5, ProbeProfile::L9_4] {
        let mut last: Option<(f64, (f64, f64))> = None;
        for k in 0..=1500 {
            let s = k as f64 * 1e-5;
            let h = profile.height(s);
            let (on, (nx, nz)) = profile.gap(s, h);
            assert!(
                on.abs() < 1e-9,
                "{profile:?}: gap {on:e} on the face at {s}"
            );
            assert!(((nx * nx + nz * nz).sqrt() - 1.0).abs() < 1e-12);
            assert!(nz < 0.0, "the face looks down at {s}");
            let (below, _) = profile.gap(s, h - 1e-4);
            assert!(
                below > 0.0 && below <= 1e-4 + 1e-12,
                "below at {s}: {below:e}"
            );
            let (inside, _) = profile.gap(s, h + 1e-5);
            assert!(inside < 0.0, "inside at {s}: {inside:e}");
            // No corner: the normal turns by no more than the arc between
            // two samples over the face's tightest radius.
            if let Some((h0, (mx, mz))) = last {
                assert!(h >= h0 - 1e-15, "the face rises away from its apex");
                let turn = (nx * mx + nz * mz).clamp(-1.0, 1.0).acos();
                let arc = (1e-5_f64).hypot(h - h0);
                assert!(
                    turn <= arc / profile.edge.min(profile.lens) * 1.01 + 1e-9,
                    "{profile:?}: the normal turns {turn:e} over {arc:e} m at {s}"
                );
            }
            last = Some((h, (nx, nz)));
        }
        // Mirror symmetric.
        let (g1, n1) = profile.gap(3e-3, 0.0);
        let (g2, n2) = profile.gap(-3e-3, 0.0);
        assert!((g1 - g2).abs() < 1e-15 && (n1.0 + n2.0).abs() < 1e-15);
    }
    let chord = |depth: f64| {
        let (mut lo, mut hi) = (0.0, 20e-3);
        for _ in 0..60 {
            let mid = 0.5 * (lo + hi);
            if ProbeProfile::L14_5.height(mid) < depth {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        lo
    };
    for (depth, measured) in [(0.5e-3, 4.66e-3), (2e-3, 6.53e-3), (4e-3, 7.96e-3)] {
        let model = chord(depth);
        assert!(
            (model - measured).abs() < 0.25e-3,
            "14L5 half-chord at {depth}: {model} against {measured}"
        );
    }
}

#[test]
#[ignore = "T-F3 in three dimensions: with the solver's muscle, hours a site (over 9 h for the four at 45 W under load; soft-tissue rounds ST4, ST5)"]
fn the_probe_block_matches_each_sites_measured_compliance() {
    let outside = site_medians(&Case::from_env(), ALL_SITES);
    assert!(
        outside.is_empty(),
        "outside the measured spread: {outside:?}"
    );
}

/// T-F3 in the block's plane-strain section, every default as the 3-D
/// test's, in seconds: the workspace's standing check of the probe. In
/// ST4 (ST4's wedges) its compliances lay within −10 to +8 % of the full
/// block's (`tools/research/st4/out/site_medians_default.txt`); ST5's
/// own comparison with the solver's muscle is in its report.
#[test]
fn the_probe_section_matches_each_sites_measured_compliance() {
    let case = Case {
        section: Section::PlaneStrain,
        ..Case::from_env()
    };
    let outside = site_medians(&case, ALL_SITES);
    assert!(
        outside.is_empty(),
        "outside the measured spread: {outside:?}"
    );
}

/// T-F3 on the limb's sections (step 4; R49a section 4): the sites R49a
/// judged geometric, built from the volume's geometry with the bones (and,
/// in the forearm, the interosseous membrane between them) held, the deep
/// fascia with its resting tension and the septa, at the default moduli.
/// Ignored for its length (5 to 7 minutes a site at 45 W).
#[test]
#[ignore = "T-F3 on the limb's sections: 5 to 7 minutes a site at 45 W (soft-tissue round ST5)"]
fn the_limbs_sections_match_the_measured_compliance_behind_the_arm_and_on_the_forearm() {
    let case = Case {
        section: Section::PlaneStrain,
        limb: true,
        ..Case::from_env()
    };
    let outside = site_medians(&case, "UA_P,LA_A,LA_P");
    assert!(
        outside.is_empty(),
        "outside the measured spread: {outside:?}"
    );
}

#[test]
#[ignore = "a measurement: the site medians under the case the environment names"]
fn measure_the_site_medians() {
    let outside = site_medians(&Case::from_env(), ALL_SITES);
    println!("outside: {outside:?}");
}

#[test]
#[ignore = "a measurement: every arm trial (379) under the case the environment names"]
fn measure_every_trial() {
    let case = Case::from_env();
    let constants = MuscleConstants::load();
    let mut list = trials();
    // `ST4_TRIAL`: the trials whose names contain any of these
    // (comma-separated).
    if let Ok(names) = std::env::var("ST4_TRIAL") {
        list.retain(|t| names.split(',').any(|name| t.trial.contains(name.trim())));
    }
    if let Some(n) = env_f64("ST4_ONLY") {
        list.truncate(n as usize);
    }
    let out = env_str("ST4_OUT", "target/st5/trials.csv");
    let budget = env_f64("ST4_BUDGET").unwrap_or(600.0);
    if let Some(parent) = std::path::Path::new(&out).parent() {
        std::fs::create_dir_all(parent).unwrap();
    }
    let file = Mutex::new(std::fs::File::create(&out).unwrap());
    {
        use std::io::Write as _;
        writeln!(
            file.lock().unwrap(),
            "trial,subject,site,sex,mu_fat_Pa,muscle,c_fat_model,c_superficial_model,c_deep_model,c_muscle_model,c_bulk_model,points,ramp_s,c_fat,c_muscle,seconds,error"
        )
        .unwrap();
    }
    let next = AtomicUsize::new(0);
    let threads = env_f64("ST4_THREADS").map_or(8, |v| v as usize);
    let label = format!("{:?}", case.muscle).replace(',', ";");
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| loop {
                let index = next.fetch_add(1, Ordering::Relaxed);
                let Some(t) = list.get(index) else {
                    break;
                };
                let started = std::time::Instant::now();
                let result = run(&case, &constants, t, budget);
                let seconds = started.elapsed().as_secs_f64();
                let row = match result {
                    Ok((c, _)) => format!(
                        "{},{},{},{},{},{label},{:.6},{:.6},{:.6},{:.6},{:.6},{},{:.3},{},{},{seconds:.1},",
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
                        c.ramp_time,
                        t.c_fat,
                        t.c_muscle
                    ),
                    Err(e) => format!(
                        "{},{},{},{},{},{label},,,,,,,,{},{},{seconds:.1},{}",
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
