//! The fonts the interface draws with: egui's own, and DejaVu Sans for the
//! mathematical text of the stress quantities.
//!
//! The definitions of the stress quantities (`biomech::tissue::stress`) write
//! the isochoric stretch as λ̄ (λ and a combining macron, U+0304) and the
//! fibre law's derivative as w′, and use ⊗, √ and similar marks. egui's
//! default proportional font has no combining macron and no prime: the prime
//! showed as a box, and the macron vanished. egui shapes each run of text
//! with the face of its base characters and keeps a combining mark with its
//! base, so a fallback font cannot supply the macron over a λ drawn from
//! egui's font; the λ itself has to come from a font with the macron.
//!
//! So DejaVu Sans 2.37, which has all of these, is used twice:
//!
//! - as the first face of the named family [`symbols`], in which the player
//!   writes the quantities' definitions (λ̄ and w̄ come out with their bars);
//! - as the last fallback of the proportional and monospace families, so
//!   that a symbol egui's fonts lack (′, ⊗) is drawn elsewhere instead of a
//!   box, while everything they have looks as before.
//!
//! The font file is unchanged from the upstream release; its licence (the
//! Bitstream Vera licence with the DejaVu and Arev notices) is beside it in
//! `assets/fonts/`, and [`CREDIT`] is shown with the player's credits.

use std::sync::Arc;

use egui::{FontData, FontDefinitions, FontFamily};

/// The name the DejaVu Sans face is registered under.
pub const SYMBOLS_FONT: &str = "DejaVuSans";
/// The name of the family led by DejaVu Sans.
pub const SYMBOLS_FAMILY: &str = "symbols";

/// DejaVu Sans 2.37, from the upstream release
/// `dejavu-fonts-ttf-2.37.zip` (see `assets/fonts/README.md`).
static DEJAVU_SANS: &[u8] = include_bytes!("../assets/fonts/DejaVuSans.ttf");

/// The licence of the font, as the release ships it.
pub const LICENCE: &str = include_str!("../assets/fonts/LICENSE-DejaVu.txt");

/// A one-line credit for the font.
pub const CREDIT: &str = "Symbols: DejaVu Sans 2.37 (Bitstream Vera licence; DejaVu changes in \
     the public domain; glyphs from Arev © Tavmjong Bah).";

/// The family for text with mathematical symbols: DejaVu Sans first, then
/// egui's proportional fonts.
pub fn symbols() -> FontFamily {
    FontFamily::Name(SYMBOLS_FAMILY.into())
}

/// egui's default fonts with DejaVu Sans as the last fallback of the
/// proportional and monospace families, and the family [`symbols`].
pub fn definitions() -> FontDefinitions {
    let mut fonts = FontDefinitions::default();
    fonts.font_data.insert(
        SYMBOLS_FONT.to_owned(),
        Arc::new(FontData::from_static(DEJAVU_SANS)),
    );
    let proportional = fonts
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    fonts.families.insert(
        symbols(),
        std::iter::once(SYMBOLS_FONT.to_owned())
            .chain(proportional)
            .collect(),
    );
    for family in [FontFamily::Proportional, FontFamily::Monospace] {
        fonts
            .families
            .entry(family)
            .or_default()
            .push(SYMBOLS_FONT.to_owned());
    }
    fonts
}

/// Gives `context` the fonts of [`definitions`]. Call once, where the
/// context is made (the window and the headless painter).
pub fn install(context: &egui::Context) {
    context.set_fonts(definitions());
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The glyphs `text` is laid out with in `family`, at 13 points.
    fn glyphs(
        context: &egui::Context,
        text: &str,
        family: FontFamily,
    ) -> Vec<egui::epaint::text::Glyph> {
        // New fonts take effect at the start of the pass after the one that
        // set them.
        for _ in 0..2 {
            let _ = context.run_ui(egui::RawInput::default(), |_| {});
        }
        context.fonts_mut(|fonts| {
            let id = egui::FontId::new(13.0, family);
            let galley = fonts.layout_no_wrap(text.to_owned(), id, egui::Color32::WHITE);
            galley
                .rows
                .iter()
                .flat_map(|row| row.row.glyphs.clone())
                .collect()
        })
    }

    /// How many glyphs of `text` put ink on the page.
    fn inked(context: &egui::Context, text: &str, family: FontFamily) -> usize {
        glyphs(context, text, family)
            .iter()
            .filter(|g| g.uv_rect.size.x > 0.0 && g.uv_rect.size.y > 0.0)
            .count()
    }

    /// Whether some glyph of `text` is drawn as the replacement box: one
    /// with the box's size, advance and face. (`has_glyph` cannot say: it
    /// reports every character of the face that holds the box as missing.)
    fn boxed(context: &egui::Context, text: &str, family: FontFamily) -> bool {
        let shape = |g: &egui::epaint::text::Glyph| {
            (
                g.uv_rect.size.x.to_bits(),
                g.uv_rect.size.y.to_bits(),
                g.advance_width.to_bits(),
                g.font_face_height.to_bits(),
            )
        };
        let boxes: Vec<_> = glyphs(context, "\u{25FB}", family.clone())
            .iter()
            .map(shape)
            .collect();
        glyphs(context, text, family)
            .iter()
            .any(|g| boxes.contains(&shape(g)))
    }

    #[test]
    fn the_stress_definitions_symbols_are_drawn_with_their_marks() {
        // egui's own fonts: the macron over λ puts no ink down, and the
        // prime is a box.
        let plain = egui::Context::default();
        assert_eq!(inked(&plain, "λ\u{304}", FontFamily::Proportional), 1);
        assert!(boxed(&plain, "′", FontFamily::Proportional));

        let context = egui::Context::default();
        install(&context);
        // In the symbols family λ̄ and w̄ are drawn with their bars, and the
        // prime is a prime.
        assert_eq!(inked(&context, "λ\u{304}", symbols()), 2);
        assert_eq!(inked(&context, "w\u{304}′", symbols()), 3);
        assert!(!boxed(&context, "′", symbols()));
        // Every definition the player can show, in the symbols family: each
        // macron adds a glyph to the same text without it (ligatures such
        // as "fi" are one glyph either way), and nothing is a box.
        for channel in biomech_arm::tissue_stress::channels() {
            let text = &channel.definition;
            let bare: String = text.chars().filter(|c| *c != '\u{304}').collect();
            let marks = text.chars().filter(|c| *c == '\u{304}').count();
            assert_eq!(
                inked(&context, text, symbols()),
                inked(&context, &bare, symbols()) + marks,
                "a mark of `{text}` is not drawn"
            );
            assert!(!boxed(&context, text, symbols()), "a box in `{text}`");
        }
        // Elsewhere, egui's fonts draw what they have; the fallback draws
        // the prime that the proportional font lacks. (egui's monospace
        // font, Hack, has these.)
        assert!(!boxed(&context, "′", FontFamily::Proportional));
        // The licence travels with the font.
        assert!(LICENCE.contains("Bitstream Vera Fonts Copyright"));
        assert!(LICENCE.contains("Arev Fonts Copyright"));
    }
}
