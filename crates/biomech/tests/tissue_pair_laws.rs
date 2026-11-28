//! Each pair of neighbouring bodies with an interface law of its own (lane
//! T, stage F0; `CoupledTissue::set_pair_law`).
//!
//! The scene: two rubber blocks 10 mm wide, 20 mm tall and 10 mm deep, side
//! by side on one face (x = 0). The left block is bound on its far face to a
//! fixed base; the right block on its far face to a slider that moves along
//! y. Moving the slider shears the pair along their shared face: bonded, the
//! left block is dragged and holds the slider back; sliding without friction
//! or touching, it is not; kept apart by contact, as before, it is not.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod tissue_shapes;

use std::error::Error;

use biomech::geometry::sdf::{SdfSettings, SignedDistanceGrid};
use biomech::multibody::{Joint, LinkSpec, Multibody};
use biomech::tissue::attached::Attachment;
use biomech::tissue::coupled::{
    points_away_from_nodes, CoupledTissue, CouplingSettings, PairZone, TissueBody, TouchSurface,
    ZonePoints,
};
use biomech::tissue::interface::{InterfaceLaw, SharedInterfaces, Tangential};
use biomech::tissue::lattice::{CellTissue, Lattice, LatticeSettings};
use biomech::tissue::solid::{Material, NewtonOptions};
use nalgebra::{DVector, Matrix3, Vector3};

type TestResult = Result<(), Box<dyn Error>>;

const SHEAR: f64 = 1.0e4;
const SPACING: f64 = 0.0025;
const WIDTH: f64 = 0.01;
const PENALTY: f64 = 1.0e9;
/// How far the slider moves, in metres.
const SHIFT: f64 = 0.0005;
/// The pairing's reach at the first balance, in metres.
const REACH: f64 = 0.002;

fn skeleton() -> Result<Multibody, Box<dyn Error>> {
    let link = |name: &str, parent, joint| LinkSpec {
        name: name.into(),
        parent,
        joint,
        rotation_in_parent: Matrix3::identity(),
        origin_in_parent: Vector3::zeros(),
        mass: 1.0,
        com: Vector3::zeros(),
        inertia_about_com: Matrix3::identity() * 1e-3,
    };
    Ok(Multibody::new(
        &[
            link("base", None, Joint::Fixed),
            link("slider", Some(0), Joint::Prismatic { axis: Vector3::y() }),
        ],
        Vector3::zeros(),
    )?)
}

/// A block from x = `from` to `from + WIDTH`, bound on its face at x =
/// `bound_x` to `link`.
fn block(from: f64, bound_x: f64, link: usize) -> Result<TissueBody, Box<dyn Error>> {
    let min = Vector3::new(from, 0.0, -0.005);
    let size = Vector3::new(WIDTH, 0.02, 0.01);
    let divisions = [0, 1, 2].map(|axis| (size[axis] / SPACING - 1e-9).ceil() as usize * 2);
    let mesh = tissue_shapes::box_surface(min, size, divisions)?;
    let lattice = Lattice::from_surface(&mesh, &LatticeSettings::with_spacing(SPACING))?;
    let solid = lattice.solid(
        vec![Material {
            shear_modulus: SHEAR,
            bulk_modulus: 1.0e7,
            fibre_law: None,
        }],
        |_| CellTissue {
            material: 0,
            fibre: Vector3::x(),
            activation_group: 0,
        },
    )?;
    let surface = lattice.embed_surface(&mesh)?;
    let attachments: Vec<Attachment> = lattice
        .nodes()
        .iter()
        .enumerate()
        .filter(|(_, p)| (p.x - bound_x).abs() < 1e-9)
        .map(|(node, p)| Attachment {
            node,
            link,
            location: *p,
        })
        .collect();
    let active = points_away_from_nodes(&lattice, &surface, attachments.iter().map(|a| a.node), 0);
    let distance = SignedDistanceGrid::build(
        &mesh,
        &SdfSettings {
            spacing: 0.0005,
            padding: 2.0 * SPACING,
            narrow_band: None,
        },
    )?;
    let start = lattice.nodes().to_vec();
    Ok(TissueBody {
        solid,
        attachments,
        touch: Some(TouchSurface {
            lattice,
            surface,
            active,
            triangles: mesh.triangles().to_vec(),
            distance: Some(distance),
        }),
        start,
    })
}

