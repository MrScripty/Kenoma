/-
Time-stepping rules on linear test problems: what each rule does to the energy
of the oscillator `ẍ = −ω²x` and to the linear test equation `y' = λy`.

Rust sources: `crates/biomech/src/integrate.rs` (`rk4_step`, `dopri5`,
`tr_bdf2`), `crates/biomech_labs/src/labs/rigid/time_stepping.rs` (the
explicit and semi-implicit Euler rules of `TimeSteppingLab::step`) and
`crates/biomech/src/tissue/dynamics.rs` (the tissue's integrators,
`Integrator`).
-/
import Mathlib

namespace Kenoma.TimeStepping

open Real Filter Topology

noncomputable section

/-! ## The oscillator and the two Euler rules -/

/-- Energy per unit mass of the oscillator `ẍ = −ω²x` at position `x`, speed `v`. -/
def energy (ω x v : ℝ) : ℝ := v ^ 2 / 2 + ω ^ 2 * x ^ 2 / 2

/-- One explicit Euler step, `[angle + h * speed, speed + h * acceleration]`
(method 0 of `TimeSteppingLab::step`), with acceleration `−ω² x`. -/
def explicitEuler (ω h : ℝ) (s : ℝ × ℝ) : ℝ × ℝ :=
  (s.1 + h * s.2, s.2 + h * (-(ω ^ 2) * s.1))

/-- One semi-implicit Euler step (method 1 of `TimeSteppingLab::step`):
`new_speed = speed + h * acceleration`, then `[angle + h * new_speed, new_speed]`. -/
def semiImplicitEuler (ω h : ℝ) (s : ℝ × ℝ) : ℝ × ℝ :=
  (s.1 + h * (s.2 + h * (-(ω ^ 2) * s.1)), s.2 + h * (-(ω ^ 2) * s.1))

/-- **Explicit Euler multiplies the oscillator's energy by exactly `1 + h²ω²`
every step.** After `n` steps the energy is `(1 + h²ω²)ⁿ` times its starting
value, so it grows without bound for every step size: the growth shown by the
time-stepping lab is the rule's own error, not physics. Rust item:
`biomech_labs::labs::rigid::time_stepping::TimeSteppingLab::step` (method 0). -/
theorem explicitEuler_energy (ω h : ℝ) (s : ℝ × ℝ) (n : ℕ) :
    energy ω ((explicitEuler ω h)^[n] s).1 ((explicitEuler ω h)^[n] s).2
      = (1 + h ^ 2 * ω ^ 2) ^ n * energy ω s.1 s.2 := by
  induction n generalizing s with
  | zero => simp
  | succ n ih =>
    have step : energy ω (explicitEuler ω h s).1 (explicitEuler ω h s).2
        = (1 + h ^ 2 * ω ^ 2) * energy ω s.1 s.2 := by
      simp only [explicitEuler, energy]
      ring
    rw [Function.iterate_succ_apply, ih, step]
    ring

/-- The quantity semi-implicit Euler conserves on the oscillator. -/
def modifiedEnergy (ω h x v : ℝ) : ℝ := v ^ 2 / 2 + ω ^ 2 * x ^ 2 / 2 - h * ω ^ 2 * x * v / 2

/-- **Semi-implicit Euler conserves the modified energy
`½v² + ½ω²x² − ½hω²xv` exactly**, step after step, for every step size. Rust
item: `biomech_labs::labs::rigid::time_stepping::TimeSteppingLab::step`
(method 1). -/
theorem semiImplicitEuler_modifiedEnergy (ω h : ℝ) (s : ℝ × ℝ) (n : ℕ) :
    modifiedEnergy ω h ((semiImplicitEuler ω h)^[n] s).1 ((semiImplicitEuler ω h)^[n] s).2
      = modifiedEnergy ω h s.1 s.2 := by
  induction n generalizing s with
  | zero => simp
  | succ n ih =>
    have step : modifiedEnergy ω h (semiImplicitEuler ω h s).1 (semiImplicitEuler ω h s).2
        = modifiedEnergy ω h s.1 s.2 := by
      simp only [semiImplicitEuler, modifiedEnergy]
      ring
    rw [Function.iterate_succ_apply, ih, step]

