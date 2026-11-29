/-
Interfaces between bodies: how an embedded point's force is shared among the
corners that carry it, the penalty and tie energies, the forces a uniform
contact pressure gives through segment integration, the barrier of incremental
potential contact, and the step that never crosses a surface.

Rust sources: `crates/biomech/src/tissue/lattice.rs` (`trilinear_weights`),
`crates/biomech/src/tissue/contact.rs` (`contact_pressure` and the penalty
`½ k A d²`), `crates/biomech/src/tissue/tie.rs` (`Tie`),
`crates/biomech/src/interfaces/patch_test.rs` (`nodal_forces`) and
`crates/biomech/src/interfaces/barrier.rs` (`barrier`, `barrier_slope`,
`barrier_curvature`, `time_of_impact`).

Book chapters: `interfaces/surface-contact.md`, `interfaces/interface-laws.md`
and `interfaces/barriers.md`.
-/
import Mathlib

namespace Kenoma.Interfaces

open Real Filter Topology Matrix Asymptotics

noncomputable section

/-! ## An embedded point's force, shared among its carriers (L2) -/

/-- **The carriers' forces add up to the point's force.** A force `f` on a
point carried by corners with weights `N a` that add up to one, shared as
`N a • f`, loses and gains nothing. Rust items: `tissue::lattice::trilinear_weights`
and the force sharing of `tissue::contact` (`f_a = N_a f`). Chapter:
`interfaces/interface-laws.md`. -/
theorem shared_forces_sum {ι : Type*} (s : Finset ι) (N : ι → ℝ) (hN : ∑ a ∈ s, N a = 1)
    (f : Fin 3 → ℝ) : ∑ a ∈ s, N a • f = f := by
  rw [← Finset.sum_smul, hN, one_smul]

/-- **The carriers' moments balance the point's moment.** With the point at
`x = Σ N a • x a`, the corners' forces `N a • f` have the same total moment
about the origin, and so about any point, as `f` at `x`. Rust items as for
`shared_forces_sum`. -/
theorem shared_moments_sum {ι : Type*} (s : Finset ι) (N : ι → ℝ) (x : ι → Fin 3 → ℝ)
    (f : Fin 3 → ℝ) : ∑ a ∈ s, x a ×₃ (N a • f) = (∑ a ∈ s, N a • x a) ×₃ f := by
  rw [map_sum, LinearMap.sum_apply]
  refine Finset.sum_congr rfl fun a _ => ?_
  rw [LinearMap.map_smul, LinearMap.map_smul, LinearMap.smul_apply]

/-- The trilinear weight of corner `(i, j, k)` (each 0 or 1) at local
coordinates `(x, y, z)`, as `trilinear_weights` computes it. -/
def trilinear (x y z : ℝ) (i j k : Bool) : ℝ :=
  (if i then x else 1 - x) * (if j then y else 1 - y) * (if k then z else 1 - z)

/-- **The eight trilinear weights add up to one** at every point, so that the
two theorems above apply to the cube that carries an embedded point. Rust item:
`tissue::lattice::trilinear_weights`. -/
theorem trilinear_sum (x y z : ℝ) :
    ∑ i : Bool, ∑ j : Bool, ∑ k : Bool, trilinear x y z i j k = 1 := by
  simp only [trilinear, Fintype.sum_bool, if_true, Bool.false_eq_true, if_false]
  ring

/-! ## The penalty and the tie (L9) -/

/-- The penalty energy of a point of area `A` at gap `g`, `½ k A max(0, −g)²`
(`tissue::contact`). -/
def penalty (k A g : ℝ) : ℝ := 1 / 2 * k * A * max 0 (-g) ^ 2

lemma penalty_eq_zero_of_nonneg {k A g : ℝ} (hg : 0 ≤ g) : penalty k A g = 0 := by
  simp [penalty, max_eq_left (neg_nonpos.mpr hg)]

