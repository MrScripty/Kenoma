//! Soft-tissue rounds ST2/ST3 in the elbow tissue model: the skin and fat
//! (`biomech_arm::tissue_soft`, staged by `TISSUE_SOFT`), measured by the
//! targets that need no curl (R27a, R25a section 4):
//!
//! - **T-A5** (`openarm_simtk`, 10 young adults): the skin's girth at mid
//!   upper arm and at the elbow, relaxed, from full extension to 90°:
//!   +1.86 ± 0.95 cm (+6.6 ± 3.0 %) and +2.80 ± 0.73 cm (+11.0 ± 3.2 %).
//! - **T-S11** (`obropta2015thesis`, 6 subjects): principal Green strain of
//!   the lateral elbow's skin at 90° from full extension, forearm
//!   supinated: minimum −0.34 to −0.49, maximum +0.36 to +0.60.
//! - **T-B1** (R14e, derived): the triceps's deep face within 10 mm of the
//!   olecranon's tip lies within 0.2 mm of the bone.
//! - The passive elbow moment with the skin and fat against without them
//!   (the stiffness M1 left unexplained, printed as missing skin and
//!   fascia; R25a's T-S8 lead: under 5 % in mid-range).
//! - **T-A6** (`akagi2011`, 11 men): the elbow flexors' outline at 0–5 cm
//!   distal of 60 % of the upper arm, at rest and at 30 % MVC at 80°.
//!
//! Measurements (ignored): each builds the tissue elbow and turns it by
//! hand, at resting activations, through the angles asked for.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod common;

use std::error::Error;
use std::time::Instant;

use biomech::tissue::layer::LayerPart;
use biomech::tissue::skin::{MembraneState, SkinSheet};
use biomech_arm::definition::ArmDefinition;
use biomech_arm::tissue_arm::{BodySettings, Contact, MuscleContact, SolveSettings};
use biomech_arm::tissue_elbow::{ElbowSettings, TissueElbow};
use biomech_arm::tissue_soft::{SleeveFacts, SoftParts};
use common::TestResult;
use nalgebra::{DVector, Matrix2, Vector3};

fn number(name: &str, otherwise: f64) -> f64 {
    std::env::var(name)
        .ok()
        .and_then(|text| text.parse().ok())
        .unwrap_or(otherwise)
}

/// The tissue elbow as the curl measurements build it
/// (`tissue_lift.rs`), with the soft-tissue parts `soft`.
fn build(soft: SoftParts) -> Result<TissueElbow, Box<dyn Error>> {
    let tissue = common::variant::tissue()?;
    let definition: ArmDefinition = common::variant::arm_definition()?;
    let mut settings = BodySettings::with_spacing(number("TISSUE_SPACING", 0.008));
    settings.fascia = common::fascia(settings.fascia)?;
    settings.filler = common::filler(settings.filler)?;
    settings.soft = soft;
    let mut elbow = TissueElbow::new(
        &definition,
        &tissue,
        &Contact {
            bones: true,
            muscles: MuscleContact::Near,
        },
        &settings,
        &SolveSettings {
            force_tolerance: common::solver::force_tolerance()?
                .unwrap_or(SolveSettings::default().force_tolerance),
            ..SolveSettings::default()
        },
        ElbowSettings {
            load: 2.0,
            hold: common::hand::hand(),
            line_muscles: common::solver::line_muscles()?,
            wrist: common::solver::wrist()?,
            ..ElbowSettings::default()
        },
    )?;
    elbow.bodies.tissue.path = common::solver::tissue_path()?;
    let mass = common::solver::tissue_mass()?;
    elbow.give_tissue_mass(&mass)?;
    elbow.give_tissue_damping(&common::solver::tissue_damping()?)?;
    elbow.balance_cap = common::solver::balance_cap()?;
    // ST9: each search's and each pressure update's line, when asked.
    if std::env::var("ST9_TRACE").is_ok() {
        elbow.bodies.tissue.trace = Some(|line| println!("TRACE {line}"));
        // The solver's own counts every two minutes, to see a long search
        // proceed (the thread ends with the process).
        let started = Instant::now();
        std::thread::spawn(move || loop {
            std::thread::sleep(std::time::Duration::from_secs(120));
            let c = biomech::tissue::counters::snapshot();
            println!(
                "PROGRESS {:.0} s: assemblies {}, line-search trials {}, exact factorisations failed {} of {}, \
                 positive steps {}",
                started.elapsed().as_secs_f64(),
                c.assemblies,
                c.line_search_trials,
                c.exact_failures,
                c.exact_attempts,
                c.positive_steps
            );
        });
    }
    Ok(elbow)
}

/// The sleeve's skin sheet and the positions of its body's nodes.
fn skin_of(elbow: &TissueElbow, facts: &SleeveFacts) -> Option<(SkinSheet, Vec<Vector3<f64>>)> {
    let tissue = &elbow.bodies.tissue;
    let (_, parts) = tissue
        .layer_parts()
        .iter()
        .find(|(body, _)| *body == facts.body)?;
    let sheet = parts.iter().find_map(|part| match part {
        LayerPart::Skin(sheet) => Some(sheet.clone()),
        LayerPart::Prisms(_) => None,
    })?;
    Some((sheet, tissue.positions(facts.body).to_vec()))
}

/// The layers' crossing a reading may show before it is a fault, metres
/// (soft-tissue round ST7's `LAYERS_CROSSED`, judged: a tenth of a
/// millimetre).
const LAYERS_CROSSED: f64 = 0.1e-3;

/// The membranous layer's state ([`membranous_health`]), metres.
#[derive(Clone, Copy, Debug, Default)]
struct Membranous {
    /// The tie's held planes' drift from the true closest point, and the
    /// points it left unpaired.
    drift: f64,
    unpaired: usize,
    /// How deep the superficial fat's bottom nodes lie under the deep fat's
    /// top (`one`) and the deep fat's top nodes over the superficial fat's
    /// bottom (`other`): the crossing each way, zero where none.
    one: f64,
    other: f64,
    /// The same beyond each node's own faceting (soft-tissue round ST9): the
    /// crossing less how far the node stands out of its neighbours on its
    /// own face in the crossing's direction ([`faceting`]), the most a face
    /// whose nodes lie on the other one can pass it by.
    one_beyond: f64,
    other_beyond: f64,
    /// The largest slip across the layer.
    slip: f64,
}

