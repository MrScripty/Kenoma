//! Which surfaces the tissue bodies are built from (round P13), a toggle in
//! the style of the solver's path options.
//!
//! - `atlas` (the default): `models/arm/tissue.json`, the atlas's own
//!   surfaces with the overlaps relaxed away, compiled in
//!   ([`TissueDefinition::atlas`]).
//! - `volume`: `models/arm/tissue-volume.json`, the same bodies, ends and
//!   constants on the shared surfaces of the labelled volume
//!   (`crates/arm_volume`): neighbours meet on one surface with the same
//!   vertices, with no gap and no overlap. Read from the repository when
//!   asked for, so the default build carries none of it.

use crate::tissue_definition::{TissueDefinition, TissueDefinitionError};

/// The tissue surfaces to build the bodies from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TissueSurfaces {
    #[default]
    Atlas,
    Volume,
}

/// The volume's definition, relative to the repository root.
pub const VOLUME_TISSUE_JSON: &str = "models/arm/tissue-volume.json";

impl TissueSurfaces {
    /// Reads `surfaces=atlas|volume` from a list of named options (as
    /// `TISSUE_PATH` gives them), returning the choice and the other items.
    pub fn from_items<'a>(
        items: impl IntoIterator<Item = &'a str>,
    ) -> Result<(Self, Vec<&'a str>), String> {
        let mut choice = Self::default();
        let mut others = Vec::new();
        for item in items {
            match item.split_once('=') {
                Some(("surfaces", "atlas")) => choice = Self::Atlas,
                Some(("surfaces", "volume")) => choice = Self::Volume,
                Some(("surfaces", other)) => {
                    return Err(format!("surfaces={other}: atlas or volume"))
                }
                _ => others.push(item),
            }
        }
        Ok((choice, others))
    }

    /// The tissue definition of this choice.
    pub fn definition(self) -> Result<TissueDefinition, TissueDefinitionError> {
        match self {
            Self::Atlas => TissueDefinition::atlas(),
            Self::Volume => {
                let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("..")
                    .join("..")
                    .join(VOLUME_TISSUE_JSON);
                let text = std::fs::read_to_string(&path).map_err(|error| {
                    TissueDefinitionError::Unreadable(format!("{}: {error}", path.display()))
                })?;
                TissueDefinition::from_json(&text)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_surfaces_are_read_from_the_list_and_the_rest_kept() -> Result<(), String> {
        let (choice, others) = TissueSurfaces::from_items(["shift=10", "surfaces=volume", "nd"])?;
        assert_eq!(choice, TissueSurfaces::Volume);
        assert_eq!(others, vec!["shift=10", "nd"]);
        let (choice, _) = TissueSurfaces::from_items(["nd"])?;
        assert_eq!(choice, TissueSurfaces::Atlas);
        assert!(TissueSurfaces::from_items(["surfaces=other"]).is_err());
        Ok(())
    }
}
