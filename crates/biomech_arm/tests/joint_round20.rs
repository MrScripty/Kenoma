//! Joint round 20: the carpal joint spaces and the distal radio-ulnar space
//! of the built model against the three CT wrists' spaces corrected for the
//! CT surfaces' bias (`andreassen2026data`; joint round 19's bias, derived
//! from the cartilage measured on both facing bones: `miyamura2020`,
//! `moore2011carpal`, `podolsky2019`, `koff2003`).
//!
//! The windows are like for like with the model's bone surfaces: the CT
//! wrists' surfaces lie outside the bone by the bias, so the raw range of
//! their least spaces is moved by it, and its half-width widened in
//! quadrature by the bias's standard uncertainty and by nothing else
//! (`tools/research/jr20/windows.py`; reports/joint-round20.md section 1).
//! The spaces are measured as carpus round 1 measured them
//! (`tools/research/carpus1/carpus_reseat.py`, `gap`): the signed
//! closest-surface gap between two bones, negative by the deepest vertex of
//! one inside the other (winding number above one half), with only the
//! vertices within 6 mm of the other bone's box compared. The bones are the
//! atlas surfaces where the model draws them: each carpal at its seated
//! placement in the arm definition (read through `common::variant`, so
//! `KENOMA_VARIANT=carpus-ct-bias` measures the staged seat), the radius
//! as the atlas has it and the ulna as the model has it
//! (`models/arm/bones/ulna.obj`), all in atlas millimetres.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod common;

use std::collections::BTreeMap;
use std::error::Error;
use std::path::{Path, PathBuf};

use biomech::geometry::bvh::Bvh;
use biomech::geometry::mesh::TriangleMesh;
use biomech::geometry::obj::parse_obj;
use biomech::geometry::winding::winding_number;
use common::TestResult;
use nalgebra::{Matrix3, Vector3};

/// The atlas files of the bones (`carpus_reseat.py`, `ATLAS`).
const BONES: [(&str, &str); 10] = [
    ("Scaphoid", "FJ3383"),
    ("Lunate", "FJ3374"),
    ("Triquetrum", "FJ3390"),
    ("Pisiform", "FJ3382"),
    ("Trapezium", "FJ3388"),
    ("Trapezoid", "FJ3389"),
    ("Capitate", "FJ3361"),
    ("Hamate", "FJ3367"),
    ("Radius", "FJ3349"),
    ("Ulna", "FJ3391"),
];
/// Only the vertices this close to the other bone's box are compared
/// (`carpus_reseat.gap`'s margin).
const MARGIN_MM: f64 = 6.0;
/// The distal radio-ulnar space: both bones clipped to their last 45 mm
/// along the radius frame's distal axis (`joint_reseat.clip`).
const DRUJ_KEEP_MM: f64 = 45.0;
/// The scripts' tolerance on a window's ends.
const EDGE_MM: f64 = 0.005;
/// World = W atlas (`crates/arm_builder/src/atlas.rs`).
const W: [[f64; 3]; 3] = [[0.0, -1.0, 0.0], [0.0, 0.0, 1.0], [-1.0, 0.0, 0.0]];

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn json(path: &str) -> Result<serde_json::Value, Box<dyn Error>> {
    let path = root().join(path);
    let text =
        std::fs::read_to_string(&path).map_err(|error| format!("{}: {error}", path.display()))?;
    Ok(serde_json::from_str(&text)?)
}

fn number(value: &serde_json::Value) -> Result<f64, Box<dyn Error>> {
    value
        .as_f64()
        .ok_or_else(|| format!("{value} is not a number").into())
}

/// One bone's surface where the model draws it, with its tree and its box.
struct Surface {
    mesh: TriangleMesh,
    bvh: Bvh,
    lo: Vector3<f64>,
    hi: Vector3<f64>,
}

impl Surface {
    fn new(mesh: TriangleMesh) -> Result<Self, Box<dyn Error>> {
        let bvh = Bvh::build(&mesh)?;
        // The box of every vertex, as the script's `Mesh` has it (a clipped
        // bone keeps all its vertices and only its distal triangles).
        let mut lo = Vector3::repeat(f64::INFINITY);
        let mut hi = Vector3::repeat(f64::NEG_INFINITY);
        for v in mesh.vertices() {
            lo = lo.inf(v);
            hi = hi.sup(v);
        }
        Ok(Self { mesh, bvh, lo, hi })
    }

