//! The stress of a recorded run (`.kenstress`), and how its values become
//! colours.
//!
//! The defaults are those of P6's web viewer of the curl
//! (`reports/p6-stress-display.md`, decisions 1–3): active fibre stress
//! first; viridis for quantities of one sign and Moreland's cool–warm,
//! centred on zero, for signed ones (`biomech_labs::view::ColourMap`, which
//! both viewers share); and a range from the 1st to the 99th percentile of
//! the chosen quantity over every muscle and every frame of the run, so
//! that a few hot spots at attachments and contacts do not take the whole
//! scale. Values beyond the range are drawn in the end colours.

use std::cell::OnceCell;

use biomech_arm::tissue_recording::Recording;
use biomech_arm::tissue_stress::{Channel, StressRecording};
use biomech_labs::view::ColourMap;

use super::inside::VolumeTrack;
use super::run::ReplayError;

/// Lower and upper share of the values left out of the automatic range.
pub const ROBUST_SHARES: (f64, f64) = (0.01, 0.99);
/// Frame times of a run and its stress file may differ by single-precision
/// rounding (the recording stores `f32` times); this much, in seconds, and
/// no more.
const TIME_TOLERANCE: f64 = 1e-5;
/// The key of the quantity shown first.
pub const DEFAULT_CHANNEL: &str = "fibre_active";

/// A run's stress at every surface vertex, frame by frame.
#[derive(Debug)]
pub struct StressTrack {
    pub channels: Vec<Channel>,
    /// The stress file's own description of the run.
    pub description: String,
    /// How the stress was recovered, in a sentence.
    pub recovery: String,
    /// `values[frame][body][channel][vertex]`, pascals.
    values: Vec<Vec<Vec<Vec<f32>>>>,
    /// The robust range of each channel over the whole run, worked out the
    /// first time it is asked for.
    run_ranges: Vec<OnceCell<(f64, f64)>>,
    /// The stress inside the bodies (version 3 files); `None` otherwise.
    pub volume: Option<VolumeTrack>,
}

impl StressTrack {
    /// The stress file `file` as the stress of `recording`, refused unless
    /// it has the same muscles with the same vertices at the same times.
    pub fn new(file: StressRecording, recording: &Recording) -> Result<Self, ReplayError> {
        let mismatch = |what: String| Err(ReplayError::NotThisRun(what));
        let bodies = &recording.header.bodies;
        if file.header.bodies.len() != bodies.len() {
            return mismatch(format!(
                "it has {} muscles, the recording {}",
                file.header.bodies.len(),
                bodies.len()
            ));
        }
        for (theirs, ours) in file.header.bodies.iter().zip(bodies) {
            if theirs.name != ours.name || theirs.vertices != ours.vertices {
                return mismatch(format!(
                    "it has `{}` with {} vertices where the recording has `{}` with {}",
                    theirs.name, theirs.vertices, ours.name, ours.vertices
                ));
            }
        }
        if file.frames.len() != recording.frames.len() {
            return mismatch(format!(
                "it has {} frames, the recording {}",
                file.frames.len(),
                recording.frames.len()
            ));
        }
        for (index, (time, frame)) in file.header.times.iter().zip(&recording.frames).enumerate() {
            if (time - frame.time).abs() > TIME_TOLERANCE {
                return mismatch(format!(
                    "its frame {index} is at {time:.4} s, the recording's at {:.4} s",
                    frame.time
                ));
            }
        }
        let channel_count = file.header.channels.len();
        let volume = VolumeTrack::of(&file);
        let values = file
            .frames
            .into_iter()
            .map(|frame| {
                frame
                    .into_iter()
                    .map(|body| {
                        body.channels
                            .into_iter()
                            .map(|values| values.into_iter().map(|v| v as f32).collect())
                            .collect()
                    })
                    .collect()
            })
            .collect();
        Ok(Self {
            channels: file.header.channels,
            description: file.header.description,
            recovery: file.header.recovery,
            values,
            run_ranges: (0..channel_count).map(|_| OnceCell::new()).collect(),
            volume,
        })
    }

    /// Position of the channel `key` in [`Self::channels`].
    pub fn channel_index(&self, key: &str) -> Option<usize> {
        self.channels.iter().position(|c| c.key == key)
    }

    /// The channel shown when the file is opened: active fibre stress, or
    /// the first channel of a file without it.
    pub fn default_channel(&self) -> usize {
        self.channel_index(DEFAULT_CHANNEL).unwrap_or(0)
    }

    /// The values of `channel` on `body` in `frame`, one per surface vertex.
    pub fn values(&self, frame: usize, body: usize, channel: usize) -> Option<&[f32]> {
        self.values
            .get(frame)?
            .get(body)?
            .get(channel)
            .map(Vec::as_slice)
    }

    /// Every value of `channel`, over every muscle, in `frame` or (with
    /// `None`) in every frame.
    fn gather(&self, channel: usize, frame: Option<usize>) -> Vec<f32> {
        let frames: Vec<&Vec<Vec<Vec<f32>>>> = match frame {
            Some(f) => self.values.get(f).into_iter().collect(),
            None => self.values.iter().collect(),
        };
        frames
            .into_iter()
            .flat_map(|bodies| bodies.iter().filter_map(|body| body.get(channel)))
            .flatten()
            .copied()
            .filter(|v| v.is_finite())
            .collect()
    }

