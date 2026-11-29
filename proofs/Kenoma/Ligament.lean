/-
The ligament force law: slack, a quadratic toe region, then linear.

Rust source: `crates/biomech/src/ligament.rs` (`LigamentLaw::state`).
-/
import Mathlib

namespace Kenoma.Ligament

open Real Set Filter Topology

noncomputable section

/-- Force as a function of strain: the first component of the tuple computed
in `LigamentLaw::state`, with stiffness parameter `k` and toe parameter `toe`. -/
def strainForce (k toe ε : ℝ) : ℝ :=
  if ε ≤ 0 then 0
  else if ε ≤ 2 * toe then k * ε * ε / (4 * toe)
  else k * (ε - toe)

/-- Slope of force with strain: the second component of the tuple. -/
def strainSlope (k toe ε : ℝ) : ℝ :=
  if ε ≤ 0 then 0
  else if ε ≤ 2 * toe then k * ε / (2 * toe)
  else k

/-- Energy per unit zero-load length: the third component of the tuple. -/
def strainEnergy (k toe ε : ℝ) : ℝ :=
  if ε ≤ 0 then 0
  else if ε ≤ 2 * toe then k * ε ^ 3 / (12 * toe)
  else k * (2 / 3 * toe * toe + 0.5 * ((ε - toe) ^ 2 - toe * toe))

/-- `LigamentLaw::state(length).strain`. -/
def strain (l0 length : ℝ) : ℝ := (length - l0) / l0

/-- `LigamentLaw::state(length).force`, in newtons. -/
def force (l0 k toe length : ℝ) : ℝ := strainForce k toe (strain l0 length)

/-- `LigamentLaw::state(length).stiffness`, in newtons per metre. -/
def stiffness (l0 k toe length : ℝ) : ℝ := strainSlope k toe (strain l0 length) / l0

/-- `LigamentLaw::state(length).energy`, in joules. -/
def energy (l0 k toe length : ℝ) : ℝ := strainEnergy k toe (strain l0 length) * l0

