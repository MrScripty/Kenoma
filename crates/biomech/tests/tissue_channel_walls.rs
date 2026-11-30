//! The traction recovered on a channel's wall, against a closed form
//! (neurovascular round 2, vessels round 5:
//! `docs/plans/accurate-arm-baseline/reports/neurovascular-volume-2.md`).
//!
//! **The case.** A thick tube of the muscles' ground substance (shear
//! modulus 5,230 Pa, `eby2015`; bulk modulus 1e8 Pa,
//! `models/arm/tissue-spec.toml`), a channel of radius `a` = 3.5 mm through
//! a body of radius `b` = 12 mm, 6 mm long, its ends held along the axis
//! (plane strain), the channel's wall pressed by a pressure `p` (a vein
//! pushing on it) and the outside free. By Lamé's solution the normal
//! traction is `p` on the channel's wall and nil on the outside, at every
//! point (any material, so long as it is homogeneous and the strain small:
//! `p` is 100 Pa, about 2 % of the shear modulus). The tube is built as the
//! arm's bodies are: laid over a lattice from its surface (the channel's
//! wall cuts the cubes, as the veins' channels cut the arm's), each cube's
//! energy over the tissue it holds, the outer nodes tied to the whole cubes
//! beside them, and the pressure put on the wall's faces as forces on the
//! nodes of their corners' cubes (what the veins' channel term gives at a
//! fixed pressure, `biomech::tissue::coupled::WallChannel`).
//!
//! **What is measured.** The normal traction recovered at the faces of each
//! surface, from the nodal stress of `biomech::tissue::stress` (patch
//! recovery with the extended pressure patch, the default, and plain
//! averages, for comparison), as the cubes shrink: the area-weighted root
//! mean square of its error (against `p` on the wall, nil outside) over
//! `p`, and of the error's two parts, the pressure (the bricks' volume law)
//! and the deviator's normal part.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

use std::error::Error;
use std::f64::consts::PI;

use biomech::geometry::mesh::TriangleMesh;
use biomech::tissue::extension::Aggregation;
use biomech::tissue::lattice::{CellTissue, Lattice, LatticeSettings};
use biomech::tissue::solid::{equilibrium, Material, NewtonOptions};
use biomech::tissue::stress::{self, PressureRecovery, Recovery, RecoveryMethod};
use nalgebra::{Matrix3, Vector3};

type TestResult = Result<(), Box<dyn Error>>;

const SHEAR: f64 = 5230.0;
const BULK: f64 = 1.0e8;
const INNER: f64 = 0.0035;
const OUTER: f64 = 0.012;
const LENGTH: f64 = 0.006;
const PRESSURE: f64 = 100.0;
const SEGMENTS: usize = 96;
const LAYERS: usize = 12;

/// The tube's closed surface: the outside and the channel's wall (wound
/// inward), joined by annular ends.
fn tube() -> Result<TriangleMesh, Box<dyn Error>> {
    let mut vertices = Vec::new();
    // outer rings, then inner rings, each LAYERS + 1 rings of SEGMENTS
    for radius in [OUTER, INNER] {
        for layer in 0..=LAYERS {
            let z = LENGTH * layer as f64 / LAYERS as f64;
            for s in 0..SEGMENTS {
                let phi = 2.0 * PI * s as f64 / SEGMENTS as f64;
                vertices.push(Vector3::new(radius * phi.cos(), radius * phi.sin(), z));
            }
        }
    }
    let ring = SEGMENTS * (LAYERS + 1);
    let at = |side: usize, layer: usize, s: usize| {
        (side * ring + layer * SEGMENTS + s % SEGMENTS) as u32
    };
    let mut triangles = Vec::new();
    for layer in 0..LAYERS {
        for s in 0..SEGMENTS {
            // outside, normals out
            triangles.push([
                at(0, layer, s),
                at(0, layer, s + 1),
                at(0, layer + 1, s + 1),
            ]);
            triangles.push([
                at(0, layer, s),
                at(0, layer + 1, s + 1),
                at(0, layer + 1, s),
            ]);
            // the channel's wall, normals toward the axis
            triangles.push([
                at(1, layer, s),
                at(1, layer + 1, s + 1),
                at(1, layer, s + 1),
            ]);
            triangles.push([
                at(1, layer, s),
                at(1, layer + 1, s),
                at(1, layer + 1, s + 1),
            ]);
        }
    }
    for s in 0..SEGMENTS {
        // the end at z = 0, normal −z; at z = LENGTH, +z
        triangles.push([at(0, 0, s), at(1, 0, s + 1), at(0, 0, s + 1)]);
        triangles.push([at(0, 0, s), at(1, 0, s), at(1, 0, s + 1)]);
        triangles.push([at(0, LAYERS, s), at(0, LAYERS, s + 1), at(1, LAYERS, s + 1)]);
        triangles.push([at(0, LAYERS, s), at(1, LAYERS, s + 1), at(1, LAYERS, s)]);
    }
    let mesh = TriangleMesh::new(vertices, triangles)?;
    let expected = PI * (OUTER * OUTER - INNER * INNER) * LENGTH;
    let volume = mesh.signed_volume();
    if (volume - expected).abs() > 0.01 * expected {
        return Err(format!("the tube's volume {volume} against {expected}").into());
    }
    Ok(mesh)
}

