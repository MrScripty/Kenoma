/-
Bone as a hollow beam: the stiffness a long bone's cortex keeps of the solid
outline it fills, the strain a section's load sets up in it, and the beam
element of the forearm's joined frame.

Rust sources: `crates/biomech/src/bone/section.rs` (`BoneSection::hollow_ratio`,
`BoneSection::hollow_factor`, `BoneSection::moment`,
`BoneSection::torsion_constant`, the wall rule in `cut`),
`crates/biomech/src/bone/beam.rs` (`station_strain`) and
`crates/biomech/src/bone/frame.rs` (the element `element`, `forearm_twist`).
Book: `book/src/arm/bone-bending.md`.
-/
import Mathlib

namespace Kenoma.Bone

open Real

noncomputable section

/-- `BoneSection::hollow_ratio`: `√(1 − A_c / A)`, the size of the hollow
over the size of the outline, for a cortex of area `A_c` inside an outline
of area `A`. -/
def hollowRatio (cortical area : ℝ) : ℝ := sqrt (1 - cortical / area)

/-- **For a round tube the hollow factor is exact.** Take a circular outline
of radius `R` (area `A = π R²`) and a cortex of area `A_c` with
`0 ≤ A_c ≤ A`. The hollow of radius `s R`, with `s = √(1 − A_c/A)`, leaves
exactly the cortex's area, and the tube's second moment `π (R⁴ − (sR)⁴)/4`
is the solid disc's `π R⁴/4` times `1 − s⁴`, the factor `hollow_factor`
applies to the solid outline. Rust items: `bone::section::BoneSection::
hollow_ratio`, `hollow_factor`, `moment`. Chapter: "How much does a bone
bend?". -/
theorem round_tube_hollow_factor {R cortical : ℝ} (hR : 0 < R) (hc : 0 ≤ cortical)
    (hle : cortical ≤ π * R ^ 2) :
    π * R ^ 2 - π * (hollowRatio cortical (π * R ^ 2) * R) ^ 2 = cortical ∧
      π * (R ^ 4 - (hollowRatio cortical (π * R ^ 2) * R) ^ 4) / 4
        = π * R ^ 4 / 4 * (1 - hollowRatio cortical (π * R ^ 2) ^ 4) := by
  have hA : 0 < π * R ^ 2 := by positivity
  have hfrac : cortical / (π * R ^ 2) ≤ 1 := (div_le_one hA).mpr hle
  have hs2 : hollowRatio cortical (π * R ^ 2) ^ 2 = 1 - cortical / (π * R ^ 2) := by
    unfold hollowRatio
    rw [sq_sqrt (by linarith)]
  refine ⟨?_, by ring⟩
  have : π * (hollowRatio cortical (π * R ^ 2) * R) ^ 2
      = π * R ^ 2 * hollowRatio cortical (π * R ^ 2) ^ 2 := by ring
  rw [this, hs2]
  field_simp

/-- **A hollow section keeps at least its area's share of the stiffness, and
the thinner the wall the less it keeps.** For a hollow ratio `s` in `[0, 1]`
the factor `1 − s⁴` lies between `1 − s²`, the cortex's share of the area,
and 1; and it falls as `s` grows. So a bone's cortex, which holds most of the
outline's area, keeps more than that share of its bending stiffness. Rust
item: `bone::section::BoneSection::hollow_factor`. Chapter: "How much does a
bone bend?". -/
theorem hollow_factor_bounds {s t : ℝ} (hs : 0 ≤ s) (hs1 : s ≤ 1) (hst : s ≤ t) :
    1 - s ^ 2 ≤ 1 - s ^ 4 ∧ 1 - s ^ 4 ≤ 1 ∧ 1 - t ^ 4 ≤ 1 - s ^ 4 := by
  have h2 : s ^ 4 ≤ s ^ 2 := by
    have : s ^ 2 ≤ 1 := by nlinarith
    nlinarith [sq_nonneg s]
  refine ⟨by linarith, by nlinarith [pow_two_nonneg (s ^ 2)], ?_⟩
  have : s ^ 4 ≤ t ^ 4 := pow_le_pow_left₀ hs hst 4
  linarith

/-! ## The wall rule and the torsion constants of a round tube -/

/-- The cortex `cut` gives a section: `min(A, P t − π t²)`, for an outline of
area `A` and perimeter `P` and a wall `t` thick. -/
def corticalArea (area perimeter t : ℝ) : ℝ := min area (perimeter * t - π * t ^ 2)

