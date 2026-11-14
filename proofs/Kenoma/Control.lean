/-
Least-effort load sharing and the box-constrained quadratic solver behind it.

Rust source: `crates/biomech/src/control.rs` (`share_load`,
`box_constrained_quadratic`).
-/
import Mathlib

namespace Kenoma.Control

open Finset Matrix

noncomputable section

/-! ## The closed-form load split -/

/-- The closed-form least-effort activations for one joint: muscle `i`, with
joint-force capacity `k i`, is given `τ kᵢ / Σ kⱼ²`. -/
def leastEffort {ι : Type*} [Fintype ι] (k : ι → ℝ) (τ : ℝ) (i : ι) : ℝ :=
  τ * k i / ∑ j, k j ^ 2

/-- **Sharing a joint force in proportion to capacity is the least-effort
split.** For any number of muscles with capacities `k` not all zero, the
activations `aᵢ = τ kᵢ / Σ kⱼ²` deliver exactly the wanted joint force `τ`,
and every other pattern `b` that delivers `τ` has a total squared activation
larger by exactly `Σ (bᵢ − aᵢ)²`. So the split is the minimiser and the only
one. This is the closed form `share_load` is checked against when no
activation limit is reached. Rust item: `control::share_load`. -/
theorem leastEffort_minimises {ι : Type*} [Fintype ι] (k : ι → ℝ) (τ : ℝ) (hk : k ≠ 0) :
    ∑ i, k i * leastEffort k τ i = τ ∧
      ∀ b : ι → ℝ, ∑ i, k i * b i = τ →
        ∑ i, b i ^ 2 = ∑ i, leastEffort k τ i ^ 2 + ∑ i, (b i - leastEffort k τ i) ^ 2 ∧
          ∑ i, leastEffort k τ i ^ 2 ≤ ∑ i, b i ^ 2 ∧
          (∑ i, b i ^ 2 = ∑ i, leastEffort k τ i ^ 2 → b = leastEffort k τ) := by
  set K := ∑ j, k j ^ 2 with hKdef
  have hKpos : 0 < K := by
    obtain ⟨i, hi⟩ := Function.ne_iff.mp hk
    have hi' : k i ≠ 0 := by simpa using hi
    have hle : k i ^ 2 ≤ K := single_le_sum (fun j _ => sq_nonneg (k j)) (mem_univ i)
    have : 0 < k i ^ 2 := by positivity
    linarith
  have hK : K ≠ 0 := hKpos.ne'
  have hfeas : ∑ i, k i * leastEffort k τ i = τ := by
    have h1 : ∀ i, k i * leastEffort k τ i = τ / K * k i ^ 2 := by
      intro i
      unfold leastEffort
      rw [← hKdef]
      field_simp
      ring
    simp_rw [h1]
    rw [← mul_sum, ← hKdef]
    field_simp
  have haa : ∑ i, leastEffort k τ i ^ 2 = τ ^ 2 / K := by
    have h1 : ∀ i, leastEffort k τ i ^ 2 = τ ^ 2 / K ^ 2 * k i ^ 2 := by
      intro i
      unfold leastEffort
      rw [← hKdef]
      field_simp
      ring
    simp_rw [h1]
    rw [← mul_sum, ← hKdef]
    field_simp
    ring
  refine ⟨hfeas, ?_⟩
  intro b hb
  have hab : ∑ i, leastEffort k τ i * b i = τ ^ 2 / K := by
    have h1 : ∀ i, leastEffort k τ i * b i = τ / K * (k i * b i) := by
      intro i
      unfold leastEffort
      rw [← hKdef]
      field_simp
      ring
    simp_rw [h1]
    rw [← mul_sum, hb]
    field_simp
    ring
  have hsplit : ∑ i, (b i - leastEffort k τ i) ^ 2
      = ∑ i, b i ^ 2 - 2 * ∑ i, leastEffort k τ i * b i + ∑ i, leastEffort k τ i ^ 2 := by
    rw [mul_sum, ← sum_sub_distrib, ← sum_add_distrib]
    apply sum_congr rfl
    intro i _
    ring
  have hident : ∑ i, b i ^ 2
      = ∑ i, leastEffort k τ i ^ 2 + ∑ i, (b i - leastEffort k τ i) ^ 2 := by
    rw [hsplit, hab, haa]
    ring
  have hnn : 0 ≤ ∑ i, (b i - leastEffort k τ i) ^ 2 := sum_nonneg fun i _ => sq_nonneg _
  refine ⟨hident, by linarith, ?_⟩
  intro heq
  have hzero : ∑ i, (b i - leastEffort k τ i) ^ 2 = 0 := by linarith
  have hall := (sum_eq_zero_iff_of_nonneg (fun i _ => sq_nonneg (b i - leastEffort k τ i))).mp
    hzero
  funext i
  have := hall i (mem_univ i)
  have h0 : b i - leastEffort k τ i = 0 := by simpa using this
  linarith

