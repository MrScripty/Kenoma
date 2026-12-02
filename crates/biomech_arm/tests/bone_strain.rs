//! Bone round 1: beam strain in the humerus, ulna and radius after a run,
//! and the hand-position error budget of rigid bones
//! (`biomech_arm::bone_strain`, report
//! `docs/plans/accurate-arm-baseline/reports/bone-round1-strain.md`).
//!
//! - The atlas sections against R18f's script
//!   (`tools/research/r18f/r18f_bones.py`): volumes, lengths, midshaft
//!   areas, second moments, cortical shares and Bredt constants.
//! - R18f's 2 kg hold (upper arm vertical, forearm horizontal, the weight
//!   alone) computed R18f's way on these sections: 625 and 920 microstrain.
//! - The same hold through the whole post-processor (section loads from the
//!   skeleton, sections square to each segment's own axis).
//! - The section loads against the skeleton's inverse dynamics.
//! - The committed 2 kg tissue curl and the line model's curl, reported.
//! - The forearm as a joined frame: the hand's twist (bone round 3) and
//!   the bending the frame puts in each forearm bone (bone round 4).
//!
//! ```text
//! cargo test -p biomech_arm --test bone_strain -- --nocapture
//! ```

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod common;

use std::error::Error;
use std::path::{Path, PathBuf};

use biomech::bone::beam::reference_point;
use biomech::bone::frame::{forearm_twist, parallel_tubes_twist, Joining, PronationHold};
use biomech::bone::loads::path_point_forces;
use biomech::bone::section::{solid, station_fractions, Member, SegmentGeometry, Torsion, Wall};
use biomech::model::Tendon;
use biomech_arm::bone_strain::{
    atlas_bone, differentiate, recording_states, ArmBones, ArmState, BoneAssumptions, BoneFrame,
    BoneRange, BoneTexts, ForearmTorsion, RunPeaks, HUMERUS_FILE, RADIUS_FILE, RADIUS_WALL_PROFILE,
    SHAFT, ULNA_FILE, ULNA_WALL_PROFILE,
};
use biomech_arm::definition::ArmDefinition;
use biomech_arm::tissue_arm::held_line_definition;
use biomech_arm::tissue_definition::TissueDefinition;
use biomech_arm::tissue_elbow::{line_curl, CurlPlan, ElbowSettings, HELD_JOINTS};
use biomech_arm::tissue_recording::Recording;
use biomech_arm::{Arm, ATLAS_ARM_JSON};
use common::TestResult;
use nalgebra::{DVector, Vector3};

fn workspace() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
}

struct Texts;

impl Texts {
    /// The bones as the model has them (the atlas files, each checked
    /// against the manifest's sha256, and the corrected ulna).
    fn read() -> Result<BoneTexts, Box<dyn Error>> {
        Ok(BoneTexts::read(&workspace())?)
    }

    /// The atlas files as drawn, R18f's inputs (joint round 14: the model's
    /// ulna is corrected, so R18f's printed numbers are reproduced on the
    /// atlas's own).
    fn atlas() -> Result<BoneTexts, Box<dyn Error>> {
        Ok(BoneTexts::read_atlas(&workspace())?)
    }
}

/// Within half a unit of the last printed digit, or `slack` relative,
/// whichever is larger.
fn agrees(found: f64, printed: f64, slack: f64) -> bool {
    (found - printed).abs() <= (printed.abs() * slack).max(1e-12)
}

/// One bone alone as a segment along its own axis, in world metres.
fn alone(
    text: &str,
    file: &str,
    wall: f64,
    fractions: &[f64],
) -> Result<SegmentGeometry, Box<dyn Error>> {
    let mesh = atlas_bone(text, file, &Vector3::zeros())?;
    // R18f orients the axis superior; the distal end of each long bone is
    // inferior in the atlas pose.
    Ok(SegmentGeometry::new(
        &[Member {
            mesh,
            wall: Wall::uniform(wall, 1.0e-3),
        }],
        &(-Vector3::y()),
        fractions,
    )?)
}

#[test]
fn the_atlas_sections_match_r18f() -> TestResult {
    // r18f-bone-tissue.md section 1.3, the table of what the atlas gives,
    // and section 4.4 (torsion), as `r18f_bones.py` prints them.
    let texts = Texts::atlas()?;
    struct Printed {
        volume_cm3: f64,
        length_mm: f64,
        area_mm2: f64,
        perimeter_mm: f64,
        i_min: f64,
        i_max: f64,
        wall: f64,
        share: f64,
        bredt: f64,
    }
    let bones = [
        (
            "humerus",
            texts.humerus.as_str(),
            HUMERUS_FILE,
            Printed {
                volume_cm3: 155.6,
                length_mm: 309.4,
                area_mm2: 327.0,
                perimeter_mm: 65.8,
                i_min: 7291.0,
                i_max: 10228.0,
                wall: 4.4e-3,
                share: 0.70,
                bredt: 1.33e4,
            },
        ),
        (
            "ulna",
            texts.ulna.as_str(),
            ULNA_FILE,
            Printed {
                volume_cm3: 38.25,
                length_mm: 255.1,
                area_mm2: 112.1,
                perimeter_mm: 40.3,
                i_min: 681.0,
                i_max: 1564.0,
                wall: 2.5e-3,
                share: 0.72,
                bredt: 0.138e4,
            },
        ),
        (
            "radius",
            texts.radius.as_str(),
            RADIUS_FILE,
            Printed {
                volume_cm3: 39.39,
                length_mm: 237.6,
                area_mm2: 112.9,
                perimeter_mm: 41.3,
                i_min: 701.0,
                i_max: 1600.0,
                wall: 2.5e-3,
                share: 0.74,
                bredt: 0.132e4,
            },
        ),
    ];
    for (name, text, file, printed) in &bones {
        let geometry = alone(text, file, printed.wall, &[0.02, 0.5, 0.98])?;
        let mid = geometry.stations[1].sections[0]
            .as_ref()
            .ok_or("no midshaft section")?;
        let [i_min, i_max] = {
            let m = mid.solid_moment;
            let mean = 0.5 * (m[(0, 0)] + m[(1, 1)]);
            let r = (0.25 * (m[(0, 0)] - m[(1, 1)]).powi(2) + m[(0, 1)].powi(2)).sqrt();
            [mean - r, mean + r]
        };
        let found = [
            (
                "volume (cm³)",
                geometry.solid.volume * 1e6,
                printed.volume_cm3,
                5e-4,
            ),
            (
                "length (mm)",
                geometry.length * 1e3,
                printed.length_mm,
                5e-4,
            ),
            (
                "midshaft area (mm²)",
                mid.area * 1e6,
                printed.area_mm2,
                5e-4,
            ),
            (
                "midshaft perimeter (mm)",
                mid.perimeter * 1e3,
                printed.perimeter_mm,
                1.5e-3,
            ),
            ("solid I_min (mm⁴)", i_min * 1e12, printed.i_min, 2e-3),
            ("solid I_max (mm⁴)", i_max * 1e12, printed.i_max, 2e-3),
            (
                "cortical share",
                mid.cortical_area / mid.area,
                printed.share,
                8e-3,
            ),
            (
                "Bredt J (mm⁴)",
                mid.torsion_constant(Torsion::Bredt) * 1e12,
                printed.bredt,
                4e-3,
            ),
        ];
        for (what, value, want, slack) in found {
            println!("{name}: {what} {value:.5} (R18f {want})");
            assert!(
                agrees(value, want, slack),
                "{name}: {what} is {value}, R18f printed {want}"
            );
        }
        // The solid's volume by the mesh's own formula agrees.
        let mesh = atlas_bone(text, file, &Vector3::zeros())?;
        assert!((solid(&mesh)?.volume - mesh.signed_volume()).abs() < 1e-12);
    }
    Ok(())
}

