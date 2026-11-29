/-
The step of Newton's method near a saddle: when a shift or the mass term of
a time step makes the stiffness positive definite.

Rust sources: `crates/biomech/src/tissue/dynamics.rs` (the `Inertia` energy
term, which adds `c M` to the stiffness with `c = 1/Δt²` for backward Euler)
and `crates/biomech/src/tissue/newton.rs` (`PathOptions::shift` with
`ShiftMetric::LumpedMass`). Book chapter: "Steps near a saddle".
-/
import Mathlib

namespace Kenoma.Newton

open Matrix

noncomputable section

/-- **A mass term larger than the worst downward curvature makes the stiffness
positive definite.** Let the stiffness `K` be symmetric and curve downward by
at most `c` along any direction (`xᵀKx ≥ −c xᵀx`), and let every node's mass
on the diagonal be at least `m`. Then `K + M/Δt²` is positive definite as soon
as `m/Δt² > c`: a short enough time step turns any stiffness whose negative
curvature is bounded into one whose Cholesky factorisation succeeds, and the
same holds for a shift `σ I` with `σ > c` (all masses 1, `Δt² = 1/σ`). Rust
items: `tissue::dynamics::Inertia` (lumped mass, backward Euler) and
`tissue::newton::ShiftMetric`. -/
theorem mass_term_positive_definite {n : Type*} [Fintype n] [DecidableEq n]
    (K : Matrix n n ℝ) (hK : Kᵀ = K) (M : n → ℝ) {c m Δt : ℝ} (hΔt : 0 < Δt)
    (hM : ∀ i, m ≤ M i) (hlow : ∀ x : n → ℝ, -c * (x ⬝ᵥ x) ≤ x ⬝ᵥ (K *ᵥ x))
    (hgap : c < m / Δt ^ 2) :
    (K + diagonal fun i => M i / Δt ^ 2).PosDef := by
  have hΔt2 : 0 < Δt ^ 2 := by positivity
  refine ⟨?_, fun x hx => ?_⟩
  · rw [IsHermitian, conjTranspose_eq_transpose_of_trivial, transpose_add, hK,
      diagonal_transpose]
  · simp only [star_trivial]
    have hxx : 0 < x ⬝ᵥ x := by
      rcases Function.ne_iff.mp hx with ⟨i, hi⟩
      have hle : ∀ j ∈ Finset.univ, 0 ≤ x j * x j := fun j _ => mul_self_nonneg (x j)
      have hlt : 0 < x i * x i := mul_self_pos.mpr hi
      unfold dotProduct
      exact lt_of_lt_of_le hlt
        (Finset.single_le_sum hle (Finset.mem_univ i))
    have hdiag : m / Δt ^ 2 * (x ⬝ᵥ x)
        ≤ x ⬝ᵥ ((diagonal fun i => M i / Δt ^ 2) *ᵥ x) := by
      have hmul : (diagonal fun i => M i / Δt ^ 2) *ᵥ x = fun i => M i / Δt ^ 2 * x i := by
        ext i
        simp [mulVec_diagonal]
      rw [hmul]
      unfold dotProduct
      rw [Finset.mul_sum]
      apply Finset.sum_le_sum
      intro i _
      have hmi : m / Δt ^ 2 ≤ M i / Δt ^ 2 := div_le_div_of_nonneg_right (hM i) hΔt2.le
      nlinarith [mul_self_nonneg (x i)]
    rw [add_mulVec, dotProduct_add]
    have := hlow x
    nlinarith

end

end Kenoma.Newton
