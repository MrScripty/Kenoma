/-
Shapes from numbers: the area of a cross-section written as a Fourier series,
Cavalieri's rule for volume, fibres pushed forward through a parametrisation,
the Bernstein test for a brick's Jacobian, and the discrete maximum principle
for a potential whose equations have non-negative weights.

Rust sources: `crates/biomech/src/shape/fourier.rs` (`FourierSection::area`),
`crates/biomech/src/shape/sweep.rs` (`Slices::midpoint_volume`),
`crates/biomech/src/shape/map.rs` (`push_forward`),
`crates/biomech/src/shape/hex.rs` (`bernstein_coefficients`, `quality`) and
`crates/biomech/src/tissue/fibre_field.rs` (`FibreField::solve`).
Book chapters: `shapes/swept-sections.md`, `shapes/muscle-coordinates.md`,
`shapes/conforming-meshes.md`.
-/
import Mathlib

open MeasureTheory Real Finset

namespace Kenoma.Shape

noncomputable section

/-! ## The area of a Fourier section (`shape/fourier.rs::FourierSection::area`) -/

/-- Over a whole turn, `cos (m θ)` integrates to `2π` for `m = 0` and to zero
for every other whole number `m`. -/
lemma integral_cos_int (m : ℤ) :
    ∫ x in (0 : ℝ)..2 * π, cos (m * x) = if m = 0 then 2 * π else 0 := by
  split_ifs with hm
  · subst hm; simp
  · have hm' : (m : ℝ) ≠ 0 := by exact_mod_cast hm
    rw [intervalIntegral.integral_comp_mul_left (fun x => cos x) hm', integral_cos]
    have : (m : ℝ) * (2 * π) = ((2 * m : ℤ) : ℝ) * π := by push_cast; ring
    rw [this, Real.sin_int_mul_pi]
    simp

/-- Over a whole turn, `sin (m θ)` integrates to zero for every whole number. -/
lemma integral_sin_int (m : ℤ) : ∫ x in (0 : ℝ)..2 * π, sin (m * x) = 0 := by
  by_cases hm : m = 0
  · subst hm; simp
  · have hm' : (m : ℝ) ≠ 0 := by exact_mod_cast hm
    rw [intervalIntegral.integral_comp_mul_left (fun x => sin x) hm', integral_sin]
    rw [Real.cos_int_mul_two_pi, mul_zero, Real.cos_zero]
    simp

lemma cos_mul_cos' (p q x : ℝ) :
    cos (p * x) * cos (q * x) = (cos ((p - q) * x) + cos ((p + q) * x)) / 2 := by
  rw [show (p - q) * x = p * x - q * x by ring, show (p + q) * x = p * x + q * x by ring,
    cos_sub, cos_add]
  ring

lemma sin_mul_sin' (p q x : ℝ) :
    sin (p * x) * sin (q * x) = (cos ((p - q) * x) - cos ((p + q) * x)) / 2 := by
  rw [show (p - q) * x = p * x - q * x by ring, show (p + q) * x = p * x + q * x by ring,
    cos_sub, cos_add]
  ring

lemma sin_mul_cos' (p q x : ℝ) :
    sin (p * x) * cos (q * x) = (sin ((p + q) * x) + sin ((p - q) * x)) / 2 := by
  rw [show (p - q) * x = p * x - q * x by ring, show (p + q) * x = p * x + q * x by ring,
    sin_sub, sin_add]
  ring

lemma cont_cos (c : ℝ) : Continuous fun x : ℝ => cos (c * x) := by fun_prop
lemma cont_sin (c : ℝ) : Continuous fun x : ℝ => sin (c * x) := by fun_prop

/-- One harmonic of order `k + 1`: `a cos((k+1)θ) + b sin((k+1)θ)`. -/
def harmonic (a b : ℝ) (k : ℕ) (x : ℝ) : ℝ :=
  a * cos (((k : ℝ) + 1) * x) + b * sin (((k : ℝ) + 1) * x)

lemma cont_harmonic (a b : ℝ) (k : ℕ) : Continuous (harmonic a b k) := by
  unfold harmonic; fun_prop

lemma integral_harmonic (a b : ℝ) (k : ℕ) : ∫ x in (0 : ℝ)..2 * π, harmonic a b k x = 0 := by
  unfold harmonic
  rw [intervalIntegral.integral_add ((continuous_const.mul (cont_cos _)).intervalIntegrable _ _)
      ((continuous_const.mul (cont_sin _)).intervalIntegrable _ _),
    intervalIntegral.integral_const_mul, intervalIntegral.integral_const_mul]
  have hc := integral_cos_int ((k : ℤ) + 1)
  have hs := integral_sin_int ((k : ℤ) + 1)
  push_cast at hc hs
  rw [hc, hs, if_neg (by omega)]
  simp

/-- Two harmonics are orthogonal over a whole turn unless they are of one
order, when the integral of their product is `π (a a' + b b')`. -/
lemma integral_harmonic_mul (a b a' b' : ℝ) (j k : ℕ) :
    ∫ x in (0 : ℝ)..2 * π, harmonic a b j x * harmonic a' b' k x
      = if j = k then π * (a * a' + b * b') else 0 := by
  set p : ℝ := (j : ℝ) + 1
  set q : ℝ := (k : ℝ) + 1
  have expand : ∀ x, harmonic a b j x * harmonic a' b' k x =
      a * a' * ((cos ((p - q) * x) + cos ((p + q) * x)) / 2)
      + a * b' * ((sin ((q + p) * x) + sin ((q - p) * x)) / 2)
      + b * a' * ((sin ((p + q) * x) + sin ((p - q) * x)) / 2)
      + b * b' * ((cos ((p - q) * x) - cos ((p + q) * x)) / 2) := by
    intro x
    unfold harmonic
    rw [← cos_mul_cos', ← sin_mul_cos' q p, ← sin_mul_cos', ← sin_mul_sin']
    ring
  simp_rw [expand]
  have hpq : p - q = ((j : ℤ) - k : ℤ) := by simp only [p, q]; push_cast; ring
  have hqp : q - p = ((k : ℤ) - j : ℤ) := by simp only [p, q]; push_cast; ring
  have hsum : p + q = ((j : ℤ) + k + 2 : ℤ) := by simp only [p, q]; push_cast; ring
  have hsum' : q + p = ((j : ℤ) + k + 2 : ℤ) := by simp only [p, q]; push_cast; ring
  have Ic : ∀ m : ℤ, ∫ x in (0 : ℝ)..2 * π, cos ((m : ℝ) * x) / 2
      = (if m = 0 then 2 * π else 0) / 2 := by
    intro m; rw [intervalIntegral.integral_div, integral_cos_int]
  have Is : ∀ m : ℤ, ∫ x in (0 : ℝ)..2 * π, sin ((m : ℝ) * x) / 2 = 0 := by
    intro m; rw [intervalIntegral.integral_div, integral_sin_int]; simp
  have term : ∀ (c : ℝ) (f g : ℝ → ℝ), Continuous f → Continuous g →
      ∫ x in (0 : ℝ)..2 * π, c * ((f x + g x) / 2)
        = c * ((∫ x in (0 : ℝ)..2 * π, f x / 2) + ∫ x in (0 : ℝ)..2 * π, g x / 2) := by
    intro c f g hf hg
    rw [intervalIntegral.integral_const_mul, ← intervalIntegral.integral_add
      ((hf.div_const 2).intervalIntegrable _ _) ((hg.div_const 2).intervalIntegrable _ _)]
    congr 1; congr 1; ext x; ring
  have term' : ∀ (c : ℝ) (f g : ℝ → ℝ), Continuous f → Continuous g →
      ∫ x in (0 : ℝ)..2 * π, c * ((f x - g x) / 2)
        = c * ((∫ x in (0 : ℝ)..2 * π, f x / 2) - ∫ x in (0 : ℝ)..2 * π, g x / 2) := by
    intro c f g hf hg
    rw [intervalIntegral.integral_const_mul, ← intervalIntegral.integral_sub
      ((hf.div_const 2).intervalIntegrable _ _) ((hg.div_const 2).intervalIntegrable _ _)]
    congr 1; congr 1; ext x; ring
  have c1 : Continuous fun x => a * a' * ((cos ((p - q) * x) + cos ((p + q) * x)) / 2) := by
    fun_prop
  have c2 : Continuous fun x => a * b' * ((sin ((q + p) * x) + sin ((q - p) * x)) / 2) := by
    fun_prop
  have c3 : Continuous fun x => b * a' * ((sin ((p + q) * x) + sin ((p - q) * x)) / 2) := by
    fun_prop
  have c4 : Continuous fun x => b * b' * ((cos ((p - q) * x) - cos ((p + q) * x)) / 2) := by
    fun_prop
  rw [intervalIntegral.integral_add (((c1.add c2).add c3).intervalIntegrable _ _)
      (c4.intervalIntegrable _ _),
    intervalIntegral.integral_add ((c1.add c2).intervalIntegrable _ _) (c3.intervalIntegrable _ _),
    intervalIntegral.integral_add (c1.intervalIntegrable _ _) (c2.intervalIntegrable _ _),
    term _ _ _ (cont_cos _) (cont_cos _), term _ _ _ (cont_sin _) (cont_sin _),
    term _ _ _ (cont_sin _) (cont_sin _), term' _ _ _ (cont_cos _) (cont_cos _)]
  rw [hpq, hqp, hsum, hsum']
  simp only [Ic, Is]
  have h2 : ((j : ℤ) + k + 2) ≠ 0 := by omega
  rw [if_neg h2]
  by_cases hjk : j = k
  · subst hjk
    simp
    ring
  · have h1 : ((j : ℤ) - k) ≠ 0 := by omega
    rw [if_neg h1, if_neg hjk]
    ring

/-- The radius `r(θ) = a₀ + Σₖ (aₖ cos (k+1)θ + bₖ sin (k+1)θ)` of a section
with `K` harmonics. -/
def radius (a₀ : ℝ) (a b : ℕ → ℝ) (K : ℕ) (x : ℝ) : ℝ :=
  a₀ + ∑ k ∈ range K, harmonic (a k) (b k) k x

/-- **The area of a Fourier section**: `½∫₀^{2π} r(θ)² dθ = π a₀² + (π/2) Σ (aₖ² + bₖ²)`.
The area a radius `r(θ) > 0` encloses about its centre is `½∫ r² dθ`, so this is
the closed form `FourierSection::area` uses. Rust item:
`biomech::shape::fourier::FourierSection::area`. -/
theorem fourier_section_area (a₀ : ℝ) (a b : ℕ → ℝ) (K : ℕ) :
    (1 / 2) * ∫ x in (0 : ℝ)..2 * π, radius a₀ a b K x ^ 2
      = π * a₀ ^ 2 + π / 2 * ∑ k ∈ range K, (a k ^ 2 + b k ^ 2) := by
  set S : ℝ → ℝ := fun x => ∑ k ∈ range K, harmonic (a k) (b k) k x with hS
  have cS : Continuous S := continuous_finset_sum _ fun k _ => cont_harmonic _ _ k
  have sq : ∀ x, radius a₀ a b K x ^ 2 = a₀ ^ 2 + 2 * a₀ * S x + S x * S x := by
    intro x; simp only [radius, hS]; ring
  simp_rw [sq]
  have i1 : ∫ x in (0 : ℝ)..2 * π, S x = 0 := by
    simp only [hS]
    rw [intervalIntegral.integral_finset_sum fun k _ => (cont_harmonic _ _ k).intervalIntegrable _ _]
    exact Finset.sum_eq_zero fun k _ => integral_harmonic _ _ k
  have i2 : ∫ x in (0 : ℝ)..2 * π, S x * S x = π * ∑ k ∈ range K, (a k ^ 2 + b k ^ 2) := by
    simp only [hS, Finset.sum_mul_sum]
    rw [intervalIntegral.integral_finset_sum fun j _ =>
      (continuous_finset_sum _ fun k _ =>
        (cont_harmonic _ _ j).mul (cont_harmonic _ _ k)).intervalIntegrable _ _]
    simp_rw [intervalIntegral.integral_finset_sum fun k _ =>
      ((cont_harmonic _ _ _).mul (cont_harmonic _ _ k)).intervalIntegrable _ _,
      integral_harmonic_mul]
    rw [Finset.mul_sum]
    refine Finset.sum_congr rfl fun j hj => ?_
    rw [Finset.sum_ite_eq]
    simp only [hj, if_true]
    ring
  rw [intervalIntegral.integral_add ((continuous_const.add (continuous_const.mul cS)).intervalIntegrable _ _)
      ((cS.mul cS).intervalIntegrable _ _),
    intervalIntegral.integral_add (continuous_const.intervalIntegrable _ _)
      ((continuous_const.mul cS).intervalIntegrable _ _),
    intervalIntegral.integral_const_mul, i1, i2]
  simp
  ring

/-! ## Cavalieri's rule (`shape/sweep.rs::Slices::midpoint_volume`) -/

/-- **Cavalieri's rule**: the volume of a (measurable) body in space is the
integral along an axis of the areas of its sections square to that axis. The
body is a set of points `(s, (y, z))`, with `s` along the axis; the section at
`s` is the set of `(y, z)` with `(s, (y, z))` in the body. `Slices::midpoint_volume`
and `SweptShape::midpoint_volume` approximate the integral by the midpoint rule
on slabs of equal thickness. Rust item: `biomech::shape::sweep::Slices::midpoint_volume`. -/
theorem cavalieri_volume (S : Set (ℝ × (ℝ × ℝ))) (hS : MeasurableSet S) :
    volume S = ∫⁻ s, volume (Prod.mk s ⁻¹' S) := by
  rw [Measure.volume_eq_prod, Measure.prod_apply hS]

/-! ## Fibres pushed forward (`shape/map.rs::push_forward`) -/

/-- **A fibre pushed forward through a map that does not squash is never
zero**: if `det J ≠ 0` and `t ≠ 0`, then `J t ≠ 0`, so the fibre direction
`J t / |J t|` is defined. Rust item: `biomech::shape::map::push_forward`. -/
theorem push_forward_nonzero (J : Matrix (Fin 3) (Fin 3) ℝ) (hJ : J.det ≠ 0)
    (t : Fin 3 → ℝ) (ht : t ≠ 0) : J.mulVec t ≠ 0 := fun h =>
  ht (Matrix.eq_zero_of_mulVec_eq_zero hJ h)

/-- **A template along a face of the cube gives fibres along that face's
image**: if `t` has no component along `w`, then `J t` is the combination
`t₀ J e_u + t₁ J e_v` of the two edges of the face `w = constant` as the map
carries them, so it lies in the plane that touches that face's image. Rust
item: `biomech::shape::map::push_forward`. -/
theorem push_forward_tangent (J : Matrix (Fin 3) (Fin 3) ℝ) (t : Fin 3 → ℝ) (h : t 2 = 0) :
    J.mulVec t = t 0 • (fun i => J i 0) + t 1 • (fun i => J i 1) := by
  ext i
  simp [Matrix.mulVec, dotProduct, Fin.sum_univ_three, h]
  ring

/-! ## The Bernstein test for a brick (`shape/hex.rs::bernstein_coefficients`) -/

/-- The three quadratic Bernstein weights `(1 − t)²`, `2t(1 − t)`, `t²`. -/
def bern : Fin 3 → ℝ → ℝ
  | 0, t => (1 - t) ^ 2
  | 1, t => 2 * t * (1 - t)
  | 2, t => t ^ 2

lemma bern_nonneg (i : Fin 3) {t : ℝ} (h0 : 0 ≤ t) (h1 : t ≤ 1) : 0 ≤ bern i t := by
  fin_cases i <;> simp [bern] <;> nlinarith

/-- A weighted sum with weights that are never negative and sum to one, of
values that are all positive, is positive. -/
lemma weighted_pos {ι : Type*} (s : Finset ι) (w c : ι → ℝ) (hw : ∀ i ∈ s, 0 ≤ w i)
    (hs : ∑ i ∈ s, w i = 1) (hc : ∀ i ∈ s, 0 < c i) : 0 < ∑ i ∈ s, w i * c i := by
  have hnonneg : ∀ i ∈ s, 0 ≤ w i * c i := fun i hi => mul_nonneg (hw i hi) (hc i hi).le
  rcases (Finset.sum_nonneg hnonneg).lt_or_eq with h | h
  · exact h
  · exfalso
    have hzero := (Finset.sum_eq_zero_iff_of_nonneg hnonneg).mp h.symm
    have : ∑ i ∈ s, w i = 0 := Finset.sum_eq_zero fun i hi => by
      have := hzero i hi
      rcases mul_eq_zero.mp this with h' | h'
      · exact h'
      · exact absurd h' (hc i hi).ne'
    linarith

/-- **Positive Bernstein coefficients mean a positive Jacobian throughout the
brick.** The Jacobian determinant of a trilinear brick is a polynomial of
degree at most two in each coordinate of the unit cube; written in the
tensor-product quadratic Bernstein basis with coefficients `b`, it is
`Σ b_{ijk} Bᵢ(u) Bⱼ(v) Bₖ(w)`. If all 27 coefficients are positive it is
positive at every point of the cube. (Positive values at the eight corners
alone do not suffice: see `CORNERS_POSITIVE_INSIDE_NEGATIVE`.) Rust item:
`biomech::shape::hex::bernstein_coefficients`. -/
theorem bernstein_positive (b : Fin 3 × Fin 3 × Fin 3 → ℝ) (hb : ∀ p, 0 < b p)
    {u v w : ℝ} (hu0 : 0 ≤ u) (hu1 : u ≤ 1) (hv0 : 0 ≤ v) (hv1 : v ≤ 1)
    (hw0 : 0 ≤ w) (hw1 : w ≤ 1) :
    0 < ∑ p : Fin 3 × Fin 3 × Fin 3, (bern p.1 u * bern p.2.1 v * bern p.2.2 w) * b p := by
  apply weighted_pos
  · intro p _
    exact mul_nonneg (mul_nonneg (bern_nonneg _ hu0 hu1) (bern_nonneg _ hv0 hv1))
      (bern_nonneg _ hw0 hw1)
  · simp [Fintype.sum_prod_type, Fin.sum_univ_three, bern]
    ring
  · intro p _; exact hb p

/-! ## The discrete maximum principle (`tissue/fibre_field.rs::FibreField::solve`) -/

/-- If each interior node's value is a weighted mean of all the values, with
weights that are never negative and sum to one, and every set of interior
nodes has a positive weight to some node outside it (the graph reaches the
boundary), then no value exceeds the largest boundary bound `c`. -/
lemma max_principle {n : ℕ} (w : Fin n → Fin n → ℝ) (u : Fin n → ℝ)
    (interior : Finset (Fin n)) (hw : ∀ i j, 0 ≤ w i j)
    (hone : ∀ i ∈ interior, ∑ j, w i j = 1)
    (hmean : ∀ i ∈ interior, u i = ∑ j, w i j * u j)
    (hreach : ∀ S ⊆ interior, S.Nonempty → ∃ i ∈ S, ∃ j ∉ S, 0 < w i j)
    (c : ℝ) (hb : ∀ i ∉ interior, u i ≤ c) : ∀ i, u i ≤ c := by
  by_contra hcon
  push_neg at hcon
  obtain ⟨i₀, hi₀⟩ := hcon
  have hne : (Finset.univ : Finset (Fin n)).Nonempty := ⟨i₀, Finset.mem_univ _⟩
  obtain ⟨m, -, hm⟩ := Finset.exists_max_image Finset.univ u hne
  have hM : c < u m := lt_of_lt_of_le hi₀ (hm i₀ (Finset.mem_univ _))
  set S := Finset.univ.filter fun i => u i = u m
  have hSsub : S ⊆ interior := by
    intro i hi
    by_contra hni
    have := hb i hni
    simp [S] at hi
    linarith
  have hSne : S.Nonempty := ⟨m, by simp [S]⟩
  obtain ⟨i, hiS, j, hjS, hpos⟩ := hreach S hSsub hSne
  have hui : u i = u m := by simpa [S] using hiS
  have huj : u j < u m := by
    have hle := hm j (Finset.mem_univ _)
    have hne' : u j ≠ u m := by simpa [S] using hjS
    exact lt_of_le_of_ne hle hne'
  have hlt : ∑ k, w i k * u k < ∑ k, w i k * u m := by
    apply Finset.sum_lt_sum
    · intro k _
      exact mul_le_mul_of_nonneg_left (hm k (Finset.mem_univ _)) (hw i k)
    · exact ⟨j, Finset.mem_univ _, mul_lt_mul_of_pos_left huj hpos⟩
  rw [← Finset.sum_mul, hone i (hSsub hiS), one_mul, ← hmean i (hSsub hiS)] at hlt
  linarith

/-- **The discrete maximum principle**: for a potential whose interior
equations make each value a weighted mean of the others with weights that are
never negative (an M-matrix discretisation of Laplace's equation), and whose
interior is joined to the boundary, every value lies between the smallest and
the largest boundary value: 0 and 1 for the fibre potential. Rust item:
`biomech::tissue::fibre_field::FibreField::solve`, whose isotropic trilinear
weights are of this kind (each cube couples a corner to the others with
`0` or `−1/12`); the field that conducts more along a direction
(`FibreField::solve_along`) has some positive couplings for any ratio above 1
and is not covered. -/
theorem potential_between_boundary_values {n : ℕ} (w : Fin n → Fin n → ℝ) (u : Fin n → ℝ)
    (interior : Finset (Fin n)) (hw : ∀ i j, 0 ≤ w i j)
    (hone : ∀ i ∈ interior, ∑ j, w i j = 1)
    (hmean : ∀ i ∈ interior, u i = ∑ j, w i j * u j)
    (hreach : ∀ S ⊆ interior, S.Nonempty → ∃ i ∈ S, ∃ j ∉ S, 0 < w i j)
    (lo hi : ℝ) (hb : ∀ i ∉ interior, lo ≤ u i ∧ u i ≤ hi) :
    ∀ i, lo ≤ u i ∧ u i ≤ hi := by
  have upper := max_principle w u interior hw hone hmean hreach hi fun i h => (hb i h).2
  have lower := max_principle w (fun i => -u i) interior hw hone
    (fun i h => by
      show -u i = ∑ j, w i j * -u j
      rw [hmean i h]
      simp [Finset.sum_neg_distrib, mul_neg])
    hreach (-lo) fun i h => by simpa using (hb i h).1
  intro i
  have hl : -u i ≤ -lo := lower i
  exact ⟨by linarith, upper i⟩

end

end Kenoma.Shape