    /// The smallest and largest value of `channel` (over the run, or in
    /// one frame), or the 1st and 99th percentiles with `robust`.
    pub fn extent(&self, channel: usize, frame: Option<usize>, robust: bool) -> (f64, f64) {
        let compute = || {
            let mut values = self.gather(channel, frame);
            if robust {
                percentiles(&mut values, ROBUST_SHARES)
            } else {
                let low = values.iter().copied().fold(f32::INFINITY, f32::min);
                let high = values.iter().copied().fold(f32::NEG_INFINITY, f32::max);
                if low <= high {
                    (f64::from(low), f64::from(high))
                } else {
                    (0.0, 0.0)
                }
            }
        };
        match (frame, robust, self.run_ranges.get(channel)) {
            (None, true, Some(cell)) => *cell.get_or_init(compute),
            _ => compute(),
        }
    }
}

/// The values at the shares `(low, high)` of `values` by nearest rank, as
/// the web viewer takes them; zeros when there are none.
pub fn percentiles(values: &mut [f32], (low, high): (f64, f64)) -> (f64, f64) {
    if values.is_empty() {
        return (0.0, 0.0);
    }
    values.sort_by(f32::total_cmp);
    let last = values.len() - 1;
    let at = |share: f64| {
        let place = ((share * last as f64).round() as usize).min(last);
        values.get(place).copied().map_or(0.0, f64::from)
    };
    (at(low), at(high))
}

/// How the colour range is chosen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RangeMode {
    /// 1st to 99th percentile over the whole run (the default).
    RunPercentiles,
    /// 1st to 99th percentile in the frame shown.
    FramePercentiles,
    /// Smallest to largest over the whole run.
    RunExtremes,
    /// From zero (or minus this) to this many kilopascals.
    Fixed(f64),
}

impl RangeMode {
    pub const CHOICES: [(&'static str, Self); 4] = [
        ("Whole run, 1st–99th percentile", Self::RunPercentiles),
        ("This frame, 1st–99th percentile", Self::FramePercentiles),
        ("Whole run, smallest to largest", Self::RunExtremes),
        ("Fixed", Self::Fixed(500.0)),
    ];

    pub fn label(self) -> &'static str {
        Self::CHOICES
            .iter()
            .find(|(_, mode)| std::mem::discriminant(mode) == std::mem::discriminant(&self))
            .map_or("", |(label, _)| label)
    }
}

/// The values a colour bar runs between, and its colours.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ColourScale {
    pub low: f64,
    pub high: f64,
    pub map: ColourMap,
}

impl ColourScale {
    /// The scale for values from `low` to `high`, as the web viewer sets
    /// it: a signed quantity symmetric about zero (at least ±1 Pa), on the
    /// cool–warm map; a quantity of one sign from zero, or from `low` when
    /// that is below zero, to `high` (at least 1 Pa), on viridis.
    pub fn for_extent(low: f64, high: f64, signed: bool) -> Self {
        if signed {
            let reach = low.abs().max(high.abs()).max(1.0);
            Self {
                low: -reach,
                high: reach,
                map: ColourMap::CoolWarm,
            }
        } else {
            Self {
                low: low.min(0.0),
                high: high.max(1.0),
                map: ColourMap::Viridis,
            }
        }
    }

    /// The scale for a fixed top of `top` in the quantity's own unit.
    pub fn fixed(top: f64, signed: bool) -> Self {
        let top = if top.is_finite() && top > 0.0 {
            top
        } else {
            1.0
        };
        if signed {
            Self {
                low: -top,
                high: top,
                map: ColourMap::CoolWarm,
            }
        } else {
            Self {
                low: 0.0,
                high: top,
                map: ColourMap::Viridis,
            }
        }
    }

    /// Where `value` lies on the bar, 0 at its foot and 1 at its head;
    /// beyond the ends it is held at them by the colour map.
    pub fn place(&self, value: f64) -> f64 {
        let span = self.high - self.low;
        if span > 0.0 {
            (value - self.low) / span
        } else {
            0.5
        }
    }

    /// The sRGB colour of `value`, components from 0 to 1.
    pub fn colour(&self, value: f64) -> [f64; 3] {
        self.map.colour(self.place(value))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percentiles_are_taken_by_nearest_rank() {
        let mut values: Vec<f32> = (0..=100).rev().map(|v| v as f32).collect();
        assert_eq!(percentiles(&mut values, ROBUST_SHARES), (1.0, 99.0));
        assert_eq!(percentiles(&mut [], ROBUST_SHARES), (0.0, 0.0));
        assert_eq!(percentiles(&mut [3.0], ROBUST_SHARES), (3.0, 3.0));
    }

    #[test]
    fn the_scales_follow_the_web_viewer() {
        let signed = ColourScale::for_extent(-2.0e5, 5.0e4, true);
        assert_eq!((signed.low, signed.high), (-2.0e5, 2.0e5));
        assert_eq!(signed.map, ColourMap::CoolWarm);
        // Zero is the middle of a signed scale: cool–warm's grey.
        assert!((signed.place(0.0) - 0.5).abs() < 1e-12);

        let one_sign = ColourScale::for_extent(3.0e3, 4.0e5, false);
        assert_eq!((one_sign.low, one_sign.high), (0.0, 4.0e5));
        assert_eq!(one_sign.map, ColourMap::Viridis);
        // Beyond the range: the end colours.
        assert_eq!(one_sign.colour(9.9e9), ColourMap::Viridis.colour(1.0));
        assert_eq!(one_sign.colour(-1.0), ColourMap::Viridis.colour(0.0));

        let flat = ColourScale::for_extent(0.0, 0.0, false);
        assert_eq!((flat.low, flat.high), (0.0, 1.0));
        let fixed = ColourScale::fixed(-3.0, true);
        assert_eq!((fixed.low, fixed.high), (-1.0, 1.0));
    }
}