/-- **Semi-implicit Euler keeps the oscillator's energy bounded for all time
when `hω < 2`.** After any number of steps the true energy is at most
`(2 + hω)/(2 − hω)` times its starting value: the error oscillates and never
accumulates, which is why the lab's semi-implicit energy trace stays level.
Rust item: `biomech_labs::labs::rigid::time_stepping::TimeSteppingLab::step`
(method 1). -/
theorem semiImplicitEuler_energy_bounded {ω h : ℝ} (hω : 0 ≤ ω) (hh : 0 ≤ h)
    (hstable : h * ω < 2) (s : ℝ × ℝ) (n : ℕ) :
    energy ω ((semiImplicitEuler ω h)^[n] s).1 ((semiImplicitEuler ω h)^[n] s).2
      ≤ (2 + h * ω) / (2 - h * ω) * energy ω s.1 s.2 := by
  have hhω : 0 ≤ h * ω := mul_nonneg hh hω
  have lower : ∀ x v : ℝ, (1 - h * ω / 2) * energy ω x v ≤ modifiedEnergy ω h x v := by
    intro x v
    have hid : modifiedEnergy ω h x v - (1 - h * ω / 2) * energy ω x v
        = h * ω * (v - ω * x) ^ 2 / 4 := by
      unfold modifiedEnergy energy
      ring
    have hnn : 0 ≤ h * ω * (v - ω * x) ^ 2 / 4 := by positivity
    linarith
  have upper : ∀ x v : ℝ, modifiedEnergy ω h x v ≤ (1 + h * ω / 2) * energy ω x v := by
    intro x v
    have hid : (1 + h * ω / 2) * energy ω x v - modifiedEnergy ω h x v
        = h * ω * (v + ω * x) ^ 2 / 4 := by
      unfold modifiedEnergy energy
      ring
    have hnn : 0 ≤ h * ω * (v + ω * x) ^ 2 / 4 := by positivity
    linarith
  have hcons := semiImplicitEuler_modifiedEnergy ω h s n
  have h1 := lower ((semiImplicitEuler ω h)^[n] s).1 ((semiImplicitEuler ω h)^[n] s).2
  have h2 := upper s.1 s.2
  have hden : 0 < 2 - h * ω := by linarith
  rw [div_mul_eq_mul_div, le_div_iff₀ hden]
  nlinarith

/-! ## Classical Runge–Kutta (`integrate.rs::rk4_step`) -/

/-- `rk4_step` for an autonomous system `dy/dt = f(y)`, on any real vector space. -/
def rk4Step {V : Type*} [AddCommGroup V] [Module ℝ V] (f : V → V) (h : ℝ) (y : V) : V :=
  let k1 := f y
  let k2 := f (y + (0.5 * h) • k1)
  let k3 := f (y + (0.5 * h) • k2)
  let k4 := f (y + h • k3)
  y + (h / 6) • (k1 + (2 : ℝ) • k2 + (2 : ℝ) • k3 + k4)

/-- **One `rk4_step` on `y' = λy` multiplies `y` by the degree-four Taylor
polynomial of `e^{hλ}`.** This is the closed form of a step on the linear test
equation and the reason the method is fourth-order accurate on it. Rust item:
`integrate::rk4_step`. -/
theorem rk4_linear_step (lam h y : ℝ) :
    rk4Step (fun y : ℝ => lam * y) h y
      = (1 + h * lam + (h * lam) ^ 2 / 2 + (h * lam) ^ 3 / 6 + (h * lam) ^ 4 / 24) * y := by
  simp only [rk4Step, smul_eq_mul]
  rw [show (0.5 : ℝ) = 1 / 2 by norm_num]
  ring

