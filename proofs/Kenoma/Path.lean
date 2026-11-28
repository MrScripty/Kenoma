/-
Muscle paths: length, moment arms and wrapping around a circle, a cylinder,
and the head of a bone joined to its neck.

Rust sources: `crates/biomech/src/path.rs`, `crates/biomech/src/wrap.rs`,
`crates/biomech/src/wrap/head_neck.rs`, and the closed forms used by
`crates/biomech/tests/path.rs`.
-/
import Mathlib

namespace Kenoma.Path

open Real

open scoped InnerProductSpace

noncomputable section

/-! ## The planar two-point path of `planar_flexor_matches_the_triangle_formula` -/

/-- Distance between the origin point, `a` up the upper arm from the elbow at
`(0, a)`, and the insertion point, `b` down the forearm, which sits at
`(b sin θ, −b cos θ)` once the elbow has flexed by `θ`. This is the straight
path length `MusclePath::state` computes for that test. -/
def planarLength (a b θ : ℝ) : ℝ := sqrt ((b * sin θ - 0) ^ 2 + (-(b * cos θ) - a) ^ 2)

/-- **The planar two-point path has the triangle (law of cosines) length.**
`√(a² + b² + 2ab cos θ)` is the closed form the test compares
`MusclePath::state(..).length` against. Rust item: `path::MusclePath::state`. -/
theorem planar_path_length (a b θ : ℝ) :
    planarLength a b θ = sqrt (a ^ 2 + b ^ 2 + 2 * a * b * cos θ) := by
  unfold planarLength
  congr 1
  linear_combination b ^ 2 * sin_sq_add_cos_sq θ

/-- **The moment arm of the planar two-point path is `ab sin θ / L`.** The
path length changes with the joint angle at the rate `−ab sin θ / L`, so the
moment arm, minus that rate, is the closed form the test compares
`MusclePath::state(..).moment_arms` against. Requires only that the two points
do not coincide, which the Rust code rejects as `CoincidentPoints`. Rust item:
`path::MusclePath::state`. -/
theorem planar_path_moment_arm (a b θ : ℝ) (h : 0 < a ^ 2 + b ^ 2 + 2 * a * b * cos θ) :
    HasDerivAt (planarLength a b) (-(a * b * sin θ / planarLength a b θ)) θ := by
  have hfun : planarLength a b = fun θ => sqrt (a ^ 2 + b ^ 2 + 2 * a * b * cos θ) :=
    funext (planar_path_length a b)
  have hin : HasDerivAt (fun θ => a ^ 2 + b ^ 2 + 2 * a * b * cos θ) (2 * a * b * -sin θ) θ :=
    ((hasDerivAt_cos θ).const_mul (2 * a * b)).const_add (a ^ 2 + b ^ 2)
  have hroot : 0 < sqrt (a ^ 2 + b ^ 2 + 2 * a * b * cos θ) := sqrt_pos.mpr h
  rw [hfun]
  convert hin.sqrt h.ne' using 1
  field_simp
  ring

/-! ## Why moment arms are minus the change of length (`unit_tension_forces`) -/

/-- **A straight span lengthens at the rate its ends separate along it.** If
the two ends `p` and `s` of a span move with velocities `p'` and `s'`, the
span's length changes at the rate `u · (s' − p')`, where `u` is the unit
vector from `p` towards `s`. Unit tension pulls `p` along `u` and `s` along
`−u`, so the power it delivers is exactly minus the rate of lengthening. That
is why the joint force per unit tension that `unit_tension_forces` assembles
equals `−∂L/∂q`, the moment arm. Requires the ends not to coincide. Rust item:
`path::MusclePath::unit_tension_forces`. -/
theorem span_length_rate {E : Type*} [NormedAddCommGroup E] [InnerProductSpace ℝ E]
    {p s : ℝ → E} {p' s' : E} {t : ℝ} (hp : HasDerivAt p p' t) (hs : HasDerivAt s s' t)
    (hne : p t ≠ s t) :
    HasDerivAt (fun τ => ‖s τ - p τ‖) (⟪(‖s t - p t‖)⁻¹ • (s t - p t), s' - p'⟫_ℝ) t := by
  have hd := hs.sub hp
  have hsq := hd.norm_sq
  have hpos : 0 < ‖s t - p t‖ := norm_pos_iff.mpr (sub_ne_zero.mpr (Ne.symm hne))
  have hsqne : ‖s t - p t‖ ^ 2 ≠ 0 := by positivity
  have hsqrt := hsq.sqrt hsqne
  have hfun : (fun τ => ‖s τ - p τ‖) = fun τ => sqrt (‖s τ - p τ‖ ^ 2) := by
    funext τ
    rw [sqrt_sq (norm_nonneg _)]
  rw [hfun]
  convert hsqrt using 1
  rw [sqrt_sq (norm_nonneg _), real_inner_smul_left]
  field_simp
  ring

