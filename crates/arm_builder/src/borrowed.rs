//! Muscle paths taken from another model for a muscle the atlas does not
//! draw, laid on the atlas skeleton by bony landmarks.
//!
//! The other model gives each path point in the frame of one of its bodies.
//! For the thorax and for the humerus the same bony landmarks are found on
//! the other model (it carries them as markers) and on the atlas, and the
//! frame recommended by the International Society of Biomechanics is built
//! on them in both (Wu et al. 2005, registry id `wu-isb-upper-limb-2005`):
//!
//! - **Thorax**: origin at the jugular notch (IJ); up, from the midpoint of
//!   the xiphoid process (PX) and the spine of the eighth thoracic vertebra
//!   (T8) to the midpoint of IJ and the spine of the seventh cervical
//!   vertebra (C7); right, perpendicular to the plane of IJ, C7 and the
//!   lower midpoint; forward, perpendicular to both.
//! - **Humerus**: origin at the centre of the head; up, from the midpoint
//!   of the two epicondyles to the centre of the head; forward,
//!   perpendicular to the plane of the head centre and the epicondyles;
//!   right, perpendicular to both.
//!
//! A point keeps its coordinates in the landmark frame, multiplied by one
//! scale per body: the ratio, atlas over model, of the length of the
//! frame's "up" segment. Nothing else is fitted.
//!
//! On the atlas the thorax landmarks are found by rule: IJ is the highest
//! point of the manubrium within 3 mm of the midline, PX the lowest point
//! of the xiphoid process, C7 and T8 the rearmost points of those vertebrae.

use nalgebra::{Matrix3, Vector3};

use crate::atlas::Atlas;
use crate::skeleton::Frames;
use crate::spec::{BorrowedModel, FrameName};
use crate::BuildError;

/// Atlas files the thorax landmarks are found on.
pub(crate) const MANUBRIUM: &str = "FJ3290";
pub(crate) const XIPHOID: &str = "FJ3153";
pub(crate) const SEVENTH_CERVICAL: &str = "FJ3172";
pub(crate) const EIGHTH_THORACIC: &str = "FJ3174";
/// How close to the midline a point of the manubrium must be to count as
/// lying in the jugular notch.
pub(crate) const MIDLINE: f64 = 0.003;

/// A landmark frame: its origin, its axes (forward, up, right) as columns,
/// and the length of its "up" segment.
pub(crate) struct LandmarkFrame {
    pub(crate) origin: Vector3<f64>,
    pub(crate) axes: Matrix3<f64>,
    length: f64,
}

pub(crate) fn thorax_frame(
    ij: &Vector3<f64>,
    c7: &Vector3<f64>,
    t8: &Vector3<f64>,
    px: &Vector3<f64>,
) -> LandmarkFrame {
    let lower = (px + t8) / 2.0;
    let up = (ij + c7) / 2.0 - lower;
    let right = (c7 - ij).cross(&(lower - ij)).normalize();
    let up_unit = up.normalize();
    LandmarkFrame {
        origin: *ij,
        axes: Matrix3::from_columns(&[up_unit.cross(&right), up_unit, right]),
        length: up.norm(),
    }
}

fn humerus_frame(
    head: &Vector3<f64>,
    lateral: &Vector3<f64>,
    medial: &Vector3<f64>,
) -> LandmarkFrame {
    let up = head - (lateral + medial) / 2.0;
    let forward = (lateral - head).cross(&(medial - head)).normalize();
    let up_unit = up.normalize();
    LandmarkFrame {
        origin: *head,
        axes: Matrix3::from_columns(&[forward, up_unit, forward.cross(&up_unit)]),
        length: up.norm(),
    }
}

/// The map from one of the other model's body frames onto the atlas.
struct Laid {
    model: LandmarkFrame,
    atlas: LandmarkFrame,
}

impl Laid {
    fn scale(&self) -> f64 {
        self.atlas.length / self.model.length
    }

    fn place(&self, point: &Vector3<f64>) -> Vector3<f64> {
        let local = self.model.axes.transpose() * (point - self.model.origin);
        self.atlas.origin + self.atlas.axes * local * self.scale()
    }
}

/// The other model's thorax and humerus laid on the atlas.
pub struct Mapping {
    thorax: Laid,
    humerus: Laid,
    /// Lines for the build report.
    pub notes: Vec<String>,
}

