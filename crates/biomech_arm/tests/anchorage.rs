//! Where each tissue body is bound to bone, cube by cube (tissue round 13,
//! `docs/plans/accurate-arm-baseline/reports/tissue-round13-anchorage.md`).
//!
//! A body is bound through the corners of every cube that holds a vertex
//! of a footprint (`tissue_arm.rs`, `nodes_of_vertices`). Round P18 found
//! that the count of bound nodes then follows the triangles' density as
//! much as the footprint's area. `audit_the_bound_nodes_of_every_body`
//! prints, for every footprint of every body on both surfaces:
//!
//! - the vertices, their area, and the cubes and nodes the vertex rule binds;
//! - how far the bound nodes lie from the footprint (the nearest of its
//!   vertices), and how many of the vertex rule's cubes hold under 1 mm² of
//!   it;
//! - the cubes and nodes an area rule would bind: the cubes holding at
//!   least a given share of the footprint's area, the area found by
//!   sampling every triangle (each sample belongs to the triangle's corner
//!   it is nearest in barycentric terms, as the vertex areas are counted);
//! - the vertex rule again on the same surface with every triangle cut in
//!   four (the same shape, four times the triangles), which isolates the
//!   dependence on density at a fixed footprint and lattice.
//!
//! ```text
//! cargo measure -p biomech_arm --test anchorage -- --ignored --nocapture
//! ```
//!
//! `SOLVER_SPACING` sets the lattice spacing (0.008 m, the curl's).

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod common;

use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;

use biomech::geometry::mesh::TriangleMesh;
use biomech::tissue::lattice::Lattice;
use biomech_arm::definition::ArmDefinition;
use biomech_arm::tissue_arm::{line_definition, BodySettings, MuscleBody};
use biomech_arm::tissue_definition::{AttachedTo, AttachmentDefinition, TissueDefinition};
use biomech_arm::tissue_elbow::HELD_JOINTS;
use biomech_arm::tissue_surfaces::TissueSurfaces;
use biomech_arm::{Arm, ATLAS_ARM_JSON};
use common::TestResult;
use nalgebra::Vector3;

/// Samples along each edge of a triangle for the area rule.
const SAMPLES: usize = 24;

/// The lattice spacing, 8 mm unless `SOLVER_SPACING` (metres) says.
fn spacing() -> Result<f64, Box<dyn Error>> {
    Ok(match std::env::var("SOLVER_SPACING") {
        Ok(text) => text.parse()?,
        Err(_) => 0.008,
    })
}

/// The footprint's area in each cube, square metres, by cube.
fn area_by_cube(
    lattice: &Lattice,
    mesh: &TriangleMesh,
    footprint: &BTreeSet<u32>,
) -> BTreeMap<usize, f64> {
    let mut by_cube = BTreeMap::new();
    let n = SAMPLES;
    for (index, corners) in mesh.triangles().iter().enumerate() {
        if !corners.iter().any(|c| footprint.contains(c)) {
            continue;
        }
        let [a, b, c] = mesh.triangle(index);
        let area = (b - a).cross(&(c - a)).norm() / 2.0;
        // n² sub-triangles' centres, each standing for area / n².
        let share = area / (n * n) as f64;
        for i in 0..n {
            for j in 0..n - i {
                for upper in [false, true] {
                    if upper && i + j + 1 >= n {
                        continue;
                    }
                    let (u, v) = if upper {
                        (
                            (i as f64 + 2.0 / 3.0) / n as f64,
                            (j as f64 + 2.0 / 3.0) / n as f64,
                        )
                    } else {
                        (
                            (i as f64 + 1.0 / 3.0) / n as f64,
                            (j as f64 + 1.0 / 3.0) / n as f64,
                        )
                    };
                    let w = 1.0 - u - v;
                    let weights = [w, u, v];
                    let nearest = (0..3)
                        .max_by(|&p, &q| weights[p].total_cmp(&weights[q]))
                        .unwrap_or(0);
                    if !footprint.contains(&corners[nearest]) {
                        continue;
                    }
                    let point = a * w + b * u + c * v;
                    if let Some(embedded) = lattice.embed(&point) {
                        *by_cube.entry(embedded.cell).or_insert(0.0) += share;
                    }
                }
            }
        }
    }
    by_cube
}

/// The corners of `cubes`.
fn corners(lattice: &Lattice, cubes: impl IntoIterator<Item = usize>) -> BTreeSet<usize> {
    cubes
        .into_iter()
        .flat_map(|cube| lattice.cells()[cube].nodes)
        .collect()
}