/-- **One `rk4_step` multiplies the oscillator's energy by exactly
`1 − (hω)⁶/72 + (hω)⁸/576`.** The factor is at most one whenever `hω ≤ 2√2`,
so within that limit the rule can only lose energy, never invent it, and for
small steps the loss per step is about `(hω)⁶/72`. Rust item:
`integrate::rk4_step`. -/
theorem rk4_oscillator_energy (ω h : ℝ) (s : ℝ × ℝ) :
    energy ω (rk4Step (fun s : ℝ × ℝ => (s.2, -(ω ^ 2) * s.1)) h s).1
        (rk4Step (fun s : ℝ × ℝ => (s.2, -(ω ^ 2) * s.1)) h s).2
      = (1 - (h * ω) ^ 6 / 72 + (h * ω) ^ 8 / 576) * energy ω s.1 s.2 ∧
    ((h * ω) ^ 2 ≤ 8 → 1 - (h * ω) ^ 6 / 72 + (h * ω) ^ 8 / 576 ≤ 1) := by
  constructor
  · simp only [rk4Step, energy, Prod.fst_add, Prod.snd_add, Prod.smul_fst, Prod.smul_snd,
      smul_eq_mul]
    rw [show (0.5 : ℝ) = 1 / 2 by norm_num]
    ring
  · intro hθ
    have h6 : 0 ≤ (h * ω) ^ 6 := by positivity
    nlinarith [mul_nonneg h6 (sub_nonneg.mpr hθ)]

/-! ## Dormand–Prince 5(4) (`integrate.rs::dopri5`) -/

/-- One attempted step of `dopri5` for a scalar equation `dy/dt = f(t, y)`,
with the Butcher tableau constants `C`, `A2`…`A6`, `B5` and `E` of the Rust
function. Returns the candidate state and the error estimate `h * error`. -/
def dopri5Step (f : ℝ → ℝ → ℝ) (t h y : ℝ) : ℝ × ℝ :=
  let k1 := f t y
  let k2 := f (t + 1 / 5 * h) (y + h * (1 / 5) * k1)
  let k3 := f (t + 3 / 10 * h) (y + h * (3 / 40) * k1 + h * (9 / 40) * k2)
  let k4 := f (t + 4 / 5 * h)
    (y + h * (44 / 45) * k1 + h * (-56 / 15) * k2 + h * (32 / 9) * k3)
  let k5 := f (t + 8 / 9 * h)
    (y + h * (19372 / 6561) * k1 + h * (-25360 / 2187) * k2 + h * (64448 / 6561) * k3
      + h * (-212 / 729) * k4)
  let k6 := f (t + 1 * h)
    (y + h * (9017 / 3168) * k1 + h * (-355 / 33) * k2 + h * (46732 / 5247) * k3
      + h * (49 / 176) * k4 + h * (-5103 / 18656) * k5)
  let candidate := y + h * (35 / 384) * k1 + h * 0 * k2 + h * (500 / 1113) * k3
    + h * (125 / 192) * k4 + h * (-2187 / 6784) * k5 + h * (11 / 84) * k6
  let k7 := f (t + 1 * h) candidate
  let error := -1 / 40 * k7 + 71 / 57600 * k1 + 0 * k2 + -71 / 16695 * k3 + 71 / 1920 * k4
    + -17253 / 339200 * k5 + 22 / 525 * k6
  (candidate, h * error)

/-- **A `dopri5` step on `y' = λy` multiplies `y` by
`1 + z + z²/2 + z³/6 + z⁴/24 + z⁵/120 + z⁶/600` with `z = hλ`, and its error
estimate is `(−97z⁵/120000 + 13z⁶/40000 − z⁷/24000)·y`.** The first agrees
with `e^z` through the fifth power, so the coded tableau is fifth-order on the
test equation; the second has no term below the fifth power, which is what the
step-size rule's exponent `−1/5` assumes. Rust item: `integrate::dopri5`. -/
theorem dopri5_linear_step (lam t h y : ℝ) :
    dopri5Step (fun _ y => lam * y) t h y
      = ((1 + h * lam + (h * lam) ^ 2 / 2 + (h * lam) ^ 3 / 6 + (h * lam) ^ 4 / 24
            + (h * lam) ^ 5 / 120 + (h * lam) ^ 6 / 600) * y,
          (-97 * (h * lam) ^ 5 / 120000 + 13 * (h * lam) ^ 6 / 40000
            - (h * lam) ^ 7 / 24000) * y) := by
  simp only [dopri5Step, Prod.mk.injEq]
  constructor <;> ring

