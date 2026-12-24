//! The `kenoma` binary: the application window, plus headless commands for
//! automated checks.

use std::process::ExitCode;

use kenoma_desktop::app::Opening;
use kenoma_desktop::cli::{self, Command};
use kenoma_desktop::replay::ReplayRun;
use kenoma_desktop::{app, headless};

/// Exit status for a command line that could not be understood.
const USAGE_ERROR: u8 = 2;

fn main() -> ExitCode {
    let command = match cli::parse(std::env::args().skip(1)) {
        Ok(command) => command,
        Err(error) => {
            eprintln!("kenoma: {error}\n\n{}", cli::USAGE);
            return ExitCode::from(USAGE_ERROR);
        }
    };
    match run(command) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("kenoma: {message}");
            ExitCode::FAILURE
        }
    }
}

fn run(command: Command) -> Result<(), String> {
    match command {
        Command::Help => println!("{}", cli::USAGE),
        Command::ListLabs => {
            for name in biomech_labs::names() {
                println!("{name}");
            }
        }
        Command::Screenshot { request, out } => {
            let shot = headless::screenshot(&request, &out).map_err(|error| error.to_string())?;
            println!(
                "wrote {} ({}×{}, lab `{}` at t = {:.2} s, {} of {} labels in view, rendered by {})",
                out.display(),
                shot.width,
                shot.height,
                request.lab,
                shot.time,
                shot.labels_visible,
                shot.labels_total,
                shot.adapter,
            );
        }
        Command::Window => {
            app::run(None, None).map_err(|error| error.to_string())?;
        }
        Command::Replay {
            request,
            out: Some(out),
            ..
        } => {
            let shot =
                headless::replay_screenshot(&request, &out).map_err(|error| error.to_string())?;
            println!(
                "wrote {} ({}×{}, {} at t = {:.3} s, rendered by {})",
                out.display(),
                shot.shot.width,
                shot.shot.height,
                request.run.display(),
                shot.shot.time,
                shot.shot.adapter,
            );
            if let Some(pointed) = shot.pointed {
                println!("under the pointer: {pointed}");
            }
        }
        Command::Replay {
            request,
            out: None,
            smoke: None,
        } => {
            let run = ReplayRun::open(&request.run, request.stress_path().as_deref())
                .map_err(|error| error.to_string())?;
            let opening = Opening::Replay(Box::new(run), request);
            app::run(None, Some(opening)).map_err(|error| error.to_string())?;
        }
        Command::Replay {
            request,
            out: None,
            smoke: Some(frames),
        } => {
            let run = ReplayRun::open(&request.run, request.stress_path().as_deref())
                .map_err(|error| error.to_string())?;
            let opening = Opening::Replay(Box::new(run), request);
            let report = app::run(Some(frames), Some(opening))
                .map_err(|error| error.to_string())?
                .ok_or("the smoke run produced no report")?;
            smoke_verdict(&report)?;
        }
        Command::Dissect {
            request,
            out: Some(out),
        } => {
            let shot =
                headless::dissect_screenshot(&request, &out).map_err(|error| error.to_string())?;
            println!(
                "wrote {} ({}×{}, the dissection view, rendered by {})",
                out.display(),
                shot.shot.width,
                shot.shot.height,
                shot.shot.adapter,
            );
            if let Some(pointed) = shot.pointed {
                println!("under the pointer: {pointed}");
            }
        }
        Command::Dissect { request, out: None } => {
            app::run(None, Some(Opening::Dissection(request)))
                .map_err(|error| error.to_string())?;
        }
        Command::Smoke { frames } => {
            let report = app::run(Some(frames), None)
                .map_err(|error| error.to_string())?
                .ok_or("the smoke run produced no report")?;
            smoke_verdict(&report)?;
        }
    }
    Ok(())
}

/// Prints what a smoke run saw; an error if it does not count as a pass.
fn smoke_verdict(report: &app::SmokeReport) -> Result<(), String> {
    println!(
        "smoke: {} frames drawn, {} with the 3D viewport rendered; shown: {}; rendered by {}",
        report.frames_drawn,
        report.viewport_frames,
        report.labs_shown.join(", "),
        report.adapter,
    );
    match report.failure() {
        Some(failure) => Err(format!("smoke run failed: {failure}")),
        None => Ok(()),
    }
}
