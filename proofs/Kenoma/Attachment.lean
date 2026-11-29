/-
Binding an attachment by area: how many cubes of the lattice the rule can
hold to a bone.

Rust source: `crates/biomech_arm/src/tissue_binding.rs` (`area_by_cube`,
`nodes_by_area`).
Book: `book/src/tissue/attachment.md`.
-/
import Mathlib

namespace Kenoma.Attachment

/-- **Binding by area binds no more cubes than the footprint's area
allows.** Share the footprint's area among the cubes it meets, `area c ≥ 0`
in cube `c`, and bind every cube that holds at least `t`. Then the number of
cubes bound, times `t`, is at most the footprint's whole area. With
`t = share × h²` for cubes of edge `h`, a footprint of area `A` binds at most
`A / (share × h²)` cubes however finely its surface is cut into triangles: the
count is bounded by the area and the cubes, not by the triangles. The vertex
rule has no such bound. Rust items: `tissue_binding::area_by_cube`,
`nodes_by_area` (without its fallback, which binds the one cube holding the
most when no cube reaches `t`). Chapter: "Tissue pulling on bone". -/
theorem bound_cubes_area_bound {ι : Type*} (cubes : Finset ι) (area : ι → ℝ)
    (hnonneg : ∀ c ∈ cubes, 0 ≤ area c) (t : ℝ) [DecidablePred (fun c => t ≤ area c)] :
    ((cubes.filter (fun c => t ≤ area c)).card : ℝ) * t ≤ ∑ c ∈ cubes, area c := by
  calc ((cubes.filter (fun c => t ≤ area c)).card : ℝ) * t
      = ∑ _c ∈ cubes.filter (fun c => t ≤ area c), t := by
        rw [Finset.sum_const, nsmul_eq_mul]
    _ ≤ ∑ c ∈ cubes.filter (fun c => t ≤ area c), area c := by
        apply Finset.sum_le_sum
        intro c hc
        exact (Finset.mem_filter.mp hc).2
    _ ≤ ∑ c ∈ cubes, area c := by
        apply Finset.sum_le_sum_of_subset_of_nonneg (Finset.filter_subset _ _)
        intro c hc _
        exact hnonneg c hc

/-- **With its fallback, binding by area binds at most the larger of one cube
and the footprint's area over the threshold.** `nodes_by_area` binds the
cubes holding at least `t`; when there are none, it binds the one cube
holding the most, so an attachment smaller than the threshold still holds to
the bone. Whichever happens, for `t > 0` the number of cubes bound is at most
`max(1, A / t)`, `A` the footprint's area: the fallback adds no more than one
cube, and only when the rule itself binds none. Rust item:
`tissue_binding::nodes_by_area`. Chapter: "Tissue pulling on bone". -/
theorem bound_cubes_with_fallback {ι : Type*} (cubes : Finset ι) (area : ι → ℝ)
    (hnonneg : ∀ c ∈ cubes, 0 ≤ area c) {t : ℝ} (ht : 0 < t)
    [DecidablePred (fun c => t ≤ area c)] (bound : Finset ι)
    (hrule : bound = cubes.filter (fun c => t ≤ area c) ∨
      (cubes.filter (fun c => t ≤ area c) = ∅ ∧ bound.card ≤ 1)) :
    (bound.card : ℝ) ≤ max 1 ((∑ c ∈ cubes, area c) / t) := by
  rcases hrule with h | ⟨_, h⟩
  · apply le_max_of_le_right
    rw [le_div_iff₀ ht, h]
    exact bound_cubes_area_bound cubes area hnonneg t
  · apply le_max_of_le_left
    exact_mod_cast h

end Kenoma.Attachment