/-! ## One coordinate step of `box_constrained_quadratic` -/

/-- `f64::clamp(self, lower, upper)`. -/
def clamp (t lo hi : ℝ) : ℝ := if t < lo then lo else if hi < t then hi else t

lemma clamp_mem {lo hi : ℝ} (hle : lo ≤ hi) (t : ℝ) : lo ≤ clamp t lo hi ∧ clamp t lo hi ≤ hi := by
  unfold clamp
  split_ifs with h1 h2
  · exact ⟨le_rfl, hle⟩
  · exact ⟨hle, le_rfl⟩
  · exact ⟨not_lt.mp h1, not_lt.mp h2⟩

/-- **The coordinate update is the best value of that coordinate.** With the
other coordinates fixed, the objective is the parabola `½ q t² − g t` in the
coordinate being updated, with `q` the diagonal entry and `g = c[i] − rest`.
For `q > 0` the clamped vertex `clamp(g / q, lower, upper)` lies in the
interval and no point of the interval gives a smaller value. So a sweep never
increases the objective and never leaves the box. Rust item:
`control::box_constrained_quadratic` (the line computing `best`). -/
theorem coordinate_step_minimises {q lo hi : ℝ} (g : ℝ) (hq : 0 < q) (hle : lo ≤ hi) :
    lo ≤ clamp (g / q) lo hi ∧ clamp (g / q) lo hi ≤ hi ∧
      ∀ t, lo ≤ t → t ≤ hi →
        q * clamp (g / q) lo hi ^ 2 / 2 - g * clamp (g / q) lo hi ≤ q * t ^ 2 / 2 - g * t := by
  refine ⟨(clamp_mem hle _).1, (clamp_mem hle _).2, ?_⟩
  intro t ht1 ht2
  unfold clamp
  split_ifs with h1 h2
  · have hg : g < q * lo := by
      rw [div_lt_iff₀ hq] at h1
      linarith
    nlinarith [mul_nonneg (sub_nonneg.mpr ht1) (sub_nonneg.mpr ht1),
      mul_nonneg (sub_nonneg.mpr ht1) (sub_nonneg.mpr hg.le), mul_nonneg hq.le (sub_nonneg.mpr ht1)]
  · have hg : q * hi < g := by
      rw [lt_div_iff₀ hq] at h2
      linarith
    nlinarith [mul_nonneg (sub_nonneg.mpr ht2) (sub_nonneg.mpr ht2),
      mul_nonneg (sub_nonneg.mpr ht2) (sub_nonneg.mpr hg.le), mul_nonneg hq.le (sub_nonneg.mpr ht2)]
  · have hid : q * t ^ 2 / 2 - g * t - (q * (g / q) ^ 2 / 2 - g * (g / q))
        = q * (t - g / q) ^ 2 / 2 := by
      field_simp
      ring
    have hnn : 0 ≤ q * (t - g / q) ^ 2 / 2 := by positivity
    linarith

