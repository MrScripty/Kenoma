/-
The muscle–tendon unit: the four dimensionless curves, activation dynamics,
pennation geometry and the fibre–tendon force balance.

Rust sources: `crates/biomech/src/muscle/curves.rs`, `activation.rs`, `unit.rs`.
Every definition below repeats the Rust formula over the real numbers, with the
Rust constants copied digit for digit.
-/
import Mathlib

namespace Kenoma.Muscle

open Real Set Filter Topology

noncomputable section

/-! ## Force–velocity curve (`curves.rs::force_velocity`) -/

/-- `VELOCITY[0]` in `curves.rs`. -/
def d1 : ℝ := -0.3211346127989808
/-- `VELOCITY[1]` in `curves.rs`. -/
def d2 : ℝ := -8.149
/-- `VELOCITY[2]` in `curves.rs`. -/
def d3 : ℝ := -0.374
/-- `VELOCITY[3]` in `curves.rs`. -/
def d4 : ℝ := 0.8825327733249912

/-- `force_velocity(v).0`: the force–velocity multiplier. -/
def forceVelocity (v : ℝ) : ℝ := d1 * arsinh (d2 * v + d3) + d4

/-- `force_velocity(v).1`: the slope the Rust function returns. -/
def forceVelocitySlope (v : ℝ) : ℝ :=
  d1 * d2 / sqrt ((d2 * v + d3) * (d2 * v + d3) + 1)

/-- `force_velocity_inverse(multiplier)`. -/
def forceVelocityInverse (m : ℝ) : ℝ := (sinh ((m - d4) / d1) - d3) / d2

lemma d1_neg : d1 < 0 := by unfold d1; norm_num
lemma d2_neg : d2 < 0 := by unfold d2; norm_num

/-- **The force–velocity multiplier rises strictly with fibre velocity.**
A faster-shortening fibre always produces less force, so a force determines a
velocity uniquely. `MuscleParameters::tendon_force_rate` relies on this when it
inverts the curve. Rust item: `muscle::curves::force_velocity`. -/
theorem forceVelocity_strictMono : StrictMono forceVelocity := by
  intro a b hab
  have hw : d2 * b + d3 < d2 * a + d3 := by nlinarith [d2_neg]
  have hs := arsinh_strictMono hw
  unfold forceVelocity
  nlinarith [d1_neg]

/-- **`force_velocity_inverse` is the two-sided inverse of `force_velocity`.**
Applying one after the other, in either order, returns the starting number, for
every real velocity and every real multiplier. Rust items:
`muscle::curves::force_velocity_inverse`, `muscle::curves::force_velocity`. -/
theorem forceVelocity_inverse (v m : ℝ) :
    forceVelocityInverse (forceVelocity v) = v ∧
      forceVelocity (forceVelocityInverse m) = m := by
  have h1 : d1 ≠ 0 := d1_neg.ne
  have h2 : d2 ≠ 0 := d2_neg.ne
  constructor
  · unfold forceVelocityInverse forceVelocity
    rw [add_sub_cancel_right, mul_div_cancel_left₀ _ h1, sinh_arsinh]
    field_simp
  · unfold forceVelocityInverse forceVelocity
    have h : d2 * ((sinh ((m - d4) / d1) - d3) / d2) + d3 = sinh ((m - d4) / d1) := by
      field_simp
    rw [h, arsinh_sinh]
    field_simp

/-- **The slope returned by `force_velocity` is the derivative of the
multiplier.** Rust item: `muscle::curves::force_velocity` (second component). -/
theorem hasDerivAt_forceVelocity (v : ℝ) :
    HasDerivAt forceVelocity (forceVelocitySlope v) v := by
  have hin : HasDerivAt (fun v : ℝ => d2 * v + d3) d2 v := by
    simpa using ((hasDerivAt_id v).const_mul d2).add_const d3
  have h0 := (hasDerivAt_arsinh (d2 * v + d3)).comp v hin
  have h := (h0.const_mul d1).add_const d4
  have hpos : 0 < sqrt (1 + (d2 * v + d3) ^ 2) := sqrt_pos.mpr (by positivity)
  have hs : forceVelocitySlope v = d1 * ((sqrt (1 + (d2 * v + d3) ^ 2))⁻¹ * d2) := by
    unfold forceVelocitySlope
    rw [show (d2 * v + d3) * (d2 * v + d3) + 1 = 1 + (d2 * v + d3) ^ 2 by ring]
    field_simp
  rw [hs]
  exact h

/-! ## Tendon curve (`curves.rs::tendon_force`, `tendon_length`, `tendon_energy`) -/

/-- `TENDON[0]` in `curves.rs`. -/
def c1 : ℝ := 0.200
/-- `TENDON[1]` in `curves.rs`. -/
def c2 : ℝ := 1.0
/-- `TENDON[2]` in `curves.rs`. -/
def c3 : ℝ := 0.200

lemma c1_eq : c1 = 1 / 5 := by unfold c1; norm_num
lemma c2_eq : c2 = 1 := by unfold c2; norm_num
lemma c3_eq : c3 = 1 / 5 := by unfold c3; norm_num
lemma c1_pos : 0 < c1 := by rw [c1_eq]; norm_num

/-- `tendon_stiffness(strain_at_one)`. -/
def tendonStiffness (ε : ℝ) : ℝ := log ((1 + c3) / c1) / (1 + ε - c2)

/-- `tendon_force(l, strain_at_one).0`: normalised tendon force. -/
def tendonForce (l ε : ℝ) : ℝ := c1 * exp (tendonStiffness ε * (l - c2)) - c3

/-- `tendon_force(l, strain_at_one).1`: the slope the Rust function returns. -/
def tendonForceSlope (l ε : ℝ) : ℝ :=
  tendonStiffness ε * (c1 * exp (tendonStiffness ε * (l - c2)))

/-- `tendon_length(force, strain_at_one)`. -/
def tendonLength (F ε : ℝ) : ℝ := log ((F + c3) / c1) / tendonStiffness ε + c2

/-- `tendon_energy(l, strain_at_one)`. -/
def tendonEnergy (l ε : ℝ) : ℝ :=
  c1 / tendonStiffness ε
      * (exp (tendonStiffness ε * (l - c2)) - exp (tendonStiffness ε * (1 - c2)))
    - c3 * (l - 1)

lemma tendonStiffness_eq (ε : ℝ) : tendonStiffness ε = log 6 / ε := by
  unfold tendonStiffness
  rw [c1_eq, c2_eq, c3_eq]
  norm_num

lemma tendonStiffness_pos {ε : ℝ} (hε : 0 < ε) : 0 < tendonStiffness ε := by
  rw [tendonStiffness_eq]
  exact div_pos (log_pos (by norm_num)) hε

