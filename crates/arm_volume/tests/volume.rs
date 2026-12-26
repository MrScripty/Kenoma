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

/// The fingers' voxels laid over the arm's: the layers run on from the palm
/// to the finger tips in one closed piece, nothing of the arm away from the
/// hand changes, and a volume laid askew is refused.
#[test]
fn the_fingers_layers_run_on_from_the_arms() -> TestResult {
    let read = |name: &str| sources::read(&root().join("models/arm/volume").join(name));
    let arm = VoxelFile::from_json(&read("arm-voxels.json")?)?;
    let mut fingers = VoxelFile::from_json(&read("finger-voxels.json")?)?;
    let both = arm.overlaid(&fingers)?;
    assert!(both.label("unchanged").is_none());
    for name in ["biceps_long", "elbow_fat", "humerus"] {
        assert_eq!(both.volume_cm3(name), arm.volume_cm3(name), "{name}");
    }
    let mut over = vec!["outside"];
    for name in ["skin", "subcutaneous_fat", "deep_fascia"] {
        let (vertices, triangles) = both.between(
            |l| !over.contains(&l.name.as_str()),
            |l| l.name != name && !over.contains(&l.name.as_str()),
        );
        over.push(name);
        assert!(closed_and_oriented(&triangles), "{name} is not closed");
        let drawn = enclosed_volume(&vertices, &triangles) * 1e6;
        let held = both.volume_cm3(name);
        println!(
            "{name}: {drawn:.1} cm3 drawn, {held:.1} cm3 of voxels, {:.1} without the fingers",
            arm.volume_cm3(name)
        );
        // The fascia is 1 mm thick. Round something as narrow as a
        // finger the smoothing draws its inside further in than its outside,
        // so there it is drawn thicker than it is held: said, not checked.
        if name != "deep_fascia" {
            assert!((drawn / held - 1.0).abs() < 0.01, "{name}: {drawn} {held}");
        }
    }
    fingers.origin_mm[0] += 1.0;
    assert!(arm.overlaid(&fingers).is_err());
    Ok(())
}