/-- **For a round outline the wall rule gives exactly the annulus.** A circle
of radius `R` (area `π R²`, perimeter `2 π R`) with a wall `t` thick,
`t ≤ R`, gets the cortex `π R² − π (R − t)²`, the area between the
outline and the circle of radius `R − t`, and the hollow ratio
`√(1 − A_c/A)` is then `(R − t)/R`: the hollow is the circle inside the wall.
With `round_tube_hollow_factor`, the section's second moment is exactly the
tube's `π (R⁴ − (R − t)⁴)/4`. Rust items: `bone::section::cut` (the cortex),
`BoneSection::hollow_ratio`. Chapter: "How much does a bone bend?". -/
theorem round_wall_is_the_annulus {R t : ℝ} (hR : 0 < R) (htR : t ≤ R) :
    corticalArea (π * R ^ 2) (2 * π * R) t = π * R ^ 2 - π * (R - t) ^ 2 ∧
      hollowRatio (corticalArea (π * R ^ 2) (2 * π * R) t) (π * R ^ 2) = (R - t) / R := by
  have hpi := pi_pos
  have hwall : 2 * π * R * t - π * t ^ 2 = π * R ^ 2 - π * (R - t) ^ 2 := by ring
  have harea : corticalArea (π * R ^ 2) (2 * π * R) t = π * R ^ 2 - π * (R - t) ^ 2 := by
    unfold corticalArea
    rw [hwall]
    apply min_eq_right
    nlinarith [sq_nonneg (R - t)]
  refine ⟨harea, ?_⟩
  unfold hollowRatio
  rw [harea]
  have hA : π * R ^ 2 ≠ 0 := by positivity
  have : 1 - (π * R ^ 2 - π * (R - t) ^ 2) / (π * R ^ 2) = ((R - t) / R) ^ 2 := by
    field_simp
    ring
  rw [this, sqrt_sq (div_nonneg (by linarith) hR.le)]

/-- `BoneSection::torsion_constant(Torsion::Bredt)`: `4 A_m² t / P_m`, with the
mid-wall outline the outer one scaled by `(1 + s)/2`, so `A_m = A ((1 + s)/2)²`
and `P_m = P (1 + s)/2`. -/
def bredt (area perimeter t s : ℝ) : ℝ :=
  4 * (area * ((1 + s) / 2) ^ 2) * (area * ((1 + s) / 2) ^ 2) * t / (perimeter * (1 + s) / 2)

/-- `BoneSection::torsion_constant(Torsion::Polar)`: the trace of the hollow
section's second moments, the solid outline's `I₁ + I₂` times `1 − s⁴`. -/
def polar (solidTrace s : ℝ) : ℝ := solidTrace * (1 - s ^ 4)

/-- **For a round tube Bredt's constant is the thin-walled tube's `2 π r_m³ t`
and never more than the polar moment.** Take a round outline of radius `R`
and the hollow of radius `r = R − t` the wall rule leaves
(`round_wall_is_the_annulus`), so `s = r/R`. Bredt's formula as the code
writes it is then `2 π r_m³ t` with the mid-wall radius `r_m = (R + r)/2`,
the textbook thin tube, and the polar moment is the tube's exact
`π (R⁴ − r⁴)/2`. Bredt's is the smaller of the two, equal only when the wall
has no thickness, because `(R + r)² ≤ 2 (R² + r²)`. So the two settings of
`Torsion` bracket the tube's stiffness as the code's documentation says,
Bredt's the softer. Rust item: `bone::section::BoneSection::torsion_constant`.
Chapter: "How much does a bone bend?". -/
theorem round_tube_bredt_below_polar {R r : ℝ} (hR : 0 < R) (hr : 0 ≤ r) (hrR : r ≤ R) :
    bredt (π * R ^ 2) (2 * π * R) (R - r) (r / R) = 2 * π * ((R + r) / 2) ^ 3 * (R - r) ∧
      polar (π * R ^ 4 / 2) (r / R) = π * (R ^ 4 - r ^ 4) / 2 ∧
      bredt (π * R ^ 2) (2 * π * R) (R - r) (r / R) ≤ polar (π * R ^ 4 / 2) (r / R) := by
  have hpi := pi_pos
  have hR0 : R ≠ 0 := hR.ne'
  have hsum : 0 < R + r := by linarith
  have hb : bredt (π * R ^ 2) (2 * π * R) (R - r) (r / R)
      = 2 * π * ((R + r) / 2) ^ 3 * (R - r) := by
    unfold bredt
    have hden : 2 * π * R * (1 + r / R) / 2 = π * (R + r) := by
      field_simp
      ring
    rw [hden]
    field_simp
    ring
  have hp : polar (π * R ^ 4 / 2) (r / R) = π * (R ^ 4 - r ^ 4) / 2 := by
    unfold polar
    field_simp
    ring
  refine ⟨hb, hp, ?_⟩
  rw [hb, hp]
  have key : (R + r) ^ 2 / 4 ≤ (R ^ 2 + r ^ 2) / 2 := by nlinarith [sq_nonneg (R - r)]
  have h4 : π * (R ^ 4 - r ^ 4) / 2 = π * ((R - r) * (R + r)) * ((R ^ 2 + r ^ 2) / 2) := by
    ring
  have h3 : 2 * π * ((R + r) / 2) ^ 3 * (R - r)
      = π * ((R - r) * (R + r)) * ((R + r) ^ 2 / 4) := by ring
  rw [h4, h3]
  have hprod : 0 ≤ π * ((R - r) * (R + r)) := by
    apply mul_nonneg hpi.le
    apply mul_nonneg <;> linarith
  exact mul_le_mul_of_nonneg_left key hprod

