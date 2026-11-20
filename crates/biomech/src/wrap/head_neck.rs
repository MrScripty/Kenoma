//! The head of a long bone joined to its neck: a sphere with a narrower
//! cylinder below it, on one axis (shoulder round 6,
//! [`Obstacle::HeadAndNeck`](super::Obstacle::HeadAndNeck)).
//!
//! The surface is the sphere of radius `R` about the centre where the
//! height `h` along the axis (positive towards the neck) is below the
//! crease `h* = √(R² − r²)`, and the cylinder of radius `r ≤ R` beyond it.
//! The two meet in a circle, a concave crease like the waist of the
//! humerus's neck below its head. A taut cord never lies in a concave
//! crease, so the shortest path touches the sphere along a great circle,
//! the cylinder along a helix, or both, with a straight bridge between
//! them. Each candidate is found with the single-surface solutions of
//! [`super`] and kept only if no part of it passes inside the joined
//! surface; the shortest kept candidate is the path. Where one candidate
//! gives way to another the two agree (the arc meets the crease, or a
//! straight piece grazes the other surface), so the length is continuous.
//!
//! The candidates are: over the sphere alone, round the neck alone, and
//! over the sphere (or straight) and then round the neck, either way along
//! the path; the meeting point with the neck is found by Newton's method.
//! A path over the head, round the neck and over the head again (both ends
//! level with the head, the sphere's path under it) is not searched: when
//! no candidate keeps outside, the shortest found is given, the sphere's
//! path among them, so the path is still defined (the limit is tested).

use nalgebra::Vector3;

use super::{around_circle, around_cylinder, samples, Sense, WrapError, Wrapped};

/// Slack allowed when testing whether a path enters the surface (metres):
/// the tangent pieces touch it.
const TOUCH: f64 = 1e-9;

/// The joined surface in the coordinates of the path's points.
#[derive(Clone, Copy, Debug)]
pub(super) struct HeadAndNeck {
    pub center: Vector3<f64>,
    pub axis: Vector3<f64>,
    pub radius: f64,
    pub neck_radius: f64,
}

/// A path over part of the surface, with its length from its first to its
/// second point (both ends' straight pieces excluded).
struct Piece {
    wrapped: Wrapped,
    /// The highest point of a sphere piece's arc along the axis (the
    /// cylinder's pieces are bounded by the crease by construction).
    highest: f64,
}

impl HeadAndNeck {
    fn crease(&self) -> f64 {
        let r = self.neck_radius.min(self.radius);
        (self.radius * self.radius - r * r).max(0.0).sqrt()
    }

    fn neck(&self) -> f64 {
        self.neck_radius.min(self.radius)
    }

    fn height(&self, x: &Vector3<f64>) -> f64 {
        (x - self.center).dot(&self.axis)
    }

    fn flat(&self, x: &Vector3<f64>) -> Vector3<f64> {
        let r = x - self.center;
        r - self.axis * r.dot(&self.axis)
    }

    /// Whether `x` lies inside or on the surface.
    fn holds(&self, x: &Vector3<f64>) -> bool {
        (x - self.center).norm() <= self.radius
            || (self.height(x) >= self.crease() && self.flat(x).norm() <= self.neck())
    }

    /// Whether the straight piece from `u` to `w` keeps outside the
    /// surface, to within [`TOUCH`].
    fn clear(&self, u: &Vector3<f64>, w: &Vector3<f64>) -> bool {
        let d = w - u;
        let length2 = d.norm_squared();
        // The sphere: the closest point of the piece to its centre.
        let t = if length2 > 0.0 {
            ((self.center - u).dot(&d) / length2).clamp(0.0, 1.0)
        } else {
            0.0
        };
        if (u + d * t - self.center).norm() < self.radius - TOUCH {
            return false;
        }
        // The cylinder: the part of the piece beyond the crease.
        let (h0, dh) = (self.height(u), d.dot(&self.axis));
        let crease = self.crease();
        let (mut low, mut high) = (0.0_f64, 1.0_f64);
        if dh.abs() < 1e-15 {
            if h0 < crease {
                return true;
            }
        } else {
            let at = (crease - h0) / dh;
            if dh > 0.0 {
                low = low.max(at);
            } else {
                high = high.min(at);
            }
        }
        if low > high {
            return true;
        }
        let (f0, df) = (self.flat(u), self.flat(w) - self.flat(u));
        let span = df.norm_squared();
        let t = if span > 0.0 {
            (-f0.dot(&df) / span).clamp(low, high)
        } else {
            low
        };
        (f0 + df * t).norm() >= self.neck() - TOUCH
    }

