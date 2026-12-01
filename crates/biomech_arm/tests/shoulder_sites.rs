//! Own-mesh stage 7: the shoulder's attachment sites compared with measured
//! centroids (research lane R54a, `docs/plans/accurate-arm-baseline/
//! reports/r54a-shoulder-insertions-capsule.md`).
//!
//! - **The Delft deposit** (`veeger2024-4tu`, CC0): the VU study's right
//!   shoulders (embalmed, 74–90 y, palpator digitiser) and Klein Breteler's
//!   l1091r (`kleinbreteler1996`, 1 man of 56 y), each muscle's attachment
//!   centroid read by R54a in our frames with the same landmarks (GH, EL,
//!   EM; AA, TS, AI). The sexes are weighted equally (the mean of the men's
//!   mean and the women's); the female means rest on the deposit's two
//!   women, and the biceps heads' on none (three men). The band is the
//!   between-specimen standard deviation.
//! - **`moatshe2018`** (full; 10 fresh-frozen shoulders, 5 F and 5 M, so its
//!   pooled means weight the sexes equally): centre-to-centre distances of
//!   the deltoid's, latissimus's and teres major's humeral footprints.
//!
//! The model is read from `arm.json` (or the variant `KENOMA_VARIANT` names,
//! or a variant's files copied over the committed ones,
//! `tools/research/ownmesh7/runs.sh`). Its bones are the atlas's or the mean
//! bones; the landmarks' column is the one whose humerus length matches the
//! model's.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod common;

use std::error::Error;
use std::f64::consts::FRAC_1_SQRT_2;

use biomech::geometry::obj::parse_obj;
use biomech_arm::definition::ArmDefinition;
use common::TestResult;
use nalgebra::{Matrix3, Vector3};

/// A measured mean and its between-specimen standard deviation.
type Band = (f64, f64);

/// A humeral insertion of the deposit (R54a section 2.1): the share of the
/// humerus's length proximal of GH, and the anterior and lateral offsets
/// (mm), in R44a's humeral frame.
struct Shaft {
    name: &'static str,
    muscles: &'static [&'static str],
    /// Specimens, men, women.
    subjects: (usize, usize, usize),
    proximal_share: Band,
    anterior_mm: Band,
    lateral_mm: Band,
}

/// R54a section 2.1 (`tools/research/r54a/out/compare.json`), the sexes
/// weighted equally.
const SHAFT: [Shaft; 7] = [
    Shaft {
        name: "deltoid, clavicular",
        muscles: &["deltoid_clavicular"],
        subjects: (6, 4, 2),
        proximal_share: (-0.3364, 0.0617),
        anterior_mm: (11.06, 6.87),
        lateral_mm: (12.28, 4.29),
    },
    Shaft {
        name: "deltoid, acromial",
        muscles: &["deltoid_acromial"],
        subjects: (7, 5, 2),
        proximal_share: (-0.3540, 0.0218),
        anterior_mm: (7.32, 7.18),
        lateral_mm: (11.76, 5.10),
    },
    Shaft {
        name: "deltoid, spinal",
        muscles: &["deltoid_spinal"],
        subjects: (7, 5, 2),
        proximal_share: (-0.3563, 0.0290),
        anterior_mm: (-1.65, 5.83),
        lateral_mm: (12.77, 5.09),
    },
    Shaft {
        name: "pectoralis major (mean of its parts)",
        muscles: &[
            "pectoralis_major_clavicular",
            "pectoralis_major_sternocostal",
            "pectoralis_major_abdominal",
        ],
        subjects: (7, 5, 2),
        proximal_share: (-0.2673, 0.0455),
        anterior_mm: (14.60, 6.75),
        lateral_mm: (9.17, 5.54),
    },
    Shaft {
        name: "latissimus dorsi (mean of its parts)",
        muscles: &[
            "latissimus_dorsi_superior",
            "latissimus_dorsi_middle",
            "latissimus_dorsi_inferior",
        ],
        subjects: (7, 5, 2),
        proximal_share: (-0.1441, 0.0384),
        anterior_mm: (14.51, 5.23),
        lateral_mm: (1.65, 4.25),
    },
    Shaft {
        name: "teres major",
        muscles: &["teres_major"],
        subjects: (7, 5, 2),
        proximal_share: (-0.2099, 0.0379),
        anterior_mm: (8.00, 4.30),
        lateral_mm: (-4.61, 4.89),
    },
    Shaft {
        name: "coracobrachialis",
        muscles: &["coracobrachialis"],
        subjects: (7, 5, 2),
        proximal_share: (-0.4708, 0.0504),
        anterior_mm: (4.15, 3.56),
        lateral_mm: (-8.49, 4.55),
    },
];