/// R18f's profile of a bone: (distance from the proximal end, hollow I in
/// the anteroposterior plane, outer fibre in that direction) at 61 levels.
/// (distance from the proximal end, hollow I_ap, outer fibre c_ap).
type Level = (f64, f64, f64);

fn profile(geometry: &SegmentGeometry) -> Result<Vec<Level>, Box<dyn Error>> {
    geometry
        .stations
        .iter()
        .map(|station| {
            let section = station.sections[0].as_ref().ok_or("missing section")?;
            Ok((
                station.position,
                section.moment()[(0, 0)],
                section.reach_along_e1(),
            ))
        })
        .collect()
}

fn interpolate(profile: &[(f64, f64, f64)], x: f64, pick: fn(&(f64, f64, f64)) -> f64) -> f64 {
    let first = profile[0];
    let last = profile[profile.len() - 1];
    if x <= first.0 {
        return pick(&first);
    }
    for pair in profile.windows(2) {
        let (p0, p1) = (pair[0], pair[1]);
        if p0.0 <= x && x <= p1.0 {
            let t = (x - p0.0) / (p1.0 - p0.0);
            return pick(&p0) + t * (pick(&p1) - pick(&p0));
        }
    }
    pick(&last)
}

#[test]
fn the_two_kilogram_hold_matches_r18f_on_these_sections() -> TestResult {
    // R18f section 4.3, the daily case: upper arm vertical, forearm
    // horizontal, 2 kg at the hand's centre of mass and nothing else. The
    // humerus carries W × lever at every level; the forearm bones are a
    // cantilever from the elbow, side by side, M(x) = W (lever − x). The
    // moment-area integrals of `r18f_bones.py` (`bend`), on the sections
    // found here.
    let texts = Texts::atlas()?;
    let fractions = station_fractions(60);
    let humerus = alone(&texts.humerus, HUMERUS_FILE, 4.4e-3, &fractions)?;
    let ulna = alone(&texts.ulna, ULNA_FILE, 2.5e-3, &fractions)?;
    let radius = alone(&texts.radius, RADIUS_FILE, 2.5e-3, &fractions)?;
    let (ph, pu, pr) = (profile(&humerus)?, profile(&ulna)?, profile(&radius)?);
    let definition: ArmDefinition = serde_json::from_str(ATLAS_ARM_JSON)?;
    let body = |name: &str| {
        definition
            .bodies
            .iter()
            .find(|b| b.name == name)
            .ok_or("no body")
    };
    let model_lever = (Vector3::from(body("ulna")?.joint_centre)
        - Vector3::from(body("hand")?.centre_of_mass))
    .norm();
    println!("lever, elbow centre to the hand's centre of mass: {model_lever:.4} m (R18f 0.314)");
    // R18f took the lever of the atlas hand. Carpus round 2 moved the hand
    // 1.8 mm distal to its seated place (and 4.9 mm across), so the model's
    // lever is 0.3157 m; R18f's own numbers are reproduced with its lever.
    assert!((model_lever - 0.314).abs() < 0.0025);
    let lever = 0.314;
    let e = 17.9e9;
    let w = 2.0 * 9.80665;
    let (len_h, a) = (humerus.length, 0.5 * (ulna.length + radius.length));
    let steps = 400;
    let (mut th_h, mut eps_h) = (0.0, 0.0_f64);
    for k in 0..steps {
        let (x0, x1) = (
            len_h * (0.02 + 0.96 * k as f64 / steps as f64),
            len_h * (0.02 + 0.96 * (k + 1) as f64 / steps as f64),
        );
        let xm = 0.5 * (x0 + x1);
        let i = interpolate(&ph, xm, |p| p.1);
        th_h += w * lever / (e * i) * (x1 - x0);
        if (0.25 * len_h..=0.75 * len_h).contains(&xm) {
            eps_h = eps_h.max(w * lever * interpolate(&ph, xm, |p| p.2) / (e * i));
        }
    }
    let (mut th_f, mut de_f, mut eps_f) = (0.0, 0.0, 0.0_f64);
    for k in 0..steps {
        let (x0, x1) = (
            a * (0.02 + 0.96 * k as f64 / steps as f64),
            a * (0.02 + 0.96 * (k + 1) as f64 / steps as f64),
        );
        let xm = 0.5 * (x0 + x1);
        let i = interpolate(&pu, xm, |p| p.1) + interpolate(&pr, xm, |p| p.1);
        let kappa = (w * (lever - xm)).max(0.0) / (e * i);
        th_f += kappa * (x1 - x0);
        de_f += kappa * (a - xm) * (x1 - x0);
        if (0.25 * a..=0.75 * a).contains(&xm) {
            let c = interpolate(&pu, xm, |p| p.2).max(interpolate(&pr, xm, |p| p.2));
            eps_f = eps_f.max(kappa * c);
        }
    }
    let hand = th_h * lever + de_f + th_f * (lever - a);
    let rows = [
        ("humerus rotation (°)", th_h.to_degrees(), 0.69, 0.008),
        ("humerus peak strain (µε)", eps_h * 1e6, 625.0, 0.016),
        ("forearm rotation (°)", th_f.to_degrees(), 1.22, 0.006),
        ("wrist deflection (mm)", de_f * 1e3, 2.58, 0.004),
        ("forearm peak strain (µε)", eps_f * 1e6, 920.0, 0.011),
        ("hand displaced (mm)", hand * 1e3, 7.8, 0.01),
    ];
    for (what, value, want, slack) in rows {
        println!("{what}: {value:.4} (R18f {want})");
        assert!(
            agrees(value, want, slack),
            "{what} is {value}, R18f printed {want}"
        );
    }
    // Torsion over the humeral diaphysis (60 % of the length), R18f 4.4:
    // 0.24° per N·m (Bredt) and 0.20° (polar), with G = 3.3 GPa.
    let mid = humerus.stations[30].sections[0]
        .as_ref()
        .ok_or("no midshaft")?;
    for (torsion, want) in [(Torsion::Bredt, 0.24), (Torsion::Polar, 0.20)] {
        let per = (0.6 * len_h / (3.3e9 * mid.torsion_constant(torsion))).to_degrees();
        println!("humerus twist per N·m, {torsion:?}: {per:.4}° (R18f {want})");
        assert!(agrees(per, want, 0.025), "{torsion:?}: {per}");
    }
    Ok(())
}

