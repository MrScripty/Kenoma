# R34a: traction recovered at a cut surface when the outer nodes are tied

Research lane R34a (numerical methods), 2026-11-28. Base: `feature/accurate-arm-baseline` at `87eb86c8`. A research
lane in low-resource mode: no cargo, no builds, no workspace tests. The one computation is a small numpy script
(`tools/research/r34a/tied_traction_2d.py`, about 1 s per lattice, run at the CPU's 45 W setting with two BLAS
threads on a loaded machine). Its printed output is committed beside it.

Labels: *measured* is a number printed by a run (the demonstration's, or the 3-D test's log); *derived* says how it
was got; *judgement* marks a reading that no measurement decides.

**Words used here.**
- *Cut surface*: a body's surface where it cuts through the lattice's cubes (an embedded surface), such as a vein's
  channel wall. *Free* when nothing presses on it; *pressed* when a load does.
- *Tied outer node*: a corner of a cut cube that belongs to no whole cube. It follows the trilinear map of a whole
  cube nearby, its *root*, continued outward (`biomech::tissue::extension`, after `badia2018-aggregated-unfitted`).
- *Aggregate*: a root together with the cut cubes joined to it.
- *Volume law*: the bricks' volumetric energy, `V (κ/2)(ln θ)²` with `θ` the brick's mean volume ratio, one per brick
  (`biomech::tissue::element`). Its derivative is the brick's pressure. One pressure per brick is the "Q1/P0" pairing.
- *Tie reaction*: the force a tie must exert on its node to hold it on its root's map. It is computed as the residual
  the balance leaves on that node (the "consistent nodal reaction" idea, `hughes2000-conservative`,
  `carey1985-boundary-flux`).
- *Hoop stress*: the stress along a channel's wall, around the channel.

---

## Summary

1. **The neurovascular report's conclusion needs one qualification. The ties alone do not stop convergence: the
   ties together with one volume law per cube do.**
   - The 3-D test's own printed split shows it (`measure_the_traction_on_a_channels_wall_as_the_cubes_shrink`, log of
     the NV run; section 1). On the free channel wall, tied, the error's **pressure part grows** as the cubes shrink:
     0.044, 0.073, 0.207 and 0.234 of the load on 2, 1.5, 1 and 0.75 mm cubes.
   - The **deviator part converges as it does untied**: 0.546, 0.357, 0.224 and 0.137, against untied 0.545, 0.312,
     0.194 and 0.132.
2. **Mechanism (section 2).**
   - A tied cut cube has no unknowns of its own, but it keeps its own volume law. Each aggregate then carries more
     volume conditions than its free corners can meet.
   - In tissue whose bulk modulus is 19,000 times its shear modulus, the left-over volume change is multiplied into a
     large pressure that no physical load sets. The tie reactions carry it.
   - The tie reactions add to zero force and zero moment, and they do no work on any motion the ties allow. So the
     balance and the energy ledger cannot see them.
   - The boundary nodes' patch fit then extrapolates this pressure to the surface.
