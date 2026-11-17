//! The muscle bodies' own mass, and the same mass taken off the skeleton's
//! segments so that it is not counted twice.
//!
//! The segment masses of the arm come from de Leva's fractions of the
//! atlas subject's body mass (`deleva1996`; `models/arm/spec.toml`), with the
//! forearm split between ulna and radius 0.55/0.45 (`malone2016`). They are
//! whole segments, muscles included. When the muscle bodies are given their
//! own mass ([`biomech::tissue::dynamics`]), each node's mass is taken off
//! the segment it lies in, with its share of the segment's first moment
//! and rotational inertia, so that segment and tissue together are the
//! segment as it was.
//!
//! **Which segment.** De Leva's segments are cut by planes through the
//! joint centres across each segment's axis (shoulder to elbow, elbow to
//! wrist). A node in the atlas pose is in the forearm when it lies beyond
//! the plane through the elbow's centre normal to the forearm's axis, in the
//! hand beyond the wrist's, in the upper arm when it lies beyond the
//! shoulder's plane and before the elbow's, and in the trunk above the
//! shoulder's. The forearm's share is split between ulna and radius as the
//! segment itself was. Nothing is taken off the trunk, which in this model
//! has no mass: the tissue above the shoulder's plane (the long head of
//! biceps and of triceps near their origins) then adds its mass to the arm.
//!
//! **Densities** (kg/m³). Muscle 1,060: fresh muscle, 1.0597 g/cm³
//! (Mendez and Keys 1960, as quoted by Ward and Lieber 2005; r12c table
//! 3.2). Tendon: no value has been read here (Woodard and White 1986 is the
//! compilation to read); the tendon regions are given the muscle's density,
//! a choice.

use biomech::multibody::{MassProperties, Multibody, MultibodyError};
use biomech::tissue::coupled::CoupledError;
use biomech::tissue::dynamics::{InertiaOptions, Integrator, MassMatrix, TissueDynamics};
use biomech::tissue::regions::Region;
use nalgebra::Vector3;

use crate::tissue_arm::TissueArm;
use crate::Arm;

/// Density of skeletal muscle, kg/m³ (Mendez and Keys 1960 via Ward and
/// Lieber 2005).
pub const MUSCLE_DENSITY: f64 = 1060.0;

/// Density given to the tendon regions, kg/m³: the muscle's, a choice (see
/// the module description).
pub const TENDON_DENSITY: f64 = MUSCLE_DENSITY;

/// Share of the forearm's mass in the ulna (`malone2016`, as the skeleton's
/// segment masses are split).
pub const ULNA_SHARE: f64 = 0.55;

/// Which of the tissue's weight and inertia are modelled.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TissueMass {
    /// The tissue carries its own weight.
    pub gravity: bool,
    /// The tissue has inertia, stepped as given; `None` keeps it
    /// quasi-static.
    pub inertia: Option<InertiaOptions>,
}

impl TissueMass {
    /// Whether the tissue has any mass at all.
    pub fn any(&self) -> bool {
        self.gravity || self.inertia.is_some()
    }

    /// The options named in a list such as the measurements'
    /// `TISSUE_PATH`: `gravity`; `dynamics=euler`, `dynamics=trapezoidal`,
    /// `dynamics=bdf2` or `dynamics=bossak:R` (R the spectral radius at
    /// infinite frequency); `consistent` for the consistent mass matrix
    /// (lumped otherwise). Returns them and the items that are none of these
    /// (round P3's `inertia=T` is a shift of the Newton step, not this).
    pub fn from_items<'a>(
        items: impl IntoIterator<Item = &'a str>,
    ) -> Result<(Self, Vec<&'a str>), String> {
        let mut options = Self::default();
        let (mut integrator, mut mass, mut others) = (None, MassMatrix::Lumped, Vec::new());
        for item in items {
            match item.split_once('=') {
                None if item == "gravity" => options.gravity = true,
                None if item == "consistent" => mass = MassMatrix::Consistent,
                Some(("dynamics", name)) => {
                    integrator = Some(match name.split_once(':') {
                        None if name == "euler" => Integrator::BackwardEuler,
                        None if name == "trapezoidal" => Integrator::TRAPEZOIDAL,
                        None if name == "bdf2" => Integrator::Bdf2,
                        Some(("bossak", radius)) => Integrator::bossak(
                            radius
                                .parse()
                                .map_err(|_| format!("{item}: the radius is not a number"))?,
                        ),
                        _ => return Err(format!("{item}: not a known integrator")),
                    })
                }
                _ => others.push(item),
            }
        }
        options.inertia = integrator.map(|integrator| InertiaOptions { integrator, mass });
        Ok((options, others))
    }
}

/// What was taken off one segment.
#[derive(Clone, Debug, PartialEq)]
pub struct SegmentShare {
    /// The body of the arm (`humerus`, `ulna`, …), or `trunk` for tissue
    /// above the shoulder, which is taken off nothing.
    pub segment: String,
    /// Link of the skeleton, when the share was taken off one.
    pub link: Option<usize>,
    /// The tissue's mass in the segment, its centre and inertia in the
    /// link's frame.
    pub part: MassProperties,
    /// The segment's mass before.
    pub segment_mass: f64,
}