/// The arm of the curls with every body nearly massless: the weight alone.
fn weight_alone(load: f64) -> Result<Arm, Box<dyn Error>> {
    let mut definition: ArmDefinition = serde_json::from_str(ATLAS_ARM_JSON)?;
    for body in &mut definition.bodies {
        body.mass = 1e-9;
        body.inertia = [[1e-12, 0.0, 0.0], [0.0, 1e-12, 0.0], [0.0, 0.0, 1e-12]];
    }
    Ok(Arm::assemble(
        definition.holding(&HELD_JOINTS).carrying("grip", load)?,
        Tendon::Rigid,
    )?)
}

fn hold(arm: &Arm, bones: &ArmBones, elbow: f64) -> Result<BoneFrame, Box<dyn Error>> {
    let zero = DVector::zeros(1);
    let tensions = vec![0.0; arm.model.muscles().len()];
    Ok(bones.analyse(
        arm,
        &DVector::from_element(1, elbow),
        &zero,
        &zero,
        &tensions,
    )?)
}

#[test]
fn the_whole_post_processor_holds_two_kilograms_near_r18f() -> TestResult {
    // The same hold, but every number from the skeleton: the elbow at 90°
    // (the atlas humerus hangs a little forward of vertical), the weight at
    // the grip, the section loads from the free bodies beyond each cut, the
    // forearm cut square to its own axis with both bones in the plane, and
    // bending in whatever direction the load bends it. Within 15 % of
    // R18f's 625 and 920 microstrain, and of its 7.8 mm, on R18f's own
    // assumptions (a uniform 2.5 mm forearm wall); then with the walls
    // measured in bone round 2.
    let texts = Texts::read()?;
    let arm = weight_alone(2.0)?;
    // R18f's numbers twist the forearm as parallel tubes: like for like.
    let r18f = BoneAssumptions::tubes(BoneAssumptions::r18f(BoneAssumptions::central(), 2.5e-3));
    for (name, assumptions) in BoneAssumptions::range() {
        let measured = hold(
            &arm,
            &ArmBones::new(&arm, &texts.files(), assumptions)?,
            90.0_f64.to_radians(),
        )?;
        println!(
            "measured forearm walls, {name}: humerus peak {:+.0}/{:+.0} µε, rotation {:.3}°; \
             forearm peak {:+.0}/{:+.0} µε ({}), rotation {:.3}°, hand {:.2} mm",
            measured.humerus_peak.tension * 1e6,
            measured.humerus_peak.compression * 1e6,
            measured.humerus_peak.rotation.to_degrees(),
            measured.forearm_peak.tension * 1e6,
            measured.forearm_peak.compression * 1e6,
            if measured.forearm_peak.member == 0 {
                "ulna"
            } else {
                "radius"
            },
            measured.forearm_peak.rotation.to_degrees(),
            measured.hand_error.norm() * 1e3
        );
    }
    let bones = ArmBones::new(&arm, &texts.files(), r18f)?;
    let frame = hold(&arm, &bones, 90.0_f64.to_radians())?;
    let (h, f) = (frame.humerus_peak, frame.forearm_peak);
    let h_strain = h.tension.max(-h.compression);
    let f_strain = f.tension.max(-f.compression);
    print_frame(0.0, 90.0_f64.to_radians(), &frame);
    println!(
        "humerus: peak {:.0} µε at {:.2} of its length, rotation {:.3}°; forearm: peak {:.0} µε \
         (member {}) at {:.2}, rotation {:.3}°; hand {:.2} mm; elbow reaction {:.1} N",
        h_strain * 1e6,
        h.fraction,
        h.rotation.to_degrees(),
        f_strain * 1e6,
        f.member,
        f.fraction,
        f.rotation.to_degrees(),
        frame.hand_error.norm() * 1e3,
        f.joint_force
    );
    assert!(agrees(h_strain * 1e6, 625.0, 0.15));
    assert!(agrees(f_strain * 1e6, 920.0, 0.15));
    assert!(agrees(frame.hand_error.norm() * 1e3, 7.8, 0.15));
    // The elbow carries the weight: 19.6 N.
    assert!((f.joint_force - 2.0 * 9.80665).abs() < 1e-3);
    // Twice the load, twice everything (the post-processor is linear).
    let heavier = weight_alone(4.0)?;
    let bones4 = ArmBones::new(&heavier, &texts.files(), r18f)?;
    let twice = hold(&heavier, &bones4, 90.0_f64.to_radians())?;
    assert!((twice.hand_error.norm() / frame.hand_error.norm() - 2.0).abs() < 1e-6);
    Ok(())
}

/// The nine-muscle line model of the tissue curl, with `load` in the hand.
fn line_model(load: f64) -> Result<Arm, Box<dyn Error>> {
    line_model_moving(load, &["elbow_flexion"])
}

/// Tissue round 23: [`line_model`] moving the coordinates `moving` (a
/// recording's: the elbow, and the forearm's rotation when the run turned
/// it).
fn line_model_moving<S: AsRef<str>>(load: f64, moving: &[S]) -> Result<Arm, Box<dyn Error>> {
    let tissue = TissueDefinition::atlas()?;
    let definition: ArmDefinition = serde_json::from_str(ATLAS_ARM_JSON)?;
    let names: Vec<&str> = tissue.muscles.iter().map(|m| m.name.as_str()).collect();
    Ok(Arm::assemble(
        held_line_definition(
            &definition,
            &tissue,
            &names,
            &biomech_arm::tissue_elbow::held_except(moving),
            load,
            common::hand::hand(),
        )?,
        Tendon::Rigid,
    )?)
}

