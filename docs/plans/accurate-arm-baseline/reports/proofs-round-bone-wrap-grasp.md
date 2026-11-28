# Proofs round: bone beams, the head-and-neck wrap, the grip law, the activation rule and the forearm's rods

Written on 2026-11-27 by one delegated implementation task (lane P), on branch `worktree-agent-ac6711609537a6907`. The base was `feature/accurate-arm-baseline` at `300a4d70` (joint round 14 merged).

**What a proof here is.** A theorem says that an equation the code implements, restated over the real numbers with the code's constants, has a property for every input its hypotheses allow. It shows that the software is sound at the level of its equations. It is not evidence that the model is physically accurate: that is the comparisons with measurement. Floating point is not covered; each theorem's paired Rust test checks the same property on the implementation at sampled inputs.

## Summary

Sixteen theorems added, all proved: no `sorry`, no new axiom. `proofs/check.sh` passes with 134 theorems and 134 registered Rust tests. Each theorem has a doc comment naming the Rust items and chapter, a `claims.toml` entry, a line in the book appendix (`book/src/appendix/proofs.md`) and a paired Rust test.

| Area | Theorem (Lean) | Rust items | Paired test |
|---|---|---|---|
| Bone | `Bone.round_wall_is_the_annulus` | `bone::section::cut` (the cortex `min(A, P t − π t²)`), `hollow_ratio` | `the_wall_rule_cuts_a_round_outline_to_its_annulus` |
| Bone | `Bone.round_tube_bredt_below_polar` | `BoneSection::torsion_constant` | `bredts_constant_of_a_round_tube_is_the_thin_tubes_and_below_its_polar_moment` |
| Bone | `Bone.shared_curvature_carries_the_load` | `bone::beam::station_strain` | `the_beam_strain_carries_the_stations_force_and_moment` |
| Bone | `Bone.element_exact_for_cubics` | `bone::frame::element` (through `forearm_twist`) | `the_frames_twist_does_not_depend_on_how_many_elements_it_has` |
| Bone | `Bone.two_bar_frame_twist` | `bone::frame::forearm_twist` (`RigidEnds`) | `two_bars_joined_at_their_ends_twist_as_the_frames_closed_form` |
| Wrap | `Path.axis_cylinder_moment_arm` | `wrap::wrap` (cylinder; the neck of `HeadAndNeck`) | `a_cord_round_the_neck_has_the_necks_radius_for_its_moment_arm` |
| Wrap | `Path.clamped_projection_is_nearest` | `wrap::head_neck::HeadAndNeck::clear` | `a_wrapped_paths_straight_pieces_keep_outside_the_head_and_neck` |
| Wrap | `Path.crease_divides_the_surface` | `HeadAndNeck::crease`, `over_neck`, `on_its_part` | `a_wrapped_path_lies_on_the_head_below_the_crease_and_on_the_neck_beyond_it` |
| Grip | `Grasp.squeeze_bounds` | `grasp::grip::GripLaw::squeeze` | `the_grip_law_keeps_the_squeeze_between_its_guard_and_ceiling` |
| Grip | `Grasp.squeeze_monotone_in_load` | `GripLaw::squeeze` | `the_grip_law_never_squeezes_less_for_more_load` |
| Grip | `Grasp.squeeze_keeps_the_safety_margin` | `GripLaw::squeeze`, `GripPlan::margin`, `HandleContact::contact_margin` | `the_grip_law_holds_the_load_with_its_safety_factor_below_the_ceiling` |
| Grip | `Grasp.static_squeeze_is_the_worst_orientation` | `GripLaw::static_squeeze` | `the_still_squeeze_is_the_largest_any_orientation_of_the_weight_asks` |
| Strength | `Strength.activation_in_unit_interval` | `strength::Protocol::activation`, `end_of_range` | `every_studys_activation_lies_between_rest_and_full` |
| Strength | `Strength.fitted_factor_is_least_squares` | `strength::fitted_factor` (new; used by `strength_refit::fit`) | `the_fitted_factor_makes_the_weighted_misfit_least` |
| Rods | `Ligament.linear_stiffness_rod` | `LigamentLaw::from_linear_stiffness`, the rods `real_elbow` builds from `forearm_paths` | `the_forearms_rods_pull_never_push_at_their_measured_stiffness` |
| Binding | `Attachment.bound_cubes_with_fallback` | `tissue_binding::nodes_by_area` | `binding_by_area_with_its_fallback_binds_at_most_one_cube_or_the_area_over_the_threshold` |

