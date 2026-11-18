# P20: why the real-elbow lab lost its balance at 139°

Round P20 (2026-11-18). Base `feature/accurate-arm-baseline` at `0d211167`.

## The failure

`crates/biomech_labs/tests/joints.rs`,
`the_real_elbow_agrees_with_the_arm_tests_and_with_what_was_measured`. With
2 kg held (load 5), the lab is set to 140° and then to 139°. At 139° it shows
"No balance exists at this bend within 45° of rest…", so the readout
`Strain: posterior bundle` is missing and the test stops with
`no readout named Strain: posterior bundle`. Reproduced at `0d211167`. The
book pass (`book-pass-numbers.md`, round P17) noted that the joint balances at
139° when the lab reaches it from 138° or 110° or starts fresh there.

## Which P17 change causes it

None of the tissue defaults is on this path. The `real-elbow` lab uses the
line-muscle `RealElbow` (`biomech_arm::real_elbow`) with rigid tendons and the
static balance search of `biomech::joint::statics`. That search is a
Levenberg–Marquardt search: Newton steps with added stiffness. Neither the
lab nor that code reads `TISSUE_PATH`. Gravity in the tissue, Bossak 0.5, the
consistent start, the Prony matrix, the tendon's Prony damping, ncg with
lm=100 and the energy stop all belong to the tissue path (`TissuePath`). Turning
them off with `TISSUE_PATH` keys therefore cannot change this lab. The only
P17 change the lab sees is in `models/arm/arm.json`: the medial head of
triceps, at commit `8b28ed9f`. Its optimal fibre length went from 114 to
85 mm, its peak force from 285.8 to 383.4 N and its tendon slack length from
3.8 to 25.0 mm.

Bisection on that change: the lab was rebuilt in a diagnostic test with the
three old values for `triceps_medial` (as variant `medial-114` has them), and
nothing else changed.

| medial head | 140° → 139°, 2 kg | one-degree steps down from 140, 139, …, 120° |
|---|---|---|
| 85 mm (committed) | **no balance** | fails only at 140 → 139 |
| 114 mm (before P17) | balance | no failure |

## The mechanism: the solver stalls, not the joint

The lab finds the held pose in five rounds (`RealElbowLab::held`). Each round
takes the muscle tensions at the current activations, searches for the pose
in which the five loose freedoms balance, then asks the muscles again. Round 0
always uses 2 % activation, which gives the passive tensions only. Stepped
back from 140°, round 0 starts from 140°'s loaded pose (valgus 4.09°). It moves
the joint towards the passive-only balance (valgus about 0.2°) and stops there:

- After 10 steps the imbalance is 2.49 µJ. From step 11 on, every step is
  nearly rejected: the added stiffness climbs from 6e-7 to 1.8e11 and the
  pose stops moving. After 120 steps the search ends at 2.372 µJ, above the
  1 µJ (`NEARLY_BALANCED`) at which the lab still accepts an unfinished
  search. Round 0 returns no balance, so the lab shows none.
- Probing the forces around the stalled pose showed where they jump. The out-of-balance
  force of the slide along the trochlea's axis jumps from +9.9 µJ to −2.6 µJ
  between ±1e-6 of a step in **every** coordinate. Each element was probed
  alone. The ligaments and the muscles change smoothly (a constant change
  per step). The humero-ulnar contact does not: its change per step varies
  from 1.8 to 14 µJ.
- The cause is in the contact geometry (`biomech::joint::contact`,
  `Profile::at` and `ArticularSurface::gap`). The trochlea is a solid of
  revolution. Its degree-6 profile is used between the crests of the medial
  flange and the lateral ridge (half-width 9.69 mm; the joint surface is
  19.4 mm wide, `models/arm/elbow-report.md`). Beyond each crest the profile
  continues as a straight line, so its radius and slope are continuous there
  but its curvature drops from −366 m⁻¹ to 0. The gap's gradient contains
  `(ρ − r)·slope·curvature`, so the push of a notch point changes by a step
  when that point crosses a crest. In the stalled pose a point of the notch
  sits exactly on the lateral crest (u = 1.000000), 0.25 mm deep, over 1.0 mm².
  Its push is about 1.6 N, and depth × slope × jump of curvature
  (0.25 mm × 0.076 × 366 m⁻¹ ≈ 0.7 %) gives a jump of about 0.011 N along the
  axis. Measured over the 1 mm step, that is 11 µJ, the jump seen. The
  balance lies on the kink of the energy, where no pose has a smaller residual
  than the jump allows, and the Newton search cannot cross it.