/// An origin of the deposit (R54a section 2.2): forward and up from AA (mm)
/// and the lateral offset as a share of |AA − TS|, in the ISB scapula frame.
struct Origin {
    name: &'static str,
    muscles: &'static [&'static str],
    subjects: (usize, usize, usize),
    forward_mm: Band,
    up_mm: Band,
    lateral_share: Band,
}

const ORIGINS: [Origin; 12] = [
    Origin {
        name: "deltoid, clavicular",
        muscles: &["deltoid_clavicular"],
        subjects: (6, 4, 2),
        forward_mm: (57.61, 5.82),
        up_mm: (29.02, 6.14),
        lateral_share: (-0.2216, 0.0288),
    },
    Origin {
        name: "deltoid, acromial",
        muscles: &["deltoid_acromial"],
        subjects: (7, 5, 2),
        forward_mm: (32.08, 11.34),
        up_mm: (14.76, 6.55),
        lateral_share: (0.0022, 0.0566),
    },
    Origin {
        name: "deltoid, spinal",
        muscles: &["deltoid_spinal"],
        subjects: (7, 5, 2),
        forward_mm: (-4.62, 4.67),
        up_mm: (4.50, 4.61),
        lateral_share: (-0.3533, 0.0741),
    },
    Origin {
        name: "supraspinatus",
        muscles: &["supraspinatus"],
        subjects: (6, 4, 2),
        forward_mm: (15.14, 6.49),
        up_mm: (20.76, 4.94),
        lateral_share: (-0.6854, 0.0561),
    },
    Origin {
        name: "infraspinatus (mean of its parts)",
        muscles: &["infraspinatus_superior", "infraspinatus_inferior"],
        subjects: (6, 4, 2),
        forward_mm: (1.13, 2.83),
        up_mm: (-38.56, 6.24),
        lateral_share: (-0.8220, 0.0654),
    },
    Origin {
        name: "teres minor",
        muscles: &["teres_minor"],
        subjects: (7, 5, 2),
        forward_mm: (10.74, 3.53),
        up_mm: (-57.96, 8.37),
        lateral_share: (-0.5012, 0.0582),
    },
    Origin {
        name: "subscapularis (mean of its parts)",
        muscles: &[
            "subscapularis_superior",
            "subscapularis_middle",
            "subscapularis_inferior",
        ],
        subjects: (6, 4, 2),
        forward_mm: (8.76, 4.00),
        up_mm: (-43.40, 6.96),
        lateral_share: (-0.7885, 0.0833),
    },
    Origin {
        name: "teres major",
        muscles: &["teres_major"],
        subjects: (7, 5, 2),
        forward_mm: (-0.77, 7.57),
        up_mm: (-95.25, 9.28),
        lateral_share: (-0.8337, 0.0901),
    },
    Origin {
        name: "coracobrachialis",
        muscles: &["coracobrachialis"],
        subjects: (7, 5, 2),
        forward_mm: (68.70, 7.01),
        up_mm: (-7.80, 7.18),
        lateral_share: (-0.1693, 0.0418),
    },
    Origin {
        name: "biceps, short head",
        muscles: &["biceps_short"],
        subjects: (3, 3, 0),
        forward_mm: (73.06, 12.02),
        up_mm: (-9.50, 1.92),
        lateral_share: (-0.1188, 0.0469),
    },
    Origin {
        name: "biceps, long head",
        muscles: &["biceps_long"],
        subjects: (3, 3, 0),
        forward_mm: (41.31, 10.10),
        up_mm: (-2.57, 4.23),
        lateral_share: (-0.1231, 0.0174),
    },
    Origin {
        name: "triceps, long head",
        muscles: &["triceps_long"],
        subjects: (7, 5, 2),
        forward_mm: (23.46, 5.26),
        up_mm: (-42.78, 5.22),
        lateral_share: (-0.2852, 0.0540),
    },
];

