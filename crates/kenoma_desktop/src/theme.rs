//! Colours by role for the light and dark themes.
//!
//! The values are the browser viewer's palette (`PALETTE` in
//! `book/src/labs/lab.js`), so a lab looks the same in the book and here.

use biomech_labs::view::Role;

use crate::scene3d::Rgba;

/// Which of the two palettes is in use.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Theme {
    Light,
    Dark,
}

/// How opaque a `Reference` item is; everything else is solid.
pub const REFERENCE_OPACITY: f32 = 0.55;
/// How opaque the backing behind a viewport label is.
pub const LABEL_BACKING_OPACITY: f32 = 0.78;

/// One theme's colours as `0xRRGGBB` sRGB values.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Palette {
    pub bone: u32,
    pub muscle: u32,
    pub tendon: u32,
    pub ligament: u32,
    pub cartilage: u32,
    /// The tendons' sheaths.
    pub sheath: u32,
    pub skin: u32,
    pub fat: u32,
    pub fascia: u32,
    /// Nerves yellow, arteries red and veins blue, as anatomical atlases
    /// colour them.
    pub nerve: u32,
    pub artery: u32,
    pub vein: u32,
    pub load: u32,
    pub force: u32,
    pub velocity: u32,
    pub reference: u32,
    pub guide: u32,
    pub accent: u32,
    /// Label and plot-cursor colour.
    pub text: u32,
    /// Plot grid lines.
    pub grid: u32,
    /// Plot axes and exact-solution series.
    pub axis: u32,
    /// Behind the 3D scene.
    pub background: u32,
    /// The colour of a `Reference` surface, which is see-through and so
    /// mixes with the background: as pale as the light theme's in both
    /// themes, so that it stands out as much from either background. Thin
    /// `Reference` lines keep `reference`.
    pub reference_surface: u32,
}

impl Palette {
    pub const LIGHT: Self = Self {
        bone: 0xd9d2c0,
        muscle: 0xb5483c,
        tendon: 0xe3c58a,
        ligament: 0x7fa65a,
        cartilage: 0x8fc7d6,
        sheath: 0x8c9fd9,
        skin: 0xd9a98a,
        fat: 0xf0d27a,
        fascia: 0xdfe3e6,
        nerve: 0xf2c230,
        artery: 0xe01b24,
        vein: 0x2f55b0,
        load: 0x3b6ea8,
        force: 0xc2410c,
        velocity: 0x0f766e,
        reference: 0xb9bec7,
        guide: 0x8a8f98,
        accent: 0x7c3aed,
        text: 0x1f2933,
        grid: 0xd5d9df,
        axis: 0x52606d,
        background: 0xffffff,
        reference_surface: 0xb9bec7,
    };

    pub const DARK: Self = Self {
        bone: 0xcfc8b4,
        muscle: 0xd4685c,
        tendon: 0xe8cf9a,
        ligament: 0x9cc276,
        cartilage: 0x9fd6e4,
        sheath: 0xa9b8ec,
        skin: 0xd9a98a,
        fat: 0xecd083,
        fascia: 0xccd3d8,
        nerve: 0xf7d154,
        artery: 0xf0323c,
        vein: 0x4f7ae0,
        load: 0x6ea3dc,
        force: 0xfb923c,
        velocity: 0x2dd4bf,
        reference: 0x6b7280,
        guide: 0x9aa1ab,
        accent: 0xa78bfa,
        text: 0xe5e7eb,
        grid: 0x374151,
        axis: 0x9aa1ab,
        // The book's dark ("navy") page background.
        background: 0x161923,
        reference_surface: 0xb4bac4,
    };

