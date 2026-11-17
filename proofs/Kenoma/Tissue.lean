/-
The deformable-tissue law: the isochoric neo-Hookean ground substance, the
volumetric energy, and the closed forms its benchmarks use.

Rust sources: `crates/biomech/src/tissue/material.rs` (`isochoric_response`),
`crates/biomech/src/tissue/element.rs` (`Brick::evaluate`), and the closed
forms used by `crates/biomech/tests/tissue.rs`.
-/
import Mathlib

namespace Kenoma.Tissue

open Real Matrix Filter Topology

noncomputable section

/-! ## The isochoric first invariant (`material.rs::isochoric_response`) -/

/-- `Ī₁ = J^(-2/3) tr(FᵀF)`: `scale * f.norm_squared()` in `isochoric_response`,
with `scale = j.powf(-2.0 / 3.0)`. -/
def isochoricI1 (F : Matrix (Fin 3) (Fin 3) ℝ) : ℝ := F.det ^ (-2 / 3 : ℝ) * (Fᵀ * F).trace

/-- The energy of the ground substance per unit reference volume:
`0.5 * shear_modulus * (i1_bar - 3.0)` in `isochoric_response`. -/
def neoHookeanEnergy (μ : ℝ) (F : Matrix (Fin 3) (Fin 3) ℝ) : ℝ := 0.5 * μ * (isochoricI1 F - 3.0)

/-- **The shape-changing energy does not see a uniform change of size.**
Scaling a deformation gradient with positive determinant by any `s > 0` leaves
`Ī₁`, and with it the ground-substance energy, unchanged. Volume change is
therefore charged only by the separate volumetric term, which is what lets the
element treat the two parts differently. Rust item:
`tissue::material::isochoric_response`. -/
theorem isochoricI1_scale_invariant (F : Matrix (Fin 3) (Fin 3) ℝ) (hJ : 0 < F.det) {s : ℝ}
    (hs : 0 < s) : isochoricI1 (s • F) = isochoricI1 F := by
  unfold isochoricI1
  have hdet : (s • F).det = s ^ 3 * F.det := by
    rw [det_smul, Fintype.card_fin]
  have htr : ((s • F)ᵀ * (s • F)).trace = s * s * (Fᵀ * F).trace := by
    rw [transpose_smul, Matrix.smul_mul, Matrix.mul_smul, smul_smul, trace_smul, smul_eq_mul]
  have hpow : (s ^ 3) ^ (-2 / 3 : ℝ) * (s * s) = 1 := by
    have h3 : s ^ 3 = s ^ (3 : ℝ) := by
      rw [← rpow_natCast]
      norm_num
    have hmul : (3 : ℝ) * (-2 / 3) = -2 := by norm_num
    rw [h3, ← rpow_mul hs.le, hmul, rpow_neg hs.le, rpow_two]
    field_simp
    ring
  rw [hdet, htr, mul_rpow (by positivity) hJ.le]
  linear_combination (F.det ^ (-2 / 3 : ℝ) * (Fᵀ * F).trace) * hpow

/-- **The shape-changing energy does not see a rigid rotation.** Rotating the
deformed shape (multiplying `F` on the left by a rotation `Q`) leaves `Ī₁`
unchanged, so a rigidly rotated block stores no extra energy. Rust item:
`tissue::material::isochoric_response`. -/
theorem isochoricI1_rotation_invariant (Q F : Matrix (Fin 3) (Fin 3) ℝ) (hQ : Qᵀ * Q = 1)
    (hdet : Q.det = 1) : isochoricI1 (Q * F) = isochoricI1 F := by
  unfold isochoricI1
  rw [det_mul, hdet, one_mul, transpose_mul, Matrix.mul_assoc, ← Matrix.mul_assoc Qᵀ, hQ,
    Matrix.one_mul]

/-! ## Volume-preserving uniaxial stretch (the benchmarks of `tests/tissue.rs`) -/

/-- Stretch `lam` along z with the sides drawn in by `lam^(-1/2)`. -/
def uniaxial (lam : ℝ) : Matrix (Fin 3) (Fin 3) ℝ :=
  diagonal ![lam ^ (-1 / 2 : ℝ), lam ^ (-1 / 2 : ℝ), lam]