#[derive(Debug, thiserror::Error)]
pub enum TissueMassError {
    #[error("the arm has no body named {0}")]
    NoBody(&'static str),
    #[error(transparent)]
    Tissue(#[from] CoupledError),
    #[error(transparent)]
    Skeleton(#[from] MultibodyError),
}

/// The skeletons the tissue elbow is moved with once the tissue has mass.
#[derive(Clone, Debug)]
pub struct MassSplit {
    /// The skeleton with the tissue's mass taken off (when the tissue has
    /// inertia), or the skeleton as it was (when it has only its weight).
    pub skeleton: Multibody,
    /// The tissue's mass alone, on the same links, when its weight is to
    /// be taken off a skeleton that keeps its inertia
    /// ([`biomech::tissue::motion::Drive::relieved`]).
    pub relieved: Option<Multibody>,
    pub shares: Vec<SegmentShare>,
}

/// Gives the bodies of `bodies` their mass and `options`' weight and
/// inertia, and returns the skeleton to move them with: `skeleton` (the
/// arm's, in which every segment is whole) with the tissue's mass taken
/// off where the tissue carries its own inertia, or kept with only its
/// weight taken off where the tissue is quasi-static. The tissue must be in
/// the atlas pose, as built.
pub fn give_mass(
    arm: &Arm,
    bodies: &mut TissueArm,
    skeleton: &Multibody,
    options: &TissueMass,
) -> Result<MassSplit, TissueMassError> {
    for (index, info) in bodies.bodies.iter().enumerate() {
        let densities: Vec<f64> = info
            .regions
            .iter()
            .map(|region| match region {
                Region::Muscle => MUSCLE_DENSITY,
                Region::OriginTendon | Region::InsertionTendon | Region::InternalTendon => {
                    TENDON_DENSITY
                }
            })
            .collect();
        bodies.tissue.set_densities(index, &densities)?;
    }
    bodies.tissue.dynamics = TissueDynamics {
        gravity: options.gravity.then_some(*skeleton.gravity()),
        inertia: options.inertia,
    };
    let body = |name: &'static str| arm.body(name).ok_or(TissueMassError::NoBody(name));
    let (humerus, ulna, radius, hand) = (
        body("humerus")?,
        body("ulna")?,
        body("radius")?,
        body("hand")?,
    );
    let shoulder = humerus.reference_origin;
    let elbow = ulna.reference_origin;
    let wrist = hand.reference_origin;
    let upper_axis = (elbow - shoulder).normalize();
    let fore_axis = (wrist - elbow).normalize();
    // Point masses of each segment, in world coordinates in the atlas pose.
    let mut points: [Vec<(f64, Vector3<f64>)>; 5] = Default::default();
    const TRUNK: usize = 0;
    const UPPER: usize = 1;
    const ULNA: usize = 2;
    const RADIUS: usize = 3;
    const HAND: usize = 4;
    for index in 0..bodies.bodies.len() {
        let Some(mass) = bodies.tissue.body_mass(index) else {
            continue;
        };
        for (m, p) in mass.lumped().iter().zip(bodies.tissue.positions(index)) {
            if (p - wrist).dot(&fore_axis) >= 0.0 {
                points[HAND].push((*m, *p));
            } else if (p - elbow).dot(&fore_axis) >= 0.0 {
                points[ULNA].push((m * ULNA_SHARE, *p));
                points[RADIUS].push((m * (1.0 - ULNA_SHARE), *p));
            } else if (p - shoulder).dot(&upper_axis) >= 0.0 {
                points[UPPER].push((*m, *p));
            } else {
                points[TRUNK].push((*m, *p));
            }
        }
    }
    let carriers = [None, Some(humerus), Some(ulna), Some(radius), Some(hand)];
    let names = ["trunk", "humerus", "ulna", "radius", "hand"];
    let mut shares = Vec::new();
    let mut without = skeleton.clone();
    let mut alone = skeleton.massless();
    for ((list, carrier), name) in points.iter().zip(carriers).zip(names) {
        let origin = carrier.map_or(Vector3::zeros(), |c| c.reference_origin);
        // In the atlas pose each link's frame is the world's moved to its
        // joint centre.
        let part = MassProperties::of_points(list.iter().map(|(m, p)| (*m, p - origin)));
        let link = carrier.map(|c| c.link);
        let segment_mass = match link {
            Some(link) => skeleton.mass_properties(link)?.mass,
            None => 0.0,
        };
        if let Some(link) = link {
            if part.mass > 0.0 {
                without = without.with_mass_removed(link, &part)?;
                alone = alone.with_mass_added(link, &part)?;
            }
        }
        shares.push(SegmentShare {
            segment: name.into(),
            link,
            part,
            segment_mass,
        });
    }
    Ok(match (options.inertia, options.gravity) {
        (Some(_), _) => MassSplit {
            skeleton: without,
            relieved: None,
            shares,
        },
        (None, true) => MassSplit {
            skeleton: skeleton.clone(),
            relieved: Some(alone),
            shares,
        },
        (None, false) => MassSplit {
            skeleton: skeleton.clone(),
            relieved: None,
            shares,
        },
    })
}
