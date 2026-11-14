//! Temporary: prints lab readouts while the labs are being designed.
#![allow(clippy::indexing_slicing)]
use biomech_labs::create;
use std::error::Error;

fn show(name: &str, sets: &[(&str, f64)], advance: f64) -> Result<(), Box<dyn Error>> {
    let mut lab = create(name)?;
    for (control, value) in sets {
        lab.set(control, *value)?;
    }
    if advance > 0.0 {
        lab.advance(advance)?;
    }
    let started = std::time::Instant::now();
    let frame = lab.frame();
    let took = started.elapsed();
    println!(
        "--- {name} {sets:?} t={advance} ({took:?}) notice: {}",
        frame.notice
    );
    for r in &frame.readouts {
        println!("    {:70} {:>12.5} {}", r.label, r.value, r.unit);
    }
    for p in &frame.plots {
        for s in &p.series {
            let ys: Vec<f64> = s.points.iter().map(|p| p[1]).collect();
            let lo = ys.iter().copied().fold(f64::INFINITY, f64::min);
            let hi = ys.iter().copied().fold(f64::NEG_INFINITY, f64::max);
            println!(
                "    plot {} / {}: {} points, y from {lo:.4} to {hi:.4}",
                p.name,
                s.label,
                ys.len()
            );
        }
    }
    if std::env::var("LABELS").is_ok() {
        for item in &frame.scene {
            if let biomech_labs::view::Item::Label { text, .. } = item {
                println!("    label: {text}");
            }
            if let biomech_labs::view::Item::Arrow { label, .. } = item {
                println!("    arrow: {label}");
            }
        }
    }
    println!(
        "    scene items: {}, json bytes {}",
        frame.scene.len(),
        serde_json::to_string(&frame)?.len()
    );
    Ok(())
}

#[test]
fn probe() -> Result<(), Box<dyn Error>> {
    let which = std::env::var("PROBE").unwrap_or_default();
    if which.contains("rest") {
        use biomech::model::Tendon;
        use biomech_arm::definition::ArmDefinition;
        use biomech_arm::real_elbow::{ElbowDefinition, ElbowOptions, Loads, RealElbow};
        let mut arm: ArmDefinition = serde_json::from_str(biomech_arm::ATLAS_ARM_JSON)?;
        arm.gravity = [0.0; 3];
        let held = [
            "shoulder_flexion",
            "shoulder_abduction",
            "shoulder_rotation",
            "forearm_pronation",
            "wrist_flexion",
            "wrist_deviation",
        ];
        let def: ElbowDefinition = serde_json::from_str(biomech_arm::real_elbow::ATLAS_ELBOW_JSON)?;
        let elbow = RealElbow::assemble(
            arm.holding(&held),
            def,
            Tendon::Rigid,
            &ElbowOptions::default(),
        )?;
        let c = elbow.coordinates;
        let mut q = nalgebra::DVector::zeros(6);
        for i in 0..=29 {
            let angle = 5.0 * f64::from(i);
            q[c.flexion] = angle.to_radians();
            let started = std::time::Instant::now();
            match elbow.settle(&q, &c.loose(), &Loads::default()) {
                Ok(found) => {
                    q = found.q;
                    let state = elbow.state(&q)?;
                    let strains: Vec<String> = state
                        .ligaments
                        .iter()
                        .map(|(_, b)| format!("{:+.1}", 100.0 * b.strain))
                        .collect();
                    println!("{angle:5.1}: {} iterations {:?}; q = {:.3} {:.3} {:.3} mm, valgus {:.2} axial {:.2} deg; strains {}; force {:.2} N", found.iterations, started.elapsed(), 1e3*q[c.slides[0]], 1e3*q[c.slides[1]], 1e3*q[c.slides[2]], q[c.valgus].to_degrees(), q[c.axial].to_degrees(), strains.join(" "), state.joint_force().norm());
                }
                Err(error) => println!("{angle:5.1}: {error}"),
            }
        }
    }
    for name in [
        "circle-fit",
        "joint-surface-fit",
        "cartilage-contact",
        "ligament-bundles",
        "newton-balance",
        "joint-balance",
        "real-elbow",
    ] {
        if which.contains(name) {
            let started = std::time::Instant::now();
            let _ = create(name)?;
            println!("create {name}: {:?}", started.elapsed());
            show(name, &[], 0.0)?;
        }
    }
    if which.contains("six") {
        let started = std::time::Instant::now();
        let _ = create("six-freedoms")?;
        println!("create six-freedoms: {:?}", started.elapsed());
        show("six-freedoms", &[], 0.0)?;
        show("six-freedoms", &[("valgus", 0.0)], 0.0)?;
        for angle in [0.0, 30.0, 60.0, 120.0, 140.0, 47.0] {
            show(
                "six-freedoms",
                &[("valgus", 0.0), ("flexion", angle), ("moved", 0.0)],
                0.0,
            )?;
        }
        for (c, v) in [
            ("anterior", 0.5),
            ("anterior", -0.5),
            ("proximal", 0.5),
            ("proximal", -0.5),
            ("lateral", 0.5),
            ("lateral", -0.5),
            ("valgus", -2.0),
            ("axial", 2.0),
            ("axial", -2.0),
        ] {
            show("six-freedoms", &[("valgus", 0.0), (c, v)], 0.0)?;
        }
        show("six-freedoms", &[], 1.0)?;
    }
    Ok(())
}
