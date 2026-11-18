//! The posterior bundle's sub-bands wrapped over the humerus (group
//! `pb_wrap`, issue I18; R14l section 2.3 step 3).
//!
//! The fan's straight sub-bands run through the humerus near their origin
//! once the elbow is flexed past about 70°. Here each sub-band passes round
//! a sphere fixed to the humerus, fitted to the bone surface those straight
//! lines cut, so that it lies on the bone. The sub-bands keep the fan's
//! apex, base, stiffness and taut-angle rule; only their paths, and so their
//! zero-load lengths, change.

use biomech::geometry::winding::WindingTree;

use super::*;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct PbWrapSpec {
    pub(super) group: String,
    /// The sensitivity variant, zero-load lengths set by the end of the range.
    pub(super) late_group: String,
    /// The bone cut by the straight sub-bands is sampled from this flexion
    /// angle to the end of the range.
    probe_from_deg: f64,
    /// Mesh vertices within this distance of a cut point are fitted.
    patch_mm: f64,
    /// The origin and every insertion position stay this far outside.
    margin_mm: f64,
    /// The late variant's unloaded strain at the sub-band's longest.
    late_strain: f64,
    note: String,
    late_note: String,
}

/// Samples along each straight line, for finding where it is in the bone.
const SAMPLES: usize = 40;
/// Flexion step of the bone probe and the clearance check, in degrees.
const STEP_DEG: f64 = 2.5;

/// Length of the path from `origin` to `end` round the sphere (`centre`,
/// `radius`), straight where the line is clear of it.
pub(super) fn round_humeral_ball(
    origin: &Vector3<f64>,
    end: &Vector3<f64>,
    centre: &Vector3<f64>,
    radius: f64,
) -> Result<f64, BuildError> {
    let obstacle = Obstacle::Sphere {
        center: *centre,
        radius,
    };
    match wrap(origin, end, &obstacle) {
        Ok(Some(found)) => {
            Ok((found.first - origin).norm() + found.arc_length + (end - found.second).norm())
        }
        Ok(None) => Ok((end - origin).norm()),
        Err(error) => Err(BuildError::Atlas(format!(
            "a posterior-bundle sub-band cannot pass round the humeral sphere: {error}"
        ))),
    }
}

/// Points of the path from `origin` to `end` round the sphere, for checking
/// how much of it is still in the bone.
fn path_points(
    origin: &Vector3<f64>,
    end: &Vector3<f64>,
    centre: &Vector3<f64>,
    radius: f64,
) -> Vec<Vector3<f64>> {
    let segment = |a: &Vector3<f64>, b: &Vector3<f64>| -> Vec<Vector3<f64>> {
        (1..SAMPLES)
            .map(|k| a + (b - a) * (k as f64 / SAMPLES as f64))
            .collect()
    };
    let obstacle = Obstacle::Sphere {
        center: *centre,
        radius,
    };
    match wrap(origin, end, &obstacle) {
        Ok(Some(found)) => {
            let mut points = segment(origin, &found.first);
            points.extend(found.arc.iter().copied());
            points.extend(segment(&found.second, end));
            points
        }
        _ => segment(origin, end),
    }
}

