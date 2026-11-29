//! A ball pressed onto a flat layer of cartilage: the model shared by the
//! contact lab and the lab on Newton's method.
//!
//! The ball slides straight down onto the layer. The layer is the
//! simulator's elastic foundation ([`biomech::joint::contact`]): the lab
//! places the ball and reads the force, the area in contact and the energy
//! stored.

use std::f64::consts::PI;
use std::sync::Arc;

use biomech::joint::contact::{
    sphere_cap_patch, ArticularSurface, ContactPair, ContactState, Foundation, FoundationLaw,
};
use biomech::joint::statics::{StaticProblem, StaticSettings, StaticsError};
use biomech::joint::{ForceElement, SkeletonState};
use biomech::multibody::{Joint, LinkSpec, Multibody};
use nalgebra::{DVector, Matrix3, Vector3};

use super::kit::{arrow, label, line, model_error, panel, sphere, trimmed, Upright};
use crate::view::{Item, Role};
use crate::LabError;

/// Half the width of the block of bone and cartilage drawn, in metres.
const HALF_WIDTH: f64 = 0.013;
/// Thickness of the bone drawn under the layer, in metres.
const BONE: f64 = 0.003;
/// Points on each ring of the patch on the ball. The overlap is the same all
/// the way round a ring, so a few points per ring are enough; the number of
/// rings is what resolves the edge of the contact.
const PER_RING: usize = 8;

pub(super) struct BallOnLayer {
    skeleton: Multibody,
    pair: Arc<ContactPair>,
    /// Metres.
    pub(super) radius: f64,
    pub(super) foundation: Foundation,
}

impl BallOnLayer {
    /// A ball of `radius` over a layer `thickness` thick (metres) of
    /// Young's modulus `modulus` (pascals) and Poisson's ratio `poisson`.
    /// The patch of points on the ball covers every overlap up to `deepest`
    /// with `rings` rings.
    pub(super) fn new(
        radius: f64,
        thickness: f64,
        modulus: f64,
        poisson: f64,
        deepest: f64,
        rings: usize,
    ) -> Result<Self, LabError> {
        let link = |name: &str, parent, joint| LinkSpec {
            name: name.into(),
            parent,
            joint,
            rotation_in_parent: Matrix3::identity(),
            origin_in_parent: Vector3::zeros(),
            mass: 1.0,
            com: Vector3::zeros(),
            inertia_about_com: Matrix3::identity() * 1e-4,
        };
        let skeleton = Multibody::new(
            &[
                link("bone under the layer", None, Joint::Fixed),
                link("ball", Some(0), Joint::Prismatic { axis: Vector3::y() }),
            ],
            Vector3::zeros(),
        )
        .map_err(model_error)?;
        let foundation = Foundation {
            youngs_modulus: modulus,
            poisson_ratio: poisson,
            thickness,
            law: FoundationLaw::SmallStrain,
        };
        // The cap of the ball that can touch the layer, and a little more.
        let half_angle = 1.1 * (1.0 - (deepest / radius).min(0.9)).acos();
        let pair = Arc::new(ContactPair {
            name: "ball on layer".into(),
            surface_link: 0,
            surface: ArticularSurface::Plane {
                point: Vector3::zeros(),
                normal: Vector3::y(),
            },
            patch_link: 1,
            points: sphere_cap_patch(
                &Vector3::zeros(),
                radius,
                &-Vector3::y(),
                half_angle,
                (rings, PER_RING),
            ),
            foundation,
            damping: 0.0,
            damping_depth: 0.0,
            layers: None,
        });
        Ok(Self {
            skeleton,
            pair,
            radius,
            foundation,
        })
    }

    /// Pressure per metre of overlap, in pascals per metre: the layer's
    /// stiffness against squeezing divided by its thickness.
    pub(super) fn pressure_per_overlap(&self) -> f64 {
        self.foundation.confined_modulus() / self.foundation.thickness
    }

    /// What the simulator's contact element reports with the lowest point
    /// of the ball `overlap` metres below the layer's surface.
    pub(super) fn pressed(&self, overlap: f64) -> Result<ContactState, LabError> {
        let q = DVector::from_element(1, self.radius - overlap);
        let kinematics = self.skeleton.kinematics(&q).map_err(model_error)?;
        self.pair
            .state(&SkeletonState {
                skeleton: &self.skeleton,
                q: &q,
                kinematics: &kinematics,
                motion: None,
            })
            .map_err(model_error)
    }

    /// The layer's push on the ball at `overlap`, in newtons.
    pub(super) fn force(&self, overlap: f64) -> Result<f64, LabError> {
        // The flat is pushed down; the ball feels the opposite.
        Ok(-self.pressed(overlap)?.force_on_surface.y)
    }