/// How the outer nodes of the cut cubes are treated.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Nodes {
    /// Free, as unknowns.
    Free,
    /// Tied to the whole cubes beside them, each cube with its own volume
    /// law (the arm's bodies until lane S1).
    Tied,
    /// Tied, with one volume law per aggregate
    /// (`Solid::with_aggregates`, lane S1 after R34a).
    Aggregated,
}

impl Nodes {
    fn label(self) -> &'static str {
        match self {
            Self::Free => "free",
            Self::Tied => "tied",
            Self::Aggregated => "tied, one volume law per aggregate",
        }
    }
}

/// What one lattice gives beside the recoveries' errors.
#[derive(Clone, Copy, Debug, Default)]
struct Readings {
    /// The stress along the channel's wall, around it (Lamé's hoop
    /// stress), by the default recovery: rms of its error over `PRESSURE`,
    /// as recovered and with the wall's known normal traction imposed
    /// (`stress::with_known_normal_traction`).
    hoop: [f64; 2],
    /// The ties' reactions on the tied nodes on the channel's side of the
    /// tube, rms, as a traction (force over the cube's face) over
    /// `PRESSURE`; nil without ties.
    reactions: f64,
    /// Newton iterations of the balance.
    iterations: usize,
}

/// The errors of one recovery on one lattice, over `PRESSURE`.
#[derive(Clone, Copy, Debug, Default)]
struct Errors {
    /// On the channel's wall: rms of the traction less `p`, and of its
    /// pressure and deviator parts' errors.
    wall: [f64; 3],
    /// On the outside: rms of the traction, and of its two parts.
    outside: [f64; 3],
}