/// The measured band: a site within two between-specimen standard
/// deviations of the deposit's mean.
const Z_BAND: f64 = 2.0;

/// Own-mesh stage 1's humeral landmarks (`atlas_map.json`), metres, in the
/// column whose bones the model is built on.
struct Humerus {
    gh: Vector3<f64>,
    el: Vector3<f64>,
    em: Vector3<f64>,
    column: &'static str,
}

impl Humerus {
    /// The column of the bones the model is built on, told by own-mesh
    /// stage 4b's measured site of pronator teres's humeral origin (EM +
    /// 9.4 mm proximal, 2.4 anterior, 7.4 lateral in R44a's frame,
    /// `frangiamore2018`, put on the bone's nearest point): the model's origin
    /// lies within a millimetre or so of that place in its own column and
    /// about 10 mm from it in the other (the mean bones' EM lies 11 mm from
    /// the atlas's).
    fn of(definition: &ArmDefinition) -> Result<Self, Box<dyn Error>> {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../models/imaging/multis-invitro/shape/stage3/atlas_map.json");
        let map: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(path)?)?;
        let marks = &map["bones"]["humerus"]["landmarks_world_mm"];
        let point = |name: &str, column: &str| -> Result<Vector3<f64>, Box<dyn Error>> {
            let c = marks[name][column]
                .as_array()
                .filter(|c| c.len() == 3)
                .ok_or_else(|| format!("no {column} {name}"))?;
            let get = |i: usize| c[i].as_f64().ok_or("not a number");
            Ok(Vector3::new(get(0)?, get(1)?, get(2)?) * 1e-3)
        };
        let model = end(definition, "pronator_teres", false)?;
        let mut off = Vec::new();
        for column in ["atlas", "mean"] {
            let found = Self {
                gh: point("GH", column)?,
                el: point("EL", column)?,
                em: point("EM", column)?,
                column,
            };
            let ([superior, anterior, lateral], _) = found.frame();
            let site = found.em + (superior * 9.4 + anterior * 2.4 + lateral * 7.4) * 1e-3;
            off.push(((site - model).norm(), found));
        }
        off.sort_by(|a, b| a.0.total_cmp(&b.0));
        assert!(
            off[0].0 < 0.003 && off[1].0 > 0.006,
            "pronator teres's origin does not tell the atlas's bones from the mean ones ({:.1} and \
             {:.1} mm from the two columns' sites)",
            off[0].0 * 1e3,
            off[1].0 * 1e3
        );
        Ok(off.swap_remove(0).1)
    }

    /// R44a's frame: superior, anterior, lateral; and the length.
    fn frame(&self) -> ([Vector3<f64>; 3], f64) {
        let middle = (self.el + self.em) / 2.0;
        let superior = (self.gh - middle).normalize();
        let across = self.el - self.em;
        let lateral = (across - superior * across.dot(&superior)).normalize();
        (
            [superior, superior.cross(&lateral), lateral],
            (self.gh - middle).norm(),
        )
    }
}

/// A muscle's first (origin) or last (insertion) path point, world, metres.
fn end(
    definition: &ArmDefinition,
    muscle: &str,
    last: bool,
) -> Result<Vector3<f64>, Box<dyn Error>> {
    let found = definition
        .muscles
        .iter()
        .find(|m| m.name == muscle)
        .ok_or_else(|| format!("no muscle {muscle}"))?;
    let point = if last {
        found.points.last()
    } else {
        found.points.first()
    }
    .ok_or("a muscle without points")?;
    Ok(Vector3::from(point.at))
}

fn mean_end(
    definition: &ArmDefinition,
    muscles: &[&str],
    last: bool,
) -> Result<Vector3<f64>, Box<dyn Error>> {
    let mut sum = Vector3::zeros();
    for muscle in muscles {
        sum += end(definition, muscle, last)?;
    }
    Ok(sum / muscles.len() as f64)
}

fn z(value: f64, band: Band) -> f64 {
    (value - band.0) / band.1
}

fn sexes((n, men, women): (usize, usize, usize)) -> String {
    format!("n {n}, {men} M {women} F")
}