    /// The great-circle path over the whole sphere from `p` to `s`.
    fn over_sphere(&self, p: &Vector3<f64>, s: &Vector3<f64>) -> Result<Option<Piece>, WrapError> {
        let (c, radius) = (self.center, self.radius);
        let (a, b) = (p - c, s - c);
        let (dp, ds) = (a.norm(), b.norm());
        if dp <= radius || ds <= radius {
            return Err(WrapError::PointInside);
        }
        let e1 = a / dp;
        let across = b - e1 * b.dot(&e1);
        if across.norm() <= 1e-12 * ds && b.dot(&e1) > 0.0 {
            return Ok(None);
        }
        let e2 = if across.norm() > 1e-12 * ds {
            across.normalize()
        } else {
            let helper = if e1.x.abs() < 0.9 {
                Vector3::x()
            } else {
                Vector3::y()
            };
            e1.cross(&helper).normalize()
        };
        let phi_s = b.dot(&e2).atan2(b.dot(&e1));
        let Some((_, start, arc)) =
            around_circle(dp, ds, phi_s, radius, (Sense::Positive, 0.0), false)
        else {
            return Ok(None);
        };
        let at = |angle: f64| c + (e1 * angle.cos() + e2 * angle.sin()) * radius;
        // Height along the arc: R (u cos θ + v sin θ), highest where its
        // derivative vanishes inside the arc, or at an end.
        let (u, v) = (e1.dot(&self.axis), e2.dot(&self.axis));
        let mut highest = (u * start.cos() + v * start.sin())
            .max(u * (start + arc).cos() + v * (start + arc).sin());
        let peak = v.atan2(u);
        for turn in [-1.0, 0.0, 1.0, 2.0] {
            let angle = peak + turn * std::f64::consts::TAU;
            if angle > start && angle < start + arc {
                highest = highest.max(u.hypot(v));
            }
        }
        let count = samples(arc);
        Ok(Some(Piece {
            wrapped: Wrapped {
                first: at(start),
                second: at(start + arc),
                arc_length: radius * arc,
                arc: (0..=count)
                    .map(|i| at(start + arc * i as f64 / count as f64))
                    .collect(),
            },
            highest: radius * highest,
        }))
    }

    /// The helical path over the neck's cylinder, from the crease on.
    fn over_neck(&self, p: &Vector3<f64>, s: &Vector3<f64>) -> Result<Option<Piece>, WrapError> {
        Ok(around_cylinder(
            p,
            s,
            &self.center,
            &self.axis,
            self.neck(),
            (Sense::Shortest, 0.0),
            Some((self.crease(), f64::INFINITY)),
            false,
        )?
        .map(|wrapped| Piece {
            wrapped,
            highest: f64::NEG_INFINITY,
        }))
    }

    /// Whether a piece lies on its own part of the surface.
    fn on_its_part(&self, piece: &Piece) -> bool {
        piece.highest <= self.crease() + TOUCH
    }

    /// The point of the neck's surface at height `h` along the axis and
    /// bearing `angle` about it (from the frame of [`Self::frame`]).
    fn on_neck(&self, h: f64, angle: f64) -> Vector3<f64> {
        let (e1, e2) = self.frame();
        self.center + self.axis * h + (e1 * angle.cos() + e2 * angle.sin()) * self.neck()
    }

    /// Two unit vectors across the axis, `(e1, e2, axis)` right-handed.
    fn frame(&self) -> (Vector3<f64>, Vector3<f64>) {
        let helper = if self.axis.x.abs() < 0.9 {
            Vector3::x()
        } else {
            Vector3::y()
        };
        let e1 = (helper - self.axis * self.axis.dot(&helper)).normalize();
        (e1, self.axis.cross(&e1))
    }