/-! ## Wrapping around a circle (`wrap.rs::around_circle`) -/

/-- **The tangent construction lands on the circle, at right angles to the
radius, at the tangent's length.** For a path point at distance `d` from the
centre of a circle of radius `r ≤ d`, at polar angle `φ`, the point of the
circle at polar angle `φ ± acos(r/d)` (i) lies on the circle, (ii) is joined
to the path point by a segment perpendicular to the radius there, so the
segment is tangent, and (iii) that segment has length `√(d² − r²)`. The
sphere and cylinder wraps place both tangent points this way, and the cylinder
wrap uses (iii) for its `lead_in`. Rust item: `wrap::around_circle`. -/
theorem tangent_point {r d : ℝ} (φ : ℝ) {σ : ℝ} (hr : 0 ≤ r) (hd : r ≤ d) (hd0 : 0 < d)
    (hσ : σ = 1 ∨ σ = -1) :
    (r * cos (φ + σ * arccos (r / d))) ^ 2 + (r * sin (φ + σ * arccos (r / d))) ^ 2 = r ^ 2 ∧
      (r * cos (φ + σ * arccos (r / d)) - d * cos φ) * (r * cos (φ + σ * arccos (r / d)))
          + (r * sin (φ + σ * arccos (r / d)) - d * sin φ)
            * (r * sin (φ + σ * arccos (r / d))) = 0 ∧
      (r * cos (φ + σ * arccos (r / d)) - d * cos φ) ^ 2
          + (r * sin (φ + σ * arccos (r / d)) - d * sin φ) ^ 2 = d ^ 2 - r ^ 2 := by
  set ψ := φ + σ * arccos (r / d) with hψ
  have hratio : cos (arccos (r / d)) = r / d := by
    apply cos_arccos
    · have : 0 ≤ r / d := div_nonneg hr hd0.le
      linarith
    · exact (div_le_one hd0).mpr hd
  have hcosσ : cos (σ * arccos (r / d)) = r / d := by
    rcases hσ with rfl | rfl
    · rw [one_mul, hratio]
    · rw [neg_one_mul, cos_neg, hratio]
  have key : d * (cos ψ * cos φ + sin ψ * sin φ) = r := by
    rw [← cos_sub, hψ, add_sub_cancel_left, hcosσ]
    field_simp
  refine ⟨?_, ?_, ?_⟩
  · linear_combination r ^ 2 * sin_sq_add_cos_sq ψ
  · linear_combination r ^ 2 * sin_sq_add_cos_sq ψ - r * key
  · linear_combination r ^ 2 * sin_sq_add_cos_sq ψ + d ^ 2 * sin_sq_add_cos_sq φ - 2 * r * key

/-- Straight distance between `p` at `(dp, 0)` and `s` at polar angle `φ` and
distance `ds`, in the plane of the wrapping circle. -/
def straightLength (dp ds φ : ℝ) : ℝ := sqrt ((ds * cos φ - dp) ^ 2 + (ds * sin φ) ^ 2)

/-- Length of the path that wraps the circle through an arc angle `arc`: the
two tangent segments plus the arc, as `wrap` assembles it. -/
def wrappedLength (r dp ds arc : ℝ) : ℝ :=
  sqrt (dp ^ 2 - r ^ 2) + r * arc + sqrt (ds ^ 2 - r ^ 2)