/-- **Tendon force rises strictly with tendon length.** A longer tendon always
pulls harder, so each force corresponds to one length; this is what lets
`MuscleParameters::equilibrium` search over tendon force instead of tendon
length. Rust item: `muscle::curves::tendon_force`. -/
theorem tendonForce_strictMono {ε : ℝ} (hε : 0 < ε) :
    StrictMono (fun l => tendonForce l ε) := by
  intro a b hab
  have hk := tendonStiffness_pos hε
  have hexp : exp (tendonStiffness ε * (a - c2)) < exp (tendonStiffness ε * (b - c2)) :=
    exp_lt_exp.mpr (by nlinarith)
  simp only [tendonForce]
  nlinarith [c1_pos]

/-- **The tendon curve passes through its two defining points.** With the
coded constants `c1 = c3` and `c2 = 1`, the force is exactly zero at slack
length and exactly one (the maximum isometric force) at a strain equal to the
strain parameter. Rust item: `muscle::curves::tendon_force`. -/
theorem tendonForce_reference_points {ε : ℝ} (hε : 0 < ε) :
    tendonForce 1 ε = 0 ∧ tendonForce (1 + ε) ε = 1 := by
  constructor
  · simp [tendonForce, c1_eq, c2_eq, c3_eq]
  · have h6 : exp (tendonStiffness ε * (1 + ε - c2)) = 6 := by
      rw [tendonStiffness_eq, c2_eq]
      have h : log 6 / ε * (1 + ε - 1) = log 6 := by field_simp
      rw [h, exp_log (by norm_num)]
    rw [tendonForce, h6, c1_eq, c3_eq]
    norm_num

/-- **`tendon_length` is the inverse of `tendon_force`.** Length → force →
length returns the length for every length; force → length → force returns the
force for every force above `−c3` (the curve's lower asymptote, so every force
the curve can produce). Rust items: `muscle::curves::tendon_length`,
`muscle::curves::tendon_force`. -/
theorem tendonLength_inverse {ε : ℝ} (hε : 0 < ε) :
    (∀ l, tendonLength (tendonForce l ε) ε = l) ∧
      (∀ F, -c3 < F → tendonForce (tendonLength F ε) ε = F) := by
  have hk : tendonStiffness ε ≠ 0 := (tendonStiffness_pos hε).ne'
  have hc1 : c1 ≠ 0 := c1_pos.ne'
  constructor
  · intro l
    unfold tendonLength tendonForce
    rw [sub_add_cancel, mul_div_cancel_left₀ _ hc1, log_exp]
    field_simp
  · intro F hF
    unfold tendonLength tendonForce
    have h : tendonStiffness ε * (log ((F + c3) / c1) / tendonStiffness ε + c2 - c2)
        = log ((F + c3) / c1) := by
      field_simp
      ring
    rw [h, exp_log (div_pos (by linarith) c1_pos)]
    field_simp

lemma hasDerivAt_tendonExponent (l ε : ℝ) :
    HasDerivAt (fun l : ℝ => tendonStiffness ε * (l - c2)) (tendonStiffness ε) l := by
  simpa using ((hasDerivAt_id l).sub_const c2).const_mul (tendonStiffness ε)

/-- **The slope returned by `tendon_force` is the derivative of the force.**
`MuscleParameters::tendon_force_rate` multiplies this slope by the tendon's
stretch rate to get the rate of change of tendon force. Rust item:
`muscle::curves::tendon_force` (second component). -/
theorem hasDerivAt_tendonForce (l ε : ℝ) :
    HasDerivAt (fun l => tendonForce l ε) (tendonForceSlope l ε) l := by
  have h := (((hasDerivAt_tendonExponent l ε).exp).const_mul c1).sub_const c3
  convert h using 1
  unfold tendonForceSlope
  ring

/-- **`tendon_energy` is the area under the tendon curve from slack length.**
Its derivative with respect to length is the tendon force, and it is zero at
slack length, so the energy bookkeeping of the muscle-driven model counts the
tendon's elastic energy exactly. Rust item: `muscle::curves::tendon_energy`. -/
theorem tendonEnergy_antiderivative {ε : ℝ} (hε : 0 < ε) (l : ℝ) :
    HasDerivAt (fun l => tendonEnergy l ε) (tendonForce l ε) l ∧ tendonEnergy 1 ε = 0 := by
  have hk : tendonStiffness ε ≠ 0 := (tendonStiffness_pos hε).ne'
  refine ⟨?_, by simp [tendonEnergy]⟩
  have h := ((((hasDerivAt_tendonExponent l ε).exp).sub_const
      (exp (tendonStiffness ε * (1 - c2)))).const_mul (c1 / tendonStiffness ε)).sub
    (((hasDerivAt_id l).sub_const 1).const_mul c3)
  convert h using 1
  unfold tendonForce
  field_simp
  ring

/-! ## Passive force–length curve (`curves.rs::PassiveForceLength`)

The curve has two constants, its shape `k` and its strain at peak force `s`
(`PassiveForceLength::shape`, `strain_at_one`). The published curve
(`PassiveForceLength::DE_GROOTE_2016`, the free functions
`passive_force_length` and `passive_energy`) has `k = 4`; the arm's line
muscles take their own (passive round M1: `k = 9.86`, `s = 0.50`). Every
statement below holds for every positive shape and strain. -/

/-- `MIN_NORM_FIBER_LENGTH` in `curves.rs`. -/
def minNormFiberLength : ℝ := 0.2

/-- `rate` in `PassiveForceLength::value`. -/
def passiveRate (k s : ℝ) : ℝ := k / s
/-- `offset` in `PassiveForceLength::value`. -/
def passiveOffset (k s : ℝ) : ℝ := exp (passiveRate k s * (minNormFiberLength - 1.0))
/-- `denominator` in `PassiveForceLength::value`. -/
def passiveDenominator (k s : ℝ) : ℝ := exp k - passiveOffset k s

/-- `PassiveForceLength { shape: k, strain_at_one: s }.value(l).0`. -/
def passiveForceLength (l k s : ℝ) : ℝ :=
  (exp (passiveRate k s * (l - 1.0)) - passiveOffset k s) / passiveDenominator k s

/-- `PassiveForceLength { shape: k, strain_at_one: s }.value(l).1`: the slope the
Rust function returns. -/
def passiveForceLengthSlope (l k s : ℝ) : ℝ :=
  passiveRate k s * exp (passiveRate k s * (l - 1.0)) / passiveDenominator k s

/-- `PassiveForceLength { shape: k, strain_at_one: s }.energy(l)`. -/
def passiveEnergy (l k s : ℝ) : ℝ :=
  ((exp (passiveRate k s * (l - 1.0)) - passiveOffset k s) / passiveRate k s
      - passiveOffset k s * (l - minNormFiberLength)) / passiveDenominator k s

