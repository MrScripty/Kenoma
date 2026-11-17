# Joint round: seating the forearm bones (I16), the posterior-bundle fan (I18), the capsule and the lateral complex (I19)

Written on 2026-11-17 by one delegated implementation task, on branch `worktree-agent-a0f93a5d34e4f9c7c` (base `feature/accurate-arm-baseline`). Specifications: `r14m-joint-geometry.md`, `r14l-elbow-ligaments.md`; the owner's I16 ruling ("The joint surfaces should match real anatomy, not try to fit fictional spacing made by illustrators").

## 1. What was built, and the toggles

Everything that changes a result is behind an option. With every option off the model is unchanged bit for bit: `cargo run -p arm_builder` writes `elbow.json`, `elbow-report.md`, `ligaments.json`, `cartilage.json` and the other files byte-identical to before (the `--check` run passes), and the atlas elbow's suite (`real_elbow.rs`) gives the same numbers as before this round.

| Option | Where | Off (default) | On |
|---|---|---|---|
| Seated elbow | `ELBOW_DEFINITION=seated` in `tests/real_elbow.rs`; `biomech_arm::elbow_seating::ATLAS_SEATED_ELBOW_JSON` in code | `elbow.json`, the atlas pose | `models/arm/elbow-seated.json` (built by `arm_builder`, report `elbow-seated-report.md`) |
| Posterior-bundle fan | `ElbowOptions::ligament_groups` with `pb_fan`; `ELBOW_GROUPS=pb_fan` | one posterior bundle | 5 sub-bands replace it |
| Common extensor origin | group `extensor` | absent | 2 lines |
| Capsule | group `capsule` (E 2.97 MPa); `capsule_lead` (17.7 MPa, sensitivity only) | absent | 6 lines |

The groups are in the seated definition only (R14l: seat first, then judge the soft tissue). `elbow.json` carries none, so the laboratories that read its bundles are untouched.

**Code.**
- `crates/biomech_arm/src/elbow_seating.rs` (new): `SeatingDefinition` (the ulna's rigid move, the radius's slide along the forearm, the seated forearm axis) and `seat_forearm`, which moves every position fixed to the ulna, radius and hand in an arm definition (centres of mass, inertia, joint centres and axes below the elbow, muscle points, wraps, landmarks). The elbow's own joint centre and the six elbow joints stay on the humerus. Bone meshes are names only and are not moved.
- `crates/biomech_arm/src/real_elbow.rs` (small edits): optional `seating`, `humeroradial.dish` (a dish with its own sphere), ligament `group`/`replaced_by`, `ElbowOptions::ligament_groups`, errors `UnknownGroup` and `SeatedNeedsLines` (the ligament bodies and cartilage layers are built for the atlas pose only, so the seated elbow refuses them).
- `crates/arm_builder/src/elbow.rs`: the definition step split out of `build` (so it can be run in two poses); `crates/arm_builder/src/elbow/seating.rs` (new): the seat, the fits, the dish, the groups, the seated report.
- `models/arm/elbow-spec.toml` `[seated]` and `models/arm/register/elbow.toml` entries (sources check passes).
- Tests: `tests/real_elbow_seating.rs` (new; R14m and R14l validation tests with pass bands); `tests/real_elbow.rs` reads `ELBOW_DEFINITION` and `ELBOW_GROUPS`.

## 2. Seating (I16)

Numbers from `elbow-seated-report.md`.

**Ulna.** Moved rigidly by 2.48 mm and 6.19° (R14m: 2.0–2.5 mm, 6–8°), the notch's own axis brought onto the trochlea's, as `measure_notch` and R14m measure it. After the move the notch points lie 3.54 mm (2.52–4.46) from the trochlear bone, against 2.13 mm for cartilage (1.87) and clearance (0.26). That excess, 1.4 mm all round, is a notch deeper than the trochlea, and no rigid move closes it. The joint's notch surface is laid at cartilage plus clearance from the trochlea, so it stands 1.4 mm off the atlas notch's bone.

A first version fitted the notch points to the target distance itself. It moved the ulna 4.0 mm and 9.95° and swung the radial head 7 mm off the capitellum. It was dropped.

