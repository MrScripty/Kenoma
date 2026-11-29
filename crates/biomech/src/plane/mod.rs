//! Plane-strain linear elasticity on small meshes of several kinds of
//! element: the flat test bed of the book's part "How good is the answer?".
//!
//! The simulator's tissue is three-dimensional, nonlinear and made of one
//! kind of brick (`crate::tissue`). Questions about a discretisation itself
//! (how fast the error falls as the cells shrink, which elements lock, what
//! a cell twice the size of its neighbour must do at their shared edge) are
//! answered most clearly on a problem whose exact answer is known. This
//! module solves such problems: a slice through a body in which nothing
//! varies across the slice (plane strain), small displacements, and the
//! linear isotropic law with the same two constants as the tissue's ground
//! substance, the shear modulus `μ` and the bulk modulus `κ`.
//!
//! The elements:
//!
//! | [`Kind`] | Corners and nodes | Volume change charged |
//! |---|---|---|
//! | `Q4` | four-node square, bilinear | at each of its 2 × 2 sample points |
//! | `Q4Mean` | four-node square | once, on the cell's mean (the simulator's brick, in 2-D) |
//! | `Q9` | nine-node square, biquadratic | at each of its 3 × 3 sample points |
//! | `Q9Linear` | nine-node square | on its best fit by a linear function in the cell |
//! | `T3` | three-node triangle, linear | at its one sample point |
//! | `T3Nodal` | three-node triangle | on averages at the nodes (Bonet & Burton 1998) |
//! | `T6` | six-node triangle, quadratic | at each of its three sample points |
//!
//! A mesh of squares may have squares of two sizes side by side
//! ([`mesh::Mesh::quadtree`]); the node in the middle of a large square's edge is
//! then tied to the average of that edge's two ends.
//!
//! Lengths are metres, forces newtons, stresses pascals. The body has a
//! thickness, so that loads are forces and the numbers match the
//! three-dimensional bars of the book.

pub mod analysis;
pub mod cantilever;
pub mod mesh;
mod profile;
pub mod shape;

/// Why a plane problem could not be set up or solved.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum PlaneError {
    #[error("the shear modulus must be positive and the bulk modulus non-negative; received {shear} and {bulk} Pa")]
    Material { shear: f64, bulk: f64 },
    #[error("a mesh needs at least one cell along each side; received {0} × {1}")]
    Divisions(usize, usize),
    #[error("the {kind:?} element cannot be refined locally; only Q4 and Q4Mean can")]
    NotRefinable { kind: Kind },
    #[error("the mesh keeps no cell")]
    Empty,
    #[error("{expected} values were given per node list of {nodes} nodes; received {received}")]
    Length {
        expected: usize,
        nodes: usize,
        received: usize,
    },
    #[error("the stiffness matrix is not positive definite at unknown {0}: the body is not held")]
    NotHeld(usize),
    #[error("a cell is turned inside out or has no area")]
    Inverted,
}

/// The linear isotropic law of the slice: `W = μ |dev ε|² + ½ κ (tr ε)²`,
/// with the strain `ε` three-dimensional and its out-of-plane parts zero.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Elastic {
    shear_modulus: f64,
    bulk_modulus: f64,
}

impl Elastic {
    pub fn new(shear_modulus: f64, bulk_modulus: f64) -> Result<Self, PlaneError> {
        if shear_modulus > 0.0 && bulk_modulus >= 0.0 && bulk_modulus.is_finite() {
            Ok(Self {
                shear_modulus,
                bulk_modulus,
            })
        } else {
            Err(PlaneError::Material {
                shear: shear_modulus,
                bulk: bulk_modulus,
            })
        }
    }

    pub fn shear_modulus(&self) -> f64 {
        self.shear_modulus
    }

    pub fn bulk_modulus(&self) -> f64 {
        self.bulk_modulus
    }

    /// Young's modulus, `9κμ / (3κ + μ)`.
    pub fn young(&self) -> f64 {
        9.0 * self.bulk_modulus * self.shear_modulus
            / (3.0 * self.bulk_modulus + self.shear_modulus)
    }

    /// Poisson's ratio, `(3κ − 2μ) / (2(3κ + μ))`.
    pub fn poisson(&self) -> f64 {
        (3.0 * self.bulk_modulus - 2.0 * self.shear_modulus)
            / (2.0 * (3.0 * self.bulk_modulus + self.shear_modulus))
    }

    /// The shape-changing part of the stiffness, in Voigt form
    /// `(ε_xx, ε_yy, γ_xy)`: `μ [[4/3, −2/3, 0], [−2/3, 4/3, 0], [0, 0, 1]]`,
    /// so that `½ εᵀ D ε = μ |dev ε|²` with `ε_zz = 0`.
    fn deviatoric(&self) -> [[f64; 3]; 3] {
        let m = self.shear_modulus;
        [
            [4.0 / 3.0 * m, -2.0 / 3.0 * m, 0.0],
            [-2.0 / 3.0 * m, 4.0 / 3.0 * m, 0.0],
            [0.0, 0.0, m],
        ]
    }
}

/// The kinds of element (see the module's table).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Q4,
    Q4Mean,
    Q9,
    Q9Linear,
    T3,
    T3Nodal,
    T6,
}

impl Kind {
    pub const ALL: [Kind; 7] = [
        Kind::Q4,
        Kind::Q4Mean,
        Kind::Q9,
        Kind::Q9Linear,
        Kind::T3,
        Kind::T3Nodal,
        Kind::T6,
    ];

    /// The arrangement of the element's nodes.
    pub fn layout(self) -> shape::Layout {
        match self {
            Kind::Q4 | Kind::Q4Mean => shape::Layout::Quad4,
            Kind::Q9 | Kind::Q9Linear => shape::Layout::Quad9,
            Kind::T3 | Kind::T3Nodal => shape::Layout::Tri3,
            Kind::T6 => shape::Layout::Tri6,
        }
    }

    /// A short name for the element, for a picker.
    pub fn label(self) -> &'static str {
        match self {
            Kind::Q4 => "4-node square, volume at each point",
            Kind::Q4Mean => "4-node square, mean volume (simulator)",
            Kind::Q9 => "9-node square, volume at each point",
            Kind::Q9Linear => "9-node square, linear volume",
            Kind::T3 => "3-node triangle",
            Kind::T3Nodal => "3-node triangle, nodal volume",
            Kind::T6 => "6-node triangle",
        }
    }
}
