# Joint round 4: R17 on the seated elbow (the radial head's oval and centre, its travel under the muscles, Solitro's rig with flexion free, Eckstein's denominator)

Written on 2026-11-18 by one delegated implementation task, on branch `worktree-agent-a09031bf33d8d0e02` (base `feature/accurate-arm-baseline` at `0d211167`, every round through P17 merged). Specification: `r17-radial-head-valgus.md` (R17) and the owner's approval of its six recommendations. It follows `joint-round3-radial-head.md`, whose acceptance tests mostly failed.

**Labels.** "Measured" numbers come from this round's runs (logs in this worktree's `tmp/runs/`, not committed). **Derived** marks a value computed from sourced values plus a stated assumption. **Constructed** marks a choice of shape or direction no source gives. **(judgement)** marks a reading of the evidence. Machine: load 6–17 on 24 threads; runs one at a time, `nice -n 10`.

## Summary

- **Built, as approved.**
  - The radial head's play is now **on by default for the seated elbow**. It is part of `elbow-seated.json` (`ElbowDefinition::radial_play`, from `[seated.radial_play]`). `ElbowOptions::rigid_radius`, or `ELBOW_RADIUS=rigid` in the real-elbow suites, turns it off.
  - The oval's long axis points at the notch at **+33.46° of pronation** (`deschrijver2019`).
  - The head's centre lies **1.0 mm off the forearm's axis** (derived from `baeyens2006` over `matsuki2010`'s arc), lateral of the axis in neutral rotation (constructed from `tay2010`). This is `RadialPlay::r17()`.
  - The notch's articular outline is in the seated definition (`HumeroulnarDefinition::articular_cells`). Tests use it as Eckstein's denominator.
  - There are new tests in `tests/real_elbow_round4.rs`.
- **The atlas elbow is unchanged.** `elbow.json` has no play and no outline, and the new fields are skipped when absent.
  - `RadialPlay::r16()` (`centre: None`) takes its old code path.
  - With `rigid_radius`, the seated elbow is the joint-round-3 model: its curl gives 0.110° here.
- **Acceptance tests.**
  - **T3 over the articular outline: PASS.** The contact is 6.7–18.6 % at 10 N (band 5–20) and 60.0–65.2 % at 1280 N (band 55–80), at contact thresholds of 0–0.1 mm. On the whole patch, round 3 had 54.7 %: a FAIL.
  - **T5 travel, unloaded: in Kim's band.** The head travels 1.22 mm, inside `kim2011`'s 1.17 ± 0.56 mm and R17's target of 1.2–2.0 mm. R16's ring alone gave 0.74 mm.
  - **T5 with the muscles acting: FAIL above 10 N per muscle.** The travel is 1.21 / 1.76 / 2.64 mm at 10 / 40 / 80 N, against Kim's 0.61–1.73 mm.
  - **Geyer's sagittal offset: FAIL.** The change is 2.96 mm (band 0.8–2.6). In pronation the offset is −2.43 mm (band 0.3–1.4).
  - **Solitro's rig, anterior bundle cut: FAIL in every variant.** With flexion held it is linear only to 4 N·m (0.58–0.64 N·m/°), then the radial head leaves the capitellum and the joint opens to 56°. With flexion free, the joint extends 50° by 0.5 N·m and gives way by 3 N·m.
  - **The tie is short-levered.** The pivot sits at the radiocapitellar joint, as R17 reasoned. But the posterior bundle's lever about it is only 8–19 mm, against the 31–37 mm R17 derives. At 4 N·m the bundle is 17 % strained and carries 128 N.
  - **T1, T2 and T4 with the default play: still FAIL in part.** T4's mean radial share is 37.6 % (band 50–60).
  - **The seated 2 kg curl with the play: worse.** The stray is 0.669°, against 0.110° rigid, in 3,499 steps against 2,253.

## 1. What was built, and the toggles

| Item (R17 recommendation) | Option | Default | Where |
|---|---|---|---|
| 1. Oval long axis at +33.46° from the notch; head centre 1.0 mm off the axis | `RadialPlay::centre: Option<HeadCentre>`, `OvalHead::long_axis_at_notch`; `RadialPlay::r17()` | on for the seated elbow, through its definition | `biomech_arm::radial_play`; `[seated.radial_play]` in `elbow-spec.toml` |
| 6. Play on by default for the seated elbow | `ElbowDefinition::radial_play` (seated only); `ElbowOptions::rigid_radius` turns it off; `ElbowOptions::radial_play` overrides it; `ELBOW_RADIUS=rigid` in `real_elbow.rs` and `real_elbow_seating.rs` | on (the owner's approval) | `real_elbow.rs` (`assemble`), `arm_builder` `elbow/seating.rs` |
| 2. T5 under the muscles, against `kim2011` | the test | — | `real_elbow_round4.rs::t5_head_travel_with_the_muscles_acting` |
| 3, 5. Solitro's rig with flexion freed, logging the PB strain, the radiocapitellar force, the pivot and the tie's lever | the test (flexion held and free) | — | `real_elbow_round4.rs::solitro_rig_with_flexion_free_logs_the_tie_and_the_pivot` |
| 4, 5. T3 over the articular outline at gap thresholds of 0, 0.05 and 0.1 mm | `HumeroulnarDefinition::articular_cells` (tests only); `[seated.outline]` | written for the seated elbow | `real_elbow_round4.rs::t3_against_eckstein_over_the_articular_outline` |

### 1.1 The eccentric head (`HeadCentre`)

- **The orbit.** The head's centre is a point fixed to the radius, 1.0 mm from the forearm's axis. It orbits the axis as the forearm turns. A centre e off the axis moves 2e sin(arc/2) over the arc, so 1.0 mm over 157° gives 1.96 mm (unit test).
- **The ring follows the orbit.** The spring still acts on the axis point, front to back. R17 judges the travel kinematic, not stretch, so the orbit itself stretches nothing.
- **The notch holds the rim sideways.** The radial notch is a bony wall, so the spring's sideways rest is the oval's support less the centre's sideways offset, each taken from its value in the reference pose.
- **The torque.** The ring's torque about the axis includes the derivative of that rest, so the energy and the forces stay consistent.
- **What is reported.** `AnnularState::head_centre` is the head centre's displacement on the ulna. With `centre: None` it equals the old `displacement`.
- **The direction (constructed).** The centre lies lateral of the axis, away from the notch, in neutral rotation. `tay2010` (abstract) puts the axis between the head's centre and the radio-ulnar joint, but gives no pose.
- **What follows.** The sense of the travel is a consequence, not an input. The head comes out more dorsal in supination and moves anteriorly towards pronation, the sense `kim2011` and `geyer2025` report.

### 1.2 The articular outline (`articular_cells`)

The builder uses the seated ulna's 66 notch surface points, as `measure_notch` selects them.

- For each row of the notch's 16 × 40 grid, it takes the points within 2.0 mm along the axis.
- A cell is articular when it lies inside the arc those points span, widened by 2.0 mm at each end.
- The result is 584 of 640 cells, 663 of the patch's 736 mm² (90 %).
- 2.0 mm is about the atlas's vertex spacing (R14m; chosen). The outline is built per row because a 2 mm reach around each of only 66 points left holes inside it: a first try gave 62 %.

### 1.3 Unchanged

- `arm_builder` rewrites only `elbow-seated.json` and `elbow-seated-report.md`, which gains two lines: the outline and the play.
- The atlas `elbow.json` is byte-identical. Its definition has neither field.

## 2. T5: the head's travel (`real_elbow_round4.rs`, round 3's T5)

The elbow is extended and the forearm's rotation held, as in `kim2011`'s static CT positions. The loose coordinates and the play are free.

- **The muscles.** The rotators that hold each position act:
  - in supination, the biceps (both heads) and the supinator;
  - in pronation, the pronator teres (both heads) and the pronator quadratus;
  - in neutral, both groups.
- **The loads.** Each muscle pulls 0, 10, 40 or 80 N. `gordon2006` (abstract, 7 specimens) loaded the biceps and pronator teres at 10–80 N and the pronator quadratus and supinator at 10–50 N, so 80 N on those two lies beyond that study (chosen).
- **The travel** is the head centre's movement on the ulna from supination (−77.4°) to pronation (+76°).

| Play | 0 N | 10 N | 40 N | 80 N |
|---|---|---|---|---|
| R16's ring (oval at 0°, centre on the axis) | 0.74 | 0.79 | 1.16 | 2.16 |
| **R17 (the default)** | **1.22** | **1.21** | 1.76 | 2.64 |
| `kim2011` 1.17 ± 0.56 (static, n = 12) | pass | pass | **FAIL** | **FAIL** |
| `baeyens2006` 1.96 ± 0.24 (active, n = 3) | FAIL | FAIL | pass | FAIL |

Travel in mm; the verdict rows are for R17.

- **The sense.** The R17 head lies at +0.27 mm in supination, +0.87 mm in neutral and +1.42 mm in pronation, along the ulna's anterior axis (unloaded). That is anterior towards pronation, as `kim2011` and `geyer2025` report. R16's head moved the other way.
- **The ring force.** At 80 N per muscle in neutral, the ring carries 121 N and the axis point moves 3.4 mm. The muscles' transverse pull on the radius, with the biceps the largest, stretches the ring.
- **Reading (judgement).** Unloaded and at light loads the R17 head matches Kim. Under strong co-contraction, the ring's derived whole-joint secant (25.8 N/mm) lets the head move too far. That would argue for a stiffer ring under load, or for muscle loads below 40 N for the CT positions. Neither has a source.

**Round 3's T5 (Geyer) with the default play: FAIL.**

| | Supination | Neutral | Pronation |
|---|---|---|---|
| Neck-axis sagittal offset | +0.52 mm | −0.43 mm | −2.43 mm |
| `geyer2025` median (IQR) | +2.4 (1.5–3.2) | | +0.7 (0.3–1.4) |

- The change from supination to pronation is 2.96 mm (band 0.8–2.6).
- The head travel in this test is 1.22 mm, which R15's band of 1.5–2.5 mm fails.
- Rigid, the change was 3.73 mm; with R16's ring, 2.92 mm.

## 3. Solitro's rig with flexion freed (R17 section 3)

The rig applies a valgus moment of 0.5–5 N·m at 90°, in neutral rotation. The slides, the axial turn and the play are free, and flexion is held or free. The capsule and the LCL are on, and there are no muscles or gravity.

What it logs at each moment:

- the posterior bundle's (PB) largest sub-band strain and its total tension;
- the radiocapitellar force;
- the pivot: the screw axis of each step's turn of the ulna on the humerus, given as its distance lateral of the trochlea's middle (the capitellum's centre is 24.0 mm lateral);
- the PB's tension-weighted lever about that axis.

The PB variants are the single bundle and `pb_wrap`.

**Bands** (`solitro2021`, R17):

- slope with the anterior bundle cut: 0.94–1.58 N·m/°;
- angle at 5 N·m above the intact 0.5 N·m position: 4.9–10.1°;
- PB tension at 5 N·m below its 158.9 N failure load (`vantrigt2021`).

| PB | Radius | Flexion | Intact slope (1.52 ± 0.51) | Cut: slope 0.5–4 N·m | Cut: valgus at 4 / 5 N·m | PB at 4 N·m: strain, tension, lever | Pivot at 2 / 4 N·m | Verdict |
|---|---|---|---|---|---|---|---|---|
| single | rigid | held | 1.25 | 0.64 | 9.9° / 56.1° | 17.4 %, 128 N, 17 mm | 23.3 / 25.9 mm | **FAIL** |
| single | default | held | 1.10 | 0.58 | 10.6° / 56.1° | 17.6 %, 130 N, 10 mm | 24.5 / 25.1 mm | **FAIL** |
| single | rigid | free | no rest balance | 0.04 | 60.6° / 65.8° (flexion −89°) | 33.7 %, 273 N, 6 mm | 31.4 / −0.1 | **FAIL** |
| single | default | free | 0.95 (to 4 N·m) | 0.04 | 60.6° / 65.8° (flexion −89°) | as rigid | 26.0 / −0.1 | **FAIL** |
| `pb_wrap` | rigid | held | 1.16 | 0.05 | 56.2° / 60.2° | 46 %, 336 N, 6 mm | 26.2 / −3.7 | **FAIL** |
| `pb_wrap` | default | held | 1.10 | 0.05 | 56.2° / 60.2° | as rigid | 26.4 / −3.3 | **FAIL** |
| `pb_wrap` | default | free | 0.71 | 0.04 | 65.4° / 71.5° | 36 %, 244 N, 6 mm | 24.6 / 1.5 | **FAIL** |

**What the logs show.**

- **The pivot is the radial head, while it holds.** Up to 4 N·m (single bundle, flexion held), the pivot lies 19–26 mm lateral of the trochlea's middle: at the radiocapitellar joint, with 15–118 N on it. This is R17's buttress.
- **Losing the buttress is the give-way.** Between 4 and 5 N·m (3.5–4 N·m with `pb_wrap`), the radiocapitellar force drops to 0 and the pivot jumps to the trochlea (−1.5 mm). The joint opens to 56°, as in the excision studies (`king1999`, `jensen2003`).
- **The tie is too short-levered and too strained.** The PB's lever about the pivot is 8–19 mm. R17 needs about 37 mm for 1.26 N·m/° at 52.2 N/mm, and at least 31 mm to carry 5 N·m below 158.9 N. So the bundle strains 17 % (its derived failure strain is 9.4 %) and carries 128 N by 4 N·m. On its 17 mm lever that tension gives 2.2 N·m of the 4 N·m (computed here).
- **Freeing flexion does not help.** With no muscles or gravity, the valgus moment extends the joint by about 50° at 0.5 N·m, and with the bundle cut it gives way by 3 N·m. Rigid and intact with flexion free, the rest pose finds no balance at all. Solitro's humerus was free about its medio-lateral axis, but some unstated load (the specimen's own weight, the rig) must have held flexion **(judgement)**.
- **The play hardly matters here.** The intact slope falls from 1.25 to 1.10 N·m/°. The cut joint gives way at the same moment.

**Reading (judgement).** R17's first-ranked candidate is confirmed in a specific form: the posterior bundle's line passes too close to the radiocapitellar pivot. The bundle is present and taut, but it pulls with too short a lever, so it overstrains, and the head is levered off the capitellum. The next things to examine are the bundle's insertion and line against `camp2018`'s footprint, which R16 gives, and whether the capitellum's contact should hold the head to a larger opening. The lever cannot be fixed by stiffness.

## 4. T3 over the articular outline (R17 section 4)

As round 3's T3: 90°, the radius removed, every ligament cut, the load on the notch's bisector. The fraction is the contact over the outline (663 mm²), at contact gaps of 0, 0.05 and 0.1 mm.

| Load | Gap ≤ 0 | ≤ 0.05 mm | ≤ 0.1 mm | Whole patch, ≤ 0 (round 3) | Band | Verdict |
|---|---|---|---|---|---|---|
| 10 N | 6.7 % (44 mm²) | 13.3 % | 18.6 % | 6.0 % | 5–20 % | **pass** |
| 20 N | 12.2 % (81 mm²) | 17.4 % | 21.0 % | 10.9 % | Eckstein's one notch: 159/1090 mm² scaled to 97 mm² (derived) | (printed) |
| 80 N | 21.9 % | 26.2 % | 28.8 % | 19.7 % | | |
| 640 N | 48.1 % | 50.4 % | 52.2 % | 43.5 % | | |
| 1280 N | **60.0 %** (398 mm²) | 62.7 % | 65.2 % | 54.7 % | 55–80 % | **pass** |

- **The congruent notch.** It gives 72.8–77.8 % at 1280 N and 5.0–9.4 % at 10 N.
- **R15's other checks are not re-run here.** They are bicentric at 80 N, a merge between 160 and 1280 N, and a centre below a quarter of the peak. They do not depend on the denominator: round 3 passed the first two and failed the centre at 640 N (0.32).
- **The thresholds (chosen).** Eckstein gave no cast threshold. The bracket at 0.1 mm adds 3–12 points.

## 5. Round 3's T1, T2 and T4 with the default play (`RADIAL_PLAY=r17`)

| Test | Rigid (round 3) | Default play (this round) |
|---|---|---|
| T1, 100 N at the seat / at 90° | 12.5° pass / 21.5° FAIL | **9.2° pass / 19.6° pass** |
| T1, unloaded | 13.8° pass (gap +0.38 mm) / 30.4° FAIL | 30.4° FAIL / 30.4° FAIL (lifted off by 0.35 and 0.68 mm; the nearest point is not a bearing) |
| T2, 100 N, bearing ≤ 20° | neutral only | neutral at 30° and 90°, +45° at 30°; supination still rim-loads (26.5°) — FAIL |
| T2, area pronated > supinated | pass | pass (71 > 30, 55 > 30 mm²) |
| T4, mean radial share (50–60) | 40.4 % FAIL | **37.6 % FAIL** |
| T6, ulnotrochlear area (44–110 mm²) | 2 of 12 over | 2 of 12 over (113, 117 mm² at 60°, 90° neutral) FAIL |

The play's oval and eccentric centre lower the neutral-rotation share, to 27–39 % from round 3's 31–45 %.

## 6. The real-elbow suites and the 2 kg curl

**The seated suite (`ELBOW_DEFINITION=seated`, ignored tests included), with the default play: 1 passed and 7 failed.** These are the same seven as in round 3:

- the atlas notch;
- loose coordinates at zero;
- moment arms;
- the strain survey;
- the end of flexion;
- the curl's pinned numbers;
- congruence: 0.365 of the thickness, the same with and without the play.

| The seated 2 kg curl | Rigid (`ELBOW_RADIUS=rigid`) | Default play |
|---|---|---|
| Largest stray from the wanted bend | 0.110° | **0.669°** |
| Steps / wall time | 2253 / 68.5 s | 3499 / 100.0 s |
| Fibre work | 9.259 J | 9.430 J |
| Peak joint force (ulnar / radial) | 371 N (266 / 132) | 368 N (323 / 69) |
| Holding force at the end | 255 N | 263 N |
| Largest slide / turn | 2.06 mm / 7.3° | 2.42 mm / 9.1° |
| Deepest cartilage overlap | 66.5 % | 67.9 % |

**`real_elbow_seating.rs` (ignored tests included): 7 passed and 2 failed.** The carrying angle and the forearm-axis distance fail, as before. The radial-share, posterior-bundle and cut-state tests print but are not asserted, as in round 3.

**The atlas suite.** It is unchanged: the atlas definition has no play. The workspace run is in section 8.

The tissue curl (`tissue_lift.rs`) does not read the seated elbow, so it was not run.

## 7. Values, sources and labels

- **Measured inputs:**
  - `deschrijver2019` (full, read by R17): long axis 33.46 ± 13.91°; head 23.95 × 21.86 mm;
  - `biewener2019` (full): 40 N movements, as R16.
- **Derived:**
  - the 1.0 mm offset, from `baeyens2006` (abstract) and `matsuki2010`'s 157°;
  - the ring's 25.8 and 57.1 N/mm (whole-joint secants, R16);
  - Eckstein's 20 N area scaled to the outline.
- **Constructed:** the offset lies lateral in neutral rotation (`tay2010`, abstract, gives the side, not the pose).
- **Chosen:**
  - the outline reach of 2.0 mm;
  - the contact thresholds of 0, 0.05 and 0.1 mm (R17);
  - the muscle loads of 0, 10, 40 and 80 N within `gordon2006`'s range (80 N exceeds it for the supinator and pronator quadratus);
  - Kim's mean ± SD as T5's deciding band.
- **Unchanged:** every other seated value.

**New source (not in the registry):**

| Proposed id | Citation | DOI / PMID | Read | Used for |
|---|---|---|---|---|
| `gordon2006` | Gordon KD, Kedgley AE, Ferreira LM, King GJ, Johnson JA (2006). Effect of simulated muscle activity on distal radioulnar joint loading in vitro. J Orthop Res 24(7):1395-1404. | 10.1002/jor.20138; PMID 16732607 | abstract | the range of simulated rotator loads in T5 (10-80 N biceps and pronator teres, 10-50 N pronator quadratus and supinator; 7 specimens) |

**Sources cited from R15–R17, still unregistered:** `deschrijver2019`, `baeyens2006`, `kim2011`, `galik2007`, `eckstein1993`, `eckstein1994`, `king1999`, `jensen2003`. Because they are unregistered, `[seated.radial_play] source` is `biewener2019` (registered), and the others are named in the notes.

**Registered:** `tay2010`, `matsuki2010`, `solitro2021`, `shukla2016`, `miguel2017`, `vantrigt2021`, `regan1991`, `bodyparts3d-2009`.

## 8. Checks

- **`arm_builder`:** rebuilt. Only `elbow-seated.json` and `elbow-seated-report.md` change.
- **Unit and definition tests:** pass:
  - `radial_play` (orbit chord; JSON round trip, with r16 read back without a centre);
  - `the_seated_definition_carries_r17s_play_and_the_notch_outline`;
  - round 3's definition test.
- **Workspace** (release, `--no-fail-fast`, all crates but `kenoma_desktop`): 1,011 passed and 5 failed, all known:
  - wrist strength;
  - the atlas 2 kg curl;
  - supraspinatus (`shoulder_fibre_lengths…`);
  - `a_muscle_held_at_both_ends_pulls…`;
  - the `real-elbow` lab's 139° balance (`biomech_labs` `joints.rs`, recorded by the P17 book pass; it uses the atlas elbow, which this round does not change). After merging `feature/accurate-arm-baseline` at `50154bce` (P20), `joints.rs` passes (19 of 19).
- **clippy** (`biomech_arm`, `arm_builder`, `biomech_labs`, all targets): clean.
- **rustfmt:** run on the changed test and source files.
- **`./book/build.sh`:** built. The register gained `seated.outline.reach_mm` and `seated.radial_play.*` (`models/arm/register/elbow.toml`), and `sources.py check` passes.
- **labcheck:** 100 laboratories, 0 failed.

## 9. For the owner

1. **The seated curl is worse with the play on** (0.669° against 0.110°; 55 % more steps). The play is on by your approval. Keep it, or keep it on only for the static tests until the curl is re-tuned?
2. **The ring under muscle load.** At 40–80 N per rotator the head travels 1.8–2.6 mm, more than Kim's static 1.17 mm, because the ring is a 25.8 N/mm whole-joint secant. R17 found no evidence for a stiffer ring. Should T5's deciding load be the light end (≤ 10 N), or should a stiffer loaded ring be researched?
3. **The valgus give-way is the posterior bundle's short lever:** 8–19 mm about the radiocapitellar pivot, against R17's 31–37 mm. The head is levered off the capitellum at 4–5 N·m. Next: a research round on the bundle's insertion line at 90°, and whether the model's PB origin lies too close to the valgus axis.
4. **Flexion free in Solitro's rig** cannot balance without some flexion restraint. What held Solitro's humerus (its weight, a counterweight) is not in the paper as read. Keep flexion held for the acceptance reading?
5. **The head centre's pose** (lateral in neutral) is constructed. Deschrijver's per-subject data, or a higher-resolution radius, would settle it (R17's access list).