impl Mapping {
    pub fn new(atlas: &Atlas, frames: &Frames, model: &BorrowedModel) -> Result<Self, BuildError> {
        let extreme = |file: &str, score: &dyn Fn(&Vector3<f64>) -> f64| {
            atlas.mesh(file).and_then(|mesh| {
                mesh.vertices()
                    .iter()
                    .copied()
                    .max_by(|a, b| score(a).total_cmp(&score(b)))
                    .ok_or_else(|| BuildError::Atlas(format!("{file} has no vertices")))
            })
        };
        // World axes: x forward, y up, z to the subject's right; the
        // midline is z = 0.
        let ij = extreme(MANUBRIUM, &|v| {
            if v.z.abs() <= MIDLINE {
                v.y
            } else {
                f64::NEG_INFINITY
            }
        })?;
        let px = extreme(XIPHOID, &|v| -v.y)?;
        let c7 = extreme(SEVENTH_CERVICAL, &|v| -v.x)?;
        let t8 = extreme(EIGHTH_THORACIC, &|v| -v.x)?;
        let vector = |v: &[f64; 3]| Vector3::new(v[0], v[1], v[2]);
        let thorax = Laid {
            model: thorax_frame(
                &vector(&model.thorax.ij),
                &vector(&model.thorax.c7),
                &vector(&model.thorax.t8),
                &vector(&model.thorax.px),
            ),
            atlas: thorax_frame(&ij, &c7, &t8, &px),
        };
        let humerus = Laid {
            model: humerus_frame(
                &vector(&model.humerus.head_centre),
                &vector(&model.humerus.lateral_epicondyle),
                &vector(&model.humerus.medial_epicondyle),
            ),
            atlas: humerus_frame(
                &frames.shoulder,
                &atlas.landmark("lateral_epicondyle")?,
                &atlas.landmark("medial_epicondyle")?,
            ),
        };
        let millimetres =
            |v: &Vector3<f64>| format!("({:.1}, {:.1}, {:.1}) mm", 1e3 * v.x, 1e3 * v.y, 1e3 * v.z);
        // How far the model's other landmarks land from the atlas's.
        let miss = |name: &str, model_point: &[f64; 3], atlas_point: &Vector3<f64>| {
            format!(
                "{name} {:.1} mm",
                1e3 * (thorax.place(&vector(model_point)) - atlas_point).norm()
            )
        };
        let notes = vec![
            format!("Borrowed from `{}`: {}", model.source, model.note),
            format!(
                "Thorax landmarks on the atlas: jugular notch {}, xiphoid process {}, spine of \
                 the seventh cervical vertebra {}, spine of the eighth thoracic vertebra {}.",
                millimetres(&ij),
                millimetres(&px),
                millimetres(&c7),
                millimetres(&t8)
            ),
            format!(
                "The model of `{}` laid on the atlas: thorax scaled by {:.3} (the atlas's \
                 segment from the midpoint of PX and T8 to the midpoint of IJ and C7 is {:.1} \
                 mm long, the model's {:.1} mm), humerus by {:.3} (head centre to the midpoint \
                 of the epicondyles {:.1} mm against {:.1} mm). With the jugular notches \
                 together, the model's other thorax landmarks land this far from the atlas's: \
                 {}, {}, {}. The atlas chest is deeper from front to back than the model's, so \
                 points the model puts on the spine land in front of the atlas's.",
                model.source,
                thorax.scale(),
                thorax.atlas.length * 1e3,
                thorax.model.length * 1e3,
                humerus.scale(),
                humerus.atlas.length * 1e3,
                humerus.model.length * 1e3,
                miss("C7", &model.thorax.c7, &c7),
                miss("T8", &model.thorax.t8, &t8),
                miss("PX", &model.thorax.px, &px),
            ),
        ];
        Ok(Self {
            thorax,
            humerus,
            notes,
        })
    }

    /// Where a point given in one of the other model's body frames lies on
    /// the atlas.
    pub fn place(&self, frame: FrameName, point: &[f64; 3]) -> Vector3<f64> {
        let point = Vector3::new(point[0], point[1], point[2]);
        match frame {
            FrameName::Thorax => self.thorax.place(&point),
            FrameName::Humerus => self.humerus.place(&point),
        }
    }
}