/// The mesh with every triangle cut in four at its edges' midpoints, and
/// the footprint carried over (a midpoint belongs to it when both ends do).
fn quartered(mesh: &TriangleMesh, footprint: &BTreeSet<u32>) -> (TriangleMesh, BTreeSet<u32>) {
    let mut vertices = mesh.vertices().to_vec();
    let mut kept = footprint.clone();
    let mut midpoints: BTreeMap<(u32, u32), u32> = BTreeMap::new();
    let mut triangles = Vec::new();
    let mut midpoint =
        |p: u32, q: u32, vertices: &mut Vec<Vector3<f64>>, kept: &mut BTreeSet<u32>| {
            let key = (p.min(q), p.max(q));
            *midpoints.entry(key).or_insert_with(|| {
                let index = vertices.len() as u32;
                vertices.push(0.5 * (vertices[p as usize] + vertices[q as usize]));
                if footprint.contains(&p) && footprint.contains(&q) {
                    kept.insert(index);
                }
                index
            })
        };
    for &[a, b, c] in mesh.triangles() {
        let ab = midpoint(a, b, &mut vertices, &mut kept);
        let bc = midpoint(b, c, &mut vertices, &mut kept);
        let ca = midpoint(c, a, &mut vertices, &mut kept);
        triangles.extend([[a, ab, ca], [ab, b, bc], [ca, bc, c], [ab, bc, ca]]);
    }
    let mesh = TriangleMesh::new(vertices, triangles).unwrap_or_else(|_| mesh.clone());
    (mesh, kept)
}

/// One row of the audit for the footprint `end` of `body`.
fn audit_row(
    body: &MuscleBody,
    label: &str,
    end: &AttachmentDefinition,
    bound: &BTreeSet<usize>,
) -> Result<String, Box<dyn Error>> {
    let lattice = &body.lattice;
    let footprint: BTreeSet<u32> = end.vertices.iter().copied().collect();
    let area: f64 = footprint
        .iter()
        .map(|&v| body.surface.areas[v as usize])
        .sum();
    let vertex_cubes: BTreeSet<usize> = footprint
        .iter()
        .map(|&v| body.surface.points[v as usize].cell)
        .collect();
    let vertex_nodes = corners(lattice, vertex_cubes.iter().copied());
    let by_cube = area_by_cube(lattice, &body.mesh, &footprint);
    let thin = vertex_cubes
        .iter()
        .filter(|cube| by_cube.get(cube).copied().unwrap_or(0.0) < 1e-6)
        .count();
    let face = lattice.spacing().powi(2);
    let area_rule = |share: f64| {
        let cubes: Vec<usize> = by_cube
            .iter()
            .filter(|(_, a)| **a >= share * face)
            .map(|(c, _)| *c)
            .collect();
        (cubes.len(), corners(lattice, cubes).len())
    };
    let (any_cubes, any_nodes) = area_rule(1e-9);
    let (tenth_cubes, tenth_nodes) = area_rule(0.1);
    let (quarter_cubes, quarter_nodes) = area_rule(0.25);
    let (fine_mesh, fine_footprint) = quartered(&body.mesh, &footprint);
    let fine_cubes: BTreeSet<usize> = fine_footprint
        .iter()
        .filter_map(|&v| lattice.embed(&fine_mesh.vertices()[v as usize]))
        .map(|p| p.cell)
        .collect();
    let fine_nodes = corners(lattice, fine_cubes.iter().copied()).len();
    // How far the bound nodes lie from the footprint.
    let distances: Vec<f64> = bound
        .iter()
        .map(|&node| {
            footprint
                .iter()
                .map(|&v| (lattice.nodes()[node] - body.mesh.vertices()[v as usize]).norm())
                .fold(f64::INFINITY, f64::min)
        })
        .collect();
    let mean = distances.iter().sum::<f64>() / distances.len().max(1) as f64;
    let largest = distances.iter().copied().fold(0.0, f64::max);
    let beyond = distances.iter().filter(|&&d| d > lattice.spacing()).count();
    let on = match &end.on {
        AttachedTo::Bone { bone, .. } => bone.clone(),
        AttachedTo::Muscle { muscle } => format!("muscle {muscle}"),
        AttachedTo::TendonLine { bone, .. } => format!("tendon line to the {bone}"),
    };
    Ok(format!(
        "| {} | {label} | {on} | {} | {:.2} | {} ({}) | {thin} | {} | {:.1}, {:.1}, {beyond} | {any_cubes} ({any_nodes}) | {tenth_cubes} ({tenth_nodes}) | {quarter_cubes} ({quarter_nodes}) | {} ({fine_nodes}) |",
        body.name,
        footprint.len(),
        area * 1e4,
        vertex_cubes.len(),
        vertex_nodes.len(),
        bound.len(),
        mean * 1e3,
        largest * 1e3,
        fine_cubes.len(),
    ))
}