/// How far each node of the ring mesh `faces` on the nodes `offset + v`
/// of `x` stands out of the mean of its neighbours along its normal,
/// outward positive (convex), metres: a faceted face whose nodes lie on
/// another face passes that face's node by up to this (ST9).
fn faceting(x: &[Vector3<f64>], offset: usize, faces: &[[usize; 3]], count: usize) -> Vec<f64> {
    let mut normals = vec![Vector3::zeros(); count];
    let mut neighbours = vec![Vec::new(); count];
    for t in faces {
        let [a, b, c] = t.map(|v| x[offset + v]);
        let n = (b - a).cross(&(c - a));
        for (i, &v) in t.iter().enumerate() {
            normals[v] += n;
            for &u in t.iter().skip(i + 1).chain(t.iter().take(i)) {
                if !neighbours[v].contains(&u) {
                    neighbours[v].push(u);
                }
            }
        }
    }
    (0..count)
        .map(|v| {
            let around = &neighbours[v];
            let Some(normal) = normals[v].try_normalize(1e-18) else {
                return 0.0;
            };
            if around.is_empty() {
                return 0.0;
            }
            let mean =
                around.iter().map(|&u| x[offset + u]).sum::<Vector3<f64>>() / around.len() as f64;
            (x[offset + v] - mean).dot(&normal)
        })
        .collect()
}