lemma passiveRate_pos {k s : ℝ} (hk : 0 < k) (hs : 0 < s) : 0 < passiveRate k s := by
  unfold passiveRate
  exact div_pos hk hs

lemma passiveDenominator_pos {k s : ℝ} (hk : 0 < k) (hs : 0 < s) :
    0 < passiveDenominator k s := by
  have hr := passiveRate_pos hk hs
  unfold passiveDenominator passiveOffset
  rw [sub_pos, exp_lt_exp]
  have h : minNormFiberLength - 1.0 = -(4 / 5 : ℝ) := by unfold minNormFiberLength; norm_num
  rw [h]
  nlinarith

/-- **Passive fibre force rises strictly with fibre length.** Rust item:
`muscle::curves::PassiveForceLength::value`. -/
theorem passiveForceLength_strictMono {k s : ℝ} (hk : 0 < k) (hs : 0 < s) :
    StrictMono (fun l => passiveForceLength l k s) := by
  intro a b hab
  have hr := passiveRate_pos hk hs
  have hd := passiveDenominator_pos hk hs
  have hexp : exp (passiveRate k s * (a - 1.0)) < exp (passiveRate k s * (b - 1.0)) :=
    exp_lt_exp.mpr (by nlinarith)
  simp only [passiveForceLength]
  rw [div_lt_div_iff_of_pos_right hd]
  linarith

/-- **The passive curve passes through its two defining points.** It is exactly
zero at normalised fibre length 0.2 and exactly one at a fibre strain equal to
the strain parameter. Rust item: `muscle::curves::PassiveForceLength::value`. -/
theorem passiveForceLength_reference_points {k s : ℝ} (hk : 0 < k) (hs : 0 < s) :
    passiveForceLength minNormFiberLength k s = 0 ∧ passiveForceLength (1 + s) k s = 1 := by
  constructor
  · simp [passiveForceLength, passiveOffset]
  · have h1 : (1 : ℝ) + s - 1.0 = s := by norm_num
    have h : passiveRate k s * (1 + s - 1.0) = k := by
      rw [h1]
      unfold passiveRate
      field_simp
    unfold passiveForceLength
    rw [h]
    exact div_self (passiveDenominator_pos hk hs).ne'

lemma hasDerivAt_passiveExponent (l k s : ℝ) :
    HasDerivAt (fun l : ℝ => passiveRate k s * (l - 1.0)) (passiveRate k s) l := by
  simpa using ((hasDerivAt_id l).sub_const 1.0).const_mul (passiveRate k s)

/-- **The slope returned by `PassiveForceLength::value` is the derivative of the
multiplier.** The tissue fibre law uses this slope as its stiffness. Rust item:
`muscle::curves::PassiveForceLength::value` (second component). -/
theorem hasDerivAt_passiveForceLength (l k s : ℝ) :
    HasDerivAt (fun l => passiveForceLength l k s) (passiveForceLengthSlope l k s) l := by
  have h := (((hasDerivAt_passiveExponent l k s).exp).sub_const (passiveOffset k s)).div_const
    (passiveDenominator k s)
  convert h using 1
  unfold passiveForceLengthSlope
  ring

/-- **`PassiveForceLength::energy` is the area under the passive curve from its
zero.** Its derivative with respect to length is the passive force, and it is
zero at normalised length 0.2. Rust item: `muscle::curves::PassiveForceLength::energy`. -/
theorem passiveEnergy_antiderivative {k s : ℝ} (hk : 0 < k) (hs : 0 < s) (l : ℝ) :
    HasDerivAt (fun l => passiveEnergy l k s) (passiveForceLength l k s) l ∧
      passiveEnergy minNormFiberLength k s = 0 := by
  have hr : passiveRate k s ≠ 0 := (passiveRate_pos hk hs).ne'
  refine ⟨?_, by simp [passiveEnergy, passiveOffset]⟩
  have h := (((((hasDerivAt_passiveExponent l k s).exp).sub_const (passiveOffset k s)).div_const
      (passiveRate k s)).sub
    (((hasDerivAt_id l).sub_const minNormFiberLength).const_mul (passiveOffset k s))).div_const
      (passiveDenominator k s)
  convert h using 1
  unfold passiveForceLength
  field_simp

/-! ## Active force–length curve (`curves.rs::active_force_length`) -/

/-- `ACTIVE[0]` in `curves.rs`: `(b1, b2, b3, b4)` of the first term. -/
def b11 : ℝ := 0.8150671134243542
def b21 : ℝ := 1.055033428970575
def b31 : ℝ := 0.162384573599574
def b41 : ℝ := 0.063303448465465
/-- `ACTIVE[1]` in `curves.rs`: `(b1, b2, b3, b4)` of the second term. -/
def b12 : ℝ := 0.433004984392647
def b22 : ℝ := 0.716775413397760
def b32 : ℝ := -0.029947116970696
def b42 : ℝ := 0.200356847296188
/-- `ACTIVE[2]` in `curves.rs`: `(b1, b2, b3, b4)` of the third term. -/
def b13 : ℝ := 0.1
def b23 : ℝ := 1.0
def b33 : ℝ := 0.353553390593274
def b43 : ℝ := 0.0

/-- One Gaussian-like term of `active_force_length`: `b1 * exp(-0.5 * u * u)`
with `u = (l - b2) / (b3 + b4 * l)`.

Where the width `b3 + b4 * l` is zero the Rust code divides a non-zero number
by zero, obtains ±∞, and `exp(-∞)` is 0. Real division by zero is defined as 0
in Lean, which would give the wrong value `b1` there, so that single point is
written out explicitly. The value 0 is also the limit of the term as the width
tends to zero (see `continuous_activeTerm`). -/
def activeTerm (b1 b2 b3 b4 l : ℝ) : ℝ :=
  if b3 + b4 * l = 0 then 0
  else b1 * exp (-0.5 * ((l - b2) / (b3 + b4 * l)) * ((l - b2) / (b3 + b4 * l)))

/-- The slope contribution of one term: `-(term * u * du)` with
`du = (width - (l - b2) * b4) / (width * width)`. -/
def activeTermSlope (b1 b2 b3 b4 l : ℝ) : ℝ :=
  -(activeTerm b1 b2 b3 b4 l * ((l - b2) / (b3 + b4 * l))
      * ((b3 + b4 * l - (l - b2) * b4) / ((b3 + b4 * l) * (b3 + b4 * l))))

/-- `active_force_length(l).0`. -/
def activeForceLength (l : ℝ) : ℝ :=
  activeTerm b11 b21 b31 b41 l + activeTerm b12 b22 b32 b42 l + activeTerm b13 b23 b33 b43 l

