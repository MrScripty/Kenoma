/-
The grip-force law of the lumped grasp: how hard the hand squeezes a held
handle, and why that squeeze holds it.

Rust source: `crates/biomech_arm/src/grasp/grip.rs` (`GripLaw::gain`,
`GripLaw::offset`, `GripLaw::squeeze`, `GripLaw::static_squeeze`,
`GripPlan::margin`) and `crates/biomech_arm/src/grasp.rs`
(`HandleContact::contact_margin`).
Book: `book/src/arm/grasp.md`.
-/
import Mathlib

namespace Kenoma.Grasp

open Real

noncomputable section

/-- `GripLaw::squeeze`: `clamp(g L⊥ + |L∥|/2 + N₀, N_guard, N_max)`, written as
the code writes it, `max` then `min`, with `g = S / (2 w μ)` the gain, `L⊥`
and `L∥` the load across and along the squeeze, `N₀` the offset, `N_guard`
the guard (`guard · g · W`) and `N_max` the ceiling. -/
def squeeze (gain across along offset guard ceiling : ℝ) : ℝ :=
  min (max (gain * across + |along| / 2 + offset) guard) ceiling

/-- `GripPlan::margin` and `HandleContact::contact_margin`: the weaker
contact's margin against slipping, `2 w μ (N − |L∥|/2) / L⊥`. -/
def margin (wrapFriction normal across along : ℝ) : ℝ :=
  2 * wrapFriction * (normal - |along| / 2) / across

/-- **The squeeze stays between the guard and the ceiling.** It is never more
than the model's maximal grip `N_max`, and never less than the guard
whenever the guard is below the ceiling (which it is, by a wide margin, for
every object the model holds: 3.0 N for 2 kg against 341 N). Rust item:
`grasp::grip::GripLaw::squeeze`. Chapter: "Holding a weight with the
fingers". -/
theorem squeeze_bounds (gain across along offset guard ceiling : ℝ) :
    squeeze gain across along offset guard ceiling ≤ ceiling ∧
      (guard ≤ ceiling → guard ≤ squeeze gain across along offset guard ceiling) := by
  unfold squeeze
  exact ⟨min_le_right _ _, fun h => le_min (le_max_right _ _) h⟩

/-- **More load never asks for less squeeze.** For a gain that is not
negative, a load across the squeeze that is larger, a load along it that is
larger in size, or a larger offset, gives a squeeze at least as large; the
guard and the ceiling only cut it off. So the planned squeeze rises and
falls with the planned load, as the people measured do. Rust item:
`grasp::grip::GripLaw::squeeze`. Chapter: "Holding a weight with the
fingers". -/
theorem squeeze_monotone_in_load {gain a₁ a₂ l₁ l₂ o₁ o₂ : ℝ} (guard ceiling : ℝ)
    (hg : 0 ≤ gain) (ha : a₁ ≤ a₂) (hl : |l₁| ≤ |l₂|) (ho : o₁ ≤ o₂) :
    squeeze gain a₁ l₁ o₁ guard ceiling ≤ squeeze gain a₂ l₂ o₂ guard ceiling := by
  unfold squeeze
  apply min_le_min_right
  apply max_le_max_right
  have := mul_le_mul_of_nonneg_left ha hg
  linarith

/-- The offset `N₀` of `GripLaw::offset`: `g m max(0, a f + b)`, never
negative for a gain and a mass that are not. -/
lemma offset_nonneg {gain mass a f b : ℝ} (hg : 0 ≤ gain) (hm : 0 ≤ mass) :
    0 ≤ gain * mass * max 0 (a * f + b) := by
  have : 0 ≤ max 0 (a * f + b) := le_max_left _ _
  positivity