/// The tube on cubes of edge `spacing`, the channel's wall pressed (else the
/// outside), the outer nodes as `ties` says: the recovered tractions'
/// errors by each recovery (patch with the extended pressure, the default;
/// plain averages; the patch without the Gauss points of cubes less than
/// half tissue), the number of nodes, and the hoop stress's errors and the
/// ties' reactions.
fn on_cubes(
    spacing: f64,
    pressed_wall: bool,
    ties: Nodes,
) -> Result<(Vec<Errors>, usize, Readings), Box<dyn Error>> {
    let mesh = tube()?;
    let lattice = Lattice::from_surface(&mesh, &LatticeSettings::with_spacing(spacing))?;
    let solid = lattice
        .solid(
            vec![Material {
                shear_modulus: SHEAR,
                bulk_modulus: BULK,
                fibre_law: None,
            }],
            |_| CellTissue {
                material: 0,
                fibre: Vector3::z(),
                activation_group: 0,
            },
        )?
        .with_point_shares(lattice.material_shares(&mesh)?)?;
    // Held: each end along the axis (plane strain), and the planes x = 0
    // and y = 0 across themselves (symmetry, which holds the tube still).
    let tolerance = 1e-9;
    let nodes = lattice.nodes();
    let mut held = vec![[false; 3]; nodes.len()];
    for (node, x) in nodes.iter().enumerate() {
        if x.z.abs() < tolerance || (x.z - LENGTH).abs() < tolerance {
            held[node][2] = true;
        }
        if x.x.abs() < tolerance {
            held[node][0] = true;
        }
        if x.y.abs() < tolerance {
            held[node][1] = true;
        }
    }
    let bound: Vec<usize> = (0..nodes.len())
        .filter(|&n| held[n].iter().any(|h| *h))
        .collect();
    let solid = match ties {
        Nodes::Free => solid,
        Nodes::Tied => solid.with_extension(Aggregation::of(&lattice, &bound)?.extension)?,
        Nodes::Aggregated => {
            let aggregation = Aggregation::of(&lattice, &bound)?;
            solid
                .with_extension(aggregation.extension)?
                .with_aggregates(&aggregation.roots)?
        }
    };
    // The pressure on the channel's wall as forces on the nodes of its
    // faces' corners' cubes: −p a n a face (n into the channel).
    let surface = lattice.embed_surface(&mesh)?;
    let mut loads = vec![Vector3::zeros(); nodes.len()];
    let wall = |index: usize| {
        let [a, b, c] = mesh.triangle(index);
        let centre = (a + b + c) / 3.0;
        let normal = (b - a).cross(&(c - a));
        let radial = centre.x.hypot(centre.y);
        let side = normal.z.abs() < 0.5 * normal.norm();
        (
            side && radial < 0.5 * (INNER + OUTER),
            side && radial > 0.5 * (INNER + OUTER),
        )
    };
    for (index, corners) in mesh.triangles().iter().enumerate() {
        let (on_wall, outside) = wall(index);
        if !(if pressed_wall { on_wall } else { outside }) {
            continue;
        }
        let [a, b, c] = mesh.triangle(index);
        let force = -(b - a).cross(&(c - a)) * (0.5 * PRESSURE);
        for &corner in corners {
            let point = &surface.points[corner as usize];
            let cell = &lattice.cells()[point.cell];
            for (&node, w) in cell.nodes.iter().zip(point.weights()) {
                loads[node] += force * (w / 3.0);
            }
        }
    }
    let mut x = nodes.to_vec();
    let report = equilibrium(
        &solid,
        &mut x,
        &held,
        &loads,
        &[0.0],
        &NewtonOptions {
            // the wall's whole load is about 13 mN; this is 1e-7 of it
            force_tolerance: 1e-9,
            max_iterations: 50,
            linear_tolerance: 1e-12,
            max_linear_iterations: 200_000,
        },
    )?;
    if !report.converged {
        return Err(format!("{spacing} m: no balance ({} N left)", report.residual).into());
    }
    // The ties' reactions: what the balance leaves on each tied node, the
    // force the tie exerts to hold it on its root's map (R34a, section 2.1).
    let mut readings = Readings {
        iterations: report.iterations,
        ..Readings::default()
    };
    if let Some(extension) = solid.extension() {
        let full = solid.assemble(&x, &[0.0], None)?.gradient;
        let (mut sum, mut count) = (0.0, 0usize);
        for entry in extension.tied() {
            let at = nodes[entry.node];
            if at.x.hypot(at.y) > 0.5 * (INNER + OUTER) {
                continue;
            }
            let reaction = full[entry.node] - loads[entry.node];
            sum += (reaction.norm() / (spacing * spacing * PRESSURE)).powi(2);
            count += 1;
        }
        readings.reactions = (sum / count.max(1) as f64).sqrt();
    }
    let sampled = stress::sample(&solid, &x, &[0.0], None)?;
    let recoveries = [
        Recovery::new(&solid)?,
        Recovery::with(
            &solid,
            RecoveryMethod::Average,
            stress::DEFAULT_TISSUE_FLOOR,
        )?
        .with_pressure(PressureRecovery::Average),
        Recovery::with(&solid, RecoveryMethod::Patch, 0.5)?
            .with_pressure(PressureRecovery::Extended),
    ];
    let positions = lattice.surface_positions(&surface, &x)?;
    // Lamé's stress along the channel's wall: p (a² + b²)/(b² − a²) with the
    // wall pressed, −2 p b²/(b² − a²) with the outside pressed.
    let (a2, b2) = (INNER * INNER, OUTER * OUTER);
    let exact_hoop = if pressed_wall {
        PRESSURE * (a2 + b2) / (b2 - a2)
    } else {
        -2.0 * PRESSURE * b2 / (b2 - a2)
    };
    let mut out = Vec::new();
    let mut hoop_sums = [0.0; 2];
    let mut hoop_area = 0.0;
    for (which, recovery) in recoveries.iter().enumerate() {
        let nodal = recovery.recover(&sampled)?;
        let mut sums = [[0.0; 3]; 2];
        let mut areas = [0.0; 2];
        for (index, corners) in mesh.triangles().iter().enumerate() {
            let (on_wall, outside) = wall(index);
            if !(on_wall || outside) {
                continue;
            }
            let p = corners.map(|c| positions[c as usize]);
            let cross = (p[1] - p[0]).cross(&(p[2] - p[0]));
            let area = 0.5 * cross.norm();
            let n = cross / cross.norm();
            let mut sigma = Matrix3::zeros();
            for &corner in corners {
                let point = &surface.points[corner as usize];
                let cell = &lattice.cells()[point.cell];
                for (&node, w) in cell.nodes.iter().zip(point.weights()) {
                    sigma += nodal.cauchy[node] * (w / 3.0);
                }
            }
            let traction = -(n.transpose() * sigma * n)[(0, 0)];
            let pressure = -sigma.trace() / 3.0;
            if which == 0 && on_wall {
                let around = n.cross(&Vector3::z()).normalize();
                let pressing = if pressed_wall { PRESSURE } else { 0.0 };
                let imposed = stress::with_known_normal_traction(&sigma, &n, pressing)
                    .ok_or("a wall face without a normal")?;
                let along = |m: &Matrix3<f64>| around.dot(&(m * around));
                hoop_sums[0] += (along(&sigma) - exact_hoop).powi(2) * area;
                hoop_sums[1] += (along(&imposed.cauchy) - exact_hoop).powi(2) * area;
                hoop_area += area;
            }
            // Lamé (incompressible, plane strain): the traction p on the
            // pressed surface and nil on the other. The stress's constant
            // part is A = p a²/(b² − a²) with the wall pressed (hoop
            // tension) and A = −p b²/(b² − a²) with the outside pressed, and
            // the pressure (positive in compression) is −A everywhere:
            // −p a²/(b² − a²) and +p b²/(b² − a²). Until 2026-11-28 the wall
            // pressed case printed +p a²/(b² − a²), which moved only its
            // printed pressure and deviator parts, not the totals asserted
            // below (`reports/r34a-traction-recovery.md`, section 1).
            let exact_pressure = if pressed_wall {
                -PRESSURE * a2 / (b2 - a2)
            } else {
                PRESSURE * b2 / (b2 - a2)
            };
            let side = if on_wall { 0 } else { 1 };
            let exact = if on_wall == pressed_wall {
                PRESSURE
            } else {
                0.0
            };
            let errors = [
                traction - exact,
                pressure - exact_pressure,
                (traction - pressure) - (exact - exact_pressure),
            ];
            for (sum, e) in sums[side].iter_mut().zip(errors) {
                *sum += e * e * area;
            }
            areas[side] += area;
        }
        let rms = |side: usize| sums[side].map(|s| (s / areas[side]).sqrt() / PRESSURE);
        out.push(Errors {
            wall: rms(0),
            outside: rms(1),
        });
    }
    readings.hoop = hoop_sums.map(|s| (s / hoop_area).sqrt() / PRESSURE);
    Ok((out, nodes.len(), readings))
}