/-- A function equal to `g` just left of `c` and to `h` just right of `c`,
where `g` and `h` have the same derivative at `c`, has that derivative at `c`. -/
lemma hasDerivAt_glue {f g h : ℝ → ℝ} {c e d f' : ℝ} (hec : e < c) (hcd : c < d)
    (hg : HasDerivAt g f' c) (hh : HasDerivAt h f' c)
    (hle : ∀ y ∈ Icc e c, f y = g y) (hge : ∀ y ∈ Icc c d, f y = h y) :
    HasDerivAt f f' c := by
  have h1 : HasDerivWithinAt f f' (Icc e c) c :=
    hg.hasDerivWithinAt.congr hle (hle c (right_mem_Icc.mpr hec.le))
  have h2 : HasDerivWithinAt f f' (Icc c d) c :=
    hh.hasDerivWithinAt.congr hge (hge c (left_mem_Icc.mpr hcd.le))
  have h3 := h1.union h2
  rw [Icc_union_Icc_eq_Icc hec.le hcd.le] at h3
  exact h3.hasDerivAt (Icc_mem_nhds hec hcd)

/-- A function given by `p` up to 0, by `q` from 0 to `b` and by `r` beyond
`b` is differentiable everywhere, with the piecewise derivative, when the
pieces agree in value and in slope at the two joins. -/
lemma hasDerivAt_three_pieces {p q r p' q' r' : ℝ → ℝ} {b : ℝ} (hb : 0 < b)
    (hp : ∀ x, HasDerivAt p (p' x) x) (hq : ∀ x, HasDerivAt q (q' x) x)
    (hr : ∀ x, HasDerivAt r (r' x) x) (v0 : p 0 = q 0) (s0 : p' 0 = q' 0)
    (vb : q b = r b) (sb : q' b = r' b) (x : ℝ) :
    HasDerivAt (fun x => if x ≤ 0 then p x else if x ≤ b then q x else r x)
      (if x ≤ 0 then p' x else if x ≤ b then q' x else r' x) x := by
  rcases lt_trichotomy x 0 with hx | rfl | hx
  · rw [if_pos hx.le]
    refine (hp x).congr_of_eventuallyEq ?_
    filter_upwards [Iio_mem_nhds hx] with y hy
    simp [le_of_lt (mem_Iio.mp hy)]
  · rw [if_pos le_rfl]
    refine hasDerivAt_glue (e := -1) (d := b) (by norm_num) hb (hp 0) (s0 ▸ hq 0) ?_ ?_
    · intro y hy
      simp [hy.2]
    · intro y hy
      rcases hy.1.eq_or_lt with h0 | h0
      · subst h0
        simp [v0]
      · simp [not_le.mpr h0, hy.2]
  · rw [if_neg (not_le.mpr hx)]
    rcases lt_trichotomy x b with hxb | rfl | hxb
    · rw [if_pos hxb.le]
      refine (hq x).congr_of_eventuallyEq ?_
      filter_upwards [Ioo_mem_nhds hx hxb] with y hy
      simp [not_le.mpr hy.1, hy.2.le]
    · rw [if_pos le_rfl]
      refine hasDerivAt_glue (e := 0) (d := x + 1) hx (by linarith) (hq x) (sb ▸ hr x) ?_ ?_
      · intro y hy
        rcases hy.1.eq_or_lt with h0 | h0
        · subst h0
          simp [v0]
        · simp [not_le.mpr h0, hy.2]
      · intro y hy
        rcases hy.1.eq_or_lt with h0 | h0
        · subst h0
          simp [not_le.mpr hx, vb]
        · simp [not_le.mpr (hx.trans h0), not_le.mpr h0]
    · rw [if_neg (not_le.mpr hxb)]
      refine (hr x).congr_of_eventuallyEq ?_
      filter_upwards [Ioi_mem_nhds hxb] with y hy
      have hyb : b < y := mem_Ioi.mp hy
      simp [not_le.mpr (hb.trans hyb), not_le.mpr hyb]

lemma hasDerivAt_strainForce (k : ℝ) {toe : ℝ} (ht : 0 < toe) (ε : ℝ) :
    HasDerivAt (strainForce k toe) (strainSlope k toe ε) ε := by
  have hp : ∀ x : ℝ, HasDerivAt (fun _ : ℝ => (0 : ℝ)) ((fun _ : ℝ => (0 : ℝ)) x) x :=
    fun x => hasDerivAt_const x 0
  have hq : ∀ x : ℝ, HasDerivAt (fun x : ℝ => k * x * x / (4 * toe))
      ((fun x : ℝ => k * x / (2 * toe)) x) x := by
    intro x
    have h := (((hasDerivAt_id x).const_mul k).mul (hasDerivAt_id x)).div_const (4 * toe)
    convert h using 1
    simp only [id]
    field_simp
    ring
  have hr : ∀ x : ℝ, HasDerivAt (fun x : ℝ => k * (x - toe)) ((fun _ : ℝ => k) x) x := by
    intro x
    simpa using ((hasDerivAt_id x).sub_const toe).const_mul k
  have h := hasDerivAt_three_pieces (b := 2 * toe) (by linarith) hp hq hr (by simp) (by simp)
    (by field_simp; ring) (by field_simp) ε
  exact h

lemma hasDerivAt_strainEnergy (k : ℝ) {toe : ℝ} (ht : 0 < toe) (ε : ℝ) :
    HasDerivAt (strainEnergy k toe) (strainForce k toe ε) ε := by
  have hp : ∀ x : ℝ, HasDerivAt (fun _ : ℝ => (0 : ℝ)) ((fun _ : ℝ => (0 : ℝ)) x) x :=
    fun x => hasDerivAt_const x 0
  have hq : ∀ x : ℝ, HasDerivAt (fun x : ℝ => k * x ^ 3 / (12 * toe))
      ((fun x : ℝ => k * x * x / (4 * toe)) x) x := by
    intro x
    have h := ((((hasDerivAt_id x).mul (hasDerivAt_id x)).mul (hasDerivAt_id x)).const_mul
      k).div_const (12 * toe)
    have hfun : (fun x : ℝ => k * x ^ 3 / (12 * toe))
        = fun y : ℝ => k * (id y * id y * id y) / (12 * toe) := by
      funext y
      simp only [id]
      ring
    rw [hfun]
    convert h using 1
    simp only [id]
    field_simp
    ring
  have hr : ∀ x : ℝ, HasDerivAt
      (fun x : ℝ => k * (2 / 3 * toe * toe + 0.5 * ((x - toe) ^ 2 - toe * toe)))
      ((fun x : ℝ => k * (x - toe)) x) x := by
    intro x
    have hin : HasDerivAt (fun x : ℝ => (x - toe) * (x - toe)) (1 * (x - toe) + (x - toe) * 1) x :=
      ((hasDerivAt_id x).sub_const toe).mul ((hasDerivAt_id x).sub_const toe)
    have h := ((((hin.sub_const (toe * toe)).const_mul (0.5 : ℝ)).const_add
      (2 / 3 * toe * toe)).const_mul k)
    have hfun : (fun x : ℝ => k * (2 / 3 * toe * toe + 0.5 * ((x - toe) ^ 2 - toe * toe)))
        = fun x : ℝ => k * (2 / 3 * toe * toe + 0.5 * ((x - toe) * (x - toe) - toe * toe)) := by
      funext y
      rw [sq]
    rw [hfun]
    convert h using 1
    rw [show (0.5 : ℝ) = 1 / 2 by norm_num]
    ring
  have h := hasDerivAt_three_pieces (b := 2 * toe) (by linarith) hp hq hr (by simp) (by simp)
    (by norm_num; field_simp; ring) (by field_simp; ring) ε
  exact h

lemma strainSlope_nonneg {k toe : ℝ} (hk : 0 ≤ k) (ht : 0 < toe) (ε : ℝ) :
    0 ≤ strainSlope k toe ε := by
  unfold strainSlope
  split_ifs with h1 h2
  · exact le_rfl
  · have hε : 0 ≤ ε := (not_le.mp h1).le
    positivity
  · exact hk

/-- **Ligament tension is never negative and never falls as the ligament
lengthens.** For a non-negative stiffness, a positive toe parameter and a
positive zero-load length, the force is zero or positive at every length and a
longer ligament never pulls less. A ligament can therefore only pull, which is
what makes it a passive, tension-only band. Rust item:
`ligament::LigamentLaw::state` (field `force`). -/
theorem force_nonneg_and_monotone {l0 k toe : ℝ} (hl0 : 0 < l0) (hk : 0 ≤ k)
    (ht : 0 < toe) :
    (∀ length, 0 ≤ force l0 k toe length) ∧ Monotone (force l0 k toe) := by
  have hmono : Monotone (strainForce k toe) := by
    apply monotone_of_deriv_nonneg
    · exact fun ε => (hasDerivAt_strainForce k ht ε).differentiableAt
    · intro ε
      rw [(hasDerivAt_strainForce k ht ε).deriv]
      exact strainSlope_nonneg hk ht ε
  have hzero : strainForce k toe 0 = 0 := by simp [strainForce]
  constructor
  · intro length
    unfold force
    rcases le_total (strain l0 length) 0 with h | h
    · simp [strainForce, h]
    · rw [← hzero]
      exact hmono h
  · intro a b hab
    unfold force
    apply hmono
    unfold strain
    exact div_le_div_of_nonneg_right (by linarith) hl0.le

/-- **The reported stiffness is the derivative of force with length, at every
length, and it has no jump.** In particular force and stiffness are both
continuous where the slack region meets the toe (strain 0) and where the toe
meets the line (strain `2 ε_l`), so a Newton solver or a stiff integrator sees
a smooth force. Rust item: `ligament::LigamentLaw::state` (fields `force`,
`stiffness`). -/
theorem stiffness_is_derivative_and_continuous {toe : ℝ} (l0 k : ℝ) (ht : 0 < toe) :
    (∀ length, HasDerivAt (force l0 k toe) (stiffness l0 k toe length) length) ∧
      Continuous (stiffness l0 k toe) := by
  constructor
  · intro length
    have hstrain : HasDerivAt (strain l0) (1 / l0) length := by
      unfold strain
      simpa using ((hasDerivAt_id length).sub_const l0).div_const l0
    have h := (hasDerivAt_strainForce k ht (strain l0 length)).comp length hstrain
    convert h using 1
    unfold stiffness
    ring
  · have hinner : Continuous (fun ε : ℝ => if ε ≤ 2 * toe then k * ε / (2 * toe) else k) := by
      refine Continuous.if_le (by fun_prop) continuous_const continuous_id continuous_const ?_
      intro ε hε
      simp only [id] at hε
      rw [hε]
      field_simp
    have hslope : Continuous (strainSlope k toe) := by
      unfold strainSlope
      refine Continuous.if_le continuous_const hinner continuous_id continuous_const ?_
      intro ε hε
      simp only [id] at hε
      rw [hε]
      simp [ht.le]
    have hstrain : Continuous (strain l0) := by
      unfold strain
      fun_prop
    unfold stiffness
    exact (hslope.comp hstrain).div_const l0

/-- **`energy` is the work done stretching the ligament.** Its derivative with
respect to length is the force at every length, and it is zero at and below
the zero-load length. Rust item: `ligament::LigamentLaw::state` (field
`energy`). -/
theorem energy_antiderivative {l0 toe : ℝ} (k : ℝ) (hl0 : 0 < l0) (ht : 0 < toe) :
    (∀ length, HasDerivAt (energy l0 k toe) (force l0 k toe length) length) ∧
      (∀ length, length ≤ l0 → energy l0 k toe length = 0) := by
  constructor
  · intro length
    have hstrain : HasDerivAt (strain l0) (1 / l0) length := by
      unfold strain
      simpa using ((hasDerivAt_id length).sub_const l0).div_const l0
    have h := ((hasDerivAt_strainEnergy k ht (strain l0 length)).comp length hstrain).mul_const l0
    convert h using 1
    unfold force
    field_simp
  · intro length hle
    have : strain l0 length ≤ 0 := by
      unfold strain
      exact div_nonpos_of_nonpos_of_nonneg (by linarith) hl0.le
    simp [energy, strainEnergy, this]

/-- **The forearm's tension-only rods pull, never push, at their measured
stiffness, and their energy accounts for their force.** The membrane's two
rods and the radius's distal restraints are built as
`LigamentLaw::from_linear_stiffness(l₀, k, 0.5 e / l₀)`: a stiffness `k` in
newtons per metre (the parameter `k l₀`) and a toe that ends at the
elongation `e` (1 mm for the membrane's band; `2 ε l₀` for a restraint whose
toe parameter is `ε`). Then, for `l₀ > 0`, `k ≥ 0` and `e > 0`: (i) the rod's
force is never negative; (ii) it is zero at and below its zero-load length,
so the rod never pushes the bones apart; (iii) beyond the toe it is the
straight line `k (l − l₀ − e/2)` with slope exactly `k`, the measured
stiffness; (iv) along any motion that changes its length at the rate `v`,
its stored energy changes at the rate `force × v`, so the generalised force
the rod puts on the joints is minus the gradient of the energy it reports.
Rust items: `ligament::LigamentLaw::from_linear_stiffness`,
`ligament::LigamentLaw::state`, the rods of `real_elbow` built from
`forearm_paths::MEMBRANE_STIFFNESS`, `MEMBRANE_TOE` and `RESTRAINTS`.
Chapter: "Ligaments: passive ties". -/
theorem linear_stiffness_rod {l0 kN toe : ℝ} (hl0 : 0 < l0) (hk : 0 ≤ kN) (ht : 0 < toe) :
    (∀ L, 0 ≤ force l0 (kN * l0) (0.5 * toe / l0) L) ∧
      (∀ L, L ≤ l0 → force l0 (kN * l0) (0.5 * toe / l0) L = 0) ∧
      (∀ L, l0 + toe < L →
        force l0 (kN * l0) (0.5 * toe / l0) L = kN * (L - l0 - toe / 2) ∧
          stiffness l0 (kN * l0) (0.5 * toe / l0) L = kN) ∧
      (∀ (len : ℝ → ℝ) (v θ : ℝ), HasDerivAt len v θ →
        HasDerivAt (fun τ => energy l0 (kN * l0) (0.5 * toe / l0) (len τ))
          (force l0 (kN * l0) (0.5 * toe / l0) (len θ) * v) θ) := by
  have hk' : 0 ≤ kN * l0 := mul_nonneg hk hl0.le
  have ht' : 0 < 0.5 * toe / l0 := by positivity
  refine ⟨(force_nonneg_and_monotone hl0 hk' ht').1, ?_, ?_, ?_⟩
  · intro L hL
    have : strain l0 L ≤ 0 := by
      unfold strain
      exact div_nonpos_of_nonpos_of_nonneg (by linarith) hl0.le
    simp [force, strainForce, this]
  · intro L hL
    have hpos : ¬ strain l0 L ≤ 0 := by
      unfold strain
      exact not_le.mpr (div_pos (by linarith) hl0)
    have hlin : ¬ strain l0 L ≤ 2 * (0.5 * toe / l0) := by
      unfold strain
      rw [not_le, show 2 * (0.5 * toe / l0) = toe / l0 by ring]
      exact div_lt_div_of_pos_right (by linarith) hl0
    constructor
    · simp only [force, strainForce, hpos, hlin, if_false]
      unfold strain
      field_simp
      ring
    · simp only [stiffness, strainSlope, hpos, hlin, if_false]
      field_simp
  · intro len v θ hlen
    have h := ((energy_antiderivative (kN * l0) hl0 ht').1 (len θ)).comp θ hlen
    simpa using h

end

end Kenoma.Ligament