#[test]
fn shoulder_shaft_insertions_against_the_delft_deposit_r54a() -> TestResult {
    let definition = common::variant::arm_definition()?;
    let humerus = Humerus::of(&definition)?;
    let ([superior, anterior, lateral], length) = humerus.frame();
    println!(
        "Humeral insertions from GH in R44a's frame ({} bones, humerus {:.1} mm): share of the \
         length proximal, anterior and lateral mm; z against the deposit (veeger2024-4tu; sexes \
         weighted equally):",
        humerus.column,
        length * 1e3
    );
    let mut outside = Vec::new();
    for site in &SHAFT {
        let at = mean_end(&definition, site.muscles, true)? - humerus.gh;
        let (p, a, l) = (
            at.dot(&superior) / length,
            at.dot(&anterior) * 1e3,
            at.dot(&lateral) * 1e3,
        );
        let zs = [
            z(p, site.proximal_share),
            z(a, site.anterior_mm),
            z(l, site.lateral_mm),
        ];
        println!(
            "  {:38} {p:+.3} {a:+6.1} {l:+6.1}  (measured {:+.3} ({:.3}), {:+.1} ({:.1}), {:+.1} \
             ({:.1}); {})  z {:+.1} {:+.1} {:+.1}",
            site.name,
            site.proximal_share.0,
            site.proximal_share.1,
            site.anterior_mm.0,
            site.anterior_mm.1,
            site.lateral_mm.0,
            site.lateral_mm.1,
            sexes(site.subjects),
            zs[0],
            zs[1],
            zs[2]
        );
        for (axis, value) in ["proximal", "anterior", "lateral"].iter().zip(zs) {
            if value.abs() > Z_BAND {
                outside.push(format!("{} {axis} z {value:+.1}", site.name));
            }
        }
    }
    assert!(
        outside.is_empty(),
        "humeral insertions outside two SD of the deposit: {}",
        outside.join("; ")
    );
    Ok(())
}

/// One of `moatshe2018`'s centre-to-centre distances (Table 3; mm, mean
/// and 95 % confidence interval of 10 shoulders).
struct Distance {
    from: &'static [&'static str],
    to: &'static [&'static str],
    name: &'static str,
    mean: f64,
    ci: (f64, f64),
    /// Like for like with the model's line ends (see the test).
    compared: bool,
}

const DELTOID: &[&str] = &["deltoid_clavicular", "deltoid_acromial", "deltoid_spinal"];
const PECTORALIS: &[&str] = &[
    "pectoralis_major_clavicular",
    "pectoralis_major_sternocostal",
    "pectoralis_major_abdominal",
];
const LATISSIMUS: &[&str] = &[
    "latissimus_dorsi_superior",
    "latissimus_dorsi_middle",
    "latissimus_dorsi_inferior",
];
const TERES_MAJOR: &[&str] = &["teres_major"];

const MOATSHE: [Distance; 6] = [
    Distance {
        from: DELTOID,
        to: LATISSIMUS,
        name: "deltoid - latissimus dorsi",
        mean: 58.5,
        ci: (51.4, 65.5),
        compared: true,
    },
    Distance {
        from: DELTOID,
        to: TERES_MAJOR,
        name: "deltoid - teres major",
        mean: 49.4,
        ci: (43.5, 55.3),
        compared: true,
    },
    Distance {
        from: LATISSIMUS,
        to: TERES_MAJOR,
        name: "latissimus dorsi - teres major",
        mean: 15.7,
        ci: (11.9, 19.5),
        compared: true,
    },
    Distance {
        from: DELTOID,
        to: PECTORALIS,
        name: "deltoid - pectoralis major",
        mean: 43.5,
        ci: (37.5, 49.5),
        compared: false,
    },
    Distance {
        from: PECTORALIS,
        to: LATISSIMUS,
        name: "pectoralis major - latissimus dorsi",
        mean: 17.8,
        ci: (12.2, 23.4),
        compared: false,
    },
    Distance {
        from: PECTORALIS,
        to: TERES_MAJOR,
        name: "pectoralis major - teres major",
        mean: 16.4,
        ci: (14.0, 18.8),
        compared: false,
    },
];

