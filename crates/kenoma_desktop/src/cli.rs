//! The command line of the `kenoma` binary.

use std::path::PathBuf;

use crate::headless::{ScreenshotRequest, Subject};
use crate::theme::Theme;

pub const USAGE: &str = "\
Usage:
  kenoma                      Open the application window.
  kenoma --list-labs          Print the name of every laboratory, one per line.
  kenoma --screenshot <lab> --out <file.png> [--size <W>x<H>] [--steps <N>] [--dark]
                             [--window] [--set <control>=<value>]... [--view <A>,<E>]
                             [--fit-accent] [--zoom <percent>] [--centre <X>,<Y>,<Z>]
                             [--see-through]
                              Render the lab's 3D view, with its labels, to a PNG
                              without opening a window. --set changes a control
                              first and may be repeated: a number for a slider,
                              the text of an option (or its number from 0) for a
                              choice. --steps then presses Step N times (default
                              0); --size defaults to 1280x800; --dark uses the dark
                              theme; --window captures the whole application window
                              instead of only the 3D view; --view looks from azimuth
                              A and elevation E, in whole degrees, instead of the
                              direction the lab asks for; --fit-accent fits the view
                              to what the lab picks out in its accent colour, such
                              as the chosen muscle; --zoom then shows the view at
                              that percentage of its size (200 is twice as close);
                              --centre looks at the point X, Y, Z, in whole
                              millimetres of the scene; --see-through draws bones
                              pale and see-through, so that what passes inside
                              them shows (3D view only, not with --window).
  kenoma --smoke-frames <N>   Open the window, show every lab in turn for N frames
                              in total, then exit. Exits 0 only if every frame drew.
  kenoma --help               Print this text.";

/// Default screenshot size in pixels.
pub const DEFAULT_SIZE: [u32; 2] = [1280, 800];
/// Largest accepted screenshot side, in pixels.
pub const MAX_SIDE: u32 = 16_384;

