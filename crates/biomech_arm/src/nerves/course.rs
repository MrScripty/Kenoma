//! Each nerve line's course in the reference pose as a polyline (nerves
//! round 3): the path the line takes through its stations and round its
//! held cylinders, for the labelled volume's filler minimum round the
//! neurovascular bundles (`crates/arm_volume`, `bundles.rs`), which used
//! R18a's coarse annotated trunks before.

use nalgebra::Vector3;

use super::{NerveError, NerveSet};
use crate::{Arm, ArmError};

impl NerveSet {
    /// The course of line `name` in the arm's reference pose, world frame
    /// (metres): its stations with the arcs it lays on its held cylinders.
    /// `None` for a line the set does not have.
    pub fn reference_course(
        &self,
        arm: &Arm,
        name: &str,
    ) -> Option<Result<Vec<Vector3<f64>>, NerveError>> {
        let line = self.lines.iter().find(|l| l.file.name == name)?;
        let whole = line.prefixes.last().and_then(Option::as_ref)?;
        Some(
            whole
                .state(arm.model.skeleton(), &self.reference)
                .map(|state| state.points)
                .map_err(|source| NerveError::Path {
                    line: name.into(),
                    source: ArmError::Path {
                        muscle: name.into(),
                        source,
                    },
                }),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use biomech::model::Tendon;

    /// The course passes through every station of the line and is no
    /// shorter than the straight chords between them; the ulnar nerve's
    /// course behind the elbow bows round its held cylinder.
    #[test]
    fn a_course_runs_through_its_stations_and_round_its_cylinders(
    ) -> Result<(), Box<dyn std::error::Error>> {
        let arm = Arm::atlas(Tendon::Rigid)?;
        let set = NerveSet::atlas(&arm)?;
        for name in ["median", "ulnar", "radial", "musculocutaneous"] {
            let course = set.reference_course(&arm, name).ok_or("no line")??;
            let line = set
                .lines
                .iter()
                .find(|l| l.file.name == name)
                .ok_or("no line")?;
            for station in &line.file.stations {
                let at = Vector3::from(station.at);
                let nearest = course
                    .iter()
                    .map(|p| (p - at).norm())
                    .fold(f64::INFINITY, f64::min);
                assert!(nearest < 1e-6, "{name} {}: {nearest}", station.name);
            }
            // no shorter than the chords between the stations, and within
            // 1 % of the line's length in the reference pose (the course
            // draws a held arc by its points)
            let length: f64 = course.windows(2).map(|w| (w[1] - w[0]).norm()).sum();
            let chords: f64 = line
                .file
                .stations
                .windows(2)
                .map(|w| (Vector3::from(w[1].at) - Vector3::from(w[0].at)).norm())
                .sum();
            assert!(length >= chords - 1e-9, "{name}: {length} < {chords}");
            assert!(
                (length / line.reference_length - 1.0).abs() < 0.01,
                "{name}: course {length}, line {}",
                line.reference_length
            );
        }
        let ulnar = set.reference_course(&arm, "ulnar").ok_or("no ulnar")??;
        let stations: usize = set
            .lines
            .iter()
            .find(|l| l.file.name == "ulnar")
            .map_or(0, |l| l.file.stations.len());
        assert!(ulnar.len() > stations, "the cylinder adds points");
        assert!(set.reference_course(&arm, "no such nerve").is_none());
        Ok(())
    }
}