fn settings() -> CouplingSettings {
    CouplingSettings {
        newton: NewtonOptions {
            force_tolerance: 1e-7,
            max_iterations: 200,
            linear_tolerance: 1e-10,
            max_linear_iterations: 20_000,
        },
        obstacle_stiffness: PENALTY,
        body_stiffness: PENALTY,
        tie_stiffness: PENALTY,
        max_halvings: 4,
    }
}

fn pair() -> Result<CoupledTissue, Box<dyn Error>> {
    Ok(CoupledTissue::new(
        vec![block(-WIDTH, -WIDTH, 0)?, block(0.0, WIDTH, 1)?],
        Vec::new(),
        &[(0, 1), (1, 0)],
        &[],
        settings(),
    )?
    .with_mesh_pairs(REACH))
}

/// The force along y that holds the slider where it is moved, in newtons.
fn holding_back(tissue: &mut CoupledTissue) -> Result<f64, Box<dyn Error>> {
    let skeleton = skeleton()?;
    tissue.hold(&skeleton, &DVector::zeros(1), &[vec![], vec![]])?;
    let load = tissue.hold(
        &skeleton,
        &DVector::from_element(1, SHIFT),
        &[vec![], vec![]],
    )?;
    Ok(load.joint_forces[0])
}

#[test]
fn a_pair_takes_its_own_law_and_a_pair_without_one_keeps_its_contact() -> TestResult {
    // Kept apart by contact (no law), the blocks slide past each other
    // freely: the slider is held back by nothing to speak of.
    let free = holding_back(&mut pair()?)?;
    // Each law given to the pair.
    let mut results = Vec::new();
    for law in [
        InterfaceLaw::Bonded,
        InterfaceLaw::Sliding(Tangential::Free),
        InterfaceLaw::Sliding(Tangential::loose_tissue()),
        InterfaceLaw::Touching,
    ] {
        let mut tissue = pair()?;
        tissue.set_pair_law(
            0,
            1,
            vec![PairZone {
                law,
                reach: REACH,
                points: ZonePoints::All,
            }],
        )?;
        let own = holding_back(&mut tissue)?;
        // The same law given to every pair by round P10's option, held and
        // paired at each solve's start as the pair's own is.
        let mut everywhere = pair()?;
        everywhere.path.interfaces = Some(SharedInterfaces {
            law,
            reach: REACH,
            held: true,
            repairings: 0,
        });
        let global = holding_back(&mut everywhere)?;
        println!("{law:?}: slider held back by {own:.6e} N (P10's option {global:.6e} N)");
        assert!(
            (own - global).abs() <= 1e-9 * own.abs().max(1e-9),
            "{law:?}: own law {own} N, P10's option {global} N"
        );
        results.push(own);
    }
    println!("contact (no law): {free:.6e} N");
    // Bonded, the left block shears with the right: in simple shear the two
    // blocks in series would take μ A / (2 w) per metre, A the shared face.
    let simple_shear = SHEAR * (0.02 * 0.01) / (2.0 * WIDTH) * SHIFT;
    let bonded = -results[0];
    assert!(
        bonded > 0.5 * simple_shear && bonded < 1.5 * simple_shear,
        "bonded: {bonded} N against {simple_shear} N in simple shear"
    );
    // Without friction, touching, or kept apart by contact, almost nothing.
    for (name, force) in [
        ("sliding, frictionless", results[1]),
        ("touching", results[3]),
        ("contact", free),
    ] {
        assert!(
            force.abs() < 0.01 * bonded,
            "{name}: {force} N against bonded {bonded} N"
        );
    }
    // Sliding with loose tissue's saturating shear: at most its limit over
    // the shared face, and more than frictionless.
    let saturating = -results[2];
    let limit = Tangential::loose_tissue();
    let Tangential::Saturating { limit: tau, .. } = limit else {
        return Err("loose tissue's law is not saturating".into());
    };
    assert!(
        saturating > results[1].abs() && saturating <= tau * 0.02 * 0.01 * 1.05,
        "saturating: {saturating} N (limit {} N)",
        tau * 0.02 * 0.01
    );
    Ok(())
}