/-! ## Strain across a station of side-by-side bones -/

/-- **The beam strain carries exactly the station's axial force and bending
moment.** `station_strain` gives every point of a member's section the axial
strain `ε = ε₀ + g · y`, with `y` the point's place from that member's own
centre, `ε₀ = N / (E A)` over the cortices' whole area `A`, and one gradient
`g` shared by the members: the solution of `E S g = m`, with `S` the sum of
the members' hollow second moments and `m = axis × M` the bending moment
turned a quarter turn in the section's plane. Write the sections as weighted
points (`w` the area each stands for), each member's first moment about its
own centre zero, the members' centres `c` measured from the reference point
(`reference_point`, the cortex-weighted centre, so `Σ A_k c_k = 0`) and their
second moments adding up to `S`. Then the stress `E ε` adds up to the axial
force `N`, and its moment about the reference point to `m`, which is the
bending moment `M` turned back: the strain the code reads off each outline is
one the station's load produces. Rust item: `bone::beam::station_strain`.
Chapter: "How much does a bone bend?". -/
theorem shared_curvature_carries_the_load {κ ι : Type*} (members : Finset κ)
    (pts : κ → Finset ι) (w y₁ y₂ : κ → ι → ℝ) (c₁ c₂ : κ → ℝ)
    {E N A S₁₁ S₁₂ S₂₂ m₁ m₂ g₁ g₂ : ℝ} (hE : E ≠ 0) (hA0 : A ≠ 0)
    (hA : ∑ k ∈ members, ∑ p ∈ pts k, w k p = A)
    (hfirst₁ : ∀ k ∈ members, ∑ p ∈ pts k, w k p * y₁ k p = 0)
    (hfirst₂ : ∀ k ∈ members, ∑ p ∈ pts k, w k p * y₂ k p = 0)
    (hcentre₁ : ∑ k ∈ members, c₁ k * ∑ p ∈ pts k, w k p = 0)
    (hcentre₂ : ∑ k ∈ members, c₂ k * ∑ p ∈ pts k, w k p = 0)
    (hS₁₁ : ∑ k ∈ members, ∑ p ∈ pts k, w k p * y₁ k p * y₁ k p = S₁₁)
    (hS₁₂ : ∑ k ∈ members, ∑ p ∈ pts k, w k p * y₁ k p * y₂ k p = S₁₂)
    (hS₂₂ : ∑ k ∈ members, ∑ p ∈ pts k, w k p * y₂ k p * y₂ k p = S₂₂)
    (hg₁ : E * (S₁₁ * g₁ + S₁₂ * g₂) = m₁) (hg₂ : E * (S₁₂ * g₁ + S₂₂ * g₂) = m₂) :
    ∑ k ∈ members, ∑ p ∈ pts k,
        E * (N / (E * A) + g₁ * y₁ k p + g₂ * y₂ k p) * w k p = N ∧
      ∑ k ∈ members, ∑ p ∈ pts k,
        E * (N / (E * A) + g₁ * y₁ k p + g₂ * y₂ k p) * w k p * (c₁ k + y₁ k p) = m₁ ∧
      ∑ k ∈ members, ∑ p ∈ pts k,
        E * (N / (E * A) + g₁ * y₁ k p + g₂ * y₂ k p) * w k p * (c₂ k + y₂ k p) = m₂ := by
  set e₀ := N / (E * A) with he₀
  have hN : E * e₀ * A = N := by rw [he₀]; field_simp; ring
  have sum_y₁ : ∑ k ∈ members, ∑ p ∈ pts k, w k p * y₁ k p = 0 :=
    Finset.sum_eq_zero hfirst₁
  have sum_y₂ : ∑ k ∈ members, ∑ p ∈ pts k, w k p * y₂ k p = 0 :=
    Finset.sum_eq_zero hfirst₂
  have cross (c : κ → ℝ) (y : κ → ι → ℝ)
      (hy : ∀ k ∈ members, ∑ p ∈ pts k, w k p * y k p = 0) :
      ∑ k ∈ members, ∑ p ∈ pts k, w k p * y k p * c k = 0 := by
    apply Finset.sum_eq_zero
    intro k hk
    rw [← Finset.sum_mul, hy k hk, zero_mul]
  have centre (c : κ → ℝ) (hc : ∑ k ∈ members, c k * ∑ p ∈ pts k, w k p = 0) :
      ∑ k ∈ members, ∑ p ∈ pts k, w k p * c k = 0 := by
    rw [← hc]
    apply Finset.sum_congr rfl
    intro k _
    rw [Finset.mul_sum]
    apply Finset.sum_congr rfl
    intro p _
    ring
  refine ⟨?_, ?_, ?_⟩
  · have h : ∀ k p, E * (e₀ + g₁ * y₁ k p + g₂ * y₂ k p) * w k p
        = E * e₀ * w k p + E * g₁ * (w k p * y₁ k p) + E * g₂ * (w k p * y₂ k p) := by
      intro k p; ring
    simp only [h, Finset.sum_add_distrib, ← Finset.mul_sum, hA, sum_y₁, sum_y₂]
    rw [← hN]; ring
  · have h : ∀ k p, E * (e₀ + g₁ * y₁ k p + g₂ * y₂ k p) * w k p * (c₁ k + y₁ k p)
        = E * e₀ * (w k p * c₁ k) + E * e₀ * (w k p * y₁ k p)
          + E * g₁ * (w k p * y₁ k p * c₁ k) + E * g₂ * (w k p * y₂ k p * c₁ k)
          + E * g₁ * (w k p * y₁ k p * y₁ k p) + E * g₂ * (w k p * y₁ k p * y₂ k p) := by
      intro k p; ring
    simp only [h, Finset.sum_add_distrib, ← Finset.mul_sum, sum_y₁, hS₁₁, hS₁₂,
      centre c₁ hcentre₁, cross c₁ y₁ hfirst₁, cross c₁ y₂ hfirst₂]
    rw [← hg₁]; ring
  · have h : ∀ k p, E * (e₀ + g₁ * y₁ k p + g₂ * y₂ k p) * w k p * (c₂ k + y₂ k p)
        = E * e₀ * (w k p * c₂ k) + E * e₀ * (w k p * y₂ k p)
          + E * g₁ * (w k p * y₁ k p * c₂ k) + E * g₂ * (w k p * y₂ k p * c₂ k)
          + E * g₁ * (w k p * y₁ k p * y₂ k p) + E * g₂ * (w k p * y₂ k p * y₂ k p) := by
      intro k p; ring
    simp only [h, Finset.sum_add_distrib, ← Finset.mul_sum, sum_y₂, hS₁₂, hS₂₂,
      centre c₂ hcentre₂, cross c₂ y₁ hfirst₁, cross c₂ y₂ hfirst₂]
    rw [← hg₂]; ring