**Incongruity.** The notch is seated congruent, and this is stated in the spec. The front-and-back incongruity is known from abstracts only (`eckstein1993`, `eckstein1995a`), which makes it a lead, not an input. The atlas mesh cannot show it either.

**Radial head.**
- **Dish.** Rebuilt as a sphere of 12.3 mm (`griswold2023`, full), as deep as the atlas dish (2.84 mm), which gives a 15.7 mm fovea.
- **Slide.** The radius slid 1.47 mm towards the elbow along the forearm axis until the dish's middle was 0.41 mm from the capitellum's cartilage (the atlas pair's clearance). R14m expected 4–5 mm. Most of the atlas's 4–8 mm space was the dish being too flat, not the radius standing off.
- **Dish axis (constructed).** The capitellum's centre lies 3.26 mm off the forearm axis. A 12.3 mm dish on that axis would therefore bear on its rim (the radii differ by 0.47 mm). The dish's own axis is put through the capitellum's centre, 16.0° from the forearm axis, and the spec says so. **Owner's decision:** a 16° dish tilt has no source; the alternative is the rim-loaded dish R14m warned against.

**Forearm axis.** Through the fitted radial-head centre (side-wall circle 10.35 mm, misfit 0.52 mm) and 1.9 mm dorsal of the fitted ulnar-head centre (sphere 8.59 mm, misfit 1.13 mm; `matsuki2010`, an abstract, used at the brief's ask and labelled so).
- It is 0.74° from the atlas axis.
- Angle to the flexion axis: 95.1° seated against 98.2° atlas (measured 94–96°: **pass**).
- Least distance between the axes: 1.8 mm against about 4 mm (**fail**; atlas 0.1 mm).

**Ulnar variance (rough method, stated in the report).** Atlas +1.2 mm, seated +2.1 mm, against −1.0 mm (`li2026druj`, abstract). The 1.47 mm slide lengthens the ulna's relative reach at the wrist. Ulnar variance is not defined on a mesh, so this is a check, not a result.

**Carrying angle (reported, not fixed).**
- Builder line method: atlas −3.5°, seated −0.5°.
- Model at full extension with the loose coordinates balanced (test): atlas −3.4°, seated −0.1°.
- Measured 11.6 ± 3.2° in men. The bones' shapes set it, as R14m found; R14m's own definition gave about 1.5°.

**Flexion axis to the humeral long axis:** 88.5° (86.1 ± 2.5°, pass).

**Licence.** The seated definition is derived from measurement (ours). The atlas meshes stay CC BY-SA 2.1 JP and were not moved or re-exported.

## 3. Measured effect of seating (line elbow, 2 N·m, no gravity)

| Test | Atlas (off) | Seated | Published |
|---|---|---|---|
| Intact valgus 30/60/90/120° | 2.68 / 2.46 / 2.28 / 1.75° | 2.75 / 2.39 / 2.24 / 1.25° | 4.76 / 3.70 / 2.52 / 1.17 (`liu2022mcl`) |
| AB cut, valgus at 30° | 29.23° | **9.12°** | 6.4–12.2° derived (R14l) |
| AB cut, gain at 30/60/90/120° | 26.6 / 11.0 / 6.3 / 2.5° | 6.4 / 4.7 / 2.6 / 0.7° | 1.6 / 2.8 / 3.2 / 3.0 (Callaway, abstract) |
| AB cut, stiffness at 90° (C4) | 0.23 N·m/° | 0.41 | 0.91–1.26 |
| Whole MCL cut, 65° (C5) | no balance | no balance | finite, ≤ 20° |
| Largest medial strain over 10–130°, of 8.7 % | 98 % | **112 %** (test fails) | < 100 % |
| Posterior bundle at 144.6°, varus | 10.1 % (I18) | 13.6 % | < 9.4 % derived |
| Radial share at 0°, 100 / 1000 N | 5.2 / 41.7 % | 0.0 / 33.3 % | 50–60 % |
| Radiocapitellar gap at rest, 30° | 0.38 mm | 0.51 mm | ≤ 0.55 (pass both) |
| 2 kg curl: stray / steps / time | 0.021° / 1735 / 301 s | 0.027° / 2162 / 310 s | — |
| 2 kg curl: fibre work, deepest overlap | 8.693 J, 16.8 % | 9.211 J, 23.8 % | — |

- **Radial share.** With one clearance at both pairs the seated share at 0° is 27 % at 100 N and 40 % at 1000 N, whether the clearance is 0.26, 0.15 or 0.10 mm. At 30–90° it is 3–6 %. The congruent notch takes the load (ulnotrochlear area 200–430 mm² against 77 ± 33 mm²).
- **Pressure.** Peak pressures are 0.6–4.0 MPa, low as R14m predicted for a congruent joint.
- **Muscle moment arms.** These move with the forearm attachments: `biceps_long` is 2.2 mm off the hinged arm at 40°, and `flexion_moment_arms_match_the_hinged_arm` fails.

**Seated `real_elbow.rs` suite: 2 passed, 5 failed.** The failures are expected checks of the atlas construction, not breakages:
- the atlas notch lies outside cartilage;
- loose coordinates at zero equal the hinged arm;
- moment arms within 2 mm of the hinged arm;
- the strain survey;
- the curl's pinned quoted numbers. The curl itself runs: it ends at 110.0007° with a 0.027° stray.

## 4. I19: how much of the cut-AB laxity is free inward rotation

At 30° with the anterior bundle cut, under 2 N·m:

| Elbow | Axial turn free | Coupled axial turn | Axial turn held |
|---|---|---|---|
| Atlas | 29.23° | −3.19° | 27.16° |
| Seated | 9.12° | +4.27° | 7.81° |

Holding the forearm's axial turn removes 2.1° of the 29.2° (7 %) on the atlas and 1.3° of 9.1° on the seated elbow. So the free inward rotation is a small part of it.

**Most of I19's laxity was the unseated joint.** Seating alone brings the 30° value from 29.2° to 9.1°, inside R14l's derived 6.4–12.2°. The same figure was 25.8° when the issue was written; it is 29.2° on today's base.

The gains at 60–120° are now near or below Callaway's. The 90° stiffness (0.41 against 0.91–1.26 N·m/°) and the whole-MCL-cut state (no balance) still fail.

## 5. Ligament groups (seated elbow)

**Posterior-bundle fan (I18; R14l section 2.3).**
- **Construction.** 5 sub-bands over an 8 mm base along the olecranon margin, sharing 52.2 N/mm. Each is just taut at 80–120° by rank of its lengthening, and none shorter than its longest length from 0° to 60°. Built at the taut angles alone, two sub-bands were 10 % and 5 % strained at full extension, so the slack-to-60° rule was added.
- **Acceptance:**
  - (a) slack to 60°: pass;
  - (b) AB cut at 90°: 0.32 N·m/° (0.9–1.3): fail;
  - (c) at 144.6° under ±2 N·m: 13.0 % (< 9.4 % derived): fail. The single bundle seated gives 13.6 %.
- **Reading.** Straight chords from one apex cannot be both taut enough at 90° and safe at 145°: the middle sub-band reaches 13 % at 140° unloaded. This is the case R14l anticipated. The bundle has to wrap the trochlea or slacken against the capsule (`acosta2019`). The fan does not fix I18, and it makes the cut-AB laxity at 30° worse (14.7° against 9.1°), because each sub-band is softer. **Not recommended on.**

**Common extensor origin (R14l section 1.2).**
- **Construction.** 2 lines, 27.7 and 22.3 N/mm (E 100 MPa, R14g's aponeurosis analogue; t 2.7 mm derived; w 9.1 mm, `fukai2022`).
- **Effect:**
  - Intact varus at 30°: −3.91° to −3.46°.
  - Whole LCL cut: no balance becomes −4.47° (finite, as `olsen1996` requires; their 11.8° is at 110°).
  - L1, RCL or LUCL alone cut: no significant change (≤ 1°). This passes only with the extensor group (`dunning2001`).
  - AB cut at 30°: 7.76°.
- **Reading.** It carries lateral load as R14l said. Its stiffness is an analogue.

**Capsule.**
- **Construction.** 6 lines, 1.1–2.1 N/mm each at 2.97 MPa (`moore2010` analogue, an *input*); 6.4–12.7 N/mm with the 17.7 MPa lead (`stanescu2004`, a snippet, *lead only*). Thicknesses 1.3 and 2.5 mm (`fukai2022`, inputs); widths constructed. Just taut at the ends of the arc.
- **C1 (`nielsen1999`, 0.75 N·m):** cutting it changes nothing, at 30° or 90°, either way (pass).
- **Other effects:** small (AB cut at 30°: 9.12° to 8.77°). With the capsule alone, the whole-LCL-cut varus "balance" at 30° is −257°, a meaningless far pose. Do not use the capsule without the extensor group.

**All three groups together:** AB cut at 30° 9.94° (pass the derived band); C4 0.32 (fail); C5 no balance (fail); L1 pass; C1 pass.

## 6. Validation tests (`tests/real_elbow_seating.rs`)

| R14m / R14l test | Band | Atlas | Seated | Status |
|---|---|---|---|---|
| Flexion axis to humerus | 86.1 ± 2.5° (2 SD) | 88.5 | 88.6 | pass (test) |
| Forearm to flexion axis | 94–96°; ≈ 4 mm | 98.2°, 0.1 mm | 95.1°, 1.8 mm | ignored: fails on distance |
| Carrying angle | 11.6 ± 3.2° | −3.4 | −0.1 | ignored: fails (report only) |
| Radiocapitellar gap at rest | ≤ 0.55 mm | 0.38 | 0.51 | pass (test) |
| Contact area at 100 N | 76 ± 27 / 77 ± 33 mm² | 40–61 / 180–197 | 0–3 / 202–226 | fail (long test, printed) |
| Radial share at 100–1000 N | 50–60 % | 5–42 | 0–33 | fail |
| Bicentric contact | — | — | — | not applicable (congruent) |
| Humeroulnar space at 25 N | 0.3–2.8 mm | — | — | not tested: the congruent notch has 0.26 mm by construction |
| Fan (a) / (b) / (c) | see section 5 | — | pass / fail / fail | |
| C1 / C3 at 30° / C4 / C5 | see sections 4–5 | — / fail / fail / fail | pass / pass / fail / fail | |
| L1 | ≤ 1° (chosen) | fails in varus | fails in varus; passes with `extensor` | |

The long tests are `#[ignore]`d with `--ignored --nocapture` instructions, as in the other suites. The fast ones pass. `cut_states_against_r14l` takes `GROUPS` and `ELBOWS`; `contact_area…` takes `CLEARANCES`.

## 7. Values, sources and labels

- **Inputs:** `griswold2023` (full; dish 12.3 mm), `miyamura2019` (full; cartilage), `moore2010` (full; capsule E, analogue), `fukai2022` (full; capsule and membrane thickness, attachment width), `krogh2017` (full), `barco2017` (full), `ikezu2020` (full).
- **Abstract-level values used:** `matsuki2010` (1.9 mm, at the brief's ask), `zoner2010` (placement), `tay2010`.
- **Derived:** the fan's 9.4 % failure strain (R14l section 2.2); the aponeurosis thickness of 2.7 mm.
- **Leads, not inputs:** `stanescu2004` (17.7 MPa, the `capsule_lead` group only), `eckstein1993` and `eckstein1995a` (incongruity), `li2026druj` (ulnar variance).
- **Constructed:** the dish tilt, the fan's base direction, the extensor and capsule line placements.
- No new registry sources. `stanescu2004`, `eckstein1993`, `eckstein1995a` and `li2026druj` are proposed by R14l and R14m but not yet registered; the spec names them in prose only.

## 8. For the owner

1. **Seated by default?** It brings I19 into band and the ulna's pose to R14m's, but makes I18 worse (13.6 % against 10.1 %) and the radial share worse. Recommended: keep it as an option until the dish and the notch's incongruity are settled.
2. **The 16° dish tilt (constructed).** Alternatives: rim loading, or a sideways shift of the radius.
3. **The radial share stays at 27–40 % with any one clearance.** A congruent notch carries the load. The Eckstein full texts (access list) would allow an incongruent notch.
4. **The fan does not fix I18 as straight chords.** Wrapping the posterior bundle on the trochlea is the next step R14l names.
5. **Extensor-origin stiffness** rests on an aponeurosis analogue (100 MPa).

## Sources

| Proposed registry id | Note |
|---|---|
| (none new) | `stanescu2004`, `eckstein1993`, `eckstein1995a`, `li2026druj` as proposed in R14l and R14m |
