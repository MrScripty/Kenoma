//! The command line of the `kenoma` binary.

use std::path::PathBuf;

use crate::dissect::view::Setup;
use crate::headless::{DissectRequest, ReplayRequest, ScreenshotRequest, Subject};
use crate::replay::player::CutAxis;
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
  kenoma --replay <run.kenrun> [--stress <file.kenstress>] [--frame <N>]
                             [--colour <quantity>] [--cut <side|front|top>,<percent>]
                             [--hide-bones] [--out <file.png> [--size <W>x<H>] [--dark]
                             [--window] [--view <A>,<E>] [--zoom <percent>]
                             [--pointer <X>,<Y>]]
                              Open a recorded tissue run in the replay player, with
                              its stress file if --stress names one (otherwise the
                              .kenstress of the same name beside it, if there is
                              one). --frame shows frame N (from 0; default the
                              first); --colour colours the muscles by a stress
                              quantity (its key, such as fibre_active or pressure),
                              by `activation` or `plain`; --cut cuts the arm open
                              square to the side, front or top at that percentage
                              across it. With --out, render to a PNG without a
                              window instead (default the 3D view only; --window
                              the whole player); --pointer then points at pixel
                              X, Y of the image to show the value read there.
                              With --smoke-frames <N>, play the run in the window
                              for N frames and exit (see below).
  kenoma --dissect [--peel <N>] [--spread <percent>] [--cut <side|front|top>,<percent>]
                   [--remove <name>]... [--select <name>] [--fade-rest]
                   [--with-partners]
                   [--pose <joint>=<degrees>]...
                   [--out <file.png> [--size <W>x<H>] [--dark] [--window]
                    [--view <A>,<E>] [--zoom <percent>] [--centre <X>,<Y>,<Z>]
                    [--pointer <X>,<Y>]]
                              Open the window on the dissection view: every
                              structure of the arm, to be taken apart. --peel
                              lifts the N outermost structures off, in the order
                              the shapes give; --spread moves the structures
                              apart (100 is furthest); --cut as for a recorded
                              run; --remove takes a structure away and may be
                              repeated; --select chooses one, and --fade-rest
                              makes all others see-through; --with-partners
                              shows only it, the nerves that drive it or the
                              muscles it drives, and the bones. A name may be cut
                              short if only one structure has it. --pose moves a
                              joint, for example elbow_flexion=90. With --out,
                              render to a PNG without a window instead.
  kenoma --smoke-frames <N>   Open the window, show every lab in turn for N frames
                              in total, then exit. Exits 0 only if every frame drew.
                              With --replay, play that recorded run instead.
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
    /// Open a recorded run: in the window, or with `out` in a PNG; with
    /// `smoke`, play it in the window for that many frames and exit.
    Replay {
        request: ReplayRequest,
        out: Option<PathBuf>,
        smoke: Option<u32>,
    },
    /// The dissection view: in the window, or with `out` in a PNG.
    Dissect {
        request: DissectRequest,
        out: Option<PathBuf>,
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
    #[error("`{0}` only applies to `--replay` (`--cut` and `--pointer` also to `--dissect`)")]
    NeedsReplay(&'static str),
    #[error("`{0}` only applies to `--replay` with `--out`")]
    NeedsReplayOut(&'static str),
    #[error("`{0}` only applies to `--dissect`")]
    NeedsDissect(&'static str),
    #[error("`{0}` does not apply to `--dissect`")]
    NotForDissect(&'static str),
    #[error("`{0}` only applies to `--dissect` with `--out`")]
    NeedsDissectOut(&'static str),
    #[error("`--fade-rest` needs `--select <name>`")]
    NothingToKeep,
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
    let mut run = None;
    let mut stress = None;
    let mut frame = None;
    let mut colour = None;
    let mut cut = None;
    let mut pointer = None;
    let mut hide_bones = false;
    let mut smoke = None;
    let mut peel = None;
    let mut spread = None;
    let mut remove = Vec::new();
    let mut select = None;
    let mut fade_rest = false;
    let mut with_partners = false;
    let mut pose = Vec::new();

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
            "--replay" => {
                run = Some(PathBuf::from(value_of("--replay", &mut arguments)?));
                Some(("--replay", Command::Window))
            }
            "--stress" => {
                stress = Some(PathBuf::from(value_of("--stress", &mut arguments)?));
                None
            }
            "--frame" => {
                let value = value_of("--frame", &mut arguments)?;
                frame = Some(value.parse::<usize>().map_err(|_| CliError::InvalidValue {
                    flag: "--frame",
                    value,
                    expected: "a whole frame number, from 0",
                })?);
                None
            }
            "--colour" | "--color" => {
                colour = Some(value_of("--colour", &mut arguments)?);
                None
            }
            "--cut" => {
                let value = value_of("--cut", &mut arguments)?;
                cut = Some(parse_cut(&value).ok_or(CliError::InvalidValue {
                    flag: "--cut",
                    value,
                    expected: "<side|front|top>,<percent from 0 to 100>",
                })?);
                None
            }
            "--pointer" => {
                let value = value_of("--pointer", &mut arguments)?;
                pointer = Some(parse_pixel(&value).ok_or(CliError::InvalidValue {
                    flag: "--pointer",
                    value,
                    expected: "<x>,<y> in whole pixels of the 3D view",
                })?);
                None
            }
            "--hide-bones" => {
                hide_bones = true;
                None
            }
            "--dissect" => Some(("--dissect", Command::Window)),
            "--peel" => {
                let value = value_of("--peel", &mut arguments)?;
                peel = Some(value.parse::<usize>().map_err(|_| CliError::InvalidValue {
                    flag: "--peel",
                    value,
                    expected: "a whole number of structures",
                })?);
                None
            }
            "--spread" => {
                let value = value_of("--spread", &mut arguments)?;
                spread = Some(
                    value
                        .parse::<u32>()
                        .ok()
                        .filter(|percent| *percent <= 100)
                        .ok_or(CliError::InvalidValue {
                            flag: "--spread",
                            value,
                            expected: "a whole percentage from 0 to 100",
                        })?,
                );
                None
            }
            "--remove" => {
                remove.push(value_of("--remove", &mut arguments)?);
                None
            }
            "--select" => {
                select = Some(value_of("--select", &mut arguments)?);
                None
            }
            "--fade-rest" => {
                fade_rest = true;
                None
            }
            "--with-partners" => {
                with_partners = true;
                None
            }
            "--pose" => {
                let value = value_of("--pose", &mut arguments)?;
                let joint = value.split_once('=').and_then(|(joint, degrees)| {
                    Some((joint.to_owned(), degrees.parse::<i32>().ok()?))
                });
                pose.push(joint.ok_or(CliError::InvalidValue {
                    flag: "--pose",
                    value,
                    expected: "a joint and whole degrees, such as elbow_flexion=90",
                })?);
                None
            }
            other => return Err(CliError::UnknownArgument(other.to_owned())),
        };
        if let Some((flag, command)) = chosen {
            if let Command::Smoke { frames } = command {
                smoke = Some(frames);
            }
            match mode.as_ref().map(|(earlier, _)| *earlier) {
                // A smoke run of a recorded run: the replay is the mode.
                Some("--replay") if flag == "--smoke-frames" => {}
                Some("--smoke-frames") if flag == "--replay" => mode = Some((flag, command)),
                Some(earlier) => return Err(CliError::Conflict(earlier, flag)),
                None => mode = Some((flag, command)),
            }
        }
    }

    if see_through && whole_window {
        return Err(CliError::Conflict("--see-through", "--window"));
    }
    if let Some(("--dissect", _)) = &mode {
        let not_for_it = [
            ("--steps", steps.is_some()),
            ("--set", !settings.is_empty()),
            ("--see-through", see_through),
            ("--fit-accent", fit_accent),
            ("--stress", stress.is_some()),
            ("--frame", frame.is_some()),
            ("--colour", colour.is_some()),
            ("--hide-bones", hide_bones),
        ];
        if let Some((flag, _)) = not_for_it.iter().find(|(_, given)| *given) {
            return Err(CliError::NotForDissect(flag));
        }
        let image_only = [
            ("--size", size.is_some()),
            ("--dark", dark),
            ("--window", whole_window),
            ("--view", direction.is_some()),
            ("--zoom", zoom.is_some()),
            ("--centre", centre.is_some()),
            ("--pointer", pointer.is_some()),
        ];
        let stray = image_only.iter().find(|(_, given)| *given);
        if let (None, Some((flag, _))) = (&out, stray) {
            return Err(CliError::NeedsDissectOut(flag));
        }
        if (fade_rest || with_partners) && select.is_none() {
            return Err(CliError::NothingToKeep);
        }
        return Ok(Command::Dissect {
            request: DissectRequest {
                setup: Setup {
                    peel,
                    spread,
                    cut,
                    remove,
                    select,
                    fade_rest,
                    with_partners,
                    pose,
                },
                pointer,
                size: size.unwrap_or(DEFAULT_SIZE),
                theme: if dark { Theme::Dark } else { Theme::Light },
                subject: if whole_window {
                    Subject::Window
                } else {
                    Subject::Viewport
                },
                direction,
                zoom_percent: zoom,
                centre_mm: centre,
            },
            out,
        });
    }
    let dissect_only = [
        ("--peel", peel.is_some()),
        ("--spread", spread.is_some()),
        ("--remove", !remove.is_empty()),
        ("--select", select.is_some()),
        ("--fade-rest", fade_rest),
        ("--with-partners", with_partners),
        ("--pose", !pose.is_empty()),
    ];
    if let Some((flag, _)) = dissect_only.iter().find(|(_, given)| *given) {
        return Err(CliError::NeedsDissect(flag));
    }
    if let (Some(("--replay", _)), Some(run)) = (&mode, run) {
        let lab_only = [
            ("--steps", steps.is_some()),
            ("--set", !settings.is_empty()),
            ("--centre", centre.is_some()),
            ("--see-through", see_through),
            ("--fit-accent", fit_accent),
        ];
        if let Some((flag, _)) = lab_only.iter().find(|(_, given)| *given) {
            return Err(CliError::NeedsScreenshot(flag));
        }
        if out.is_none() {
            let image_only = [
                ("--size", size.is_some()),
                ("--dark", dark),
                ("--window", whole_window),
                ("--view", direction.is_some()),
                ("--zoom", zoom.is_some()),
                ("--pointer", pointer.is_some()),
            ];
            if let Some((flag, _)) = image_only.iter().find(|(_, given)| *given) {
                return Err(CliError::NeedsReplayOut(flag));
            }
        } else if smoke.is_some() {
            return Err(CliError::Conflict("--out", "--smoke-frames"));
        }
        return Ok(Command::Replay {
            request: ReplayRequest {
                run,
                stress,
                frame,
                colour,
                cut,
                hide_bones,
                pointer,
                size: size.unwrap_or(DEFAULT_SIZE),
                theme: if dark { Theme::Dark } else { Theme::Light },
                subject: if whole_window {
                    Subject::Window
                } else {
                    Subject::Viewport
                },
                direction,
                zoom_percent: zoom,
            },
            out,
            smoke,
        });
    }
    let replay_only = [
        ("--stress", stress.is_some()),
        ("--frame", frame.is_some()),
        ("--colour", colour.is_some()),
        ("--cut", cut.is_some()),
        ("--pointer", pointer.is_some()),
        ("--hide-bones", hide_bones),
    ];
    if let Some((flag, _)) = replay_only.iter().find(|(_, given)| *given) {
        return Err(CliError::NeedsReplay(flag));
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

/// Parses `<side|front|top>,<percent>`.
fn parse_cut(text: &str) -> Option<(CutAxis, u32)> {
    let (axis, percent) = text.split_once(',')?;
    let axis = match axis.trim() {
        "side" => CutAxis::Side,
        "front" => CutAxis::FrontBack,
        "top" => CutAxis::UpDown,
        _ => return None,
    };
    let percent = percent.trim().parse::<u32>().ok().filter(|p| *p <= 100)?;
    Some((axis, percent))
}

/// Parses `<x>,<y>` in whole pixels.
fn parse_pixel(text: &str) -> Option<[u32; 2]> {
    let (x, y) = text.split_once(',')?;
    let side = |text: &str| text.trim().parse::<u32>().ok().filter(|v| *v <= MAX_SIDE);
    Some([side(x)?, side(y)?])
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
    fn a_replay_opens_in_the_window_or_renders_with_its_options() {
        let window = parse_words(&["--replay", "a.kenrun", "--frame", "3", "--cut", "side,40"]);
        let Ok(Command::Replay {
            request,
            out: None,
            smoke: None,
        }) = window
        else {
            panic!("expected a replay in the window, found {window:?}");
        };
        assert_eq!(request.run, PathBuf::from("a.kenrun"));
        assert_eq!(request.frame, Some(3));
        assert_eq!(request.cut, Some((CutAxis::Side, 40)));
        assert_eq!(request.stress, None);

        let shot = parse_words(&[
            "--replay",
            "a.kenrun",
            "--stress",
            "a.kenstress",
            "--colour",
            "pressure",
            "--out",
            "a.png",
            "--window",
            "--pointer",
            "400,300",
        ]);
        let Ok(Command::Replay {
            request,
            out: Some(out),
            smoke: None,
        }) = shot
        else {
            panic!("expected a replay screenshot, found {shot:?}");
        };
        assert_eq!(out, PathBuf::from("a.png"));
        assert_eq!(request.stress, Some(PathBuf::from("a.kenstress")));
        assert_eq!(request.colour.as_deref(), Some("pressure"));
        assert_eq!(request.subject, Subject::Window);
        assert_eq!(request.pointer, Some([400, 300]));

        assert_eq!(
            parse_words(&["--replay", "a.kenrun", "--dark"]),
            Err(CliError::NeedsReplayOut("--dark"))
        );
        assert_eq!(
            parse_words(&["--stress", "a.kenstress"]),
            Err(CliError::NeedsReplay("--stress"))
        );
        assert_eq!(
            parse_words(&["--replay", "a.kenrun", "--steps", "2"]),
            Err(CliError::NeedsScreenshot("--steps"))
        );
        assert_eq!(
            parse_words(&["--replay", "a", "--screenshot", "force"]),
            Err(CliError::Conflict("--replay", "--screenshot"))
        );
        assert!(matches!(
            parse_words(&["--replay", "a", "--cut", "diagonal,10"]),
            Err(CliError::InvalidValue { flag: "--cut", .. })
        ));
        // A smoke run of a recorded run, either way round; not with --out.
        for words in [
            ["--smoke-frames", "30", "--replay", "a"],
            ["--replay", "a", "--smoke-frames", "30"],
        ] {
            assert!(matches!(
                parse_words(&words),
                Ok(Command::Replay {
                    out: None,
                    smoke: Some(30),
                    ..
                })
            ));
        }
        assert_eq!(
            parse_words(&["--replay", "a", "--smoke-frames", "3", "--out", "a.png"]),
            Err(CliError::Conflict("--out", "--smoke-frames"))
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

    #[test]
    fn the_dissection_view_is_asked_for_with_what_to_show() {
        let Ok(Command::Dissect { request, out }) = parse_words(&[
            "--dissect",
            "--peel",
            "12",
            "--spread",
            "40",
            "--cut",
            "top,60",
            "--remove",
            "Brachialis",
            "--remove",
            "Supinator",
            "--select",
            "Humerus",
            "--fade-rest",
            "--pose",
            "elbow_flexion=90",
            "--pose",
            "shoulder_rotation=-20",
            "--out",
            "arm.png",
            "--dark",
            "--centre",
            "80,1200,190",
        ]) else {
            panic!("the dissection view was refused");
        };
        assert_eq!(out, Some(PathBuf::from("arm.png")));
        assert_eq!(
            request.setup,
            Setup {
                peel: Some(12),
                spread: Some(40),
                cut: Some((CutAxis::UpDown, 60)),
                remove: vec!["Brachialis".into(), "Supinator".into()],
                select: Some("Humerus".into()),
                fade_rest: true,
                with_partners: false,
                pose: vec![
                    ("elbow_flexion".into(), 90),
                    ("shoulder_rotation".into(), -20),
                ],
            }
        );
        assert_eq!(request.theme, Theme::Dark);
        assert_eq!(request.centre_mm, Some([80, 1200, 190]));

        for (words, wrong) in [
            (
                &["--dissect", "--dark"][..],
                CliError::NeedsDissectOut("--dark"),
            ),
            (
                &["--dissect", "--steps", "3"],
                CliError::NotForDissect("--steps"),
            ),
            (&["--dissect", "--fade-rest"], CliError::NothingToKeep),
            (&["--peel", "3"], CliError::NeedsDissect("--peel")),
            (
                &["--dissect", "--replay", "a.kenrun"],
                CliError::Conflict("--dissect", "--replay"),
            ),
        ] {
            assert_eq!(parse_words(words), Err(wrong));
        }
    }
}