    fn near(&self, p: &Vector3<f64>, margin: f64) -> bool {
        (0..3).all(|i| self.lo[i] - margin <= p[i] && p[i] <= self.hi[i] + margin)
    }

    /// The bone kept to its last `keep` mm along `distal`.
    fn clipped(&self, distal: &Vector3<f64>, keep: f64) -> Result<Self, Box<dyn Error>> {
        let vertices = self.mesh.vertices();
        let tip = vertices
            .iter()
            .map(|v| v.dot(distal))
            .fold(f64::NEG_INFINITY, f64::max);
        let triangles = self
            .mesh
            .triangles()
            .iter()
            .filter(|t| {
                t.iter()
                    .all(|&i| vertices[i as usize].dot(distal) > tip - keep)
            })
            .copied()
            .collect();
        Self::new(TriangleMesh::new(vertices.to_vec(), triangles)?)
    }
}

/// The signed gap between two bones (`carpus_reseat.gap`).
fn gap(a: &Surface, b: &Surface) -> f64 {
    let mut deepest: Option<f64> = None;
    for (points, other) in [(a, b), (b, a)] {
        for p in points.mesh.vertices() {
            if other.near(p, 0.0) && winding_number(&other.mesh, p) > 0.5 {
                let d = other.bvh.closest_point(p).distance;
                deepest = Some(deepest.map_or(d, |e| e.max(d)));
            }
        }
    }
    if let Some(d) = deepest {
        return -d;
    }
    let mut best = f64::INFINITY;
    for (points, other) in [(a, b), (b, a)] {
        for p in points.mesh.vertices() {
            if other.near(p, MARGIN_MM) {
                best = best.min(other.bvh.closest_point(p).distance);
            }
        }
    }
    best
}

fn atlas_mesh(file: &str) -> Result<TriangleMesh, Box<dyn Error>> {
    let path = root()
        .join("models/atlas/bodyparts3d/original/release4.0_isa_obj99")
        .join(format!("{file}.obj"));
    let text =
        std::fs::read_to_string(&path).map_err(|error| format!("{}: {error}", path.display()))?;
    Ok(parse_obj(&text)?)
}

/// Every bone where the model draws it, in atlas millimetres.
fn surfaces() -> Result<BTreeMap<&'static str, Surface>, Box<dyn Error>> {
    let definition = common::variant::arm_definition()?;
    let carpus = definition.carpus.as_ref().ok_or("no carpus")?;
    let mut out = BTreeMap::new();
    for (bone, file) in BONES {
        let mesh = match bone {
            "Radius" => atlas_mesh(file)?,
            "Ulna" => {
                let path = root().join("models/arm/bones/ulna.obj");
                parse_obj(&std::fs::read_to_string(&path)?)?
            }
            _ => seated(carpus, bone, file)?,
        };
        out.insert(bone, Surface::new(mesh)?);
    }
    Ok(out)
}

/// The atlas surface `file` at its seated placement in the arm definition,
/// in atlas millimetres.
fn seated(
    carpus: &biomech_arm::carpus::CarpusDefinition,
    bone: &str,
    file: &str,
) -> Result<TriangleMesh, Box<dyn Error>> {
    let w = Matrix3::from_fn(|i, j| W[i][j]);
    // A point x of the atlas surface sits at R x + t in the world (metres);
    // in atlas millimetres that is (Wᵀ R W) x + 1000 Wᵀ t.
    let (r, t) = carpus
        .placement(file)
        .ok_or_else(|| format!("{bone} ({file}) is not seated"))?;
    let r = w.transpose() * r * w;
    let t = w.transpose() * t * 1e3;
    let mesh = atlas_mesh(file)?;
    let moved = mesh.vertices().iter().map(|v| r * v + t).collect();
    Ok(TriangleMesh::new(moved, mesh.triangles().to_vec())?)
}

/// One space's window: the three CT wrists' range, and that range moved by
/// the bias with its half-width widened in quadrature by the bias's
/// uncertainty (`windows.py`).
struct Window {
    raw: [f64; 2],
    corrected: [f64; 2],
}

