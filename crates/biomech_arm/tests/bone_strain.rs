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
//!
//! ```text
//! cargo test -p biomech_arm --test bone_strain -- --nocapture
//! ```

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod common;

use std::error::Error;
use std::path::{Path, PathBuf};

use biomech::bone::loads::path_point_forces;
use biomech::bone::material::IN_VIVO_CEILING;
use biomech::bone::section::{solid, station_fractions, Member, SegmentGeometry, Torsion, Wall};
use biomech::model::Tendon;
use biomech_arm::bone_strain::{
    atlas_bone, differentiate, ArmBones, BoneAssumptions, BoneFiles, BoneFrame, HUMERUS_FILE,
    RADIUS_FILE, ULNA_FILE,
};
use biomech_arm::definition::ArmDefinition;
use biomech_arm::tissue_arm::held_line_definition;
use biomech_arm::tissue_definition::TissueDefinition;
use biomech_arm::tissue_elbow::{line_curl, CurlPlan, ElbowSettings, HELD_JOINTS};
use biomech_arm::tissue_recording::Recording;
use biomech_arm::{Arm, ATLAS_ARM_JSON};
use common::TestResult;
use nalgebra::{DVector, Vector3};
use sha2::{Digest, Sha256};

fn workspace() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
}

/// sha256 of each file in `models/atlas/bodyparts3d/manifest.json`.
const ATLAS_SHA256: [(&str, &str); 3] = [
    (
        HUMERUS_FILE,
        "85f5445a11ecb029b027db0b9b34933982836d442b19ff531d1ca35a3bc3a237",
    ),
    (
        ULNA_FILE,
        "0aad73148e036c980ab24dfa675fcc1f109e5c60d82c12f3696420cf93cb4a98",
    ),
    (
        RADIUS_FILE,
        "0f824e639b13ea02959734a0d9bd8d7ca67d0b51f531a138d769e1d3b22e0c98",
    ),
];

struct Texts {
    humerus: String,
    ulna: String,
    radius: String,
}

impl Texts {
    fn read() -> Result<Self, Box<dyn Error>> {
        let directory = workspace().join("models/atlas/bodyparts3d/original/release4.0_isa_obj99");
        let read = |id: &str| -> Result<String, Box<dyn Error>> {
            let bytes = std::fs::read(directory.join(format!("{id}.obj")))?;
            let digest: String = Sha256::digest(&bytes)
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect();
            let want = ATLAS_SHA256
                .iter()
                .find(|(file, _)| *file == id)
                .map(|(_, sha)| *sha)
                .ok_or("unknown atlas file")?;
            if digest != want {
                return Err(format!("{id}.obj: sha256 {digest}, the manifest says {want}").into());
            }
            Ok(String::from_utf8(bytes)?)
        };
        Ok(Self {
            humerus: read(HUMERUS_FILE)?,
            ulna: read(ULNA_FILE)?,
            radius: read(RADIUS_FILE)?,
        })
    }

    fn files(&self) -> BoneFiles<'_> {
        BoneFiles {
            humerus: &self.humerus,
            ulna: &self.ulna,
            radius: &self.radius,
        }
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
            wall: Wall {
                shaft: wall,
                end: 1.0e-3,
            },
        }],
        &(-Vector3::y()),
        fractions,
    )?)
}

#[test]
fn the_atlas_sections_match_r18f() -> TestResult {
    // r18f-bone-tissue.md section 1.3, the table of what the atlas gives,
    // and section 4.4 (torsion), as `r18f_bones.py` prints them.
    let texts = Texts::read()?;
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
    let texts = Texts::read()?;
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
    // R18f's 625 and 920 microstrain, and of its 7.8 mm.
    let texts = Texts::read()?;
    let arm = weight_alone(2.0)?;
    let bones = ArmBones::new(&arm, &texts.files(), BoneAssumptions::central())?;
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
    let bones4 = ArmBones::new(&heavier, &texts.files(), BoneAssumptions::central())?;
    let twice = hold(&heavier, &bones4, 90.0_f64.to_radians())?;
    assert!((twice.hand_error.norm() / frame.hand_error.norm() - 2.0).abs() < 1e-6);
    Ok(())
}