    pub fn of(theme: Theme) -> &'static Self {
        match theme {
            Theme::Light => &Self::LIGHT,
            Theme::Dark => &Self::DARK,
        }
    }

    /// The `0xRRGGBB` colour of a role.
    pub fn role_hex(&self, role: Role) -> u32 {
        match role {
            Role::Bone => self.bone,
            Role::Muscle => self.muscle,
            Role::Tendon => self.tendon,
            Role::Ligament => self.ligament,
            Role::Cartilage => self.cartilage,
            Role::Load => self.load,
            Role::Force => self.force,
            Role::Velocity => self.velocity,
            Role::Reference => self.reference,
            Role::Guide => self.guide,
            Role::Accent => self.accent,
        }
    }

    /// The colour of a surface with this role: reference items are
    /// see-through, in their own surface colour.
    pub fn surface(&self, role: Role) -> Rgba {
        if role == Role::Reference {
            Rgba::from_srgb_hex(self.reference_surface).with_opacity(REFERENCE_OPACITY)
        } else {
            Rgba::from_srgb_hex(self.role_hex(role))
        }
    }

    /// The colour of a thin line with this role; lines are always solid.
    pub fn line(&self, role: Role) -> Rgba {
        Rgba::from_srgb_hex(self.role_hex(role))
    }

    /// The text colour of a viewport label. Force, velocity and accent labels
    /// take their role's colour, as in the browser viewer; all others use the
    /// plain text colour.
    pub fn label_hex(&self, role: Option<Role>) -> u32 {
        match role {
            Some(role @ (Role::Force | Role::Velocity | Role::Accent)) => self.role_hex(role),
            _ => self.text,
        }
    }
}

/// Splits `0xRRGGBB` into its red, green and blue bytes.
pub fn rgb_bytes(hex: u32) -> [u8; 3] {
    [(hex >> 16) as u8, (hex >> 8) as u8, hex as u8]
}

/// An opaque egui colour from `0xRRGGBB`.
pub fn color32(hex: u32) -> egui::Color32 {
    let [r, g, b] = rgb_bytes(hex);
    egui::Color32::from_rgb(r, g, b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn palettes_match_the_browser_viewer() {
        // Spot checks against PALETTE in book/src/labs/lab.js.
        assert_eq!(Palette::LIGHT.role_hex(Role::Bone), 0xd9d2c0);
        assert_eq!(Palette::LIGHT.role_hex(Role::Force), 0xc2410c);
        assert_eq!(Palette::LIGHT.role_hex(Role::Accent), 0x7c3aed);
        assert_eq!(Palette::DARK.role_hex(Role::Load), 0x6ea3dc);
        assert_eq!(Palette::DARK.role_hex(Role::Velocity), 0x2dd4bf);
        assert_eq!(Palette::DARK.role_hex(Role::Reference), 0x6b7280);
        assert_eq!(Palette::LIGHT.text, 0x1f2933);
        assert_eq!(Palette::DARK.axis, 0x9aa1ab);
    }

    #[test]
    fn only_reference_surfaces_are_translucent() {
        let palette = Palette::of(Theme::Light);
        assert_eq!(palette.surface(Role::Reference).a, REFERENCE_OPACITY);
        assert!(palette.surface(Role::Bone).is_opaque());
        assert!(palette.line(Role::Reference).is_opaque());
    }

    #[test]
    fn reference_surfaces_are_pale_in_both_themes() {
        // In the light theme a reference surface has the reference colour.
        let light = Palette::of(Theme::Light);
        assert_eq!(light.reference_surface, light.reference);
        // In the dark theme it is far paler than the reference lines, about
        // as pale as in the light theme, so that see-through on the dark
        // background it is not lost.
        let dark = Palette::of(Theme::Dark);
        let lightness = |hex: u32| rgb_bytes(hex).iter().map(|&c| u32::from(c)).sum::<u32>();
        assert!(lightness(dark.reference_surface) > lightness(dark.reference) + 3 * 0x40);
        assert!(
            lightness(dark.reference_surface).abs_diff(lightness(light.reference_surface))
                < 3 * 0x08
        );
        assert_eq!(
            dark.surface(Role::Reference),
            Rgba::from_srgb_hex(dark.reference_surface).with_opacity(REFERENCE_OPACITY)
        );
        assert_eq!(
            dark.line(Role::Reference),
            Rgba::from_srgb_hex(dark.reference)
        );
    }

    #[test]
    fn labels_are_coloured_only_for_force_velocity_and_accent() {
        let palette = Palette::of(Theme::Dark);
        assert_eq!(palette.label_hex(Some(Role::Force)), palette.force);
        assert_eq!(palette.label_hex(Some(Role::Velocity)), palette.velocity);
        assert_eq!(palette.label_hex(Some(Role::Accent)), palette.accent);
        assert_eq!(palette.label_hex(Some(Role::Load)), palette.text);
        assert_eq!(palette.label_hex(None), palette.text);
    }

    #[test]
    fn hex_splits_into_bytes() {
        assert_eq!(rgb_bytes(0x1234ab), [0x12, 0x34, 0xab]);
    }
}