- The 85 mm medial head explains why this happens only after P17. At 139° its fibres are
  stretched further past their optimal length. Its passive tension in round 0 is
  33.5 N, against 14.9 N with 114 mm. This moves the passive-only balance by about
  0.2 mm and 0.2° (valgus 0.200° and axial −4.90° against 0.286° and −4.72°),
  onto the crest. The 114 mm search ends 0.05 mm from it and converges in 8
  steps.

It is not a real loss of balance:

- The same bend balances from a fresh start, from 138° and after the second
  try below. All three give the same pose: opening 0.4117°, posterior bundle
  8.072 % and joint force 223.83 N (fresh start and second try agree to
  1e-15; from 138° to 1e-8).
- The rounds after round 0 settle at valgus 4.0° with the muscles holding the
  weight, well inside the 45° the lab allows.
- 139° lies inside the measured passive range of elbow flexion. The CDC Joint
  Range of Motion Study (`cdc-normal-rom`) gives 144.6° (95 % CI 143.6–145.6°)
  for men of 20–44, and the lab's range stops at 140°. The posterior bundle
  at 139° (8.07 %) is short of the 8.7 % at which the anterior bundle failed
  (`looney2026`). Neither a lock-up, nor the end of the range, nor a ligament
  past failure is involved.
- None of the tissue solver's failure modes is involved: there is no energy
  stop, ncg fallback or halved-move search on this path. The failure is the
  static Levenberg–Marquardt search stalling on a step in the contact force.

## The fix

`RealElbowLab::settled` (`crates/biomech_labs/src/labs/joints/real_elbow.rs`)
now makes a second try. When a search started from the bend before (a joint
under gravity, load > 1) finds no balance, it searches again from the joint
resting unloaded at this bend, as at a fresh start (`settled_from(…, None)`).
Where the first search finds a balance it is kept, so every other result
stays bit for bit the same. The second try changes no model value, solver
setting or tolerance, and the test is unchanged. Over 261 one-degree steps
holding 2 kg, from 140° down to 10° and back up, the first search failed at
one bend (140 → 139). With the second try every bend balances. A new test,
`the_real_elbow_holds_2_kg_at_every_degree_of_its_bend_both_ways`, holds
this.

## Needs the owner's decision (not done)

- **The kink at the trochlea's crests.** The step in the contact force is a
  property of the model's surface, not of cartilage. A real trochlea's
  surface has no edge where a fit stops. The cause is the straight-line
  continuation of `Profile`, which is continuous in slope but not in
  curvature. Any balance whose contact point lies on a crest can stall this
  way: in the lab, in `real_elbow.rs` and in the curl's real-elbow runs. A
  continuation that is also continuous in curvature would remove it. It would
  change the surface beyond the crests, where points are now in contact
  0.36 mm deep (u = 1.011), so it would change the model's numbers. That
  makes it a change to the model, not a fix to the lab. No research gives
  the shape beyond the crests. The atlas surface does, and the profile could
  instead be fitted over a wider range. This is left for the owner.
- **The medial head at full flexion.** The 85 mm head carries 33.5 N
  passively at 139° (14.9 N at 114 mm). This matches the P17 finding that
  its fibres pass 1.0 of optimal (`atlas_shoulder` stretching-tendon run,
  1.004). It is not checked here against measured passive extension moments
  at full flexion.

## Checks

- `cargo test --release -p biomech_labs`: all pass (joints 19 of 19, with
  the new test; the failing test passes).
- `cargo clippy -p biomech_labs --all-targets --release`: clean.
- `./book/build.sh`: built.
- `node tools/labcheck/labcheck.mjs`: see the ledger entry.

No chapter sentence changes: the lab's numbers are those the chapter already
quotes, and nothing in `book-pass-numbers.md` is added.