#[test]
fn the_point_forces_of_every_path_sum_to_its_link_forces() -> TestResult {
    // Every muscle of the atlas arm, in the atlas pose and with the elbow
    // bent: the forces at fixed and tangent points, summed per link, are the
    // path's own spatial forces.
    let arm = Arm::atlas(Tendon::Rigid)?;
    let skeleton = arm.model.skeleton();
    let mut q = arm.reference_pose();
    for bend in [0.0, 1.2] {
        if let Some(elbow) = arm.coordinate("elbow_flexion") {
            q[elbow] = arm.reference_pose()[elbow] + bend;
        }
        let kinematics = skeleton.kinematics(&q)?;
        for muscle in arm.model.muscles() {
            let wanted = muscle.path.unit_tension_forces(skeleton, &kinematics)?;
            let mut summed = vec![nalgebra::Vector6::zeros(); skeleton.link_count()];
            for load in path_point_forces(&muscle.path, &kinematics)? {
                summed[load.link] +=
                    kinematics.force_on_link(load.link, &load.force, &load.point)?;
            }
            for (found, want) in summed.iter().zip(&wanted.forces) {
                assert!((found - want).amax() < 1e-12, "{}", muscle.name);
            }
        }
    }
    Ok(())
}

#[test]
fn the_section_loads_balance_the_skeletons_inverse_dynamics() -> TestResult {
    // In a moving state of the line curl, the moment across the elbow
    // (inertia, weight and the muscles on the forearm) about the elbow's
    // axis is what the hinge can carry about its axis: only the joint's
    // damping. Each body's mass, centre of mass and inertia are carried
    // exactly (the line along the bone plus its zero-mass second-moment
    // sets), so what is left is the finite differences' error.
    let texts = Texts::read()?;
    let arm = line_model(2.0)?;
    let bones = ArmBones::new(&arm, &texts.files(), BoneAssumptions::central())?;
    let plan = CurlPlan::atlas_lift();
    let settings = ElbowSettings::default();
    let damped = arm
        .model
        .clone()
        .with_damping(DVector::from_element(1, settings.joint_damping))?;
    let samples = line_curl(&damped, &plan, settings.tracking, 0.001, 50)?;
    let skeleton = damped.skeleton();
    let link = bones.forearm.links.members[0];
    let mut worst: f64 = 0.0;
    let mut scale: f64 = 0.0;
    for sample in &samples {
        let q = DVector::from_element(1, sample.q);
        let qd = DVector::from_element(1, sample.qd);
        // The skeleton's own acceleration in that state, from the muscles'
        // tensions and the damping.
        let tensions = sample.pulls.clone();
        let mut muscle_torque = 0.0;
        for (t, m) in tensions.iter().zip(damped.muscles()) {
            muscle_torque += t * m.path.state(skeleton, &q)?.moment_arms[0];
        }
        let damping = -settings.joint_damping * sample.qd;
        let bias = skeleton.inverse_dynamics(&q, &qd, &DVector::zeros(1), &[])?[0];
        let inertia = skeleton.mass_matrix(&q)?[(0, 0)];
        let qdd = (muscle_torque + damping - bias) / inertia;
        let frame = bones.analyse(&arm, &q, &qd, &DVector::from_element(1, qdd), &tensions)?;
        // Moment across the elbow about the elbow centre (the ulna link's
        // origin), along the elbow's axis, in the ulna's frame.
        let kinematics = skeleton.kinematics(&q)?;
        let rotation = kinematics.rotation(link)?;
        let axis = rotation.transpose()
            * skeleton
                .joint_axis(&kinematics, link)?
                .ok_or("the elbow does not turn")?;
        let joint = frame.forearm.joint;
        let about = joint.moment + bones.forearm.geometry.origin.cross(&joint.force);
        worst = worst.max((about.dot(&axis) - damping).abs());
        scale = scale.max(muscle_torque.abs());
    }
    println!(
        "largest moment about the elbow axis not accounted for: {worst:.4} N·m of {scale:.1} N·m"
    );
    assert!(worst < 1e-3 * scale, "{worst} N·m");
    Ok(())
}

fn print_frame(time: f64, q: f64, frame: &BoneFrame) {
    let (h, f) = (frame.humerus_peak, frame.forearm_peak);
    println!(
        "{time:5.2} {:6.1}° | humerus {:+5.0}/{:+5.0} µε at {:.2}, rot {:.3}°, twist {:+.3}°, shoulder {:5.0} N | \
         forearm {:+5.0}/{:+5.0} µε ({}) at {:.2}, rot {:.3}°, twist {:+.3}°, elbow {:5.0} N | hand {:5.2} mm \
         (humerus {:.2}, forearm {:.2})",
        q.to_degrees(),
        h.tension * 1e6,
        h.compression * 1e6,
        h.fraction,
        h.rotation.to_degrees(),
        h.twist.to_degrees(),
        h.joint_force,
        f.tension * 1e6,
        f.compression * 1e6,
        if f.member == 0 { "ulna" } else { "radius" },
        f.fraction,
        f.rotation.to_degrees(),
        f.twist.to_degrees(),
        f.joint_force,
        frame.hand_error.norm() * 1e3,
        frame.humerus.world_displacement.norm() * 1e3,
        frame.forearm.world_displacement.norm() * 1e3
    );
}

fn print_peaks(label: &str, p: &RunPeaks) {
    println!(
        "{label}: humerus {:+.0} µε at {:.2} s, forearm {:+.0} µε ({}) at {:.2} s; shear {:.0} / {:.0} µε; \
         hand {:.3} mm at {:.2} s; rotation {:.3}° / {:.3}°, twist {:+.3}° / {:+.3}°",
        p.humerus.0 * 1e6,
        p.humerus.1,
        p.forearm.0 * 1e6,
        p.forearm_bone(),
        p.forearm.1,
        p.humerus_shear * 1e6,
        p.forearm_shear * 1e6,
        p.hand.0 * 1e3,
        p.hand.1,
        p.humerus_rotation.0.to_degrees(),
        p.forearm_rotation.0.to_degrees(),
        p.humerus_twist.0.to_degrees(),
        p.forearm_twist.0.to_degrees(),
    );
}

