//! Which recorded frame is shown, and how it moves on.
//!
//! The player shows recorded frames only, never a blend of two: what is on
//! screen is what the run computed. Playing moves on one frame each time
//! the run's frame interval has passed, scaled by the speed.

/// Speeds offered, as multiples of the run's own time.
pub const SPEEDS: [f64; 6] = [0.05, 0.1, 0.25, 0.5, 1.0, 2.0];
/// The speed a run opens at: a tenth of real time, so that a curl of about
/// 1.7 s takes about 17 s.
pub const DEFAULT_SPEED: f64 = 0.1;

#[derive(Clone, Debug, PartialEq)]
pub struct Playback {
    frame: usize,
    frames: usize,
    /// Seconds of run time between frames.
    interval: f64,
    playing: bool,
    /// Multiple of the run's time.
    speed: f64,
    /// Run time gone by since the shown frame was reached.
    clock: f64,
    /// Whether playing starts again from the first frame at the end.
    pub looping: bool,
}

impl Playback {
    /// At the first of `frames` frames, `interval` seconds apart, paused.
    pub fn new(frames: usize, interval: f64) -> Self {
        Self {
            frame: 0,
            frames: frames.max(1),
            interval: if interval.is_finite() && interval > 0.0 {
                interval
            } else {
                1.0
            },
            playing: false,
            speed: DEFAULT_SPEED,
            clock: 0.0,
            looping: false,
        }
    }

    pub fn frame(&self) -> usize {
        self.frame
    }

    pub fn last(&self) -> usize {
        self.frames - 1
    }

    pub fn playing(&self) -> bool {
        self.playing
    }

    pub fn speed(&self) -> f64 {
        self.speed
    }

    pub fn set_speed(&mut self, speed: f64) {
        if speed.is_finite() && speed > 0.0 {
            self.speed = speed;
        }
    }

    /// Starts or stops. Playing from the last frame starts from the first.
    pub fn set_playing(&mut self, playing: bool) {
        if playing && self.frame == self.last() {
            self.frame = 0;
        }
        self.playing = playing && self.frames > 1;
        self.clock = 0.0;
    }

    /// Shows frame `frame` (held to the run), keeping play or pause.
    pub fn seek(&mut self, frame: usize) {
        self.frame = frame.min(self.last());
        self.clock = 0.0;
    }

    /// Pauses and moves `by` frames, held to the run.
    pub fn step(&mut self, by: isize) {
        self.playing = false;
        self.seek(self.frame.saturating_add_signed(by));
    }

    /// Lets `elapsed` seconds of real time pass. Returns whether the frame
    /// shown changed.
    pub fn tick(&mut self, elapsed: f64) -> bool {
        if !self.playing || !elapsed.is_finite() || elapsed <= 0.0 {
            return false;
        }
        let before = self.frame;
        self.clock += elapsed * self.speed;
        while self.clock >= self.interval {
            self.clock -= self.interval;
            if self.frame < self.last() {
                self.frame += 1;
            } else if self.looping {
                self.frame = 0;
            } else {
                self.playing = false;
                self.clock = 0.0;
                break;
            }
        }
        self.frame != before
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn playing_moves_on_a_frame_per_scaled_interval_and_stops_at_the_end() {
        let mut playback = Playback::new(4, 0.05);
        assert!(!playback.tick(1.0), "paused: nothing moves");
        playback.set_speed(1.0);
        playback.set_playing(true);
        assert!(!playback.tick(0.04));
        assert!(playback.tick(0.02));
        assert_eq!(playback.frame(), 1);
        // Half speed: 0.1 s of real time per frame; 0.01 s of run time was
        // left over from the last frame.
        playback.set_speed(0.5);
        assert!(!playback.tick(0.07));
        assert!(playback.tick(0.02));
        assert_eq!(playback.frame(), 2);
        // A long pause in drawing skips frames rather than lagging.
        playback.set_speed(1.0);
        assert!(playback.tick(10.0));
        assert_eq!(playback.frame(), 3);
        assert!(!playback.playing());
        // Playing again from the end starts at the beginning.
        playback.set_playing(true);
        assert_eq!(playback.frame(), 0);
    }

    #[test]
    fn stepping_and_seeking_stay_inside_the_run() {
        let mut playback = Playback::new(3, 0.05);
        playback.set_playing(true);
        playback.step(-1);
        assert_eq!(playback.frame(), 0);
        assert!(!playback.playing(), "a step pauses");
        playback.step(5);
        assert_eq!(playback.frame(), 2);
        playback.seek(99);
        assert_eq!(playback.frame(), 2);
        playback.looping = true;
        playback.set_speed(1.0);
        playback.set_playing(true);
        playback.seek(2);
        assert!(playback.tick(0.05));
        assert_eq!(playback.frame(), 0, "looping goes round");
        assert!(playback.playing());
    }

    #[test]
    fn a_single_frame_never_plays() {
        let mut playback = Playback::new(1, 0.05);
        playback.set_playing(true);
        assert!(!playback.playing());
        assert!(!playback.tick(1.0));
    }
}