/-- **The penalty is smooth enough for Newton's method: it has a derivative
everywhere, `−k A max(0, −g)`, and that derivative is continuous.** So the
contact force `k A max(0, −g)` (`contact_pressure` times the area) is exactly
minus the slope of the energy, and it does not jump as a point touches; only
the second derivative jumps there. Rust item: `tissue::contact::contact_pressure`.
Chapter: `interfaces/interface-laws.md`. -/
theorem penalty_hasDerivAt (k A g : ℝ) :
    HasDerivAt (penalty k A) (-(k * A * max 0 (-g))) g := by
  rcases lt_trichotomy g 0 with hlt | heq | hgt
  · -- In overlap the energy is ½ k A g² nearby.
    have hev : (fun h => 1 / 2 * k * A * h ^ 2) =ᶠ[𝓝 g] penalty k A := by
      filter_upwards [eventually_lt_nhds hlt] with h hh
      simp [penalty, max_eq_right (by linarith : (0:ℝ) ≤ -h)]
    have hd : HasDerivAt (fun h => 1 / 2 * k * A * h ^ 2) (1 / 2 * k * A * (2 * g)) g := by
      simpa using ((hasDerivAt_pow 2 g).const_mul (1 / 2 * k * A))
    rw [max_eq_right (by linarith : (0:ℝ) ≤ -g)]
    convert hd.congr_of_eventuallyEq hev.symm using 1
    ring
  · subst heq
    simp only [neg_zero, max_self, mul_zero, neg_zero]
    rw [hasDerivAt_iff_isLittleO_nhds_zero]
    have hbound : (fun h => penalty k A (0 + h) - penalty k A 0 - h * 0) =O[𝓝 0]
        fun h => h ^ 2 := by
      refine IsBigO.of_bound (|1 / 2 * k * A|) (Eventually.of_forall fun h => ?_)
      simp only [zero_add, penalty, neg_zero, max_self, ne_eq, OfNat.ofNat_ne_zero,
        not_false_eq_true, zero_pow, mul_zero, sub_zero]
      have h1 : max 0 (-h) ^ 2 ≤ h ^ 2 := by
        have : max 0 (-h) ≤ |h| := max_le (abs_nonneg h) (neg_le_abs h)
        calc max 0 (-h) ^ 2 ≤ |h| ^ 2 := pow_le_pow_left₀ (le_max_left _ _) this 2
          _ = h ^ 2 := sq_abs h
      rw [Real.norm_eq_abs, Real.norm_eq_abs, abs_mul (1 / 2 * k * A),
        abs_of_nonneg (sq_nonneg (max 0 (-h))), abs_of_nonneg (sq_nonneg h)]
      exact mul_le_mul_of_nonneg_left h1 (abs_nonneg _)
    exact hbound.trans_isLittleO (isLittleO_pow_id one_lt_two)
  · have hev : (fun _ => (0 : ℝ)) =ᶠ[𝓝 g] penalty k A := by
      filter_upwards [eventually_gt_nhds hgt] with h hh
      exact (penalty_eq_zero_of_nonneg hh.le).symm
    rw [max_eq_left (by linarith : -g ≤ 0)]
    simpa using (hasDerivAt_const g (0 : ℝ)).congr_of_eventuallyEq hev.symm

/-- **The penalty's force is continuous in the gap.** Together with
`penalty_hasDerivAt` this makes the energy continuously differentiable. -/
theorem penalty_force_continuous (k A : ℝ) : Continuous fun g : ℝ => -(k * A * max 0 (-g)) := by
  fun_prop

/-- The tie energy `½ k A ‖x_a − x_b‖²` between two tied points (`tissue::tie`),
in any real inner-product space (three-dimensional space in the code). -/
def tie {V : Type*} [NormedAddCommGroup V] (k A : ℝ) (xa xb : V) : ℝ :=
  1 / 2 * k * A * ‖xa - xb‖ ^ 2

/-- **A tie never stores negative energy, stores none exactly when the two
points coincide, and does not see a motion common to both.** With `k A > 0`,
its energy is a positive semi-definite form in the positions whose zero set is
the common translations. Rust item: `tissue::tie::Tie`. Chapter:
`interfaces/interface-laws.md`. -/
theorem tie_properties {V : Type*} [NormedAddCommGroup V] {k A : ℝ} (hkA : 0 < k * A)
    (xa xb t : V) :
    0 ≤ tie k A xa xb ∧ (tie k A xa xb = 0 ↔ xa = xb) ∧
      tie k A (xa + t) (xb + t) = tie k A xa xb := by
  refine ⟨?_, ?_, ?_⟩
  · unfold tie
    have := sq_nonneg ‖xa - xb‖
    have : 1 / 2 * k * A = 1 / 2 * (k * A) := by ring
    rw [this]
    positivity
  · unfold tie
    constructor
    · intro h
      have hk : 1 / 2 * k * A ≠ 0 := by
        have : 1 / 2 * k * A = 1 / 2 * (k * A) := by ring
        rw [this]; positivity
      have h2 : ‖xa - xb‖ ^ 2 = 0 := by
        rcases mul_eq_zero.mp h with h' | h'
        · exact absurd h' hk
        · exact h'
      exact sub_eq_zero.mp (norm_eq_zero.mp (pow_eq_zero_iff two_ne_zero |>.mp h2))
    · rintro rfl
      simp
  · unfold tie
    rw [add_sub_add_right_eq_sub]