    /// The overlap at which the layer carries `load` newtons, found by the
    /// simulator's own search for balance, in metres.
    pub(super) fn balance(&self, load: f64) -> Result<f64, LabError> {
        let elements: Vec<Arc<dyn ForceElement>> = vec![self.pair.clone()];
        let pressing = |_: &DVector<f64>| -> Result<DVector<f64>, StaticsError> {
            Ok(DVector::from_element(1, -load))
        };
        let problem = StaticProblem {
            skeleton: &self.skeleton,
            elements: &elements,
            free: &[0],
            step: &[1e-3],
            applied: &pressing,
        };
        // The search starts with the ball just touching the layer.
        let found = problem
            .solve(
                &DVector::from_element(1, self.radius - 1e-6),
                StaticSettings::default(),
            )
            .map_err(model_error)?;
        Ok(self.radius - found.q.get(0).copied().unwrap_or(self.radius))
    }

    /// The closed form for the push: π k R δ².
    pub(super) fn closed_form_force(&self, overlap: f64) -> f64 {
        let depth = overlap.max(0.0);
        PI * self.pressure_per_overlap() * self.radius * depth * depth
    }

    /// The closed form for the energy stored: π k R δ³ / 3.
    pub(super) fn closed_form_energy(&self, overlap: f64) -> f64 {
        let depth = overlap.max(0.0);
        PI * self.pressure_per_overlap() * self.radius * depth.powi(3) / 3.0
    }

    /// The ball, the layer and the bone under it seen from the side, with
    /// the bed of springs under the contact. `overlap` may be negative: the
    /// ball is then clear of the layer.
    pub(super) fn scene(&self, overlap: f64) -> Vec<Item> {
        let thickness = self.foundation.thickness;
        let depth = HALF_WIDTH;
        let centre = Vector3::new(0.0, self.radius - overlap, 0.0);
        let mut scene = vec![
            Item::Box {
                center: [0.0, -0.5 * thickness, 0.0],
                half_extents: [HALF_WIDTH, 0.5 * thickness, depth],
                axes: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
                role: Role::Cartilage,
            },
            Item::Box {
                center: [0.0, -thickness - 0.5 * BONE, 0.0],
                half_extents: [HALF_WIDTH, 0.5 * BONE, depth],
                axes: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
                role: Role::Bone,
            },
            sphere(&centre, self.radius, Role::Bone),
            label(
                &Vector3::new(-0.0095, -0.5 * thickness, depth + 2e-4),
                format!("cartilage {} mm", trimmed(1e3 * thickness, 2)),
            ),
            label(
                &Vector3::new(-0.0095, -thickness - 0.5 * BONE, depth + 2e-4),
                "bone",
            ),
            label(
                &(centre + Vector3::new(0.0, 0.3 * self.radius, self.radius)),
                format!("ball, radius {} mm", trimmed(1e3 * self.radius, 1)),
            ),
        ];
        // A window on the front of the layer shows its springs: full length
        // beside the ball, squeezed under it.
        let front = depth + 2e-4;
        scene.push(panel(
            (-0.0055, -thickness),
            (0.0055, 0.0),
            depth + 1e-4,
            Role::Reference,
        ));
        for i in -5..=5 {
            let x = 1e-3 * f64::from(i);
            // Height of the ball's surface above the layer's surface at x.
            let lift = self.radius - (self.radius * self.radius - x * x).max(0.0).sqrt() - overlap;
            let top = lift.min(0.0);
            let coils = 6;
            let spring: Vec<Vector3<f64>> = (0..=2 * coils)
                .map(|k| {
                    let fraction = f64::from(k) / f64::from(2 * coils);
                    let sideways = if k == 0 || k == 2 * coils {
                        0.0
                    } else if k % 2 == 0 {
                        2.2e-4
                    } else {
                        -2.2e-4
                    };
                    Vector3::new(
                        x + sideways,
                        -thickness + (thickness + top) * fraction,
                        front,
                    )
                })
                .collect();
            let role = if top < 0.0 { Role::Force } else { Role::Guide };
            scene.push(line(&spring, role));
        }
        scene.push(label(
            &Vector3::new(0.0105, -0.5 * thickness, front),
            "springs of the layer",
        ));
        scene.extend(
            Upright {
                at: (HALF_WIDTH + 0.002, -0.002),
                height: 0.006,
                ticks: 12,
                major: 4,
                value_from: -2.0,
                value_to: 4.0,
                unit: "mm",
                number_gap: 0.0022,
            }
            .items(),
        );
        scene
    }

    /// An arrow for a force on the ball: upward from the contact when
    /// `newtons` is positive, downward onto the top of the ball otherwise.
    pub(super) fn force_arrow(&self, overlap: f64, newtons: f64, role: Role, text: String) -> Item {
        // Arrow lengths grow with the square root of the force so that small
        // and large forces can both be seen.
        let length = 0.0012 * newtons.abs().sqrt().min(8.0);
        if newtons >= 0.0 {
            let from = Vector3::new(0.0, -overlap.max(0.0), self.radius + 1e-4);
            arrow(&from, &(from + Vector3::new(0.0, length, 0.0)), role, text)
        } else {
            let to = Vector3::new(0.0, 2.0 * self.radius - overlap, 0.0);
            arrow(&(to + Vector3::new(0.0, length, 0.0)), &to, role, text)
        }
    }
}
