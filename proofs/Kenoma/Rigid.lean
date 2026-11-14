/-
Rigid-skeleton dynamics: the closed forms the multibody tests compare against.

Rust sources: `crates/biomech/src/multibody.rs` (`mass_matrix`,
`forward_dynamics`, `kinetic_energy`, `potential_energy`) and
`crates/biomech/tests/multibody.rs`.
-/
import Mathlib

namespace Kenoma.Rigid

open Real Matrix

noncomputable section

/-! ## The double pendulum of `double_pendulum_matches_its_lagrangian_equations` -/

/-- The closed-form joint-space mass matrix of two point masses `m1`, `m2` on
massless rods `l1`, `l2`, with `q2` the angle of the second rod relative to the
first: `expected_mass` in the test. -/
def massMatrix (m1 m2 l1 l2 q2 : ℝ) : Matrix (Fin 2) (Fin 2) ℝ :=
  !![(m1 + m2) * l1 * l1 + m2 * l2 * l2 + 2.0 * m2 * l1 * l2 * cos q2,
      m2 * l2 * l2 + m2 * l1 * l2 * cos q2;
    m2 * l2 * l2 + m2 * l1 * l2 * cos q2, m2 * l2 * l2]

lemma massMatrix_eq (m1 m2 l1 l2 q2 : ℝ) :
    massMatrix m1 m2 l1 l2 q2
      = !![(m1 + m2) * l1 * l1 + m2 * l2 * l2 + 2 * m2 * l1 * l2 * cos q2,
          m2 * l2 * l2 + m2 * l1 * l2 * cos q2;
        m2 * l2 * l2 + m2 * l1 * l2 * cos q2, m2 * l2 * l2] := by
  unfold massMatrix
  norm_num

/-- **The two-link mass matrix is the kinetic-energy matrix of the two point
masses.** With the first mass at `(l1 sin q1, −l1 cos q1)` and the second a
further `l2` along the direction `q1 + q2`, their velocities at joint speeds
`w1`, `w2` give a kinetic energy `½m1|v1|² + ½m2|v2|²` equal to `½ wᵀ M w`
with `M` the closed-form matrix, at every pose. So the closed form the test
uses is derived from the mechanics, not merely asserted. Rust items:
`multibody::Multibody::mass_matrix`, `multibody::Multibody::kinetic_energy`. -/
theorem massMatrix_is_kinetic_energy (m1 m2 l1 l2 q1 q2 w1 w2 : ℝ) :
    m1 / 2 * ((l1 * w1 * cos q1) ^ 2 + (l1 * w1 * sin q1) ^ 2)
        + m2 / 2 * ((l1 * w1 * cos q1 + l2 * (w1 + w2) * cos (q1 + q2)) ^ 2
          + (l1 * w1 * sin q1 + l2 * (w1 + w2) * sin (q1 + q2)) ^ 2)
      = (![w1, w2] ⬝ᵥ massMatrix m1 m2 l1 l2 q2 *ᵥ ![w1, w2]) / 2 := by
  have h1 := sin_sq_add_cos_sq q1
  have h12 := sin_sq_add_cos_sq (q1 + q2)
  have hdot : cos (q1 + q2) * cos q1 + sin (q1 + q2) * sin q1 = cos q2 := by
    rw [← cos_sub, add_sub_cancel_left]
  rw [massMatrix_eq]
  simp only [dotProduct, mulVec, Fin.sum_univ_two, cons_val_zero, cons_val_one, head_cons,
    of_apply, cons_val', empty_val', cons_val_fin_one]
  linear_combination ((m1 + m2) / 2 * l1 ^ 2 * w1 ^ 2) * h1
    + (m2 / 2 * l2 ^ 2 * (w1 + w2) ^ 2) * h12 + (m2 * l1 * l2 * w1 * (w1 + w2)) * hdot