/// The sleeve's membranous layer against the surfaces it slides on in the
/// present shape (soft-tissue round ST8; ST7's fault 1 was the held planes'
/// drift under slide): the tie as the solver holds it (its held planes'
/// drift from the true closest point, the points left unpaired), the
/// superficial fat's bottom against the deep fat's top and the deep fat's
/// top against the superficial fat's bottom (monitors, never in the energy,
/// both ways whichever side is tied: ST9), raw and beyond each node's own
/// faceting, and the largest slip across the layer.
fn membranous_health(
    tissue: &biomech::tissue::coupled::CoupledTissue,
    facts: &SleeveFacts,
) -> Result<Membranous, Box<dyn Error>> {
    use biomech::tissue::contact::ContactPoint;
    use biomech::tissue::interface::{
        InterfaceLaw, InterfacePatch, InterfaceSettings, SharedInterface,
    };
    use biomech::tissue::mesh_contact::SamplePoint;
    let forward = tissue
        .slide_health()?
        .into_iter()
        .find(|(membrane, onto, _)| *membrane == facts.body && *onto == facts.body)
        .map(|(_, _, health)| health)
        .ok_or("no membranous layer in the sleeve")?;
    // The first of the sleeve's slides on itself is the membranous layer's
    // tie (a searched pairing's guard comes after it).
    let slip = tissue
        .slide_tractions()?
        .into_iter()
        .find(|(membrane, onto, _)| *membrane == facts.body && *onto == facts.body)
        .map_or(0.0, |(_, _, tractions)| {
            tractions
                .into_iter()
                .map(|t| t.slip.norm())
                .fold(0.0, f64::max)
        });
    let (x, offset) = tissue
        .group_positions(facts.body)
        .ok_or("no group for the sleeve")?;
    let count = facts.rings * facts.ring_nodes;
    let node = |v: usize| ContactPoint {
        nodes: [offset + v; 8],
        weights: [1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        area: 0.0,
    };
    // Each face's nodes against the other face, read the same way whatever
    // the pairing (ST9: either side may be the tied one): the superficial
    // fat's bottom (face 2) against the deep fat's top (face 1, outward),
    // and the deep fat's top against the superficial fat's bottom turned
    // toward it. Below the face is through it. A node's own allowance is
    // how far it stands out of its neighbours toward the other face:
    // concave for the superficial fat's bottom, convex for the deep fat's
    // top.
    let through = |nodes_face: usize, patch_face: usize, turned: bool| {
        let samples: Vec<SamplePoint> = (0..count)
            .map(|v| SamplePoint {
                nodes: vec![(offset + nodes_face * count + v, 1.0)],
                area: 1.0,
            })
            .collect();
        let patch = InterfacePatch {
            vertices: (0..4 * count).map(node).collect(),
            triangles: facts
                .faces
                .iter()
                .map(|t| {
                    let t = if turned { [t[0], t[2], t[1]] } else { *t };
                    t.map(|v| u32::try_from(patch_face * count + v).unwrap_or(u32::MAX))
                })
                .collect(),
            closed: false,
        };
        let mut monitor = SharedInterface::pair(
            &samples,
            patch,
            x,
            InterfaceSettings {
                law: InterfaceLaw::Touching,
                stiffness: 1.0,
                reach: f64::INFINITY,
            },
        )?;
        for point in &mut monitor.points {
            point.rest_gap = 0.0;
        }
        let own = faceting(x, offset + nodes_face * count, &facts.faces, count);
        let sign = if turned { 1.0 } else { -1.0 };
        let (mut raw, mut beyond) = (0.0_f64, 0.0_f64);
        for (traction, point) in monitor.tractions(x)?.iter().zip(&monitor.points) {
            let crossing = (-traction.gap).max(0.0);
            let v = point.nodes[0].0 - offset - nodes_face * count;
            let allowance = (sign * own[v]).max(0.0);
            raw = raw.max(crossing);
            beyond = beyond.max(crossing - allowance);
        }
        Ok::<(f64, f64), Box<dyn Error>>((raw, beyond))
    };
    let (one, one_beyond) = through(2, 1, false)?;
    let (other, other_beyond) = through(1, 2, true)?;
    Ok(Membranous {
        drift: forward.drift,
        unpaired: forward.unpaired,
        one,
        other,
        one_beyond,
        other_beyond,
        slip,
    })
}

/// Writes the sleeve's four faces in the present shape to
/// `$ST9_DUMP/<stage>.csv` (soft-tissue round ST9, for the membranous
/// layer's diagnosis offline, `tools/research/st9/`): one row per ring
/// node, its ring, angle and level, then the inner face, the deep fat's top,
/// the superficial fat's bottom and the outer face (metres, world). The
/// ring mesh's triangles go to `$ST9_DUMP/faces.csv`. Nothing is written
/// unless `ST9_DUMP` is set.
fn dump_sleeve(tissue: &biomech::tissue::coupled::CoupledTissue, facts: &SleeveFacts, stage: &str) {
    use std::fmt::Write as _;
    let Ok(directory) = std::env::var("ST9_DUMP") else {
        return;
    };
    let x = tissue.positions(facts.body);
    let count = facts.rings * facts.ring_nodes;
    let mut text = String::from("v,ring,angle,level_mm,ix,iy,iz,dx,dy,dz,sx,sy,sz,ox,oy,oz\n");
    for v in 0..count {
        let ring = v / facts.ring_nodes;
        let level = facts.levels.get(ring).map_or(f64::NAN, |l| l.1 * 1e3);
        let _ = write!(text, "{v},{ring},{:.3},{level:.3}", facts.angles[v]);
        for face in 0..4 {
            let p = x[face * count + v];
            let _ = write!(text, ",{:.9},{:.9},{:.9}", p.x, p.y, p.z);
        }
        text.push('\n');
    }
    let written = std::fs::write(format!("{directory}/{stage}.csv"), text);
    let mut faces = String::from("a,b,c\n");
    for t in &facts.faces {
        let _ = writeln!(faces, "{},{},{}", t[0], t[1], t[2]);
    }
    let _ = std::fs::write(format!("{directory}/faces.csv"), faces);
    println!(
        "    dumped the sleeve ({stage}) to {directory}: {}",
        if written.is_ok() { "ok" } else { "failed" }
    );
}

/// [`membranous_health`] as one line of a measurement.
fn membranous_line(
    tissue: &biomech::tissue::coupled::CoupledTissue,
    facts: &SleeveFacts,
) -> String {
    let started = Instant::now();
    match membranous_health(tissue, facts) {
        Ok(h) => format!(
            "membranous layer: largest slip {:.2} mm; held planes' drift {:.3} mm, {} unpaired; \
             crossed {:.3} mm (superficial through deep) and {:.3} mm (deep through superficial); beyond each \
             node's own faceting {:.3} and {:.3} mm{} (read in {:.1} s)",
            h.slip * 1e3,
            h.drift * 1e3,
            h.unpaired,
            h.one * 1e3,
            h.other * 1e3,
            h.one_beyond.max(0.0) * 1e3,
            h.other_beyond.max(0.0) * 1e3,
            if h.one.max(h.other) > LAYERS_CROSSED || h.unpaired > 0 {
                " — FAULT"
            } else {
                ""
            },
            started.elapsed().as_secs_f64()
        ),
        Err(error) => format!("membranous layer: not read ({error})"),
    }
}

/// The perimeter (metres) of the convex hull of the skin's section by the
/// plane through `at` square to `axis`.
fn girth(
    sheet: &SkinSheet,
    x: &[Vector3<f64>],
    at: &Vector3<f64>,
    axis: &Vector3<f64>,
) -> Option<f64> {
    let seed = if axis.x.abs() < 0.9 {
        Vector3::x()
    } else {
        Vector3::y()
    };
    let u = (seed - axis * axis.dot(&seed)).normalize();
    let v = axis.cross(&u);
    let mut points: Vec<(f64, f64)> = Vec::new();
    for t in &sheet.triangles {
        let p = t.nodes.map(|n| x[n]);
        let s = p.map(|q| (q - at).dot(axis));
        for (i, j) in [(0, 1), (1, 2), (2, 0)] {
            if (s[i] > 0.0) != (s[j] > 0.0) {
                let w = s[i] / (s[i] - s[j]);
                let q = p[i] + (p[j] - p[i]) * w - at;
                points.push((q.dot(&u), q.dot(&v)));
            }
        }
    }
    if points.len() < 3 {
        return None;
    }
    points.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
    let cross = |o: (f64, f64), a: (f64, f64), b: (f64, f64)| {
        (a.0 - o.0) * (b.1 - o.1) - (a.1 - o.1) * (b.0 - o.0)
    };
    let mut hull: Vec<(f64, f64)> = Vec::new();
    for pass in 0..2 {
        let start = hull.len();
        let ordered: Vec<(f64, f64)> = if pass == 0 {
            points.clone()
        } else {
            points.iter().rev().copied().collect()
        };
        for p in ordered {
            while hull.len() >= start + 2
                && cross(hull[hull.len() - 2], hull[hull.len() - 1], p) <= 0.0
            {
                hull.pop();
            }
            hull.push(p);
        }
        hull.pop();
    }
    Some(
        (0..hull.len())
            .map(|k| {
                let (a, b) = (hull[k], hull[(k + 1) % hull.len()]);
                ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt()
            })
            .sum(),
    )
}

/// Each skin triangle's principal Green strains from shape `from` to shape
/// `to` (larger first).
fn green(sheet: &SkinSheet, from: &[Vector3<f64>], to: &[Vector3<f64>]) -> Vec<(f64, f64)> {
    let metric = |x: &[Vector3<f64>], n: [usize; 3]| {
        let (a, b) = (x[n[1]] - x[n[0]], x[n[2]] - x[n[0]]);
        Matrix2::new(a.dot(&a), a.dot(&b), a.dot(&b), b.dot(&b))
    };
    sheet
        .triangles
        .iter()
        .filter_map(|t| {
            let g0 = metric(from, t.nodes);
            let g1 = metric(to, t.nodes);
            let e = (g0.try_inverse()? * g1 - Matrix2::identity()) * 0.5;
            let (trace, det) = (e.trace(), e.determinant());
            let disc = (0.25 * trace * trace - det).max(0.0).sqrt();
            Some((0.5 * trace + disc, 0.5 * trace - disc))
        })
        .collect()
}

/// A skin triangle's angle round the arm (degrees from anterior toward
/// lateral) and distance from the elbow's centre (mm, negative above).
fn place(facts: &SleeveFacts, nodes: [usize; 3]) -> (f64, f64) {
    let count = facts.rings * facts.ring_nodes;
    let (s, c, level) = nodes.iter().fold((0.0, 0.0, 0.0), |(s, c, l), &n| {
        let v = n % count;
        let a = facts.angles[v].to_radians();
        (
            s + a.sin(),
            c + a.cos(),
            l + facts.levels[v / facts.ring_nodes].1 / 3.0,
        )
    });
    (s.atan2(c).to_degrees().rem_euclid(360.0), level * 1e3)
}

/// T-B1: the triceps bodies' surface points within 10 mm of the
/// olecranon's tip (outside their insertions) and their smallest gap to the
/// ulna, in the present pose (the measurement of `tissue_lift.rs`).
fn triceps_gap(elbow: &TissueElbow) -> Result<f64, Box<dyn Error>> {
    let tissue = common::variant::tissue()?;
    let definition = &elbow.arm.definition;
    let tip = definition
        .landmarks
        .iter()
        .find(|mark| mark.name == "olecranon")
        .map(|mark| Vector3::from(mark.at))
        .ok_or("no olecranon landmark")?;
    let ulna_bone = tissue
        .bones
        .iter()
        .find(|bone| bone.name == "ulna")
        .ok_or("no ulna")?;
    let ulna_mesh = ulna_bone.surface.mesh()?;
    let tree = biomech::geometry::bvh::Bvh::build(&ulna_mesh)?;
    let carrier = elbow.arm.body(&ulna_bone.body).ok_or("no ulna body")?;
    let kinematics = elbow
        .model
        .skeleton()
        .kinematics(&DVector::from_element(1, elbow.q))?;
    let rotation = *kinematics.rotation(carrier.link)?;
    let origin = *kinematics.origin(carrier.link)?;
    let mut widest = 0.0_f64;
    for name in ["triceps_long", "triceps_lateral", "triceps_medial"] {
        let index = elbow.bodies.body(name).ok_or("no triceps body")?;
        let insertion: std::collections::BTreeSet<u32> = tissue
            .muscle(name)
            .ok_or("no triceps")?
            .insertion
            .vertices
            .iter()
            .copied()
            .collect();
        let mut smallest = f64::INFINITY;
        for (vertex, x) in elbow
            .bodies
            .tissue
            .surface_positions(index)
            .iter()
            .enumerate()
        {
            if insertion.contains(&(vertex as u32)) {
                continue;
            }
            let atlas = rotation.transpose() * (x - origin) + carrier.reference_origin;
            if (atlas - tip).norm() <= 0.010 {
                smallest = smallest.min(tree.closest_point(&atlas).distance);
            }
        }
        if smallest.is_finite() {
            widest = widest.max(smallest);
        }
    }
    Ok(widest)
}

/// What one pose of the sweep shows.
struct Pose {
    degrees: f64,
    moment: f64,
    in_bone: f64,
    x: Option<Vec<Vector3<f64>>>,
}

/// Turns the elbow through `angles` (degrees) at resting activations,
/// printing what each pose shows; returns them.
fn sweep(
    elbow: &mut TissueElbow,
    angles: &[f64],
    label: &str,
) -> Result<Vec<Pose>, Box<dyn Error>> {
    let resting = elbow.activations.clone();
    let facts = elbow.bodies.soft.skin.clone();
    let landmark = |name: &str| {
        elbow
            .arm
            .definition
            .landmarks
            .iter()
            .find(|mark| mark.name == name)
            .map(|mark| Vector3::from(mark.at))
    };
    let (acromion, olecranon) = (landmark("acromion"), landmark("olecranon"));
    let mut poses = Vec::new();
    for &degrees in angles {
        let started = Instant::now();
        let (solves, iterations) = (elbow.solves, elbow.iterations);
        elbow.bring(degrees.to_radians(), &resting, 0.01)?;
        let load = elbow.load.as_ref().ok_or("no load")?;
        let mut line = format!(
            "{label} {degrees:.0}°: tissue moment {:+.4} N·m; deepest in bone {:.2} mm, between bodies {:.2} mm; \
             triceps over the olecranon tip {:.2} mm; {} solves, {} iterations, {:.0} s",
            load.joint_forces[0],
            load.deepest_in_obstacle * 1e3,
            load.deepest_in_body * 1e3,
            triceps_gap(elbow)? * 1e3,
            elbow.solves - solves,
            elbow.iterations - iterations,
            started.elapsed().as_secs_f64()
        );
        // The bursae's friction (R39a 3.1: none measured; default
        // frictionless; sensitivity μ 0.03, 0.015–0.06, analogue): the
        // largest moment friction could add is μ times the normal force on
        // the ulna times the olecranon's distance from the elbow's centre
        // (T-B3's bound, R14e section 3), for the triceps (the
        // subtendinous bursa) and the skin and fat (the subcutaneous one).
        if let Some(ulna) = elbow
            .bodies
            .obstacles
            .iter()
            .position(|name| name == "ulna")
        {
            let lever = match (olecranon, &facts) {
                (Some(o), Some(f)) => (o - f.elbow).norm(),
                _ => 0.02,
            };
            let mut normal = (0.0, 0.0);
            for (index, body) in load.bodies.iter().enumerate() {
                let force = body.obstacles.get(ulna).map_or(0.0, |r| r.force.norm());
                let name = elbow.bodies.bodies.get(index).map(|b| b.name.as_str());
                if matches!(name, Some(n) if n.starts_with("triceps")) {
                    normal.0 += force;
                } else if facts.as_ref().is_some_and(|f| f.body == index) {
                    normal.1 += force;
                }
            }
            let bound = |mu: f64| mu * (normal.0 + normal.1) * lever;
            line.push_str(&format!(
                "\n    bursae: normal force on the ulna from triceps {:.3} N, from the skin and fat {:.3} N; friction moment \
                 bound μ 0.03: {:.2} mN·m ({:.2} % of the tissue moment), μ 0.06: {:.2}, μ 0.1: {:.2} mN·m",
                normal.0,
                normal.1,
                bound(0.03) * 1e3,
                100.0 * bound(0.03) / load.joint_forces[0].abs().max(f64::MIN_POSITIVE),
                bound(0.06) * 1e3,
                bound(0.1) * 1e3
            ));
        }
        let mut x_kept = None;
        if let Some(facts) = &facts {
            if let Some((sheet, x)) = skin_of(elbow, facts) {
                let mid = match (acromion, olecranon) {
                    (Some(a), Some(o)) => {
                        // The plane through the landmarks' midpoint, square
                        // to the humerus (fixed in this model).
                        let m = 0.5 * (a + o);
                        facts.shoulder + facts.arm_axis * (m - facts.shoulder).dot(&facts.arm_axis)
                    }
                    _ => facts.shoulder + (facts.elbow - facts.shoulder) * 0.5,
                };
                let at_mid = girth(&sheet, &x, &mid, &facts.arm_axis);
                let at_elbow = girth(&sheet, &x, &facts.elbow, &facts.arm_axis);
                let tensions = sheet.tensions(&x);
                let (mut taut, mut wrinkled, mut slack) = (0, 0, 0);
                let (mut high, mut low): (Vec<f64>, Vec<f64>) = (Vec::new(), Vec::new());
                for (h, l, state) in tensions.into_iter().flatten() {
                    match state {
                        MembraneState::Taut => taut += 1,
                        MembraneState::Wrinkled => wrinkled += 1,
                        MembraneState::Slack => slack += 1,
                    }
                    high.push(h);
                    low.push(l);
                }
                high.sort_by(f64::total_cmp);
                low.sort_by(f64::total_cmp);
                let median = |v: &[f64]| v.get(v.len() / 2).copied().unwrap_or(f64::NAN);
                line.push_str(&format!(
                    "\n    skin: girth mid upper arm {:.2} cm, elbow {:.2} cm; triangles taut {taut}, wrinkled {wrinkled}, \
                     slack {slack}; tension median {:.1} / {:.1} N/m (larger / smaller), largest {:.1}",
                    at_mid.unwrap_or(f64::NAN) * 100.0,
                    at_elbow.unwrap_or(f64::NAN) * 100.0,
                    median(&high),
                    median(&low),
                    high.last().copied().unwrap_or(f64::NAN)
                ));
                if let Some((_, parts)) = elbow
                    .bodies
                    .tissue
                    .layer_parts()
                    .iter()
                    .find(|(b, _)| *b == facts.body)
                {
                    for part in parts {
                        if let LayerPart::Prisms(layer) = part {
                            let now = layer.present_volume(&x).unwrap_or(f64::NAN);
                            line.push_str(&format!(
                                "; fat {:.2} cm³ (built {:.2}, {:+.3} %)",
                                now * 1e6,
                                layer.volume() * 1e6,
                                100.0 * (now / layer.volume() - 1.0)
                            ));
                        }
                    }
                }
                x_kept = Some(x);
            }
            line.push_str(&format!(
                "\n    {}",
                membranous_line(&elbow.bodies.tissue, facts)
            ));
            dump_sleeve(
                &elbow.bodies.tissue,
                facts,
                &format!("{label}-{degrees:.0}"),
            );
        }
        println!("{line}");
        poses.push(Pose {
            degrees,
            moment: load.joint_forces[0],
            in_bone: load.deepest_in_obstacle,
            x: x_kept,
        });
    }
    Ok(poses)
}

/// The skin and fat on a passive sweep (default 0° and 90°, `TISSUE_SWEEP`
/// in degrees, `TISSUE_SWEEP_STEP` the largest turn of one solve, 2°),
/// with the parts `TISSUE_SOFT` names (default `skin`), and the same sweep
/// without them unless `TISSUE_SOFT_BASELINE=off`. Prints T-A5, T-S11,
/// T-B1 and the passive moment's change.
#[test]
#[ignore = "a long measurement: two passive sweeps of the tissue elbow"]
fn measure_the_skin_and_fat_on_a_passive_sweep() -> TestResult {
    let angles: Vec<f64> = std::env::var("TISSUE_SWEEP")
        .ok()
        .map(|t| t.split(',').filter_map(|v| v.trim().parse().ok()).collect())
        .unwrap_or_else(|| vec![0.0, 90.0]);
    let step = number("TISSUE_SWEEP_STEP", 2.0).to_radians();
    let parts = common::soft(SoftParts {
        skin: true,
        ..SoftParts::default()
    })?;
    let mut runs = vec![(parts, "with")];
    if std::env::var("TISSUE_SOFT_BASELINE").as_deref() != Ok("off") {
        runs.push((SoftParts::default(), "without"));
    }
    let mut results = Vec::new();
    for (soft, label) in runs {
        let started = Instant::now();
        let mut elbow = build(soft)?;
        if let Some(facts) = &elbow.bodies.soft.skin {
            println!(
                "skin sleeve: body {}, {} rings of {} nodes, {} skin triangles ({:.1} cm²), {} wedges of fat \
                 ({:.2} cm³, {:.2}–{:.2} mm thick); inner nodes sliding {:?}, at the crease {:?}, bound {}, kept \
                 out of bone {}; {} triangles built unstretched over the olecranon",
                facts.body,
                facts.rings,
                facts.ring_nodes,
                facts.skin_triangles,
                facts.skin_area * 1e4,
                facts.wedges,
                facts.fat_volume * 1e6,
                facts.fat_range.0,
                facts.fat_range.1,
                facts.sliding,
                facts.crease,
                facts.bound,
                facts.touching,
                facts.olecranon_triangles
            );
        }
        if let Some(facts) = &elbow.bodies.soft.skin {
            println!(
                "{label} the skin and fat, as built: {}",
                membranous_line(&elbow.bodies.tissue, facts)
            );
            dump_sleeve(&elbow.bodies.tissue, facts, "built");
        }
        let (in_bone, in_body) = elbow.start()?;
        println!(
            "{label} the skin and fat: first balance at {:.1}° ({:.0} s); before it, deepest in bone {:.2} mm, \
             between bodies {:.2} mm",
            elbow.q.to_degrees(),
            started.elapsed().as_secs_f64(),
            in_bone * 1e3,
            in_body * 1e3
        );
        if let Some(facts) = &elbow.bodies.soft.skin {
            println!("    {}", membranous_line(&elbow.bodies.tissue, facts));
            dump_sleeve(&elbow.bodies.tissue, facts, "first");
        }
        elbow.settings.turn_step = step;
        let poses = sweep(&mut elbow, &angles, label)?;
        // T-S11 and T-A5 between the first and the last angle.
        if let (Some(facts), Some(first), Some(last)) =
            (&elbow.bodies.soft.skin, poses.first(), poses.last())
        {
            if let (Some(x0), Some(x1), Some((sheet, _))) =
                (&first.x, &last.x, skin_of(&elbow, facts))
            {
                let strains = green(&sheet, x0, x1);
                let mut lateral = (f64::INFINITY, f64::NEG_INFINITY, 0);
                let mut posterior = (f64::NEG_INFINITY, f64::NEG_INFINITY);
                let mut anterior = f64::INFINITY;
                for (t, (e1, e2)) in sheet.triangles.iter().zip(&strains) {
                    let (angle, millimetres) = place(facts, t.nodes);
                    if millimetres.abs() > 40.0 {
                        continue;
                    }
                    if (angle - 90.0).abs() <= 72.0 {
                        lateral = (lateral.0.min(*e2), lateral.1.max(*e1), lateral.2 + 1);
                    }
                    if (angle - 180.0).abs() <= 20.0 && (0.0..=25.0).contains(&millimetres) {
                        posterior = (posterior.0.max(*e1), posterior.1.max(*e2));
                    }
                    if (angle <= 20.0 || angle >= 340.0) && (-15.0..=15.0).contains(&millimetres) {
                        anterior = anterior.min(*e2);
                    }
                }
                println!(
                    "T-S11 ({label}), {:.0}° from {:.0}°: lateral elbow ({} triangles within 40 mm of the elbow's centre, \
                     ±72° of lateral): smallest E₂ {:+.3}, largest E₁ {:+.3} (measured: −0.34 to −0.49 and +0.36 to \
                     +0.60); over the olecranon E₁ {:+.3}, E₂ {:+.3} (subject A about 0.5 and 0.3); in the cubital fossa \
                     E₂ {:+.3} (about −0.4)",
                    last.degrees,
                    first.degrees,
                    lateral.2,
                    lateral.0,
                    lateral.1,
                    posterior.0,
                    posterior.1,
                    anterior
                );
            }
        }
        results.push((label, poses));
    }
    if results.len() == 2 {
        println!("\n| elbow | passive moment with the skin and fat | without | change |\n|---|---|---|---|");
        for (with, without) in results[0].1.iter().zip(&results[1].1) {
            println!(
                "| {:.0}° | {:+.4} N·m | {:+.4} N·m | {:+.1} mN·m |",
                with.degrees,
                with.moment,
                without.moment,
                (with.moment - without.moment) * 1e3
            );
        }
        let (a, b) = (&results[0].1, &results[1].1);
        if a.len() >= 2 && b.len() >= 2 {
            let (n, m) = (a.len() - 1, b.len() - 1);
            let slope = |p: &[Pose], i: usize| {
                (p[i].moment - p[0].moment) / (p[i].degrees - p[0].degrees).to_radians()
            };
            println!(
                "passive stiffness between {:.0}° and {:.0}°: with {:.3} N·m/rad, without {:.3} N·m/rad",
                a[0].degrees,
                a[n].degrees,
                slope(a, n),
                slope(b, m)
            );
        }
        let worst = results[0]
            .1
            .iter()
            .map(|p| p.in_bone)
            .fold(0.0_f64, f64::max);
        println!(
            "deepest in bone with the skin and fat over the sweep: {:.2} mm",
            worst * 1e3
        );
    }
    Ok(())
}

/// The points where the surface of triangles `triangles` (vertices `x`)
/// crosses the plane through `at` square to `axis`.
fn section(
    triangles: &[[u32; 3]],
    x: &[Vector3<f64>],
    at: &Vector3<f64>,
    axis: &Vector3<f64>,
) -> Vec<Vector3<f64>> {
    let mut points = Vec::new();
    for t in triangles {
        let p = t.map(|n| x[n as usize]);
        let s = p.map(|q| (q - at).dot(axis));
        for (i, j) in [(0, 1), (1, 2), (2, 0)] {
            if (s[i] > 0.0) != (s[j] > 0.0) {
                let w = s[i] / (s[i] - s[j]);
                points.push(p[i] + (p[j] - p[i]) * w);
            }
        }
    }
    points
}

/// The parts as built (no solve): the skin sleeve's and the fat layers'
/// facts, and the fat pads' and fossa fat's volumes against R25b M3's nine
/// donors (T-F6).
#[test]
#[ignore = "a measurement: builds the tissue elbow (about a minute)"]
fn measure_the_soft_tissue_as_built() -> TestResult {
    let parts = common::soft(SoftParts {
        skin: true,
        pads: true,
        ..SoftParts::default()
    })?;
    let elbow = build(parts)?;
    let soft = &elbow.bodies.soft;
    if let Some(facts) = &soft.skin {
        println!(
            "skin sleeve: {} rings × {}, {} skin triangles ({:.1} cm²), {} wedges ({:.2} cm³ of fat, {:.2}–{:.2} mm); \
             deep fat held to the bodies {:?}; superficial fat paired at the membranous layer {}; crease {:?}; bound {}; \
             touching {}; {} triangles unstretched over the olecranon; {} wedges left out (inside out as built)",
            facts.rings,
            facts.ring_nodes,
            facts.skin_triangles,
            facts.skin_area * 1e4,
            facts.wedges,
            facts.fat_volume * 1e6,
            facts.fat_range.0,
            facts.fat_range.1,
            facts.sliding,
            facts.membranous,
            facts.crease,
            facts.bound,
            facts.touching,
            facts.olecranon_triangles,
            facts.dropped_wedges
        );
        dump_sleeve(&elbow.bodies.tissue, facts, "built");
    }
    for pad in &soft.pads {
        println!(
            "{}: body {}, {} nodes, {} cubes, {} wedges, {:.2} cm³ (the volume's label {:.2} cm³; \
             {:.2} cm³ in R25b M3's levels), bound {}, sliding {:?}, touching {}",
            pad.name,
            pad.body,
            pad.nodes,
            pad.cubes,
            pad.wedges,
            pad.volume * 1e6,
            pad.label_volume * 1e6,
            pad.in_m3_levels.map_or(f64::NAN, |v| v * 1e6),
            pad.bound,
            pad.sliding,
            pad.touching
        );
    }
    println!(
        "T-F6 (R25b M3, nine cadaver arms, 4 F / 5 M): pads 3.23 ± 0.65 cm³; cubital fossa fat 2.9 ± 1.3 (4 mm envelope) \
         to 4.1 ± 1.5 cm³ (12 mm)"
    );
    Ok(())
}

/// T-A6 (`akagi2011`, 11 men, MRI, supine, elbow 80°, forearm neutral):
/// the elbow flexors' outline (biceps, brachialis, brachioradialis
/// together) at 0–5 cm distal of 60 % of the upper arm's length, at rest
/// and at 30 % MVC: depth above the humerus +1.02 to +1.36 cm, width −0.60
/// to −1.37 cm; and the skin's front over it (R27a: about +1 cm, derived,
/// not a pass mark). The model holds the elbow at 80° with the forearm as
/// built (supinated, not neutral) and the flexors' bodies at 0.30.
#[test]
#[ignore = "a measurement: an isometric hold of the tissue elbow at 80°"]
fn measure_the_flexors_outline_at_thirty_percent() -> TestResult {
    let parts = common::soft(SoftParts {
        skin: true,
        ..SoftParts::default()
    })?;
    let mut elbow = build(parts)?;
    elbow.start()?;
    elbow.settings.turn_step = number("TISSUE_SWEEP_STEP", 2.0).to_radians();
    let resting = elbow.activations.clone();
    let flexors = [
        "biceps_long",
        "biceps_short",
        "brachialis",
        "brachioradialis",
    ];
    let indices: Vec<usize> = flexors
        .iter()
        .filter_map(|name| elbow.bodies.body(name))
        .collect();
    let mut active = resting.clone();
    for &index in &indices {
        active[index] = 0.30;
    }
    let tissue = common::variant::tissue()?;
    let humerus = tissue
        .bones
        .iter()
        .find(|b| b.name == "humerus")
        .ok_or("no humerus")?;
    let humerus_mesh = humerus.surface.mesh()?;
    let facts = elbow.bodies.soft.skin.clone();
    let (shoulder, elbow_centre, axis) = match &facts {
        Some(f) => (f.shoulder, f.elbow, f.arm_axis),
        None => {
            return Err("the measurement needs the skin sleeve's frame (TISSUE_SOFT=skin)".into())
        }
    };
    let acromion = elbow
        .arm
        .definition
        .landmarks
        .iter()
        .find(|mark| mark.name == "acromion")
        .map_or(shoulder, |mark| Vector3::from(mark.at));
    let top = shoulder + axis * (acromion - shoulder).dot(&axis);
    let length = (elbow_centre - top).dot(&axis);
    let biceps = elbow.bodies.body("biceps_long").ok_or("no biceps")?;
    let centre: Vector3<f64> = {
        let p = elbow.bodies.tissue.surface_positions(biceps);
        p.iter().sum::<Vector3<f64>>() / p.len().max(1) as f64
    };
    let front = {
        let d = centre - shoulder;
        (d - axis * axis.dot(&d)).normalize()
    };
    let lateral = axis.cross(&front);
    let mut rows = Vec::new();
    for (label, activations) in [("rest", resting.clone()), ("30 % MVC", active)] {
        elbow.bring(80f64.to_radians(), &activations, 0.01)?;
        let mut row = Vec::new();
        for cm in 0..=5 {
            let at = top + axis * (0.60 * length + cm as f64 * 0.01);
            let mut points = Vec::new();
            for &index in &indices {
                let x = elbow.bodies.tissue.surface_positions(index);
                points.extend(section(
                    &elbow.bodies.bodies[index].triangles,
                    &x,
                    &at,
                    &axis,
                ));
            }
            let bone = section(
                humerus_mesh.triangles(),
                humerus_mesh.vertices(),
                &at,
                &axis,
            );
            let reach = |p: &[Vector3<f64>], d: &Vector3<f64>| {
                p.iter()
                    .map(|q| (q - at).dot(d))
                    .fold(f64::NEG_INFINITY, f64::max)
            };
            let depth = reach(&points, &front) - reach(&bone, &front);
            let width = reach(&points, &lateral) + reach(&points, &(-lateral));
            let skin_front = facts.as_ref().and_then(|f| {
                let (sheet, x) = skin_of(&elbow, f)?;
                let tris: Vec<[u32; 3]> = sheet
                    .triangles
                    .iter()
                    .map(|t| t.nodes.map(|n| n as u32))
                    .collect();
                let p = section(&tris, &x, &at, &axis);
                (!p.is_empty()).then(|| reach(&p, &front))
            });
            row.push((depth, width, skin_front));
        }
        println!(
            "{label}: depth above the humerus, width, skin's front, at 0–5 cm distal of 60 %: {}",
            row.iter()
                .map(|(d, w, s)| format!(
                    "{:.2}/{:.2}/{:.2} cm",
                    d * 100.0,
                    w * 100.0,
                    s.unwrap_or(f64::NAN) * 100.0
                ))
                .collect::<Vec<_>>()
                .join(", ")
        );
        rows.push(row);
    }
    for (cm, (a, b)) in rows[0].iter().zip(&rows[1]).enumerate() {
        println!(
            "T-A6 {cm} cm: depth {:+.2} cm (measured +1.02 to +1.36), width {:+.2} cm (−0.60 to −1.37), skin's front {:+.2} cm",
            (b.0 - a.0) * 100.0,
            (b.1 - a.1) * 100.0,
            (b.2.unwrap_or(f64::NAN) - a.2.unwrap_or(f64::NAN)) * 100.0
        );
    }
    Ok(())
}

/// Soft-tissue round ST8: the skin sleeve's membranous layer through the
/// forearm's rotation, the other real motion of the arm the sleeve covers.
/// The tissue arm is built with every joint held but the forearm's rotation
/// (the elbow at its reference angle, no load), the parts `TISSUE_SOFT`
/// names (default `skin`), and turned by hand at resting activations from
/// the reference to `TISSUE_ROTATION` (degrees of pronation; default the
/// coordinate's two ends, then back), `TISSUE_SWEEP_STEP` degrees a solve
/// (2). At each angle it prints the membranous layer against the surfaces
/// it slides on ([`membranous_health`]), and the worst over every solve.
#[test]
#[ignore = "a long measurement: the tissue arm turned through the forearm's rotation"]
fn measure_the_membranous_layer_through_the_forearms_rotation() -> TestResult {
    use biomech::model::Tendon;
    use biomech_arm::tissue_arm::{held_line_definition, TissueArm};
    use biomech_arm::Arm;
    let parts = common::soft(SoftParts {
        skin: true,
        ..SoftParts::default()
    })?;
    let tissue = common::variant::tissue()?;
    let definition: ArmDefinition = common::variant::arm_definition()?;
    let names: Vec<&str> = tissue.muscles.iter().map(|m| m.name.as_str()).collect();
    let held = [
        "shoulder_flexion",
        "shoulder_abduction",
        "shoulder_rotation",
        "elbow_flexion",
        "wrist_flexion",
        "wrist_deviation",
    ];
    let line = held_line_definition(
        &definition,
        &tissue,
        &names,
        &held,
        0.0,
        common::hand::hand(),
    )?;
    let arm = Arm::assemble(line, Tendon::Rigid)?;
    if arm.coordinates.len() != 1 || arm.coordinates[0].name != "forearm_pronation" {
        return Err(format!(
            "expected the forearm's rotation alone, found {:?}",
            arm.coordinates.iter().map(|c| &c.name).collect::<Vec<_>>()
        )
        .into());
    }
    let mut settings = BodySettings::with_spacing(number("TISSUE_SPACING", 0.008));
    settings.fascia = common::fascia(settings.fascia)?;
    settings.filler = common::filler(settings.filler)?;
    settings.soft = parts;
    let started = Instant::now();
    let mut bodies = TissueArm::build(
        &arm,
        &tissue,
        &[],
        &Contact {
            bones: true,
            muscles: MuscleContact::Near,
        },
        &settings,
        &SolveSettings {
            force_tolerance: common::solver::force_tolerance()?
                .unwrap_or(SolveSettings::default().force_tolerance),
            ..SolveSettings::default()
        },
    )?;
    bodies.tissue.path = common::solver::tissue_path()?;
    let facts = bodies
        .soft
        .skin
        .clone()
        .ok_or("the measurement needs the skin sleeve (TISSUE_SOFT=skin)")?;
    let skeleton = arm.model.skeleton().clone();
    let resting = vec![settings.resting_activation; bodies.bodies.len()];
    let range = arm.coordinates[0].range;
    let reference = arm.reference_pose()[0];
    let (in_bone, in_body, _) =
        bodies.start(&skeleton, &DVector::from_element(1, reference), &resting)?;
    println!(
        "forearm's rotation: {} bodies, the sleeve body {}; first balance at {:.1}° ({:.0} s; before it, deepest in \
         bone {:.2} mm, between bodies {:.2} mm); range {:.1}° to {:.1}°\n    {}",
        bodies.bodies.len(),
        facts.body,
        reference.to_degrees(),
        started.elapsed().as_secs_f64(),
        in_bone * 1e3,
        in_body * 1e3,
        range[0].to_degrees(),
        range[1].to_degrees(),
        membranous_line(&bodies.tissue, &facts)
    );
    let targets: Vec<f64> = std::env::var("TISSUE_ROTATION")
        .ok()
        .map(|t| {
            t.split(',')
                .filter_map(|v| v.trim().parse::<f64>().ok())
                .map(f64::to_radians)
                .collect()
        })
        .unwrap_or_else(|| vec![range[0], range[1], reference]);
    let step = number("TISSUE_SWEEP_STEP", 2.0).to_radians();
    let activations = bodies.activations(&resting);
    let mut angle = reference;
    // Over every solve: the membranous layer's worst, and the deepest
    // contact in bone and between bodies.
    let mut worst = Membranous::default();
    let mut contacts = (0.0_f64, 0.0_f64);
    for target in targets {
        let started = Instant::now();
        let parts = ((target - angle).abs() / step).ceil().max(1.0) as usize;
        let from = angle;
        let mut iterations = 0;
        let mut moment = 0.0;
        for part in 1..=parts {
            let next = from + (target - from) * part as f64 / parts as f64;
            let load = bodies.tissue.step(
                &skeleton,
                &DVector::from_element(1, next),
                &activations,
                0.01,
            )?;
            iterations += load.bodies.first().map_or(0, |b| b.solve.iterations);
            contacts = (
                contacts.0.max(load.deepest_in_obstacle),
                contacts.1.max(load.deepest_in_body),
            );
            moment = load.joint_forces.get(0).copied().unwrap_or(f64::NAN);
            angle = next;
            let h = membranous_health(&bodies.tissue, &facts)?;
            worst = Membranous {
                drift: worst.drift.max(h.drift),
                unpaired: worst.unpaired.max(h.unpaired),
                one: worst.one.max(h.one),
                other: worst.other.max(h.other),
                one_beyond: worst.one_beyond.max(h.one_beyond),
                other_beyond: worst.other_beyond.max(h.other_beyond),
                slip: worst.slip.max(h.slip),
            };
        }
        println!(
            "pronation {:.0}°: {parts} solves, {iterations} iterations, {:.0} s; tissue moment {:+.4} N·m\n    {}",
            angle.to_degrees(),
            started.elapsed().as_secs_f64(),
            moment,
            membranous_line(&bodies.tissue, &facts)
        );
    }
    println!(
        "over the rotation (every solve): largest slip {:.2} mm; held planes' drift {:.3} mm, at most {} unpaired; \
         crossed {:.3} mm (superficial through deep) and {:.3} mm (deep through superficial); beyond each node's own \
         faceting {:.3} and {:.3} mm; deepest in bone {:.2} mm, between bodies {:.2} mm",
        worst.slip * 1e3,
        worst.drift * 1e3,
        worst.unpaired,
        worst.one * 1e3,
        worst.other * 1e3,
        worst.one_beyond.max(0.0) * 1e3,
        worst.other_beyond.max(0.0) * 1e3,
        contacts.0 * 1e3,
        contacts.1 * 1e3
    );
    Ok(())
}