/-! ## A converged sweep is the constrained minimum -/

variable {n : Type*} [Fintype n] [DecidableEq n]

/-- The objective `½ xᵀQx − cᵀx` minimised by `box_constrained_quadratic`. -/
def objective (Q : Matrix n n ℝ) (c x : n → ℝ) : ℝ := (x ⬝ᵥ Q *ᵥ x) / 2 - c ⬝ᵥ x

/-- The value a sweep assigns to coordinate `i`:
`((c[i] - rest) / q[(i, i)]).clamp(lower, upper)` with
`rest = Σ_{j ≠ i} q[(i, j)] * x[j]`. -/
def coordinateUpdate (Q : Matrix n n ℝ) (c : n → ℝ) (lo hi : ℝ) (x : n → ℝ) (i : n) : ℝ :=
  clamp ((c i - ∑ j ∈ univ.erase i, Q i j * x j) / Q i i) lo hi

omit [DecidableEq n] in
/-- Moving from `x` by `d` changes the objective by the gradient at `x` times
`d` plus half the quadratic form of `d`. -/
lemma objective_add (Q : Matrix n n ℝ) (c : n → ℝ) (hsymm : Q.IsSymm) (x d : n → ℝ) :
    objective Q c (x + d) - objective Q c x = (Q *ᵥ x - c) ⬝ᵥ d + (d ⬝ᵥ Q *ᵥ d) / 2 := by
  have hsym : x ⬝ᵥ Q *ᵥ d = d ⬝ᵥ Q *ᵥ x := by
    rw [dotProduct_mulVec, ← hsymm.eq, vecMul_transpose, hsymm.eq, dotProduct_comm]
  unfold objective
  rw [mulVec_add, add_dotProduct, dotProduct_add, dotProduct_add, dotProduct_add, hsym,
    sub_dotProduct, dotProduct_comm (Q *ᵥ x) d, dotProduct_comm c d, dotProduct_comm c x]
  ring

/-- **A point that a sweep leaves unchanged is the global minimiser over the
box.** Let `Q` be symmetric and positive semidefinite with positive diagonal,
and suppose every coordinate update returns the value the coordinate already
has. Then the point lies in the box and no point of the box has a smaller
objective. The solver reports convergence when a sweep changes no coordinate
by more than its tolerance, so a converged result is the constrained minimum
(to that tolerance), not merely a stalled iterate. Rust item:
`control::box_constrained_quadratic`. -/
theorem sweep_fixed_point_is_minimiser (Q : Matrix n n ℝ) (c : n → ℝ) {lo hi : ℝ}
    (hle : lo ≤ hi) (hsymm : Q.IsSymm) (hpsd : ∀ v : n → ℝ, 0 ≤ v ⬝ᵥ Q *ᵥ v)
    (hdiag : ∀ i, 0 < Q i i) (x : n → ℝ) (hfix : ∀ i, coordinateUpdate Q c lo hi x i = x i) :
    (∀ i, lo ≤ x i ∧ x i ≤ hi) ∧
      ∀ y : n → ℝ, (∀ i, lo ≤ y i ∧ y i ≤ hi) → objective Q c x ≤ objective Q c y := by
  have hbox : ∀ i, lo ≤ x i ∧ x i ≤ hi := by
    intro i
    rw [← hfix i]
    exact clamp_mem hle _
  refine ⟨hbox, ?_⟩
  intro y hy
  -- The gradient component times any feasible move is non-negative.
  have hgrad : ∀ i, 0 ≤ ((Q *ᵥ x) i - c i) * (y i - x i) := by
    intro i
    have hsum : (Q *ᵥ x) i = Q i i * x i + ∑ j ∈ univ.erase i, Q i j * x j := by
      simp only [Matrix.mulVec, dotProduct]
      exact (add_sum_erase univ (fun j => Q i j * x j) (mem_univ i)).symm
    set rest := ∑ j ∈ univ.erase i, Q i j * x j with hrest
    have hq := hdiag i
    have hfi := hfix i
    unfold coordinateUpdate clamp at hfi
    rw [← hrest] at hfi
    rw [hsum]
    obtain ⟨hy1, hy2⟩ := hy i
    split_ifs at hfi with h1 h2
    · -- clamped at the lower bound: gradient is positive, moves are upward
      have hg : c i - rest < Q i i * lo := by
        rw [div_lt_iff₀ hq] at h1
        linarith
      rw [← hfi]
      exact mul_nonneg (by linarith) (by linarith)
    · -- clamped at the upper bound: gradient is negative, moves are downward
      have hg : Q i i * hi < c i - rest := by
        rw [lt_div_iff₀ hq] at h2
        linarith
      rw [← hfi]
      exact mul_nonneg_of_nonpos_of_nonpos (by linarith) (by linarith)
    · -- interior: the gradient component vanishes
      have hzero : Q i i * x i + rest - c i = 0 := by
        rw [← hfi]
        field_simp
      rw [hzero, zero_mul]
  -- Expand the objective about `x`.
  have hfirst : 0 ≤ (Q *ᵥ x - c) ⬝ᵥ (y - x) := by
    simp only [dotProduct, Pi.sub_apply]
    exact sum_nonneg fun i _ => hgrad i
  have hsecond := hpsd (y - x)
  have hexpand := objective_add Q c hsymm x (y - x)
  rw [add_sub_cancel] at hexpand
  linarith