fn windows() -> Result<BTreeMap<String, Window>, Box<dyn Error>> {
    let relations = json("tools/research/jr15/ct_relations.json")?;
    let bias = json("tools/research/jr19/out_ct_bias.json")?;
    let participants = &relations["participants"];
    let pairs = participants["1"]["spaces"]
        .as_object()
        .ok_or("ct_relations.json has no spaces")?;
    let mut out = BTreeMap::new();
    for pair in pairs.keys() {
        let values = ["1", "2", "3"]
            .iter()
            .map(|p| number(&participants[*p]["spaces"][pair]))
            .collect::<Result<Vec<_>, _>>()?;
        let lo = values.iter().copied().fold(f64::INFINITY, f64::min);
        let hi = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let shift = number(&bias["pairs"][pair]["shift_mm"])?;
        let u = number(&bias["pairs"][pair]["sd_mm"])?;
        let middle = 0.5 * (lo + hi) + shift;
        let half = (0.25 * (hi - lo).powi(2) + u * u).sqrt();
        out.insert(
            pair.clone(),
            Window {
                raw: [lo, hi],
                corrected: [middle - half, middle + half],
            },
        );
    }
    Ok(out)
}

fn inside(value: f64, [lo, hi]: [f64; 2]) -> bool {
    lo - EDGE_MM <= value && value <= hi + EDGE_MM
}

#[test]
fn the_bias_corrected_windows_are_the_ones_written_for_the_round() -> TestResult {
    // The windows recomputed here from the CT spaces and the bias are the
    // ones `windows.py` wrote, to its four decimals.
    let written = json("tools/research/jr20/out_windows.json")?;
    let windows = windows()?;
    assert_eq!(windows.len(), 18, "17 carpal spaces and the DRUJ");
    for (pair, window) in &windows {
        for (k, end) in window.corrected.iter().enumerate() {
            let committed = number(&written["pairs"][pair]["corrected_window_mm"][k])?;
            assert!(
                (end - committed).abs() < 1e-4,
                "{pair}: {end} against {committed}"
            );
        }
    }
    Ok(())
}

#[test]
fn the_carpal_spaces_lie_in_their_bias_corrected_ct_windows() -> TestResult {
    let surfaces = surfaces()?;
    let windows = windows()?;
    println!(
        "variant: {}",
        std::env::var("KENOMA_VARIANT").unwrap_or_else(|_| "committed".into())
    );
    println!("pair | model (mm) | raw CT window | bias-corrected window | inside");
    let mut outside = Vec::new();
    let mut raw_inside = 0;
    for (pair, window) in windows.iter().filter(|(pair, _)| *pair != "Radius-Ulna") {
        let (a, b) = pair.split_once('-').ok_or("a pair is named A-B")?;
        let space = gap(
            surfaces.get(a).ok_or("no bone")?,
            surfaces.get(b).ok_or("no bone")?,
        );
        let ok = inside(space, window.corrected);
        raw_inside += usize::from(inside(space, window.raw));
        println!(
            "{pair} | {space:.2} | {:.2}-{:.2} | {:.2}-{:.2} | {}",
            window.raw[0],
            window.raw[1],
            window.corrected[0],
            window.corrected[1],
            if ok { "yes" } else { "NO" }
        );
        if !ok {
            outside.push(format!("{pair} {space:.2} mm"));
        }
    }
    println!(
        "{} of 17 inside the bias-corrected windows ({raw_inside} of 17 inside the raw ones)",
        17 - outside.len()
    );
    assert!(
        outside.is_empty(),
        "outside their bias-corrected CT windows: {}",
        outside.join(", ")
    );
    Ok(())
}

#[test]
fn the_distal_radioulnar_space_lies_in_its_bias_corrected_ct_window() -> TestResult {
    let surfaces = surfaces()?;
    let windows = windows()?;
    let seating = json("models/atlas/bodyparts3d/carpus_seating.json")?;
    let axis = &seating["rcs_axes_in_atlas"]["distal"];
    let distal = Vector3::new(number(&axis[0])?, number(&axis[1])?, number(&axis[2])?);
    let radius = surfaces
        .get("Radius")
        .ok_or("no radius")?
        .clipped(&distal, DRUJ_KEEP_MM)?;
    let ulna = surfaces
        .get("Ulna")
        .ok_or("no ulna")?
        .clipped(&distal, DRUJ_KEEP_MM)?;
    let space = gap(&radius, &ulna);
    let window = windows.get("Radius-Ulna").ok_or("no DRUJ window")?;
    println!(
        "distal radio-ulnar space {space:.2} mm; raw CT {:.2}-{:.2}, bias-corrected {:.2}-{:.2}",
        window.raw[0], window.raw[1], window.corrected[0], window.corrected[1]
    );
    assert!(
        inside(space, window.corrected),
        "{space:.2} mm outside {:.2}-{:.2}",
        window.corrected[0],
        window.corrected[1]
    );
    Ok(())
}

