//! Labs for the part of the book on solving: stiff equations and implicit
//! steps, linear systems, and the checks the simulator is held to.
//!
//! Every stepping rule and every linear solver these labs run is the
//! simulator's own, from `biomech::integrate`, `biomech::descent` and
//! `biomech::tissue`. The labs set up a problem, count the work and draw it.
//! One exception: `newton-shift` factorises its small band matrices itself,
//! because the shifted step needs a factorisation to say whether a matrix
//! is positive definite and the browser build has no direct solver; the
//! energies, forces and both stiffness matrices it uses are the simulator's.

mod descent_paths;
mod iteration_budget;
mod newton_shift;
mod solver_race;
mod step_halving;
mod stiff_decay;
mod stiff_tendon;
mod tissue_iterations;
mod tissue_skeleton;
mod tissue_wobble;

use crate::view::{Frame, Item, PlotSpec, Readout, Role, Series, SeriesKind, Source};
use crate::{Lab, LabError};

pub(crate) const NAMES: &[&str] = &[
    "stiff-decay",
    "stiff-tendon",
    "descent-paths",
    "tissue-iterations",
    "newton-shift",
    "tissue-skeleton",
    "tissue-wobble",
    "damped-wobble",
    "energy-ledger",
    "step-halving",
    "solver-race",
    "iteration-budget",
];

pub(crate) fn create(name: &str) -> Option<Result<Box<dyn Lab>, LabError>> {
    fn boxed<L: Lab + 'static>(lab: Result<L, LabError>) -> Result<Box<dyn Lab>, LabError> {
        lab.map(|lab| Box::new(lab) as Box<dyn Lab>)
    }
    match name {
        "stiff-decay" => Some(Ok(Box::new(stiff_decay::StiffDecayLab::new()))),
        "stiff-tendon" => Some(boxed(stiff_tendon::StiffTendonLab::new())),
        "descent-paths" => Some(Ok(Box::new(descent_paths::DescentPathsLab::new()))),
        "tissue-iterations" => Some(boxed(tissue_iterations::TissueIterationsLab::new())),
        "newton-shift" => Some(boxed(newton_shift::NewtonShiftLab::new())),
        "tissue-skeleton" => Some(boxed(tissue_skeleton::TissueSkeletonLab::new())),
        "tissue-wobble" => Some(boxed(tissue_wobble::TissueWobbleLab::new(
            tissue_wobble::Experiment::Wobble,
        ))),
        "damped-wobble" => Some(boxed(tissue_wobble::TissueWobbleLab::new(
            tissue_wobble::Experiment::DampedWobble,
        ))),
        "energy-ledger" => Some(boxed(tissue_wobble::TissueWobbleLab::new(
            tissue_wobble::Experiment::Ledger,
        ))),
        "step-halving" => Some(boxed(step_halving::StepHalvingLab::new())),
        "solver-race" => Some(boxed(solver_race::SolverRaceLab::new())),
        "iteration-budget" => Some(boxed(iteration_budget::IterationBudgetLab::new())),
        _ => None,
    }
}

/// The viewer's Step button advances a lab by six frames.
const FRAMES_PER_PRESS: f64 = 6.0;
/// Slack when counting whole presses out of accumulated time.
const PRESS_SLACK: f64 = 1e-9;

/// For labs that take one whole step, iteration or sample at a time: turns
/// the time handed to `advance` into a count of whole presses of Step. While
/// playing, one press goes by every `seconds` of real time.
struct Presses {
    /// Time one press stands for, in seconds.
    seconds: f64,
    /// Time received but not yet counted, in presses.
    pending: f64,
    taken: u32,
}

impl Presses {
    fn every(seconds: f64) -> Self {
        Self {
            seconds,
            pending: 0.0,
            taken: 0,
        }
    }

    /// Seconds per rendered frame that make one press of Step one press here.
    fn frame_seconds(&self) -> f64 {
        self.seconds / FRAMES_PER_PRESS
    }

    fn clear(&mut self) {
        self.pending = 0.0;
        self.taken = 0;
    }

    /// Adds `seconds` and returns how many whole presses that completes, at most `room`.
    fn take(&mut self, seconds: f64, room: u32) -> u32 {
        self.pending += seconds.max(0.0) / self.seconds;
        let whole = (self.pending + PRESS_SLACK).floor().min(f64::from(room));
        self.pending = if whole >= f64::from(room) {
            0.0
        } else {
            (self.pending - whole).max(0.0)
        };
        self.taken += whole as u32;
        whole as u32
    }

    /// Time shown on the lab's clock: the presses taken so far.
    fn time(&self) -> f64 {
        f64::from(self.taken) * self.seconds
    }
}

fn readout(label: &str, value: f64, unit: &str) -> Readout {
    Readout {
        label: label.into(),
        value,
        unit: unit.into(),
    }
}

