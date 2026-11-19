/-
Bone as a hollow beam: the stiffness a long bone's cortex keeps of the solid
outline it fills.

Rust source: `crates/biomech/src/bone/section.rs` (`BoneSection::hollow_ratio`,
`BoneSection::hollow_factor`, `BoneSection::moment`).
Book: `book/src/arm/bone-bending.md`.
-/
import Mathlib

namespace Kenoma.Bone

open Real

noncomputable section

/-- `BoneSection::hollow_ratio`: `√(1 − A_c / A)`, the size of the hollow
over the size of the outline, for a cortex of area `A_c` inside an outline
of area `A`. -/
def hollowRatio (cortical area : ℝ) : ℝ := sqrt (1 - cortical / area)

/-- **For a round tube the hollow factor is exact.** Take a circular outline
of radius `R` (area `A = π R²`) and a cortex of area `A_c` with
`0 ≤ A_c ≤ A`. The hollow of radius `s R`, with `s = √(1 − A_c/A)`, leaves
exactly the cortex's area, and the tube's second moment `π (R⁴ − (sR)⁴)/4`
is the solid disc's `π R⁴/4` times `1 − s⁴`, the factor `hollow_factor`
applies to the solid outline. Rust items: `bone::section::BoneSection::
hollow_ratio`, `hollow_factor`, `moment`. Chapter: "How much does a bone
bend?". -/
theorem round_tube_hollow_factor {R cortical : ℝ} (hR : 0 < R) (hc : 0 ≤ cortical)
    (hle : cortical ≤ π * R ^ 2) :
    π * R ^ 2 - π * (hollowRatio cortical (π * R ^ 2) * R) ^ 2 = cortical ∧
      π * (R ^ 4 - (hollowRatio cortical (π * R ^ 2) * R) ^ 4) / 4
        = π * R ^ 4 / 4 * (1 - hollowRatio cortical (π * R ^ 2) ^ 4) := by
  have hA : 0 < π * R ^ 2 := by positivity
  have hfrac : cortical / (π * R ^ 2) ≤ 1 := (div_le_one hA).mpr hle
  have hs2 : hollowRatio cortical (π * R ^ 2) ^ 2 = 1 - cortical / (π * R ^ 2) := by
    unfold hollowRatio
    rw [sq_sqrt (by linarith)]
  refine ⟨?_, by ring⟩
  have : π * (hollowRatio cortical (π * R ^ 2) * R) ^ 2
      = π * R ^ 2 * hollowRatio cortical (π * R ^ 2) ^ 2 := by ring
  rw [this, hs2]
  field_simp

/-- **A hollow section keeps at least its area's share of the stiffness, and
the thinner the wall the less it keeps.** For a hollow ratio `s` in `[0, 1]`
the factor `1 − s⁴` lies between `1 − s²`, the cortex's share of the area,
and 1; and it falls as `s` grows. So a bone's cortex, which holds most of the
outline's area, keeps more than that share of its bending stiffness. Rust
item: `bone::section::BoneSection::hollow_factor`. Chapter: "How much does a
bone bend?". -/
theorem hollow_factor_bounds {s t : ℝ} (hs : 0 ≤ s) (hs1 : s ≤ 1) (hst : s ≤ t) :
    1 - s ^ 2 ≤ 1 - s ^ 4 ∧ 1 - s ^ 4 ≤ 1 ∧ 1 - t ^ 4 ≤ 1 - s ^ 4 := by
  have h2 : s ^ 4 ≤ s ^ 2 := by
    have : s ^ 2 ≤ 1 := by nlinarith
    nlinarith [sq_nonneg s]
  refine ⟨by linarith, by nlinarith [pow_two_nonneg (s ^ 2)], ?_⟩
  have : s ^ 4 ≤ t ^ 4 := pow_le_pow_left₀ hs hst 4
  linarith

end

end Kenoma.Bone