/-! ## The beam element of the forearm's frame -/

/-- The nodal forces of `frame::element`'s bending part in one plane: the
plane element of stiffness `EI` and length `l` times the nodal values
`(w₀, θ₀, w_l, θ_l)` (displacement and slope at each end), the four rows of
`plane` in the code. -/
def elementForces (EI l w₀ θ₀ wₗ θₗ : ℝ) : ℝ × ℝ × ℝ × ℝ :=
  (EI * (12 / l ^ 3 * w₀ + 6 / l ^ 2 * θ₀ - 12 / l ^ 3 * wₗ + 6 / l ^ 2 * θₗ),
   EI * (6 / l ^ 2 * w₀ + 4 / l * θ₀ - 6 / l ^ 2 * wₗ + 2 / l * θₗ),
   EI * (-12 / l ^ 3 * w₀ - 6 / l ^ 2 * θ₀ + 12 / l ^ 3 * wₗ - 6 / l ^ 2 * θₗ),
   EI * (6 / l ^ 2 * w₀ + 2 / l * θ₀ - 6 / l ^ 2 * wₗ + 4 / l * θₗ))

/-- **The beam element is exact for every unloaded beam.** Give an element of
length `l ≠ 0` the end values of a cubic deflection
`w(z) = c₀ + c₁ z + c₂ z² + c₃ z³`. Its nodal forces are `EI` times
`(w‴, −w″(0), −w‴, w″(l))`: the shear force and bending moment the beam
equation gives the cubic at each end. A beam with no load along its length
bends as a cubic, so where two elements of one cubic meet their forces
cancel, and a row of elements of any lengths carries end loads exactly as the
beam equation does. For the cantilever (`c₀ = c₁ = 0`, a tip force `P`) the
tip moves `P l³/(3 EI)` and turns `P l²/(2 EI)`; an end moved `δ` with both
slopes held takes `12 EI δ / l³`. Those are the closed forms the module's
unit tests and `two_bar_frame_twist` use. Rust item: `bone::frame::element`
(through `forearm_twist`). Chapter: "How much does a bone bend?". -/
theorem element_exact_for_cubics (EI : ℝ) {l : ℝ} (hl : l ≠ 0) (c₀ c₁ c₂ c₃ : ℝ) :
    elementForces EI l c₀ c₁ (c₀ + c₁ * l + c₂ * l ^ 2 + c₃ * l ^ 3)
        (c₁ + 2 * c₂ * l + 3 * c₃ * l ^ 2)
      = (EI * (6 * c₃), -(EI * (2 * c₂)), -(EI * (6 * c₃)), EI * (2 * c₂ + 6 * c₃ * l)) := by
  unfold elementForces
  refine Prod.ext ?_ (Prod.ext ?_ (Prod.ext ?_ ?_)) <;> simp only <;> field_simp <;> ring