The paired tests of the arm model's laws are in a new file, `crates/biomech_arm/tests/proved_properties.rs`, because `biomech` cannot depend on `biomech_arm`; `check.sh` now looks for registered tests in both crates' files.

## 1. What each statement says, and its limits

### 1.1 Bone (`proofs/Kenoma/Bone.lean`)

- **The wall rule's annulus.** For a circle of radius `R` and a wall `t ≤ R`, `min(π R², 2π R t − π t²) = π R² − π (R − t)²` and the hollow ratio is `(R − t)/R`. With the existing `round_tube_hollow_factor`, a round section's second moment is the tube's exactly. The Rust test cuts a 720-sided cylinder mesh through `SegmentGeometry::new`, so it agrees to the polygon's 1e-5, not to rounding.
- **Bredt below polar.** For a round tube the code's Bredt constant `4 A_m² t / P_m` is `2π r_m³ t` and the polar moment is `π (R⁴ − r⁴)/2`; the first is never the larger (`(R + r)² ≤ 2(R² + r²)`). This is what the code's "Bredt the softer, Polar the stiffer" relies on. **For a non-round outline it is not proved**: the code scales the outline to find the mid-wall, and no inequality was attempted for general shapes.
- **The strain carries the load.** With `ε = N/(E A) + g · y` and one gradient `g` solving `E S g = axis × M` across side-by-side members, the stress integrates to `N` and its moment about the cortex-weighted reference point to `axis × M`. Stated over weighted points (any quadrature), with each member's first moment about its own centre zero. It says the strain field is consistent with the section load; it does not say that plane sections stay plane in a real bone.
- **The element is exact for cubics; two bars twist as the closed form.** The plane element's nodal forces for the end values of any cubic are the beam equation's end shear and moment, so a chain of elements carries end loads exactly; the guided cubic then gives the frame's `2GJ/L + 24EIa²/L³`. The Rust tests go through the public `forearm_twist`: one element per bar gives forty elements' twist, and both agree with the closed form, each to the penalty ties' error (tolerance 1e-3, as the module's own test). **The penalty ties are not in the proof**: the statement is about rigid ties, and the code's ties are stiff springs.

### 1.2 The head and its neck (`proofs/Kenoma/Path.lean`)

- **Moment arm round the neck.** For a path wrapped on a cylinder about the joint's own axis, its far end turned about that axis, `L(θ) = √((f + rθ)² + h²)` and the moment arm is `r (f + rθ)/L`: at most `r`, exactly `r` when the ends are level. The brief's "moment arm equal to the radius" holds only for level ends; a climbing path has `r` times the cosine of its climb. The Rust test checks both on the head-and-neck obstacle.
- **`clear` finds the nearest point.** The clamped projection `clear` evaluates is the point of the straight piece nearest the centre (and, across the axis, nearest the axis, the shadow of a straight piece being straight). So a piece that passes the test is outside the head and the neck at every point.
- **The crease divides the surface.** Beyond the crease height `√(R² − r²)`, a point on or outside the neck is on or outside the head, and a point of the head's sphere is on or inside the neck.
- **Not proved: that the path found is outside, or the shortest.** The chosen path is the shortest of the candidates that pass `clear` and `on_its_part`; when none passes, the module gives the shortest candidate found, the sphere's among them, which may enter the surface. Newton's method for the meeting point and the four-unknown search are not proved to converge. The proofs cover the tests the choice is made by, not the search.

### 1.3 The grip law (`proofs/Kenoma/Grasp.lean`)

- Bounds: never above the ceiling; never below the guard while the guard is below the ceiling.
- Monotone: more load across, more load along in size, or a larger offset never gives less squeeze.
- Safety margin: with the gain `S/(2wμ)`, a non-negative offset, `L⊥ > 0` and the wanted squeeze within the ceiling, the weaker contact's margin is at least `S`. **Where the ceiling binds (341 N), the margin can fall below `S`; nothing is claimed there.** The slip reflex and the spline that interpolates the planned squeeze between samples are not covered: a natural cubic spline can overshoot between samples, so the margin is proved at the samples' law, not along the spline.
- The still squeeze `W√(g² + 1/4)` is exactly the largest the law asks of a still weight in any orientation (Cauchy–Schwarz, attained at `arctan 2g`).

### 1.4 The activation rule and the specific tension (`proofs/Kenoma/Strength.lean`)