/// Every body of `tissue` built alone, with its audit rows.
fn audit(tissue: &TissueDefinition, spacing: f64) -> TestResult {
    let definition: ArmDefinition = serde_json::from_str(ATLAS_ARM_JSON)?;
    let names: Vec<&str> = tissue.muscles.iter().map(|m| m.name.as_str()).collect();
    let line = line_definition(&definition, tissue, &names)?.holding(&HELD_JOINTS);
    let arm = Arm::assemble(line, biomech::model::Tendon::Rigid)?;
    let settings = BodySettings::with_spacing(spacing);
    println!(
        "| body | end | on | vertices | area cm² | vertex rule: cubes (nodes) | its cubes holding no area | \
         bound nodes | bound nodes from the footprint: mean, largest mm, beyond a cube | \
         area rule, any area: cubes (nodes) | ≥ 0.1 face: cubes (nodes) | ≥ 0.25 face: cubes (nodes) | \
         vertex rule, triangles cut in four: cubes (nodes) |"
    );
    println!("|{}", "---|".repeat(13));
    for muscle in &tissue.muscles {
        let body = MuscleBody::build(&arm, tissue, muscle, &settings)?;
        let nodes_of = |end: &AttachmentDefinition| -> BTreeSet<usize> {
            let cubes: BTreeSet<usize> = end
                .vertices
                .iter()
                .map(|&v| body.surface.points[v as usize].cell)
                .collect();
            corners(&body.lattice, cubes)
        };
        let origin = nodes_of(&muscle.origin);
        let insertion = nodes_of(&muscle.insertion);
        if matches!(muscle.origin.on, AttachedTo::Bone { .. }) {
            println!("{}", audit_row(&body, "origin", &muscle.origin, &origin)?);
        }
        if matches!(muscle.insertion.on, AttachedTo::Bone { .. }) {
            println!(
                "{}",
                audit_row(&body, "insertion", &muscle.insertion, &insertion)?
            );
        }
        for held in &muscle.held {
            // The nodes bound through the held area: those bound that are
            // no corner of an end's cube.
            let bound: BTreeSet<usize> = body
                .attachments
                .iter()
                .map(|a| a.node)
                .filter(|n| !origin.contains(n) && !insertion.contains(n))
                .collect();
            println!("{}", audit_row(&body, "held", held, &bound)?);
        }
    }
    Ok(())
}

/// An atlas landmark in the world frame (as `arm_builder::atlas` converts
/// it: world = (−y, z, −x) of the atlas's axes), in metres.
fn landmark(name: &str) -> Result<Vector3<f64>, Box<dyn Error>> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../models/atlas/bodyparts3d/landmarks.json"
    );
    let value: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(path)?)?;
    let entry = value["landmarks"]
        .as_array()
        .and_then(|all| all.iter().find(|e| e["landmark"] == name))
        .ok_or_else(|| format!("no landmark {name}"))?;
    let p: Vec<f64> = entry["release4_mesh_m"]
        .as_array()
        .ok_or("no position")?
        .iter()
        .filter_map(serde_json::Value::as_f64)
        .collect();
    let [x, y, z] = p[..] else {
        return Err(format!("landmark {name} is not a point").into());
    };
    Ok(Vector3::new(-y, z, -x))
}

#[test]
fn the_atlas_bodies_are_bound_where_their_attachments_are_measured() -> TestResult {
    // Tissue round 13. The lateral head of triceps arises above the radial
    // groove (gray1918; carlan2007: the radial nerve on the bone from 109 to
    // 171 mm above the lateral epicondyle); the fibre-span rule bound it
    // down to 58 mm above the epicondyles. Brachioradialis inserts on the
    // base of the styloid, 17 to 32 mm from its tip (koh2006, a lead;
    // gray1918); its far 15 mm of contact lay 3 to 16 mm from the tip.
    let tissue = TissueSurfaces::Atlas.definition()?;
    let epicondyles = 0.5 * (landmark("lateral_epicondyle")? + landmark("medial_epicondyle")?);
    let up = (landmark("humeral_head_centre")? - epicondyles).normalize();
    let tip = landmark("radial_styloid_tip")?;
    let along_radius = (landmark("radial_head_centre")? - tip).normalize();
    let vertices = |name: &str, end: &str| -> Result<Vec<Vector3<f64>>, Box<dyn Error>> {
        let muscle = tissue.muscle(name).ok_or("no muscle")?;
        let mesh = muscle.surface.mesh()?;
        let chosen = if end == "origin" {
            &muscle.origin
        } else {
            &muscle.insertion
        };
        Ok(chosen
            .vertices
            .iter()
            .map(|&v| mesh.vertices()[v as usize])
            .collect())
    };
    let lowest = vertices("triceps_lateral", "origin")?
        .iter()
        .map(|p| (p - epicondyles).dot(&up))
        .fold(f64::INFINITY, f64::min);
    assert!(
        lowest > 0.100,
        "the lateral head is bound {:.1} mm above the epicondyles, below the radial groove",
        lowest * 1e3
    );
    for p in vertices("brachioradialis", "insertion")? {
        let from_tip = (p - tip).dot(&along_radius);
        assert!(
            (0.017..=0.032).contains(&from_tip),
            "brachioradialis bound {:.1} mm from the styloid tip",
            from_tip * 1e3
        );
    }
    Ok(())
}

#[test]
#[ignore = "a diagnosis: builds the nine bodies on both surfaces, about a minute optimised"]
fn audit_the_bound_nodes_of_every_body() -> TestResult {
    let spacing = spacing()?;
    for surfaces in [TissueSurfaces::Atlas, TissueSurfaces::Volume] {
        println!(
            "\n## {surfaces:?} surfaces, {:.0} mm cubes\n",
            spacing * 1e3
        );
        audit(&surfaces.definition()?, spacing)?;
    }
    Ok(())
}