fn plot_spec(name: &str, title: &str, x_label: &str, y_label: &str) -> PlotSpec {
    PlotSpec {
        name: name.into(),
        title: title.into(),
        x_label: x_label.into(),
        y_label: y_label.into(),
    }
}

fn series(label: &str, points: Vec<[f64; 2]>, kind: SeriesKind) -> Series {
    Series {
        label: label.into(),
        points,
        kind,
        source: None,
    }
}

fn source(id: &str, used_for: &str) -> Source {
    Source {
        id: id.into(),
        used_for: used_for.into(),
    }
}

fn label(at: [f64; 3], text: impl Into<String>) -> Item {
    Item::Label {
        at,
        text: text.into(),
    }
}

fn line(points: Vec<[f64; 3]>, role: Role) -> Item {
    Item::Line { points, role }
}

fn sphere(center: [f64; 3], radius: f64, role: Role) -> Item {
    Item::Sphere {
        center,
        radius,
        role,
    }
}

/// The frame shown when a model cannot produce its picture: the reason, and nothing else.
fn failed_frame(time: f64, error: &LabError) -> Frame {
    Frame {
        time,
        readouts: Vec::new(),
        scene: Vec::new(),
        plots: Vec::new(),
        notice: format!("This laboratory could not draw its model: {error}"),
    }
}

/// A number for a scene label: at most `decimals` decimals, without trailing zeros.
fn number(value: f64, decimals: usize) -> String {
    let text = format!("{value:.decimals$}");
    let text = if text.contains('.') {
        text.trim_end_matches('0').trim_end_matches('.')
    } else {
        text.as_str()
    };
    if text.is_empty() || text == "-0" {
        "0".into()
    } else {
        text.into()
    }
}

/// A graph drawn in the scene's x–y plane: where its origin sits, and how
/// many scene metres stand for one unit along each axis.
#[derive(Clone, Copy)]
struct Graph {
    origin: [f64; 2],
    scale: [f64; 2],
}

impl Graph {
    /// The scene position of the graph point `(x, y)`.
    fn at(&self, x: f64, y: f64) -> [f64; 3] {
        let [ox, oy] = self.origin;
        let [sx, sy] = self.scale;
        [ox + sx * x, oy + sy * y, 0.0]
    }

    /// A numbered axis from value `from` to `to` in `ticks` equal divisions,
    /// every `major`-th one numbered. A horizontal axis lies at height
    /// `across` (in the units of the other axis), a vertical one at that x.
    #[allow(clippy::too_many_arguments)]
    fn axis(
        &self,
        horizontal: bool,
        (from, to): (f64, f64),
        across: f64,
        (ticks, major): (u32, u32),
        decimals: usize,
        unit: &str,
    ) -> Vec<Item> {
        let place = |value: f64| {
            if horizontal {
                self.at(value, across)
            } else {
                self.at(across, value)
            }
        };
        let (start, end) = (place(from), place(to));
        let length = (end[0] - start[0]).hypot(end[1] - start[1]);
        let mut items = vec![line(vec![start, end], Role::Guide)];
        for tick in 0..=ticks {
            let fraction = f64::from(tick) / f64::from(ticks.max(1));
            let value = from + (to - from) * fraction;
            let [x, y, _] = place(value);
            let numbered = major > 0 && tick % major == 0;
            let half = length * if numbered { 0.018 } else { 0.009 };
            let (dx, dy) = if horizontal { (0.0, half) } else { (half, 0.0) };
            items.push(line(
                vec![[x - dx, y - dy, 0.0], [x + dx, y + dy, 0.0]],
                Role::Guide,
            ));
            if numbered {
                let text = format!("{} {unit}", number(value, decimals));
                let offset = 0.055 * length;
                let at = if horizontal {
                    [x, y - offset, 0.0]
                } else {
                    [x - 1.6 * offset, y, 0.0]
                };
                items.push(label(at, text.trim()));
            }
        }
        items
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn presses_count_six_frames_as_one_press_however_the_time_arrives() {
        let mut presses = Presses::every(0.2);
        let frame = presses.frame_seconds();
        let counted: u32 = (0..60).map(|_| presses.take(frame, 100)).sum();
        assert_eq!(counted, 10);
        assert_eq!(presses.take(0.5, 100), 2);
        assert_eq!(presses.take(0.1, 100), 1);
        assert_eq!(presses.take(-3.0, 100), 0);
        assert!((presses.time() - 2.6).abs() < 1e-12);
        // No more presses are counted than there is room for, and none are owed afterwards.
        assert_eq!(presses.take(10.0, 3), 3);
        assert_eq!(presses.take(0.19, 100), 0);
        presses.clear();
        assert_eq!((presses.take(0.19, 100), presses.time()), (0, 0.0));
    }

    #[test]
    fn scene_numbers_drop_trailing_zeros() {
        assert_eq!(number(1.50, 2), "1.5");
        assert_eq!(number(-0.001, 2), "0");
        assert_eq!(number(20.0, 0), "20");
        assert_eq!(number(0.36, 3), "0.36");
    }
}
