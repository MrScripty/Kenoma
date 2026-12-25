//! The volume's measurements against their sources: R14f's sections of the
//! atlas reproduced by the method brought into the repository, and the
//! committed surfaces file read back whole.

use std::path::{Path, PathBuf};

use arm_volume::file::SurfaceFile;
use arm_volume::report::R14F_FILES;
use arm_volume::section::section;
use arm_volume::sources::{self, Surface};
use arm_volume::surface::{closed_and_oriented, enclosed_volume};
use arm_volume::voxels::VoxelFile;

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
}

/// R14f section 1.2 (its `slice2.py`, rows of
/// `g_multi_arm_atlas_void_r14f.csv` as proposed): hull and void in the
/// hull at three levels, cm².
#[test]
fn the_atlas_sections_of_r14f_are_reproduced() -> TestResult {
    let surfaces: Vec<Surface> = R14F_FILES
        .iter()
        .map(|id| sources::atlas_surface(&root(), id))
        .collect::<Result<_, _>>()?;
    let refs: Vec<&Surface> = surfaces.iter().collect();
    for (z, hull, void) in [
        (1183.0, 48.34, 7.25),
        (1035.0, 34.01, 14.44),
        (1000.0, 42.75, 12.77),
    ] {
        let s = section(&refs, z, 0.25);
        assert!(
            (s.hull * 1e-2 - hull).abs() < 0.01,
            "z {z}: hull {} cm²",
            s.hull * 1e-2
        );
        assert!(
            (s.void() * 1e-2 - void).abs() < 0.01,
            "z {z}: void {} cm²",
            s.void() * 1e-2
        );
    }
    Ok(())
}

/// Every builder body in the committed file is closed and outward, and
/// neighbours share their vertices exactly.
#[test]
fn the_committed_surfaces_are_closed_and_shared() -> TestResult {
    let text = sources::read(&root().join("models/arm/volume/arm-surfaces.json"))?;
    let file = SurfaceFile::from_json(&text)?;
    for name in &file.bodies {
        let (vertices, triangles) = file.body(name).ok_or("a body is missing")?;
        assert!(closed_and_oriented(&triangles), "{name} is not closed");
        assert!(
            enclosed_volume(&vertices, &triangles) > 0.0,
            "{name} faces inwards"
        );
    }
    // Biceps and brachialis meet on one surface: the same triangles.
    let id = |n: &str| file.label(n).map(|l| l.id).ok_or("no label");
    let (a, b) = (id("biceps_long")?, id("brachialis")?);
    let shared = file
        .interfaces
        .iter()
        .find(|i| (i.a, i.b) == (a.min(b), a.max(b)))
        .ok_or("no biceps–brachialis interface")?;
    assert!(shared.triangles.len() > 100);
    Ok(())
}

/// The committed voxels are the volume the committed surfaces were drawn
/// from, and each layer over the muscles comes out of them in one closed
/// piece that holds as much as its voxels do.
#[test]
fn the_layers_are_drawn_whole_from_the_committed_voxels() -> TestResult {
    let read = |name: &str| sources::read(&root().join("models/arm/volume").join(name));
    let voxels = VoxelFile::from_json(&read("arm-voxels.json")?)?;
    let surfaces = SurfaceFile::from_json(&read("arm-surfaces.json")?)?;
    for label in &surfaces.labels {
        let volume = voxels.volume_cm3(&label.name);
        assert!(
            (volume - label.volume_cm3).abs() < 1e-3,
            "{}: {volume} cm3 against {}",
            label.name,
            label.volume_cm3
        );
    }
    let mut over = vec!["outside"];
    for name in ["skin", "subcutaneous_fat", "deep_fascia"] {
        let (vertices, triangles) = voxels.between(
            |l| !over.contains(&l.name.as_str()),
            |l| l.name != name && !over.contains(&l.name.as_str()),
        );
        over.push(name);
        assert!(closed_and_oriented(&triangles), "{name} is not closed");
        let drawn = enclosed_volume(&vertices, &triangles) * 1e6;
        let held = voxels.volume_cm3(name);
        println!("{name}: {drawn:.1} cm3 drawn, {held:.1} cm3 of voxels");
        assert!((drawn / held - 1.0).abs() < 0.01, "{name}: {drawn} {held}");
    }
    Ok(())
}

/// Muscle does not form round a tendon. Below the last belly of the forearm
/// no muscle grows into the space between the tendons, so the hand's own
/// muscles hold what their surfaces hold (issue I62: abductor pollicis
/// brevis once held four times that).
#[test]
fn no_muscle_of_the_hand_fills_the_wrist() -> TestResult {
    let text = sources::read(&root().join("models/arm/volume/arm-voxels.json"))?;
    let voxels = VoxelFile::from_json(&text)?;
    for (name, id) in [
        ("abductor_pollicis_brevis", "FJ1483"),
        ("flexor_pollicis_brevis_superficial", "FJ1514"),
    ] {
        let surface = sources::atlas_surface(&root(), id)?;
        let (mut own, held) = (0.0, voxels.volume_cm3(name));
        for t in &surface.triangles {
            let [a, b, c] = t.map(|i| {
                surface
                    .vertices
                    .get(i as usize)
                    .copied()
                    .unwrap_or_default()
            });
            own += (a[0] * (b[1] * c[2] - b[2] * c[1])
                + a[1] * (b[2] * c[0] - b[0] * c[2])
                + a[2] * (b[0] * c[1] - b[1] * c[0]))
                / 6000.0;
        }
        println!("{name}: {held:.2} cm3 held, {:.2} cm3 drawn", own.abs());
        assert!(held < 1.1 * own.abs(), "{name}: {held} cm3 against {own}");
    }
    Ok(())
}
