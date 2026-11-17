/-
The lattice of bricks a body is laid on: the trilinear weights that carry a
point with the eight corners of its brick, the weight of a cut brick shared
among its corners, and a brick split into one copy for each piece of
material in it.

Rust sources: `crates/biomech/src/tissue/lattice.rs` (`trilinear_weights`),
`crates/biomech/src/tissue/dynamics.rs` (`BodyMass::new`, the `Weight`
term) and `crates/biomech/src/tissue/duplication.rs` (`SplitLattice::new`).
Book chapters: "A muscle from its surface" (the section "Two pieces in one
brick") and "Tissue that has weight".
-/
import Mathlib

namespace Kenoma.Lattice

open Finset BigOperators

noncomputable section

/-! ## The trilinear weights (`lattice.rs::trilinear_weights`) -/

/-- The weight along one axis of the corner on the near (`false`) or far
(`true`) side, at the position `t` from 0 to 1 along that axis: the factor
`1.0 - local[axis]` or `local[axis]` in `trilinear_weights`. -/
def along (far : Bool) (t : ℝ) : ℝ := if far then t else 1 - t

/-- The corner's coordinate along one axis of the unit cube: 0 or 1. -/
def side (far : Bool) : ℝ := if far then 1 else 0

/-- The weight of corner `(a, b, c)` at the point `(x, y, z)` of the unit
cube: the product of the three factors, as `trilinear_weights` forms it for
the corner whose bits are `a`, `b`, `c` (x, then y, then z). -/
def weight (a b c : Bool) (x y z : ℝ) : ℝ := along a x * along b y * along c z

lemma along_sum (t : ℝ) : ∑ far : Bool, along far t = 1 := by
  simp [along, Fintype.sum_bool]

lemma along_side_sum (t : ℝ) : ∑ far : Bool, along far t * side far = t := by
  simp [along, side, Fintype.sum_bool]

/-- **The eight weights add up to one at every point of a brick**, inside it
or not: a point carried by its brick's corners keeps the mass and the force
it stands for, whatever the brick's shape. Rust item:
`tissue::lattice::trilinear_weights`. -/
theorem weights_sum_to_one (x y z : ℝ) :
    ∑ a : Bool, ∑ b : Bool, ∑ c : Bool, weight a b c x y z = 1 := by
  simp only [weight]
  simp [Fintype.sum_bool, along]
  ring

/-- **The weights reproduce every affine field.** Give each corner the value
`k₀ + k₁ X + k₂ Y + k₃ Z` of an affine function at its own position; the
weighted sum at `(x, y, z)` is that function's value there. Each coordinate
of an affine motion `A X + b` is such a function, so when every corner of a
brick is moved by one stretch, shear, turn and shift, every point carried by
the brick is moved by the same one. Rust item:
`tissue::lattice::trilinear_weights` (`Lattice::position`). -/
theorem weights_reproduce_affine (k₀ k₁ k₂ k₃ x y z : ℝ) :
    ∑ a : Bool, ∑ b : Bool, ∑ c : Bool,
        weight a b c x y z * (k₀ + k₁ * side a + k₂ * side b + k₃ * side c)
      = k₀ + k₁ * x + k₂ * y + k₃ * z := by
  simp only [weight]
  simp [Fintype.sum_bool, along, side]
  ring

/-! ## The weight of a cut brick (`dynamics.rs::BodyMass::new`, `Weight`) -/

/-- **A cut brick's weight, shared among its corners, adds up to its
weight.** The tissue at sample point `g` of a brick has mass `m g` (its
density times the volume the energy gives it there, so that the masses of a
cut brick add up to density × filled fraction × brick volume); each corner
`(a, b, c)` receives `m g` times its weight at that point. Over the corners
the shares add up to the sum of the masses, whatever the points and however
the tissue lies in the brick. Rust items: `tissue::dynamics::BodyMass::new`
(the lumped masses) and the `Weight` energy term. -/
theorem corner_masses_sum {ι : Type*} [Fintype ι] (m : ι → ℝ) (x y z : ι → ℝ) :
    ∑ a : Bool, ∑ b : Bool, ∑ c : Bool, ∑ g, m g * weight a b c (x g) (y g) (z g)
      = ∑ g, m g := by
  have swap : ∀ g, ∑ a : Bool, ∑ b : Bool, ∑ c : Bool, m g * weight a b c (x g) (y g) (z g)
      = m g := by
    intro g
    calc
      ∑ a : Bool, ∑ b : Bool, ∑ c : Bool, m g * weight a b c (x g) (y g) (z g)
          = m g * ∑ a : Bool, ∑ b : Bool, ∑ c : Bool, weight a b c (x g) (y g) (z g) := by
            simp only [Finset.mul_sum]
      _ = m g := by rw [weights_sum_to_one, mul_one]
  calc
    ∑ a : Bool, ∑ b : Bool, ∑ c : Bool, ∑ g, m g * weight a b c (x g) (y g) (z g)
        = ∑ g, ∑ a : Bool, ∑ b : Bool, ∑ c : Bool, m g * weight a b c (x g) (y g) (z g) := by
          simp only [Finset.sum_comm (s := (Finset.univ : Finset ι))]
    _ = ∑ g, m g := Finset.sum_congr rfl fun g _ => swap g

/-- **The corner loads of a cut brick add up to its weight, ρ g φ V.** With
eight sample points sharing a brick of volume `V`, filled fraction `φ` and
density `ρ` equally, each carries `ρ φ V / 8`; the loads `g` times the
corners' shares add up to `ρ g φ V`. Rust items:
`tissue::dynamics::BodyMass::new` and `Weight`. -/
theorem cut_brick_weight (ρ φ V grav : ℝ) (x y z : Fin 8 → ℝ) :
    ∑ a : Bool, ∑ b : Bool, ∑ c : Bool, ∑ g,
        grav * (ρ * φ * V / 8) * weight a b c (x g) (y g) (z g)
      = ρ * grav * φ * V := by
  rw [corner_masses_sum (fun _ => grav * (ρ * φ * V / 8)) x y z]
  simp
  ring

/-! ## One copy of a brick for each piece (`duplication.rs::SplitLattice::new`) -/

/-- **Copies of a brick, one for each piece of its material, together hold
what the brick held.** The material of a brick is the set `inside` of its
`n` sample points, and each such point is given to one of the pieces `piece`
names. A copy's filled fraction is its number of points over `n`; over all
pieces the fractions add up to the brick's, `|inside| / n`. Rust item:
`tissue::duplication::SplitLattice::new` (`CubeCopy::fill`). -/
theorem copies_keep_the_fill {σ κ : Type*} [DecidableEq κ] [Fintype κ]
    (inside : Finset σ) (piece : σ → κ) (n : ℝ) :
    ∑ p : κ, ((inside.filter fun s => piece s = p).card : ℝ) / n
      = (inside.card : ℝ) / n := by
  rw [← Finset.sum_div]
  congr 1
  have h := Finset.card_eq_sum_card_fiberwise (s := inside) (t := Finset.univ)
    (f := piece) (fun _ _ => Finset.mem_univ _)
  rw [h]
  push_cast
  rfl

/-- **A copy of a brick moves its points as the brick would.** Every copy
has its own corner nodes at the brick's corners; when every node of the
lattice, copies included, is moved by one affine motion (each coordinate
`k₀ + k₁ X + k₂ Y + k₃ Z`), every point a copy carries lands where that
motion puts it, as it would in the brick before it was split. Rust item:
`tissue::duplication::SplitLattice::new` with
`tissue::lattice::trilinear_weights`. -/
theorem copies_follow_affine_motion (k₀ k₁ k₂ k₃ x y z : ℝ)
    (node : Bool → Bool → Bool → ℝ)
    (moved : ∀ a b c, node a b c = k₀ + k₁ * side a + k₂ * side b + k₃ * side c) :
    ∑ a : Bool, ∑ b : Bool, ∑ c : Bool, weight a b c x y z * node a b c
      = k₀ + k₁ * x + k₂ * y + k₃ * z := by
  simp only [moved]
  exact weights_reproduce_affine k₀ k₁ k₂ k₃ x y z

end

end Kenoma.Lattice