/// Printed: the recovered traction's error on a free surface and on a
/// pressed one as the cubes shrink, by recovery, with the channel's wall
/// pressed (a vein pushing on it) and with the outside pressed (the
/// channel's wall free, as the veins' walls are while their channels have
/// room), the outer nodes tied as the arm's are, tied with one volume law
/// per aggregate (lane S1), and untied; with the stress along the
/// channel's wall (recovered, and with the wall's known normal traction
/// imposed), the ties' reactions and the Newton iterations.
///
/// Asserted, for the free channel wall and the default recovery:
/// - untied, its error falls with every refinement from 2 mm cubes and is
///   under a fifth of the load on 0.75 mm;
/// - tied with a volume law per cube, it is more than twice that there:
///   the cube-wise volume law on tied nodes spoils the pressure (R34a,
///   sections 1 and 2.2);
/// - tied with one volume law per aggregate, R34a's acceptance (section 6,
///   step 3; the untied bars, not loosened): the error falls with every
///   refinement from 2 mm and is under a fifth of the load on 0.75 mm, its
///   pressure part falls from 1.5 mm on, and the ties' reactions are smaller
///   than with a law per cube on every lattice from 1.5 mm;
/// - tied either way, the stress along the wall read with the wall's known
///   normal traction imposed falls with every refinement from 2 mm (R34a,
///   section 6 step 4).
///
/// With the outside pressed and the wall free (2026-11-29, lane S1, the
/// default recovery; traction | pressure part | deviator part, over p):
/// tied 0.586 | 0.044 | 0.546 on 2 mm cubes and 0.357 | 0.234 | 0.137 on
/// 0.75 mm; untied 0.582 | 0.038 | 0.545 and 0.146 | 0.015 | 0.132. With the
/// wall pressed (the exact pressure's sign corrected on 2026-11-28): tied
/// 0.588 | 0.046 | 0.545 and 0.355 | 0.236 | 0.132; untied 0.583 | 0.040 |
/// 0.543 and 0.151 | 0.030 | 0.123. The aggregated rows are in
/// `reports/tissue-s1-stress.md`.
#[test]
#[ignore = "a measurement of a minute"]
fn measure_the_traction_on_a_channels_wall_as_the_cubes_shrink() -> TestResult {
    let default = [0.003, 0.002, 0.0015, 0.001, 0.00075];
    // `TUBE_CUBES=0.0005,...` (metres) prints other lattices and asserts
    // nothing.
    let spacings: Vec<f64> = match std::env::var("TUBE_CUBES") {
        Ok(text) => text.split(',').map(str::parse).collect::<Result<_, _>>()?,
        Err(_) => default.to_vec(),
    };
    let variants = [Nodes::Tied, Nodes::Aggregated, Nodes::Free];
    // For the free wall, per variant and lattice: the traction's error and
    // its pressure part, the hoop stress's error imposed, the reactions.
    let mut free_wall: Vec<Vec<(Errors, Readings)>> = vec![Vec::new(); variants.len()];
    for (slot, ties) in variants.into_iter().enumerate() {
        for pressed_wall in [true, false] {
            println!(
                "\na tube of ground substance, channel {} mm, outside {} mm, {} mm long, the {} \
                 pressed by {PRESSURE} Pa, the outer nodes {}; errors over p (rms: traction | \
                 its pressure part | its deviator part)",
                2e3 * INNER,
                2e3 * OUTER,
                1e3 * LENGTH,
                if pressed_wall {
                    "channel's wall"
                } else {
                    "outside"
                },
                ties.label()
            );
            println!(
                "cube (mm) | nodes | wall, patch | outside, patch | wall, averages | outside, \
                 averages | wall, patch without half-empty cubes' points | outside, the same | \
                 along the wall: recovered, traction imposed | tie reactions | iterations"
            );
            for &spacing in &spacings {
                let (errors, nodes, readings) = on_cubes(spacing, pressed_wall, ties)?;
                let show = |e: [f64; 3]| format!("{:.3} | {:.3} | {:.3}", e[0], e[1], e[2]);
                println!(
                    "{:5.2} | {nodes:6} | {} | {} | {} | {} | {} | {} | {:.3} | {:.3} | {:.3} | {}",
                    spacing * 1e3,
                    show(errors[0].wall),
                    show(errors[0].outside),
                    show(errors[1].wall),
                    show(errors[1].outside),
                    show(errors[2].wall),
                    show(errors[2].outside),
                    readings.hoop[0],
                    readings.hoop[1],
                    readings.reactions,
                    readings.iterations
                );
                if !pressed_wall {
                    free_wall[slot].push((errors[0], readings));
                }
            }
        }
    }
    if spacings != default {
        return Ok(());
    }
    let traction =
        |slot: usize| -> Vec<f64> { free_wall[slot].iter().map(|r| r.0.wall[0]).collect() };
    let (tied, aggregated, untied) = (traction(0), traction(1), traction(2));
    let last = spacings.len() - 1;
    for pair in untied[1..].windows(2) {
        assert!(pair[1] < pair[0], "untied, the free wall's error {pair:?}");
    }
    assert!(untied[last] < 0.2, "untied on 0.75 mm: {:.3}", untied[last]);
    assert!(
        tied[last] > 2.0 * untied[last],
        "on 0.75 mm, tied {:.3} against untied {:.3}",
        tied[last],
        untied[last]
    );
    for pair in aggregated[1..].windows(2) {
        assert!(
            pair[1] < pair[0],
            "aggregated, the free wall's error {pair:?}"
        );
    }
    assert!(
        aggregated[last] < 0.2,
        "aggregated on 0.75 mm: {:.3}",
        aggregated[last]
    );
    let pressure: Vec<f64> = free_wall[1].iter().map(|r| r.0.wall[1]).collect();
    for pair in pressure[2..].windows(2) {
        assert!(pair[1] < pair[0], "aggregated, the pressure part {pair:?}");
    }
    for lattice in 2..spacings.len() {
        let (by_cube, by_aggregate) = (
            free_wall[0][lattice].1.reactions,
            free_wall[1][lattice].1.reactions,
        );
        assert!(
            by_aggregate < by_cube,
            "{} mm: reactions {by_aggregate:.3} against {by_cube:.3}",
            spacings[lattice] * 1e3
        );
    }
    for slot in [0, 1] {
        let hoop: Vec<f64> = free_wall[slot].iter().map(|r| r.1.hoop[1]).collect();
        for pair in hoop[1..].windows(2) {
            assert!(
                pair[1] < pair[0],
                "{}: along the wall, traction imposed {pair:?}",
                variants[slot].label()
            );
        }
    }
    Ok(())
}