/-! ## Forces from a uniform contact pressure (L15) -/

/-- The force a uniform pressure `p` gives node `n` through readings `i ∈ s`,
each standing for the area `w i` and read by interpolation weights `N i n`:
`Σᵢ p wᵢ Nᵢ(n)`, as `patch_test::nodal_forces` computes it. -/
def nodalForce {ι κ : Type*} (s : Finset ι) (w : ι → ℝ) (N : ι → κ → ℝ) (p : ℝ) (n : κ) : ℝ :=
  ∑ i ∈ s, p * w i * N i n

/-- **Segment integration patch test, flat case: the nodal forces of a uniform
pressure add up to the pressure times the area, whatever the mesh.** When each
reading's interpolation weights over the nodes `t` add up to one, the forces
given to those nodes add up to `p Σ wᵢ`. Rust item:
`interfaces::patch_test::nodal_forces`. Chapter: `interfaces/surface-contact.md`. -/
theorem segment_forces_sum {ι κ : Type*} (s : Finset ι) (t : Finset κ) (w : ι → ℝ)
    (N : ι → κ → ℝ) (hN : ∀ i ∈ s, ∑ n ∈ t, N i n = 1) (p : ℝ) :
    ∑ n ∈ t, nodalForce s w N p n = p * ∑ i ∈ s, w i := by
  unfold nodalForce
  rw [Finset.sum_comm, Finset.mul_sum]
  refine Finset.sum_congr rfl fun i hi => ?_
  rw [← Finset.mul_sum, hN i hi, mul_one]

/-- **The Gauss points of a cut segment stand for its whole length.** A segment
from `c 0` to `c m`, cut at `c 1, …, c (m − 1)`, with two Gauss points of
weight half a piece on each piece, has weights adding up to `c m − c 0`. With
`segment_forces_sum`, the readings of `Method::Segments` carry `p` times the
face's area. Rust item: `interfaces::patch_test::Patch::readings`. -/
theorem cut_weights_sum (c : ℕ → ℝ) (m : ℕ) :
    ∑ k ∈ Finset.range m, 2 * ((c (k + 1) - c k) / 2) = c m - c 0 := by
  have : ∀ k, 2 * ((c (k + 1) - c k) / 2) = c (k + 1) - c k := fun k => by ring
  simp only [this]
  exact Finset.sum_range_sub c m

/-! ## The barrier of incremental potential contact (L10) -/

/-- `b(d) = −(d − d̂)² ln(d/d̂)`, the barrier inside its reach
(`interfaces::barrier::barrier`). -/
def barrier (dh d : ℝ) : ℝ := -(d - dh) ^ 2 * log (d / dh)

/-- `b′(d) = −2 (d − d̂) ln(d/d̂) − (d − d̂)²/d` (`barrier_slope`). -/
def barrierSlope (dh d : ℝ) : ℝ := -2 * (d - dh) * log (d / dh) - (d - dh) ^ 2 / d

/-- `b″(d) = −2 ln(d/d̂) − 4 (d − d̂)/d + (d − d̂)²/d²` (`barrier_curvature`). -/
def barrierCurvature (dh d : ℝ) : ℝ :=
  -2 * log (d / dh) - 4 * (d - dh) / d + (d - dh) ^ 2 / d ^ 2

lemma hasDerivAt_log_div {dh d : ℝ} (hdh : 0 < dh) (hd : 0 < d) :
    HasDerivAt (fun x => log (x / dh)) (1 / d) d := by
  have h := ((hasDerivAt_id d).div_const dh).log (div_pos hd hdh).ne'
  convert h using 1
  simp only [id]
  field_simp