/-- `active_force_length(l).1`: the slope the Rust function returns. -/
def activeForceLengthSlope (l : ℝ) : ℝ :=
  activeTermSlope b11 b21 b31 b41 l + activeTermSlope b12 b22 b32 b42 l
    + activeTermSlope b13 b23 b33 b43 l

lemma activeTerm_nonneg {b1 : ℝ} (hb : 0 ≤ b1) (b2 b3 b4 l : ℝ) :
    0 ≤ activeTerm b1 b2 b3 b4 l := by
  unfold activeTerm
  split_ifs
  · exact le_rfl
  · positivity

lemma activeTerm_le {b1 : ℝ} (hb : 0 ≤ b1) (b2 b3 b4 l : ℝ) :
    activeTerm b1 b2 b3 b4 l ≤ b1 := by
  unfold activeTerm
  split_ifs
  · exact hb
  · have hneg : -0.5 * ((l - b2) / (b3 + b4 * l)) * ((l - b2) / (b3 + b4 * l)) ≤ 0 := by
      have h := mul_self_nonneg ((l - b2) / (b3 + b4 * l))
      have h2 : -0.5 * ((l - b2) / (b3 + b4 * l)) * ((l - b2) / (b3 + b4 * l))
          = -(1 / 2) * (((l - b2) / (b3 + b4 * l)) * ((l - b2) / (b3 + b4 * l))) := by
        norm_num
        ring
      rw [h2]
      linarith
    have hexp := exp_le_one_iff.mpr hneg
    nlinarith

lemma activeTerm_pos {b1 b3 b4 l : ℝ} (hb : 0 < b1) (b2 : ℝ) (hw : b3 + b4 * l ≠ 0) :
    0 < activeTerm b1 b2 b3 b4 l := by
  unfold activeTerm
  rw [if_neg hw]
  positivity

lemma b11_pos : 0 < b11 := by unfold b11; norm_num
lemma b12_pos : 0 < b12 := by unfold b12; norm_num
lemma b13_pos : 0 < b13 := by unfold b13; norm_num

lemma width3_ne (l : ℝ) : b33 + b43 * l ≠ 0 := by
  unfold b33 b43
  norm_num

/-- **The active force–length multiplier is strictly positive and bounded.** It
lies in `(0, b11 + b12 + b13]` for every fibre length. Positivity is what makes
the division by `activation × active_force_length` in
`MuscleParameters::tendon_force_rate` legitimate whenever activation is
positive. Rust item: `muscle::curves::active_force_length`. -/
theorem activeForceLength_bounds (l : ℝ) :
    0 < activeForceLength l ∧ activeForceLength l ≤ b11 + b12 + b13 := by
  unfold activeForceLength
  have h1 := activeTerm_nonneg b11_pos.le b21 b31 b41 l
  have h2 := activeTerm_nonneg b12_pos.le b22 b32 b42 l
  have h3 := activeTerm_pos b13_pos b23 (width3_ne l)
  have u1 := activeTerm_le b11_pos.le b21 b31 b41 l
  have u2 := activeTerm_le b12_pos.le b22 b32 b42 l
  have u3 := activeTerm_le b13_pos.le b23 b33 b43 l
  constructor <;> linarith

lemma hasDerivAt_activeTerm (b1 b2 : ℝ) {b3 b4 l : ℝ} (hw : b3 + b4 * l ≠ 0) :
    HasDerivAt (activeTerm b1 b2 b3 b4) (activeTermSlope b1 b2 b3 b4 l) l := by
  have hu : HasDerivAt (fun l : ℝ => (l - b2) / (b3 + b4 * l))
      ((b3 + b4 * l - (l - b2) * b4) / ((b3 + b4 * l) * (b3 + b4 * l))) l := by
    have hn : HasDerivAt (fun l : ℝ => l - b2) 1 l := (hasDerivAt_id l).sub_const b2
    have hd : HasDerivAt (fun l : ℝ => b3 + b4 * l) b4 l := by
      simpa using ((hasDerivAt_id l).const_mul b4).const_add b3
    convert hn.div hd hw using 1
    rw [sq]
    ring
  have hsmooth : HasDerivAt
      (fun l : ℝ => b1 * exp (-0.5 * ((l - b2) / (b3 + b4 * l)) * ((l - b2) / (b3 + b4 * l))))
      (activeTermSlope b1 b2 b3 b4 l) l := by
    have h := (((hu.const_mul (-0.5 : ℝ)).mul hu).exp).const_mul b1
    convert h using 1
    unfold activeTermSlope activeTerm
    rw [if_neg hw]
    norm_num
    ring
  refine hsmooth.congr_of_eventuallyEq ?_
  have hcont : ContinuousAt (fun l : ℝ => b3 + b4 * l) l := by fun_prop
  filter_upwards [hcont.eventually_ne hw] with y hy
  simp [activeTerm, hy]

/-- **The slope returned by `active_force_length` is the derivative of the
multiplier**, at every fibre length where neither of the two length-dependent
Gaussian widths vanishes. Those two excluded lengths are about −2.565 and
0.1495 optimal lengths; every length above 0.15 is covered. The tissue fibre
law uses this slope as its stiffness. Rust item:
`muscle::curves::active_force_length` (second component). -/
theorem hasDerivAt_activeForceLength {l : ℝ} (h1 : b31 + b41 * l ≠ 0)
    (h2 : b32 + b42 * l ≠ 0) :
    HasDerivAt activeForceLength (activeForceLengthSlope l) l :=
  ((hasDerivAt_activeTerm b11 b21 h1).add (hasDerivAt_activeTerm b12 b22 h2)).add
    (hasDerivAt_activeTerm b13 b23 (width3_ne l))

/-- Every fibre length above 0.15 optimal lengths satisfies the hypotheses of
`hasDerivAt_activeForceLength`. -/
lemma active_widths_ne {l : ℝ} (hl : 0.15 ≤ l) :
    b31 + b41 * l ≠ 0 ∧ b32 + b42 * l ≠ 0 := by
  have hl' : (3 / 20 : ℝ) ≤ l := by norm_num at hl ⊢; exact hl
  constructor
  · have : 0 < b31 + b41 * l := by unfold b31 b41; norm_num; nlinarith
    exact this.ne'
  · have : 0 < b32 + b42 * l := by unfold b32 b42; norm_num; nlinarith
    exact this.ne'