3. **A 2-D analogue reproduces the 3-D signature and shows which fix converges (section 3; measured).** The case is a
   plane-strain Lamé tube built as the arm's bodies are, with the free channel wall's normal traction error over the
   load, on squares from a/2.5 to a/20:
   - **tied, as the arm:** 0.28, 0.24, 0.39, 0.41, 0.39. Not converging; the pressure part is 0.36.
   - **tied, one volume law per aggregate (in the solve):** 0.33, 0.15, 0.072, 0.050, 0.035. It converges, and the
     pressure part falls to 0.004.
   - **free outer nodes:** 0.26, 0.12, 0.065, 0.053, 0.039.
   - **a compressible control** (Poisson's ratio 0.3), tied: 0.32, 0.16, 0.093, 0.067, 0.047. It converges, so the ties
     alone are not the cause.
   - The tie reactions, tied, stay at 0.09–0.20 of the load (as a traction). With the aggregate's volume law they fall
     to 0.015–0.02.
4. **Ranking (section 4), best first:**
   1. one volume law per aggregate, in the solve;
   2. a readout that imposes the surface's known normal traction (constrained patch recovery, SPR-C-like). It
      converges with no change to the solve, but only where that traction is known;
   3. the aggregate's mean pressure in the recovery (a stopgap);
   4. ghost penalty or weak aggregation in place of the ties;
   5. untying.
   - "Fit the whole cubes only", the neurovascular report's candidate, does **not** work: the roots carry the same
     spurious pressure (0.14–0.17 of the load in the demo).
5. **A slip in the 3-D test's printed split.** With the channel's wall pressed, the test's exact pressure has the wrong
   sign. It should be `−p a²/(b² − a²)`. This moves only the printed pressure and deviator parts in that case (the
   outside's pressure part sits at 0.18–0.19 ≈ 2 × 0.093). The total traction and the assertions are unaffected.
6. **Book:** a section for `accuracy/stress.md` is drafted and marked pending implementation, with glossary entries
   (section 5). **Plan for the stress owner and the tissue lane:** section 6.

---

## 1. What the 3-D test already printed

`crates/biomech/tests/tissue_channel_walls.rs` prints, for every lattice and recovery, the rms error of the normal
traction and of its two parts, the pressure and the deviator's normal part. The NV report quoted the totals only.
Here is the split for the default recovery, taken from the run's log (`/tmp/nv2-tube.log`, not committed). It is the
case the veins need: the outside pressed and the channel wall free. Errors are over the load p.

| Cubes (mm) | Tied: total | Tied: pressure part | Tied: deviator part | Untied: total | Untied: pressure part | Untied: deviator part |
|---|---|---|---|---|---|---|
| 2 | 0.586 | 0.044 | 0.546 | 0.582 | 0.038 | 0.545 |
| 1.5 | 0.425 | 0.073 | 0.357 | 0.355 | 0.043 | 0.312 |
| 1 | 0.395 | 0.207 | 0.224 | 0.208 | 0.015 | 0.194 |
| 0.75 | 0.357 | 0.234 | 0.137 | 0.146 | 0.015 | 0.132 |

*(measured: the test's printed output.)* The deviator converges the same way with the ties as without them. The
pressure is what the ties spoil, and it gets *worse* with refinement. The 0.36–0.43 "stall" is a falling deviator
error plus a rising pressure error. The arm's walls show both parts large (pressure part 298–423 mmHg, deviator part
221–274 mmHg on 8 to 4 mm cubes, NV §2.1). There the channel is not resolved at all, so the arm cannot separate the
two causes. That the same mechanism acts in the arm is a *judgement*.

**The sign slip.** With the wall pressed (internal pressure p), Lamé's solution has `A = p a²/(b² − a²) > 0`, hoop
tension, and the pressure (positive in compression) `−A` everywhere. The test sets `exact_pressure = +p a²/(b² − a²)`
in that case. Evidence: the outside's pressure-part error sits at 0.181–0.185 on every lattice, tied or not. That is
2A/p = 2 × 12.25/131.75 = 0.186 *(derived)*. With the outside pressed the test's sign is right (`+p b²/(b² − a²)`), and
the assertions use only that case's totals.

## 2. Why tied nodes spoil the traction at a free surface (question 1)

### 2.1 The ties are a kinematic constraint, and a constraint has reactions

The arm's tied body is solved for the free nodes `y` alone. All nodes are `x = E y`, and the balance is
`Eᵀ R(x) = 0`, where `R = f_int − f_ext` is the residual on every node. Split `R` into its free and tied rows:
`R_free + Wᵀ R_tied = 0`, with `W` the ties' weights. Nothing makes `R_tied` zero *(derived)*.

`R_tied` is the force the ties exert to hold each tied node on its root's map: the constraint's reaction, exactly as
a held node's residual is its support reaction (`hughes2000-conservative`, `carey1985-boundary-flux`,
`melbo-kvamsdal-2003` read forces this way). Three properties follow from the weights summing to one and reproducing
affine maps (`Extension::carry`'s documentation states the first two):
- the reactions on the tied nodes and their counter-forces on the masters add to **zero force** and **zero moment**;
- they do **no work** on any motion the ties allow, since `δyᵀ Eᵀ R = 0`;
- so the global balance, every cut far from the surface, and the energy ledger (whose "unaccounted" term is the work
  of the unbalanced force on the unknowns) **cannot see them**.

They are a self-balanced set of hidden forces in a layer one or two cubes thick, which is exactly where a surface's
traction is read. By Saint-Venant's principle they disturb the stress only near the surface, so far-field readings
(the pull through a cut, the NV report's convex outside under 0.05 of the load) stay good.

### 2.2 Why the reactions do not shrink: one volume law per cube on a tied aggregate

A tied cut cube's corners are either nodes of whole cubes or follow a root's map, so its shape is fixed by its
aggregate's free nodes. It still has its own volume law. An aggregate of a root and k cut cubes has k + 1 volume
conditions, but only the root's free corners to meet them.
- With a modest bulk modulus this is harmless.
- With κ/μ ≈ 1.9 × 10⁴ (`eby2015` μ, `tissue-spec.toml` κ, as in the test), every cube must keep its volume to about
  1 part in 10⁴. The aggregate cannot do that for all of its cubes and still deform as the load asks.
- The cubes' pressures, `κ ln θ/θ`, are then set by these leftover conditions, not by the load, and the tie reactions
  hold them.

This is the problem the volume law was chosen to avoid. The book's [bricks chapter](../../../../book/src/tissue/elements.md) ("A brick that must keep its volume locks")
and `pointwise_volume.rs` show what too many volume conditions per corner do. There it was one condition per Gauss
point instead of per brick; here it is one per cut brick of an aggregate instead of per aggregate.

In mixed-method terms, the aggregated displacement space and the cube-wise pressure space fail the discrete inf-sup
(Babuška–Brezzi) condition near the surface. The pressure is no longer controlled by the displacement there.
`badia2018-mixed-aggregated` carries the aggregated method to the mixed Stokes problem and defines the discontinuous
pressure **per aggregate** (their equation 8), with extra stabilisation on badly shaped aggregates. Kenoma's tissue
took the aggregated displacement of `badia2018-aggregated-unfitted`, whose analysis is for the Poisson problem, but
kept a cube-wise pressure *(derived from the code: `extension.rs`, `element.rs`)*.

Evidence that this is the cause and not the ties alone (section 3, measured):
- the pressure part, not the deviator, carries the stall, in 3-D and in 2-D;
- a compressible control converges with ties;
- giving each aggregate one volume law restores convergence and cuts the tie reactions about tenfold.

### 2.3 The patch's support at the surface

The default recovery fits a linear field to the Gauss points (deviator) or brick centres (pressure) of each node's
patch. At a surface node the patch is one-sided, so the fit is an **extrapolation**. Superconvergent patch recovery
was built on interior patches (`zienkiewicz-zhu-1992a`), and boundary patches are its known weak point. That is why
SPR's descendants add the boundary's traction to the fit: `wiberg1994-spre`, `rodenas2007-sprc`, and REP's patch
equilibrium (`boroomand-zienkiewicz-1997-rep`).

On fixed Cartesian grids the problem is worse. `nadal2013-cgfem` (section 4) reports "low accuracy along the
boundaries" as the method's main drawback, and imposes the Neumann and Dirichlet conditions in each boundary patch by
Lagrange multipliers. Its first test is the same Lamé cylinder.

Here the fit's inputs, the cut and root cubes' pressures, are themselves wrong (section 2.2). A better fit of the
same data cannot help:
- leaving out half-empty cubes' points did not help (NV §2.2);
- fitting only whole cubes does not help either (section 3: 0.14–0.17), because the roots carry the spurious
  pressure too.

### 2.4 The wider literature, briefly

- **Weak imposition and multipliers.** In immersed and cut-cell methods, boundary values are usually imposed weakly:
  Nitsche's method (`burman-hansbo-2012`), or a Lagrange multiplier, which is then the traction and converges if
  stabilised (`haslinger-renard-2009`). In Kenoma the veins' channel term (`WallChannel`) and the contact already
  play this part for the *normal* traction on a loaded wall. That is why the NV round reads the vein's pressure from
  the term. They give nothing on a free wall, and nothing for the in-surface stress.
- **CutFEM and ghost penalty.** Instead of tying the outer nodes, CutFEM keeps them free and penalises jumps of the
  gradient across the faces of cut cells (`burman2010-ghost`, `burman2015-cutfem`). `badia2022-ghost-aggregation`
  links the two: penalising the distance between the solution and its aggregated extension ("weak aggregation") tends
  to strong aggregation as the penalty grows. In their tests it matched, but did not beat, the strong method's error.
- **Finite cell method.** Higher-order cells with accurate cut-cell quadrature (`parvizian2007`). The review
  `schillinger2015` (registered, not read) treats stress near boundaries. It does not fit a trilinear lattice.

## 3. The 2-D demonstration (question 3)

`tools/research/r34a/tied_traction_2d.py` (numpy only) copies the 3-D test in plane strain:
- a tube with channel radius a and outside b = (12/3.5) a, its outside pressed by P and its channel wall free (the
  veins' case);
- bilinear squares, 2 × 2 Gauss points weighted by the tissue in each quarter square, one volume law per square,
  κ/μ = 1.9 × 10⁴;
- outer nodes tied as `Aggregation::of` ties them: whole squares as roots, two face steps, the nearest root,
  extrapolated bilinear weights, held nodes independent;
- the default recovery: the deviator by a linear Gauss-point patch fit with the 0.02 floor; the pressure averaged at
  interior nodes and fitted to the inward-extended patch at boundary nodes.

Errors are rms along the free wall, over P. The columns are the normal traction and its pressure and deviator parts,
then the hoop stress as recovered and with the wall's normal traction imposed (p := s_nn, so σ_tt = s_tt − s_nn).
The last column is the tie reactions' rms, as force over h over P. *(measured: `out_tied_traction_2d.txt`.)*

| Variant | h/a | Traction | Pressure part | Deviator part | Hoop | Hoop, traction imposed | Tie reactions |
|---|---|---|---|---|---|---|---|
| Tied, as the arm | 0.4 | 0.282 | 0.055 | 0.289 | 0.323 | 0.597 | 0.201 |
| | 0.2 | 0.241 | 0.121 | 0.130 | 0.091 | 0.261 | 0.088 |
| | 0.1 | 0.390 | 0.336 | 0.065 | 0.292 | 0.128 | 0.128 |
| | 0.067 | 0.414 | 0.373 | 0.050 | 0.341 | 0.101 | 0.137 |
| | 0.05 | 0.387 | 0.357 | 0.045 | 0.332 | 0.084 | 0.170 |
| Tied, aggregate's mean pressure in the recovery | 0.2 | 0.118 | 0.030 | 0.130 | 0.152 | 0.261 | 0.088 |
| | 0.1 | 0.058 | 0.037 | 0.065 | 0.090 | 0.128 | 0.128 |
| | 0.067 | 0.036 | 0.036 | 0.050 | 0.082 | 0.101 | 0.137 |
| | 0.05 | 0.066 | 0.042 | 0.045 | 0.057 | 0.084 | 0.170 |
| Tied, pressure fitted to whole squares only | 0.1 | 0.092 | 0.130 | 0.065 | 0.183 | 0.128 | 0.128 |
| | 0.067 | 0.170 | 0.206 | 0.050 | 0.243 | 0.101 | 0.137 |
| | 0.05 | 0.144 | 0.172 | 0.045 | 0.199 | 0.084 | 0.170 |
| **Tied, one volume law per aggregate (solve)** | 0.4 | 0.334 | 0.066 | 0.289 | 0.272 | 0.588 | 0.087 |
| | 0.2 | 0.150 | 0.006 | 0.149 | 0.131 | 0.278 | 0.021 |
| | 0.1 | 0.072 | 0.007 | 0.067 | 0.043 | 0.115 | 0.015 |
| | 0.067 | 0.050 | 0.008 | 0.047 | 0.032 | 0.080 | 0.020 |
| | 0.05 | **0.035** | 0.004 | 0.034 | **0.025** | 0.058 | 0.016 |
| Free outer nodes | 0.4 | 0.260 | 0.016 | 0.249 | 0.241 | 0.500 | 0 |
| | 0.2 | 0.123 | 0.012 | 0.113 | 0.097 | 0.218 | 0 |
| | 0.1 | 0.065 | 0.006 | 0.064 | 0.056 | 0.120 | 0 |
| | 0.067 | 0.053 | 0.012 | 0.063 | 0.072 | 0.125 | 0 |
| | 0.05 | 0.039 | 0.016 | 0.053 | 0.061 | 0.100 | 0 |

**Control, compressible (κ/μ = 2.17, Poisson's ratio 0.3; `out_control_compressible.txt`):**
- tied: traction 0.315, 0.163, 0.093, 0.067, 0.047; hoop 0.296, 0.123, 0.024, 0.019, 0.015;
- free: traction 0.267, 0.120, 0.063, 0.051, 0.034.

Readings:
- **The 2-D tied case shows the 3-D signature**: a falling deviator, a pressure part that grows to about 0.36 of the
  load, and a total that stalls near 0.4. The 3-D test's h/a runs from 0.86 to 0.21 (3 to 0.75 mm cubes, a = 3.5 mm),
  so the demo goes four times finer.
- **One volume law per aggregate converges about as h¹** (0.15 → 0.072 → 0.035 as h halves). It is slightly better
  than the free nodes on the hoop stress, and its tie reactions are a tenth of the plain ties'.
- **Imposing the wall's traction converges the hoop stress with any solve**: 0.084 tied, against 0.332 as recovered.
  It depends only on the deviator, which the ties do not spoil. It costs the normal traction as a check, because that
  traction is now an input.
- **The aggregate's mean pressure in the recovery** removes most of the error but not all: its pressure part stays
  near 0.04, and the total is not monotone (0.036 then 0.066).
- **The tie reactions** are a cheap diagnostic. Where they are large, the recovered stress at that surface should not
  be trusted.

Limits *(judgement)*:
- The demo is 2-D, linear (small strain) and homogeneous. The arm is 3-D, finite-strain, with fibres and several
  materials.
- The 3-D test's split (section 1) is the evidence that the same mechanism is at work in 3-D. The fix must be
  re-measured there (plan step 2).

## 4. Methods that converge, ranked (question 2)

| Rank | Method | Expected accuracy at a cut surface | Cost in this codebase | Energy ledger | Tied nodes |
|---|---|---|---|---|---|
| 1 | **One volume law per aggregate** in the solve: `θ_A = Σ v_c / Σ V_c` over the aggregate's cubes, energy `V_A (κ/2)(ln θ_A)²`. This is the P0 case of `badia2018-mixed-aggregated`'s aggregate-wise pressure. | Best. Demo: 0.035 of the load on the free wall at h/a = 0.05, pressure part 0.004, hoop 0.025, converging about as h. It fixes the stress everywhere in the cut layer, not only at walls. | Moderate. Changes the solid's volumetric assembly (sum per aggregate), its sparsity pattern (couplings within an aggregate), `stress::sample`'s pressure, and any code that evaluates the brick volume law on its own (to be listed; section 6). A solve change: the tissue lane's and P20's files. | Native: it is an elastic energy. The ledger books it as `d_elastic`, and its force and stiffness are its exact derivatives. The discrete energy changes, so recorded baselines move and must be re-measured, not loosened. | Needs the aggregates (root per cube) kept with the `Extension`. Untied bodies are unchanged. The tie reactions fall about tenfold. |
| 2 | **Constrained surface readout** (the boundary part of SPR-C and REP): at a surface point whose normal traction t̄ is known, set the recovered pressure so that the normal traction is t̄ (free wall t̄ = 0; vein wall: the channel term's pressure; contact: its pressure). Read the in-surface stress from the deviator. | Good for the in-surface stress (hoop, fibre direction): demo hoop error 0.084 with ties, falling about as h. The normal traction is exact by construction, so it is no longer a check. Wrong wherever t̄ is not known (friction, unresolved contact). | Low. A post-processing function in `stress.rs` over the surface points, normals and known tractions. No solve change. | None (post-processing). | Works with ties as they are. It leaves the tie reactions in place, so pair it with the reaction diagnostic. |
| 3 | **The aggregate's mean pressure in the recovery** (a filter, as averaging is for the checkerboard). | Fair: demo 0.04–0.07 of the load, pressure part stalling near 0.04. | Low: `stress.rs`, plus the aggregates. | None. | Works with ties; leaves the reactions. |
| 4 | **Ghost penalty or weak aggregation** in place of strong ties (`burman2010-ghost`, `burman2015-cutfem`, `badia2022-ghost-aggregation`). | Expected as good as rank 1 if the volume law is also handled. Not demonstrated here. | High. A new face-jump energy with its Hessian, a tuned penalty, and the tissue lane's force-transmission measurements redone. | The penalty is a numerical energy and must be booked as such. | Replaces the ties. |
| 5 | **Untie** (outer nodes free). | Converges (NV 0.15 at 0.75 mm; demo 0.039). | Trivial: `tie_outer_nodes = false`. | — | Rejected by the tissue lane: with them free, bodies pulled 0.61–0.70 of their line muscles' force, against 0.78–1.09 tied (`tissue_arm.rs`, step 8 of its module description). Not proposed. |
| — | **Fit the whole cubes only** (the NV candidate). | Does not converge (demo 0.09–0.17), because the roots carry the spurious pressure. | — | — | — |
| — | **Consistent (residual) reactions** (`carey1985-boundary-flux`, `hughes2000-conservative`, `melbo-kvamsdal-2003`). | The most accurate reading of the traction on **held** surfaces (bone attachments): it is the solver's reaction. On a free surface it returns the applied load plus the tie reactions, which makes it the diagnostic rather than the fix. | Low. | Consistent by construction. | Gives the tie reactions directly. |
| — | **Finite cell method** (`parvizian2007`). | Needs higher order. | Very high. | — | Not applicable to the trilinear lattice. |

## 5. The book (question 4)

A section "Stress at a body's surface (pending implementation)" is added to `book/src/accuracy/stress.md`, before
"What this model leaves out". It explains the cut surface, the tube test, the hidden forces, and the
"one volume rule per group" fix, and it says what the model does meanwhile (reads the vein's pressure from the
channel term). The leave-out bullet "Stress in cut cubes … has not been measured" now points to it. Glossary
(`appendix/glossary/accuracy.md`): **aggregate**, **free surface**, **tie reaction** (**tied node** was already in
`glossary/arm.md`, from book lane W4). The chapter says "the stress along the wall" rather than "hoop stress".
- After the merge, the chapter's leave-out bullet keeps W4's wording and the link to *Arteries and veins*, now
  pointing to the new section. Its "fitting the whole cubes only" candidate is corrected: that does not help.
- `arm/vessels.md` (W4): the sentence giving the ties' mechanism is replaced by the refined cause (the pressure), with
  a link. No number changed.
Its numbers are listed in `book-pass-numbers.md` under "From R34a".

**Proposed lab (not built; it needs WebAssembly):** "A tube on bricks". The 2-D tube of section 3, with a toggle for
ties, a toggle for one volume law per aggregate, and a slider for the brick size. It shows the wall's traction and hoop
stress against Lamé's, and colours the tie reactions. Its checks would be the demo's table.

## 6. Implementation plan for the stress owner (with the tissue lane and P20 for step 3)

**Step 0: correct the 3-D test's printout** (`crates/biomech/tests/tissue_channel_walls.rs`, stress owner).
- With `pressed_wall`, the exact pressure should be `−PRESSURE · a²/(b² − a²)`.
- Print the split for both cases in the test's doc comment.
- Assertions unchanged.

**Step 1: keep the aggregates** (`biomech::tissue::extension`).
- `Aggregation::of` computes `roots` and drops them. Keep a `root_of_cube: Vec<Option<usize>>` in the `Aggregation`,
  and pass it to the `Solid` with the extension. `with_extension` would take it, or a new `with_aggregates`.
- Unreached cubes (`None`) are their own group.

**Step 2: the tie-reaction diagnostic** (`stress.rs` or `extension.rs`; read-only).
- After a balance, compute the full-node residual `R = f_int − f_ext`. Report `R_tied` per tied node, and per surface
  face as an equivalent traction (the sum of its corners' reactions over the face area).
- Unit test: the reactions add to zero force and moment, and `Eᵀ R = 0` to solver tolerance.
- Print them in the tube test and in `measure_the_wall_traction_as_the_walls_cubes_shrink`.

**Step 3: one volume law per aggregate** (the top-ranked fix; a solve change, so agree it with the tissue lane and
P20).
- `element.rs` already computes, per brick, the current volume and the dilatation gradient and Hessian. Expose the
  brick's tissue volume `v_c`, `∂v_c/∂x` and `∂²v_c/∂x²` without applying `U`.
- In `Solid`, for each aggregate `A`: `θ_A = Σ v_c / Σ V_c`, energy `V_A (κ/2)(ln θ_A)²`, force `U′(θ_A) Σ ∂v_c`,
  stiffness `(U″/V_A)(Σ ∂v_c)(Σ ∂v_c)ᵀ + U′ Σ ∂²v_c`. Then map through `E` as now.
- Group only cubes of one material, or with one bulk modulus. A cut cube whose material differs from its root's keeps
  its own law *(judgement)*.
- Grow the `Pattern` by the couplings within each aggregate.
- Give each member cube the aggregate's pressure in `stress::sample`.
- Behind a setting, `BodySettings::aggregate_volume`, off until measured.
- Files that evaluate the volume law and must be checked: `solid.rs` (`respond`, `assemble_as`), `element.rs`,
  `stress.rs`, `indefinite.rs`, `outer_faces.rs`, `layer_contact.rs`, `attached.rs`, `coupled.rs` and the multigrid's
  coarse operators (`multigrid/`). These come from a grep for `bulk_modulus` and `volume_ratio`; which of them need a
  change has not been checked.
- **Acceptance** (the same bars as untied, never loosened):
  - in the tube test with ties, the free wall's error falls with every refinement from 2 mm and is under 0.2 on
    0.75 mm, with the pressure part falling;
  - the tie reactions fall;
  - the untied results are unchanged;
  - the energy-ledger unit tests close as before;
  - the body pulls of `tests/tissue_muscles.rs` and `tests/tissue_belly.rs` are re-measured and reported (the ties'
    purpose), with solver cost in counts.

**Step 4: the constrained surface readout** (`stress.rs`; independent of step 3, and can come first).
- A function taking surface points (`EmbeddedPoint`), their deformed normals, and a known normal traction per point
  (zero, a channel's pressure from `WallChannel`, or a contact pressure). It returns the surface stress with
  `p := s_nn + t̄` and the in-surface components from the recovered deviator.
- Use it for the veins' walls and for any chapter that shows stress on a surface. Label the normal traction there as
  imposed.
- Test: in the 3-D tube, the hoop stress error on the free wall falls with refinement, tied (Lamé:
  `σ_θθ(a) = −2p b²/(b² − a²)`).

**Step 5: later, if wanted.**
- Full SPR-C (equilibrium and boundary constraints in each patch; `rodenas2007-sprc`, `nadal2013-cgfem`) for the
  interior near surfaces.
- Weak aggregation (`badia2022-ghost-aggregation`), if the tissue lane revisits the ties.

**What will not change** *(judgement)*: the arm's channels are 2–4 mm across and its walled bodies' cubes 4–8 mm.
Even with step 3, a wall's recovered stress in the arm is not a reading on any affordable lattice. The vein's pressure
stays the channel term's pressure (NV §2.2).

## 7. Not done

- No Rust was changed, and no cargo, test or simulation was run.
- The full book build and labcheck were not run. `mdbook build book` (without labs) and `sources.py check` were.
- Not read: the closed papers (registered at `registry` or `abstract` depth).
- `badia2018-mixed-aggregated` and `badia2022-ghost-aggregation` were read in part.
- No data requests: this lane needs none.

## Sources

Registered in `reference/sources/r34a.toml`: `badia2018-mixed-aggregated`, `badia2022-ghost-aggregation`,
`burman2010-ghost`, `burman-hansbo-2012`, `haslinger-renard-2009`, `hughes2000-conservative`,
`carey1985-boundary-flux`, `melbo-kvamsdal-2003`, `rodenas2007-sprc`, `wiberg1994-spre`,
`boroomand-zienkiewicz-1997-rep`, `nadal2013-cgfem`.

Already registered: `badia2018-aggregated-unfitted`, `zienkiewicz-zhu-1992a`, `zienkiewicz-zhu-1992b`, `sani1981`,
`burman2015-cutfem`, `parvizian2007`, `schillinger2015`, `eby2015`.