/// Student's t at 97.5 % with 9 degrees of freedom: a 95 % interval of the
/// mean of 10 is ± 2.262 standard errors.
const T_975_9: f64 = 2.262;

#[test]
fn shoulder_insertion_distances_against_moatshe_2018() -> TestResult {
    // moatshe2018 (full, Table 3): centre to centre of the footprints, 10
    // shoulders (5 F, 5 M, 52 y; Romer arm). The standard deviation is
    // derived from the 95 % interval: half its width over t(0.975, 9) times
    // the root of 10 (our arithmetic). The deltoid is the mean of the
    // model's three parts' insertions, pectoralis major and latissimus of
    // theirs. Pectoralis major's rows are printed but not held: Moatshe's
    // footprint is 46.0 mm long against 68.8 (bois2020, 21) and 81.4 mm
    // (ganokroj2022, 8 men), so its centre lies higher than a footprint of
    // the measured length puts it (R54a section 2.3; judged not like for
    // like).
    let definition = common::variant::arm_definition()?;
    let mut outside = Vec::new();
    println!("Centre-to-centre distances, mm (moatshe2018, mean, 95 % CI, derived SD):");
    for d in &MOATSHE {
        let model = (mean_end(&definition, d.from, true)? - mean_end(&definition, d.to, true)?)
            .norm()
            * 1e3;
        let sd = (d.ci.1 - d.ci.0) / 2.0 / T_975_9 * 10.0_f64.sqrt();
        let score = (model - d.mean) / sd;
        println!(
            "  {:38} model {model:5.1}  measured {:.1} ({:.1}-{:.1}; SD {sd:.1})  z {score:+.1}{}",
            d.name,
            d.mean,
            d.ci.0,
            d.ci.1,
            if d.compared { "" } else { "  (not held)" }
        );
        if d.compared && score.abs() > Z_BAND {
            outside.push(format!("{} z {score:+.1}", d.name));
        }
    }
    assert!(
        outside.is_empty(),
        "distances outside two SD of moatshe2018: {}",
        outside.join("; ")
    );
    Ok(())
}

/// The atlas scapula's ISB landmarks AI, TS, AA by R18c's rules (as the
/// builder reads them, `arm_builder::girdle::isb_scapula_landmarks`), with
/// the humeral head's centre `head`.
fn scapula_landmarks(head: &Vector3<f64>) -> Result<[Vector3<f64>; 3], Box<dyn Error>> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../models/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ3384.obj");
    let to_world = Matrix3::new(0.0, -1.0, 0.0, 0.0, 0.0, 1.0, -1.0, 0.0, 0.0) * 1e-3;
    let mesh =
        parse_obj(&std::fs::read_to_string(path)?)?.transformed(&to_world, &Vector3::zeros())?;
    let sv = mesh.vertices();
    let extreme = |score: &dyn Fn(&Vector3<f64>) -> f64| {
        sv.iter()
            .copied()
            .filter(|v| score(v).is_finite())
            .max_by(|a, b| score(a).total_cmp(&score(b)))
            .ok_or("no vertex")
    };
    let ai = extreme(&|v| -v.y)?;
    let top = sv.iter().map(|v| v.y).fold(f64::NEG_INFINITY, f64::max);
    let cut = ai.y + 0.55 * (top - ai.y);
    let ts = extreme(&|v| if v.y > cut { -v.z } else { f64::NEG_INFINITY })?;
    let aa = extreme(&|v| {
        if v.y > head.y {
            (v.z - v.x) * FRAC_1_SQRT_2
        } else {
            f64::NEG_INFINITY
        }
    })?;
    Ok([ai, ts, aa])
}