mod as_a_term {
    //! The channel's contents as a term of the coupled tissue's balance
    //! (`biomech::tissue::coupled::WallChannel`): a block whose top face is a
    //! channel's wall, the contents a spring that presses once the channel
    //! closes below its free room.

    use std::sync::Arc;

    use biomech::multibody::{Joint, LinkSpec, Multibody};
    use biomech::tissue::attached::Attachment;
    use biomech::tissue::coupled::{
        ChannelForce, ChannelLaw, CoupledTissue, CouplingSettings, EnergyStep, TissueBody,
        WallChannel, WallFace,
    };
    use biomech::tissue::solid::{Material, NewtonOptions, Solid};
    use nalgebra::{DVector, Matrix3, Vector3};

    use super::TestResult;

    const SIDE: f64 = 0.032;
    const DIVISIONS: usize = 4;

    /// Presses with `stiffness (free − A)` once the room is below `free`.
    #[derive(Debug)]
    struct Spring {
        free: f64,
        stiffness: f64,
    }

    impl ChannelLaw for Spring {
        fn at(&self, room: f64) -> ChannelForce {
            if room >= self.free {
                return ChannelForce::default();
            }
            let closed = self.free - room;
            ChannelForce {
                energy: 0.5 * self.stiffness * closed * closed,
                pressure: self.stiffness * closed,
                slope: -self.stiffness,
            }
        }
    }