/-- **`barrier_slope` is the derivative of `barrier`** at every distance
`d > 0`. Rust items: `interfaces::barrier::barrier` and `barrier_slope`.
Chapter: `interfaces/barriers.md`. -/
theorem barrier_hasDerivAt {dh d : ℝ} (hdh : 0 < dh) (hd : 0 < d) :
    HasDerivAt (barrier dh) (barrierSlope dh d) d := by
  have hsq : HasDerivAt (fun x => -(x - dh) ^ 2) (-(2 * (d - dh))) d := by
    have := ((hasDerivAt_id d).sub_const dh).pow 2
    simpa using this.neg
  have h := hsq.mul (hasDerivAt_log_div hdh hd)
  unfold barrier barrierSlope
  convert h using 1
  field_simp
  ring

/-- **`barrier_curvature` is the derivative of `barrier_slope`** at every
distance `d > 0`. Rust items: `interfaces::barrier::barrier_slope` and
`barrier_curvature`. -/
theorem barrierSlope_hasDerivAt {dh d : ℝ} (hdh : 0 < dh) (hd : 0 < d) :
    HasDerivAt (barrierSlope dh) (barrierCurvature dh d) d := by
  have h1 : HasDerivAt (fun x => -2 * (x - dh)) (-2) d := by
    simpa using ((hasDerivAt_id d).sub_const dh).const_mul (-2)
  have h2 := h1.mul (hasDerivAt_log_div hdh hd)
  have h3 : HasDerivAt (fun x => (x - dh) ^ 2 / x)
      (((2 * (d - dh)) * d - (d - dh) ^ 2 * 1) / d ^ 2) d := by
    have := (((hasDerivAt_id d).sub_const dh).pow 2).div (hasDerivAt_id d) hd.ne'
    simpa using this
  have h := h2.sub h3
  unfold barrierSlope barrierCurvature
  convert h using 1
  field_simp
  ring

