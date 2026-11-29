//! Lab registry and the shared control panel.

mod accuracy;
mod arm;
mod interfaces;
mod joints;
mod math;
mod muscle;
mod rigid;
mod shapes;
mod skeleton;
mod solving;
mod tissue;

use crate::view::{Control, ControlKind};
use crate::{Lab, LabError};

pub(crate) use arm::bone_surfaces;

/// One part of the book: its lab names in reading order and their constructor.
type Part = (
    &'static [&'static str],
    fn(&str) -> Option<Result<Box<dyn Lab>, LabError>>,
);

const PARTS: &[Part] = &[
    (math::NAMES, math::create),
    (rigid::NAMES, rigid::create),
    (skeleton::NAMES, skeleton::create),
    (muscle::NAMES, muscle::create),
    (arm::NAMES, arm::create),
    (joints::NAMES, joints::create),
    (tissue::NAMES, tissue::create),
    (solving::NAMES, solving::create),
    (accuracy::NAMES, accuracy::create),
    (shapes::NAMES, shapes::create),
    (interfaces::NAMES, interfaces::create),
    (tissue::sheets::NAMES, tissue::sheets::create),
];

pub(crate) fn names() -> Vec<&'static str> {
    PARTS
        .iter()
        .flat_map(|(names, _)| names.iter().copied())
        .collect()
}

pub(crate) fn create(name: &str) -> Result<Box<dyn Lab>, LabError> {
    PARTS
        .iter()
        .find_map(|(_, create)| create(name))
        .unwrap_or_else(|| Err(LabError::UnknownLab(name.into())))
}

/// The controls of one lab and their current values.
pub(crate) struct Panel {
    entries: Vec<(Control, f64)>,
}

impl Panel {
    pub(crate) fn new() -> Self {
        Self {
            entries: Vec::new(),
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn range(
        mut self,
        name: &str,
        label: &str,
        unit: &str,
        (min, max, step): (f64, f64, f64),
        default: f64,
        restarts: bool,
    ) -> Self {
        let control = Control {
            name: name.into(),
            label: label.into(),
            unit: unit.into(),
            kind: ControlKind::Range { min, max, step },
            default,
            restarts,
        };
        self.entries.push((control, default));
        self
    }

    pub(crate) fn choice(
        mut self,
        name: &str,
        label: &str,
        options: &[&str],
        default: usize,
    ) -> Self {
        let control = Control {
            name: name.into(),
            label: label.into(),
            unit: String::new(),
            kind: ControlKind::Choice {
                options: options.iter().map(|o| (*o).into()).collect(),
            },
            default: default as f64,
            restarts: true,
        };
        self.entries.push((control, default as f64));
        self
    }

    pub(crate) fn controls(&self) -> Vec<Control> {
        self.entries
            .iter()
            .map(|(control, _)| control.clone())
            .collect()
    }

    /// The current value of a control. Unknown names read as zero; lab code
    /// only asks for names it declared.
    pub(crate) fn get(&self, name: &str) -> f64 {
        self.entries
            .iter()
            .find(|(c, _)| c.name == name)
            .map_or(0.0, |(_, value)| *value)
    }

    /// Stores a new value and reports whether the experiment must restart.
    pub(crate) fn set(&mut self, name: &str, value: f64) -> Result<bool, LabError> {
        let (control, slot) = self
            .entries
            .iter_mut()
            .find(|(c, _)| c.name == name)
            .ok_or_else(|| LabError::UnknownControl(name.into()))?;
        let (min, max) = match &control.kind {
            ControlKind::Range { min, max, .. } => (*min, *max),
            ControlKind::Choice { options } => (0.0, options.len().saturating_sub(1) as f64),
        };
        if !value.is_finite() || value < min || value > max {
            return Err(LabError::OutOfRange {
                name: name.into(),
                value,
                min,
                max,
            });
        }
        *slot = match control.kind {
            ControlKind::Range { .. } => value,
            ControlKind::Choice { .. } => value.round(),
        };
        Ok(control.restarts)
    }
}

/// A time series kept for plotting, thinned so it never grows without bound.
pub(crate) struct Trace {
    points: Vec<[f64; 2]>,
    limit: usize,
}

impl Trace {
    pub(crate) fn new(limit: usize) -> Self {
        Self {
            points: Vec::new(),
            limit,
        }
    }

    pub(crate) fn clear(&mut self) {
        self.points.clear();
    }

    pub(crate) fn push(&mut self, x: f64, y: f64) {
        self.points.push([x, y]);
        if self.points.len() > self.limit {
            // Keep every second sample: halves resolution, preserves the whole span.
            let mut keep = false;
            self.points.retain(|_| {
                keep = !keep;
                keep
            });
        }
    }

    pub(crate) fn points(&self) -> Vec<[f64; 2]> {
        self.points.clone()
    }
}