/// R18f's (bone round 1's) three sets, with its judged forearm walls: 2.5 mm
/// central, 1.5 soft, 3.5 stiff, uniform along the shaft; the forearm
/// twisting as parallel tubes, and the humerus's soft and stiff walls
/// `tingart2003`'s ±1 SD (3.4 and 5.4 mm), as before bone round 3.
fn r18f_sets() -> [(&'static str, BoneAssumptions); 3] {
    let old = |set: BoneAssumptions, forearm: f64, humerus: f64| {
        BoneAssumptions::tubes(BoneAssumptions::tingart(
            BoneAssumptions::r18f(set, forearm),
            humerus,
        ))
    };
    [
        ("soft", old(BoneAssumptions::soft(), 1.5e-3, 3.4e-3)),
        ("central", old(BoneAssumptions::central(), 2.5e-3, 3.86e-3)),
        ("stiff", old(BoneAssumptions::stiff(), 3.5e-3, 5.4e-3)),
    ]
}

/// Bone round 2's sets: the measured forearm walls, the forearm twisting as
/// parallel tubes, the humerus's soft and stiff walls Tingart's ±1 SD.
fn round2_sets() -> [(&'static str, BoneAssumptions); 3] {
    let old = |set: BoneAssumptions, humerus: f64| {
        BoneAssumptions::tubes(BoneAssumptions::tingart(set, humerus))
    };
    [
        ("soft", old(BoneAssumptions::soft(), 3.4e-3)),
        ("central", old(BoneAssumptions::central(), 3.86e-3)),
        ("stiff", old(BoneAssumptions::stiff(), 5.4e-3)),
    ]
}

fn check_range(range: &BoneRange) {
    // Nothing near yield, and every number finite; the soft set strains and
    // displaces at least as much as the central, the central as the stiff.
    for peaks in &range.peaks {
        for value in [peaks.humerus.0, peaks.forearm.0, peaks.hand.0] {
            assert!(value.is_finite());
        }
        assert!(peaks.humerus.0.abs() < 0.0067 && peaks.forearm.0.abs() < 0.0067);
    }
    assert_eq!(range.names, vec!["soft", "central", "stiff"]);
    for pair in range.peaks.windows(2) {
        assert!(pair[0].forearm.0.abs() >= pair[1].forearm.0.abs());
        assert!(pair[0].hand.0 >= pair[1].hand.0);
    }
}

/// The committed 2 kg curl's states on its line model.
fn recorded_curl() -> Result<(Arm, Vec<ArmState>), Box<dyn Error>> {
    let path = workspace().join("models/arm/recordings/elbow-curl.kenrun");
    let recording = Recording::from_bytes(&std::fs::read(path)?)?;
    let load = recording.header.load.as_ref().map_or(2.0, |l| l.mass);
    // The forearm segment is the ulna and the radius as one beam: a run that
    // turned the forearm (tissue round 23) is read with the elbow alone.
    let arm = line_model(load)?;
    let states = recording_states(&arm, &recording.keeping(&["elbow_flexion"]))?;
    Ok((arm, states))
}

#[test]
fn the_recorded_tissue_curl() -> TestResult {
    // The committed 2 kg curl (`models/arm/recordings/elbow-curl.kenrun`):
    // the elbow angle of each frame, its speed and acceleration by central
    // differences, and each body's pull applied along its line muscle. The
    // soft, central and stiff sets side by side, as every tissue run now
    // prints them; then R18f's judged forearm walls for comparison.
    let texts = Texts::read()?;
    let (arm, states) = recorded_curl()?;
    let bones = ArmBones::new(&arm, &texts.files(), BoneAssumptions::central())?;
    println!("time  elbow  | humerus tension/compression ... | forearm ... | hand error");
    for state in &states {
        let frame = bones.analyse(&arm, &state.q, &state.qd, &state.qdd, &state.tensions)?;
        print_frame(state.time, state.q[0], &frame);
    }
    let range = BoneRange::of_run(&arm, &texts.files(), &states)?;
    print!("{}", range.report());
    for (name, peaks) in range.names.iter().zip(&range.peaks) {
        print_peaks(&format!("tissue curl, {name}"), peaks);
    }
    check_range(&range);
    let before = BoneRange::with_sets(&arm, &texts.files(), &states, &r18f_sets())?;
    for (name, peaks) in before.names.iter().zip(&before.peaks) {
        print_peaks(&format!("tissue curl, R18f's forearm walls, {name}"), peaks);
    }
    let round2 = BoneRange::with_sets(&arm, &texts.files(), &states, &round2_sets())?;
    for (name, peaks) in round2.names.iter().zip(&round2.peaks) {
        print_peaks(&format!("tissue curl, bone round 2's sets, {name}"), peaks);
    }
    let tube_sets = BoneAssumptions::range().map(|(name, set)| (name, BoneAssumptions::tubes(set)));
    let tubes = BoneRange::with_sets(&arm, &texts.files(), &states, &tube_sets)?;
    for (name, peaks) in tubes.names.iter().zip(&tubes.peaks) {
        print_peaks(
            &format!("tissue curl, this round's walls as tubes, {name}"),
            peaks,
        );
    }
    // The measured walls are thicker than R18f's 2.5 mm: the forearm strains
    // less.
    let (now, then) = (
        range.set("central").ok_or("no central set")?,
        before.set("central").ok_or("no central set")?,
    );
    assert!(now.forearm.0.abs() < then.forearm.0.abs());
    // The humerus is not changed by the forearm's walls.
    assert!((now.humerus.0 - then.humerus.0).abs() < 1e-12);
    Ok(())
}

/// The line model's own 2 kg curl (`tissue_elbow::line_curl`, the plan of
/// `atlas_lift.rs`), sampled every 5 ms; accelerations by central
/// differences of the sampled speeds.
fn line_curl_states() -> Result<(Arm, Vec<ArmState>), Box<dyn Error>> {
    let arm = line_model(2.0)?;
    let settings = ElbowSettings::default();
    let model = arm
        .model
        .clone()
        .with_damping(DVector::from_element(1, settings.joint_damping))?;
    let samples = line_curl(&model, &CurlPlan::atlas_lift(), settings.tracking, 0.001, 5)?;
    let times: Vec<f64> = samples.iter().map(|s| s.time).collect();
    let speeds: Vec<f64> = samples.iter().map(|s| s.qd).collect();
    let accelerations = differentiate(&times, &speeds);
    let states: Vec<ArmState> = samples
        .iter()
        .zip(&accelerations)
        .map(|(sample, &(qdd, _))| ArmState {
            time: sample.time,
            q: DVector::from_element(1, sample.q),
            qd: DVector::from_element(1, sample.qd),
            qdd: DVector::from_element(1, qdd),
            tensions: sample.pulls.clone(),
        })
        .collect();
    Ok((arm, states))
}

#[test]
fn the_line_model_curl() -> TestResult {
    let texts = Texts::read()?;
    let (arm, states) = line_curl_states()?;
    let bones = ArmBones::new(&arm, &texts.files(), BoneAssumptions::central())?;
    for state in states.iter().step_by(10) {
        let frame = bones.analyse(&arm, &state.q, &state.qd, &state.qdd, &state.tensions)?;
        print_frame(state.time, state.q[0], &frame);
    }
    let range = BoneRange::of_run(&arm, &texts.files(), &states)?;
    print!("{}", range.report());
    for (name, peaks) in range.names.iter().zip(&range.peaks) {
        print_peaks(&format!("line curl, {name}"), peaks);
    }
    check_range(&range);
    let before = BoneRange::with_sets(&arm, &texts.files(), &states, &r18f_sets())?;
    for (name, peaks) in before.names.iter().zip(&before.peaks) {
        print_peaks(&format!("line curl, R18f's forearm walls, {name}"), peaks);
    }
    let round2 = BoneRange::with_sets(&arm, &texts.files(), &states, &round2_sets())?;
    for (name, peaks) in round2.names.iter().zip(&round2.peaks) {
        print_peaks(&format!("line curl, bone round 2's sets, {name}"), peaks);
    }
    Ok(())
}

#[test]
fn the_budget_rides_in_the_recordings_header() -> TestResult {
    // The committed recording with the budget in its header: written and
    // read back unchanged, and a recording without it still reads as before.
    let texts = Texts::read()?;
    let path = workspace().join("models/arm/recordings/elbow-curl.kenrun");
    let bytes = std::fs::read(path)?;
    let mut recording = Recording::from_bytes(&bytes)?;
    let (arm, states) = recorded_curl()?;
    let range = BoneRange::of_run(&arm, &texts.files(), &states)?;
    let record = range.record();
    assert_eq!(record.sets.len(), 3);
    assert_eq!(record.times.len(), recording.frames.len());
    for set in &record.sets {
        assert_eq!(set.hand_error.len(), recording.frames.len());
    }
    // Since tissue round 16 the committed recording is written by a curl
    // that carries the budget already; take it off for the "without" case.
    recording.header.bone_error = None;
    let without = recording.to_bytes()?;
    recording.header.bone_error = Some(record.clone());
    let with = recording.to_bytes()?;
    let read = Recording::from_bytes(&with)?;
    assert_eq!(read.header.bone_error.as_ref(), Some(&record));
    // Without a budget nothing is written for it.
    assert!(!String::from_utf8_lossy(&without).contains("bone_error"));
    assert_eq!(Recording::from_bytes(&without)?.header.bone_error, None);
    let report = range.report();
    for word in ["soft / central / stiff", "hand error", "µε"] {
        assert!(report.contains(word), "{report}");
    }
    Ok(())
}

#[test]
fn the_forearm_twists_as_a_joined_frame() -> TestResult {
    // Bone round 2, owner's item 4: the forearm's twist at the wrist per
    // N·m about its axis, as the post-processor's parallel tubes and as a
    // frame of the two bones joined as the anatomy joins them (R18d's laws).
    let texts = Texts::read()?;
    let arm = line_model(2.0)?;
    println!(
        "| set | parallel tubes (°/N·m) | rigid ends | anatomical, held distally: DRUJ 18 / 21 / 24 \
         N/mm, IOM 39 N/mm | DRUJ 21, IOM slack | held proximally, DRUJ 21, IOM 39 |\n\
         |---|---|---|---|---|---|"
    );
    for (name, assumptions) in BoneAssumptions::range() {
        let bones = ArmBones::new(&arm, &texts.files(), assumptions)?;
        let geometry = &bones.forearm.geometry;
        let settings = &assumptions.beam;
        let deg = |rad: f64| rad.to_degrees();
        let tubes = parallel_tubes_twist(geometry, settings)?;
        let rigid = forearm_twist(geometry, settings, &Joining::RigidEnds)?;
        let anatomical = |druj: f64, membrane: f64, hold: PronationHold| {
            forearm_twist(
                geometry,
                settings,
                &Joining::Anatomical {
                    druj,
                    membrane,
                    hold,
                },
            )
        };
        let distal: Vec<f64> = [18e3, 21e3, 24e3]
            .iter()
            .map(|&k| anatomical(k, 39e3, PronationHold::Distal))
            .collect::<Result<_, _>>()?;
        let slack = anatomical(21e3, 0.0, PronationHold::Distal)?;
        let proximal = anatomical(21e3, 39e3, PronationHold::Proximal)?;
        println!(
            "| {name} | {:.3} | {:.3} ({:.2}×) | {:.3} / {:.3} / {:.3} ({:.2}×) | {:.3} | {:.3} ({:.2}×) |",
            deg(tubes),
            deg(rigid),
            rigid / tubes,
            deg(distal[0]),
            deg(distal[1]),
            deg(distal[2]),
            distal[1] / tubes,
            deg(slack),
            deg(proximal),
            proximal / tubes
        );
        // Joined rigidly at both ends, the frame is stiffer than the tubes;
        // every twist is finite and positive.
        assert!(rigid > 0.0 && rigid < tubes);
        for twist in distal.iter().chain([&slack, &proximal]) {
            assert!(twist.is_finite() && *twist > 0.0);
        }
    }
    Ok(())
}

/// One number of `tools/research/bone2/multis_walls_summary.csv`: the
/// `column` of the row for `bone`, `group` and `quantity`.
fn summary_value(
    rows: &[Vec<String>],
    bone: &str,
    group: &str,
    quantity: &str,
    column: usize,
) -> Result<f64, Box<dyn Error>> {
    let row = rows
        .iter()
        .find(|r| r.len() > column && r[0] == bone && r[1] == group && r[2] == quantity)
        .ok_or_else(|| format!("no row {bone}, {group}, {quantity}"))?;
    Ok(row[column].parse()?)
}

#[test]
fn the_forearm_walls_are_the_measured_ones() -> TestResult {
    // The constants in `bone_strain` are the CT measurements of bone round
    // 2 (`tools/research/bone2/`, reproduced by its `run.sh`): the donors'
    // mean model-equivalent wall over 20–80 % of each bone (central), the
    // thinnest and thickest donor (soft, stiff), and each tenth's mean over
    // the six tenths' mean (the profile), to the digits written.
    let text =
        std::fs::read_to_string(workspace().join("tools/research/bone2/multis_walls_summary.csv"))?;
    let rows: Vec<Vec<String>> = text
        .lines()
        .map(|line| line.split(',').map(str::to_owned).collect())
        .collect();
    let diaphysis = "diaphysis 0.2-0.8";
    // The humerus: the donors' mean 60-200 mm above the distal end, and
    // since bone round 3 its thinnest and thickest for the soft and stiff
    // ends.
    let humerus = "60-200 mm from the distal end";
    for (set, column) in [
        (BoneAssumptions::central(), 3),
        (BoneAssumptions::soft(), 5),
        (BoneAssumptions::stiff(), 6),
    ] {
        let want = summary_value(&rows, "humerus", humerus, "t_eq_mm", column)?;
        println!("humerus: {want} mm (column {column})");
        assert!((set.humerus_wall * 1e3 - want).abs() < 0.005);
    }
    for (bone, central, soft, stiff, profile) in [
        (
            "ulna",
            BoneAssumptions::central().ulna_wall,
            BoneAssumptions::soft().ulna_wall,
            BoneAssumptions::stiff().ulna_wall,
            &ULNA_WALL_PROFILE,
        ),
        (
            "radius",
            BoneAssumptions::central().radius_wall,
            BoneAssumptions::soft().radius_wall,
            BoneAssumptions::stiff().radius_wall,
            &RADIUS_WALL_PROFILE,
        ),
    ] {
        let mean = summary_value(&rows, bone, diaphysis, "t_eq_mm", 3)?;
        let lowest = summary_value(&rows, bone, diaphysis, "t_eq_mm", 5)?;
        let highest = summary_value(&rows, bone, diaphysis, "t_eq_mm", 6)?;
        println!("{bone}: central {mean} mm, lowest {lowest}, highest {highest}");
        assert!((central * 1e3 - mean).abs() < 0.005);
        assert!((soft * 1e3 - lowest).abs() < 0.005);
        assert!((stiff * 1e3 - highest).abs() < 0.005);
        let tenths: Vec<f64> = (2..8)
            .map(|k| {
                let group = format!("{:.1}-{:.1}", f64::from(k) / 10.0, f64::from(k + 1) / 10.0);
                summary_value(&rows, bone, &group, "t_eq_mm", 3)
            })
            .collect::<Result<_, _>>()?;
        let average = tenths.iter().sum::<f64>() / tenths.len() as f64;
        for ((at, factor), tenth) in profile.iter().zip(&tenths) {
            println!("{bone} at {at}: {tenth} mm, factor {factor}");
            assert!((factor - tenth / average).abs() < 5e-4);
        }
    }
    Ok(())
}

#[test]
fn the_hand_turns_with_the_radius_of_the_joined_forearm() -> TestResult {
    // Bone round 3: the hand's twist from the forearm as a joined frame,
    // pronation held at the model's pronation joint (its centre, at the
    // radial head), against the parallel tubes. The carried torques sum to
    // each station's torque; the strains are the tubes' own (only the
    // deflection's twist changes); the frame twists the same way as the
    // tubes, and further.
    let texts = Texts::read()?;
    let arm = line_model(2.0)?;
    println!("| set, elbow | hand, tubes (mm) | hand, frame (mm) | twist, tubes (°) | twist, frame (°) |");
    for (name, frame_set) in BoneAssumptions::range() {
        let frame_bones = ArmBones::new(&arm, &texts.files(), frame_set)?;
        let tube_bones = ArmBones::new(&arm, &texts.files(), BoneAssumptions::tubes(frame_set))?;
        assert!(frame_bones.forearm_frame.is_some() && tube_bones.forearm_frame.is_none());
        if let Some(frame) = &frame_bones.forearm_frame {
            // A unit torque at the radius's distal end, as bone round 2's
            // table, with the hold at the joint.
            let mut unit = [
                vec![0.0; frame.stations(0).len()],
                vec![0.0; frame.stations(1).len()],
            ];
            if let Some(last) = unit[1].last_mut() {
                *last = 1.0;
            }
            let turns = frame.turns(&unit)?;
            let per = turns[1].last().copied().unwrap_or(0.0);
            let tubes = parallel_tubes_twist(&frame_bones.forearm.geometry, &frame_set.beam)?;
            println!(
                "{name}: held at the joint, {:.3} °/N·m at the wrist ({:.2}× the tubes' {:.3})",
                per.to_degrees(),
                per / tubes,
                tubes.to_degrees()
            );
            assert!(per > tubes);
        }
        for elbow in [30.0_f64, 90.0, 130.0] {
            let framed = hold(&arm, &frame_bones, elbow.to_radians())?;
            let tubed = hold(&arm, &tube_bones, elbow.to_radians())?;
            for (station, torques) in framed.forearm.carried_torques.iter().enumerate() {
                let sum: f64 = torques.iter().sum();
                let torque = framed.forearm.strains[station].torque;
                assert!((sum - torque).abs() <= 1e-9 * (1.0 + torque.abs()));
            }
            // Since bone round 4 the frame sets each bone's own strain; the
            // section loads, the shared bending and the humerus are the
            // tubes'.
            assert_eq!(framed.forearm.loads, tubed.forearm.loads);
            for (f, t) in framed.forearm.strains.iter().zip(&tubed.forearm.strains) {
                assert_eq!(
                    (f.axial, f.torque, f.bending, f.curvature, f.twist_rate),
                    (t.axial, t.torque, t.bending, t.curvature, t.twist_rate)
                );
            }
            assert_eq!(framed.humerus, tubed.humerus);
            println!(
                "| {name}, {elbow}° | {:.3} | {:.3} | {:+.4} | {:+.4} |",
                tubed.hand_error.norm() * 1e3,
                framed.hand_error.norm() * 1e3,
                tubed.forearm_peak.twist.to_degrees(),
                framed.forearm_peak.twist.to_degrees()
            );
            assert!(framed.hand_error.norm().is_finite());
            let (t, f) = (tubed.forearm_peak.twist, framed.forearm_peak.twist);
            if t.abs() > 1e-6 {
                assert!(t * f > 0.0 && f.abs() > t.abs(), "{t} against {f}");
            }
        }
    }
    Ok(())
}

/// Each forearm bone's largest axial shaft strain in size, signed
/// (compression negative), with its time; and its largest shear strain:
/// `[ulna, radius]`.
type BonePeaks = ([(f64, f64); 2], [f64; 2]);

/// [`BonePeaks`] over `states`.
fn forearm_bone_peaks(
    arm: &Arm,
    bones: &ArmBones,
    states: &[ArmState],
) -> Result<BonePeaks, Box<dyn Error>> {
    let mut peaks = [(0.0_f64, 0.0); 2];
    let mut shear = [0.0_f64; 2];
    for state in states {
        let frame = bones.analyse(arm, &state.q, &state.qd, &state.qdd, &state.tensions)?;
        let stations = &bones.forearm.geometry.stations;
        for (station, strain) in stations.iter().zip(&frame.forearm.strains) {
            for (member, (section, s)) in station.sections.iter().zip(&strain.members).enumerate() {
                let (Some(section), Some(s)) = (section, s) else {
                    continue;
                };
                if !(SHAFT[0]..=SHAFT[1]).contains(&section.fraction) {
                    continue;
                }
                if s.extreme().abs() > peaks[member].0.abs() {
                    peaks[member] = (s.extreme(), state.time);
                }
                shear[member] = shear[member].max(s.shear);
            }
        }
    }
    Ok((peaks, shear))
}

#[test]
fn the_joined_frame_bends_the_forearm_bones() -> TestResult {
    // Bone round 4: the forearm's strains take what the joined frame puts
    // in each bone (its torsion, and the bending, stretch and shear with
    // which the pivots make the two bones share the torque) in place of the
    // parallel tubes' shares.
    //
    // First, the frame carries the whole torque and nothing else: with the
    // membrane slack (no spring crossing the shaft's cuts), the two bones'
    // loads at each shaft station add up to the section's torque about its
    // reference point, with no net force or bending, in the 2 kg hold.
    let texts = Texts::read()?;
    let arm = weight_alone(2.0)?;
    let slack = BoneAssumptions {
        forearm_torsion: ForearmTorsion::Frame {
            druj: 21e3,
            membrane: 0.0,
        },
        ..BoneAssumptions::central()
    };
    let bones = ArmBones::new(&arm, &texts.files(), slack)?;
    let frame = bones.forearm_frame.as_ref().ok_or("no frame")?;
    let geometry = &bones.forearm.geometry;
    for elbow in [30.0_f64, 90.0, 130.0] {
        let held = hold(&arm, &bones, elbow.to_radians())?;
        let answer = bones.frame_response(frame, &held.forearm)?;
        let mut worst = 0.0_f64;
        // The largest torque in the shaft, each bone's largest torsion and
        // bending moment from the frame, and the tubes' bending moment, N·m.
        let (mut torque, mut torsion, mut bending, mut shared) =
            (0.0_f64, [0.0_f64; 2], [0.0_f64; 2], 0.0_f64);
        for ((station, strain), own) in geometry
            .stations
            .iter()
            .zip(&held.forearm.strains)
            .zip(&answer.own)
        {
            let shaft = station
                .sections
                .iter()
                .flatten()
                .all(|s| (SHAFT[0]..=SHAFT[1]).contains(&s.fraction));
            if !shaft {
                continue;
            }
            let about = reference_point(station).ok_or("no reference point")?;
            let (mut force, mut moment) = (Vector3::zeros(), Vector3::zeros());
            torque = torque.max(strain.torque.abs());
            shared = shared.max(strain.bending.norm());
            for (bone, (section, load)) in station.sections.iter().zip(own).enumerate() {
                let (Some(section), Some(load)) = (section, load) else {
                    return Err("a shaft station without both bones".into());
                };
                let along = load.moment.dot(&geometry.axis);
                torsion[bone] = torsion[bone].max(along.abs());
                bending[bone] = bending[bone].max((load.moment - geometry.axis * along).norm());
                force += load.force;
                moment += load.moment + (section.centre - about).cross(&load.force);
            }
            // The proximal part's moment on the part beyond is minus the
            // internal torque; the net force is weighed at a 20 mm lever.
            let error = (moment + geometry.axis * strain.torque).norm() + force.norm() * 0.02;
            worst = worst.max(error / strain.torque.abs().max(1e-3));
        }
        println!(
            "hold at {elbow}°: the frame's loads against the torque, worst {worst:.2e}; largest \
             torque {torque:.3} N·m, carried in torsion by the ulna {:.2e} and the radius {:.3}; \
             the frame's bending in the ulna {:.2e} and the radius {:.2e}, against the section's \
             {shared:.3} N·m",
            torsion[0], torsion[1], bending[0], bending[1]
        );
        assert!(worst < 1e-4, "{worst}");
        assert!(
            bending.iter().chain(&torsion[..1]).all(|m| *m < 1e-9),
            "{bending:?}"
        );
    }

    // Then the committed recording and the line curl: each forearm bone's
    // peak shaft strain, the tubes against the frame, in every set.
    println!(
        "| run, set | ulna, tubes (µε) | ulna, frame | radius, tubes | radius, frame | forearm peak, \
         frame | shear, ulna, tubes / frame | shear, radius, tubes / frame |\n\
         |---|---|---|---|---|---|---|---|"
    );
    for (run, (arm, states)) in [
        ("tissue curl", recorded_curl()?),
        ("line curl", line_curl_states()?),
    ] {
        for (name, set) in BoneAssumptions::range() {
            let framed = ArmBones::new(&arm, &texts.files(), set)?;
            let tubed = ArmBones::new(&arm, &texts.files(), BoneAssumptions::tubes(set))?;
            let (with, with_shear) = forearm_bone_peaks(&arm, &framed, &states)?;
            let (without, without_shear) = forearm_bone_peaks(&arm, &tubed, &states)?;
            let mut peaks = RunPeaks::default();
            for state in &states {
                peaks.add(
                    state.time,
                    &framed.analyse(&arm, &state.q, &state.qd, &state.qdd, &state.tensions)?,
                );
            }
            println!(
                "| {run}, {name} | {:+.1} at {:.2} s | {:+.1} at {:.2} s | {:+.1} at {:.2} s | \
                 {:+.1} at {:.2} s | {:+.1} ({}) | {:.1} / {:.1} | {:.1} / {:.1} |",
                without[0].0 * 1e6,
                without[0].1,
                with[0].0 * 1e6,
                with[0].1,
                without[1].0 * 1e6,
                without[1].1,
                with[1].0 * 1e6,
                with[1].1,
                peaks.forearm.0 * 1e6,
                peaks.forearm_bone(),
                without_shear[0] * 1e6,
                with_shear[0] * 1e6,
                without_shear[1] * 1e6,
                with_shear[1] * 1e6,
            );
            for (bone, (w, o)) in with.iter().zip(&without).enumerate() {
                assert!(w.0.is_finite() && w.0.abs() < 0.0067, "{bone}: {}", w.0);
                // The frame changes every bone's peak, but by about 1 µε
                // (bone round 4: at most 0.6 µε). With pronation held at
                // the radial head the radius turns about the line from
                // its head to the DRUJ and carries the torque in torsion
                // alone: the pivots need no sideways force, and only the
                // membrane's pull bends the bones (with it slack, the
                // frame's bending is under 1e-9 N·m, above).
                assert!(w.0 != o.0, "{bone}");
                // Joint round 16 (the ulna's seat re-fitted, 3.91 mm, 2.34
                // and 0.81 mm): the ulna's 1.14 µε, and 1.72 µε merged with
                // the forearm share round, so the window is 2 µε.
                assert!((w.0 - o.0).abs() < 2e-6, "{bone}: {} against {}", w.0, o.0);
            }
            // So the torsion's shear moves from the ulna to the radius.
            assert!(with_shear[0] < without_shear[0] && with_shear[1] > without_shear[1]);
        }
    }
    Ok(())
}