/-- **The barrier and its first two derivatives are zero at the reach**, so
the barrier glued to zero beyond `d̂` meets zero with matching value, slope and
curvature: the clamped barrier has a continuous second derivative. Rust items:
`interfaces::barrier::barrier`, `barrier_slope`, `barrier_curvature` (which
return 0 for `d ≥ d̂`). -/
theorem barrier_vanishes_at_reach {dh : ℝ} (hdh : 0 < dh) :
    barrier dh dh = 0 ∧ barrierSlope dh dh = 0 ∧ barrierCurvature dh dh = 0 := by
  simp [barrier, barrierSlope, barrierCurvature, div_self hdh.ne']

/-- **The barrier and its derivatives are continuous on `d > 0`**, so they
tend to their zero values at `d̂` from below. -/
theorem barrier_continuousOn (dh : ℝ) (hdh : 0 < dh) :
    ContinuousOn (barrier dh) (Set.Ioi 0) ∧ ContinuousOn (barrierSlope dh) (Set.Ioi 0) ∧
      ContinuousOn (barrierCurvature dh) (Set.Ioi 0) := by
  refine ⟨fun d hd => ?_, fun d hd => ?_, fun d hd => ?_⟩
  · exact (barrier_hasDerivAt hdh hd).continuousAt.continuousWithinAt
  · exact (barrierSlope_hasDerivAt hdh hd).continuousAt.continuousWithinAt
  · have hd' : (0 : ℝ) < d := hd
    have hlog : ContinuousAt (fun x => log (x / dh)) d :=
      (hasDerivAt_log_div hdh hd').continuousAt
    unfold barrierCurvature
    apply ContinuousAt.continuousWithinAt
    have := hd'.ne'
    exact ((continuousAt_const.mul hlog).sub ((continuousAt_const.mul
      (continuousAt_id.sub continuousAt_const)).div continuousAt_id this)).add
      (((continuousAt_id.sub continuousAt_const).pow 2).div (continuousAt_id.pow 2)
        (pow_ne_zero 2 this))

/-- **The barrier grows without bound as the distance falls to zero.** No
finite energy can bring two surfaces into touch. Rust item:
`interfaces::barrier::barrier`. -/
theorem barrier_tendsto_atTop {dh : ℝ} (hdh : 0 < dh) :
    Tendsto (barrier dh) (𝓝[>] 0) atTop := by
  have hsq : Tendsto (fun d : ℝ => (d - dh) ^ 2) (𝓝[>] 0) (𝓝 (dh ^ 2)) := by
    have : Tendsto (fun d : ℝ => (d - dh) ^ 2) (𝓝 0) (𝓝 ((0 - dh) ^ 2)) :=
      ((continuous_id.sub continuous_const).pow 2).tendsto 0
    simpa using this.mono_left nhdsWithin_le_nhds
  have hlog : Tendsto (fun d : ℝ => -log (d / dh)) (𝓝[>] 0) atTop := by
    have h1 : Tendsto (fun d : ℝ => log d - log dh) (𝓝[>] 0) atBot :=
      tendsto_atBot_add_const_right _ _ tendsto_log_nhdsGT_zero
    have h2 : (fun d : ℝ => log d - log dh) =ᶠ[𝓝[>] 0] fun d => log (d / dh) := by
      filter_upwards [self_mem_nhdsWithin] with d hd
      rw [log_div (ne_of_gt hd) hdh.ne']
    exact tendsto_neg_atBot_atTop.comp (h1.congr' h2)
  have := hsq.pos_mul_atTop (by positivity) hlog
  refine this.congr' (Eventually.of_forall fun d => ?_)
  simp only [barrier]
  ring

/-- **Inside its reach the barrier is decreasing and convex**: `b′ < 0` and
`b″ > 0` on `0 < d < d̂`. It pushes harder the nearer the surfaces come, and
Newton's method minimises it without a negative curvature to guard against.
Rust items: `interfaces::barrier::barrier_slope` and `barrier_curvature`. -/
theorem barrier_decreasing_convex {dh d : ℝ} (hd : 0 < d) (hlt : d < dh) :
    barrierSlope dh d < 0 ∧ 0 < barrierCurvature dh d := by
  have hdh : 0 < dh := hd.trans hlt
  have hlog : log (d / dh) < 0 := log_neg (div_pos hd hdh) ((div_lt_one hdh).mpr hlt)
  have hs : d - dh < 0 := by linarith
  constructor
  · unfold barrierSlope
    have h1 : 0 < (d - dh) * log (d / dh) := mul_pos_of_neg_of_neg hs hlog
    have h2 : 0 < (d - dh) ^ 2 / d := div_pos (by nlinarith) hd
    nlinarith
  · unfold barrierCurvature
    have h2 : 0 < -(4 * (d - dh) / d) := by
      rw [neg_div' ]; exact div_pos (by linarith) hd
    have h3 : 0 < (d - dh) ^ 2 / d ^ 2 := div_pos (by nlinarith) (by positivity)
    nlinarith

/-! ## A step that never crosses (L11) -/

/-- **A step shortened below the time of impact keeps the distance positive
all along.** A distance going linearly from `d₀ > 0` to `d₁ ≤ 0` over a step is
positive at every fraction `t ∈ [0, s]` when `s` is below the time of impact
`d₀ / (d₀ − d₁)`; and a distance positive at both ends of the step is positive
all along it. The statement depends only on the certified time of impact, not
on how it is computed. Rust item: `interfaces::barrier::time_of_impact`.
Chapter: `interfaces/barriers.md`. -/
theorem safe_step {d₀ d₁ : ℝ} (h₀ : 0 < d₀) :
    (d₁ ≤ 0 → ∀ s t : ℝ, s < d₀ / (d₀ - d₁) → 0 ≤ t → t ≤ s → 0 < d₀ + t * (d₁ - d₀)) ∧
      (0 < d₁ → ∀ t : ℝ, 0 ≤ t → t ≤ 1 → 0 < d₀ + t * (d₁ - d₀)) := by
  constructor
  · intro h₁ s t hs ht hts
    have hpos : 0 < d₀ - d₁ := by linarith
    have hlt : t < d₀ / (d₀ - d₁) := lt_of_le_of_lt hts hs
    have := (lt_div_iff₀ hpos).mp hlt
    nlinarith
  · intro h₁ t ht ht1
    nlinarith [mul_nonneg ht h₁.le, mul_nonneg (sub_nonneg.mpr ht1) h₀.le]

end

end Kenoma.Interfaces
