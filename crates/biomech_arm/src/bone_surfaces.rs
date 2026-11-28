//! The bone surfaces the model reshapes from the atlas, as the model has
//! them, for every drawing of the arm (joint round 14).
//!
//! Research beats the atlas: the arm builder corrects the BodyParts3D ulna
//! (`crates/arm_builder/src/ulna_length.rs`; `reports/joint-round13.md` and
//! `joint-round14.md`), and the tissue bodies, the seated elbow and the
//! forearm's paths are built on the corrected bone. The laboratories and the
//! desktop draw these files in place of the atlas's, so the picture shows the
//! bone the model computes with. The builder writes them
//! (`models/arm/bones/`) and `arm_builder --check` holds them to a fresh
//! build.
//!
//! The files keep the atlas's axes (x to the body's left, y to its back,
//! z up) and millimetres, and the atlas file's vertex and face order, so a
//! reader of an atlas file reads them unchanged.

/// The atlas file id of the ulna.
pub const ULNA_FILE: &str = "FJ3391";

/// The ulna as the model has it (`models/arm/bones/ulna.obj`).
pub const ULNA_OBJ: &str = include_str!("../../../models/arm/bones/ulna.obj");

/// The model's surface for the atlas file `file`, where the model reshapes
/// that bone; `None` where it draws the atlas's.
pub fn reshaped(file: &str) -> Option<&'static str> {
    (file == ULNA_FILE).then_some(ULNA_OBJ)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tissue_definition::TissueDefinition;
    use biomech::geometry::obj::parse_obj;
    use nalgebra::{Matrix3, Vector3};

    #[test]
    fn the_drawn_ulna_is_the_bone_the_model_uses() -> Result<(), Box<dyn std::error::Error>> {
        // The tissue bodies are kept out of the ulna the builder corrected;
        // every vertex of that surface (welded, world metres, rounded to a
        // micrometre) is a vertex of the drawn file.
        let to_world = Matrix3::new(0.0, -1.0, 0.0, 0.0, 0.0, 1.0, -1.0, 0.0, 0.0) * 1e-3;
        let drawn = parse_obj(ULNA_OBJ)?.transformed(&to_world, &Vector3::zeros())?;
        let tissue = TissueDefinition::atlas()?;
        let model = tissue
            .bones
            .iter()
            .find(|bone| bone.atlas_file == ULNA_FILE)
            .ok_or("the tissue definition keeps no ulna")?;
        let atlas = parse_obj(include_str!(
            "../../../models/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ3391.obj"
        ))?
        .transformed(&to_world, &Vector3::zeros())?;
        assert_eq!(drawn.vertices().len(), atlas.vertices().len());
        assert_eq!(drawn.triangles(), atlas.triangles());
        let nearest = |x: &Vector3<f64>, on: &[Vector3<f64>]| {
            on.iter()
                .map(|v| (v - x).norm())
                .fold(f64::INFINITY, f64::min)
        };
        let mut moved = 0.0_f64;
        for v in &model.surface.vertices {
            let v = Vector3::from(*v);
            assert!(nearest(&v, drawn.vertices()) < 2e-6, "{v:?}");
            moved = moved.max(nearest(&v, atlas.vertices()));
        }
        // ...and it is not the atlas's: its head has moved (by the 1.70 mm
        // shortening at least).
        assert!(moved > 1.5e-3, "{moved}");
        Ok(())
    }
}