/// The nine-muscle line model of the tissue curl, with `load` in the hand.
fn line_model(load: f64) -> Result<Arm, Box<dyn Error>> {
    let tissue = TissueDefinition::atlas()?;
    let definition: ArmDefinition = serde_json::from_str(ATLAS_ARM_JSON)?;
    let names: Vec<&str> = tissue.muscles.iter().map(|m| m.name.as_str()).collect();
    Ok(Arm::assemble(
        held_line_definition(
            &definition,
            &tissue,
            &names,
            &HELD_JOINTS,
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

/// Peaks of a run, with the time they happen.
#[derive(Default)]
struct RunPeaks {
    humerus: (f64, f64),
    forearm: (f64, f64),
    hand: (f64, f64),
    humerus_rotation: (f64, f64),
    forearm_rotation: (f64, f64),
    humerus_twist: (f64, f64),
    forearm_twist: (f64, f64),
    humerus_shear: f64,
    forearm_shear: f64,
}

fn larger(slot: &mut (f64, f64), value: f64, time: f64) {
    if value.abs() > slot.0.abs() {
        *slot = (value, time);
    }
}

impl RunPeaks {
    fn add(&mut self, time: f64, frame: &BoneFrame) {
        let (h, f) = (frame.humerus_peak, frame.forearm_peak);
        larger(
            &mut self.humerus,
            if h.tension >= -h.compression {
                h.tension
            } else {
                h.compression
            },
            time,
        );
        larger(
            &mut self.forearm,
            if f.tension >= -f.compression {
                f.tension
            } else {
                f.compression
            },
            time,
        );
        larger(&mut self.hand, frame.hand_error.norm(), time);
        larger(&mut self.humerus_rotation, h.rotation, time);
        larger(&mut self.forearm_rotation, f.rotation, time);
        larger(&mut self.humerus_twist, h.twist, time);
        larger(&mut self.forearm_twist, f.twist, time);
        self.humerus_shear = self.humerus_shear.max(h.shear);
        self.forearm_shear = self.forearm_shear.max(f.shear);
    }

    fn print(&self, label: &str) {
        println!(
            "{label}: humerus {:+.0} µε at {:.2} s, forearm {:+.0} µε at {:.2} s; shear {:.0} / {:.0} µε; \
             hand {:.2} mm at {:.2} s; rotation {:.3}° / {:.3}°, twist {:+.3}° / {:+.3}°",
            self.humerus.0 * 1e6,
            self.humerus.1,
            self.forearm.0 * 1e6,
            self.forearm.1,
            self.humerus_shear * 1e6,
            self.forearm_shear * 1e6,
            self.hand.0 * 1e3,
            self.hand.1,
            self.humerus_rotation.0.to_degrees(),
            self.forearm_rotation.0.to_degrees(),
            self.humerus_twist.0.to_degrees(),
            self.forearm_twist.0.to_degrees(),
        );
    }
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

const ASSUMPTIONS: [(&str, BoneAssumptions); 3] = [
    ("central", BoneAssumptions::central()),
    ("soft", BoneAssumptions::soft()),
    ("stiff", BoneAssumptions::stiff()),
];

fn check_run(peaks: &RunPeaks) {
    // Nothing near yield, and every number finite.
    for value in [peaks.humerus.0, peaks.forearm.0, peaks.hand.0] {
        assert!(value.is_finite());
    }
    assert!(peaks.humerus.0.abs() < 0.0067 && peaks.forearm.0.abs() < 0.0067);
}

#[test]
fn the_recorded_tissue_curl() -> TestResult {
    // The committed 2 kg curl (`models/arm/recordings/elbow-curl.kenrun`):
    // the elbow angle of each frame, its speed and acceleration by central
    // differences, and each body's pull applied along its line muscle.
    let texts = Texts::read()?;
    let path = workspace().join("models/arm/recordings/elbow-curl.kenrun");
    let recording = Recording::from_bytes(&std::fs::read(path)?)?;
    let load = recording.header.load.as_ref().map_or(2.0, |l| l.mass);
    let arm = line_model(load)?;
    let index: Vec<usize> = recording
        .header
        .bodies
        .iter()
        .map(|b| {
            arm.muscle(&b.name)
                .ok_or_else(|| format!("no line muscle {}", b.name))
        })
        .collect::<Result<_, _>>()?;
    let times: Vec<f64> = recording.frames.iter().map(|f| f.time).collect();
    let angles: Vec<f64> = recording.frames.iter().map(|f| f.q[0]).collect();
    let motion = differentiate(&times, &angles);
    for (label, assumptions) in ASSUMPTIONS {
        let bones = ArmBones::new(&arm, &texts.files(), assumptions)?;
        let mut peaks = RunPeaks::default();
        if label == "central" {
            println!("time  elbow  | humerus tension/compression ... | forearm ... | hand error");
        }
        for (frame, &(qd, qdd)) in recording.frames.iter().zip(&motion) {
            let mut tensions = vec![0.0; arm.model.muscles().len()];
            for (&muscle, &pull) in index.iter().zip(&frame.pulls) {
                tensions[muscle] = pull;
            }
            let found = bones.analyse(
                &arm,
                &DVector::from_element(1, frame.q[0]),
                &DVector::from_element(1, qd),
                &DVector::from_element(1, qdd),
                &tensions,
            )?;
            if label == "central" {
                print_frame(frame.time, frame.q[0], &found);
            }
            peaks.add(frame.time, &found);
        }
        peaks.print(&format!("tissue curl, {label}"));
        check_run(&peaks);
        if label == "central" {
            println!(
                "in vivo ceiling {:.0} µε: humerus at {:.0} %, forearm at {:.0} %",
                IN_VIVO_CEILING * 1e6,
                100.0 * peaks.humerus.0.abs() / IN_VIVO_CEILING,
                100.0 * peaks.forearm.0.abs() / IN_VIVO_CEILING
            );
        }
    }
    Ok(())
}

#[test]
fn the_line_model_curl() -> TestResult {
    // The line model's own 2 kg curl (`tissue_elbow::line_curl`, the plan
    // of `atlas_lift.rs`), sampled every 5 ms; accelerations by central
    // differences of the sampled speeds.
    let texts = Texts::read()?;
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
    for (label, assumptions) in ASSUMPTIONS {
        let bones = ArmBones::new(&arm, &texts.files(), assumptions)?;
        let mut peaks = RunPeaks::default();
        for (k, (sample, &(qdd, _))) in samples.iter().zip(&accelerations).enumerate() {
            let found = bones.analyse(
                &arm,
                &DVector::from_element(1, sample.q),
                &DVector::from_element(1, sample.qd),
                &DVector::from_element(1, qdd),
                &sample.pulls,
            )?;
            if label == "central" && k % 10 == 0 {
                print_frame(sample.time, sample.q, &found);
            }
            peaks.add(sample.time, &found);
        }
        peaks.print(&format!("line curl, {label}"));
        check_run(&peaks);
    }
    Ok(())
}