/-- **The matrices of `share_load`'s rounds can always be solved.**
`Q = ρ MᵀM + I` with `ρ ≥ 0` is symmetric, every diagonal entry is at least
one, and `vᵀQv ≥ vᵀv` for every `v` (so `Q` is positive definite and each
round's system has exactly one solution). Rust item:
`control::ClippedEquations::correction_for` with weight `ρ` and ridge 1, where
`M` holds the scaled capacities of the muscles between their limits; formerly
the line building `q` in the routine now kept in `control/reference.rs`. -/
theorem loadSharing_matrix {m : Type*} [Fintype m] (M : Matrix m n ℝ) {ρ : ℝ} (hρ : 0 ≤ ρ) :
    (ρ • (Mᵀ * M) + (1 : Matrix n n ℝ)).IsSymm ∧
      (∀ i, 1 ≤ (ρ • (Mᵀ * M) + (1 : Matrix n n ℝ)) i i) ∧
      ∀ v : n → ℝ, v ⬝ᵥ v ≤ v ⬝ᵥ (ρ • (Mᵀ * M) + (1 : Matrix n n ℝ)) *ᵥ v := by
  refine ⟨?_, ?_, ?_⟩
  · unfold Matrix.IsSymm
    rw [transpose_add, transpose_smul, transpose_mul, transpose_transpose, transpose_one]
  · intro i
    have hnn : 0 ≤ ∑ r, M r i * M r i := sum_nonneg fun r _ => mul_self_nonneg _
    simp only [Matrix.add_apply, Matrix.smul_apply, Matrix.mul_apply, Matrix.transpose_apply,
      Matrix.one_apply_eq, smul_eq_mul]
    nlinarith [mul_nonneg hρ hnn]
  · intro v
    have hquad : v ⬝ᵥ (Mᵀ * M) *ᵥ v = (M *ᵥ v) ⬝ᵥ (M *ᵥ v) := by
      rw [← mulVec_mulVec, dotProduct_mulVec, vecMul_transpose]
    have hnn : 0 ≤ (M *ᵥ v) ⬝ᵥ (M *ᵥ v) := by
      simp only [dotProduct]
      exact sum_nonneg fun r _ => mul_self_nonneg _
    rw [add_mulVec, one_mulVec, dotProduct_add, smul_mulVec_assoc, dotProduct_smul, hquad,
      smul_eq_mul]
    nlinarith [mul_nonneg hρ hnn]

end

end Kenoma.Control
