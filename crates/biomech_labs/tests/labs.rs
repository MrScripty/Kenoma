//! Behaviour every lab must have. Each part of the book checks the physics of
//! its own labs in a test file named after the part.

#![allow(clippy::indexing_slicing)] // see the biomech crate root

use std::error::Error;

use biomech_labs::view::{AssetError, ControlKind, Frame, Item, MeshAsset, Role, SeriesKind};
use biomech_labs::{create, names, LabError};

type TestResult = Result<(), Box<dyn Error>>;

/// Checks every placed asset of a frame: it is one the lab listed, its axes
/// are three perpendicular unit vectors in right-handed order, and its
/// origin and scale are usable numbers.
fn check_placements(lab: &str, frame: &Frame, listed: &[MeshAsset]) -> usize {
    let mut count = 0;
    for item in &frame.scene {
        let Item::Asset {
            name,
            origin,
            axes,
            scale,
            ..
        } = item
        else {
            continue;
        };
        count += 1;
        assert!(
            listed.iter().any(|asset| &asset.name == name),
            "{lab} places `{name}`, which is not among its assets"
        );
        assert!(origin.iter().all(|value| value.is_finite()), "{lab}/{name}");
        assert!(scale.is_finite() && *scale > 0.0, "{lab}/{name}: scale");
        let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        let [x, y, z] = *axes;
        for (a, b, expected) in [
            (x, x, 1.0),
            (y, y, 1.0),
            (z, z, 1.0),
            (x, y, 0.0),
            (y, z, 0.0),
            (z, x, 0.0),
        ] {
            assert!(
                (dot(a, b) - expected).abs() < 1e-9,
                "{lab}/{name}: the axes are not perpendicular unit vectors"
            );
        }
        let cross = [
            x[1] * y[2] - x[2] * y[1],
            x[2] * y[0] - x[0] * y[2],
            x[0] * y[1] - x[1] * y[0],
        ];
        assert!(
            (dot(cross, z) - 1.0).abs() < 1e-9,
            "{lab}/{name}: the axes are left-handed, which would turn the surface inside out"
        );
    }
    count
}

#[test]
fn every_placed_asset_is_listed_and_every_asset_is_a_valid_mesh() -> TestResult {
    for name in names() {
        let mut lab = create(name)?;
        let assets = lab.assets();
        for (index, asset) in assets.iter().enumerate() {
            asset.validate()?;
            assert!(
                assets[..index].iter().all(|other| other.name != asset.name),
                "{name} lists the asset `{}` twice",
                asset.name
            );
        }
        let mut placed = check_placements(name, &lab.frame(), &assets);
        // Changing the controls and running the lab moves assets; it never
        // changes which ones exist.
        for control in lab.describe().controls {
            let (low, high) = match control.kind {
                ControlKind::Range { min, max, .. } => (min, max),
                ControlKind::Choice { options } => (0.0, (options.len() - 1) as f64),
            };
            for value in [low, high, control.default] {
                lab.set(&control.name, value)?;
                placed += check_placements(name, &lab.frame(), &assets);
            }
        }
        for _ in 0..30 {
            lab.advance(1.0 / 60.0)?;
        }
        placed += check_placements(name, &lab.frame(), &assets);
        assert!(
            lab.assets() == assets,
            "{name}: the assets changed while the lab ran"
        );
        // A lab that lists surfaces draws them.
        assert_eq!(
            assets.is_empty(),
            placed == 0,
            "{name} lists assets it never places, or the reverse"
        );
        // The list serialises for the browser.
        serde_json::to_string(&assets)?;
    }
    Ok(())
}

#[test]
fn a_malformed_asset_is_rejected_with_its_reason() {
    let good = MeshAsset {
        name: "tile".into(),
        vertices: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
        triangles: vec![[0, 1, 2]],
    };
    assert_eq!(good.validate(), Ok(()));
    let unnamed = MeshAsset {
        name: String::new(),
        ..good.clone()
    };
    assert_eq!(unnamed.validate(), Err(AssetError::Unnamed));
    let empty = MeshAsset {
        triangles: Vec::new(),
        ..good.clone()
    };
    assert_eq!(empty.validate(), Err(AssetError::Empty("tile".into())));
    let mut broken = good.clone();
    broken.vertices[1][2] = f64::NAN;
    assert_eq!(broken.validate(), Err(AssetError::NotFinite("tile".into())));
    let mut dangling = good.clone();
    dangling.triangles.push([0, 1, 3]);
    assert_eq!(
        dangling.validate(),
        Err(AssetError::IndexOutOfRange {
            name: "tile".into(),
            index: 3,
            vertices: 3
        })
    );
}

#[test]
fn a_placed_asset_reaches_the_viewers_in_the_agreed_form() -> TestResult {
    // The browser viewer and the desktop application read exactly these
    // field names; `axes[i]` is the world direction of local axis `i`.
    let item = Item::Asset {
        name: "ulna".into(),
        origin: [0.5, 1.0, -0.25],
        axes: [[0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]],
        scale: 1.5,
        role: Role::Bone,
    };
    let expected = serde_json::json!({
        "type": "asset",
        "name": "ulna",
        "origin": [0.5, 1.0, -0.25],
        "axes": [[0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]],
        "scale": 1.5,
        "role": "bone",
    });
    assert_eq!(serde_json::to_value(&item)?, expected);
    let asset = MeshAsset {
        name: "ulna".into(),
        vertices: vec![[0.0, 0.0, 0.0], [0.5, 0.0, 0.0], [0.0, 0.5, 0.0]],
        triangles: vec![[0, 1, 2]],
    };
    let expected = serde_json::json!({
        "name": "ulna",
        "vertices": [[0.0, 0.0, 0.0], [0.5, 0.0, 0.0], [0.0, 0.5, 0.0]],
        "triangles": [[0, 1, 2]],
    });
    assert_eq!(serde_json::to_value(&asset)?, expected);
    Ok(())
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
