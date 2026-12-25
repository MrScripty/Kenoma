//! A straight muscle with slanted fibres against its one-dimensional
//! muscle: the control for brachialis's missing pull (issue I50).
//!
//! The body is a block between a bone's face (`y = 0`) and a tendon sheet
//! facing it, its ends cut along the fibres, so that every fibre is
//! straight, runs at one angle from the bone to the sheet, and is as long
//! as every other. The sheet runs on past the belly and is held at its far
//! end, as a tendon. The line muscle of such a body is exact: fibres of the
//! one length and angle, their number the bone face's area across them.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

use std::error::Error;

use biomech::geometry::mesh::TriangleMesh;
use biomech::muscle::curves::{active_force_length, ForceVelocity, PassiveForceLength};
use biomech::tissue::belly::{BellyArchitecture, BellyFibre};
use biomech::tissue::extension::Aggregation;
use biomech::tissue::fibre::ToeLinearTendon;
use biomech::tissue::fibre_field::{FibreField, OriginCondition};
use biomech::tissue::lattice::{CellTissue, Lattice, LatticeSettings};
use biomech::tissue::solid::{equilibrium, Material, NewtonOptions, DEFAULT_MIN_FILL};
use biomech::tissue::sparse::Held;
use nalgebra::{Matrix3, Rotation3, Vector3};

/// The bone's face along the muscle, the belly's thickness, how far each
/// fibre runs along the muscle (15.9° to it, 87 mm long), and how far the
/// sheet runs on past the belly, in metres: brachialis's fibres to within
/// a millimetre of their optimal length (86 mm).
const FACE: f64 = 0.080;
const THICKNESS: f64 = 0.024;
const RUN: f64 = 0.084;
const TENDON: f64 = 0.012;
/// A tendon as long as brachialis's below the elbow's crease, and the axis it
/// is carried round: as far short of the tendon's end as brachialis's
/// insertion lies beyond the elbow's axis (35 mm), and as far behind the
/// tendon as a straight elbow holds it (15 mm, constructed).
const LONG_TENDON: f64 = 0.044;
const AXIS_BACK: f64 = 0.035;
const AXIS_BEHIND: f64 = 0.015;
/// Specific tension, ground substance and tendon as in the arm
/// (`models/arm/tissue.json`).
const TENSION: f64 = 5.87e5;
const SHEAR: f64 = 5230.0;
const BULK: f64 = 1.0e8;

#[derive(Clone, Copy, Debug)]
struct Case {
    name: &'static str,
    spacing: f64,
    /// Width of the muscle and thickness of its sheet, in metres.
    width: f64,
    sheet: f64,
    sheet_shear: f64,
    /// The sheet held everywhere (a rigid plate).
    plate: bool,
    /// The two sides held flat (the muscle cannot widen).
    sides: bool,
    /// How far the tendon's end is moved towards the origin along the
    /// muscle, relaxed, before the muscle is activated, in metres.
    shortened: f64,
    /// How far the sheet runs on past the belly, in metres.
    tendon: f64,
    /// Angle the tendon's end is carried round the axis, relaxed, before
    /// the muscle is activated, in degrees.
    bend: f64,
    /// The fibres from the fibre field, as the arm's are, with the sheet
    /// reaching this far up the belly from its far end, in metres; `None`
    /// for the straight fibres onto the whole sheet.
    reach: Option<(f64, OriginCondition)>,
    /// Normalised fibre length as built.
    built: f64,
}

/// The block's surface: its outline in the plane of the fibres, run across
/// the width.
fn block(case: &Case) -> Result<TriangleMesh, Box<dyn Error>> {
    let top = THICKNESS + case.sheet;
    let end = FACE + RUN + case.tendon;
    let outline = [
        (0.0, 0.0),
        (FACE, 0.0),
        (FACE + RUN, THICKNESS),
        (end, THICKNESS),
        (end, top),
        (RUN, top),
        (RUN, THICKNESS),
    ];
    let n = outline.len() as u32;
    let mut vertices = Vec::new();
    for z in [0.0, case.width] {
        vertices.extend(outline.iter().map(|&(x, y)| Vector3::new(x, y, z)));
    }
    let mut triangles = Vec::new();
    for [a, b, c] in [[0, 1, 2], [0, 2, 6], [4, 5, 6], [4, 6, 2], [4, 2, 3]] {
        triangles.push([a, c, b]);
        triangles.push([a + n, b + n, c + n]);
    }
    for i in 0..n {
        let j = (i + 1) % n;
        triangles.push([i, j, j + n]);
        triangles.push([i, j + n, i + n]);
    }
    Ok(TriangleMesh::new(vertices, triangles)?)
}