/-- **Path length does not jump when a path first touches its obstacle.**
`around_circle` switches from the straight path to the wrapped path when the
arc angle `travel − acos(r/dp) − acos(r/ds)` becomes positive. At the switch
(arc angle zero) the straight length and the wrapped length are equal, so
muscle length, and with it muscle force, is continuous as a joint moves a
path onto a wrap surface. Rust items: `wrap::around_circle`, `wrap::wrap`. -/
theorem wrap_length_continuous_at_first_contact {r dp ds : ℝ} (hr : 0 < r) (hp : r < dp)
    (hs : r < ds) :
    straightLength dp ds (arccos (r / dp) + arccos (r / ds)) = wrappedLength r dp ds 0 := by
  have hdp : 0 < dp := hr.trans hp
  have hds : 0 < ds := hr.trans hs
  set A := sqrt (dp ^ 2 - r ^ 2) with hAdef
  set B := sqrt (ds ^ 2 - r ^ 2) with hBdef
  have hA : A ^ 2 = dp ^ 2 - r ^ 2 := sq_sqrt (by nlinarith)
  have hB : B ^ 2 = ds ^ 2 - r ^ 2 := sq_sqrt (by nlinarith)
  have hA0 : 0 ≤ A := sqrt_nonneg _
  have hB0 : 0 ≤ B := sqrt_nonneg _
  -- cosine and sine of each tangent angle, scaled by the point's distance
  have trig : ∀ {d : ℝ}, 0 < d → r < d →
      d * cos (arccos (r / d)) = r ∧ d * sin (arccos (r / d)) = sqrt (d ^ 2 - r ^ 2) := by
    intro d hd0 hrd
    constructor
    · rw [cos_arccos]
      · field_simp
      · have : 0 ≤ r / d := div_nonneg hr.le hd0.le
        linarith
      · exact (div_le_one hd0).mpr hrd.le
    · rw [sin_arccos]
      have h1 : 1 - (r / d) ^ 2 = (d ^ 2 - r ^ 2) / d ^ 2 := by
        field_simp
      rw [h1, sqrt_div (by nlinarith), sqrt_sq hd0.le]
      field_simp
  obtain ⟨hcα, hsα⟩ := trig hdp hp
  obtain ⟨hcβ, hsβ⟩ := trig hds hs
  rw [← hAdef] at hsα
  rw [← hBdef] at hsβ
  set α := arccos (r / dp)
  set β := arccos (r / ds)
  have hcφ : dp * ds * cos (α + β) = r * r - A * B := by
    rw [cos_add]
    linear_combination (ds * cos β) * hcα + r * hcβ - (ds * sin β) * hsα - A * hsβ
  unfold straightLength wrappedLength
  rw [← hAdef, ← hBdef]
  have hinside : (ds * cos (α + β) - dp) ^ 2 + (ds * sin (α + β)) ^ 2 = (A + B) ^ 2 := by
    linear_combination ds ^ 2 * sin_sq_add_cos_sq (α + β) - 2 * hcφ - hA - hB
  rw [hinside, sqrt_sq (by positivity)]
  ring

/-- **A wrapped path on a cylinder is a straight line on the unrolled
surface.** `wrap` gives the cylinder path a constant climb `slope = h / flat`
per unit of distance travelled around the axis, where `flat` is the length of
the path's shadow in the plane across the axis (lead-in tangent, arc and
lead-out tangent) and `h` the height difference of its ends. The three pieces
it reports then add up to exactly `√(flat² + h²)`, the closed form the test
`cylinder_path_unrolls_to_a_straight_line` uses. Rust item: `wrap::wrap`
(`Obstacle::Cylinder`). -/
theorem cylinder_path_unrolls {leadIn leadOut : ℝ} (onSurface h : ℝ) (hin : 0 ≤ leadIn)
    (hout : 0 ≤ leadOut) (hflat : 0 < leadIn + onSurface + leadOut) :
    sqrt (leadIn ^ 2 + (h / (leadIn + onSurface + leadOut) * leadIn) ^ 2)
        + onSurface * sqrt (1 + h / (leadIn + onSurface + leadOut)
            * (h / (leadIn + onSurface + leadOut)))
        + sqrt (leadOut ^ 2 + (h / (leadIn + onSurface + leadOut) * leadOut) ^ 2)
      = sqrt ((leadIn + onSurface + leadOut) ^ 2 + h ^ 2) := by
  set flat := leadIn + onSurface + leadOut with hflatdef
  set m := h / flat with hm
  set c := sqrt (1 + m * m) with hc
  have piece : ∀ {L : ℝ}, 0 ≤ L → sqrt (L ^ 2 + (m * L) ^ 2) = L * c := by
    intro L hL
    have h1 : L ^ 2 + (m * L) ^ 2 = L ^ 2 * (1 + m * m) := by ring
    rw [h1, sqrt_mul (sq_nonneg L), sqrt_sq hL]
  rw [piece hin, piece hout]
  have htotal : sqrt (flat ^ 2 + h ^ 2) = flat * c := by
    have h1 : flat ^ 2 + h ^ 2 = flat ^ 2 * (1 + m * m) := by
      rw [hm]
      field_simp
      ring
    rw [h1, sqrt_mul (sq_nonneg flat), sqrt_sq hflat.le]
  rw [htotal, hflatdef]
  ring