lemma side_sq {lam : ℝ} (hlam : 0 < lam) :
    lam ^ (-1 / 2 : ℝ) * lam ^ (-1 / 2 : ℝ) = lam⁻¹ := by
  rw [← rpow_add hlam]
  have h : (-1 / 2 : ℝ) + -1 / 2 = -1 := by norm_num
  rw [h, rpow_neg_one]

/-- **A stretch `λ` with sides drawn in by `λ^(-1/2)` keeps the volume, and its
`Ī₁` is `λ² + 2/λ`.** The determinant is exactly one, so along this family the
ground-substance energy is `(μ/2)(λ² + 2/λ − 3)`. Rust items:
`tissue::material::isochoric_response` and the test
`stretched_rubber_block_matches_the_incompressible_neo_hookean_formula`. -/
theorem uniaxial_volume_preserving {lam : ℝ} (hlam : 0 < lam) :
    (uniaxial lam).det = 1 ∧ isochoricI1 (uniaxial lam) = lam ^ 2 + 2 / lam := by
  have hside := side_sq hlam
  have hdet : (uniaxial lam).det = 1 := by
    unfold uniaxial
    rw [det_diagonal, Fin.prod_univ_three]
    simp only [cons_val_zero, cons_val_one, head_cons, cons_val_two, tail_cons]
    rw [hside]
    field_simp
  refine ⟨hdet, ?_⟩
  unfold isochoricI1
  rw [hdet, one_rpow, one_mul]
  unfold uniaxial
  rw [diagonal_transpose, diagonal_mul_diagonal, trace_diagonal, Fin.sum_univ_three]
  simp only [cons_val_zero, cons_val_one, head_cons, cons_val_two, tail_cons]
  rw [hside]
  field_simp
  ring

/-- **At constant volume the sides of a stretched block draw in by exactly
`λ^(-1/2)`.** If a block is stretched by `λ` along one axis and by the same
positive factor `s` along the other two, and its volume is unchanged, then
`s = λ^(-1/2)`. This is the lateral stretch the tests compare the solver's
nearly incompressible block against. Rust item: the tests
`stretched_rubber_block_matches_the_incompressible_neo_hookean_formula` and
`a_contracting_block_shortens_and_bulges_while_keeping_its_volume`. -/
theorem lateral_stretch {s lam : ℝ} (hs : 0 < s) (hlam : 0 < lam)
    (hvol : (diagonal ![s, s, lam] : Matrix (Fin 3) (Fin 3) ℝ).det = 1) :
    s = lam ^ (-1 / 2 : ℝ) := by
  have h : s * s * lam = 1 := by
    rw [det_diagonal, Fin.prod_univ_three] at hvol
    simpa using hvol
  have hss : s * s = lam⁻¹ := eq_inv_of_mul_eq_one_left h
  have hsq : s ^ 2 = (lam ^ (-1 / 2 : ℝ)) ^ 2 := by
    rw [sq, sq, hss, side_sq hlam]
  exact (sq_eq_sq₀ hs.le (rpow_nonneg hlam.le _)).mp hsq

lemma neoHookeanEnergy_uniaxial {lam : ℝ} (hlam : 0 < lam) (μ : ℝ) :
    neoHookeanEnergy μ (uniaxial lam) = μ / 2 * (lam ^ 2 + 2 * lam⁻¹ - 3) := by
  unfold neoHookeanEnergy
  rw [(uniaxial_volume_preserving hlam).2]
  norm_num
  ring

