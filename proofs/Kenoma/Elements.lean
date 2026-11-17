/-
Facts about the elements a body is cut into: the weights of quadratic squares
and bricks, the mean volume ratio, how many conditions keeping the volume puts
on a block of bricks, the ties that keep a refined mesh in one piece, and the
quadratic B-spline's weights.

Rust sources: `crates/biomech/src/plane/shape.rs` (`quadratic`, `Layout`),
`crates/biomech/src/plane/mesh.rs` (`Mesh::quadtree`, `Tie`),
`crates/biomech/src/tissue/element.rs` and `tissue/solid.rs` (the brick's
mean volume ratio, `Solid::block`), `crates/biomech/src/tissue/contact.rs`
(`smooth_interpolant`). Book: `book/src/accuracy/refinement.md`,
`book/src/accuracy/higher-order.md`, and `book/src/tissue/elements.md`.
-/
import Mathlib

namespace Kenoma.Elements

open Filter Topology

noncomputable section

/-! ## Quadratic weights (`plane/shape.rs::quadratic`) -/

/-- The parent coordinates of the three nodes of a quadratic edge: −1, 0, 1. -/
def node : Fin 3 → ℝ := ![-1, 0, 1]

/-- The quadratic weight of node `a` at `s`: `s(s − 1)/2`, `1 − s²`,
`s(s + 1)/2`, as `quadratic` computes them. -/
def quad : Fin 3 → ℝ → ℝ := ![fun s => s * (s - 1) / 2, fun s => 1 - s * s,
  fun s => s * (s + 1) / 2]

/-- **The nine-node square's weights add up to one and carry an affine field
exactly.** Its weights are products of the edge weights, `N_ab(s, t) =
q_a(s) q_b(t)`; at every point they sum to 1, and they reproduce the parent
coordinates, so any affine field (a uniform stretch, shear, rotation by a small
angle) is represented without error. Rust item: `plane::shape::Layout::weights`
for `Quad9`. -/
theorem quad9_partition_affine (s t : ℝ) :
    ∑ a, ∑ b, quad a s * quad b t = 1 ∧
      ∑ a, ∑ b, quad a s * quad b t * node a = s ∧
      ∑ a, ∑ b, quad a s * quad b t * node b = t := by
  simp only [Fin.sum_univ_three, quad, node, Matrix.cons_val_zero, Matrix.cons_val_one,
    Matrix.head_cons, Matrix.cons_val_two, Matrix.tail_cons]
  refine ⟨by ring, by ring, by ring⟩

