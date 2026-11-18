# Joint round 2: the posterior bundle wrapped over the humerus (I18)

Written on 2026-11-17 by one delegated implementation task, on branch `worktree-agent-a2de8734391985ef8` (base `feature/accurate-arm-baseline` at `190c19fe`). It follows `joint-round-seating-ligaments.md`, which built the 5-band straight-chord fan (`pb_fan`). That fan passed the slack-to-60° test and failed two others: the 90° stiffness (0.32 N·m/° against 0.9–1.3) and the end-range strain (13.0 % against 9.4 %, derived). Specifications: `r14l-elbow-ligaments.md` section 2 (2.3 step 3: "the posterior bundle must wrap the trochlea and slacken against the capsule rather than run as straight chords"), and `ligament-spec.toml`.

**Result in one line.** The wrap is built, and it is off by default. Where the straight sub-bands ran through the humerus, the wrapped ones now lie on the bone. But wrapping makes every acceptance test slightly worse, not better. On these bones the wrap adds length in deep flexion. Even a bound in which every sub-band is just taut at 90° reaches only 0.52 N·m/°. So the posterior bundle alone cannot give R14l's 90° stiffness. **I18 is not fixed.**

## 1. What was built, and the toggles

| Option | Where | Off (default) | On |
|---|---|---|---|
| Wrapped fan | group `pb_wrap` of the seated elbow; `ELBOW_GROUPS=pb_wrap`, `ElbowOptions::ligament_groups` | the single posterior bundle | 5 wrapped sub-bands replace it |
| Late wrapped fan (sensitivity only) | group `pb_wrap_late` | as above | the same paths, with zero-load lengths set so that each sub-band is 7 % strained at its longest |

- **Off is bit-exact.** `cargo run -p arm_builder` leaves every file unchanged except `elbow-seated.json` and `elbow-seated-report.md`. Those two only gain the new bundles, and the posterior bundle's `replaced_by` becomes a list. The atlas `real_elbow.rs` suite gives its pinned numbers (curl 0.021°, 8.693 J, 1735 steps). The seated suite with no groups gives the joint round's numbers (0.027°, 9.211 J, 2162 steps).
- **Code:**
  - `crates/arm_builder/src/elbow/seating/pb_wrap.rs` (new). It finds where the straight sub-bands are inside the humerus, fits the sphere, checks how much of each wrapped path is still in the bone, and builds the two groups and their report lines.
  - `crates/arm_builder/src/elbow/seating.rs` (small edits):
    - the fan is split into `fan_attachments` and `ranked_fan`, so that the wrapped fan uses the same apex, base, ranking and taut-angle rule;
    - `Line` gains `humeral_ball` and `strained_at_longest`;
    - the wrap is written as a `Surface::Sphere` on the humerus.
  - `crates/biomech_arm/src/real_elbow.rs`: `LigamentDefinition::replaced_by` becomes `Vec<String>`. It is still written as a single string when it holds one name, so the JSON of the existing entries is unchanged. It is needed because three groups replace the posterior bundle.
  - Ligament paths already wrap through `path_on`, so no solver code changed.
- **Spec:** `models/arm/elbow-spec.toml` `[seated.pb_wrap]`, which holds the note, the chosen parameters and their labels.
- **Tests (`tests/real_elbow_seating.rs`):**
  - `posterior_bundle_fan_against_r14l` now runs the variants named in `PB_GROUPS`, adds test (d), recruitment over 80–120°, and accepts `@θ` bound variants (below);
  - the definition test checks that each PB group replaces the single bundle.

### The obstacle (constructed from the bone)

Measured on the seated bones, with the forearm turned about the fitted axis and 40 samples along each chord:

- **Before:** the straight sub-bands enter the humerus near their origin, at 85.0, 77.5, 70.0, 65.0 and 60.0° (base order; sampled from 60°). They run up to 1.92 mm inside it at the end of the range. An earlier probe from 0° also found bands 1 and 2 grazing the bone at 0–10°, by 0.5 mm at most.
- **Sphere:** fitted by least squares to the 55 humerus vertices within 3.0 mm of the 1185 cut points. Its radius is 9.21 mm, with a misfit of 1.17 mm. Its centre is 17.2 mm medial of the trochlea's axis point and 4.6 mm off the flexion axis.
  - The origin and every insertion position over the range are at least 0.5 mm outside it, so it did not need shrinking.
  - A cylinder about the flexion or trochlear axis was ruled out: the origin lies 4.1 mm from the axis, inside any cylinder that fits the trochlea (13.5 mm at its medial lip).
