# Machine-checked proofs

## Purpose

The simulator's algorithms lean on mathematical facts about its own equations:
a bisection needs a root to exist, an inverse function has to be an inverse, a
state must not leave its valid range, and a test that compares the simulator
with a closed-form answer needs that answer to be right. This directory proves
those facts in [Lean 4](https://lean-lang.org) with
[mathlib](https://github.com/leanprover-community/mathlib4), so that they are
checked by a proof checker instead of taken on trust.

## What the proofs establish, and what they do not

Each theorem is about a formula that `crates/biomech` or `crates/biomech_arm`
implements, restated
over the real numbers with the same structure and the same constants, copied
digit for digit.

- They establish that the **equations** have the stated property for every
  real input that meets the stated hypotheses.
- They do not establish anything about **floating-point arithmetic**. The Rust
  code evaluates the same formulas in double precision, with rounding. The
  tests in `crates/biomech/tests/proved_properties.rs` (the laws of
  `biomech`) and `crates/biomech_arm/tests/proved_properties.rs` (the arm
  model's own laws: the grip, the strength studies, binding tissue) exercise
  every proved property on the implementation at many sampled inputs, which
  ties the two together without proving the code.
- They do not establish that the model **agrees with a body**. A proof that
  the tendon curve is increasing says nothing about whether a real tendon
  follows that curve. Agreement with measurement is the job of the comparisons
  against published data elsewhere in the repository.
- They do not read the Rust source. If a formula or constant changes in
  `crates/biomech` or `crates/biomech_arm`, the matching Lean definition must
  be changed by hand, and
  the paired Rust test is what notices a mismatch.

One modelling choice needs saying. A Gaussian term of the active force–length
curve divides by a width that is zero at one fibre length. In double precision
the quotient is infinite and the term evaluates to 0, which is also its limit.
Real division by zero is defined as 0 in Lean, which would give a different
value at that single point, so the Lean definition states the value 0 there
explicitly (`Kenoma.Muscle.activeTerm`).

## Layout

| Path | Contents |
| --- | --- |
| `Kenoma/Muscle.lean` | Muscle curves, activation dynamics, pennation, fibre–tendon balance |
| `Kenoma/Ligament.lean` | Ligament force law; the forearm's tension-only rods built from a stiffness in N/m |
| `Kenoma/Path.lean` | Path length, moment arms, wrapping; a tendon held on its curve, and the capstan factor of a sheath; the head and neck of a bone: a cord's moment arm round the neck, the nearest-point test that keeps a path outside, the crease between head and neck |
| `Kenoma/TimeStepping.lean` | Euler rules, Runge–Kutta 4, Dormand–Prince, TR-BDF2 on linear test problems; the tissue integrators (backward Euler, trapezoidal), the step as a minimisation, and the damped trapezoidal and backward Euler steps' energy loss |
| `Kenoma/Control.lean` | Least-effort load sharing and its box-constrained solver |
| `Kenoma/Tissue.lean` | Isochoric neo-Hookean law, volumetric energy, uniaxial benchmarks; the Kelvin–Voigt damping's sign and rigid-motion invariance; decrement and damping ratio |
| `Kenoma/Rigid.lean` | Double-pendulum mass matrix, pendulum energy |
| `Kenoma/Shape.lean` | Area of a Fourier section, Cavalieri's rule, fibres pushed forward through a parametrisation, the Bernstein test for a brick's Jacobian, the discrete maximum principle |
| `Kenoma/Interfaces.lean` | An embedded point's force and moment shared among its carriers; the penalty and tie energies; nodal forces of a uniform pressure by segment integration; the IPC barrier's derivatives, clamp, growth and convexity; the step cut below the time of impact |
| `Kenoma/Sheets.lean` | Incompressible membrane thickness and matrix stress, Laplace's law for a ring of sides, beam-theory recovery of a rod's stress |
| `Kenoma/Convergence.lean` | The order of convergence read from three answers; Richardson extrapolation |
| `Kenoma/Stress.lean` | Symmetry of the Cauchy stress, fibre stress between the principal stresses, von Mises without pressure, the nodal average and the checkerboard, patch fits |
| `Kenoma/Elements.lean` | Quadratic weights, the mean volume ratio, counting volume conditions, ties at a 2:1 edge, the quadratic B-spline |
| `Kenoma/Lattice.lean` | Trilinear weights (sum to one, carry affine motions), the weight of a cut brick shared among its corners, copies of a brick for each piece of its material |
| `Kenoma/Newton.lean` | A mass term or shift larger than the worst downward curvature makes the stiffness positive definite |
| `Kenoma/Bone.lean` | The hollow section of a long bone: the round tube's exact hollow factor and its bounds, the wall rule's annulus, Bredt's and the polar torsion constants; the beam strain carries the section's load; the frame's beam element is exact for cubics, and two bars joined at their ends twist as the closed form |
| `Kenoma/Attachment.lean` | Binding an attachment by area binds no more cubes than its area over the threshold, and with its fallback at most one cube more |
| `Kenoma/Grasp.lean` | The grip-force law: the squeeze's bounds, its monotonicity in the load, the safety margin it keeps, the still squeeze as the worst orientation |
| `Kenoma/Strength.lean` | The per-study activation rule stays in `[REST, 1]`; the specific tension's fit is the weighted least-squares factor |
| `claims.toml` | The registry: one entry per theorem |
| `check.sh` | Clean build and audit of every registered theorem |
| `install_toolchain.sh` | Installs the pinned Lean release into `.tools/` |

`claims.toml` gives, for each theorem, its Lean name, a one-sentence statement,
its hypotheses in words, the Rust item it is about and the Rust test that
exercises the same property. A reader's version of the same list is the book
appendix `book/src/appendix/proofs.md`.

## Running the check

Install the toolchain once. It goes into the repository's git-ignored `.tools/`
directory (shared by all worktrees of the checkout); nothing is written to the
home directory or a shell profile, and no elevated rights are needed.

```sh
proofs/install_toolchain.sh        # Lean 4.19.0 for Linux x86_64, checksum verified
proofs/check.sh
```

`check.sh` uses that toolchain when present and otherwise `lake` and `lean`
from `PATH` (for example an [elan](https://github.com/leanprover/elan) install,
which reads the version from `lean-toolchain`). On its first run it downloads
the prebuilt mathlib objects for the pinned commit (about 5 GB unpacked, into
`proofs/.lake/`, with the download cache in `.tools/lean/mathlib-cache`);
mathlib is never compiled locally. Later runs take about a minute.

The script

1. refuses sources containing `sorry`, `admit`, `native_decide` or an `axiom`
   declaration;
2. checks that every `theorem` in the sources is registered in `claims.toml`
   and that every registered Rust test exists in one of the two test files;
3. deletes this project's build output and rebuilds it;
4. runs `#print axioms` on every registered theorem and fails on any axiom
   other than `propext`, `Classical.choice` and `Quot.sound` (the three that
   mathlib's real analysis itself rests on), or on a name that does not exist;
5. prints one summary line.

The paired Rust tests run with the rest of the test suite:

```sh
cargo test -p biomech --test proved_properties
cargo test -p biomech_arm --test proved_properties
```

## Invariants

- A theorem is registered only if it is about a law the Rust code implements,
  stated with that code's formula and constants, and the software relies on
  it: it justifies an algorithm or it is a closed form a test compares
  against. Algebraic identities that hold for any numbers do not qualify.
- No `sorry`, no `admit`, no added axioms, no `native_decide`, and no theorem
  that takes its own conclusion as a hypothesis.
- Numeric constants are exact decimal or rational literals matching the Rust
  source.
- Every theorem has a doc comment saying in plain words what it guarantees and
  which Rust item relies on it, one entry in `claims.toml`, and one test in
  `crates/biomech/tests/proved_properties.rs`, or, for an item of
  `biomech_arm` (which `biomech` cannot depend on), in
  `crates/biomech_arm/tests/proved_properties.rs`.
- Lean and mathlib are pinned: `lean-toolchain` names the Lean release and
  `lake-manifest.json` the commit of mathlib and of each of its dependencies.

## Adding a claim

1. State and prove the theorem in the module for its topic, with its doc
   comment. Helper results that are not claims are written as `lemma`.
2. Add a `[[claim]]` to `claims.toml`.
3. Add the paired test to `crates/biomech/tests/proved_properties.rs`
   (`crates/biomech_arm/tests/proved_properties.rs` for an arm-model item).
4. Add the claim to `book/src/appendix/proofs.md`.
5. Run `proofs/check.sh` and both crates' `proved_properties` tests.