/-- **A `dopri5` step integrates `dy/dt = tᵏ` exactly for `k ≤ 4`.** The
candidate equals `y + ((t + h)^{k+1} − t^{k+1})/(k + 1)` for every start time
and step, so the stage times `C` are consistent with the weights `B5`. Rust
item: `integrate::dopri5`. -/
theorem dopri5_integrates_polynomials (t h y : ℝ) (k : ℕ) (hk : k ≤ 4) :
    (dopri5Step (fun t _ => t ^ k) t h y).1
      = y + ((t + h) ^ (k + 1) - t ^ (k + 1)) / (k + 1) := by
  interval_cases k <;> simp only [dopri5Step] <;> norm_num <;> ring

/-! ## TR-BDF2 (`integrate.rs::tr_bdf2`) -/

/-- `gamma` in `tr_bdf2`. -/
def trGamma : ℝ := 2 - sqrt 2
/-- `d` in `tr_bdf2`. -/
def trD : ℝ := trGamma / 2
/-- `w` in `tr_bdf2`. -/
def trW : ℝ := sqrt 2 / 4

/-- The stability function of the TR-BDF2 step as coded. -/
def trbdf2Stability (z : ℝ) : ℝ := (1 + (sqrt 2 - 1) * z) / (1 - trD * z) ^ 2

lemma sqrt_two_bounds : 1 < sqrt 2 ∧ sqrt 2 < 3 / 2 ∧ sqrt 2 ^ 2 = 2 := by
  have hsq : sqrt 2 ^ 2 = 2 := sq_sqrt (by norm_num)
  have hnn : 0 ≤ sqrt 2 := sqrt_nonneg 2
  refine ⟨?_, ?_, hsq⟩ <;> nlinarith

lemma trD_eq : trD = 1 - sqrt 2 / 2 := by
  unfold trD trGamma
  ring

lemma trD_bounds : 0 < trD ∧ trD < 1 / 2 := by
  obtain ⟨h1, h2, _⟩ := sqrt_two_bounds
  rw [trD_eq]
  constructor <;> linarith

/-- **A `tr_bdf2` step on `y' = λy` multiplies `y` by
`(1 + (√2 − 1)z) / (1 − dz)²`, and its raw error estimate is
`−(√2 d²/3)·z³·y / (1 − dz)²`**, with `z = hλ` and `d = 1 − √2/2`. Here `z2`
and `z3` are the two implicit stage increments, defined by the equations the
Newton iteration solves (`z = h f(base + d z)`). The error estimate has no
term below the third power of the step, which is what the step-size rule's
exponent `−1/3` assumes. Rust item: `integrate::tr_bdf2`. -/
theorem trbdf2_linear_step {z y z2 z3 : ℝ} (hz : 1 - trD * z ≠ 0)
    (h2 : z2 = z * ((y + trD * (z * y)) + trD * z2))
    (h3 : z3 = z * ((y + trW * (z * y) + trW * z2) + trD * z3)) :
    (y + trW * (z * y) + trW * z2) + trD * z3 = trbdf2Stability z * y ∧
      ((1 - trW) / 3 - trW) * (z * y) + ((3 * trW + 1) / 3 - trW) * z2 + (trD / 3 - trD) * z3
        = -(sqrt 2 * trD ^ 2 / 3) * z ^ 3 / (1 - trD * z) ^ 2 * y := by
  have e2 : z2 = z * y * (1 + trD * z) / (1 - trD * z) := by
    rw [eq_div_iff hz]
    linear_combination h2
  have e3 : z3 = z * (y + trW * (z * y) + trW * z2) / (1 - trD * z) := by
    rw [eq_div_iff hz]
    linear_combination h3
  have hw : trW = (1 - trD) / 2 := by
    unfold trW trD trGamma
    ring
  have hs : sqrt 2 = 2 - 2 * trD := by
    unfold trD trGamma
    ring
  rw [e3, e2]
  unfold trbdf2Stability
  rw [hw, hs]
  constructor
  · field_simp
    ring
  · field_simp
    ring