/// `loren1996`'s fitted FCU deviation moment arm (mm, ulnar positive) at
/// `x` degrees of ulnar deviation, in its three forearm rotations
/// (appendix; read in full by R30a): pronated, neutral, supinated.
fn loren_fcu(x: f64) -> [f64; 3] {
    [
        19.0 - 9.4e-4 * x.powi(3),
        23.0 - 0.24 * x - 4.0e-6 * x.powi(5),
        22.0 - 0.45 * x,
    ]
}

#[test]
fn fcu_deviation_lever_against_the_wrist_angle_beside_loren_1996() -> TestResult {
    // A report for carpus round 5 (R30a section 5, item 3), not yet a
    // measured test: FCU's deviation moment arm, the two heads weighted by
    // peak force, elbow at 90° as in loren1996, from 15° radial to 30°
    // ulnar deviation. loren1996 does not state its forearm angles; ±60° is
    // the judged stand-in carpus round 4 used.
    const HEADS: [&str; 2] = ["flexor_carpi_ulnaris", "flexor_carpi_ulnaris_ulnar"];
    let arm = common::variant::arm(biomech::model::Tendon::Rigid)?;
    let mut forces = Vec::new();
    for head in HEADS {
        let index = arm.muscle(head).ok_or("no FCU")?;
        forces.push((
            head,
            arm.model.muscles()[index].parameters.max_isometric_force,
        ));
    }
    let total: f64 = forces.iter().map(|(_, force)| force).sum();
    let lever = |pronation: f64, deviation: f64| -> Result<f64, Box<dyn Error>> {
        let q = common::pose(
            &arm,
            &[
                ("elbow_flexion", 90.0),
                ("forearm_pronation", pronation),
                ("wrist_deviation", deviation),
            ],
        )?;
        let mut sum = 0.0;
        for (head, force) in &forces {
            sum += force * common::moment_arm(&arm, head, "wrist_deviation", &q)?;
        }
        Ok(sum / total * 1e3)
    };
    println!(
        "ulnar deviation | model pronated 60°, neutral, supinated 60° | loren1996 pronated, \
         neutral, supinated (mm)"
    );
    let mut previous: Option<(f64, f64)> = None;
    let mut crossing = None;
    for step in 0..=18 {
        let deviation = -15.0 + 2.5 * f64::from(step);
        let model = [
            lever(60.0, deviation)?,
            lever(0.0, deviation)?,
            lever(-60.0, deviation)?,
        ];
        let loren = loren_fcu(deviation);
        println!(
            "{deviation:+.1}° | {:.1}, {:.1}, {:.1} | {:.1}, {:.1}, {:.1}",
            model[0], model[1], model[2], loren[0], loren[1], loren[2]
        );
        if let Some((x0, y0)) = previous {
            if crossing.is_none() && y0 > 0.0 && model[1] <= 0.0 {
                crossing = Some(x0 + (deviation - x0) * y0 / (y0 - model[1]));
            }
        }
        previous = Some((deviation, model[1]));
    }
    match crossing {
        Some(at) => println!(
            "neutral forearm: the model's lever crosses zero at {at:.1}° ulnar (loren1996: 21.4°)"
        ),
        None => println!(
            "neutral forearm: the model's lever does not cross zero by 30° ulnar (loren1996: 21.4°)"
        ),
    }
    // FCU is an ulnar deviator at the neutral wrist in every source.
    assert!(lever(0.0, 0.0)? > 0.0);
    Ok(())
}

/// The first metacarpal's base: the centroid of its vertices within this of
/// its proximal end along its long axis (`carpal_relations.py`, `BASE_MM`).
const BASE_MM: f64 = 3.0;

