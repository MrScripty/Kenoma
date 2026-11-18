//! The volume's measurements against their sources: R14f's sections of the
//! atlas reproduced by the method brought into the repository, and the
//! committed surfaces file read back whole.

use std::path::{Path, PathBuf};

use arm_volume::file::SurfaceFile;
use arm_volume::report::R14F_FILES;
use arm_volume::section::section;
use arm_volume::sources::{self, Surface};
use arm_volume::surface::{closed_and_oriented, enclosed_volume};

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
