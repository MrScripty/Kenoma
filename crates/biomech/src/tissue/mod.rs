//! Deformable soft tissue as a nearly incompressible, fibre-reinforced solid.
//!
//! The strain energy is split into a shape-changing (isochoric) part, which
//! depends on the deformation with its volume change removed, and a
//! volume-changing part (Simo, Taylor & Pister 1985; Holzapfel, *Nonlinear
//! Solid Mechanics*, 2000, section 6.4). Muscle, tendon, ligament and cartilage
//! differ only in the parameters and fibre law they supply.

pub mod anchor;
pub mod attached;
pub mod audit;
pub mod backend;
pub mod belly;
pub mod contact;
pub mod counters;
mod consistency;
pub mod coupled;
#[cfg(not(target_arch = "wasm32"))]
pub mod direct;
pub mod duplication;
pub mod dynamics;
pub mod economy;
pub mod element;
pub mod embedded_sheet;
pub mod exact_fill;
pub mod extension;
pub mod fallback;
pub mod fibre;
pub mod fibre_field;
pub mod host_phases;
pub mod indefinite;
pub mod interface;
pub mod internal_tendon;
pub mod lattice;
pub mod layer;
pub mod layer_contact;
pub mod material;
pub mod membrane;
pub mod membrane_body;
pub mod mesh_contact;
pub mod motion;
pub mod multigrid;
pub mod near_balance;
pub mod newton;
#[cfg(not(target_arch = "wasm32"))]
pub mod ordering;
pub mod outer_faces;
pub mod overlap;
pub mod pointwise_volume;
pub mod prism;
pub mod prony;
pub mod rate;
pub mod regions;
pub mod relax;
pub mod rod;
pub mod semismooth;
#[cfg(not(target_arch = "wasm32"))]
mod shift_ladder;
pub mod skin;
pub mod solid;
pub mod sparse;
pub mod stress;
pub mod surface_contact;
pub mod system;
pub mod tendon_line;
pub mod tie;
pub mod viscosity;
pub mod weiss_maker;
