//! What has been done to the arm on the table, and undoing it.

// Pieces are numbered by the catalogue; every list here has one entry each.
#![allow(clippy::indexing_slicing)]

use glam::Vec3;

use crate::replay::player::Cut;

/// Most steps that can be undone.
const MOST_STEPS: usize = 200;

/// How far spreading carries a structure away from the limb's line, as a
/// multiple of how far it lies from it, at full spread.
const SPREAD_ACROSS: f32 = 2.5;
/// How far spreading stretches the limb's line from the elbow, at full
/// spread.
const SPREAD_ALONG: f32 = 0.35;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Presence {
    #[default]
    Whole,
    /// Drawn faint, and pointed through.
    SeeThrough,
    Removed,
}

/// Where everything is.
#[derive(Clone, Debug, PartialEq)]
pub struct Arrangement {
    /// One per structure.
    pub presence: Vec<Presence>,
    /// How far each has been pulled out by hand, metres.
    pub pulled: Vec<Vec3>,
    /// How many structures have been peeled off, in the peel order.
    pub peeled: usize,
    /// How far the structures are spread apart, 0 to 1.
    pub spread: f32,
    pub cut: Option<Cut>,
    /// The joints' angles in degrees, in the model's order; `None` in the
    /// atlas's pose.
    pub pose: Option<Vec<f32>>,
}

impl Arrangement {
    pub fn whole(structures: usize) -> Self {
        Self {
            presence: vec![Presence::Whole; structures],
            pulled: vec![Vec3::ZERO; structures],
            peeled: 0,
            spread: 0.0,
            cut: None,
            pose: None,
        }
    }

    /// Lifts off, or lays back, the structures between where the peeling
    /// stands and `count` steps along `order`.
    pub fn peel_to(&mut self, order: &[usize], count: usize) {
        let count = count.min(order.len());
        let off = self.peeled < count;
        for &piece in &order[self.peeled.min(count)..self.peeled.max(count)] {
            self.presence[piece] = if off {
                Presence::Removed
            } else {
                Presence::Whole
            };
        }
        self.peeled = count;
    }

    /// Makes everything but `kept` see-through; what is removed stays off.
    pub fn fade_rest(&mut self, kept: usize) {
        for presence in &mut self.presence {
            if *presence == Presence::Whole {
                *presence = Presence::SeeThrough;
            }
        }
        self.presence[kept] = Presence::Whole;
    }

    /// Leaves `kept`, whole, and `guide`, see-through; takes the rest away.
    pub fn single_out(&mut self, kept: &[usize], guide: &[usize]) {
        self.presence.fill(Presence::Removed);
        for &index in guide {
            self.presence[index] = Presence::SeeThrough;
        }
        for &index in kept {
            self.presence[index] = Presence::Whole;
        }
    }
}

/// The nearest point to `from` on the line through `axis`.
fn nearest_on(axis: &[Vec3], from: Vec3) -> Vec3 {
    axis.windows(2)
        .map(|ends| {
            let along = ends[1] - ends[0];
            let share = (from - ends[0]).dot(along) / along.length_squared().max(f32::EPSILON);
            ends[0] + along * share.clamp(0.0, 1.0)
        })
        .min_by(|a, b| {
            a.distance_squared(from)
                .total_cmp(&b.distance_squared(from))
        })
        .unwrap_or(from)
}

/// The way out of the limb from `centre`: straight away from its line, or
/// forwards for what lies on it.
pub fn outward(axis: &[Vec3], centre: Vec3) -> Vec3 {
    (centre - nearest_on(axis, centre)).normalize_or(Vec3::X)
}

/// How far spreading by `spread` moves a structure centred at `centre`:
/// straight away from the limb's line in proportion to its distance from it,
/// so that what lies outside stays outside, and along the line away from the
/// elbow (its second point) so that the joints open.
pub fn spread_offset(axis: &[Vec3], centre: Vec3, spread: f32) -> Vec3 {
    let on = nearest_on(axis, centre);
    let elbow = axis.get(1).copied().unwrap_or(on);
    ((centre - on) * SPREAD_ACROSS + (on - elbow) * SPREAD_ALONG) * spread
}

/// An arrangement and the ones before and after it.
#[derive(Clone, Debug)]
pub struct History {
    now: Arrangement,
    past: Vec<Arrangement>,
    future: Vec<Arrangement>,
    /// The drag or slide whose changes are being gathered into one step.
    gathering: Option<&'static str>,
}

impl History {
    pub fn new(start: Arrangement) -> Self {
        Self {
            now: start,
            past: Vec::new(),
            future: Vec::new(),
            gathering: None,
        }
    }