/-! ## A tendon held at the wrist, and friction in its sheath -/

/-- **A held cord changes length by the radius per radian of turn.** When a
retinaculum holds a tendon on its cylinder (`Obstacle::Spool` with `held`),
`around_circle` returns the arc `travel − acos(r/dp) − acos(r/ds)` even where
it is negative, and the path length is `wrappedLength` of that arc: the two
tangents, which do not change as the joint turns, plus `r` times the arc.
Its rate of change with the turn is therefore `r` at every angle, wound or
past the point where a free cord would lift off: the moment arm of a pulley
of radius `r`. Rust items: `wrap::around_circle`, `wrap::wrap`
(`Obstacle::Spool`, `held`). Chapter: "Holding tendons down: retinacula". -/
theorem held_wrap_length_rate (r dp ds αp αs travel : ℝ) :
    HasDerivAt (fun t => wrappedLength r dp ds (t - αp - αs)) r travel := by
  unfold wrappedLength
  have h : HasDerivAt (fun t : ℝ => t - αp - αs) 1 travel :=
    ((hasDerivAt_id travel).sub_const αp).sub_const αs
  have h2 := ((h.const_mul r).const_add (sqrt (dp ^ 2 - r ^ 2))).add_const
    (sqrt (ds ^ 2 - r ^ 2))
  simpa using h2

/-- **Friction past a wrap only lowers the tension when the tendon slides
towards the muscle, and successive wraps combine by adding their turns.**
`unit_tension_forces_sliding` multiplies the tension past a sheathed wrap by
`exp(−μ θ s)`, with μ the friction coefficient, θ the angle the path turns
through there and `s` the direction of sliding (+1 shortening). For
`μ θ s ≥ 0` the factor lies in `(0, 1]`, and two wraps of turns `θ₁` and `θ₂`
together give the factor of one wrap of turn `θ₁ + θ₂` (the capstan relation).
Rust item: `path::MusclePath::unit_tension_forces_sliding`. Chapter: "Holding
tendons down: retinacula". -/
theorem capstan_factor (μ θ₁ θ₂ s : ℝ) (h : 0 ≤ μ * θ₁ * s) :
    0 < exp (-μ * θ₁ * s) ∧ exp (-μ * θ₁ * s) ≤ 1 ∧
      exp (-μ * θ₁ * s) * exp (-μ * θ₂ * s) = exp (-μ * (θ₁ + θ₂) * s) := by
  refine ⟨exp_pos _, ?_, ?_⟩
  · rw [exp_le_one_iff]
    nlinarith
  · rw [← exp_add]
    congr 1
    ring

/-! ## The head of a bone and its neck (`wrap/head_neck.rs`) -/

