/-
Facts the stress read out of a body relies on: the Cauchy stress of the
model's laws is symmetric, a fibre's normal stress lies between the principal
stresses, von Mises stress does not see the pressure, averaging cell
pressures to the nodes removes the checkerboard, and a least-squares patch
fit reproduces any field it can represent.

Rust sources: `crates/biomech/src/tissue/material.rs` (`isochoric_response`),
`crates/biomech/src/tissue/stress.rs` (`sample`, `principal`, `von_mises`,
`Recovery`). Book: `book/src/accuracy/stress.md`.
-/
import Mathlib

namespace Kenoma.Stress

open Matrix

noncomputable section

/-! ## The Cauchy stress is symmetric (`material.rs::isochoric_response`) -/

/-- The form of the first Piola–Kirchhoff stress `isochoric_response` returns:
`α F + β F (a aᵀ) + γ F⁻ᵀ`. The neo-Hookean ground substance gives
`α = μ J^(−2/3)` and a multiple of `F⁻ᵀ`; a fibre family along the reference
direction `a` adds the `F (a aᵀ)` term and another multiple of `F⁻ᵀ` (the
derivatives of `Ī₁ = J^(−2/3) tr(FᵀF)` and `Ī₄ = J^(−2/3) |F a|²`). -/
def piola (α β γ : ℝ) (a : Fin 3 → ℝ) (F : Matrix (Fin 3) (Fin 3) ℝ) :
    Matrix (Fin 3) (Fin 3) ℝ :=
  α • F + β • (F * vecMulVec a a) + γ • (F⁻¹)ᵀ

/-- **The Cauchy stress of the model's laws is symmetric.** For every
deformation gradient with non-zero determinant and every choice of the
coefficients, `P Fᵀ` is symmetric, so `σ = J⁻¹ P Fᵀ` is. The simulator
symmetrises `σ` only to remove rounding (`stress.rs::symmetric`). Rust item:
`tissue::material::isochoric_response`. -/
theorem piola_mul_transpose_symmetric (α β γ : ℝ) (a : Fin 3 → ℝ)
    (F : Matrix (Fin 3) (Fin 3) ℝ) (hF : F.det ≠ 0) :
    (piola α β γ a F * Fᵀ)ᵀ = piola α β γ a F * Fᵀ := by
  have hu : IsUnit F.det := isUnit_iff_ne_zero.mpr hF
  have hinv : (F⁻¹)ᵀ * Fᵀ = 1 := by
    rw [← transpose_mul, mul_nonsing_inv F hu, transpose_one]
  have hA : (vecMulVec a a)ᵀ = vecMulVec a a := by
    ext i j
    simp [vecMulVec, mul_comm]
  unfold piola
  rw [Matrix.add_mul, Matrix.add_mul, smul_mul, smul_mul, smul_mul, hinv]
  simp only [transpose_add, transpose_smul, transpose_mul, transpose_transpose,
    transpose_one, hA, Matrix.mul_assoc]

/-! ## A fibre's normal stress lies between the principal stresses -/

/-- **The normal stress along a fibre lies between the smallest and largest
principal stresses.** Write the symmetric stress as `σ = Q diag(λ) Qᵀ` with
`Q` orthogonal (its columns the principal directions, `λ` the principal
stresses). For a unit vector `a`, `a · σ a` is a weighted mean of the `λᵢ`
with weights `(Qᵀa)ᵢ²` that sum to 1, so it lies between the smallest and the
largest. Rust items: `tissue::stress::principal` and the quantity
`FibreNormal` of `tissue::stress::NodalStress::value`. -/
theorem fibreNormal_between (Q : Matrix (Fin 3) (Fin 3) ℝ) (hQ : Qᵀ * Q = 1)
    (l : Fin 3 → ℝ) (a : Fin 3 → ℝ) (ha : a ⬝ᵥ a = 1) (lo hi : ℝ)
    (hlo : ∀ i, lo ≤ l i) (hhi : ∀ i, l i ≤ hi) :
    lo ≤ a ⬝ᵥ ((Q * diagonal l * Qᵀ) *ᵥ a) ∧ a ⬝ᵥ ((Q * diagonal l * Qᵀ) *ᵥ a) ≤ hi := by
  -- The weights: the components of `a` along the principal directions.
  let w : Fin 3 → ℝ := fun k => ∑ i, Q i k * a i
  have hQQ : Q * Qᵀ = 1 := mul_eq_one_comm.mp hQ
  have hentry : ∀ i j, ∑ k, Q i k * Q j k = if i = j then 1 else 0 := by
    intro i j
    have := congrFun (congrFun hQQ i) j
    simpa [Matrix.mul_apply, Matrix.one_apply] using this
  -- `a · σ a = Σ λₖ wₖ²`.
  have hσ : ∀ i j, (Q * diagonal l * Qᵀ) i j = ∑ k, Q i k * l k * Q j k := by
    intro i j
    rw [Matrix.mul_apply]
    simp [Matrix.mul_diagonal]
  have hform : a ⬝ᵥ ((Q * diagonal l * Qᵀ) *ᵥ a) = ∑ k, l k * (w k * w k) := by
    simp only [dotProduct, mulVec, hσ, w, Fin.sum_univ_three]
    ring
  -- `Σ wₖ² = |a|² = 1`.
  have hsum : ∑ k, w k * w k = 1 := by
    have : ∑ k, w k * w k = ∑ i, ∑ j, a i * a j * ∑ k, Q i k * Q j k := by
      simp only [w, Fin.sum_univ_three]
      ring
    rw [this]
    simp only [hentry, mul_ite, mul_one, mul_zero, Finset.sum_ite_eq, Finset.mem_univ, if_true]
    simpa [dotProduct] using ha
  have hnn : ∀ k, 0 ≤ w k * w k := fun k => mul_self_nonneg (w k)
  rw [hform]
  constructor
  · calc lo = ∑ k, lo * (w k * w k) := by rw [← Finset.mul_sum, hsum, mul_one]
      _ ≤ ∑ k, l k * (w k * w k) :=
        Finset.sum_le_sum fun k _ => mul_le_mul_of_nonneg_right (hlo k) (hnn k)
  · calc ∑ k, l k * (w k * w k) ≤ ∑ k, hi * (w k * w k) :=
        Finset.sum_le_sum fun k _ => mul_le_mul_of_nonneg_right (hhi k) (hnn k)
      _ = hi := by rw [← Finset.mul_sum, hsum, mul_one]

