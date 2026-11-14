//! Temporary: prints lab readouts while the labs are being designed.
#![allow(clippy::indexing_slicing)]
use biomech_labs::create;
use std::error::Error;

fn show(name: &str, sets: &[(&str, f64)], advance: f64) -> Result<(), Box<dyn Error>> {
    let mut lab = create(name)?;
    let started = std::time::Instant::now();
    for (control, value) in sets {
        lab.set(control, *value)?;
    }
    let set_took = started.elapsed();
    if advance > 0.0 {
        lab.advance(advance)?;
    }
    let started = std::time::Instant::now();
    let frame = lab.frame();
    let took = started.elapsed();
    println!(
        "--- {name} {sets:?} t={advance} (set {set_took:?}, frame {took:?}) notice: {}",
        frame.notice
    );
    for r in &frame.readouts {
        println!("    {:70} {:>12.5} {}", r.label, r.value, r.unit);
    }
    let points = std::env::var("POINTS").is_ok();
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
            if points && s.points.len() <= 16 {
                let text: Vec<String> = s
                    .points
                    .iter()
                    .map(|p| format!("({:.0}, {:.2})", p[0], p[1]))
                    .collect();
                println!("        {}", text.join(" "));
            }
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
    for name in [
        "six-freedoms",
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
    if which.contains("loads") {
        for load in 1..6 {
            show("real-elbow", &[("load", f64::from(load))], 0.0)?;
        }
        show("real-elbow", &[("load", 5.0), ("flexion", 110.0)], 0.0)?;
        show("real-elbow", &[("load", 5.0), ("flexion", 26.0)], 0.0)?;
        show("real-elbow", &[("cut", 1.0)], 0.0)?;
        show("real-elbow", &[("cut", 1.0), ("flexion", 30.0)], 0.0)?;
        show("real-elbow", &[("load", 1.0), ("flexion", 140.0)], 0.0)?;
    }
    if which.contains("cuts") {
        for (cut, moment, flexion) in [
            (1.0, 2.0, 30.0),
            (1.0, 2.0, 60.0),
            (1.0, 2.0, 90.0),
            (1.0, 2.0, 120.0),
            (2.0, 2.0, 60.0),
            (3.0, -2.0, 60.0),
            (3.0, 2.0, 60.0),
            (0.0, -2.0, 60.0),
        ] {
            show(
                "joint-balance",
                &[("cut", cut), ("moment", moment), ("flexion", flexion)],
                200.0,
            )?;
        }
        for gap in [1.0, 2.0, 3.0] {
            show("joint-balance", &[("gap", gap)], 200.0)?;
        }
    }
    Ok(())
}