/-- **A cord wrapped on a cylinder about the joint's own axis has the
cylinder's radius for its moment arm, or less as it climbs.** Turn the far
end of a path wrapped on a cylinder of radius `r` about the cylinder's axis
by `θ`. Its distance from the axis and its height do not change, so the two
tangents' shadows across the axis do not either, and the shadow of the part
on the surface grows by `r θ`: the unrolled path (`cylinder_path_unrolls`)
is `L(θ) = √((f + r θ)² + h²)`, with `f` the shadow's length at `θ = 0` and
`h` the ends' height difference. Its rate of change, the moment arm about the
axis, is `r (f + r θ) / L`: the radius times the cosine of the path's climb.
It is never more than `r`, and it is exactly `r` when the two ends are level
(`h = 0`). Rust items: `wrap::wrap` (`Obstacle::Cylinder`, and the neck of
`Obstacle::HeadAndNeck`, `head_neck::HeadAndNeck::over_neck`). Chapter:
"Leverage: moment arms and wrapping paths". -/
theorem axis_cylinder_moment_arm {r f h θ : ℝ} (hr : 0 ≤ r) (hf : 0 < f + r * θ) :
    HasDerivAt (fun τ => sqrt ((f + r * τ) ^ 2 + h ^ 2))
        (r * (f + r * θ) / sqrt ((f + r * θ) ^ 2 + h ^ 2)) θ ∧
      r * (f + r * θ) / sqrt ((f + r * θ) ^ 2 + h ^ 2) ≤ r ∧
      (h = 0 → r * (f + r * θ) / sqrt ((f + r * θ) ^ 2 + h ^ 2) = r) := by
  have hpos : 0 < (f + r * θ) ^ 2 + h ^ 2 := by positivity
  have hsqrt : 0 < sqrt ((f + r * θ) ^ 2 + h ^ 2) := sqrt_pos.mpr hpos
  refine ⟨?_, ?_, ?_⟩
  · have hin : HasDerivAt (fun τ => (f + r * τ) ^ 2 + h ^ 2) (2 * (f + r * θ) * r) θ := by
      have h1 : HasDerivAt (fun τ => f + r * τ) r θ := by
        simpa using ((hasDerivAt_id θ).const_mul r).const_add f
      simpa using (h1.pow 2).add_const (h ^ 2)
    convert hin.sqrt hpos.ne' using 1
    field_simp
    ring
  · rw [div_le_iff₀ hsqrt]
    apply mul_le_mul_of_nonneg_left _ hr
    rw [le_sqrt hf.le hpos.le]
    nlinarith [sq_nonneg h]
  · intro h0
    rw [h0]
    simp only [ne_eq, OfNat.ofNat_ne_zero, not_false_eq_true, zero_pow, add_zero]
    rw [sqrt_sq hf.le]
    field_simp

/-- **The test that a straight piece keeps outside finds the piece's nearest
point.** `HeadAndNeck::clear` takes the point of the piece `u + t d`,
`t ∈ [lo, hi]`, at `t = clamp(⟨c − u, d⟩ / ‖d‖², lo, hi)` and compares its
distance from `c` with the radius: from the sphere's centre over the whole
piece (`[0, 1]`), and, for the cylinder, in the plane across the axis over
the part of the piece beyond the crease (the shadow of a straight piece is a
straight piece, so the same holds there with `c` on the axis). No point of
the piece is nearer `c` than that one, so a piece that passes the test does
not enter the sphere or the neck anywhere along it, not only at sampled
points. Rust item: `wrap::head_neck::HeadAndNeck::clear`. Chapter:
"Leverage: moment arms and wrapping paths". -/
theorem clamped_projection_is_nearest {E : Type*} [NormedAddCommGroup E]
    [InnerProductSpace ℝ E] (u d c : E) {lo hi t : ℝ} (hlh : lo ≤ hi)
    (ht : t ∈ Set.Icc lo hi) :
    ‖u + max lo (min (⟪c - u, d⟫_ℝ / ‖d‖ ^ 2) hi) • d - c‖ ≤ ‖u + t • d - c‖ := by
  set t₀ := ⟪c - u, d⟫_ℝ / ‖d‖ ^ 2 with ht₀
  set tc := max lo (min t₀ hi) with htc
  have expand : ∀ s : ℝ,
      ‖u + s • d - c‖ ^ 2 = ‖u - c‖ ^ 2 + 2 * s * ⟪u - c, d⟫_ℝ + s ^ 2 * ‖d‖ ^ 2 := by
    intro s
    have : u + s • d - c = (u - c) + s • d := by abel
    rw [this, norm_add_sq_real, real_inner_smul_right, norm_smul, mul_pow, Real.norm_eq_abs,
      sq_abs]
    ring
  apply (pow_le_pow_iff_left₀ (norm_nonneg _) (norm_nonneg _) two_ne_zero).mp
  rw [expand, expand]
  by_cases hd : d = 0
  · simp [hd]
  have hq : 0 < ‖d‖ ^ 2 := by positivity
  have hneg : ⟪c - u, d⟫_ℝ = -⟪u - c, d⟫_ℝ := by
    rw [← inner_neg_left, neg_sub]
  have hvertex : ‖d‖ ^ 2 * t₀ = -⟪u - c, d⟫_ℝ := by
    rw [ht₀, ← hneg]
    field_simp
  -- The clamped point is no farther from the vertex than any point allowed.
  have hclose : (tc - t₀) ^ 2 ≤ (t - t₀) ^ 2 := by
    obtain ⟨hlo, hhi⟩ := ht
    rcases le_or_lt t₀ lo with h1 | h1
    · have : tc = lo := by
        rw [htc]; exact max_eq_left (le_trans (min_le_left _ _) h1)
      rw [this]; nlinarith
    rcases le_or_lt t₀ hi with h2 | h2
    · have : tc = t₀ := by
        rw [htc, min_eq_left h2]; exact max_eq_right h1.le
      rw [this]; nlinarith [sq_nonneg (t - t₀)]
    · have : tc = hi := by
        rw [htc, min_eq_right h2.le]; exact max_eq_right hlh
      rw [this]; nlinarith
  have ha : ⟪u - c, d⟫_ℝ = -(‖d‖ ^ 2 * t₀) := by rw [hvertex, neg_neg]
  have key : (‖u - c‖ ^ 2 + 2 * t * ⟪u - c, d⟫_ℝ + t ^ 2 * ‖d‖ ^ 2)
      - (‖u - c‖ ^ 2 + 2 * tc * ⟪u - c, d⟫_ℝ + tc ^ 2 * ‖d‖ ^ 2)
      = ‖d‖ ^ 2 * ((t - t₀) ^ 2 - (tc - t₀) ^ 2) := by
    rw [ha]; ring
  have := mul_le_mul_of_nonneg_left (sub_nonneg.mpr hclose) hq.le
  linarith