/// Hand H2k: the first metacarpal's base on the trapezium against the
/// neutral static CT of the Brown carpal database (`akhbari2019`,
/// `moore2007`: 60 wrists of 15 women and 15 men; the sexes weighted
/// equally), as carpus round 7 measured both (`carpal_relations.py`): the
/// trapeziometacarpal space by the same signed closest-surface gap as the
/// carpal spaces, and the base's centroid from the trapezium's volume
/// centroid in the radius coordinate system, scaled to the atlas by the
/// trapezium's size. Each within 2 SD of the equal-sex mean. Like carpus
/// round 7's pisiform fit, the space is compared with Brown's surfaces as
/// segmented (joint round 19's CT bias is measured on the Andreassen wrists'
/// 17 carpal pairs only). Until hand H2k the first metacarpal moved with the
/// capitate and its base lay 2.54 mm inside the seated trapezium (−12 SD).
#[test]
fn the_first_metacarpal_sits_on_the_trapezium_as_in_the_brown_database() -> TestResult {
    let definition = common::variant::arm_definition()?;
    let carpus = definition.carpus.as_ref().ok_or("no carpus")?;
    let trapezium = seated(carpus, "Trapezium", "FJ3388")?;
    let first = seated(carpus, "first metacarpal", "FJ3350")?;
    let relations = json("tools/research/cr7/out_carpal_relations.json")?;
    let measured = &relations["measured_equal_sex"];
    let seating = json("models/atlas/bodyparts3d/carpus_seating.json")?;
    let axis = |name: &str| -> Result<Vector3<f64>, Box<dyn Error>> {
        let a = &seating["rcs_axes_in_atlas"][name];
        Ok(Vector3::new(number(&a[0])?, number(&a[1])?, number(&a[2])?))
    };
    let frame = [axis("distal")?, axis("ulnar")?, axis("volar")?];
    // The long axis: the principal axis of the vertices, pointed away from
    // the trapezium.
    let centre = trapezium
        .volume_centroid()
        .ok_or("the trapezium has no volume")?;
    let vertices = first.vertices();
    let mean = vertices.iter().sum::<Vector3<f64>>() / vertices.len() as f64;
    let scatter = vertices
        .iter()
        .map(|v| (v - mean) * (v - mean).transpose())
        .sum::<Matrix3<f64>>();
    let eigen = scatter.symmetric_eigen();
    let largest = (0..3)
        .max_by(|&a, &b| eigen.eigenvalues[a].total_cmp(&eigen.eigenvalues[b]))
        .ok_or("no axis")?;
    let mut long: Vector3<f64> = eigen.eigenvectors.column(largest).into_owned();
    if (centre - mean).dot(&long) > 0.0 {
        long = -long;
    }
    let low = vertices
        .iter()
        .map(|v| v.dot(&long))
        .fold(f64::INFINITY, f64::min);
    let near: Vec<&Vector3<f64>> = vertices
        .iter()
        .filter(|v| v.dot(&long) <= low + BASE_MM)
        .collect();
    let base = near.iter().copied().sum::<Vector3<f64>>() / near.len() as f64;
    let space = gap(
        &Surface::new(trapezium.clone())?,
        &Surface::new(first.clone())?,
    );

    let mut outside = Vec::new();
    let mut compare = |what: &str, model: f64, mean: f64, sd: f64| {
        let z = (model - mean) / sd;
        println!("{what:44} model {model:+.2} mm | Brown {mean:+.2} (SD {sd:.2}) | {z:+.2} SD");
        if z.abs() > 2.0 {
            outside.push(format!("{what} {model:+.2} mm ({z:+.2} SD)"));
        }
    };
    let tm = &measured["trapeziometacarpal_space"];
    compare(
        "trapeziometacarpal space",
        space,
        number(&tm["mean"])?,
        number(&tm["sd"])?,
    );
    let target = &measured["mc1_base_from_trapezium"];
    for (k, name) in ["distal", "ulnar", "palmar"].iter().enumerate() {
        compare(
            &format!("MC1 base from the trapezium, {name}"),
            (base - centre).dot(&frame[k]),
            number(&target["mean"][k])?,
            number(&target["sd"][k])?,
        );
    }
    assert!(
        outside.is_empty(),
        "beyond 2 SD of the Brown database: {}",
        outside.join(", ")
    );
    Ok(())
}