/// What the command line asks for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Command {
    Window,
    ListLabs,
    Screenshot {
        request: ScreenshotRequest,
        out: PathBuf,
    },
    Smoke {
        frames: u32,
    },
    Help,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum CliError {
    #[error("unknown argument `{0}`")]
    UnknownArgument(String),
    #[error("`{0}` needs a value")]
    MissingValue(&'static str),
    #[error("`{flag} {value}` is not valid: expected {expected}")]
    InvalidValue {
        flag: &'static str,
        value: String,
        expected: &'static str,
    },
    #[error("`--screenshot` needs `--out <file.png>`")]
    MissingOut,
    #[error("`{0}` only applies to `--screenshot`")]
    NeedsScreenshot(&'static str),
    #[error("`{0}` cannot be combined with `{1}`")]
    Conflict(&'static str, &'static str),
}

/// Parses the arguments after the program name.
pub fn parse(arguments: impl IntoIterator<Item = String>) -> Result<Command, CliError> {
    let mut arguments = arguments.into_iter();
    let value_of = |flag: &'static str, arguments: &mut dyn Iterator<Item = String>| {
        arguments.next().ok_or(CliError::MissingValue(flag))
    };

    let mut mode: Option<(&'static str, Command)> = None;
    let mut lab = None;
    let mut out = None;
    let mut size = None;
    let mut steps = None;
    let mut dark = false;
    let mut whole_window = false;
    let mut settings = Vec::new();
    let mut direction = None;
    let mut zoom = None;
    let mut centre = None;
    let mut see_through = false;
    let mut fit_accent = false;

    while let Some(argument) = arguments.next() {
        let chosen = match argument.as_str() {
            "--help" | "-h" => Some(("--help", Command::Help)),
            "--list-labs" => Some(("--list-labs", Command::ListLabs)),
            "--smoke-frames" => {
                let value = value_of("--smoke-frames", &mut arguments)?;
                let frames = value
                    .parse::<u32>()
                    .ok()
                    .filter(|frames| *frames > 0)
                    .ok_or(CliError::InvalidValue {
                        flag: "--smoke-frames",
                        value,
                        expected: "a whole number of frames, at least 1",
                    })?;
                Some(("--smoke-frames", Command::Smoke { frames }))
            }
            "--screenshot" => {
                lab = Some(value_of("--screenshot", &mut arguments)?);
                // The command is assembled once every option has been read.
                Some(("--screenshot", Command::Window))
            }
            "--out" => {
                out = Some(PathBuf::from(value_of("--out", &mut arguments)?));
                None
            }
            "--size" => {
                let value = value_of("--size", &mut arguments)?;
                size = Some(parse_size(&value).ok_or(CliError::InvalidValue {
                    flag: "--size",
                    value,
                    expected: "<width>x<height> in pixels, each from 1 to 16384",
                })?);
                None
            }
            "--steps" => {
                let value = value_of("--steps", &mut arguments)?;
                steps = Some(value.parse::<u32>().map_err(|_| CliError::InvalidValue {
                    flag: "--steps",
                    value,
                    expected: "a whole number of steps",
                })?);
                None
            }
            "--dark" => {
                dark = true;
                None
            }
            "--window" => {
                whole_window = true;
                None
            }
            "--set" => {
                let value = value_of("--set", &mut arguments)?;
                let setting = value
                    .split_once('=')
                    .filter(|(name, _)| !name.is_empty())
                    .map(|(name, wanted)| (name.to_owned(), wanted.to_owned()));
                settings.push(setting.ok_or(CliError::InvalidValue {
                    flag: "--set",
                    value,
                    expected: "<control>=<value>",
                })?);
                None
            }
            "--view" => {
                let value = value_of("--view", &mut arguments)?;
                direction = Some(parse_direction(&value).ok_or(CliError::InvalidValue {
                    flag: "--view",
                    value,
                    expected:
                        "<azimuth>,<elevation> in whole degrees, the elevation from -83 to 83",
                })?);
                None
            }
            "--zoom" => {
                let value = value_of("--zoom", &mut arguments)?;
                zoom = Some(
                    value
                        .parse::<u32>()
                        .ok()
                        .filter(|percent| (10..=2000).contains(percent))
                        .ok_or(CliError::InvalidValue {
                            flag: "--zoom",
                            value,
                            expected: "a whole percentage from 10 to 2000",
                        })?,
                );
                None
            }
            "--centre" => {
                let value = value_of("--centre", &mut arguments)?;
                centre = Some(parse_point(&value).ok_or(CliError::InvalidValue {
                    flag: "--centre",
                    value,
                    expected: "<x>,<y>,<z> in whole millimetres",
                })?);
                None
            }
            "--see-through" => {
                see_through = true;
                None
            }
            "--fit-accent" => {
                fit_accent = true;
                None
            }
            other => return Err(CliError::UnknownArgument(other.to_owned())),
        };
        if let Some((flag, command)) = chosen {
            if let Some(earlier) = mode.as_ref().map(|(earlier, _)| *earlier) {
                return Err(CliError::Conflict(earlier, flag));
            }
            mode = Some((flag, command));
        }
    }

    if see_through && whole_window {
        return Err(CliError::Conflict("--see-through", "--window"));
    }
    match (mode, lab) {
        (Some(("--screenshot", _)), Some(lab)) => Ok(Command::Screenshot {
            request: ScreenshotRequest {
                lab,
                size: size.unwrap_or(DEFAULT_SIZE),
                steps: steps.unwrap_or(0),
                theme: if dark { Theme::Dark } else { Theme::Light },
                subject: if whole_window {
                    Subject::Window
                } else {
                    Subject::Viewport
                },
                settings,
                direction,
                zoom_percent: zoom,
                centre_mm: centre,
                see_through,
                fit_accent,
            },
            out: out.ok_or(CliError::MissingOut)?,
        }),
        (mode, _) => {
            let screenshot_only = [
                ("--out", out.is_some()),
                ("--size", size.is_some()),
                ("--steps", steps.is_some()),
                ("--dark", dark),
                ("--window", whole_window),
                ("--set", !settings.is_empty()),
                ("--view", direction.is_some()),
                ("--zoom", zoom.is_some()),
                ("--centre", centre.is_some()),
                ("--see-through", see_through),
                ("--fit-accent", fit_accent),
            ];
            let stray = screenshot_only.iter().find(|(_, given)| *given);
            if let Some(flag) = stray.map(|(flag, _)| *flag) {
                return Err(CliError::NeedsScreenshot(flag));
            }
            Ok(mode.map_or(Command::Window, |(_, command)| command))
        }
    }
}

/// Parses `<azimuth>,<elevation>` in whole degrees. The elevation must be
/// one the camera can hold (it never looks straight down or up).
fn parse_direction(text: &str) -> Option<[i32; 2]> {
    let (azimuth, elevation) = text.split_once(',')?;
    let azimuth = azimuth.trim().parse::<i32>().ok()?;
    let elevation = elevation.trim().parse::<i32>().ok()?;
    ((-3600..=3600).contains(&azimuth) && (-83..=83).contains(&elevation))
        .then_some([azimuth, elevation])
}

/// Parses `<x>,<y>,<z>` in whole millimetres, each within 100 m of the origin.
fn parse_point(text: &str) -> Option<[i32; 3]> {
    let mut parts = text.split(',').map(|part| {
        part.trim()
            .parse::<i32>()
            .ok()
            .filter(|millimetres| millimetres.abs() <= 100_000)
    });
    let point = [parts.next()??, parts.next()??, parts.next()??];
    parts.next().is_none().then_some(point)
}

/// Parses `<width>x<height>`.
fn parse_size(text: &str) -> Option<[u32; 2]> {
    let (width, height) = text.split_once(['x', 'X'])?;
    let side = |text: &str| {
        text.parse::<u32>()
            .ok()
            .filter(|side| (1..=MAX_SIDE).contains(side))
    };
    Some([side(width)?, side(height)?])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse_words(words: &[&str]) -> Result<Command, CliError> {
        parse(words.iter().map(|word| (*word).to_owned()))
    }

    #[test]
    fn no_arguments_opens_the_window() {
        assert_eq!(parse_words(&[]), Ok(Command::Window));
    }

    #[test]
    fn simple_modes_parse() {
        assert_eq!(parse_words(&["--list-labs"]), Ok(Command::ListLabs));
        assert_eq!(parse_words(&["--help"]), Ok(Command::Help));
        assert_eq!(
            parse_words(&["--smoke-frames", "60"]),
            Ok(Command::Smoke { frames: 60 })
        );
    }

    #[test]
    fn screenshot_takes_defaults_for_what_is_not_given() {
        assert_eq!(
            parse_words(&["--screenshot", "force", "--out", "/tmp/force.png"]),
            Ok(Command::Screenshot {
                request: ScreenshotRequest {
                    lab: "force".into(),
                    size: [1280, 800],
                    steps: 0,
                    theme: Theme::Light,
                    subject: Subject::Viewport,
                    settings: Vec::new(),
                    direction: None,
                    zoom_percent: None,
                    centre_mm: None,
                    see_through: false,
                    fit_accent: false,
                },
                out: PathBuf::from("/tmp/force.png"),
            })
        );
    }

    #[test]
    fn screenshot_options_may_come_in_any_order() {
        assert_eq!(
            parse_words(&[
                "--dark",
                "--steps",
                "20",
                "--out",
                "a.png",
                "--window",
                "--size",
                "640x480",
                "--screenshot",
                "time-stepping",
            ]),
            Ok(Command::Screenshot {
                request: ScreenshotRequest {
                    lab: "time-stepping".into(),
                    size: [640, 480],
                    steps: 20,
                    theme: Theme::Dark,
                    subject: Subject::Window,
                    settings: Vec::new(),
                    direction: None,
                    zoom_percent: None,
                    centre_mm: None,
                    see_through: false,
                    fit_accent: false,
                },
                out: PathBuf::from("a.png"),
            })
        );
    }

    #[test]
    fn screenshot_settings_are_kept_in_order_and_a_direction_is_read() {
        let parsed = parse_words(&[
            "--screenshot",
            "whole-arm",
            "--out",
            "a.png",
            "--set",
            "muscle=triceps long",
            "--set",
            "elbow_flexion=30",
            "--view",
            "-90,10",
        ]);
        let Ok(Command::Screenshot { request, .. }) = parsed else {
            panic!("expected a screenshot, found {parsed:?}");
        };
        assert_eq!(
            request.settings,
            vec![
                ("muscle".to_owned(), "triceps long".to_owned()),
                ("elbow_flexion".to_owned(), "30".to_owned()),
            ]
        );
        assert_eq!(request.direction, Some([-90, 10]));
        assert_eq!(request.zoom_percent, None);
        // A value may itself hold an equals sign; a name may not be empty.
        assert_eq!(
            parse_words(&["--screenshot", "x", "--out", "a.png", "--set", "=3"]),
            Err(CliError::InvalidValue {
                flag: "--set",
                value: "=3".into(),
                expected: "<control>=<value>",
            })
        );
        assert_eq!(parse_direction("28, 6"), Some([28, 6]));
        assert_eq!(parse_direction("28"), None);
        assert_eq!(parse_direction("0,90"), None);
        assert_eq!(
            parse_words(&["--set", "a=1"]),
            Err(CliError::NeedsScreenshot("--set"))
        );
    }

    #[test]
    fn a_closer_look_at_a_point_through_see_through_bones_is_read() {
        let parsed = parse_words(&[
            "--screenshot",
            "whole-arm",
            "--out",
            "a.png",
            "--zoom",
            "250",
            "--centre",
            "-20,1350,180",
            "--see-through",
            "--fit-accent",
        ]);
        let Ok(Command::Screenshot { request, .. }) = parsed else {
            panic!("expected a screenshot, found {parsed:?}");
        };
        assert_eq!(request.zoom_percent, Some(250));
        assert_eq!(request.centre_mm, Some([-20, 1350, 180]));
        assert!(request.see_through);
        assert!(request.fit_accent);
        assert_eq!(parse_point("1,2"), None);
        assert_eq!(parse_point("1,2,3,4"), None);
        assert!(matches!(
            parse_words(&["--screenshot", "x", "--out", "a.png", "--zoom", "5"]),
            Err(CliError::InvalidValue { flag: "--zoom", .. })
        ));
        assert_eq!(
            parse_words(&[
                "--screenshot",
                "x",
                "--out",
                "a.png",
                "--window",
                "--see-through"
            ]),
            Err(CliError::Conflict("--see-through", "--window"))
        );
        assert_eq!(
            parse_words(&["--see-through"]),
            Err(CliError::NeedsScreenshot("--see-through"))
        );
    }

    #[test]
    fn mistakes_are_reported_precisely() {
        assert_eq!(
            parse_words(&["--screenshot", "force"]),
            Err(CliError::MissingOut)
        );
        assert_eq!(
            parse_words(&["--screenshot"]),
            Err(CliError::MissingValue("--screenshot"))
        );
        assert_eq!(
            parse_words(&["--frobnicate"]),
            Err(CliError::UnknownArgument("--frobnicate".into()))
        );
        assert_eq!(
            parse_words(&["--dark"]),
            Err(CliError::NeedsScreenshot("--dark"))
        );
        assert_eq!(
            parse_words(&["--list-labs", "--smoke-frames", "3"]),
            Err(CliError::Conflict("--list-labs", "--smoke-frames"))
        );
        assert_eq!(
            parse_words(&["--smoke-frames", "0"]),
            Err(CliError::InvalidValue {
                flag: "--smoke-frames",
                value: "0".into(),
                expected: "a whole number of frames, at least 1",
            })
        );
    }

    #[test]
    fn size_must_be_two_positive_numbers_within_the_limit() {
        assert_eq!(parse_size("1280x800"), Some([1280, 800]));
        assert_eq!(parse_size("64X64"), Some([64, 64]));
        assert_eq!(parse_size("0x800"), None);
        assert_eq!(parse_size("1280"), None);
        assert_eq!(parse_size("1280x"), None);
        assert_eq!(parse_size("20000x10"), None);
        assert_eq!(parse_size("ax1"), None);
    }
}