impl Groups<'_> {
    /// The flexion angles of the checks, in radians: from `from_deg` to the
    /// end of the hinge's range.
    fn angles(&self, from_deg: f64) -> Vec<f64> {
        let end = self.hinge.range[1];
        let mut angles = Vec::new();
        let mut degrees = from_deg;
        while degrees.to_radians() < end {
            angles.push(degrees.to_radians());
            degrees += STEP_DEG;
        }
        angles.push(end);
        angles
    }

    /// The line's longest length over the flexion range.
    pub(super) fn longest(&self, line: &Line) -> Result<f64, BuildError> {
        let mut longest: f64 = 0.0;
        for angle in self.angles(0.0) {
            longest = longest.max(self.length(line, angle)?);
        }
        Ok(longest)
    }

    /// The wrapped sub-bands of both groups, and the report's lines.
    pub(super) fn wrapped_fan(&self) -> Result<(Vec<Line>, Vec<String>), BuildError> {
        let spec = &self.spec.seated.pb_wrap;
        let (origin, base) = self.fan_attachments()?;
        let tree = WindingTree::new(self.humerus)
            .map_err(|error| BuildError::Atlas(format!("humerus: {error}")))?;
        let on_humerus = tree.bvh();

        // 1. Where the straight sub-bands are in the bone.
        let mut cut = Vec::new();
        let mut deepest: f64 = 0.0;
        // Per sub-band, the first sampled angle (degrees) at which it cuts.
        let mut first_cut: Vec<Option<f64>> = vec![None; base.len()];
        for angle in self.angles(spec.probe_from_deg) {
            for (band, at) in base.iter().enumerate() {
                let end = self.flexing.at(angle, at);
                for k in 1..SAMPLES {
                    let p = origin + (end - origin) * (k as f64 / SAMPLES as f64);
                    if !tree.inside(&p) {
                        continue;
                    }
                    let surface = on_humerus.closest_point(&p);
                    deepest = deepest.max(surface.distance);
                    first_cut[band].get_or_insert(angle.to_degrees());
                    cut.push(surface.point);
                }
            }
        }
        if cut.is_empty() {
            return Err(BuildError::Atlas(
                "the straight posterior-bundle sub-bands do not cut the humerus: nothing to wrap"
                    .into(),
            ));
        }

        // 2. The sphere through the bone surface they cut.
        let reach = spec.patch_mm * MM;
        let patch: Vec<Vector3<f64>> = self
            .humerus
            .vertices()
            .iter()
            .filter(|v| cut.iter().any(|c| (*v - c).norm() <= reach))
            .copied()
            .collect();
        let (centre, fitted, misfit) = sphere(&patch).ok_or_else(|| {
            BuildError::Atlas("no sphere fits the humerus under the posterior bundle".into())
        })?;
        let mut nearest = (origin - centre).norm();
        for angle in self.angles(0.0) {
            for at in &base {
                nearest = nearest.min((self.flexing.at(angle, at) - centre).norm());
            }
        }
        let radius = fitted.min(nearest - spec.margin_mm * MM);
        if radius <= 0.0 {
            return Err(BuildError::Atlas(
                "the humeral sphere would have to vanish to clear the posterior bundle's ends"
                    .into(),
            ));
        }

        // 3. How much of the wrapped paths is still in the bone.
        let mut left: f64 = 0.0;
        for angle in self.angles(0.0) {
            for at in &base {
                let end = self.flexing.at(angle, at);
                for p in path_points(&origin, &end, &centre, radius) {
                    if tree.inside(&p) {
                        left = left.max(on_humerus.closest_point(&p).distance);
                    }
                }
            }
        }

        let fan = &self.spec.seated.fan;
        let ball = Some((centre, radius));
        let mut lines = self.ranked_fan(
            origin,
            &base,
            ball,
            &spec.group,
            "mcl_posterior_bundle_wrap",
            vec![
                super::super::provenance("fan", "constructed", "", &fan.note),
                super::super::provenance("wrap", "constructed", "acosta2019", &spec.note),
            ],
        )?;
        for line in self.ranked_fan(
            origin,
            &base,
            ball,
            &spec.late_group,
            "mcl_posterior_bundle_wrap_late",
            vec![super::super::provenance(
                "wrap",
                "constructed",
                "",
                &format!("{} {}", spec.note, spec.late_note),
            )],
        )? {
            lines.push(Line {
                taut_at: None,
                slack_to: None,
                strained_at_longest: Some(spec.late_strain),
                ..line
            });
        }

        // The report: the obstacle, and each sub-band's wrapped length
        // against its straight one.
        let axis = &self.flexing.axis;
        let (along, from_axis) = axis.along_and_radius(&centre);
        let mut notes = vec![format!(
            "**Humeral sphere for `{}` / `{}`**: sampled every {STEP_DEG}° from {:.0}° to the end of the range, the straight sub-bands (in base order) first run through the humerus at {}, up to {:.2} mm deep; sphere fitted to {} humerus vertices within {:.1} mm of the {} cut points: radius {:.2} mm (fitted {:.2} mm, misfit {:.2} mm), centre {:.1} mm along the flexion axis from its point and {:.1} mm off it. Wrapped paths still in the bone over the whole range: up to {:.2} mm.",
            spec.group,
            spec.late_group,
            spec.probe_from_deg,
            first_cut
                .iter()
                .map(|a| a.map_or("never".into(), |a| format!("{a:.1}°")))
                .collect::<Vec<String>>()
                .join(", "),
            mm(deepest),
            patch.len(),
            spec.patch_mm,
            cut.len(),
            mm(radius),
            mm(fitted),
            mm(misfit),
            mm(along),
            mm(from_axis),
            mm(left),
        )];
        let end = self.hinge.range[1];
        for line in lines.iter().filter(|line| line.group == spec.group) {
            let straight = Line {
                name: String::new(),
                group: String::new(),
                humeral_ball: None,
                taut_at: None,
                slack_to: None,
                strained_at_longest: None,
                stiffness: Stiffness::Spring(0.0),
                failure_strain: None,
                provenance: Vec::new(),
                ..*line
            };
            let mut table = String::new();
            for degrees in [0.0, 30.0, 60.0, 90.0, 120.0, end.to_degrees()] {
                let angle = f64::to_radians(degrees);
                table.push_str(&format!(
                    " {degrees:.0}° {:.2}/{:.2};",
                    mm(self.length(line, angle)?),
                    mm(self.length(&straight, angle)?)
                ));
            }
            notes.push(format!(
                "{}: wrapped/straight length (mm):{} lengthening 60°→120° {:.2} mm wrapped, {:.2} mm straight",
                line.name,
                table.trim_end_matches(';'),
                mm(self.length(line, 120f64.to_radians())? - self.length(line, 60f64.to_radians())?),
                mm(self.length(&straight, 120f64.to_radians())?
                    - self.length(&straight, 60f64.to_radians())?),
            ));
        }
        Ok((lines, notes))
    }
}
