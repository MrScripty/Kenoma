//! Finding out whether the desktop prefers a light or a dark appearance.
//!
//! On Wayland (and on other platforms) the windowing layer reports the
//! preference and egui follows it without help. On X11 it reports nothing, so
//! this module asks the desktop itself, in order of how standard the source is:
//!
//! 1. the freedesktop settings portal (`color-scheme`),
//! 2. the GNOME/GTK `color-scheme` setting,
//! 3. the name of the GTK theme in use (Xfce's setting, then GTK's): a name
//!    containing "dark" means dark, any other name means light.
//!
//! Each source is read by running the desktop's own query tool once at
//! start-up. A tool that is missing or fails is skipped. If no source
//! answers, the result is `None` and the caller keeps its default.

use std::process::Command;

/// A desktop setting to read and how to interpret its text.
struct Probe {
    program: &'static str,
    arguments: &'static [&'static str],
    interpret: fn(&str) -> Option<egui::Theme>,
}

const PROBES: [Probe; 4] = [
    Probe {
        program: "gdbus",
        arguments: &[
            "call",
            "--session",
            "--timeout",
            "1",
            "--dest",
            "org.freedesktop.portal.Desktop",
            "--object-path",
            "/org/freedesktop/portal/desktop",
            "--method",
            "org.freedesktop.portal.Settings.Read",
            "org.freedesktop.appearance",
            "color-scheme",
        ],
        interpret: from_portal_reply,
    },
    Probe {
        program: "gsettings",
        arguments: &["get", "org.gnome.desktop.interface", "color-scheme"],
        interpret: from_color_scheme,
    },
    Probe {
        program: "xfconf-query",
        arguments: &["-c", "xsettings", "-p", "/Net/ThemeName"],
        interpret: from_theme_name,
    },
    Probe {
        program: "gsettings",
        arguments: &["get", "org.gnome.desktop.interface", "gtk-theme"],
        interpret: from_theme_name,
    },
];

/// The desktop's preference, if any source states one.
pub fn detect() -> Option<egui::Theme> {
    PROBES.iter().find_map(|probe| {
        let output = Command::new(probe.program)
            .args(probe.arguments)
            .output()
            .ok()?;
        if !output.status.success() {
            return None;
        }
        (probe.interpret)(&String::from_utf8_lossy(&output.stdout))
    })
}

/// The portal answers `(<<uint32 N>>,)`: 1 prefers dark, 2 prefers light and
/// 0 states no preference.
fn from_portal_reply(reply: &str) -> Option<egui::Theme> {
    let after = reply.split("uint32").nth(1)?;
    let digits: String = after
        .trim_start()
        .chars()
        .take_while(char::is_ascii_digit)
        .collect();
    match digits.as_str() {
        "1" => Some(egui::Theme::Dark),
        "2" => Some(egui::Theme::Light),
        _ => None,
    }
}

/// GTK's setting is `'prefer-dark'`, `'prefer-light'` or `'default'` (no preference).
fn from_color_scheme(value: &str) -> Option<egui::Theme> {
    match value.trim().trim_matches('\'') {
        "prefer-dark" => Some(egui::Theme::Dark),
        "prefer-light" => Some(egui::Theme::Light),
        _ => None,
    }
}

/// Dark GTK themes are conventionally named with "dark" ("Adwaita-dark",
/// "Mint-L-Dark"); any other theme is taken to be light. An empty answer
/// says nothing.
fn from_theme_name(name: &str) -> Option<egui::Theme> {
    let name = name.trim().trim_matches('\'').to_ascii_lowercase();
    if name.is_empty() {
        None
    } else if name.contains("dark") {
        Some(egui::Theme::Dark)
    } else {
        Some(egui::Theme::Light)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn portal_reply_gives_dark_light_or_no_preference() {
        assert_eq!(
            from_portal_reply("(<<uint32 1>>,)\n"),
            Some(egui::Theme::Dark)
        );
        assert_eq!(
            from_portal_reply("(<<uint32 2>>,)\n"),
            Some(egui::Theme::Light)
        );
        assert_eq!(from_portal_reply("(<<uint32 0>>,)\n"), None);
        assert_eq!(from_portal_reply("Error: no such interface"), None);
        assert_eq!(from_portal_reply(""), None);
    }

    #[test]
    fn color_scheme_setting_gives_dark_light_or_no_preference() {
        assert_eq!(
            from_color_scheme("'prefer-dark'\n"),
            Some(egui::Theme::Dark)
        );
        assert_eq!(
            from_color_scheme("'prefer-light'\n"),
            Some(egui::Theme::Light)
        );
        assert_eq!(from_color_scheme("'default'\n"), None);
    }

    #[test]
    fn a_theme_named_dark_is_dark_and_any_other_named_theme_is_light() {
        assert_eq!(from_theme_name("Mint-L-Dark\n"), Some(egui::Theme::Dark));
        assert_eq!(from_theme_name("'Adwaita-dark'\n"), Some(egui::Theme::Dark));
        assert_eq!(from_theme_name("'Breeze'\n"), Some(egui::Theme::Light));
        assert_eq!(from_theme_name("\n"), None);
        assert_eq!(from_theme_name("''"), None);
    }
}