    /// The path from the point of the neck's surface at `(h, angle)` round
    /// the neck to `s`, winding the way `direction` (±1) gives about the
    /// axis: its length to `s`, the points of its helix (the first the
    /// starting point, the last where it leaves for `s`) and the helix's
    /// length.
    fn round_neck_from(
        &self,
        h: f64,
        angle: f64,
        s: &Vector3<f64>,
        direction: f64,
    ) -> (f64, Vec<Vector3<f64>>, f64) {
        let (e1, e2) = self.frame();
        let r = self.neck();
        let flat_s = self.flat(s);
        let ds = flat_s.norm();
        let phi_s = flat_s.dot(&e2).atan2(flat_s.dot(&e1));
        let hs = self.height(s);
        let travel = (direction * (phi_s - angle)).rem_euclid(std::f64::consts::TAU);
        let alpha = (r / ds).acos();
        let on = (travel - alpha).max(0.0);
        let flat = if travel >= alpha {
            r * on + (ds * ds - r * r).sqrt()
        } else {
            // Past where the cord would leave: straight from the surface.
            (flat_s - (e1 * angle.cos() + e2 * angle.sin()) * r).norm()
        };
        let count = samples(on);
        let helix = (0..=count)
            .map(|i| {
                let fraction = i as f64 / count as f64;
                let height = h + (hs - h) * (r * on * fraction) / flat.max(f64::MIN_POSITIVE);
                self.on_neck(height, angle + direction * on * fraction)
            })
            .collect();
        let slope = (hs - h) / flat.max(f64::MIN_POSITIVE);
        (flat.hypot(hs - h), helix, r * on * slope.hypot(1.0))
    }

    /// The path from `p` over the sphere (or straight, if the sphere is not
    /// in the way) to the point of the neck at `(h, angle)`, and on round
    /// the neck to `s`, the shorter way round: its length, the sphere's
    /// piece if it touches, and the helix.
    #[allow(clippy::type_complexity)]
    fn via_neck(
        &self,
        p: &Vector3<f64>,
        s: &Vector3<f64>,
        h: f64,
        angle: f64,
    ) -> Option<(f64, Option<Piece>, Vec<Vector3<f64>>, f64)> {
        let x = self.on_neck(h, angle);
        let sphere = self.over_sphere(p, &x).ok()?;
        // Only meeting points the path can reach outside the surface: the
        // sphere's piece above the crease, the bridge clear of the neck.
        let to_neck = match &sphere {
            Some(piece) => {
                if !(self.on_its_part(piece) && self.clear(&piece.wrapped.second, &x)) {
                    return None;
                }
                length(p, &x, &piece.wrapped)
            }
            None => {
                if !self.clear(p, &x) {
                    return None;
                }
                (x - p).norm()
            }
        };
        let (on, helix, helix_length) = [1.0, -1.0]
            .into_iter()
            .map(|direction| self.round_neck_from(h, angle, s, direction))
            .min_by(|a, b| a.0.total_cmp(&b.0))?;
        Some((to_neck + on, sphere, helix, helix_length))
    }