#[test]
fn a_pair_bonded_in_one_zone_and_sliding_beyond_carries_shear_through_its_bonded_part_only(
) -> TestResult {
    // The lower half of the shared face bonded, the upper sliding without
    // friction: about half the bonded pair's hold, and less than the whole.
    let mut whole = pair()?;
    whole.set_pair_law(
        0,
        1,
        vec![PairZone {
            law: InterfaceLaw::Bonded,
            reach: REACH,
            points: ZonePoints::All,
        }],
    )?;
    let bonded = -holding_back(&mut whole)?;
    let lower: Vec<Vector3<f64>> = (0..=8)
        .map(|step| Vector3::new(0.0, 0.0, -0.005 + 0.00125 * step as f64))
        .collect();
    let mut zoned = pair()?;
    zoned.set_pair_law(
        0,
        1,
        vec![
            PairZone {
                law: InterfaceLaw::Bonded,
                reach: REACH,
                points: ZonePoints::Within(lower.clone(), 0.01),
            },
            PairZone {
                law: InterfaceLaw::Sliding(Tangential::Free),
                reach: REACH,
                points: ZonePoints::Beyond(lower, 0.01),
            },
        ],
    )?;
    let half = -holding_back(&mut zoned)?;
    println!("bonded over the whole face {bonded:.6e} N, over its lower half {half:.6e} N");
    assert!(
        half > 0.25 * bonded && half < 0.9 * bonded,
        "half bonded {half} N against bonded {bonded} N"
    );
    let traction = zoned.pair_law_tractions()?;
    assert_eq!(traction.len(), 2);
    assert!(traction
        .iter()
        .all(|(a, b, _, points)| *a == 0 && *b == 1 && !points.is_empty()));
    Ok(())
}

#[test]
fn a_tethered_pair_keeps_its_contact_and_adds_the_loose_tissues_bounded_shear() -> TestResult {
    // Soft-tissue round ST1: the filler's tether between two bodies kept
    // apart by contact. The slider is held back by the contact (nothing to
    // speak of, frictionless) plus the tether's shear, which is bounded by
    // the loose tissue's limit over the shared face and is the same shear
    // as the tied-normal law's where the blocks stay together.
    let free = holding_back(&mut pair()?)?;
    let mut tethered = pair()?;
    tethered.set_pair_law(
        0,
        1,
        vec![PairZone {
            law: InterfaceLaw::loose_tether(),
            reach: REACH,
            points: ZonePoints::All,
        }],
    )?;
    let own = -holding_back(&mut tethered)?;
    let mut sliding = pair()?;
    sliding.set_pair_law(
        0,
        1,
        vec![PairZone {
            law: InterfaceLaw::Sliding(Tangential::loose_tissue()),
            reach: REACH,
            points: ZonePoints::All,
        }],
    )?;
    let tied = -holding_back(&mut sliding)?;
    // The tether's own account of its shear along the slider's axis.
    let tractions = tethered.pair_law_tractions()?;
    assert_eq!(tractions.len(), 1);
    let (a, b, law, points) = &tractions[0];
    assert_eq!((*a, *b, *law), (0, 1, InterfaceLaw::loose_tether()));
    assert!(!points.is_empty());
    let shear: f64 = points.iter().map(|p| p.shear.y * p.area).sum();
    let tau = 300.0;
    let face = 0.02 * 0.01;
    println!(
        "tethered: slider held back by {own:.6e} N (contact alone {free:.6e} N, the tether's \
         shear {shear:.6e} N on {} points); tied normal with the same shear {tied:.6e} N; limit \
         {:.6e} N",
        points.len(),
        tau * face
    );
    assert!(own > 10.0 * free.abs(), "tether {own} N, contact {free} N");
    assert!(own <= tau * face * 1.05, "tether {own} N over the limit");
    assert!(
        (own - tied).abs() <= 0.05 * tied,
        "tether {own} N against the tied normal's {tied} N"
    );
    // What holds the slider back is the contact's (frictionless) and the
    // tether's shear.
    assert!(
        (own - (shear.abs() + free.abs())).abs() <= 0.05 * own,
        "held back {own} N, tether's shear {shear} N"
    );
    Ok(())
}