/-- **The crease divides the joined surface between the head and the neck.**
For a head of radius `R` and a neck of radius `r ≤ R` on one axis, the crease
is at the height `h* = √(R² − r²)`, where the neck's circle lies on the
sphere. Beyond it (height `h ≥ h*`): (i) a point on or outside the neck's
cylinder (distance `ρ ≥ r` from the axis) is on or outside the sphere, so the
helix `over_neck` lays from the crease on never enters the head; and (ii) a
point of the sphere lies on or inside the neck, so a path over the sphere
keeps outside the joined surface only below the crease, which `on_its_part`
checks. Rust items: `wrap::head_neck::HeadAndNeck::crease`, `over_neck`,
`on_its_part`. Chapter: "Leverage:
moment arms and wrapping paths". -/
theorem crease_divides_the_surface {R r h ρ : ℝ} (hr : 0 ≤ r) (hrR : r ≤ R)
    (hh : sqrt (R ^ 2 - r ^ 2) ≤ h) :
    sqrt (R ^ 2 - r ^ 2) ^ 2 + r ^ 2 = R ^ 2 ∧
      (r ≤ ρ → R ^ 2 ≤ h ^ 2 + ρ ^ 2) ∧
      (0 ≤ ρ → h ^ 2 + ρ ^ 2 = R ^ 2 → ρ ≤ r) := by
  have hdiff : 0 ≤ R ^ 2 - r ^ 2 := by nlinarith
  have hsq : sqrt (R ^ 2 - r ^ 2) ^ 2 = R ^ 2 - r ^ 2 := sq_sqrt hdiff
  have hs0 : 0 ≤ sqrt (R ^ 2 - r ^ 2) := sqrt_nonneg _
  have hh2 : R ^ 2 - r ^ 2 ≤ h ^ 2 := by
    rw [← hsq]; exact pow_le_pow_left₀ hs0 hh 2
  refine ⟨by rw [hsq]; ring, ?_, ?_⟩
  · intro hρ
    have : r ^ 2 ≤ ρ ^ 2 := pow_le_pow_left₀ hr hρ 2
    linarith
  · intro hρ hsphere
    have : ρ ^ 2 ≤ r ^ 2 := by linarith
    exact (pow_le_pow_iff_left₀ hρ hr two_ne_zero).mp this

end

end Kenoma.Path