    /// The path from `p` over the sphere (or straight) to the neck and
    /// round it towards `s`, shortest over where it meets the neck: the
    /// meeting point is found by Newton's method on its height and bearing,
    /// from the best of a coarse grid. `None` when no meeting point gives a
    /// path that keeps outside the surface.
    fn approach(&self, p: &Vector3<f64>, s: &Vector3<f64>) -> Option<Approach> {
        let (r, crease) = (self.neck(), self.crease());
        // Heights from just past the crease to level with the lower end.
        let lowest = self.height(p).max(self.height(s)).max(crease + r);
        let f = |u: [f64; 2]| {
            self.via_neck(p, s, u[0].max(crease + 1e-9 * r), u[1])
                .map_or(f64::INFINITY, |found| found.0)
        };
        let mut best = ([crease + 0.01 * r, 0.0], f64::INFINITY);
        for i in 0..=8 {
            let h = crease + 1e-6 * r + (lowest - crease) * f64::from(i) / 8.0;
            for k in 0..32 {
                let angle = std::f64::consts::TAU * f64::from(k) / 32.0;
                let value = f([h, angle]);
                if value < best.1 {
                    best = ([h, angle], value);
                }
            }
        }
        if !best.1.is_finite() {
            return None;
        }
        // Newton's method with central differences, steps scaled so that
        // the bearing counts as an arc of the neck, and a backtracking line
        // search; the height is kept past the crease.
        let (mut u, mut value) = best;
        let scale = [1.0, 1.0 / r];
        let step = 1e-6 * r;
        for _ in 0..60 {
            let at = |du: [f64; 2]| f([u[0] + du[0] * scale[0], u[1] + du[1] * scale[1]]);
            let g = [
                (at([step, 0.0]) - at([-step, 0.0])) / (2.0 * step),
                (at([0.0, step]) - at([0.0, -step])) / (2.0 * step),
            ];
            let hxx = (at([step, 0.0]) - 2.0 * value + at([-step, 0.0])) / (step * step);
            let hyy = (at([0.0, step]) - 2.0 * value + at([0.0, -step])) / (step * step);
            let hxy = (at([step, step]) - at([step, -step]) - at([-step, step])
                + at([-step, -step]))
                / (4.0 * step * step);
            let det = hxx * hyy - hxy * hxy;
            let mut d = if hxx > 0.0 && det > 0.0 {
                [
                    -(hyy * g[0] - hxy * g[1]) / det,
                    -(hxx * g[1] - hxy * g[0]) / det,
                ]
            } else {
                [-g[0] * r, -g[1] * r]
            };
            let mut moved = false;
            for _ in 0..40 {
                let trial = [u[0] + d[0] * scale[0], u[1] + d[1] * scale[1]];
                let trial = [trial[0].max(crease + 1e-9 * r), trial[1]];
                let tried = f(trial);
                if tried < value {
                    let size = (trial[0] - u[0]).abs() + r * (trial[1] - u[1]).abs();
                    (u, value, moved) = (trial, tried, true);
                    if size < 1e-13 {
                        moved = false;
                    }
                    break;
                }
                d = [d[0] * 0.5, d[1] * 0.5];
            }
            if !moved {
                break;
            }
        }
        let (_, sphere, helix, helix_length) =
            self.via_neck(p, s, u[0].max(crease + 1e-9 * r), u[1])?;
        let neck_start = *helix.first()?;
        let leaves = *helix.last()?;
        let on_parts = sphere.as_ref().is_none_or(|piece| self.on_its_part(piece))
            && helix.iter().all(|x| self.height(x) >= crease - TOUCH);
        let reached = match &sphere {
            Some(piece) => {
                self.clear(p, &piece.wrapped.first)
                    && self.clear(&piece.wrapped.second, &neck_start)
            }
            None => self.clear(p, &neck_start),
        };
        (on_parts && reached && self.clear(&leaves, s)).then(|| Approach {
            sphere: sphere.map(|piece| piece.wrapped),
            helix,
            helix_length,
        })
    }
}

/// A path's approach to the neck: over the sphere (if it touches) and
/// round the neck.
struct Approach {
    sphere: Option<Wrapped>,
    /// From where the path meets the neck to where it leaves it.
    helix: Vec<Vector3<f64>>,
    helix_length: f64,
}

impl Approach {
    /// As one surface path: from where it meets the surface to where it
    /// leaves the neck.
    fn into_wrapped(self) -> Option<Wrapped> {
        let neck_start = *self.helix.first()?;
        let leaves = *self.helix.last()?;
        let (first, mut arc, before) = match self.sphere {
            Some(piece) => {
                let bridge = (neck_start - piece.second).norm();
                (piece.first, piece.arc, piece.arc_length + bridge)
            }
            None => (neck_start, Vec::new(), 0.0),
        };
        arc.extend(self.helix);
        Some(Wrapped {
            first,
            second: leaves,
            arc_length: before + self.helix_length,
            arc,
        })
    }
}

fn length(p: &Vector3<f64>, s: &Vector3<f64>, wrapped: &Wrapped) -> f64 {
    (wrapped.first - p).norm() + wrapped.arc_length + (s - wrapped.second).norm()
}

fn reversed(wrapped: Wrapped) -> Wrapped {
    let mut arc = wrapped.arc;
    arc.reverse();
    Wrapped {
        first: wrapped.second,
        second: wrapped.first,
        arc_length: wrapped.arc_length,
        arc,
    }
}