/-! ## von Mises stress does not see the pressure (`stress.rs::von_mises`) -/

/-- The deviator `σ − (tr σ / 3) I`. -/
def deviator (σ : Matrix (Fin 3) (Fin 3) ℝ) : Matrix (Fin 3) (Fin 3) ℝ :=
  σ - (σ.trace / 3) • (1 : Matrix (Fin 3) (Fin 3) ℝ)

/-- von Mises stress `√(3/2 s : s)`, `s` the deviator: `von_mises`. -/
def vonMises (σ : Matrix (Fin 3) (Fin 3) ℝ) : ℝ :=
  Real.sqrt (3 / 2 * ∑ i, ∑ j, deviator σ i j * deviator σ i j)

/-- **von Mises stress ignores the pressure.** Adding any pressure `p` to every
normal stress (`σ + p I`) leaves the deviator, and with it the von Mises
stress, unchanged. In a tissue that keeps its volume most of the stress can be
pressure, so von Mises alone misses it. Rust item: `tissue::stress::von_mises`. -/
theorem vonMises_add_pressure (σ : Matrix (Fin 3) (Fin 3) ℝ) (p : ℝ) :
    vonMises (σ + p • (1 : Matrix (Fin 3) (Fin 3) ℝ)) = vonMises σ := by
  have hdev : deviator (σ + p • (1 : Matrix (Fin 3) (Fin 3) ℝ)) = deviator σ := by
    unfold deviator
    rw [trace_add, trace_smul, trace_one, Fintype.card_fin]
    ext i j
    simp only [Matrix.sub_apply, Matrix.add_apply, Matrix.smul_apply, smul_eq_mul]
    push_cast
    ring
  unfold vonMises
  rw [hdev]

/-! ## Averaging to the nodes removes the checkerboard (`stress.rs::Recovery`) -/

/-- **Averaging cell pressures to a node cancels the checkerboard.** The eight
bricks round an interior node of a regular lattice, at offsets `a, b, c ∈ {0, 1}`
from the brick `(i, j, k)`, have the checkerboard pressure `(−1)^(i+j+k+a+b+c)`
times any amplitude `q`; with equal volumes `V` their volume-weighted mean is
zero. A brick-by-brick alternation of the one-per-brick pressure is the
spurious mode of this element (`sani1981`); the average at the corners does not
show it. Rust item: `tissue::stress::Recovery` with `PressureRecovery::Average`. -/
theorem nodal_average_checkerboard (i j k : ℕ) (q V : ℝ) :
    (∑ a : Fin 2, ∑ b : Fin 2, ∑ c : Fin 2,
        V * (q * (-1 : ℝ) ^ (i + j + k + (a : ℕ) + (b : ℕ) + (c : ℕ)))) /
      (∑ _a : Fin 2, ∑ _b : Fin 2, ∑ _c : Fin 2, V) = 0 := by
  simp only [Fin.sum_univ_two, Fin.val_zero, Fin.val_one, pow_add, pow_zero, pow_one,
    add_zero]
  ring

/-! ## A least-squares patch fit reproduces what it can represent -/

/-- **Patch recovery reproduces any field in its basis.** A node's patch fit
solves the weighted least-squares problem `min Σ_g w_g (A_g c − y_g)²` for the
coefficients `c` of a polynomial whose basis values at the sample points are
the rows `A_g`; its solution is `c = (Aᵀ W A)⁻¹ Aᵀ W y`. When the data are
themselves such a polynomial, `y = A c₀`, and the points determine it
(`Aᵀ W A` invertible: enough points not all in one plane), the fit returns
`c₀` exactly. With a basis that contains `1, X, Y, Z`, a linear stress field is
recovered exactly at every node. Rust item: `tissue::stress::Recovery`
(`RecoveryMethod::Patch`). -/
theorem patch_fit_reproduces {m n : ℕ} (A : Matrix (Fin m) (Fin n) ℝ)
    (W : Matrix (Fin m) (Fin m) ℝ) (c₀ : Fin n → ℝ) (h : IsUnit (Aᵀ * W * A).det) :
    ((Aᵀ * W * A)⁻¹ * (Aᵀ * W)) *ᵥ (A *ᵥ c₀) = c₀ := by
  rw [mulVec_mulVec, Matrix.mul_assoc, nonsing_inv_mul _ h, one_mulVec]

end

end Kenoma.Stress