/-- **TR-BDF2 never amplifies a decaying or purely oscillating linear mode,
whatever the step (A-stability).** For every complex `z = hλ` with non-positive
real part the stability function has modulus at most one. This is why
`tr_bdf2` can take steps far longer than the stiffest part of the system would
allow an explicit rule. Rust item: `integrate::tr_bdf2`. -/
theorem trbdf2_A_stable (z : ℂ) (hz : z.re ≤ 0) :
    ‖(1 + ((sqrt 2 - 1 : ℝ) : ℂ) * z) / (1 - (trD : ℂ) * z) ^ 2‖ ≤ 1 := by
  obtain ⟨hs1, hs2, hsq⟩ := sqrt_two_bounds
  obtain ⟨hd0, hd1⟩ := trD_bounds
  have hd : trD = 1 - sqrt 2 / 2 := trD_eq
  set a : ℝ := sqrt 2 - 1 with ha
  set x := z.re with hx
  set w := z.im with hw
  -- squared moduli of numerator and denominator base
  have hnum : ‖(1 + (a : ℂ) * z)‖ ^ 2 = (1 + a * x) ^ 2 + (a * w) ^ 2 := by
    rw [Complex.sq_norm, Complex.normSq_apply]
    simp [hx, hw]
    ring
  have hden : ‖(1 - (trD : ℂ) * z)‖ ^ 2 = (1 - trD * x) ^ 2 + (trD * w) ^ 2 := by
    rw [Complex.sq_norm, Complex.normSq_apply]
    simp [hx, hw]
    ring
  have hdenpos : 0 < ‖(1 - (trD : ℂ) * z)‖ ^ 2 := by
    rw [hden]
    have : 1 ≤ 1 - trD * x := by nlinarith
    nlinarith [sq_nonneg (trD * w)]
  rw [norm_div, norm_pow, div_le_one hdenpos]
  -- compare squares
  have hle : ‖(1 + (a : ℂ) * z)‖ ^ 2 ≤ (‖(1 - (trD : ℂ) * z)‖ ^ 2) ^ 2 := by
    rw [hnum, hden]
    have hbase : 1 ≤ 1 - trD * x := by nlinarith
    have h2d : 2 * trD ^ 2 = a ^ 2 := by
      rw [hd, ha]
      nlinarith
    -- real-axis part: (1 + a x)² ≤ (1 − d x)⁴
    have hreal : (1 + a * x) ^ 2 ≤ ((1 - trD * x) ^ 2) ^ 2 := by
      have hup : 1 + a * x ≤ (1 - trD * x) ^ 2 := by
        have ha0 : 0 < a := by rw [ha]; linarith
        nlinarith
      have hlow : -((1 - trD * x) ^ 2) ≤ 1 + a * x := by
        have hcoef : a - 2 * trD ≤ 0 := by rw [hd, ha]; linarith
        nlinarith [mul_nonneg (neg_nonneg.mpr hcoef) (neg_nonneg.mpr hz), sq_nonneg (trD * x)]
      have habs : |1 + a * x| ≤ |(1 - trD * x) ^ 2| := by
        rw [abs_of_nonneg (sq_nonneg (1 - trD * x))]
        exact abs_le.mpr ⟨hlow, hup⟩
      exact sq_le_sq.mpr habs
    have hcross : (a * w) ^ 2 ≤ 2 * (1 - trD * x) ^ 2 * (trD * w) ^ 2 := by
      have h1 : 1 ≤ (1 - trD * x) ^ 2 := by nlinarith
      have h3 : (a * w) ^ 2 = 2 * (trD * w) ^ 2 := by
        rw [mul_pow, mul_pow, ← h2d]
        ring
      rw [h3]
      nlinarith [sq_nonneg (trD * w)]
    nlinarith [sq_nonneg ((trD * w) ^ 2)]
  have hnn : 0 ≤ ‖(1 + (a : ℂ) * z)‖ := norm_nonneg _
  have hfinal : ‖(1 + (a : ℂ) * z)‖ ^ 2 ≤ (‖(1 - (trD : ℂ) * z)‖ ^ 2) ^ 2 := hle
  exact (sq_le_sq₀ hnn (sq_nonneg _)).mp hfinal