/// The path from `p` to `s` over the joined surface (see the module).
pub(super) fn around_head_and_neck(
    p: &Vector3<f64>,
    s: &Vector3<f64>,
    surface: &HeadAndNeck,
) -> Result<Option<Wrapped>, WrapError> {
    if surface.holds(p) || surface.holds(s) {
        return Err(WrapError::PointInside);
    }
    if surface.clear(p, s) {
        return Ok(None);
    }
    // Every candidate, with whether it keeps outside the surface.
    let mut candidates: Vec<(Wrapped, bool)> = Vec::new();
    for sphere in [true, false] {
        let found = if sphere {
            surface.over_sphere(p, s)
        } else {
            surface.over_neck(p, s)
        };
        if let Ok(Some(piece)) = found {
            let kept = surface.on_its_part(&piece)
                && surface.clear(p, &piece.wrapped.first)
                && surface.clear(&piece.wrapped.second, s);
            candidates.push((piece.wrapped, kept));
        }
    }
    // A path over one part alone that keeps outside the joined surface is
    // the shortest: the surface holds each part, so every path that keeps
    // outside it keeps outside that part, and is no shorter.
    if candidates.iter().any(|(_, kept)| *kept) {
        return Ok(candidates
            .into_iter()
            .filter(|(_, kept)| *kept)
            .min_by(|a, b| length(p, s, &a.0).total_cmp(&length(p, s, &b.0)))
            .map(|(wrapped, _)| wrapped));
    }
    // Over the head (or straight) and then round the neck, either way along
    // the path.
    if let Some(found) = surface.approach(p, s).and_then(Approach::into_wrapped) {
        candidates.push((found, true));
    }
    if let Some(found) = surface.approach(s, p).and_then(Approach::into_wrapped) {
        candidates.push((reversed(found), true));
    }
    // The shortest candidate that keeps outside; if none does (a pose the
    // surface was not built for), the shortest found, so that the path is
    // still defined.
    let shortest = |kept_only: bool| {
        candidates
            .iter()
            .filter(|(_, kept)| *kept || !kept_only)
            .min_by(|a, b| length(p, s, &a.0).total_cmp(&length(p, s, &b.0)))
            .map(|(wrapped, _)| wrapped.clone())
    };
    match shortest(true).or_else(|| shortest(false)) {
        Some(found) => Ok(Some(found)),
        None => Err(WrapError::NotSettled { obstacles: 2 }),
    }
}

#[cfg(test)]
mod tests {
    use super::super::{wrap, wrap_sequence, Obstacle};
    use super::*;

    const R: f64 = 0.021;
    const NECK: f64 = 0.013;
    /// The deepest a chord of the drawn arc (0.15 rad a step) cuts in.
    const SAG: f64 = 6e-5;

    fn head() -> Obstacle {
        Obstacle::HeadAndNeck {
            center: Vector3::new(0.001, -0.002, 0.003),
            axis: Vector3::new(0.1, -1.0, 0.05).normalize(),
            radius: R,
            neck_radius: NECK,
        }
    }

    fn surface() -> HeadAndNeck {
        let Obstacle::HeadAndNeck {
            center,
            axis,
            radius,
            neck_radius,
        } = head()
        else {
            unreachable!()
        };
        HeadAndNeck {
            center,
            axis,
            radius,
            neck_radius,
        }
    }

    fn total(p: &Vector3<f64>, s: &Vector3<f64>, obstacle: &Obstacle) -> f64 {
        match wrap(p, s, obstacle) {
            Ok(Some(w)) => length(p, s, &w),
            Ok(None) => (p - s).norm(),
            Err(error) => panic!("{error}"),
        }
    }

    /// A point at height `h` below the centre (along the axis), `out` from
    /// the axis, at bearing `angle` about it.
    fn at(h: f64, out: f64, angle: f64) -> Vector3<f64> {
        let found = surface();
        let a = found.axis;
        let e1 = (Vector3::x() - a * a.x).normalize();
        let e2 = a.cross(&e1);
        found.center + a * h + (e1 * angle.cos() + e2 * angle.sin()) * out
    }