/-- **The nominal stress of an incompressible neo-Hookean bar is
`μ(λ − λ⁻²)`.** It is the derivative, with respect to the stretch, of the
ground-substance energy along the volume-preserving stretch. This is the
closed form `area × μ(λ − λ⁻²)` the stretched-block test compares the solver's
reaction force against. Rust items: `tissue::material::isochoric_response` and
the test `stretched_rubber_block_matches_the_incompressible_neo_hookean_formula`. -/
theorem uniaxial_stress (μ : ℝ) {lam : ℝ} (hlam : 0 < lam) :
    HasDerivAt (fun x => neoHookeanEnergy μ (uniaxial x)) (μ * (lam - lam ^ (-2 : ℤ))) lam := by
  have h1 : HasDerivAt (fun x : ℝ => x ^ 2) (2 * lam) lam := by
    simpa using hasDerivAt_pow 2 lam
  have h2 : HasDerivAt (fun x : ℝ => 2 * x⁻¹) (2 * -(lam ^ 2)⁻¹) lam :=
    (hasDerivAt_inv hlam.ne').const_mul 2
  have hsmooth : HasDerivAt (fun x : ℝ => μ / 2 * (x ^ 2 + 2 * x⁻¹ - 3))
      (μ / 2 * (2 * lam + 2 * -(lam ^ 2)⁻¹)) lam :=
    ((h1.add h2).sub_const 3).const_mul (μ / 2)
  have hz : lam ^ (-2 : ℤ) = (lam ^ 2)⁻¹ := by
    rw [_root_.zpow_neg, zpow_ofNat]
  have hval : μ * (lam - lam ^ (-2 : ℤ)) = μ / 2 * (2 * lam + 2 * -(lam ^ 2)⁻¹) := by
    rw [hz]
    ring
  rw [hval]
  refine hsmooth.congr_of_eventuallyEq ?_
  filter_upwards [eventually_gt_nhds hlam] with x hx
  exact neoHookeanEnergy_uniaxial hx μ

/-- **The unstretched shape is the minimum of the ground-substance energy
along the volume-preserving stretch.** The energy is zero at `λ = 1`, never
negative for a non-negative shear modulus, and for a positive shear modulus
zero only at `λ = 1`. Rust item: `tissue::material::isochoric_response`. -/
theorem uniaxial_energy_minimum {μ lam : ℝ} (hμ : 0 ≤ μ) (hlam : 0 < lam) :
    neoHookeanEnergy μ (uniaxial 1) = 0 ∧ 0 ≤ neoHookeanEnergy μ (uniaxial lam) ∧
      (0 < μ → neoHookeanEnergy μ (uniaxial lam) = 0 → lam = 1) := by
  have hform : lam ^ 2 + 2 * lam⁻¹ - 3 = (lam - 1) ^ 2 * (lam + 2) / lam := by
    field_simp
    ring
  have hnn : 0 ≤ (lam - 1) ^ 2 * (lam + 2) / lam := by positivity
  refine ⟨?_, ?_, ?_⟩
  · rw [neoHookeanEnergy_uniaxial one_pos]
    norm_num
  · rw [neoHookeanEnergy_uniaxial hlam, hform]
    positivity
  · intro hμpos hzero
    rw [neoHookeanEnergy_uniaxial hlam, hform] at hzero
    have hfac : (lam - 1) ^ 2 * (lam + 2) / lam = 0 := by
      rcases mul_eq_zero.mp hzero with h | h
      · linarith
      · exact h
    have hnum : (lam - 1) ^ 2 * (lam + 2) = 0 := by
      rcases div_eq_zero_iff.mp hfac with h | h
      · exact h
      · exact absurd h hlam.ne'
    have hsq : (lam - 1) ^ 2 = 0 := by
      rcases mul_eq_zero.mp hnum with h | h
      · exact h
      · linarith
    have := pow_eq_zero_iff (two_ne_zero) |>.mp hsq
    linarith

/-- The energy per unit reference volume of the linear test fibre of
`tests/tissue.rs` (`LinearFibre::response`) at fibre stretch `lam`. -/
def linearFibreEnergy (modulus activeStress activation lam : ℝ) : ℝ :=
  0.5 * modulus * (lam - 1.0) * (lam - 1.0) + activation * activeStress * (lam - 1.0)

/-- **The axial nominal stress of a uniform incompressible block with linear
fibres along the stretch is `μ(λ − λ⁻²) + E_f(λ − 1) + a·σ`.** It is the
derivative of the block's total energy (ground substance plus fibres) along
the volume-preserving stretch. At rest length (`λ = 1`) it reduces to `a·σ`,
so a block held isometrically pulls with `area × activation × stress`. These
are the closed forms of the isometric and contracting-block tests. Rust items:
the tests `active_fibres_held_at_rest_length_pull_with_area_times_active_stress`
and `a_contracting_block_shortens_and_bulges_while_keeping_its_volume`. -/
theorem uniaxial_total_stress (μ modulus activeStress activation : ℝ) {lam : ℝ}
    (hlam : 0 < lam) :
    HasDerivAt
        (fun x => neoHookeanEnergy μ (uniaxial x)
          + linearFibreEnergy modulus activeStress activation x)
        (μ * (lam - lam ^ (-2 : ℤ)) + modulus * (lam - 1) + activation * activeStress) lam ∧
      μ * ((1 : ℝ) - 1 ^ (-2 : ℤ)) + modulus * (1 - 1) + activation * activeStress
        = activation * activeStress := by
  constructor
  · have hsub : HasDerivAt (fun x : ℝ => x - 1.0) 1 lam := (hasDerivAt_id lam).sub_const 1.0
    have hfibre : HasDerivAt (linearFibreEnergy modulus activeStress activation)
        (modulus * (lam - 1) + activation * activeStress) lam := by
      have h := (((hsub.const_mul (0.5 * modulus)).mul hsub).add
        (hsub.const_mul (activation * activeStress)))
      convert h using 1
      norm_num
      ring
    have h := (uniaxial_stress μ hlam).add hfibre
    convert h using 1
    ring
  · simp

/-! ## The volumetric energy (`element.rs::Brick::evaluate`) -/

/-- **The pressure and curvature the element uses are the first and second
derivatives of the volumetric energy.** For `U(θ) = (κ/2)(ln θ)²` and a
positive volume ratio `θ`, `U′(θ) = κ ln θ / θ` (the code's `pressure`) and
`U″(θ) = κ(1 − ln θ)/θ²` (the code's `curvature`). Rust item:
`tissue::element::Brick::evaluate`. -/
theorem volumetric_derivatives (κ : ℝ) {θ : ℝ} (hθ : 0 < θ) :
    HasDerivAt (fun θ => 0.5 * κ * log θ * log θ) (κ * log θ / θ) θ ∧
      HasDerivAt (fun θ => κ * log θ / θ) (κ * (1 - log θ) / (θ * θ)) θ := by
  have hlog := hasDerivAt_log hθ.ne'
  constructor
  · have h := (hlog.const_mul (0.5 * κ)).mul hlog
    convert h using 1
    norm_num
    field_simp
    ring
  · have h := (hlog.const_mul κ).div (hasDerivAt_id θ) hθ.ne'
    convert h using 1
    simp only [id]
    field_simp
    ring

/-! ## Derivative of the determinant (`material.rs::isochoric`, `element.rs`) -/

/-- `F` with `t` added to its `(i, j)` entry. -/
def perturbEntry {n : Type*} [DecidableEq n] (F : Matrix n n ℝ) (i j : n) (t : ℝ) :
    Matrix n n ℝ :=
  F.updateRow i (F i + t • (Pi.single j 1 : n → ℝ))

lemma perturbEntry_apply {n : Type*} [DecidableEq n] (F : Matrix n n ℝ) (i j : n) (t : ℝ)
    (a b : n) : perturbEntry F i j t a b = F a b + if a = i ∧ b = j then t else 0 := by
  unfold perturbEntry
  by_cases ha : a = i
  · subst ha
    by_cases hb : b = j
    · subst hb
      simp [updateRow_self]
    · simp [updateRow_self, hb, Pi.single_apply]
  · simp [updateRow_ne ha, ha]

lemma perturbEntry_zero {n : Type*} [DecidableEq n] (F : Matrix n n ℝ) (i j : n) :
    perturbEntry F i j 0 = F := by
  unfold perturbEntry
  rw [zero_smul, add_zero, updateRow_eq_self]

/-- **The determinant changes with one entry of `F` at the rate
`J · (F⁻¹)ⱼᵢ`.** That is the `(i, j)` entry of `J F⁻ᵀ`, the gradient of the
volume ratio that `isochoric` uses for the `−(2/3) φ F⁻ᵀ` term of the stress
and that `Brick::evaluate` uses for `volume_force`. Holds for any size of
square matrix with non-zero determinant. Rust items:
`tissue::material::isochoric`, `tissue::element::Brick::evaluate`. -/
theorem det_derivative_entry {n : Type*} [Fintype n] [DecidableEq n] (F : Matrix n n ℝ)
    (hJ : F.det ≠ 0) (i j : n) :
    HasDerivAt (fun t => (perturbEntry F i j t).det) (F.det * F⁻¹ j i) 0 := by
  have hdet : ∀ t : ℝ, (perturbEntry F i j t).det = F.det + t * F.adjugate j i := by
    intro t
    unfold perturbEntry
    rw [det_updateRow_add, updateRow_eq_self, det_updateRow_smul, adjugate_apply]
  have hadj : F.det * F⁻¹ j i = F.adjugate j i := by
    rw [inv_def, Matrix.smul_apply, Ring.inverse_eq_inv', smul_eq_mul, mul_inv_cancel_left₀ hJ]
  have hfun : (fun t => (perturbEntry F i j t).det) = fun t => F.det + t * F.adjugate j i :=
    funext hdet
  rw [hfun, hadj]
  simpa using ((hasDerivAt_id (0 : ℝ)).mul_const (F.adjugate j i)).const_add F.det

lemma trace_perturbEntry (F : Matrix (Fin 3) (Fin 3) ℝ) (i j : Fin 3) (t : ℝ) :
    ((perturbEntry F i j t)ᵀ * perturbEntry F i j t).trace
      = (Fᵀ * F).trace + 2 * t * F i j + t ^ 2 := by
  simp only [Matrix.trace, Matrix.diag, Matrix.mul_apply, Matrix.transpose_apply,
    Fin.sum_univ_three, perturbEntry_apply]
  fin_cases i <;> fin_cases j <;> simp <;> ring

/-- **The ground-substance stress is the derivative of the ground-substance
energy, entry by entry.** For a deformation gradient with positive
determinant, the energy `(μ/2)(Ī₁ − 3)` changes with the `(i, j)` entry of `F`
at the rate `(μ/2)·(J^(-2/3)·2Fᵢⱼ − (2/3)·Ī₁·(F⁻¹)ⱼᵢ)`, which is the `(i, j)`
entry of the first Piola–Kirchhoff stress `isochoric_response` returns when no
fibres are present (`grad1 * (0.5 * shear_modulus)`). The Newton solver relies
on the stress being exactly this gradient. Rust items:
`tissue::material::isochoric`, `tissue::material::isochoric_response`. -/
theorem neoHookean_stress_entry (F : Matrix (Fin 3) (Fin 3) ℝ) (hJ : 0 < F.det) (μ : ℝ)
    (i j : Fin 3) :
    HasDerivAt (fun t => neoHookeanEnergy μ (perturbEntry F i j t))
      (0.5 * μ * (F.det ^ (-2 / 3 : ℝ) * (2 * F i j) - 2 / 3 * isochoricI1 F * F⁻¹ j i)) 0 := by
  have hdet := det_derivative_entry F hJ.ne' i j
  have h0 : (perturbEntry F i j 0).det = F.det := by rw [perturbEntry_zero]
  have hpow := hdet.rpow_const (p := (-2 / 3 : ℝ)) (Or.inl (by rw [h0]; exact hJ.ne'))
  have htr : HasDerivAt (fun t => ((perturbEntry F i j t)ᵀ * perturbEntry F i j t).trace)
      (2 * F i j) 0 := by
    have hfun : (fun t => ((perturbEntry F i j t)ᵀ * perturbEntry F i j t).trace)
        = fun t => (Fᵀ * F).trace + 2 * t * F i j + t ^ 2 := funext (trace_perturbEntry F i j)
    rw [hfun]
    have h := ((((hasDerivAt_id (0 : ℝ)).const_mul 2).mul_const (F i j)).const_add
      (Fᵀ * F).trace).add (hasDerivAt_pow 2 (0 : ℝ))
    simpa [add_assoc] using h
  have h := ((hpow.mul htr).sub_const 3.0).const_mul (0.5 * μ)
  have hfun : (fun t => neoHookeanEnergy μ (perturbEntry F i j t))
      = fun t => 0.5 * μ * ((perturbEntry F i j t).det ^ (-2 / 3 : ℝ)
          * ((perturbEntry F i j t)ᵀ * perturbEntry F i j t).trace - 3.0) := by
    funext t
    rfl
  rw [hfun]
  convert h using 1
  rw [h0, perturbEntry_zero, rpow_sub_one hJ.ne']
  unfold isochoricI1
  field_simp
  ring

/-! ## The viscous damping (`viscosity.rs`) -/

/-- **The Kelvin–Voigt bracket is never negative.** For a symmetric 3 × 3
matrix `M` with diagonal `a b c` and off-diagonal `d e f`,
`tr(M²) − (tr M)²/3 = |dev M|² ≥ 0`. With `M = A^½ Z A^½` this is the bracket
of the step's dissipation potential, so the potential, and the power the
viscous stress dissipates at the step's rate, are never negative. Rust item:
`tissue::viscosity::brick_response` (the energy `c (tr(Y Y) − tr(Y)²/3)`). -/
theorem voigt_bracket_nonneg (a b c d e f : ℝ) :
    0 ≤ (a ^ 2 + b ^ 2 + c ^ 2 + 2 * (d ^ 2 + e ^ 2 + f ^ 2)) - (a + b + c) ^ 2 / 3 := by
  nlinarith [sq_nonneg (a - b), sq_nonneg (b - c), sq_nonneg (a - c),
    sq_nonneg d, sq_nonneg e, sq_nonneg f]

/-- **Green strain is blind to a rigid rotation:** `(QF)ᵀ(QF) = FᵀF` when
`QᵀQ = 1`. A step that turns the tissue rigidly leaves `E`, and so the
viscous term's `ΔE`, potential and force, unchanged: rigid motion of any size
is not damped. Rust item: `tissue::viscosity::Voigt` (through
`brick_response`, which sees the positions only through `FᵀF`). -/
theorem green_rigid {n : ℕ} (Q F : Matrix (Fin n) (Fin n) ℝ) (hQ : Qᵀ * Q = 1) :
    (Q * F)ᵀ * (Q * F) = Fᵀ * F := by
  rw [Matrix.transpose_mul, Matrix.mul_assoc, ← Matrix.mul_assoc Qᵀ, hQ, Matrix.one_mul]

/-- **A decay per period gives the damping ratio.** A single mode with damping
ratio `0 ≤ ζ < 1` keeps `e^(−δ)` of its amplitude each period, with the
logarithmic decrement `δ = 2πζ/√(1 − ζ²)`; and `δ/√(4π² + δ²)` returns
exactly `ζ`. So a measured decay and a damping ratio are one quantity, which
is how the book compares the model's wobble with measured ones (chapter
"Tissue that loses energy"). Rust item:
`tissue::viscosity::damping_ratio_of_decrement`. -/
theorem decrement_damping_ratio {ζ : ℝ} (h0 : 0 ≤ ζ) (h1 : ζ < 1) :
    (2 * π * ζ / Real.sqrt (1 - ζ ^ 2)) /
        Real.sqrt (4 * π ^ 2 + (2 * π * ζ / Real.sqrt (1 - ζ ^ 2)) ^ 2) = ζ := by
  have hpos : 0 < 1 - ζ ^ 2 := by nlinarith
  have hs0 : 0 < Real.sqrt (1 - ζ ^ 2) := Real.sqrt_pos.mpr hpos
  have hss : Real.sqrt (1 - ζ ^ 2) ^ 2 = 1 - ζ ^ 2 := Real.sq_sqrt hpos.le
  have hpi : 0 < π := Real.pi_pos
  have key : 4 * π ^ 2 + (2 * π * ζ / Real.sqrt (1 - ζ ^ 2)) ^ 2
      = (2 * π / Real.sqrt (1 - ζ ^ 2)) ^ 2 := by
    rw [div_pow, div_pow, hss]
    field_simp
    ring
  rw [key, Real.sqrt_sq (by positivity)]
  field_simp

end

end Kenoma.Tissue