/-- **On the non-positive real axis the TR-BDF2 stability function has
modulus at most one.** The real-number case of `trbdf2_A_stable`, stated for
the function `trbdf2_linear_step` produces. Rust item: `integrate::tr_bdf2`. -/
theorem trbdf2Stability_abs_le_one {z : ℝ} (hz : z ≤ 0) : |trbdf2Stability z| ≤ 1 := by
  have h := trbdf2_A_stable (z : ℂ) (by simpa using hz)
  have hcast : ((trbdf2Stability z : ℝ) : ℂ)
      = (1 + ((sqrt 2 - 1 : ℝ) : ℂ) * (z : ℂ)) / (1 - (trD : ℂ) * (z : ℂ)) ^ 2 := by
    unfold trbdf2Stability
    push_cast
    ring
  rw [← hcast, Complex.norm_real] at h
  exact h

/-- **TR-BDF2 damps arbitrarily fast components completely (L-stability).**
As `z = hλ` tends to `−∞` the stability function tends to zero, so a very
stiff, fast-decaying component is removed in one step instead of ringing. Rust
item: `integrate::tr_bdf2`. -/
theorem trbdf2Stability_tendsto_zero : Tendsto trbdf2Stability atBot (𝓝 0) := by
  obtain ⟨hd0, _⟩ := trD_bounds
  -- In terms of u = 1/z the function is continuous at u = 0 with value 0.
  set g : ℝ → ℝ := fun u => (u + (sqrt 2 - 1)) * u / (u - trD) ^ 2 with hg
  have hgcont : ContinuousAt g 0 := by
    apply ContinuousAt.div
    · fun_prop
    · fun_prop
    · simp [hd0.ne']
  have hg0 : g 0 = 0 := by simp [hg]
  have hcomp : Tendsto (fun z : ℝ => g z⁻¹) atBot (𝓝 0) := by
    have := hgcont.tendsto.comp tendsto_inv_atBot_zero
    rwa [hg0] at this
  refine hcomp.congr' ?_
  filter_upwards [eventually_lt_atBot (0 : ℝ)] with z hz
  have hz0 : z ≠ 0 := hz.ne
  have h1 : 1 - trD * z ≠ 0 := by
    have : 0 < 1 - trD * z := by nlinarith
    exact this.ne'
  have h2 : z⁻¹ - trD ≠ 0 := by
    have : z⁻¹ < 0 := inv_lt_zero.mpr hz
    linarith
  simp only [hg, trbdf2Stability]
  rw [div_eq_div_iff (pow_ne_zero 2 h2) (pow_ne_zero 2 h1)]
  field_simp
  ring

/-! ## The tissue's inertia (`tissue/dynamics.rs::Integrator`) -/

/-- One backward Euler step on the oscillator, solved:
`x₁ = x + h v₁`, `v₁ = v − hω² x₁` (`Integrator::BackwardEuler`). -/
def backwardEuler (ω h : ℝ) (s : ℝ × ℝ) : ℝ × ℝ :=
  ((s.1 + h * s.2) / (1 + h ^ 2 * ω ^ 2), (s.2 - h * ω ^ 2 * s.1) / (1 + h ^ 2 * ω ^ 2))

/-- The step above solves the backward Euler equations. -/
lemma backwardEuler_solves (ω h : ℝ) (s : ℝ × ℝ) :
    (backwardEuler ω h s).1 = s.1 + h * (backwardEuler ω h s).2 ∧
      (backwardEuler ω h s).2 = s.2 - h * ω ^ 2 * (backwardEuler ω h s).1 := by
  have hd : (1 + h ^ 2 * ω ^ 2) ≠ 0 := by positivity
  constructor <;> simp only [backwardEuler] <;> field_simp <;> ring

/-- **Backward Euler divides the oscillator's energy by exactly `1 + h²ω²`
every step**, for every step size: a loss made by the rule, not by the
material. It is why the tissue's wobble dies under backward Euler whatever its
own damping (0.29 of a 13.4 Hz wobble's amplitude a period at 5 ms). Rust item:
`tissue::dynamics::Integrator::BackwardEuler`. -/
theorem backwardEuler_energy (ω h : ℝ) (s : ℝ × ℝ) :
    energy ω (backwardEuler ω h s).1 (backwardEuler ω h s).2
      = energy ω s.1 s.2 / (1 + h ^ 2 * ω ^ 2) := by
  have hd : (1 + h ^ 2 * ω ^ 2) ≠ 0 := by positivity
  simp only [backwardEuler, energy]
  field_simp
  ring

/-- One step of the trapezoidal rule (Newmark with `β = ¼`, `γ = ½`) on the
oscillator, solved: `x₁ = x + h (v + v₁)/2`, `v₁ = v − hω² (x + x₁)/2`
(`Integrator::TRAPEZOIDAL`). -/
def trapezoidal (ω h : ℝ) (s : ℝ × ℝ) : ℝ × ℝ :=
  ((((1 - h ^ 2 * ω ^ 2 / 4) * s.1 + h * s.2) / (1 + h ^ 2 * ω ^ 2 / 4)),
    (((1 - h ^ 2 * ω ^ 2 / 4) * s.2 - h * ω ^ 2 * s.1) / (1 + h ^ 2 * ω ^ 2 / 4)))

/-- The step above solves the trapezoidal rule's equations. -/
lemma trapezoidal_solves (ω h : ℝ) (s : ℝ × ℝ) :
    (trapezoidal ω h s).1 = s.1 + h * (s.2 + (trapezoidal ω h s).2) / 2 ∧
      (trapezoidal ω h s).2 = s.2 - h * ω ^ 2 * (s.1 + (trapezoidal ω h s).1) / 2 := by
  have hd : (1 + h ^ 2 * ω ^ 2 / 4) ≠ 0 := by positivity
  constructor <;> simp only [trapezoidal] <;> field_simp <;> ring

/-- **The trapezoidal rule keeps the oscillator's energy exactly**, for every
step size: it adds no damping of its own, so a wobble lasts as long as the
material lets it. Rust item: `tissue::dynamics::Integrator::TRAPEZOIDAL`. -/
theorem trapezoidal_energy (ω h : ℝ) (s : ℝ × ℝ) :
    energy ω (trapezoidal ω h s).1 (trapezoidal ω h s).2 = energy ω s.1 s.2 := by
  have hd : (1 + h ^ 2 * ω ^ 2 / 4) ≠ 0 := by positivity
  simp only [trapezoidal, energy]
  field_simp
  ring

/-- **A step of the tissue with inertia is a minimisation whose answer obeys
the momentum equation** (one coordinate of unit mass, a spring of stiffness
`k`): for `c > 0` and `k ≥ 0` the potential `½c(x − x̂)² + ½kx²` is least at
`x = c x̂/(c + k)`, where `c(x − x̂) + kx = 0`, the integrator's acceleration
`c(x − x̂)` times the mass balancing the force. Rust item:
`tissue::dynamics::Integrator::predict` with the `Inertia` energy term. -/
theorem incremental_potential_stationary {c k xh : ℝ} (hc : 0 < c) (hk : 0 ≤ k) :
    c * (c * xh / (c + k) - xh) + k * (c * xh / (c + k)) = 0 ∧
      ∀ y, c / 2 * (c * xh / (c + k) - xh) ^ 2 + k / 2 * (c * xh / (c + k)) ^ 2
        ≤ c / 2 * (y - xh) ^ 2 + k / 2 * y ^ 2 := by
  have hd : c + k ≠ 0 := by linarith
  refine ⟨by field_simp; ring, fun y => ?_⟩
  have key : c / 2 * (y - xh) ^ 2 + k / 2 * y ^ 2
      - (c / 2 * (c * xh / (c + k) - xh) ^ 2 + k / 2 * (c * xh / (c + k)) ^ 2)
      = (c + k) / 2 * (y - c * xh / (c + k)) ^ 2 := by
    field_simp; ring
  have hpos : 0 ≤ (c + k) / 2 * (y - c * xh / (c + k)) ^ 2 := by
    apply mul_nonneg
    · linarith
    · exact sq_nonneg _
  linarith

/-- **The damped oscillator under the trapezoidal rule loses exactly the
viscous force's mean work.** With Newmark `β = ¼, γ = ½` and
`m a + c v + k x = 0` at both ends of a step of length `h`, the energy
`m v²/2 + k x²/2` falls by `c h ((v₀ + v₁)/2)²`: the rule adds nothing of its
own, and the energy ledger's viscous line (the mean force's work) is the whole
loss. Rust items: `tissue::viscosity::RateRule::Newmark` with
`Integrator::TRAPEZOIDAL`, and the ledger's `EnergyStep::viscous`. -/
theorem trapezoidal_damped_energy (m c k h x0 v0 a0 x1 v1 a1 : ℝ)
    (hx : x1 = x0 + h * v0 + h ^ 2 / 4 * (a0 + a1))
    (hv : v1 = v0 + h / 2 * (a0 + a1))
    (e0 : m * a0 + c * v0 + k * x0 = 0) (e1 : m * a1 + c * v1 + k * x1 = 0) :
    (m * v1 ^ 2 / 2 + k * x1 ^ 2 / 2) - (m * v0 ^ 2 / 2 + k * x0 ^ 2 / 2)
      = -c * h * ((v0 + v1) / 2) ^ 2 := by
  subst hx hv
  linear_combination (h * (2 * v0 + h / 2 * (a0 + a1)) / 4) * (e0 + e1)

/-- **Backward Euler with a damper loses the damper's work and more of its
own.** With `x₁ = x₀ + h v₁` and `m (v₁ − v₀) = −h (c v₁ + k x₁)`, one step of
length `h` lowers the energy `m v²/2 + k x²/2` by exactly
`c h v₁² + m (v₁ − v₀)²/2 + k (x₁ − x₀)²/2`: the damper's work at the end
speed, and on top of it a loss made by the rule alone. The energy ledger books
the first part as viscous and the rest as numerical (chapter "Keeping the books
on energy"). Rust items: `tissue::dynamics::Integrator::BackwardEuler` with
`tissue::viscosity::RateRule::Backward`, and the ledger's
`EnergyStep::numerical`. -/
theorem backwardEuler_damped_energy (m c k h x0 v0 x1 v1 : ℝ)
    (hx : x1 = x0 + h * v1)
    (hv : m * (v1 - v0) = -h * (c * v1 + k * x1)) :
    (m * v1 ^ 2 / 2 + k * x1 ^ 2 / 2) - (m * v0 ^ 2 / 2 + k * x0 ^ 2 / 2)
      = -(c * h * v1 ^ 2) - (m * (v1 - v0) ^ 2 / 2 + k * (x1 - x0) ^ 2 / 2) := by
  subst hx
  linear_combination v1 * hv

end

end Kenoma.TimeStepping