    /// How far the drawn path goes inside the surface (as a negative
    /// number), its straight pieces sampled. The drawn arc's chords cut
    /// into the surface by up to R (1 − cos 0.075), 59 µm, so that is the
    /// tolerance ([`SAG`]).
    fn outside(p: &Vector3<f64>, s: &Vector3<f64>) -> f64 {
        let found = surface();
        let mut polyline = vec![*p];
        if let Ok(Some(w)) = wrap(p, s, &head()) {
            polyline.extend(w.arc);
        }
        polyline.push(*s);
        // The deepest any point goes in, as a negative number (0 if none).
        let mut deepest: f64 = 0.0;
        for pair in polyline.windows(2) {
            for k in 0..=50 {
                let x = pair[0] + (pair[1] - pair[0]) * (f64::from(k) / 50.0);
                let into_sphere = R - (x - found.center).norm();
                let into_neck = if found.height(&x) >= found.crease() {
                    NECK - found.flat(&x).norm()
                } else {
                    f64::NEG_INFINITY
                };
                deepest = deepest.max(into_sphere).max(into_neck);
            }
        }
        -deepest
    }

    #[test]
    fn a_path_over_the_top_of_the_head_is_the_spheres() {
        // Both points above the head: the neck plays no part.
        let sphere = Obstacle::Sphere {
            center: surface().center,
            radius: R,
        };
        let (p, s) = (at(-0.015, 0.03, 0.3), at(-0.012, 0.035, 2.9));
        assert_eq!(wrap(&p, &s, &head()), wrap(&p, &s, &sphere));
        assert!(total(&p, &s, &head()) > (p - s).norm() + 1e-4);
    }

    #[test]
    fn a_path_down_the_neck_is_the_cylinders() {
        // Both points level with the neck, well below the crease.
        let found = surface();
        let cylinder = Obstacle::Cylinder {
            point: found.center,
            axis: found.axis,
            radius: NECK,
            sense: Sense::Shortest,
        };
        let (p, s) = (at(0.04, 0.03, 0.2), at(0.05, 0.025, 2.8));
        let (a, b) = (total(&p, &s, &head()), total(&p, &s, &cylinder));
        assert!((a - b).abs() < 1e-12, "{a} {b}");
    }

    #[test]
    fn a_path_under_the_head_goes_round_the_neck_not_through_it() {
        // The motivating case: from above the head on one side to the neck
        // on the other. The sphere alone takes the path under the head,
        // through where the neck is; the joined surface keeps it outside.
        let sphere = Obstacle::Sphere {
            center: surface().center,
            radius: R,
        };
        let (p, s) = (at(-0.005, 0.045, 0.0), at(0.03, 0.02, 2.6));
        let Ok(Some(over_sphere)) = wrap(&p, &s, &sphere) else {
            panic!("the sphere is in the way");
        };
        let found = surface();
        assert!(
            over_sphere
                .arc
                .iter()
                .any(|x| found.height(x) > found.crease() && found.flat(x).norm() < NECK - 1e-4),
            "the sphere's path should pass through the neck"
        );
        assert!(outside(&p, &s) > -SAG, "{}", outside(&p, &s));
        assert!(total(&p, &s, &head()) > total(&p, &s, &sphere));
    }

    #[test]
    fn the_path_is_taut_and_outside_over_a_sweep() {
        // Moving the second point round the neck from in front of the head
        // to behind it: the path stays outside the surface, and its length
        // changes smoothly, with a rate equal to the pull of the cord along
        // its last straight piece (the taut string's property).
        let p = at(-0.01, 0.05, 0.1);
        let mut previous: Option<f64> = None;
        for k in 0..=120 {
            let angle = 0.5 + 2.5 * f64::from(k) / 120.0;
            for h in [0.0, 0.012, 0.02, 0.03] {
                let s = at(h, 0.03, angle);
                assert!(
                    outside(&p, &s) > -SAG,
                    "at {angle} rad, {h} m: {}",
                    outside(&p, &s)
                );
                let step = 1e-7;
                let dir = (at(h, 0.03, angle + 1e-3) - s).normalize();
                let rate = (total(&p, &(s + dir * step), &head())
                    - total(&p, &(s - dir * step), &head()))
                    / (2.0 * step);
                let leaves = match wrap(&p, &s, &head()) {
                    Ok(Some(w)) => w.second,
                    _ => p,
                };
                let pull = (s - leaves).normalize();
                assert!(
                    (rate - pull.dot(&dir)).abs() < 1e-5,
                    "at {angle} rad, {h} m: rate {rate} against {}",
                    pull.dot(&dir)
                );
            }
            let length = total(&p, &at(0.012, 0.03, angle), &head());
            if let Some(before) = previous {
                // 2.5 rad in 120 steps at 30 mm from the axis moves the
                // point 0.6 mm a step; the length cannot change by more.
                assert!((length - before).abs() < 7e-4, "jump at {angle}");
            }
            previous = Some(length);
        }
    }

