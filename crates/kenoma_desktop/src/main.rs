//! The `kenoma` binary: the application window, plus headless commands for
//! automated checks.

use std::process::ExitCode;

use kenoma_desktop::cli::{self, Command};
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
            app::run(None).map_err(|error| error.to_string())?;
        }
        Command::Smoke { frames } => {
            let report = app::run(Some(frames))
                .map_err(|error| error.to_string())?
                .ok_or("the smoke run produced no report")?;
            println!(
                "smoke: {} frames drawn, {} with the 3D viewport rendered; labs shown: {}; \
                 rendered by {}",
                report.frames_drawn,
                report.viewport_frames,
                report.labs_shown.join(", "),
                report.adapter,
            );
            if let Some(failure) = report.failure() {
                return Err(format!("smoke run failed: {failure}"));
            }
        }
    }
    Ok(())
}