#[test]
fn shoulder_origins_against_the_delft_deposit_r54a() -> TestResult {
    let definition = common::variant::arm_definition()?;
    let head = Vector3::from(
        definition
            .bodies
            .iter()
            .find(|b| b.name == "humerus")
            .ok_or("no humerus")?
            .joint_centre,
    );
    let [ai, ts, aa] = scapula_landmarks(&head)?;
    // The scapula the model is built on: its sliding points, where the
    // girdle has them, are these AI and TS.
    if let Some(points) = definition
        .girdle
        .as_ref()
        .and_then(|g| g.scapulothoracic.as_ref())
        .map(|s| s.scapula_points)
    {
        for (found, wanted) in points.iter().zip([ai, ts]) {
            assert!(
                (Vector3::from(*found) - wanted).norm() < 5e-4,
                "the model's scapula is not the atlas scapula as drawn"
            );
        }
    }
    let lateral = (aa - ts).normalize();
    let mut forward = (ai - aa).cross(&(ts - aa)).normalize();
    if forward.x < 0.0 {
        forward = -forward;
    }
    let up = lateral.cross(&forward);
    let width = (aa - ts).norm();
    println!(
        "Origins from AA in the ISB scapula frame (|AA - TS| {:.1} mm): forward, up mm, lateral \
         share; z against the deposit (veeger2024-4tu; sexes weighted equally):",
        width * 1e3
    );
    let mut outside = Vec::new();
    for site in &ORIGINS {
        let at = mean_end(&definition, site.muscles, false)? - aa;
        let (f, u, l) = (
            at.dot(&forward) * 1e3,
            at.dot(&up) * 1e3,
            at.dot(&lateral) / width,
        );
        let zs = [
            z(f, site.forward_mm),
            z(u, site.up_mm),
            z(l, site.lateral_share),
        ];
        println!(
            "  {:36} {f:+6.1} {u:+6.1} {l:+.3}  (measured {:+.1} ({:.1}), {:+.1} ({:.1}), {:+.3} \
             ({:.3}); {})  z {:+.1} {:+.1} {:+.1}",
            site.name,
            site.forward_mm.0,
            site.forward_mm.1,
            site.up_mm.0,
            site.up_mm.1,
            site.lateral_share.0,
            site.lateral_share.1,
            sexes(site.subjects),
            zs[0],
            zs[1],
            zs[2]
        );
        for (axis, value) in ["forward", "up", "lateral"].iter().zip(zs) {
            if value.abs() > Z_BAND {
                outside.push(format!("{} {axis} z {value:+.1}", site.name));
            }
        }
    }
    assert!(
        outside.is_empty(),
        "origins outside two SD of the deposit: {}",
        outside.join("; ")
    );
    Ok(())
}

#[test]
fn inferior_glenohumeral_band_lengths_against_nourissat_2024() -> TestResult {
    // nourissat2024 (full; 12 fresh-frozen shoulders, 8 M and 4 F, 74 y, not
    // split by sex; reference/measurements/i_multi_shoulder_joints_r18c.csv):
    // the anterior band 47 (SD 6) mm and the posterior band 54 (SD 7) mm long,
    // read where each is fully taut. The committed capsule places each band's
    // humeral end so that it has that length in its first taut posture (a
    // fit, not a check). With the capsule's humeral ends placed by the head
    // frame (own-mesh stage 7, the `capsule` stage) the builder writes the
    // length into the line's provenance, and the length is a check.
    let definition = common::variant::arm_definition()?;
    let girdle = definition.girdle.as_ref().ok_or("no girdle")?;
    let mut outside = Vec::new();
    for (name, measured) in [
        ("inferior_glenohumeral_anterior", (47.0, 6.0)),
        ("inferior_glenohumeral_posterior", (54.0, 7.0)),
    ] {
        let line = girdle
            .capsule
            .iter()
            .find(|l| l.name == name)
            .ok_or_else(|| format!("no capsule line {name}"))?;
        let Some(check) = line
            .provenance
            .iter()
            .find(|p| p.of == "length in its first taut posture")
        else {
            println!(
                "{name}: the humeral end is fitted to the measured length (the committed rule); \
                 not a check"
            );
            continue;
        };
        let length: f64 = check
            .note
            .split_whitespace()
            .next()
            .ok_or("an empty note")?
            .parse()?;
        let score = z(length, measured);
        println!(
            "{name}: {length:.1} mm in its first taut posture against {:.0} (SD {:.0}) mm; z \
             {score:+.1}",
            measured.0, measured.1
        );
        if score.abs() > Z_BAND {
            outside.push(format!("{name} z {score:+.1}"));
        }
    }
    assert!(
        outside.is_empty(),
        "band lengths outside two SD of nourissat2024: {}",
        outside.join("; ")
    );
    Ok(())
}