    /// The balance with the channel converges in a few Newton iterations
    /// (the term's stiffness is its force's derivative), the wall moves away
    /// from the channel, and the energy ledger closes: what it leaves
    /// unaccounted is the unbalanced force's work alone, the channel's
    /// energy booked with the contact.
    #[test]
    fn a_channel_pushes_on_its_wall_within_the_balance_and_the_ledger_books_it() -> TestResult {
        let skeleton = Multibody::new(
            &[LinkSpec {
                name: "bed".into(),
                parent: None,
                joint: Joint::Prismatic { axis: Vector3::x() },
                rotation_in_parent: Matrix3::identity(),
                origin_in_parent: Vector3::zeros(),
                mass: 1.0,
                com: Vector3::zeros(),
                inertia_about_com: Matrix3::identity() * 1e-3,
            }],
            Vector3::zeros(),
        )?;
        let q = DVector::from_element(1, 0.0);
        let solid = Solid::block(
            Vector3::zeros(),
            Vector3::repeat(SIDE),
            [DIVISIONS; 3],
            Material {
                shear_modulus: 5230.0,
                bulk_modulus: 1000.0 * 5230.0,
                fibre_law: None,
            },
            Vector3::y(),
        )?;
        let reference = solid.reference().to_vec();
        let attachments = reference
            .iter()
            .enumerate()
            .filter(|(_, p)| p.y.abs() < 1e-12)
            .map(|(node, p)| Attachment {
                node,
                link: 0,
                location: *p,
            })
            .collect();
        // the top face's quads as triangles wound with +y out of the block
        let node_at = |x: f64, z: f64| {
            reference
                .iter()
                .position(|p| {
                    (p.x - x).abs() < 1e-12 && (p.z - z).abs() < 1e-12 && (p.y - SIDE).abs() < 1e-12
                })
                .ok_or("no top node")
        };
        let h = SIDE / DIVISIONS as f64;
        let mut faces = Vec::new();
        for i in 0..DIVISIONS {
            for k in 0..DIVISIONS {
                let (x0, x1) = (i as f64 * h, (i + 1) as f64 * h);
                let (z0, z1) = (k as f64 * h, (k + 1) as f64 * h);
                let (a, b) = (node_at(x0, z0)?, node_at(x1, z0)?);
                let (c, d) = (node_at(x1, z1)?, node_at(x0, z1)?);
                for [p, q, r] in [[a, c, b], [a, d, c]] {
                    faces.push(WallFace {
                        body: 0,
                        corners: [vec![(p, 1.0)], vec![(q, 1.0)], vec![(r, 1.0)]],
                    });
                }
            }
        }
        let body = TissueBody {
            solid,
            attachments,
            touch: None,
            start: reference.clone(),
        };
        let newton = NewtonOptions {
            force_tolerance: 1e-9,
            max_iterations: 100,
            linear_tolerance: 1e-12,
            max_linear_iterations: 10_000,
        };
        let mut tissue = CoupledTissue::new(
            vec![body],
            Vec::new(),
            &[],
            &[],
            CouplingSettings::without_contact(newton, 4),
        )?;
        tissue.hold(&skeleton, &q, &[vec![0.0]])?;
        // a channel 32 mm long over the block, 1 cm² of room, closed 5 %
        // below its free room: the spring presses with 120 Pa at first
        let kinematics = skeleton.kinematics(&q)?;
        let (room, free, stiffness) = (1.0e-4, 1.05e-4, 2.4e7);
        let law = Arc::new(Spring { free, stiffness });
        let channel = WallChannel::new(&tissue, &kinematics, 0, SIDE, room, &faces, law)?;
        assert!((channel.room(&tissue, &kinematics)? - room).abs() < 1e-15);
        tissue.set_channels(vec![channel])?;
        tissue.ledger = Some(Vec::new());
        let before = biomech::tissue::counters::snapshot();
        tissue.hold(&skeleton, &q, &[vec![0.0]])?;
        let work = biomech::tissue::counters::snapshot().since(&before);
        let reading = tissue.channel_readings(&kinematics)?[0];
        let top: Vec<usize> = (0..reference.len())
            .filter(|&n| (reference[n].y - SIDE).abs() < 1e-12)
            .collect();
        let x = tissue.positions(0);
        let sink = top.iter().map(|&n| reference[n].y - x[n].y).sum::<f64>() / top.len() as f64;
        println!(
            "room {:.6e} m² (free {free:.2e}), pressure {:.2} Pa, top sunk {sink:.3e} m; {work}",
            reading.room, reading.pressure
        );
        assert!(reading.room > room && reading.room < free, "{reading:?}");
        assert!(
            (reading.pressure - stiffness * (free - reading.room)).abs() < 1e-9 * reading.pressure
        );
        assert!(sink > 0.0, "the wall moved away from the channel: {sink}");
        assert!(work.iterations <= 12, "{} iterations", work.iterations);
        let ledger = tissue.ledger.take().unwrap_or_default();
        let total = EnergyStep::total(&ledger);
        let stored = reading.energy;
        let start = 0.5 * stiffness * (free - room).powi(2) * SIDE;
        println!(
            "ledger: elastic Δ {:.4e} J, contact (the channel) {:.4e} J (Δ {:.4e}; the \
             channel's own {stored:.4e} from {start:.4e}), numerical {:.2e}, newton {:.2e}, \
             unaccounted {:.2e} J",
            total.d_elastic,
            total.contact,
            total.d_contact,
            total.numerical,
            total.newton,
            total.residual
        );
        assert!((total.contact - stored).abs() < 1e-12 * start);
        assert!((total.d_contact - (stored - start)).abs() < 1e-9 * start);
        assert!(
            (total.residual + total.newton).abs() < 1e-9 * start,
            "unaccounted {} against the unbalanced work {}",
            total.residual,
            total.newton
        );
        assert!(
            total.residual.abs() < 1e-6 * start,
            "unaccounted {}",
            total.residual
        );
        Ok(())
    }