/// The body's pull over its line muscle's at `activation`, and its fibres'
/// stretch (tenth, half and nine tenths of the belly's tissue).
fn measure(case: &Case, activation: f64) -> Result<(f64, [f64; 3]), Box<dyn Error>> {
    let mesh = block(case)?;
    let lattice = Lattice::from_surface(&mesh, &LatticeSettings::exact(case.spacing))?;
    let h = case.spacing;
    let length = RUN.hypot(THICKNESS);
    let (cosine, sine) = (RUN / length, THICKNESS / length);
    let fibre = Vector3::new(cosine, sine, 0.0);
    let architecture = BellyArchitecture {
        peak_force: TENSION,
        optimal_fibre_length: length / case.built,
        pennation_at_optimal: 0.0,
        reference_norm_length: case.built,
        belly_length: length,
        passive: PassiveForceLength::DE_GROOTE_2016,
        max_shortening_velocity: 10.0,
        force_velocity: ForceVelocity::DE_GROOTE_2016,
    };
    let law = architecture.fibre(1.0)?;
    let tendon_law = || Material {
        shear_modulus: case.sheet_shear,
        bulk_modulus: BULK,
        fibre_law: Some(Box::new(ToeLinearTendon {
            modulus: 7.856e8,
            toe_strain: 0.02617,
            toe_shape: 4.511,
            reference_norm_length: 1.0,
        })),
    };
    // The sheet's cubes: those above the belly, as far up it as it reaches.
    let up_to = case.reach.map_or(RUN, |(reach, _)| FACE + RUN - reach);
    let sheet = |cell: usize| {
        let corner = lattice.cell_corner(cell);
        (corner.y + 0.5 * h > THICKNESS && corner.x + 0.5 * h > up_to)
            || corner.x > FACE + RUN - 1e-9
    };
    let bone = lattice.nodes_where(|p| p.y < 1e-9 && p.x < FACE + 1e-9);
    // Each muscle cube's direction and law: the same straight fibre in
    // every cube, or the fibre field's.
    let (directions, laws): (Vec<Vector3<f64>>, Vec<BellyFibre>) = match case.reach {
        None => vec![(fibre, law); lattice.cells().len()]
            .into_iter()
            .unzip(),
        Some((_, condition)) => {
            let mut onto: Vec<usize> = (0..lattice.cells().len())
                .filter(|&cell| sheet(cell))
                .flat_map(|cell| lattice.cells()[cell].nodes)
                .filter(|node| !bone.contains(node))
                .collect();
            onto.sort_unstable();
            onto.dedup();
            let along = vec![Vector3::x(); lattice.cells().len()];
            // The conduction along the muscle that gives the median fibre
            // the straight fibres' length, as the arm's bodies find it.
            let solve = |ratio: f64| -> Result<_, Box<dyn Error>> {
                let field = FibreField::solve_from(
                    &lattice,
                    &bone,
                    &onto,
                    DEFAULT_MIN_FILL,
                    &along,
                    ratio,
                    condition,
                )?;
                let stations = field.stations(&lattice, 24)?;
                let paths: Vec<f64> = field
                    .line_lengths(&lattice, &stations, 0.0, 1.0)
                    .into_iter()
                    .map(|path| path.max(h))
                    .collect();
                let mut belly: Vec<f64> = (0..paths.len())
                    .filter(|&cell| !sheet(cell))
                    .map(|cell| paths[cell])
                    .collect();
                belly.sort_by(f64::total_cmp);
                Ok((field, paths, belly[belly.len() / 2]))
            };
            let (mut low, mut high) = (0.0, 1000.0_f64.ln());
            for _ in 0..8 {
                let middle: f64 = 0.5 * (low + high);
                if solve(middle.exp())?.2 < length {
                    low = middle;
                } else {
                    high = middle;
                }
            }
            let (field, paths, median) = solve(high.exp())?;
            println!(
                "  ({}: conduction {:.0} times, median path {:.0} mm)",
                case.name,
                high.exp(),
                median * 1e3
            );
            let force = TENSION * FACE * case.width * sine;
            let laws = field
                .bundle_areas(&lattice)
                .iter()
                .zip(&paths)
                .map(|(&area, &path)| {
                    BellyArchitecture {
                        peak_force: force,
                        belly_length: path,
                        ..architecture
                    }
                    .fibre(if area.is_finite() { area } else { 1.0 })
                })
                .collect::<Result<Vec<_>, _>>()?;
            (field.directions().to_vec(), laws)
        }
    };
    let mut materials = vec![tendon_law()];
    materials.extend(laws.iter().map(|law| Material {
        shear_modulus: SHEAR,
        bulk_modulus: BULK,
        fibre_law: Some(Box::new(*law)),
    }));
    let solid = lattice.solid(materials, |cell| CellTissue {
        material: if sheet(cell) { 0 } else { cell + 1 },
        fibre: if sheet(cell) {
            Vector3::x()
        } else {
            directions[cell]
        },
        activation_group: 0,
    })?;
    let end = FACE + RUN + case.tendon;
    let tendon = lattice.nodes_where(|p| {
        p.x > end - 1e-9 || (case.plate && p.y > THICKNESS - 1e-9 && p.x > RUN - 1e-9)
    });
    let ends: Vec<usize> = bone.iter().chain(&tendon).copied().collect();
    let sides = if case.sides {
        lattice.nodes_where(|p| p.z < 1e-9 || p.z > case.width - 1e-9)
    } else {
        Vec::new()
    };
    let untied: Vec<usize> = ends.iter().chain(&sides).copied().collect();
    let aggregation = Aggregation::of(&lattice, &untied)?;
    let solid = solid
        .with_extension(aggregation.extension.clone())?
        .with_aggregates(&aggregation.roots)?;
    let mut x = solid.reference().to_vec();
    let mut held: Vec<Held> = vec![[false; 3]; x.len()];
    for node in sides {
        held[node][2] = true;
    }
    for &node in &ends {
        held[node] = [true; 3];
    }
    let loads = vec![Vector3::zeros(); x.len()];
    // First the relaxed muscle is shortened, a millimetre or so at a time,
    // then it is activated.
    let relaxed = 0.01;
    let moves = (case.shortened / 1e-3).ceil().max(case.bend.ceil()) as u32;
    let axis = Vector3::new(
        end - AXIS_BACK,
        THICKNESS + 0.5 * case.sheet - AXIS_BEHIND,
        0.0,
    );
    // Where the end's point `p` is at the share `share` of the movement.
    let moved = |p: &Vector3<f64>, share: f64| {
        let turn = Rotation3::from_axis_angle(&Vector3::z_axis(), (share * case.bend).to_radians());
        axis + turn * (p - axis) - Vector3::x() * (share * case.shortened)
    };
    let steps = 12;
    for step in 1..=moves + steps {
        let now = if step <= moves {
            for &node in &tendon {
                x[node] = moved(&solid.reference()[node], f64::from(step) / f64::from(moves));
            }
            relaxed
        } else {
            relaxed + (activation - relaxed) * f64::from(step - moves) / f64::from(steps)
        };
        let report = equilibrium(
            &solid,
            &mut x,
            &held,
            &loads,
            &[now],
            &NewtonOptions {
                force_tolerance: 1e-2,
                max_iterations: 400,
                linear_tolerance: 1e-10,
                max_linear_iterations: 20_000,
            },
        )?;
        if !report.converged {
            return Err(format!("no balance at step {step}, {now:.3} active: {report:?}").into());
        }
    }
    let mut state = solid.assemble(&x, &[activation], None)?;
    solid.carry(&mut state.gradient);
    // The pull along the straight line from the bone face's centre to the
    // tendon's end (along the muscle where it is not bent).
    let from = Vector3::new(0.5 * FACE, 0.0, 0.0);
    let tip = Vector3::new(end, THICKNESS + 0.5 * case.sheet, 0.0);
    let to = moved(&tip, 1.0);
    let direction = if case.bend > 0.0 {
        (to - from).normalize()
    } else {
        Vector3::x()
    };
    let pull: f64 = tendon
        .iter()
        .map(|&node| state.gradient[node].dot(&direction))
        .sum();
    // The line muscle: the belly's thickness constant, the tendon rigid.
    let run = if case.bend > 0.0 {
        RUN - ((tip - from).norm() - (to - from).norm())
    } else {
        RUN - case.shortened
    };
    let short = run.hypot(THICKNESS);
    let norm = case.built * short / length;
    let line = (activation * active_force_length(norm).0
        + PassiveForceLength::DE_GROOTE_2016.value(norm).0)
        * TENSION
        * FACE
        * case.width
        * sine
        * run
        / short;
    let mut stretches: Vec<(f64, f64)> = Vec::new();
    for (index, cell) in lattice.cells().iter().enumerate() {
        if sheet(index) {
            continue;
        }
        let mut f = Matrix3::zeros();
        for (corner, &node) in cell.nodes.iter().enumerate() {
            let sign = |axis: usize| if corner >> axis & 1 == 1 { 0.25 } else { -0.25 };
            f += x[node] * Vector3::new(sign(0), sign(1), sign(2)).transpose() / h;
        }
        stretches.push(((f * directions[index]).norm(), cell.fill));
    }
    stretches.sort_by(|a, b| a.0.total_cmp(&b.0));
    let total: f64 = stretches.iter().map(|s| s.1).sum();
    let at = |share: f64| {
        let mut sum = 0.0;
        stretches
            .iter()
            .find(|s| {
                sum += s.1;
                sum >= share * total
            })
            .map_or(f64::NAN, |s| s.0)
    };
    Ok((pull / line, [at(0.1), at(0.5), at(0.9)]))
}

