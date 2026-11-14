//! Behaviour every lab must have, plus physics checks for individual labs.

#![allow(clippy::indexing_slicing)] // see the biomech crate root

use std::error::Error;

use biomech_labs::view::{ControlKind, SeriesKind};
use biomech_labs::{create, names, LabError};

type TestResult = Result<(), Box<dyn Error>>;

fn readout(frame: &biomech_labs::view::Frame, label: &str) -> Result<f64, String> {
    frame
        .readouts
        .iter()
        .find(|r| r.label == label)
        .map(|r| r.value)
        .ok_or_else(|| format!("no readout named {label}"))
}

#[test]
fn every_lab_describes_itself_consistently() -> TestResult {
    for name in names() {
        let lab = create(name)?;
        let description = lab.describe();
        assert_eq!(&description.name, name);
        assert!(!description.title.is_empty() && !description.summary.is_empty());
        assert!(!description.sources.is_empty(), "{name} cites no source");
        for control in &description.controls {
            match &control.kind {
                ControlKind::Range { min, max, step } => {
                    assert!(min < max && *step > 0.0, "{name}/{}", control.name);
                    assert!(
                        (*min..=*max).contains(&control.default),
                        "{name}/{}",
                        control.name
                    );
                }
                ControlKind::Choice { options } => assert!(options.len() >= 2),
            }
        }
        let frame = lab.frame();
        // Every declared plot has data, and every plotted series is named.
        for plot in &description.plots {
            let data = frame.plots.iter().find(|p| p.name == plot.name);
            let data = data.ok_or_else(|| format!("{name}: plot {} has no data", plot.name))?;
            assert!(data.series.iter().all(|s| !s.label.is_empty()));
            for series in &data.series {
                if series.kind == SeriesKind::Measured {
                    assert!(
                        series.source.is_some(),
                        "{name}: measured series needs a source"
                    );
                }
            }
        }
        // The frame serialises for the browser.
        serde_json::to_string(&frame)?;
        serde_json::to_string(&description)?;
    }
    Ok(())
}

#[test]
fn every_lab_source_is_in_the_registry() -> TestResult {
    // The registry is every .toml file under reference/sources/.
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../reference/sources");
    let mut registry = String::from("\n");
    for entry in std::fs::read_dir(folder)? {
        let path = entry?.path();
        if path
            .extension()
            .is_some_and(|extension| extension == "toml")
        {
            registry.push_str(&std::fs::read_to_string(path)?);
            registry.push('\n');
        }
    }
    for name in names() {
        for source in create(name)?.describe().sources {
            let header = format!("\n[{}]\n", source.id);
            assert!(
                registry.contains(&header),
                "{name} cites unregistered source {}",
                source.id
            );
        }
    }
    Ok(())
}

#[test]
fn every_lab_rejects_bad_control_input_and_survives_running() -> TestResult {
    for name in names() {
        let mut lab = create(name)?;
        assert_eq!(
            lab.set("no-such-control", 1.0),
            Err(LabError::UnknownControl("no-such-control".into()))
        );
        for control in lab.describe().controls {
            assert!(matches!(
                lab.set(&control.name, f64::NAN),
                Err(LabError::OutOfRange { .. })
            ));
            assert!(matches!(
                lab.set(&control.name, 1e12),
                Err(LabError::OutOfRange { .. })
            ));
        }
        for _ in 0..600 {
            lab.advance(1.0 / 60.0)?;
        }
        let frame = lab.frame();
        assert!(frame.time > 0.0, "{name} did not advance");
        assert!(
            frame.readouts.iter().all(|r| r.value.is_finite()),
            "{name} produced a non-finite readout"
        );
        lab.reset();
        assert_eq!(lab.frame().time, 0.0);
    }
    Ok(())
}

#[test]
fn unknown_lab_is_a_typed_error() {
    assert_eq!(
        create("nope").err(),
        Some(LabError::UnknownLab("nope".into()))
    );
}

#[test]
fn force_lab_reproduces_the_worked_example() -> TestResult {
    // 4 N on 2 kg from rest: a = 2 m/s²; after 2 s, v = 4 m/s, x = 4 m, work = kinetic = 16 J.
    let mut lab = create("force")?;
    lab.set("force", 4.0)?;
    lab.set("mass", 2.0)?;
    lab.advance(2.0)?;
    let frame = lab.frame();
    assert!((readout(&frame, "Acceleration")? - 2.0).abs() < 1e-12);
    assert!((readout(&frame, "Velocity")? - 4.0).abs() < 1e-12);
    assert!((readout(&frame, "Position")? - 4.0).abs() < 1e-12);
    assert!((readout(&frame, "Work done by the force")? - 16.0).abs() < 1e-12);
    assert!((readout(&frame, "Kinetic energy")? - 16.0).abs() < 1e-12);
    Ok(())
}

#[test]
fn stepping_rules_show_their_known_energy_behaviour() -> TestResult {
    // Explicit Euler gains energy without bound, semi-implicit Euler keeps it
    // bounded, and RK4 at the same step holds it to a small fraction of a percent.
    let run = |method: f64| -> Result<f64, Box<dyn Error>> {
        let mut lab = create("time-stepping")?;
        lab.set("method", method)?;
        lab.set("step", 20.0)?;
        lab.set("start", 60.0)?;
        for _ in 0..300 {
            lab.advance(1.0 / 60.0)?;
        }
        Ok(readout(&lab.frame(), "Energy error")?)
    };
    let (explicit, symplectic, rk4) = (run(0.0)?, run(1.0)?, run(2.0)?);
    assert!(explicit > 50.0, "explicit Euler energy error {explicit}%");
    assert!(
        symplectic.abs() < 15.0,
        "semi-implicit Euler energy error {symplectic}%"
    );
    assert!(rk4.abs() < 0.05, "RK4 energy error {rk4}%");
    Ok(())
}