    /// Neurovascular round 4: the linear room holds for small wall motion
    /// only, and a channel re-based between the parts of a motion follows a
    /// large one. A closed square wall round a channel 10 mm across, still,
    /// measured in the frame of a link that turns about the channel's axis:
    /// in that frame the wall turns rigidly, so its room stays 1 cm². The
    /// room measured once falls as `2 A (1 − cos θ)` and is below nought by
    /// 90°, as NV3's forearm rooms were; re-based every degree it is within
    /// 3 % of the room (the error is second order in each part, so it halves
    /// with the part), and a re-base never starts below nought.
    #[test]
    fn a_rebased_channel_keeps_its_room_through_a_large_turn_of_its_wall() -> TestResult {
        let side = 0.01;
        let length = 0.02;
        let skeleton = Multibody::new(
            &[LinkSpec {
                name: "turning".into(),
                parent: None,
                joint: Joint::Revolute { axis: Vector3::y() },
                rotation_in_parent: Matrix3::identity(),
                origin_in_parent: Vector3::new(side / 2.0, 0.0, side / 2.0),
                mass: 1.0,
                com: Vector3::zeros(),
                inertia_about_com: Matrix3::identity() * 1e-3,
            }],
            Vector3::zeros(),
        )?;
        let solid = Solid::block(
            Vector3::zeros(),
            Vector3::new(side, length, side),
            [2, 1, 2],
            Material {
                shear_modulus: 5230.0,
                bulk_modulus: 1000.0 * 5230.0,
                fibre_law: None,
            },
            Vector3::y(),
        )?;
        let reference = solid.reference().to_vec();
        let node = |x: f64, y: f64, z: f64| {
            reference
                .iter()
                .position(|p| (p - Vector3::new(x, y, z)).norm() < 1e-12)
                .ok_or("no node")
        };
        // the four sides of the block, each two quads along it, as triangles
        // whose normals point into the square they bound
        let centre = Vector3::new(side / 2.0, length / 2.0, side / 2.0);
        let ticks = [0.0, side / 2.0, side];
        let mut quads = Vec::new();
        for pair in ticks.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            for fixed in [0.0, side] {
                quads.push([(fixed, a), (fixed, b)]);
                quads.push([(a, fixed), (b, fixed)]);
            }
        }
        let mut faces = Vec::new();
        for [(x0, z0), (x1, z1)] in quads {
            let (p, q) = (node(x0, 0.0, z0)?, node(x1, 0.0, z1)?);
            let (r, t) = (node(x1, length, z1)?, node(x0, length, z0)?);
            for [a, b, c] in [[p, q, r], [p, r, t]] {
                let cross = (reference[b] - reference[a]).cross(&(reference[c] - reference[a]));
                let inward = cross.dot(&(centre - reference[a])) > 0.0;
                let [b, c] = if inward { [b, c] } else { [c, b] };
                faces.push(WallFace {
                    body: 0,
                    corners: [vec![(a, 1.0)], vec![(b, 1.0)], vec![(c, 1.0)]],
                });
            }
        }
        let body = TissueBody {
            solid,
            attachments: Vec::new(),
            touch: None,
            start: reference.clone(),
        };
        let newton = NewtonOptions {
            force_tolerance: 1e-9,
            max_iterations: 100,
            linear_tolerance: 1e-12,
            max_linear_iterations: 10_000,
        };
        let tissue = CoupledTissue::new(
            vec![body],
            Vec::new(),
            &[],
            &[],
            CouplingSettings::without_contact(newton, 4),
        )?;
        let room = side * side;
        let law = Arc::new(Spring {
            free: 0.5 * room,
            stiffness: 1.0,
        });
        let at =
            |degrees: f64| skeleton.kinematics(&DVector::from_element(1, degrees.to_radians()));
        let once = WallChannel::new(&tissue, &at(0.0)?, 0, length, room, &faces, law.clone())?;
        let linear = once.room(&tissue, &at(90.0)?)?;
        let expected = room - 2.0 * room * (1.0 - 90.0_f64.to_radians().cos());
        assert!(
            (linear - expected).abs() < 1e-9 * room,
            "{linear} against {expected}"
        );
        let followed = |part: f64| -> Result<f64, Box<dyn std::error::Error>> {
            let mut channel = once.clone();
            let parts = (90.0 / part).round() as usize;
            for k in 1..=parts {
                channel = channel.rebased(&tissue, &at(k as f64 * part)?)?;
            }
            Ok(channel.room(&tissue, &at(90.0)?)?)
        };
        let (degree, half) = (followed(1.0)?, followed(0.5)?);
        println!(
            "room after a 90° turn: measured once {:.3} cm², re-based every degree {:.4} cm², \
             every half degree {:.4} cm² (of 1)",
            1e4 * linear,
            1e4 * degree,
            1e4 * half
        );
        assert!(linear < 0.0, "{linear}");
        assert!((degree / room - 1.0).abs() < 0.03, "{degree}");
        let ratio = (half / room - 1.0) / (degree / room - 1.0);
        assert!((ratio - 0.5).abs() < 0.05, "{ratio}");
        // walls that have met: a re-base starts from nought
        let met = WallChannel::new(&tissue, &at(0.0)?, 0, length, -room, &faces, law)?;
        assert!(
            met.rebased(&tissue, &at(0.0)?)?
                .room(&tissue, &at(0.0)?)?
                .abs()
                < 1e-12 * room
        );
        Ok(())
    }
}