/-- A term is continuous everywhere, including where its width vanishes,
provided the width does not vanish at the centre `b2` of the term. -/
lemma continuous_activeTerm (b1 b2 b3 b4 : ℝ) (hcentre : b3 + b4 * b2 ≠ 0) :
    Continuous (activeTerm b1 b2 b3 b4) := by
  rw [continuous_iff_continuousAt]
  intro l
  by_cases hw : b3 + b4 * l = 0
  · -- The width vanishes at `l`: squeeze the term between 0 and a continuous bound.
    have hl : l ≠ b2 := by
      rintro rfl
      exact hcentre hw
    have hval : activeTerm b1 b2 b3 b4 l = 0 := by simp [activeTerm, hw]
    set g : ℝ → ℝ := fun y =>
      |b1| * (2 * (b3 + b4 * y) ^ 2 / (2 * (b3 + b4 * y) ^ 2 + (y - b2) ^ 2)) with hg
    have hden : 2 * (b3 + b4 * l) ^ 2 + (l - b2) ^ 2 ≠ 0 := by
      have : 0 < (l - b2) ^ 2 := by
        have := sub_ne_zero.mpr hl
        positivity
      positivity
    have hgcont : ContinuousAt g l := by
      apply ContinuousAt.mul continuousAt_const
      apply ContinuousAt.div
      · fun_prop
      · fun_prop
      · exact hden
    have hg0 : g l = 0 := by simp [hg, hw]
    have hbound : ∀ y, ‖activeTerm b1 b2 b3 b4 y‖ ≤ g y := by
      intro y
      simp only [hg, norm_eq_abs]
      by_cases hy : b3 + b4 * y = 0
      · simp [activeTerm, hy]
      · have hw2 : 0 < (b3 + b4 * y) ^ 2 := by positivity
        set u := (y - b2) / (b3 + b4 * y) with hu
        have hterm : activeTerm b1 b2 b3 b4 y = b1 * exp (-(u * u / 2)) := by
          simp only [activeTerm, if_neg hy]
          congr 2
          norm_num
          ring
        have hx : 0 ≤ u * u / 2 := div_nonneg (mul_self_nonneg u) (by norm_num)
        have h1 : 1 + u * u / 2 ≤ exp (u * u / 2) := by
          linarith [add_one_le_exp (u * u / 2)]
        have hexp : exp (-(u * u / 2)) ≤ (1 + u * u / 2)⁻¹ := by
          rw [exp_neg]
          exact inv_anti₀ (by positivity) h1
        have hfrac : (1 + u * u / 2)⁻¹
            = 2 * (b3 + b4 * y) ^ 2 / (2 * (b3 + b4 * y) ^ 2 + (y - b2) ^ 2) := by
          rw [hu]
          have hy' : b3 + b4 * y ≠ 0 := hy
          have hsum : 1 + (y - b2) / (b3 + b4 * y) * ((y - b2) / (b3 + b4 * y)) / 2
              = (2 * (b3 + b4 * y) ^ 2 + (y - b2) ^ 2) / (2 * (b3 + b4 * y) ^ 2) := by
            field_simp
            ring
          rw [hsum, inv_div]
        rw [hterm, abs_mul, abs_of_pos (exp_pos _), ← hfrac]
        exact mul_le_mul_of_nonneg_left hexp (abs_nonneg b1)
    have htend : Tendsto g (𝓝 l) (𝓝 0) := by
      have := hgcont.tendsto
      rwa [hg0] at this
    have := squeeze_zero_norm hbound htend
    rw [ContinuousAt, hval]
    exact this
  · exact (hasDerivAt_activeTerm b1 b2 hw).continuousAt

/-- The active force–length multiplier is continuous at every fibre length,
including the two lengths where a Gaussian width vanishes. This is the
property the bisection in `MuscleParameters::equilibrium` needs from it. -/
theorem continuous_activeForceLength : Continuous activeForceLength := by
  unfold activeForceLength
  refine ((continuous_activeTerm b11 b21 b31 b41 ?_).add
    (continuous_activeTerm b12 b22 b32 b42 ?_)).add
    (continuous_activeTerm b13 b23 b33 b43 ?_)
  · unfold b31 b41 b21; norm_num
  · unfold b32 b42 b22; norm_num
  · unfold b33 b43 b23; norm_num

/-! ## Activation dynamics (`activation.rs::activation_rate`) -/

/-- The factor multiplying `(e - a)` in `activation_rate`. -/
def activationGain (a e τa τd b : ℝ) : ℝ :=
  (0.5 * tanh (b * (e - a)) + 0.5) / (τa * (0.5 + 1.5 * a))
    + (0.5 - 0.5 * tanh (b * (e - a))) * (0.5 + 1.5 * a) / τd

/-- `activation_rate(a, e, activation_time, deactivation_time, smoothing)`. -/
def activationRate (a e τa τd b : ℝ) : ℝ := activationGain a e τa τd b * (e - a)

lemma tanh_bounds (x : ℝ) : -1 < tanh x ∧ tanh x < 1 := by
  rw [tanh_eq_sinh_div_cosh]
  have hc := cosh_pos x
  constructor
  · rw [lt_div_iff₀ hc]
    have h := sinh_lt_cosh (-x)
    rw [sinh_neg, cosh_neg] at h
    linarith
  · rw [div_lt_one hc]
    exact sinh_lt_cosh x

lemma activationGain_pos {a τa τd : ℝ} (e b : ℝ) (hτa : 0 < τa) (hτd : 0 < τd)
    (ha : 0 ≤ a) : 0 < activationGain a e τa τd b := by
  obtain ⟨hlo, hhi⟩ := tanh_bounds (b * (e - a))
  have hscale : (0 : ℝ) < 0.5 + 1.5 * a := by norm_num; linarith
  have hup : (0 : ℝ) < 0.5 * tanh (b * (e - a)) + 0.5 := by norm_num; linarith
  have hdown : (0 : ℝ) < 0.5 - 0.5 * tanh (b * (e - a)) := by norm_num; linarith
  unfold activationGain
  positivity