/-- **Two bars joined at both ends twist as a frame, `2 GJ/L + 24 EI a²/L³`
per radian.** Two equal bars `2a` apart, clamped at one end and joined at the
other by a rigid plate, are twisted by turning the plate by `φ` about the line
midway between them. Each bar's end moves `±a φ` sideways with its slope
held, so the bar bends as the cubic `δ (3 z²/L² − 2 z³/L³)` with `δ = ±a φ`
(zero displacement and slope at the clamp, `δ` and zero slope at the plate),
and by `element_exact_for_cubics` its end force is `12 EI δ / L³`, whatever
the number of elements along it. Each bar also twists, taking `GJ φ / L`.
The torque on the plate is then `φ (2 GJ/L + 24 EI a²/L³)`, the closed form
the frame's unit test and the paired Rust test compare `forearm_twist` with.
Rust items: `bone::frame::element`, `bone::frame::forearm_twist`
(`Joining::RigidEnds`). Chapter: "How much does a bone bend?". -/
theorem two_bar_frame_twist (EI GJ a φ : ℝ) {L : ℝ} (hL : L ≠ 0) :
    (3 * (a * φ) / L ^ 2 * L ^ 2 + -2 * (a * φ) / L ^ 3 * L ^ 3 = a * φ ∧
        2 * (3 * (a * φ) / L ^ 2) * L + 3 * (-2 * (a * φ) / L ^ 3) * L ^ 2 = 0) ∧
      (elementForces EI L 0 0 (a * φ) 0).2.2.1 = 12 * EI * (a * φ) / L ^ 3 ∧
      2 * (GJ / L * φ) + a * (elementForces EI L 0 0 (a * φ) 0).2.2.1
          - a * (elementForces EI L 0 0 (-(a * φ)) 0).2.2.1
        = φ * (2 * GJ / L + 24 * EI * a ^ 2 / L ^ 3) := by
  have hc : 3 * (a * φ) / L ^ 2 * L ^ 2 + -2 * (a * φ) / L ^ 3 * L ^ 3 = a * φ := by
    field_simp; ring
  have hs : 2 * (3 * (a * φ) / L ^ 2) * L + 3 * (-2 * (a * φ) / L ^ 3) * L ^ 2 = 0 := by
    field_simp; ring
  refine ⟨⟨hc, hs⟩, ?_, ?_⟩
  · simp only [elementForces]; field_simp; ring
  · simp only [elementForces]; field_simp; ring

end

end Kenoma.Bone