- **Bounds.** The end-of-range factor lies in `[0.4, 1]` and never rises towards the end of the range; `max(REST, a)` lies in `[REST, 1]` for the agonists' `VOLUNTARY` times it and for any table value `a ≤ 1`. **The table is tested, not proved**: its constants are data, and restating them in Lean would prove only that the copy is at most 1. The Rust test runs `Protocol::activation` over every protocol, group, side, direction and flexion flag at angles across and beyond four ranges (one ending at 40°, where the end-of-range fraction is undefined in double precision; `f64::min` gives 1 or 0.4, inside the bound). A new variant added to `Protocol` or `Group` must be added to the test's lists.
- **The specific-tension fit** is the weighted least-squares factor: `Σ w(cm − y)² = Σ w(c*m − y)² + (c − c*)² Σ w m²`. To pair the proof with the code, the factor's formula moved into `biomech_arm::strength::fitted_factor` and `tests/strength_refit.rs` calls it (same arithmetic, same order, so the same number). The statement is about the fit only: it treats each model moment as proportional to the specific tension, which holds with rigid tendons and only nearly with stretching ones.

### 1.5 The forearm's rods (`proofs/Kenoma/Ligament.lean`)

The membrane's two rods and the distal restraints are `LigamentLaw::from_linear_stiffness(l₀, k, 0.5 e/l₀)` (`real_elbow`'s private `rod`). For `l₀ > 0`, `k ≥ 0`, `e > 0`: never negative; zero at and below `l₀`; beyond the toe the line `k (l − l₀ − e/2)` of slope exactly `k`; and along any differentiable motion the energy changes at force times the rate of lengthening (with the existing `energy_antiderivative`). The Rust test builds the laws with the module's own constants, because `rod` is private; it does not read the rods out of a built elbow.

### 1.6 Binding by area (`proofs/Kenoma/Attachment.lean`)

The existing bound left the fallback out. With it (one cube when none reaches `t`), at most `max(1, A/t)` cubes are bound. The Rust test runs `nodes_by_area` on a box's face at four lattices and seven thresholds, including thresholds no cube reaches.

## 2. Changes outside `proofs/`

- `crates/biomech_arm/src/strength.rs`: new `pub fn fitted_factor` (14 lines). `crates/biomech_arm/tests/strength_refit.rs`: `fit` calls it. This is a small edit to another lane's test, for the pairing; the fitted factor is unchanged.
- `crates/biomech/tests/proved_properties.rs`: eight tests; `crates/biomech_arm/tests/proved_properties.rs`: new, eight tests.
- `proofs/check.sh`: the Rust test may be in either crate's `proved_properties.rs`.
- `proofs/README.md`: layout table, the two test files, the rule for where a paired test goes.
- `book/src/appendix/proofs.md`: the new statements, and two new sections, "Holding a handle" and "Strength tests".

## 3. Checks

- `proofs/check.sh`: OK, 134 theorems, 134 Rust tests (after merging `c12d90ae`).
- `cargo test -p biomech -p biomech_arm --test proved_properties`: 126 and 8 passed.
- Workspace (`cargo test --workspace`, before the merge): 22 failing, the base's 22 (joint round 14's count): `atlas_forearm` 4, `atlas_shoulder` 1, `tissue_muscles` 1, `arm_catchup` 4, `arm_part` 9, `interfaces_remesh` 1, `joints` 2. All are chapter numbers awaiting the book pass or known disagreements recorded in earlier reports; none is in code this round changed. `strength_refit` passes with `fitted_factor`.
- Clippy clean on `biomech` and `biomech_arm` (with tests); `arm_builder --check` passes; `sources.py check` ok; the book builds; labcheck: 109, 0 failed.

### What changed in the merge

The base's bone round added `joined_station_strain` (each member with its own load) beside `station_strain`; `station_strain` keeps the shared axial strain and gradient, so `shared_curvature_carries_the_load` still describes it. `joined_station_strain` is not covered. The frame's `element` is unchanged.

The new `crates/biomech/src/vessel/` was not covered: its hydrostatic pressure and Laplace balance are identities (which `proofs/README.md` excludes), and its GOH wall stresses would need a derivative proof of the energy with dispersion, more than a simple round.

## 4. For the owner

- **Moment arm "equal to the radius".** It is equal only for a path whose ends are level; a climbing path has less. The statement proved is the general one.
- **Not proved, worth a later round:** Bredt below polar for a general (non-round) outline; the penalty ties' error in the frame; the head-and-neck search's convergence; the grip spline between samples.