/-- **Activation always moves towards excitation, and rests only when they are
equal.** For positive time constants, non-negative activation and any
smoothing, the rate is positive exactly when activation is below excitation,
zero exactly when they are equal, and negative exactly when activation is
above excitation. Rust item: `muscle::activation::activation_rate`. -/
theorem activationRate_sign {a τa τd : ℝ} (e b : ℝ) (hτa : 0 < τa) (hτd : 0 < τd)
    (ha : 0 ≤ a) :
    (0 < activationRate a e τa τd b ↔ a < e) ∧
      (activationRate a e τa τd b = 0 ↔ a = e) ∧
      (activationRate a e τa τd b < 0 ↔ e < a) := by
  have hg := activationGain_pos e b hτa hτd ha
  unfold activationRate
  refine ⟨?_, ?_, ?_⟩
  · rw [mul_pos_iff_of_pos_left hg, sub_pos]
  · rw [mul_eq_zero, or_iff_right hg.ne', sub_eq_zero, eq_comm]
  · constructor
    · intro h
      by_contra hn
      push_neg at hn
      have := mul_nonneg hg.le (sub_nonneg.mpr hn)
      linarith
    · intro h
      exact mul_neg_of_pos_of_neg hg (sub_neg.mpr h)

/-- **Activation cannot leave the interval from 0 to 1.** For an excitation
between 0 and 1, positive time constants and any smoothing, the rate is not
negative at activation 0 and not positive at activation 1, so the state is
pushed back inside at both ends. `MuscleParameters::check_inputs` rejects
activations outside this interval, so the integrated state must stay in it.
Rust item: `muscle::activation::activation_rate`. -/
theorem activation_stays_in_unit_interval {e τa τd : ℝ} (b : ℝ) (hτa : 0 < τa)
    (hτd : 0 < τd) (he0 : 0 ≤ e) (he1 : e ≤ 1) :
    0 ≤ activationRate 0 e τa τd b ∧ activationRate 1 e τa τd b ≤ 0 := by
  have hg0 := activationGain_pos e b hτa hτd (le_refl (0 : ℝ))
  have hg1 := activationGain_pos e b hτa hτd (zero_le_one' ℝ)
  unfold activationRate
  constructor
  · exact mul_nonneg hg0.le (by linarith)
  · exact mul_nonpos_of_nonneg_of_nonpos hg1.le (by linarith)

/-! ## Pennation geometry (`unit.rs::MuscleParameters::geometry`) -/

/-- **With constant fibre width, fibre length changes at `cos α` times the rate
of the fibre's length along the tendon.** If the along-tendon length `x` is
positive and changes at rate `x'`, the fibre length `√(x² + w²)` changes at
rate `(x / √(x² + w²)) · x'`, and `x / √(x² + w²)` is the cosine of the
pennation angle that `geometry` returns (`along_tendon / fiber_length`), which
lies in `(0, 1]`. `rigid_tendon` uses this as
`fiber_velocity = mt_velocity * cos_pennation`, and `tendon_force_rate` as
`tendon_velocity = mt_velocity - fiber_velocity / cos_pennation`. Rust item:
`muscle::unit::MuscleParameters::geometry`. -/
theorem pennation_fibre_velocity {x : ℝ → ℝ} {x' t : ℝ} (w : ℝ)
    (hx : HasDerivAt x x' t) (hpos : 0 < x t) :
    HasDerivAt (fun s => sqrt (x s ^ 2 + w ^ 2)) (x t / sqrt (x t ^ 2 + w ^ 2) * x') t ∧
      0 < x t / sqrt (x t ^ 2 + w ^ 2) ∧ x t / sqrt (x t ^ 2 + w ^ 2) ≤ 1 := by
  have hsum : 0 < x t ^ 2 + w ^ 2 := add_pos_of_pos_of_nonneg (pow_pos hpos 2) (sq_nonneg w)
  have hroot : 0 < sqrt (x t ^ 2 + w ^ 2) := sqrt_pos.mpr hsum
  refine ⟨?_, div_pos hpos hroot, ?_⟩
  · have hsq : HasDerivAt (fun s => x s ^ 2 + w ^ 2) (x' * x t + x t * x') t := by
      have h := (hx.mul hx).add_const (w ^ 2)
      simpa only [sq] using h
    convert hsq.sqrt hsum.ne' using 1
    field_simp
    ring
  · rw [div_le_one hroot]
    calc x t = sqrt (x t ^ 2) := (sqrt_sq hpos.le).symm
      _ ≤ sqrt (x t ^ 2 + w ^ 2) := sqrt_le_sqrt (by nlinarith [sq_nonneg w])

/-! ## Fibre–tendon balance (`unit.rs::MuscleParameters::equilibrium`) -/

/-- The fields of `MuscleParameters` that enter the fibre–tendon balance. -/
structure MuscleParameters where
  /-- `optimal_fiber_length`, metres. -/
  optimalFiberLength : ℝ
  /-- `tendon_slack_length`, metres. -/
  tendonSlackLength : ℝ
  /-- `pennation_at_optimal`, radians. -/
  pennationAtOptimal : ℝ
  /-- `max_contraction_velocity`, optimal fibre lengths per second. -/
  maxContractionVelocity : ℝ
  /-- `passive_force_length.shape`. -/
  passiveShape : ℝ
  /-- `passive_force_length.strain_at_one`. -/
  passiveStrain : ℝ
  /-- `tendon_strain_at_one_norm_force`. -/
  tendonStrain : ℝ

namespace MuscleParameters

variable (P : MuscleParameters)

/-- `fiber_width()`: the constant perpendicular width of the fibres. -/
def fiberWidth : ℝ := P.optimalFiberLength * sin P.pennationAtOptimal

/-- `along_tendon` in `geometry`, for the tendon length that carries the
normalised tendon force `F`. -/
def alongTendon (lMT F : ℝ) : ℝ := lMT - P.tendonSlackLength * tendonLength F P.tendonStrain

/-- `fiber_length` in `geometry`: `along_tendon.hypot(fiber_width)`. -/
def fiberLength (lMT F : ℝ) : ℝ := sqrt (P.alongTendon lMT F ^ 2 + P.fiberWidth ^ 2)

/-- `cos_pennation` in `geometry`. -/
def cosPennation (lMT F : ℝ) : ℝ := P.alongTendon lMT F / P.fiberLength lMT F

/-- The fibre force as a function of normalised fibre length `x` and normalised
fibre velocity `v`, in units of the maximum isometric force:
`a * active_force_length(x) * force_velocity(v) + passive_force_length(x)`. -/
def fibreForce (a x v : ℝ) : ℝ :=
  a * activeForceLength x * forceVelocity v + passiveForceLength x P.passiveShape P.passiveStrain

/-- The fibre force along the tendon, in units of the maximum isometric force,
when the tendon carries the normalised force `F` and is not changing length:
`state.tendon_force / max_isometric_force` in `equilibrium_residual`. -/
def fibreForceAlongTendon (lMT vMT a F : ℝ) : ℝ :=
  P.fibreForce a (P.fiberLength lMT F / P.optimalFiberLength)
      (vMT * P.cosPennation lMT F / (P.maxContractionVelocity * P.optimalFiberLength))
    * P.cosPennation lMT F

/-- `equilibrium_residual`: tendon force minus fibre force along the tendon,
both in units of the maximum isometric force (which the Rust code multiplies in
and divides out again). -/
def equilibriumResidual (lMT vMT a F : ℝ) : ℝ := F - P.fibreForceAlongTendon lMT vMT a F

end MuscleParameters

open MuscleParameters

lemma continuousOn_tendonLength (ε : ℝ) :
    ContinuousOn (fun F => tendonLength F ε) (Ioi (-c3)) := by
  unfold tendonLength
  have hlog : ContinuousOn (fun F : ℝ => log ((F + c3) / c1)) (Ioi (-c3)) := by
    apply ContinuousOn.log
    · fun_prop
    · intro F hF
      have h : 0 < F + c3 := by
        have := mem_Ioi.mp hF
        linarith
      exact (div_pos h c1_pos).ne'
  exact (hlog.div_const _).add continuousOn_const

lemma tendonLength_mono {ε : ℝ} (hε : 0 < ε) {F G : ℝ} (hF : -c3 < F) (hFG : F ≤ G) :
    tendonLength F ε ≤ tendonLength G ε := by
  have hk := tendonStiffness_pos hε
  unfold tendonLength
  have hpos : 0 < (F + c3) / c1 := div_pos (by linarith) c1_pos
  have hle : (F + c3) / c1 ≤ (G + c3) / c1 := by
    rw [div_le_div_iff_of_pos_right c1_pos]
    linarith
  have hlog := log_le_log hpos hle
  have := div_le_div_of_nonneg_right hlog hk.le
  linarith

/-- On a bracket whose upper end still leaves the fibres a positive length
along the tendon, they have a positive length along the tendon throughout. -/
lemma alongTendon_pos (P : MuscleParameters) (hslack : 0 ≤ P.tendonSlackLength)
    (hε : 0 < P.tendonStrain) {lMT lo hi F : ℝ} (hlo : -c3 < lo)
    (hfit : P.tendonSlackLength * tendonLength hi P.tendonStrain < lMT)
    (hF : F ∈ Icc lo hi) : 0 < P.alongTendon lMT F := by
  have hmono := tendonLength_mono hε (lt_of_lt_of_le hlo hF.1) hF.2
  have := mul_le_mul_of_nonneg_left hmono hslack
  unfold alongTendon
  linarith

lemma continuousOn_alongTendon (P : MuscleParameters) (lMT : ℝ) {lo hi : ℝ}
    (hlo : -c3 < lo) : ContinuousOn (P.alongTendon lMT) (Icc lo hi) := by
  have hsub : Icc lo hi ⊆ Ioi (-c3) := fun F hF => lt_of_lt_of_le hlo hF.1
  have h := (continuousOn_tendonLength P.tendonStrain).mono hsub
  unfold alongTendon
  exact continuousOn_const.sub (continuousOn_const.mul h)

/-- The residual that `equilibrium` bisects is continuous on the bracket. -/
lemma continuousOn_equilibriumResidual (P : MuscleParameters)
    (hslack : 0 ≤ P.tendonSlackLength) (hε : 0 < P.tendonStrain) {lMT lo hi : ℝ}
    (vMT a : ℝ) (hlo : -c3 < lo)
    (hfit : P.tendonSlackLength * tendonLength hi P.tendonStrain < lMT) :
    ContinuousOn (P.equilibriumResidual lMT vMT a) (Icc lo hi) := by
  have halong := continuousOn_alongTendon P lMT (hi := hi) hlo
  have hlen : ContinuousOn (P.fiberLength lMT) (Icc lo hi) := by
    unfold fiberLength
    exact ((halong.pow 2).add continuousOn_const).sqrt
  have hlen_ne : ∀ F ∈ Icc lo hi, P.fiberLength lMT F ≠ 0 := by
    intro F hF
    have hpos := alongTendon_pos P hslack hε hlo hfit hF
    have : 0 < P.alongTendon lMT F ^ 2 + P.fiberWidth ^ 2 :=
      add_pos_of_pos_of_nonneg (pow_pos hpos 2) (sq_nonneg _)
    exact (sqrt_pos.mpr this).ne'
  have hcos : ContinuousOn (P.cosPennation lMT) (Icc lo hi) := by
    unfold cosPennation
    exact halong.div hlen hlen_ne
  have hnorm : ContinuousOn (fun F => P.fiberLength lMT F / P.optimalFiberLength)
      (Icc lo hi) := hlen.div_const _
  have hvel : ContinuousOn (fun F => vMT * P.cosPennation lMT F
      / (P.maxContractionVelocity * P.optimalFiberLength)) (Icc lo hi) :=
    (continuousOn_const.mul hcos).div_const _
  have hactive : ContinuousOn
      (fun F => activeForceLength (P.fiberLength lMT F / P.optimalFiberLength)) (Icc lo hi) :=
    continuous_activeForceLength.comp_continuousOn hnorm
  have hfv : Continuous forceVelocity := by
    rw [continuous_iff_continuousAt]
    exact fun v => (hasDerivAt_forceVelocity v).continuousAt
  have hpassive : Continuous (fun l => passiveForceLength l P.passiveShape P.passiveStrain) := by
    rw [continuous_iff_continuousAt]
    exact fun l => (hasDerivAt_passiveForceLength l P.passiveShape P.passiveStrain).continuousAt
  have hforce : ContinuousOn (P.fibreForceAlongTendon lMT vMT a) (Icc lo hi) := by
    unfold fibreForceAlongTendon fibreForce
    exact (((continuousOn_const.mul hactive).mul (hfv.comp_continuousOn hvel)).add
      (hpassive.comp_continuousOn hnorm)).mul hcos
  unfold equilibriumResidual
  exact continuousOn_id.sub hforce

/-- **The bisection in `equilibrium` has a root to find.** Take any bracket
`[lo, hi]` of normalised tendon forces with `lo` above the tendon curve's
asymptote `−c3` (the code starts at `lo = 0`). Suppose the tendon length that
carries `hi` still leaves the fibres a positive length along the tendon (the
code shortens `hi` until this holds, and `geometry` rejects the bracket
otherwise), the residual is negative at `lo` and non-negative at `hi` (the two
sign checks the code makes before it bisects). Then some force in the bracket
makes fibre force along the tendon equal tendon force exactly. Every
sub-bracket the bisection keeps satisfies the same conditions, so it always
contains a balance point. Holds for every pennation angle, velocity and
activation. Rust item: `muscle::unit::MuscleParameters::equilibrium`. -/
theorem equilibrium_exists (P : MuscleParameters) (hslack : 0 ≤ P.tendonSlackLength)
    (hε : 0 < P.tendonStrain) {lMT lo hi : ℝ} (vMT a : ℝ) (hlo : -c3 < lo)
    (hle : lo ≤ hi) (hfit : P.tendonSlackLength * tendonLength hi P.tendonStrain < lMT)
    (hneg : P.equilibriumResidual lMT vMT a lo < 0)
    (hpos : 0 ≤ P.equilibriumResidual lMT vMT a hi) :
    ∃ F ∈ Icc lo hi, P.equilibriumResidual lMT vMT a F = 0 := by
  have hcont := continuousOn_equilibriumResidual P hslack hε vMT a hlo hfit
  obtain ⟨F, hF, hF0⟩ := intermediate_value_Icc hle hcont ⟨hneg.le, hpos⟩
  exact ⟨F, hF, hF0⟩

/-- **The balance point is unique when the fibre force along the tendon does
not rise with tendon force.** If, over a set of tendon forces, a larger tendon
force (a longer tendon, hence shorter fibres) never increases the fibre force
along the tendon, the residual is strictly increasing there and has at most one
root. This is a sufficient condition only: on the falling side of the active
force–length curve a shorter fibre can be stronger, and a muscle with a tendon
that is very long compared with its fibres can then have more than one balance
point. Rust item: `muscle::unit::MuscleParameters::equilibrium`. -/
theorem equilibrium_unique_of_antitone (P : MuscleParameters) {lMT vMT a : ℝ} {s : Set ℝ}
    (hanti : AntitoneOn (P.fibreForceAlongTendon lMT vMT a) s) {F₁ F₂ : ℝ} (h₁ : F₁ ∈ s)
    (h₂ : F₂ ∈ s) (r₁ : P.equilibriumResidual lMT vMT a F₁ = 0)
    (r₂ : P.equilibriumResidual lMT vMT a F₂ = 0) : F₁ = F₂ := by
  unfold equilibriumResidual at r₁ r₂
  rcases lt_trichotomy F₁ F₂ with h | h | h
  · have := hanti h₁ h₂ h.le
    linarith
  · exact h
  · have := hanti h₂ h₁ h.le
    linarith

/-- With no pennation the fibre lies along the tendon: its length is the
along-tendon length and the cosine is one. -/
lemma zero_pennation_geometry (P : MuscleParameters) (hα : P.pennationAtOptimal = 0)
    {lMT F : ℝ} (hpos : 0 < P.alongTendon lMT F) :
    P.fiberLength lMT F = P.alongTendon lMT F ∧ P.cosPennation lMT F = 1 := by
  have hlen : P.fiberLength lMT F = P.alongTendon lMT F := by
    unfold fiberLength fiberWidth
    rw [hα, sin_zero, mul_zero]
    simp [sqrt_sq hpos.le]
  refine ⟨hlen, ?_⟩
  unfold cosPennation
  rw [hlen]
  exact div_self hpos.ne'

/-- **Without pennation, the balance point is unique whenever fibre force does
not fall as the fibre lengthens over the bracket.** The condition is on the
fibre force `a · f_active(x) · f_velocity + f_passive(x)` as a function of
normalised fibre length `x`, over the fibre lengths the bracket `[lo, hi]`
spans. It holds on the rising side of the active curve and wherever passive
force rises faster than active force falls. Rust item:
`muscle::unit::MuscleParameters::equilibrium`. -/
theorem equilibrium_unique_zero_pennation (P : MuscleParameters)
    (hα : P.pennationAtOptimal = 0) (hopt : 0 < P.optimalFiberLength)
    (hslack : 0 ≤ P.tendonSlackLength) (hε : 0 < P.tendonStrain) {lMT vMT a lo hi : ℝ}
    (hlo : -c3 < lo)
    (hfit : P.tendonSlackLength * tendonLength hi P.tendonStrain < lMT)
    (hmono : MonotoneOn
      (fun x => P.fibreForce a x (vMT / (P.maxContractionVelocity * P.optimalFiberLength)))
      (Icc (P.alongTendon lMT hi / P.optimalFiberLength)
        (P.alongTendon lMT lo / P.optimalFiberLength)))
    {F₁ F₂ : ℝ} (h₁ : F₁ ∈ Icc lo hi) (h₂ : F₂ ∈ Icc lo hi)
    (r₁ : P.equilibriumResidual lMT vMT a F₁ = 0)
    (r₂ : P.equilibriumResidual lMT vMT a F₂ = 0) : F₁ = F₂ := by
  -- Along-tendon length falls as tendon force rises.
  have halong : ∀ {F G : ℝ}, F ∈ Icc lo hi → F ≤ G →
      P.alongTendon lMT G ≤ P.alongTendon lMT F := by
    intro F G hF hFG
    have hmono' := tendonLength_mono hε (lt_of_lt_of_le hlo hF.1) hFG
    have := mul_le_mul_of_nonneg_left hmono' hslack
    unfold alongTendon
    linarith
  have hmem : ∀ {F : ℝ}, F ∈ Icc lo hi → P.alongTendon lMT F / P.optimalFiberLength ∈
      Icc (P.alongTendon lMT hi / P.optimalFiberLength)
        (P.alongTendon lMT lo / P.optimalFiberLength) := by
    intro F hF
    constructor
    · exact div_le_div_of_nonneg_right (halong hF hF.2) hopt.le
    · exact div_le_div_of_nonneg_right (halong (left_mem_Icc.mpr (hF.1.trans hF.2)) hF.1)
        hopt.le
  have hform : ∀ {F : ℝ}, F ∈ Icc lo hi → P.fibreForceAlongTendon lMT vMT a F =
      P.fibreForce a (P.alongTendon lMT F / P.optimalFiberLength)
        (vMT / (P.maxContractionVelocity * P.optimalFiberLength)) := by
    intro F hF
    obtain ⟨hlen, hcos⟩ :=
      zero_pennation_geometry P hα (alongTendon_pos P hslack hε hlo hfit hF)
    unfold fibreForceAlongTendon
    rw [hlen, hcos, mul_one, mul_one]
  refine equilibrium_unique_of_antitone P (s := Icc lo hi) ?_ h₁ h₂ r₁ r₂
  intro F hF G hG hFG
  rw [hform hF, hform hG]
  exact hmono (hmem hG) (hmem hF) (div_le_div_of_nonneg_right (halong hF hFG) hopt.le)

/-- **The fibre velocity chosen by `tendon_force_rate` balances the forces.**
Given positive activation and a non-zero pennation cosine, the function
computes the multiplier `(F / cos α − f_passive) / (a · f_active)` and takes
the fibre velocity from `force_velocity_inverse`. With that velocity the fibre
force along the tendon equals the tendon force `F` exactly, for every `F`.
Rust item: `muscle::unit::MuscleParameters::tendon_force_rate`. -/
theorem tendonForceRate_balances (P : MuscleParameters) {a cosα : ℝ} (x F : ℝ)
    (ha : 0 < a) (hcos : cosα ≠ 0) :
    P.fibreForce a x (forceVelocityInverse
        ((F / cosα - passiveForceLength x P.passiveShape P.passiveStrain) / (a * activeForceLength x)))
      * cosα = F := by
  have hact : 0 < activeForceLength x := (activeForceLength_bounds x).1
  have hne : a * activeForceLength x ≠ 0 := (mul_pos ha hact).ne'
  unfold fibreForce
  rw [(forceVelocity_inverse 0 _).2]
  field_simp
  ring

end

end Kenoma.Muscle