    pub fn now(&self) -> &Arrangement {
        &self.now
    }

    /// Makes a change that is undone on its own.
    pub fn change(&mut self, edit: impl FnOnce(&mut Arrangement)) {
        self.gathering = None;
        self.apply(edit, true);
    }

    /// Makes one of a run of changes, `what`, that are undone together until
    /// [`Self::settle`] or another change.
    pub fn slide(&mut self, what: &'static str, edit: impl FnOnce(&mut Arrangement)) {
        let first = self.gathering != Some(what);
        if self.apply(edit, first) {
            self.gathering = Some(what);
        }
    }

    /// Ends a run of [`Self::slide`] changes.
    pub fn settle(&mut self) {
        self.gathering = None;
    }

    /// Whether anything changed.
    fn apply(&mut self, edit: impl FnOnce(&mut Arrangement), step: bool) -> bool {
        let mut next = self.now.clone();
        edit(&mut next);
        if next == self.now {
            return false;
        }
        let before = std::mem::replace(&mut self.now, next);
        if step {
            self.past.push(before);
            if self.past.len() > MOST_STEPS {
                self.past.remove(0);
            }
        }
        self.future.clear();
        true
    }

    pub fn can_undo(&self) -> bool {
        !self.past.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.future.is_empty()
    }

    pub fn undo(&mut self) {
        self.gathering = None;
        if let Some(before) = self.past.pop() {
            self.future.push(std::mem::replace(&mut self.now, before));
        }
    }

    pub fn redo(&mut self) {
        self.gathering = None;
        if let Some(after) = self.future.pop() {
            self.past.push(std::mem::replace(&mut self.now, after));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn undo_and_redo_walk_the_same_steps() {
        let mut history = History::new(Arrangement::whole(3));
        history.change(|a| a.presence[1] = Presence::Removed);
        history.change(|a| a.presence[2] = Presence::SeeThrough);
        let end = history.now().clone();
        history.undo();
        assert_eq!(history.now().presence[2], Presence::Whole);
        assert_eq!(history.now().presence[1], Presence::Removed);
        history.undo();
        assert_eq!(history.now(), &Arrangement::whole(3));
        assert!(!history.can_undo());
        history.redo();
        history.redo();
        assert_eq!(history.now(), &end);
        assert!(!history.can_redo());
    }

    #[test]
    fn a_slide_is_one_step_and_no_change_is_none() {
        let mut history = History::new(Arrangement::whole(1));
        history.change(|a| a.peeled = 0);
        assert!(!history.can_undo());
        for spread in [0.1, 0.2, 0.3] {
            history.slide("spread", |a| a.spread = spread);
        }
        history.settle();
        history.slide("spread", |a| a.spread = 0.9);
        history.undo();
        assert_eq!(history.now().spread, 0.3);
        history.undo();
        assert_eq!(history.now().spread, 0.0);
    }

    #[test]
    fn peeling_back_restores_only_what_it_passes() {
        let mut arrangement = Arrangement::whole(4);
        let order = [2, 0, 3];
        arrangement.peel_to(&order, 2);
        let off = |a: &Arrangement| {
            (0..4)
                .filter(|k| a.presence[*k] == Presence::Removed)
                .collect::<Vec<_>>()
        };
        assert_eq!(off(&arrangement), [0, 2]);
        arrangement.presence[1] = Presence::Removed;
        arrangement.peel_to(&order, 1);
        assert_eq!(off(&arrangement), [1, 2]);
        arrangement.peel_to(&order, 99);
        assert_eq!((off(&arrangement).len(), arrangement.peeled), (4, 3));
    }

    #[test]
    fn spreading_keeps_the_outer_outside_and_opens_the_joints() {
        let axis = [
            Vec3::new(0.0, 0.3, 0.0),
            Vec3::ZERO,
            Vec3::new(0.0, -0.25, 0.0),
        ];
        let inner = Vec3::new(0.02, 0.1, 0.0);
        let outer = Vec3::new(0.05, 0.1, 0.0);
        let moved = |p: Vec3| p + spread_offset(&axis, p, 1.0);
        assert!(moved(outer).x > moved(inner).x + (outer.x - inner.x));
        // On the line nothing moves sideways, and the elbow stays put.
        assert_eq!(spread_offset(&axis, Vec3::ZERO, 1.0), Vec3::ZERO);
        let wrist = moved(axis[2]);
        assert!(wrist.y < -0.25 && wrist.x == 0.0);
        assert_eq!(spread_offset(&axis, outer, 0.0), Vec3::ZERO);
    }
}
