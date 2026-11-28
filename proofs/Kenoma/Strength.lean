/-
Strength tests: the activation each study's rule gives a muscle, and the
specific tension fitted to every strength study at once.

Rust sources: `crates/biomech_arm/src/strength.rs` (`Protocol::activation`,
`end_of_range`, `VOLUNTARY`, `REST`, `fitted_factor`) and
`crates/biomech_arm/tests/strength_refit.rs` (`fit`, which uses
`fitted_factor`).
Book: `book/src/muscle/whole-arm-1d.md`.
-/
import Mathlib

namespace Kenoma.Strength

noncomputable section

/-- `strength::REST`, the activation of a muscle at rest. -/
def rest : ℝ := 0.01

/-- `strength::VOLUNTARY`, a prime mover's voluntary activation. -/
def voluntary : ℝ := 0.96

/-- `end_of_range`: the agonists' drive past 40° towards the end of the
range, as a function of `past`, the fraction of the way from 40° to the end
(`(angle − from) / (to − from)`): 1 before it, falling linearly to 0.4 at
the end, and 0.4 beyond. (Where the end is at 40°, the quotient is infinite
or undefined in double precision; `f64::min` then gives 1 or 0.4, both in the
range proved here.) -/
def endOfRange (past : ℝ) : ℝ := if past ≤ 0 then 1 else 1 - 0.6 * min past 1

/-- **Every activation the per-study rule gives lies between rest and full
activation.** `Protocol::activation` returns `max(REST, a)`, where `a` is
either a value from a study's table, or the agonists' `VOLUNTARY` times
`end_of_range`. The end-of-range factor lies in `[0.4, 1]` and never rises
as the angle goes towards the end of the range; so `VOLUNTARY` times it lies
in `[0.384, 0.96]`, and every activation the rule returns lies in
`[0.01, 1]`, inside the range `[0, 1]` the muscle model accepts, provided the
table's values are at most 1. That the table's values are at most 1 is not
proved here: the table is data, and the paired Rust test runs the rule over
every protocol, group, direction and side at a sweep of angles. Rust items:
`strength::Protocol::activation`, `strength::end_of_range`. Chapter:
"Stage 3: the whole arm in one dimension". -/
theorem activation_in_unit_interval :
    (∀ past, 0.4 ≤ endOfRange past ∧ endOfRange past ≤ 1) ∧ Antitone endOfRange ∧
      (∀ past, rest ≤ max rest (voluntary * endOfRange past) ∧
        max rest (voluntary * endOfRange past) ≤ 1) ∧
      (∀ a, a ≤ 1 → 0 ≤ rest ∧ rest ≤ max rest a ∧ max rest a ≤ 1) := by
  have hbounds : ∀ past, 0.4 ≤ endOfRange past ∧ endOfRange past ≤ 1 := by
    intro past
    unfold endOfRange
    split_ifs with h
    · norm_num
    · have h1 : min past 1 ≤ 1 := min_le_right _ _
      have h0 : 0 ≤ min past 1 := le_min (le_of_lt (not_le.mp h)) zero_le_one
      constructor <;> linarith
  refine ⟨hbounds, ?_, ?_, ?_⟩
  · intro a b hab
    unfold endOfRange
    split_ifs with hb ha ha
    · exact le_refl _
    · exact absurd (lt_of_lt_of_le (not_le.mp ha) hab) (not_lt.mpr hb)
    · have : 0 ≤ min b 1 := le_min (le_of_lt (not_le.mp hb)) zero_le_one
      linarith
    · have : min a 1 ≤ min b 1 := min_le_min_right 1 hab
      linarith
  · intro past
    obtain ⟨_, h1⟩ := hbounds past
    have : voluntary * endOfRange past ≤ 1 := by
      unfold voluntary
      nlinarith
    exact ⟨le_max_left _ _, max_le (by unfold rest; norm_num) this⟩
  · intro a ha
    exact ⟨by unfold rest; norm_num, le_max_left _ _, max_le (by unfold rest; norm_num) ha⟩

/-- **The fitted specific tension is the weighted least-squares factor.**
`fitted_factor` takes points with the model's value `m`, the measured `y`
and a weight `w ≥ 0` (one over the variance, shared so that every study
counts once) and returns `c* = Σ w m y / Σ w m²`. For every other factor `c`,
`Σ w (c m − y)² = Σ w (c* m − y)² + (c − c*)² Σ w m²`, so `c*` makes the
weighted squared misfit least, and only `c*` does when `Σ w m² > 0`. This is
a fact about the fit, not about the model: it scales the model's moments by
the factor, as if each moment were proportional to the specific tension,
which holds with rigid tendons and only nearly with compliant ones. Rust
item: `strength::fitted_factor` (used by `strength_refit::fit`). Chapter:
"Stage 3: the whole arm in one dimension". -/
theorem fitted_factor_is_least_squares {ι : Type*} (points : Finset ι) (w m y : ι → ℝ)
    (hpos : 0 < ∑ i ∈ points, w i * m i ^ 2) (c : ℝ) :
    let cstar := (∑ i ∈ points, w i * m i * y i) / ∑ i ∈ points, w i * m i ^ 2
    ∑ i ∈ points, w i * (c * m i - y i) ^ 2
        = ∑ i ∈ points, w i * (cstar * m i - y i) ^ 2
          + (c - cstar) ^ 2 * ∑ i ∈ points, w i * m i ^ 2 ∧
      ∑ i ∈ points, w i * (cstar * m i - y i) ^ 2 ≤ ∑ i ∈ points, w i * (c * m i - y i) ^ 2 := by
  intro cstar
  set Q := ∑ i ∈ points, w i * m i ^ 2 with hQ
  set B := ∑ i ∈ points, w i * m i * y i with hB
  have hcs : cstar * Q = B := div_mul_cancel₀ _ hpos.ne'
  have pointwise : ∀ i, w i * (c * m i - y i) ^ 2
      = w i * (cstar * m i - y i) ^ 2 + (c - cstar) ^ 2 * (w i * m i ^ 2)
        + 2 * (c - cstar) * (cstar * (w i * m i ^ 2) - w i * m i * y i) := by
    intro i; ring
  have hsum : ∑ i ∈ points, w i * (c * m i - y i) ^ 2
      = ∑ i ∈ points, w i * (cstar * m i - y i) ^ 2 + (c - cstar) ^ 2 * Q
        + 2 * (c - cstar) * (cstar * Q - B) := by
    simp only [pointwise, Finset.sum_add_distrib, ← Finset.mul_sum, Finset.sum_sub_distrib, hQ, hB]
  have hid : ∑ i ∈ points, w i * (c * m i - y i) ^ 2
      = ∑ i ∈ points, w i * (cstar * m i - y i) ^ 2 + (c - cstar) ^ 2 * Q := by
    rw [hsum, hcs, sub_self, mul_zero, add_zero]
  refine ⟨hid, ?_⟩
  rw [hid]
  have : 0 ≤ (c - cstar) ^ 2 * Q := mul_nonneg (sq_nonneg _) hpos.le
  linarith

end

end Kenoma.Strength
