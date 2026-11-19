//! Joint round 8 on the seated elbow: the trochlea's lateral flank fitted
//! to the atlas, the notch widened laterally to the MULTIS CT's extent, and
//! cartilage whose thickness varies over the joint
//! (`docs/plans/accurate-arm-baseline/reports/joint-round8.md`; the owner's
//! approval of 2026-11-19).
//!
//! The re-tests (T1-T6, Geyer, Roth, Solitro) are the long tests of
//! `real_elbow_round3` and `real_elbow_round5`; `ELBOW_VARIANT` (`flat`,
//! `rectangle`, `uniform`) switches this round's parts off, and `widened`
//! switches the widening on: it is off by default since the owner's ruling
//! of 2026-11-19, the flank and the cartilage map on.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod common;

use biomech::joint::contact::ArticularSurface;
use biomech::model::Tendon;
use biomech_arm::definition::ArmDefinition;
use biomech_arm::elbow_incongruity::NotchCell;
use biomech_arm::elbow_seating::ATLAS_SEATED_ELBOW_JSON;
use biomech_arm::real_elbow::{ElbowDefinition, ElbowOptions, RealElbow};
use biomech_arm::ATLAS_ARM_JSON;
use common::TestResult;

#[test]
fn the_seated_elbow_carries_the_flank_the_measured_width_and_the_cartilage_map() -> TestResult {
    let narrow: ElbowDefinition = serde_json::from_str(ATLAS_SEATED_ELBOW_JSON)?;
    // By default the notch keeps its fitted width (the owner's ruling of
    // 2026-11-19); the widened form is carried beside it, as a toggle.
    assert!(narrow.humeroulnar.widened.is_some());
    let fitted = narrow.humeroulnar.notch_along;
    let mut definition = narrow.clone();
    assert!(definition.humeroulnar.widen());
    let notch = &definition.humeroulnar;
    let flank = notch
        .flank
        .as_ref()
        .ok_or("the trochlea has its lateral flank")?;
    // The flank starts at the lateral crest, where the fitted notch ended.
    let crest = notch.profile_centre + notch.profile_half_width;
    assert!((flank.start - crest).abs() < 1e-9 && (fitted[1] - crest).abs() < 1e-9);
    // Widened by about 5 mm (to 1.18 groove radii lateral of the groove).
    let widened = notch.notch_along[1] - fitted[1];
    assert!((0.004..0.006).contains(&widened), "widened by {widened} m");
    assert!(notch.outline.is_some());
    // The same rows' size, widened.
    let rows = |n: &biomech_arm::real_elbow::HumeroulnarDefinition| {
        (n.notch_along[1] - n.notch_along[0]) / n.notch_grid[0] as f64
    };
    assert!((rows(notch) / rows(&narrow.humeroulnar) - 1.0).abs() < 0.1);
    // The cartilage map: at the olecranon part the notch's layer and the
    // posterior trochlea's make the MULTIS MRI's combined 1.5 mm.
    let layers = notch
        .layers
        .as_ref()
        .ok_or("the notch's cartilage varies")?;
    let olecranon = layers.ulnar_at(&NotchCell {
        arc: 160.0,
        across: 0.0,
    });
    let posterior = layers.humeral.values[1];
    assert!(
        (olecranon + posterior - 1.5e-3).abs() < 1e-9,
        "{olecranon} + {posterior}"
    );
    // The bare area is the thinnest, the coronoid's anterolateral corner the
    // thickest (miyamura2019).
    let bare = layers.ulnar_at(&NotchCell {
        arc: 107.0,
        across: 0.0,
    });
    let corner = layers.ulnar_at(&NotchCell {
        arc: 0.0,
        across: 1.0,
    });
    assert!((bare - 0.27e-3).abs() < 1e-9 && (corner - 2.2e-3).abs() < 1e-9);
    assert!(definition.humeroradial.layers.is_some());

    // The seated elbow assembles with them; the trochlea's surface is the
    // flanked solid, and the widened part's cells outside the measured
    // outline carry no area.
    let arm: ArmDefinition = serde_json::from_str(ATLAS_ARM_JSON)?;
    let elbow = RealElbow::assemble(
        arm,
        definition.clone(),
        Tendon::Rigid,
        &ElbowOptions {
            forearm: common::forearm_variant::paths(),
            ..ElbowOptions::default()
        },
    )?;
    let ArticularSurface::Revolution(trochlea) = &elbow.humeroulnar.surface else {
        return Err("the trochlea is a solid of revolution with a flank".into());
    };
    assert!(trochlea.flank.is_some());
    let points = &elbow.humeroulnar.points;
    assert_eq!(points.len(), notch.notch_grid[0] * notch.notch_grid[1]);
    let idle = points.iter().filter(|point| point.area == 0.0).count();
    assert!(idle > 0 && idle < points.len() / 4, "{idle} idle cells");
    assert!(elbow.humeroulnar.layers.is_some());
    // The default, narrow, notch: no cell outside the outline (it trims
    // only beyond the fitted width), the map on.
    let elbow = RealElbow::assemble(
        serde_json::from_str(ATLAS_ARM_JSON)?,
        narrow.clone(),
        Tendon::Rigid,
        &ElbowOptions {
            forearm: common::forearm_variant::paths(),
            ..ElbowOptions::default()
        },
    )?;
    let points = &elbow.humeroulnar.points;
    assert_eq!(
        points.len(),
        narrow.humeroulnar.notch_grid[0] * narrow.humeroulnar.notch_grid[1]
    );
    assert!(points.iter().all(|point| point.area > 0.0));
    assert!(elbow.humeroulnar.layers.is_some());
    Ok(())
}

#[test]
fn past_its_lateral_crest_the_trochlea_climbs_behind_and_falls_in_front() -> TestResult {
    // The atlas (tools/research/jr8/trochlea_refit.py): 5 mm past the crest
    // the bone stands at about 13-14 mm behind and 6.4-6.7 mm in front and
    // below, where the profile's continuation gave 7.45 mm all round.
    let definition: ElbowDefinition = serde_json::from_str(ATLAS_SEATED_ELBOW_JSON)?;
    let flank = definition
        .humeroulnar
        .flank
        .as_ref()
        .ok_or("the trochlea has its lateral flank")?
        .flank();
    let s = flank.start + 0.005;
    let behind = flank.at(s, (-170.0_f64).to_radians()).q;
    let below = flank.at(s, (-50.0_f64).to_radians()).q;
    assert!(
        behind > 0.005 && below < -0.0005,
        "behind {behind}, below {below}"
    );
    // Inside the fitted range it adds nothing.
    assert_eq!(flank.at(flank.start - 0.001, 1.0).q, 0.0);
    Ok(())
}
