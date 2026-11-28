//! Strain in the long bones, worked out after a run from the loads the rigid
//! skeleton carried.
//!
//! The bones stay rigid in the dynamics: report R18f
//! (`docs/plans/accurate-arm-baseline/reports/r18f-bone-tissue.md`, section
//! 4.6) shows that bending moves joint angles, moment arms, muscle forces and
//! contact by a few per cent at most. What rigid bones cannot give is the
//! strain in the bone itself and how far bending moves the hand. Both are
//! found here, afterwards, by beam theory (a *beam* is a long body whose
//! sections stay plane as it bends):
//!
//! 1. [`section`]: each bone's atlas surface is cut at right angles to its
//!    long axis at a row of *stations*. Each cut gives the outline's area,
//!    perimeter and *second moments* (how the area is spread about its
//!    centre, which sets the bending stiffness). The bone is hollow: a
//!    cortex of a stated wall thickness round marrow. R18f's rule turns the
//!    solid outline into the hollow section (`I_tube = I (1 − s⁴)`) and gives
//!    the torsion constant two ways, Bredt's thin-walled tube (softer) and
//!    the hollow polar moment (stiffer).
//! 2. [`loads`]: at a station, the part of the arm beyond the cut (the rest
//!    of the bone and every body further out) is a free body. The proximal
//!    part pushes on it with whatever force and moment balance the muscles
//!    pulling on that part, its weight, and the force it takes to accelerate
//!    it (d'Alembert's principle). That force and moment is the *section
//!    load*. It is the same as adding the distal joint's reaction to the
//!    loads on the cut-off piece of bone, without having to find the joint
//!    reaction first.
//! 3. [`beam`]: the section load gives the strain at every point of the
//!    section's outline: an axial part, a bending part that grows with the
//!    distance from the neutral axis, and a shear part from torsion and
//!    shear force. Integrated along the bone, the curvature and twist give
//!    how far the hand moves from where rigid bones put it: the *error
//!    budget* of the rigid assumption.
//!
//! The material is cortical bone, transversely isotropic (one modulus along
//! the shaft, another across it): [`material`].
//!
//! The forearm's two bones are one segment of two members: both are cut by
//! the same plane, and they bend side by side with one curvature, sharing a
//! moment in proportion to their stiffness, as R18f section 4.3 treats them.
//! They are not bonded into one section (no composite action through the
//! interosseous membrane), which overstates their strain a little. How the
//! two bones carry a torque about the segment's axis as a joined frame,
//! through their pivots and the membrane, is worked out in [`frame`]. When
//! a frame is used, each bone's strain takes the torque the frame puts in
//! it, with the bending, stretch and shear by which the pivots make the two
//! bones share it, in place of the tubes' shares
//! ([`beam::joined_station_strain`], bone round 4).

pub mod beam;
pub mod frame;
pub mod loads;
pub mod material;
pub mod section;

/// Why a bone could not be analysed.
#[derive(Debug, thiserror::Error, PartialEq)]
pub enum BoneError {
    #[error("the bone surface is not closed and consistently oriented")]
    OpenSurface,
    #[error("the bone surface encloses no volume")]
    NoVolume,
    #[error("a segment needs at least one bone and two stations")]
    TooFew,
    #[error("the plane at station {station} cuts no bone")]
    EmptyStation { station: usize },
    #[error("a section has no stiffness to bend about")]
    Singular,
    #[error("{what} must be positive and finite, not {value}")]
    NotPositive { what: &'static str, value: f64 },
    #[error("the centre of mass of link {link} lies too far from the middle of its bone for a straight-line mass distribution")]
    MassOffCentre { link: usize },
    #[error("the members of a segment moved relative to each other (by {by}); they must be held together")]
    MembersMoved { by: f64 },
    #[error("{expected} values were needed, {found} were given")]
    WrongLength { expected: usize, found: usize },
    #[error(transparent)]
    Section(#[from] crate::geometry::section::SectionError),
    #[error(transparent)]
    Skeleton(#[from] crate::multibody::MultibodyError),
    #[error(transparent)]
    Path(#[from] crate::path::PathError),
}