/-- **Where the ceiling does not cut it off, the squeeze holds the load with
at least the safety factor.** With the gain `g = S / (2 w μ)` of
`GripLaw::gain` (`w μ > 0`), an offset that is not negative (`offset_nonneg`)
and a load across the squeeze `L⊥ > 0`, the squeeze leaves the weaker
contact a margin `2 w μ (N − |L∥|/2) / L⊥` of at least `S` whenever the
wanted squeeze is within the ceiling, whatever the guard. With `S = 1.67`
the handle does not slip: a margin of 1 is the edge of slipping. Rust items:
`grasp::grip::GripLaw::squeeze`, `GripPlan::margin`,
`grasp::HandleContact::contact_margin`. Chapter: "Holding a weight with the
fingers". -/
theorem squeeze_keeps_the_safety_margin {S wμ across along offset guard ceiling : ℝ}
    (hwμ : 0 < wμ) (hacross : 0 < across) (hoffset : 0 ≤ offset)
    (hceiling : S / (2 * wμ) * across + |along| / 2 + offset ≤ ceiling) :
    S ≤ margin wμ (squeeze (S / (2 * wμ)) across along offset guard ceiling) across along := by
  unfold margin squeeze
  set wanted := S / (2 * wμ) * across + |along| / 2 + offset
  have hN : min (max wanted guard) ceiling ≥ wanted :=
    le_min (le_max_left _ _) hceiling
  rw [le_div_iff₀ hacross]
  have hgain : 2 * wμ * (S / (2 * wμ) * across) = S * across := by
    field_simp
  have hpos : 0 ≤ 2 * wμ := by positivity
  have : 2 * wμ * (wanted - |along| / 2) ≤ 2 * wμ * (min (max wanted guard) ceiling - |along| / 2) :=
    mul_le_mul_of_nonneg_left (sub_le_sub_right hN _) hpos
  have hw : 2 * wμ * (wanted - |along| / 2) = S * across + 2 * wμ * offset := by
    simp only [wanted]
    rw [← hgain]
    ring
  nlinarith [mul_nonneg hpos hoffset]

/-- **The still squeeze covers the worst orientation of the weight.**
`GripLaw::static_squeeze` holds a still weight `W` in any orientation with
`W √(g² + 1/4)`. The law asks, with the weight at angle `φ` to the squeeze,
`g W sin φ` for the part across and `W |cos φ| / 2` for the part along; the
sum is never more than `W √(g² + 1/4)` (Cauchy–Schwarz), and it reaches it at
`φ = arctan(2 g)`. So the static squeeze is exactly the largest the law asks
of a still weight. Rust item: `grasp::grip::GripLaw::static_squeeze`.
Chapter: "Holding a weight with the fingers". -/
theorem static_squeeze_is_the_worst_orientation {g W : ℝ} (hW : 0 ≤ W) :
    (∀ φ, g * W * sin φ + W * |cos φ| / 2 ≤ W * sqrt (g ^ 2 + 1 / 4)) ∧
      g * W * sin (arctan (2 * g)) + W * |cos (arctan (2 * g))| / 2
        = W * sqrt (g ^ 2 + 1 / 4) := by
  have hq : 0 < g ^ 2 + 1 / 4 := by positivity
  constructor
  · intro φ
    have hcs : g * sin φ + |cos φ| / 2 ≤ sqrt (g ^ 2 + 1 / 4) := by
      apply le_sqrt_of_sq_le
      have hsc : sin φ ^ 2 + |cos φ| ^ 2 = 1 := by rw [sq_abs]; exact sin_sq_add_cos_sq φ
      nlinarith [sq_nonneg (g * |cos φ| - sin φ / 2)]
    have := mul_le_mul_of_nonneg_left hcs hW
    linarith
  · have h1 : 0 < sqrt (1 + (2 * g) ^ 2) := sqrt_pos.mpr (by positivity)
    rw [sin_arctan, cos_arctan, abs_of_pos (by positivity)]
    have h2 : sqrt (g ^ 2 + 1 / 4) = sqrt (1 + (2 * g) ^ 2) / 2 := by
      rw [show 1 + (2 * g) ^ 2 = 2 ^ 2 * (g ^ 2 + 1 / 4) by ring, sqrt_mul (by norm_num),
        sqrt_sq (by norm_num)]
      ring
    rw [h2]
    have hs2 : sqrt (1 + (2 * g) ^ 2) * sqrt (1 + (2 * g) ^ 2) = 1 + (2 * g) ^ 2 :=
      mul_self_sqrt (by positivity)
    field_simp
    linear_combination (-(2 * W * sqrt (1 + (2 * g) ^ 2))) * hs2

end

end Kenoma.Grasp