/-- **The 27-node brick's weights add up to one and carry an affine field
exactly**: the same products in three directions, `q_a(s) q_b(t) q_c(u)`. Rust
item: `plane::shape::quadratic`, the edge weight these bricks are built from
(the simulator's tissue has no 27-node brick). -/
theorem quad27_partition_affine (s t u : ℝ) :
    ∑ a, ∑ b, ∑ c, quad a s * quad b t * quad c u = 1 ∧
      ∑ a, ∑ b, ∑ c, quad a s * quad b t * quad c u * node a = s ∧
      ∑ a, ∑ b, ∑ c, quad a s * quad b t * quad c u * node b = t ∧
      ∑ a, ∑ b, ∑ c, quad a s * quad b t * quad c u * node c = u := by
  simp only [Fin.sum_univ_three, quad, node, Matrix.cons_val_zero, Matrix.cons_val_one,
    Matrix.head_cons, Matrix.cons_val_two, Matrix.tail_cons]
  refine ⟨by ring, by ring, by ring, by ring⟩

/-! ## The mean volume ratio (`tissue/element.rs`) -/

/-- **The mean volume ratio is a weighted mean of the sample points' volume
ratios.** With weights `w_g ≥ 0` summing to 1 (each sample point's share of
the brick's reference volume), `θ = Σ w_g J_g` lies between the smallest and
the largest `J_g`. Rust item: `tissue::element` (the brick's `θ`, reported by
`tissue::stress::ElementStress::volume_ratio`). -/
theorem meanVolumeRatio_between {n : ℕ} (w J : Fin n → ℝ) (hw : ∀ g, 0 ≤ w g)
    (hsum : ∑ g, w g = 1) (lo hi : ℝ) (hlo : ∀ g, lo ≤ J g) (hhi : ∀ g, J g ≤ hi) :
    lo ≤ ∑ g, w g * J g ∧ ∑ g, w g * J g ≤ hi := by
  constructor
  · calc lo = ∑ g, w g * lo := by rw [← Finset.sum_mul, hsum, one_mul]
      _ ≤ ∑ g, w g * J g := Finset.sum_le_sum fun g _ => mul_le_mul_of_nonneg_left (hlo g) (hw g)
  · calc ∑ g, w g * J g ≤ ∑ g, w g * hi :=
        Finset.sum_le_sum fun g _ => mul_le_mul_of_nonneg_left (hhi g) (hw g)
      _ = hi := by rw [← Finset.sum_mul, hsum, one_mul]

/-- **A mean volume ratio of 1 does not mean every point keeps its volume.**
Two sample points of equal weight with volume ratios ½ and 3/2 have mean 1.
That is what lets a brick with one volume ratio bend: a little too much volume
on one side and a little too little on the other cost nothing. Rust item:
`tissue::element` (a bent brick's `θ` against its points' `J`). -/
theorem meanVolumeRatio_one_not_pointwise :
    ∃ J : Fin 2 → ℝ, (∑ g, (1 / 2 : ℝ) * J g) = 1 ∧ ∀ g, J g ≠ 1 := by
  refine ⟨![1 / 2, 3 / 2], ?_, ?_⟩
  · simp only [Fin.sum_univ_two, Matrix.cons_val_zero, Matrix.cons_val_one, Matrix.head_cons]
    norm_num
  · intro g
    fin_cases g <;> norm_num

/-! ## Counting the conditions of keeping the volume (`tissue/solid.rs::Solid::block`) -/

/-- Conditions per free coordinate on a block of `n × m × k` bricks clamped on
one end face (the `m × k` face), with `per` conditions in each brick: `per·nmk`
conditions against `3 n (m + 1)(k + 1)` free coordinates. -/
def conditionRatio (per : ℝ) (n m k : ℕ) : ℝ :=
  per * n * m * k / (3 * n * (m + 1) * (k + 1))

lemma conditionRatio_eq (per : ℝ) (n m k : ℕ) (hn : 0 < n) :
    conditionRatio per n m k = per / 3 * ((m : ℝ) / (m + 1)) * ((k : ℝ) / (k + 1)) := by
  unfold conditionRatio
  have hn' : (n : ℝ) ≠ 0 := by exact_mod_cast hn.ne'
  have hm : (m : ℝ) + 1 ≠ 0 := by positivity
  have hk : (k : ℝ) + 1 ≠ 0 := by positivity
  field_simp
  ring

/-- **Refining a block does not relieve a brick that must keep its volume at
every sample point.** Clamped on one face, a block of bricks keeping its volume
at each of eight sample points puts `8/3 · m/(m+1) · k/(k+1)` conditions on
each free coordinate, whatever its length; as the bricks across shrink
(`m = k → ∞`) this rises to 8/3, more conditions than coordinates. With one
volume condition per brick it rises only to 1/3. Rust item:
`tissue::solid::Solid::block` (its node and brick counts). -/
theorem conditionRatio_limits (n : ℕ) (hn : 0 < n) :
    Tendsto (fun m : ℕ => conditionRatio 8 n m m) atTop (𝓝 (8 / 3)) ∧
      Tendsto (fun m : ℕ => conditionRatio 1 n m m) atTop (𝓝 (1 / 3)) := by
  have h1 : Tendsto (fun m : ℕ => (m : ℝ) / (m + 1)) atTop (𝓝 1) :=
    tendsto_natCast_div_add_atTop (1 : ℝ)
  have key : ∀ per : ℝ, Tendsto (fun m : ℕ => conditionRatio per n m m) atTop (𝓝 (per / 3)) := by
    intro per
    have := (tendsto_const_nhds (x := per / 3)).mul (h1.mul h1)
    simp only [mul_one] at this
    refine this.congr' (Eventually.of_forall fun m => ?_)
    show _ = conditionRatio per n m m
    rw [conditionRatio_eq per n m m hn]
    ring
  exact ⟨key 8, by simpa using key 1⟩

/-! ## Ties at a 2:1 edge (`plane/mesh.rs::Mesh::quadtree`) -/

/-- The linear interpolation along an edge from `f₀` at `s = 0` to `f₁` at
`s = 1`. -/
def lerp (f₀ f₁ s : ℝ) : ℝ := (1 - s) * f₀ + s * f₁

/-- **A tied middle node keeps a refined mesh in one piece.** Where a large
square's edge, interpolated linearly between its ends `f₀` and `f₁`, meets two
small squares, the node between them is tied to `(f₀ + f₁)/2`. Then the small
squares' interpolation along each half of the edge is the large square's
restricted to it, so the field is continuous across the edge; and an affine
field, whose value at the middle is the mean of its values at the ends, is
carried exactly on both sides. Rust item: `plane::mesh::Mesh::quadtree` (its
`Tie`s, applied by `plane::analysis::solve`). -/
theorem tie_continuous (f₀ f₁ t : ℝ) :
    lerp f₀ ((f₀ + f₁) / 2) t = lerp f₀ f₁ (t / 2) ∧
      lerp ((f₀ + f₁) / 2) f₁ t = lerp f₀ f₁ ((1 + t) / 2) ∧
      ∀ (α β : ℝ), lerp (α + β * 0) (α + β * 1) (1 / 2) = α + β * (1 / 2) := by
  unfold lerp
  refine ⟨by ring, by ring, fun α β => by ring⟩

/-! ## The quadratic B-spline (`tissue/contact.rs::smooth_interpolant`) -/

/-- The weights of the three nearest nodes of a uniform quadratic B-spline at
`t` grid spacings from the middle one: `½(½ − t)²`, `¾ − t²`, `½(½ + t)²`. -/
def bspline : Fin 3 → ℝ → ℝ := ![fun t => (1 / 2 - t) ^ 2 / 2, fun t => 3 / 4 - t ^ 2,
  fun t => (1 / 2 + t) ^ 2 / 2]

/-- **A quadratic B-spline lies within its control values.** For `|t| ≤ ½`
(the three nearest nodes, as `smooth_interpolant` picks them) the three weights
are non-negative and add up to 1, so the interpolated value lies between the
smallest and the largest of the three node values: in two and three
dimensions, products of such weights keep a spline inside the convex hull of
its control points. Only the uniform quadratic case is proved here. Rust item:
`tissue::contact::smooth_interpolant`. -/
theorem bspline_convex (t : ℝ) (ht : |t| ≤ 1 / 2) (c : Fin 3 → ℝ) (lo hi : ℝ)
    (hlo : ∀ i, lo ≤ c i) (hhi : ∀ i, c i ≤ hi) :
    (∀ i, 0 ≤ bspline i t) ∧ ∑ i, bspline i t = 1 ∧
      lo ≤ ∑ i, bspline i t * c i ∧ ∑ i, bspline i t * c i ≤ hi := by
  have hb := abs_le.mp ht
  have hnn : ∀ i, 0 ≤ bspline i t := by
    intro i
    fin_cases i <;> simp [bspline] <;> nlinarith [hb.1, hb.2]
  have hsum : ∑ i, bspline i t = 1 := by
    simp only [Fin.sum_univ_three, bspline, Matrix.cons_val_zero, Matrix.cons_val_one,
      Matrix.head_cons, Matrix.cons_val_two, Matrix.tail_cons]
    ring
  refine ⟨hnn, hsum, ?_, ?_⟩
  · calc lo = ∑ i, bspline i t * lo := by rw [← Finset.sum_mul, hsum, one_mul]
      _ ≤ ∑ i, bspline i t * c i :=
        Finset.sum_le_sum fun i _ => mul_le_mul_of_nonneg_left (hlo i) (hnn i)
  · calc ∑ i, bspline i t * c i ≤ ∑ i, bspline i t * hi :=
        Finset.sum_le_sum fun i _ => mul_le_mul_of_nonneg_left (hhi i) (hnn i)
      _ = hi := by rw [← Finset.sum_mul, hsum, one_mul]

end

end Kenoma.Elements