- **After:** the wrapped paths are at most 0.75 mm inside the bone anywhere in 0–144.6°.
- **Labels:** the patch size (3 mm), the margin (0.5 mm), the sampling start (60°) and the choice of a sphere are all *chosen*. The obstacle is *constructed* from the atlas mesh (CC BY-SA; only derived numbers are written).

### Wrapped and straight lengths (mm; the builder's rigid rotation)

| Sub-band | 0° | 60° | 90° | 120° | 144.6° | 60→120° wrapped / straight |
|---|---|---|---|---|---|---|
| 1 | 18.72 / 18.72 | 16.79 / 16.79 | 17.30 / 17.29 | 18.99 / 18.64 | 20.72 / 20.04 | 2.19 / 1.84 |
| 2 | 17.77 / 17.77 | 16.22 / 16.22 | 16.98 / 16.94 | 18.92 / 18.42 | 20.56 / 19.83 | 2.70 / 2.20 |
| 3 | 17.00 / 17.00 | 15.87 / 15.87 | 16.92 / 16.81 | 19.01 / 18.40 | 20.50 / 19.82 | 3.14 / 2.54 |
| 4 | 16.88 / 16.88 | 16.22 / 16.22 | 17.57 / 17.37 | 19.70 / 19.03 | 21.04 / 20.42 | 3.48 / 2.81 |
| 5 | 16.98 / 16.98 | 16.80 / 16.80 | 18.40 / 18.12 | 20.48 / 19.84 | 21.69 / 21.19 | 3.68 / 3.04 |

Against R14l's measured length changes:

- `camp2018` (full) found no significant change from 0° to 90°. The model matches within 1 mm, as the straight fan did.
- `morrey1985` (abstract, a lead) reports about +9 mm from 60° to 120°. The model gives 2.2–3.7 mm.

The wrap raises the lengthening from 60° to 120° by 19–24 %, because the bone pushes the band outward more the further the elbow flexes. That is the opposite of what tests (b) and (c) need together: a band taut by 90° that lengthens little after it.

## 2. R14l's acceptance tests (seated elbow, line bundles)

`posterior_bundle_fan_against_r14l`. All rows were measured in the model's balanced rest poses with the loose coordinates free. Its runtime is under 1 s.

| Variant | (a) slack to 60° | (b) AB cut, 90°, N·m/° (0.9–1.3) | (c) 144.6°, ±2 N·m (< 9.4 % derived) | (d) recruited (80–120°) |
|---|---|---|---|---|
| single bundle (off) | pass | 0.41 FAIL | 13.6 % FAIL | 100° pass |
| `pb_fan` | pass | 0.32 FAIL | 13.0 % FAIL | 130, 115, 105, 120, 130° FAIL |
| **`pb_wrap`** | **pass** | **0.30 FAIL** | **14.1 % FAIL** | **125, 110, 105, 120, 135° FAIL** |
| `pb_wrap_late` (sensitivity) | pass | 0.24 FAIL | 7.5 % pass | 130, 130, 130, 125, 125° FAIL |
| bound `pb_fan@90` | FAIL | 0.52 FAIL | 16.1 % FAIL | 10, 10, 95, 95, 95° FAIL |
| bound `pb_wrap@90` | FAIL | 0.52 FAIL | 17.4 % FAIL | 10, 10, 95, 95, 95° FAIL |