/-- **The two-link mass matrix is symmetric positive definite at every angle,
and its determinant is `m2 l1² l2² (m1 + m2 sin² q2)`.** For positive masses
and rod lengths the quadratic form `wᵀ M w` is positive for every non-zero
joint velocity. `forward_dynamics` solves `M q̈ = τ − bias` by Cholesky
factorisation, which succeeds exactly when `M` is positive definite, so for
this system the solve can never fail with `SingularMassMatrix`. Rust items:
`multibody::Multibody::mass_matrix`, `multibody::Multibody::forward_dynamics`. -/
theorem massMatrix_posDef {m1 m2 l1 l2 : ℝ} (hm1 : 0 < m1) (hm2 : 0 < m2) (hl1 : 0 < l1)
    (hl2 : 0 < l2) (q2 : ℝ) :
    (massMatrix m1 m2 l1 l2 q2).PosDef ∧
      (massMatrix m1 m2 l1 l2 q2).det = m2 * l1 ^ 2 * l2 ^ 2 * (m1 + m2 * sin q2 ^ 2) := by
  have hsc := sin_sq_add_cos_sq q2
  rw [massMatrix_eq]
  refine ⟨⟨?_, ?_⟩, ?_⟩
  · ext i j
    fin_cases i <;> fin_cases j <;> simp [conjTranspose_apply]
  · intro x hx
    have hne : x 0 ≠ 0 ∨ x 1 ≠ 0 := by
      by_contra hcon
      push_neg at hcon
      apply hx
      funext i
      fin_cases i
      · exact hcon.1
      · exact hcon.2
    simp only [dotProduct, mulVec, Fin.sum_univ_two, cons_val_zero, cons_val_one, head_cons,
      of_apply, cons_val', empty_val', cons_val_fin_one, Pi.star_apply, star_trivial]
    set a := x 0
    set b := x 1
    have hform : a * (((m1 + m2) * l1 * l1 + m2 * l2 * l2 + 2 * m2 * l1 * l2 * cos q2) * a
          + (m2 * l2 * l2 + m2 * l1 * l2 * cos q2) * b)
        + b * ((m2 * l2 * l2 + m2 * l1 * l2 * cos q2) * a + m2 * l2 * l2 * b)
        = m1 * l1 ^ 2 * a ^ 2 + m2 * (l1 * a + l2 * cos q2 * (a + b)) ^ 2
          + m2 * l2 ^ 2 * sin q2 ^ 2 * (a + b) ^ 2 := by
      linear_combination (-(m2 * l2 ^ 2 * (a + b) ^ 2)) * hsc
    rw [hform]
    by_cases ha : a = 0
    · have hb : b ≠ 0 := by
        rcases hne with h | h
        · exact absurd ha h
        · exact h
      have hval : m1 * l1 ^ 2 * a ^ 2 + m2 * (l1 * a + l2 * cos q2 * (a + b)) ^ 2
          + m2 * l2 ^ 2 * sin q2 ^ 2 * (a + b) ^ 2 = m2 * l2 ^ 2 * b ^ 2 := by
        rw [ha]
        linear_combination (m2 * l2 ^ 2 * b ^ 2) * hsc
      rw [hval]
      positivity
    · have h1 : 0 < m1 * l1 ^ 2 * a ^ 2 := by positivity
      have h2 : 0 ≤ m2 * (l1 * a + l2 * cos q2 * (a + b)) ^ 2 := by positivity
      have h3 : 0 ≤ m2 * l2 ^ 2 * sin q2 ^ 2 * (a + b) ^ 2 := by positivity
      linarith
  · rw [det_fin_two]
    simp only [of_apply, cons_val', cons_val_zero, cons_val_one, head_cons, empty_val',
      cons_val_fin_one]
    linear_combination (-(m2 ^ 2 * l1 ^ 2 * l2 ^ 2)) * hsc

/-! ## Energy of the swinging weight (`TimeSteppingLab::energy_of`) -/

/-- **A pendulum that obeys the simulator's equation of motion keeps its
mechanical energy.** If the angle `θ` and angular speed `ω` satisfy
`θ′ = ω` and `ω′ = −(g/l) sin θ` at all times (the acceleration
`forward_dynamics` returns for a point mass on a rod), then
`½ m l² ω² − m g l cos θ` has the same value at every time. Any change of
energy in a simulated swing is therefore error of the time-stepping rule,
which is the premise of the time-stepping lab and of the energy-conservation
test. Rust items: `multibody::Multibody::forward_dynamics`,
`multibody::Multibody::kinetic_energy`, `multibody::Multibody::potential_energy`. -/
theorem pendulum_energy_conserved (m g : ℝ) {l : ℝ} (hl : l ≠ 0) {θ ω : ℝ → ℝ}
    (hθ : ∀ t, HasDerivAt θ (ω t) t) (hω : ∀ t, HasDerivAt ω (-(g / l) * sin (θ t)) t)
    (t : ℝ) :
    m * l ^ 2 * ω t ^ 2 / 2 - m * g * l * cos (θ t)
      = m * l ^ 2 * ω 0 ^ 2 / 2 - m * g * l * cos (θ 0) := by
  set E : ℝ → ℝ := fun t => m * l ^ 2 * ω t ^ 2 / 2 - m * g * l * cos (θ t) with hE
  have hderiv : ∀ t, HasDerivAt E 0 t := by
    intro t
    have hkin := ((((hω t).pow 2).const_mul (m * l ^ 2)).div_const 2)
    have hpot := ((hθ t).cos).const_mul (m * g * l)
    have h := hkin.sub hpot
    convert h using 1
    field_simp
    ring
  have hdiff : Differentiable ℝ E := fun t => (hderiv t).differentiableAt
  have hzero : ∀ t, deriv E t = 0 := fun t => (hderiv t).deriv
  exact is_const_of_deriv_eq_zero hdiff hzero t 0

end

end Kenoma.Rigid