/// The table of the control. Run with
/// `cargo test --release -p biomech --test tissue_pennate -- --ignored --nocapture`
/// (`PENNATE_SPACINGS`, millimetres separated by commas; `PENNATE_CASES`,
/// part of the names of the cases to run).
///
/// Measured (body over line, 0.59 active, 24 December 2026), 8 and 4 mm: a
/// rigid plate for the sheet 0.94, 0.87; the sheet 0.83, 0.87; built at 1.2
/// of optimal length and not moved 0.97, 1.01; the same shortened by 26 mm,
/// as brachialis is from its built shape to a right angle, 0.74, 0.87
/// (0.89 on 2 mm). With the tendon bent, the fibres from the field and a
/// sheet over part of the belly (`PENNATE_CASES=feature`): 0.64 to 0.76 and
/// 0.80 to 0.85.
/// Brachialis itself gives 0.44 and 0.62 there.
#[test]
#[ignore = "a measurement that takes minutes"]
fn measure_a_slanted_muscle_against_its_line() -> Result<(), Box<dyn Error>> {
    let spacings: Vec<f64> = std::env::var("PENNATE_SPACINGS")
        .unwrap_or_else(|_| "8,4".into())
        .split(',')
        .map(str::parse)
        .collect::<Result<_, _>>()?;
    let chosen = std::env::var("PENNATE_CASES").unwrap_or_default();
    let base = Case {
        name: "",
        spacing: 0.0,
        width: 0.032,
        sheet: 0.004,
        sheet_shear: 5.0e4,
        plate: false,
        sides: false,
        shortened: 0.0,
        tendon: TENDON,
        bend: 0.0,
        reach: None,
        built: 1.0,
    };
    let cases = [
        Case {
            name: "rigid plate, sides held",
            plate: true,
            sides: true,
            ..base
        },
        Case {
            name: "rigid plate, sides free",
            plate: true,
            ..base
        },
        Case {
            name: "sheet, sides held",
            sides: true,
            ..base
        },
        Case {
            name: "sheet, sides free",
            ..base
        },
        Case {
            name: "sheet, stiff in shear, sides held",
            sheet_shear: 1.72e6,
            sides: true,
            ..base
        },
        Case {
            name: "sheet, stiff in shear, sides free",
            sheet_shear: 1.72e6,
            ..base
        },
        Case {
            name: "built at 1.2, not moved",
            built: 1.2,
            ..base
        },
        Case {
            name: "built at 1.2, shortened 9 mm",
            built: 1.2,
            shortened: 0.009,
            ..base
        },
        Case {
            name: "built at 1.2, shortened 18 mm",
            built: 1.2,
            shortened: 0.018,
            ..base
        },
        Case {
            name: "built at 1.2, shortened 26 mm",
            built: 1.2,
            shortened: 0.026,
            ..base
        },
        Case {
            name: "the same 26 mm, stiff in shear",
            built: 1.2,
            shortened: 0.026,
            sheet_shear: 1.72e6,
            ..base
        },
        Case {
            name: "the same 26 mm, rigid plate",
            built: 1.2,
            shortened: 0.026,
            plate: true,
            ..base
        },
        Case {
            name: "feature: long tendon, shortened 26 mm",
            built: 1.2,
            tendon: LONG_TENDON,
            shortened: 0.026,
            ..base
        },
        Case {
            name: "feature: long tendon, bent 65 degrees",
            built: 1.2,
            tendon: LONG_TENDON,
            bend: 65.0,
            ..base
        },
        Case {
            name: "feature: field onto the whole sheet, potential, shortened 26 mm",
            built: 1.2,
            reach: Some((FACE, OriginCondition::Potential)),
            shortened: 0.026,
            ..base
        },
        Case {
            name: "feature: field onto the whole sheet, inflow, shortened 26 mm",
            built: 1.2,
            reach: Some((FACE, OriginCondition::Inflow)),
            shortened: 0.026,
            ..base
        },
        Case {
            name: "feature: field onto the half sheet, potential, shortened 26 mm",
            built: 1.2,
            reach: Some((0.040, OriginCondition::Potential)),
            shortened: 0.026,
            ..base
        },
        Case {
            name: "feature: field onto the half sheet, inflow, shortened 26 mm",
            built: 1.2,
            reach: Some((0.040, OriginCondition::Inflow)),
            shortened: 0.026,
            ..base
        },
        Case {
            name: "feature: field onto the half sheet, potential, long tendon bent",
            built: 1.2,
            reach: Some((0.040, OriginCondition::Potential)),
            tendon: LONG_TENDON,
            bend: 65.0,
            ..base
        },
        Case {
            name: "feature: field onto the half sheet, inflow, long tendon bent",
            built: 1.2,
            reach: Some((0.040, OriginCondition::Inflow)),
            tendon: LONG_TENDON,
            bend: 65.0,
            ..base
        },
        Case {
            name: "feature: the same, inflow, stiff in shear",
            built: 1.2,
            reach: Some((0.040, OriginCondition::Inflow)),
            tendon: LONG_TENDON,
            bend: 65.0,
            sheet_shear: 1.72e6,
            ..base
        },
        Case {
            name: "built at 0.87, not moved",
            built: 0.866,
            ..base
        },
    ];
    println!("| case | cubes | activation | body over line | fibre stretch 10/50/90 % |");
    println!("|---|---|---|---|---|");
    for spacing in spacings {
        for case in cases.into_iter().filter(|case| case.name.contains(&chosen)) {
            let case = Case {
                spacing: spacing * 1e-3,
                ..case
            };
            for activation in [0.5916] {
                match measure(&case, activation) {
                    Ok((ratio, [a, b, c])) => println!(
                        "| {} | {spacing} mm | {activation} | {ratio:.3} | {a:.2} {b:.2} {c:.2} |",
                        case.name
                    ),
                    Err(error) => {
                        println!("| {} | {spacing} mm | {activation} | {error} |", case.name)
                    }
                }
            }
        }
    }
    Ok(())
}

#[test]
fn a_slanted_muscle_held_where_it_was_built_pulls_nearly_as_its_line() -> Result<(), Box<dyn Error>>
{
    // Built at 1.2 of optimal length and not moved: within 5 % of the line
    // muscle on 4 mm cubes (1.009 when written).
    let case = Case {
        name: "built at 1.2, not moved",
        spacing: 0.004,
        width: 0.032,
        sheet: 0.004,
        sheet_shear: 5.0e4,
        plate: false,
        sides: false,
        shortened: 0.0,
        tendon: TENDON,
        bend: 0.0,
        reach: None,
        built: 1.2,
    };
    let (ratio, _) = measure(&case, 0.5916)?;
    assert!((ratio - 1.0).abs() < 0.05, "body over line {ratio}");
    Ok(())
}
