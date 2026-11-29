/-
Thin sheets and rods: the incompressible membrane's thickness and matrix
stress, Laplace's law for a ring of membrane, and the consistency of a rod's
beam-theory stress.

Rust sources: `crates/biomech/src/tissue/membrane.rs` (`thickness_stretch`,
`SheetLaw::response`, `ring_vertex_imbalance`) and
`crates/biomech/src/tissue/rod.rs` (`beam_stress`, `rectangle`).
Book: `book/src/interfaces/membranes.md` and `book/src/interfaces/rods.md`.
-/
import Mathlib

namespace Kenoma.Sheets

open Real intervalIntegral

noncomputable section

/-! ## The incompressible membrane (`membrane.rs`) -/

/-- `thickness_stretch`: `1.0 / (l1 * l2)`. -/
def thicknessStretch (l1 l2 : ℝ) : ℝ := 1 / (l1 * l2)

/-- **A sheet that keeps its volume has its thickness fixed by its two
stretches in the plane.** If `λ₁ λ₂ λ₃ = 1`, then `λ₃ = 1/(λ₁λ₂)`: the stretch
across the thickness is not an unknown of its own. Rust item:
`tissue::membrane::thickness_stretch`. Chapter: "Sheets that only pull". -/
theorem thickness_of_incompressible {l1 l2 l3 : ℝ} (h : l1 * l2 * l3 = 1) :
    l3 = thicknessStretch l1 l2 := by
  have h12 : l1 * l2 ≠ 0 := by
    intro h0
    rw [h0, zero_mul] at h
    exact zero_ne_one h
  unfold thicknessStretch
  field_simp
  linarith [h]

/-- The matrix part of `SheetLaw::response`'s energy per unit reference
area: `t0 * c1 * (l1 * l1 + l2 * l2 + l3 * l3 - 3.0)` with
`l3 = thickness_stretch(l1, l2)`. -/
def matrixEnergy (t0 c1 l2 l1 : ℝ) : ℝ :=
  t0 * c1 * (l1 * l1 + l2 * l2 + thicknessStretch l1 l2 * thicknessStretch l1 l2 - 3)

/-- **The membrane's matrix stress is the neo-Hookean stress with the
pressure that frees its faces.** Substituting `λ₃ = 1/(λ₁λ₂)` into the energy
and differentiating gives the slope `2 t₀ C₁ (λ₁ − λ₃²/λ₁)` that
`SheetLaw::response` returns, and `λ₁` times it is `2 t₀ C₁ (λ₁² − λ₃²)`: the
difference between the in-plane and the through-thickness stress of the
three-dimensional neo-Hookean law, `2C₁λᵢ² − p`, which is the in-plane stress
once `p` is chosen to make the stress on the faces zero. Rust item:
`tissue::membrane::SheetLaw::response`. Chapter: "Sheets that only pull". -/
theorem matrix_slope {t0 c1 l1 l2 : ℝ} (h1 : l1 ≠ 0) (h2 : l2 ≠ 0) :
    HasDerivAt (matrixEnergy t0 c1 l2)
      (t0 * c1 * 2 * (l1 - thicknessStretch l1 l2 * thicknessStretch l1 l2 / l1)) l1 ∧
    l1 * (t0 * c1 * 2 * (l1 - thicknessStretch l1 l2 * thicknessStretch l1 l2 / l1)) =
      t0 * (2 * c1 * (l1 ^ 2 - thicknessStretch l1 l2 ^ 2)) := by
  constructor
  · unfold matrixEnergy thicknessStretch
    have key : HasDerivAt (fun l : ℝ => t0 * c1 * (l * l + l2 * l2 + 1 / (l * l2) * (1 / (l * l2)) - 3))
        (t0 * c1 * (2 * l1 + (-2) * (l2 * l2)⁻¹ * (l1 ^ 3)⁻¹)) l1 := by
      have hsq : ∀ l : ℝ, l ≠ 0 → 1 / (l * l2) * (1 / (l * l2)) = (l2 * l2)⁻¹ * (l ^ 2)⁻¹ := by
        intro l hl
        field_simp
        ring
      have hinv : HasDerivAt (fun l : ℝ => (l ^ 2)⁻¹) (-(2 * l1) / (l1 ^ 2) ^ 2) l1 := by
        have := (hasDerivAt_pow 2 l1).inv (pow_ne_zero 2 h1)
        simpa using this
      have hloc : (fun l : ℝ => t0 * c1 * (l * l + l2 * l2 + 1 / (l * l2) * (1 / (l * l2)) - 3)) =ᶠ[nhds l1]
          (fun l : ℝ => t0 * c1 * (l * l + l2 * l2 + (l2 * l2)⁻¹ * (l ^ 2)⁻¹ - 3)) := by
        filter_upwards [isOpen_ne.mem_nhds h1] with l hl
        rw [hsq l hl]
      refine HasDerivAt.congr_of_eventuallyEq ?_ hloc
      have hd := (((hasDerivAt_id l1).mul (hasDerivAt_id l1)).add_const (l2 * l2)).add
        (hinv.const_mul (l2 * l2)⁻¹)
      have hd2 := (hd.sub_const 3).const_mul (t0 * c1)
      convert hd2 using 1
      · field_simp
        ring
    convert key using 1
    field_simp
    ring
  · field_simp
    ring