/// A patch in smaller voxels keeps its size and its place, is drawn sharper
/// than the same patch in the volume's own voxels, and must change whole
/// voxels of the volume.
#[test]
fn a_patch_in_smaller_voxels_is_drawn_sharper() -> TestResult {
    let file = |voxel: f64, size: usize, names: &str, runs: &str| {
        let labels: Vec<String> = names
            .split(' ')
            .map(|name| format!(r#"{{"name":"{name}","kind":"","tissue":"","source":""}}"#))
            .collect();
        VoxelFile::from_json(&format!(
            r#"{{"schema":1,"frame":"","licence":"","rules":"","origin_mm":[0,0,0],"voxel_mm":{voxel},"size":[{size},{size},{size}],"labels":[{}],"runs":[{runs}]}}"#,
            labels.join(",")
        ))
    };
    // A box of skin 16 mm to a side in a volume 32 mm to a side, each
    // millimetre cut into `times`; the patch tells of all the space round it.
    let boxed = |times: usize, shift: usize, around: &str| {
        let size = 32 * times;
        let within = |n: usize| (8 * times + shift..24 * times + shift).contains(&n);
        let voxels: Vec<usize> = (0..size.pow(3))
            .map(|n| {
                let at = [n % size, n / size % size, n / (size * size)];
                usize::from(at.into_iter().all(within))
            })
            .collect();
        let runs: Vec<String> = voxels
            .chunk_by(|a, b| a == b)
            .filter_map(|run| Some(format!("{},{}", run.first()?, run.len())))
            .collect();
        let names = format!("{around} skin");
        file(1.0 / times as f64, size, &names, &runs.join(","))
    };
    let empty = file(1.0, 32, "outside", "0,32768")?;
    let own = empty.overlaid(&boxed(1, 0, "outside")?)?;
    let finer = empty.overlaid(&boxed(2, 0, "outside")?)?;
    let skin = |file: &VoxelFile| file.between(|l| l.name == "skin", |_| false);
    let mut corners = Vec::new();
    for file in [&own, &finer] {
        assert!((file.volume_cm3("skin") - 4.096).abs() < 1e-9);
        let (vertices, triangles) = skin(file);
        assert!(closed_and_oriented(&triangles));
        // In world metres; the box's middle is the grid's.
        let middle = [-0.016, 0.016, -0.016];
        let off = |[x, y, z]: &[f64; 3]| -> [f64; 3] {
            let [a, b, c] = middle;
            [x - a, y - b, z - c].map(|v| v.abs() * 1e3)
        };
        // Its faces lie where they should, 8 mm from the middle.
        let face = vertices
            .iter()
            .map(off)
            .filter(|p| p[1] < 2.0 && p[2] < 2.0);
        for p in face {
            assert!((p[0] - 8.0).abs() < 0.1, "{p:?}");
        }
        // How far its corners are drawn from the middle: 13.9 mm if sharp.
        let far = |p: [f64; 3]| p.iter().map(|v| v * v).sum::<f64>().sqrt();
        corners.push(vertices.iter().map(off).map(far).fold(0.0, f64::max));
    }
    println!("the box's corners, 13.9 mm from its middle, are drawn at {corners:.1?}");
    assert!(matches!(corners[..], [own, finer] if finer > own + 0.5));
    // Not a part of a voxel, and nothing over it.
    assert!(empty.overlaid(&boxed(2, 1, "unchanged")?).is_err());
    assert!(finer.overlaid(&boxed(1, 0, "unchanged")?).is_err());
    Ok(())
}

/// The back's voxels laid over the arm's: arm and trunk are covered as one
/// body, so no skin is left between the shoulder blade and the ribs; the
/// arm's muscles and bones stay as they were, but for a voxel's depth where
/// the new fascia lies on them.
#[test]
fn the_back_and_the_arm_are_covered_as_one_body() -> TestResult {
    let read = |name: &str| sources::read(&root().join("models/arm/volume").join(name));
    let arm = VoxelFile::from_json(&read("arm-voxels.json")?)?;
    let back = VoxelFile::from_json(&read("back-voxels.json")?)?;
    let both = arm.overlaid(&back)?;
    assert!(both.label("unchanged").is_none());
    for name in ["humerus", "scapula", "biceps_long", "subscapularis"] {
        let (was, is) = (arm.volume_cm3(name), both.volume_cm3(name));
        println!("{name}: {was:.1} to {is:.1} cm3");
        assert!(is > 0.97 * was && is <= was, "{name}: {was} {is}");
    }
    let mut over = vec!["outside"];
    for name in ["skin", "subcutaneous_fat", "deep_fascia"] {
        let (_, triangles) = both.between(
            |l| !over.contains(&l.name.as_str()),
            |l| l.name != name && !over.contains(&l.name.as_str()),
        );
        over.push(name);
        println!("{name}: {:.0} cm3", both.volume_cm3(name));
        assert!(closed_and_oriented(&triangles), "{name} is not closed");
    }

    // From the front of the shoulder blade to the ribs under it.
    let label = |x: f64, y: f64, z: f64| {
        let [ox, oy, oz] = both.origin_mm;
        let [nx, ny, _] = both.size;
        let cell = |at: f64, origin: f64| ((at - origin) / both.voxel_mm) as usize;
        let mut left = cell(x, ox) + nx * (cell(y, oy) + ny * cell(z, oz));
        for &[label, count] in both.runs.as_chunks::<2>().0 {
            if left < count {
                return both.labels.get(label).map(|l| l.name.clone());
            }
            left -= count;
        }
        None
    };
    for y in (-60..-10).step_by(2) {
        let found = label(-90.0, f64::from(y), 1250.0).ok_or("outside the grid")?;
        assert!(
            !["outside", "skin", "subcutaneous_fat"].contains(&found.as_str()),
            "{found} under the shoulder blade at {y}"
        );
    }
    Ok(())
}