- **The `@90` bounds** set every posterior sub-band's zero-load length to its length in the balanced rest at 90°: all just taut there, with no pretension. They are not models. They answer one question: could any taut-angle rule reach (b)? It could not: 0.52 N·m/° is about half the lower bound. Pretension at 90° would push (c) further out.
- **Recruitment (d).** The sub-bands come taut 5–15° later in the balanced pose than the builder's rigid rotation predicts. In the builder, the five were built taut at 80–120°. The joint's slides and turns at rest shorten them.
- **Unloaded strain in deep flexion** (largest sub-band): at 120° and 140°, `pb_wrap` gives +5.0 % and +11.0 %, against +4.5 % and +9.9 % for `pb_fan`.

## 3. Cut states and the real-elbow suites

**Cut states** (`cut_states_against_r14l`, seated, `env GROUPS=pb_wrap+pb_wrap,capsule,extensor`):

| Test | `pb_fan` (joint round) | `pb_wrap` | `pb_wrap,capsule,extensor` | Band |
|---|---|---|---|---|
| C3 AB cut, 30° | 14.72° | **53.85° FAIL** (a far balance, as the capsule's −257°) | 11.17° pass | 6.4–12.2° derived |
| C3 gains, 60/90/120° | 6.88 / 4.04 / 1.13° | 7.89 / 4.40 / 1.54° | 5.57 / 4.46 / 1.54° | 2.8 / 3.2 / 3.0° (Callaway, abstract) |
| C4 | 0.32 | 0.30 FAIL | 0.30 FAIL | 0.91–1.26 |
| C5, whole MCL cut, 65° | no balance | no balance FAIL | no balance FAIL | finite |
| C1, capsule cut, 0.75 N·m | — | — | pass (no change) | ≤ 0.5° |
| L1 | fails in varus | fails in varus | pass | ≤ 1° |

The 53.85° at 30° with `pb_wrap` alone means the joint has no near balance there: the wrapped sub-bands are slack at 30°, and the solver finds a distant pose. With the extensor and capsule groups the joint holds again (11.17°).

**Real-elbow suites (`tests/real_elbow.rs`).** The seated failures are the same five checks of the atlas construction that the joint round listed.

| Run | Result |
|---|---|
| Atlas (default), with the ignored test included | 7 passed, 1 failed (the ignored end-of-flexion test, as before); pinned curl numbers pass |
| Seated, no groups | 2 passed, 5 failed (as in the joint round) |
| Seated, `ELBOW_GROUPS=pb_wrap` | 2 passed, 5 failed (the same five) |
| Strain survey, largest medial strain over 10–130° (of 8.7 %) | seated 112 % → `pb_wrap` **118 %** (fails) |
| Ignored end-of-flexion test (of 8.7 %) | seated 157 % (13.6 %) → `pb_wrap` 149 % (13.0 %), still failing |

**The 2 kg curl, once with `pb_wrap` on** (`the_real_elbow_curls_the_weight…`, release build, `nice -n 10`):

| | Seated, off | Seated, `pb_wrap` |
|---|---|---|
| Largest stray from the wanted bend | 0.027° | 0.027° |
| End of the bend | 110.0011° | 110.0011° |
| Steps | 2162 | 2123 |
| Wall time (machine under load) | 24.8 s | 28.2 s |
| Fibre work | 9.2105 J | 9.2100 J |
| Peak joint force | 369.0 N | 369.0 N |
| Holding force at the end | 235.2 N | 223.8 N |
| Elastic energy in the ligaments at the end | 16.1 mJ | 12.6 mJ |
| Slides / tip or twist | 1.32 mm / 2.50° | 1.33 mm / 2.49° |

The curl's pinned atlas numbers fail on the seated elbow, as before. The tissue curl (`tissue_lift.rs`, about 16 min) does not read the elbow's ligament groups, so the option cannot change it. It was not run.

## 4. Reading

1. **On these bones, wrapping lengthens the bundle in deep flexion.** The posterior bundle's apex is 4.1 mm from the flexion axis. Its straight chord can lengthen by no more than about that distance per radian. When the band lies on the posteromedial humerus instead of cutting through it, the path only gets longer, and longer still the further the elbow flexes. A wrap therefore cannot make a band that is taut at 90° safe at 145°.
2. **The 90° target is beyond the posterior bundle alone.** All five sub-bands just taut at 90° give 0.52 N·m/°. R14l's own reading (section 3.4) asks for 17–39 N/mm (14–39 recomputed) of medial tension at a 40–50 mm lever. The bundle's 52.2 N/mm would exceed that if it acted at that lever. In the model it opens 3.8° under 2 N·m: its line of action, close to the flexion axis, has a small lever about the valgus axis (judgement).
   - The cadaver preparations behind the target kept the capsule and the LCL (`solitro2021`) or released the bundle distally (`roth2021`).
   - So the missing stiffness most likely sits in structures the line model lacks (judgement): the anterior capsule and the transverse ligament at 90°, the flexor–pronator origin, and the coronoid's bony restraint. The capsule group here, built just taut at the ends of the arc, adds nothing at 90°.
3. **Test (c) is met only by giving up (b).** `pb_wrap_late` passes (c) (7.5 %) by construction and gives 0.24 N·m/°.
4. **Morrey's +9 mm** (abstract) is three times the model's lengthening from 60° to 120°. If it were confirmed in full text, the model's posterior-bundle attachments (from `camp2018` and the atlas) would be too close to the axis. A larger real lengthening would also require a zero-load length near the deep-flexion length, so a slack band at 90°. That points the same way as item 2.

**Not recommended on.** The wrap is anatomically better: the bands no longer pass through bone. But every acceptance number moves the wrong way, and on its own it leaves the cut-AB joint at 30° without a near balance.

## 5. For the owner

1. **Should I18's (b) stay a posterior-bundle test?** The evidence says the 90° stiffness after anterior-bundle loss is not the posterior bundle's alone. Recommended: move C4 to a combined-restraint test (bundle, capsule with a mid-range anterior and transverse part, flexor–pronator origin). Keep (a), (c) and (d) on the bundle.
2. **Keep `pb_wrap` as the bundle's path if a bundle-only fix is ever adopted?** It is the more anatomical path, but it raises (c) from 13.0 % to 14.1 %. (c) passes only with a late zero-load length (`pb_wrap_late`), which fails (b) and (d).
3. **The derived 9.4 % failure strain** (range 9–13 %) is the limit every variant fails. Even its 13 % upper end fails `pb_wrap` (14.1 %), but passes the late variant. A measured posterior-bundle failure strain is on R14l's access list.
4. **The `morrey1985` full text** (+9 mm, 60–120°) would test the attachment geometry.

## 6. Values, sources and labels

- **Inputs, unchanged from the fan:**
  - `miguel2017`: 52.2 N/mm;
  - `gray1918`, `ikezu2020`, `camp2018`: shape, base and lengths;
  - `terzini2017`: the 80–100° targets, extended to 80–120° (constructed).
- **Inputs, new to this round:**
  - `acosta2019` (full): the bundle as the floor of the cubital tunnel, on the posteromedial bone;
  - the atlas humerus mesh (`bodyparts3d-2009`), from which the sphere is fitted.
- **Derived:** the 9.4 % failure strain (R14l section 2.2).
- **Chosen:** the patch (3 mm), the margin (0.5 mm), the sampling start (60°), a sphere as the obstacle's shape, the late variant's 7 %, and the `@90` bounds (test-only).
- **Leads:** `morrey1985` (abstract).
- **No new sources.**

## 7. Checks

- **`arm_builder`:** rebuilt. Files other than `elbow-seated.json` and `elbow-seated-report.md` are unchanged.
- **clippy** (`arm_builder`, `biomech_arm`, all targets): clean.
- **Workspace (release):** 1,136 passed, 4 failed. All 4 are among the known seven: wrist strength, the atlas 2 kg curl stray, supraspinatus, and `a_muscle_held_at_both_ends_pulls…`.
- **`./book/build.sh` (WASM, sources check):** built. The register needed an entry for `seated.pb_wrap.*`, which was added to `models/arm/register/elbow.toml`.
- **labcheck:** 100 laboratories, 0 failed.
- **Found in passing:** `cut_states_against_r14l` reads its variants from `GROUPS`. In bash, `GROUPS` is a special shell variable, and `GROUPS=… cargo test` is silently ignored, so the test runs its defaults. Run it as `env GROUPS=… cargo test …`. The name was not changed here, because other reports quote it.