/-! ## Laplace's law for a ring of membrane (`membrane.rs`) -/

/-- `ring_vertex_imbalance`: the net outward force on one node of a regular
polygon of `n` sides and circumradius `r`, pressed by `p` and pulled by the
tension `T` in its two sides:
`pressure * side * half_turn.cos() - 2.0 * tension * half_turn.sin()`, with
`side = 2.0 * radius * half_turn.sin()` and `half_turn = π / n`. -/
def ringImbalance (n : ℕ) (r T p : ℝ) : ℝ :=
  p * (2 * r * sin (π / n)) * cos (π / n) - 2 * T * sin (π / n)

/-- **A pressed ring of membrane balances exactly when its tension is the
pressure times the distance to the middle of a side.** For a regular polygon
of `n ≥ 2` sides, the node is in balance if and only if
`T = p r cos(π/n)`: Laplace's law `T = p r` for the polygon, with the inradius
`r cos(π/n)` in place of the radius. Rust item:
`tissue::membrane::ring_vertex_imbalance`, the balance `PressedRing::balance`
reaches. Chapter: "Sheets that only pull". -/
theorem ring_balance_iff {n : ℕ} (hn : 2 ≤ n) (r T p : ℝ) :
    ringImbalance n r T p = 0 ↔ T = p * (r * cos (π / n)) := by
  have hpos : 0 < sin (π / n) := by
    apply sin_pos_of_pos_of_lt_pi
    · have : (0 : ℝ) < n := by exact_mod_cast (by omega : 0 < n)
      positivity
    · have hn' : (1 : ℝ) < n := by exact_mod_cast (by omega : 1 < n)
      rw [div_lt_iff₀ (by linarith)]
      nlinarith [pi_pos]
  unfold ringImbalance
  constructor
  · intro h
    have : 2 * sin (π / n) * (p * (r * cos (π / n)) - T) = 0 := by linarith
    rcases mul_eq_zero.mp this with h0 | h0
    · linarith
    · linarith
  · intro h
    rw [h]
    ring

/-! ## A rod's beam-theory stress (`rod.rs`) -/

/-- `beam_stress`: `axial_force / area + moment * y / inertia`. -/
def beamStress (N M A I y : ℝ) : ℝ := N / A + M * y / I

/-- **Beam theory's stress integrates back to the force and moment it came
from.** For a rectangle `w` wide and `h` high (`rectangle`: area `w h`, area
moment of inertia `w h³/12`), with `y` measured from its centre, the stress
`N/A + M y/I` integrated over the section gives `N`, and its moment about the
centre gives `M`. The recovery assumes `y` is measured from the centroid; it
says nothing about whether the real stress across a tendon is linear in `y`.
Rust items: `tissue::rod::beam_stress`, `tissue::rod::rectangle`. Chapter:
"Rods: a line and a frame". -/
theorem beam_stress_resultants {w h : ℝ} (hw : 0 < w) (hh : 0 < h) (N M : ℝ) :
    (∫ y in (-(h / 2))..(h / 2), beamStress N M (w * h) (w * h ^ 3 / 12) y * w) = N ∧
    (∫ y in (-(h / 2))..(h / 2), beamStress N M (w * h) (w * h ^ 3 / 12) y * y * w) = M := by
  have hw0 : w ≠ 0 := hw.ne'
  have hh0 : h ≠ 0 := hh.ne'
  unfold beamStress
  constructor
  · have : (fun y : ℝ => (N / (w * h) + M * y / (w * h ^ 3 / 12)) * w) =
        fun y => N / h + (12 * M / h ^ 3) * y := by
      funext y
      field_simp
      ring
    rw [this, intervalIntegral.integral_add, intervalIntegral.integral_const,
      intervalIntegral.integral_const_mul, integral_id]
    · simp
      field_simp
    · exact intervalIntegrable_const
    · exact (continuous_const.mul continuous_id).intervalIntegrable _ _
  · have : (fun y : ℝ => (N / (w * h) + M * y / (w * h ^ 3 / 12)) * y * w) =
        fun y => (N / h) * y + (12 * M / h ^ 3) * y ^ 2 := by
      funext y
      field_simp
      ring
    rw [this, intervalIntegral.integral_add, intervalIntegral.integral_const_mul,
      intervalIntegral.integral_const_mul, integral_id, integral_pow]
    · field_simp
      ring
    · exact (continuous_const.mul continuous_id).intervalIntegrable _ _
    · exact (continuous_const.mul (continuous_pow 2)).intervalIntegrable _ _

end

end Kenoma.Sheets