    #[test]
    fn no_path_is_shorter_through_a_nearby_point() {
        // Forced through points near the bridge between the head and the
        // neck, the path is no shorter: it is the taut path.
        let (p, s) = (at(-0.005, 0.045, 0.0), at(0.03, 0.02, 2.6));
        let taut = total(&p, &s, &head());
        let Ok(Some(found)) = wrap(&p, &s, &head()) else {
            panic!("the path should touch the surface");
        };
        let middle = found.arc[found.arc.len() / 2];
        let out = (middle - surface().center).normalize();
        for offset in [Vector3::x(), Vector3::y(), Vector3::z()] {
            for sign in [-1.0, 1.0] {
                let q = middle + out * 2e-3 + offset * (sign * 1e-3);
                let through = total(&p, &q, &head()) + total(&q, &s, &head());
                assert!(through >= taut - 1e-12, "{through} < {taut}");
            }
        }
    }

    #[test]
    fn a_neck_as_wide_as_the_head_makes_a_capsule() {
        // With the neck's radius the head's, the crease is at the centre
        // and the surface is smooth: a path from the cylinder's side to the
        // sphere's top is continuous with the sphere's path above.
        let capsule = Obstacle::HeadAndNeck {
            center: Vector3::zeros(),
            axis: -Vector3::y(),
            radius: R,
            neck_radius: R,
        };
        let p = Vector3::new(0.05, 0.03, 0.0);
        let s = Vector3::new(-0.04, -0.03, 0.01);
        let Ok(Some(found)) = wrap(&p, &s, &capsule) else {
            panic!("the capsule is in the way");
        };
        assert!(found.arc_length > 0.0);
        let Ok(sequence) = wrap_sequence(&p, &s, &[capsule]) else {
            panic!("the path should settle");
        };
        assert_eq!(sequence[0].as_ref(), Some(&found));
    }

    #[test]
    fn a_path_the_surface_cannot_place_keeps_the_heads_path() {
        // The limit of the surface (shoulder round 6). The middle part of
        // subscapularis in the atlas arm, the arm turned 90 degrees outward
        // and abducted 30: both ends lie level with the head, and the head's
        // sphere alone takes the path under the head through the neck. No
        // path over one part, or over the head and then round the neck,
        // keeps outside; a path over the head, round the neck and over the
        // head again is not searched. The surface then gives the sphere's
        // path, as before it existed, so that the path is still defined.
        let c = Vector3::new(0.0755013737, 1.3147194006, 0.164417474);
        let (radius, neck_radius) = (0.01996787, 0.014700341);
        let obstacle = Obstacle::HeadAndNeck {
            center: c,
            axis: Vector3::new(0.0, -0.8660254037572944, 0.5000000000470151).normalize(),
            radius,
            neck_radius,
        };
        let p = Vector3::new(0.0278392433, 1.290098888, 0.0829548216);
        let s = Vector3::new(0.08459733839792086, 1.3177534060788492, 0.18239563425115288);
        let sphere = Obstacle::Sphere { center: c, radius };
        assert_eq!(wrap(&p, &s, &obstacle), wrap(&p, &s, &sphere));
    }

    #[test]
    fn a_point_inside_the_head_or_the_neck_is_an_error() {
        let outside_point = at(-0.04, 0.0, 0.0);
        assert_eq!(
            wrap(&at(0.0, 0.01, 0.0), &outside_point, &head()),
            Err(WrapError::PointInside)
        );
        assert_eq!(
            wrap(&at(0.05, 0.01, 1.0), &outside_point, &head()),
            Err(WrapError::PointInside)
        );
        // Level with the neck but outside it is not inside.
        assert!(wrap(&at(0.05, NECK + 0.002, 1.0), &outside_point, &head()).is_ok());
    }
}
