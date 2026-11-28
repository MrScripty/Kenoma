# Joint round 16: the forearm's fitted parameters re-fitted on the seated distal radio-ulnar joint

Written on 2026-11-28 by one delegated implementation task (lane J), on branch `worktree-agent-a6fdab4a7a35f56b2`. The base was `feature/accurate-arm-baseline` at `bb53dbe1` (joint round 15 merged). R24a (`30e637fb`) was merged on the lead's request of 2026-11-28, and the latest base (`69e8ce15`: nerves round 2, hand H2, R25a, R25b) before the final checks. Source: the lead's brief of 2026-11-27 (decisions 1–3) and its addition of 2026-11-28 (R24a's items), with `joint-round15.md` sections 7–9 and `r24a-elbow-end-lengths.md`. No helper agent was used.

**Labels.**
- **Measured** numbers come from this round's runs (logs not kept; quoted here).
- **Computed here** marks `tools/research/jr16/` (outputs committed as `out_*`).
- **Derived** marks a value computed from sourced values plus a stated assumption.
- **Constructed** marks a rule chosen here.
- **(judgement)** marks a reading of the evidence.

"Base" means joint round 15's model as merged. Every elbow run used the seated default play (`RADIAL_PLAY=default`, which is now `RadialPlay::jr16`; the base runs used `r17`, the base's default).

## Summary

1. **What had been fitted on the atlas's open joint (section 1).** Only the proximal radio-ulnar ring net (`RING_NET_PIVOT`), fitted in joint round 13 to Biewener's rig with the play pivoting at the ulnar head.
   - Re-fitted by its own rule on the seated joint it is unchanged: Biewener reads 1.50 / 0.70 / 1.60 mm against 1.5 / 0.7 / 1.6.
   - The play's other parameters were derived (head centre 1.00 mm off the axis) or constructed (the pose in which that centre lies lateral, 0°). Roth's and Solitro's rigs run with a rigid radius, so no play parameter reaches them.
2. **One weighted fit of every measured rig (section 4).** 33 rig readings plus Solitro's one-sided secant, each (model − measured mean) / measured SD (`tools/research/jr16/rig_fit.py`).
   - **Adopted** (`RadialPlay::jr16`, `[seated.radial_play]`): the head's centre **1.12 mm** off the axis (was 1.00; its measured range is 0.60–1.12) and straight lateral of it at **15° of supination** (was a constructed 0°; fitted, ± 18° for one unit of misfit).
   - The misfit falls 55.75 → 55.46, of which 43.8 is Markolf's free alignment, which nothing here moves. The fit is flat: the old values lie within one unit of its least misfit.
   - On the seated rigs: **T4h 69.6 % (pass; was 71.4 % FAIL)**, **T6h 10 of 12 (was 8)**, T4k 60.0 % (52.7), T5m 1.22 mm (1.18), Markolf neutral 73.8 % (74.9). **Roth's released secant stays 0.67 (FAIL by 0.01)**: no fitted parameter reaches it.
   - No measured band was loosened. R17's "1.2–2.0 mm" print for T5m is labelled as what it is, a span of a static and an active mean, never judged.
3. **The DRUJ is not what impedes rotation (section 2).** The model has no contact between the ulnar head and the sigmoid notch, so its range (−85° to +76.9°) and the radius's path are not limited by the 0.01 mm.
   - Turning the bones through the range on the model's own path (the lax joint slides under 0.1 mm), the radius passes into the ulnar head by up to **1.9 mm** near neutral. It did so on the atlas's open joint too (1.7 mm). The cause is the rigid turn about a fixed axis, not the seat.
   - **As the brief asked, the joint fit was re-run with a non-penetration floor** of 0.38 mm (the sigmoid notch's cartilage, 0.64 ± 0.13 mm, `miyamura2020`, its mean − 2 SD; derived).
     - The misfit rises from 27 to 37–41.
     - AIC then prefers lengthening the radius (37.7) to shortening the ulna (40.6). The builder cannot build that.
     - The floor still leaves 1.3 mm of overlap mid-arc.
   - **Not adopted**: the remedy belongs in the radius's path (a DRUJ cartilage contact on the lax joint's slides). This is for the owner (section 7).
4. **R24a's items (section 3).**
   - Added to `joint_fit.py`:
     - the measured SD of ulna − radius, 3.17 mm;
     - a styloid unknown `s` with the CT relation 2.08 ± 0.82 mm;
     - Doornberg's head–coronoid rule;
     - three reported elbow-end relations.
   - **The difference moves to −1.09 SD, not −0.44.**
     - R24a read the atlas styloid along the seated forearm axis (0.00 mm). Along the radius's shaft, the CT wrists' own rule, it stands **2.08 mm**, the CT mean.
     - The model's M1 already ends at the styloid tip along the ulna's own axis.
     - So AIC rejects `s` (83.0 against 81.1), and no ulna mesh changes.
   - The fit re-chooses the built correction to 0.07 mm (c 3.87, dr 2.31, dv 0.84), so the seat was not rebuilt.
   - Doornberg's rule reads the coronoid 1.06 mm proximal of the head's rim plane (−2.2 SD).

## 1. What was fitted on the open joint (task item 1; audit)

| Parameter | Where | How it was set | Rig it reaches | This round |
|---|---|---|---|---|
| Ring net, anterior / posterior / lateral (25.6 / 24.0 / 55.6 N/mm) | `forearm_paths::RING_NET_PIVOT` | **fitted** (joint round 13) to `biewener2019`'s three secants in the model's rig, the play pivoting at the atlas ulnar head | Biewener (play `r16`, head off the capitellum) | re-fitted by its rule: unchanged (1.50 / 0.70 / 1.60 mm on the seated joint) |
| Head centre offset (1.00 mm) | `[seated.radial_play]`, `RadialPlay::r17` | derived (R17): `baeyens2006` 1.96 ± 0.24 mm over `matsuki2010`'s 157°; `kim2011` 1.17 mm gives 0.60 | T5m, T4h/T6h, T4k, Markolf | **fitted: 1.12** (top of 0.60–1.12) |
| Where the centre lies lateral (0°) | as above | **constructed** (R17: no source gives the pose) | as above | **fitted: −15° ± 18°** |
| Oval head's long axis (33.46°) | as above | measured mean (`deschrijver2019`, 27 adults, ± 13.91°) | as above | kept (owner's rule: a default is the measured mean) |
| DRUJ laxity (4.38 / 5.68 / 5.62; 17.7 N/mm) | `druj_laxity::DRUJ_MEASURED` | measured means (`orbay2021`, `lamas2023`) | T4h, T4k | kept |

- **Roth and Solitro** (`valgus_rigs_at_90_against_roth_and_solitro`) build the elbow with a **rigid radius** (`Setup::seated`, no play). The released secant reads 0.67 whatever the play.
- What moved it from 0.64 to 0.67 in joint round 15 (measured here):
  - the forearm's axial paths: 0.62 with `FOREARM_PATHS=off`, 0.67 with any of them on;
  - not the 1° shift of the reference pronation: the rig at −86.02° reads 3.33 N·m against 3.35;
  - not the seat height: ± 0.2 mm, no change.
- **(judgement)** It is a consequence of the turned axis through the axial spring's seat. Re-fitting anything fitted would not reach it. The band (0.38–0.66, the two `roth2021` groups' means) is like for like, so it stays.

## 2. The distal radio-ulnar joint through rotation (task item 2; computed here)

**Method.**
- `druj_rotation.py` turns the atlas radius on the ulna about the seated elbow's forearm axis. Both bones and the axis are carried into the atlas frame, with the seating's radius slide.
- It runs through `forearm_pronation`'s whole range, −85° to +76.9° (`cdc-normal-rom`). The reference pose is the atlas's −78.36°.
- At each pose it measures the bone-to-bone space by carpus round 1's closest-surface gap. A negative space is the depth of the deepest vertex inside the other bone; it is checked on surface points split twice.
- With `--path`, the radius also takes the model's own path: the lax DRUJ's two slides at each rotation, unloaded, the elbow extended and every loose coordinate free (`real_elbow_round14 druj_path_through_rotation`, `out_druj_path.txt`). They stay under 0.10 mm, so the path is the rigid turn.

| Rotation (°) | Atlas ulna (open joint) | Shortened only (3.86 mm) | **As built** (shortened + seated) | Seated with the 0.38 mm floor (c 4.63, dr 2.22, dv 0.44) |
|---|---|---|---|---|
| −85 (full supination) | +1.36 | +2.48 | +0.12 | +0.43 |
| −78.36 (reference) | +1.23 | +2.31 | **−0.12** | +0.25 |
| −60 | +0.91 | +1.47 | −0.84 | −0.23 |
| −30 | −0.38 | +0.02 | −1.75 | −1.08 |
| 0 (neutral) | −1.69 | −0.92 | **−1.88** | −1.32 |
| +30 | −1.03 | −0.89 | −0.67 | −0.24 |
| +60 | −0.53 | +0.04 | +1.42 | +1.66 |
| +76.9 (full pronation) | −1.65 | −1.05 | +0.99 | +1.06 |
| Least over the range | −1.71 | −1.05 | **−1.89** | −1.32 |

Values are the DRUJ space in mm (`out_druj_rotation*.txt`). Joint round 15's 0.01 mm was read in the line model's frame; the seated elbow, whose radius the seating slides 0.68 mm, reads −0.12 at the reference.

**Reading.**
- **Rotation in the model is not impeded.**
  - Nothing in the model makes contact at the DRUJ. Its springs, `DrujSpring`, hold the radius by stiffness only.
  - So the range is the joint's limits, and the radius's path is set by the axis, the play and the springs. The bones' shapes do not enter.
- **Geometrically, the turn passes through bone.**
  - The forearm axis runs through the ulnar head 1.9 mm dorsal of its centroid (`matsuki2010`). The atlas head's surface lies at varying distances from that axis, so a rigid turn of the sigmoid notch about it cuts into the head through most of the arc, by up to the same 1.9 mm.
  - The atlas's open joint did the same (1.7 mm). The seat makes it 0.2 mm deeper and shifts it to neutral.
  - In living forearms the radius also translates on the ulnar head as it turns. The model's DRUJ has the slides for that, but no contact to drive them.
- **Did the CT wrists' pose explain the open joint?** No (`ct_posture.py`). The ulnar head's place on the radius moves at most 0.6 mm through the whole arc, against the 3.8 mm that joint round 15 seated. So the seat is not an artefact of comparing poses.

**The floor, as the brief asked** (`joint_fit.py --floor 0.38`).
- **Source.** The sigmoid notch's cartilage is 0.64 ± 0.13 mm (`miyamura2020`, abstract; 17 cadaver wrists, laser scans before and after dissolving the cartilage). The ulnar head's own layer was not found measured (two searches; `ross2017`'s MRI study gives no values in its abstract).
- **Value (derived).** One layer at its mean − 2 SD, 0.38 mm: a lower bound, since the head's layer adds to it.
- **How it is applied.** As a hinge residual on the nearer of the line model's and the seated elbow's spaces. It is stiffened in stages (0.1 then 0.03 mm per SD).
- **Fitted twice.** From joint round 15's fit and from zero, keeping the better (`--both-starts`).
  - A first run with only the stiff hinge stalled in local minima: a superset of unknowns fitted worse than its subset (`out_joint_fit_floor_first.txt`).

| Candidate (with R24a's relations) | No floor (misfit; AIC) | Floor 0.38 mm (misfit; AIC) |
|---|---|---|
| Shorten the ulna + seat the head + carpus | **27.1; 81.1** (c 3.87, dr 2.31, dv 0.84) | 40.6; 94.6 (c 4.63, dr 2.22, dv 0.44) |
| The same + the styloid's change `s` | 27.0; 83.0 (s +0.33) | 36.9; 92.9 (s +0.58) |
| Lengthen the radius + seat the head + carpus | – | **37.7; 91.7** (L 4.24, dr 1.95, dv 2.05) |

(`out_joint_fit_r24a.txt`, `out_joint_fit_floor.txt`; joint round 15's fit evaluated with the floor costs 346.)

**(judgement)** The floor is not adopted:
1. The model's rotation is not impeded by the near-contact.
2. A floor at the reference pose leaves 1.3 mm of overlap mid-arc, so it does not repair the path.
3. It costs 10–13 units of misfit against the CT relations, and it moves AIC's choice to a radius lengthening the builder cannot build.

The lead's condition ("if so") is met only for the geometry of the path, and the floor does not fix that. The decision is the owner's (section 7).

## 3. R24a's items in the joint fit (the lead's addition of 2026-11-28; computed here)

`tools/research/jr15/joint_fit.py` now has:

1. **`RELATIONS["difference"]`: SD 3.17 mm.** This is `hong2021`'s per-donor SD (132 donors, CT; the mean of its four side-and-sex groups). It replaces joint round 15's derived 2.4 mm.
2. **The unknown `s`, the ulnar styloid's shape change** (constructed rule).
   - **Rule.** Points more than 3–4 mm off the head's centroid line within the distal 8 mm move distally along the radius's shaft axis, ramped. The central dome does not move; the styloid's tip, 4.9 mm off the line, moves by `s`.
   - **Effect per mm** (computed on the atlas): projection +0.945, ulna M1 +0.989, and variance +0.980. The variance moves because the variance's 6 mm dome rule reads the styloid tip, in the atlas and in the CT alike.
   - **New relation**, "ulnar styloid beyond the head's dome": the CT wrists read 1.02 / 1.86 / 2.91 mm on 0.5 mm samples, so 1.93 ± 0.95. R24a's 1.30 / 2.00 / 2.94 used the CT's own vertices.
3. **Doornberg's rule for the head against the coronoid** (`head_coronoid`; constructed from the registry's reading of the abstract):
   - the plane of the head's articular rim: a plate resting on the 24 sector crests of its proximal edge;
   - against the tip of the coronoid's central ridge, along the forearm axis.
   - **Atlas: −1.06 mm** (the coronoid proximal of the plane), against 0.57 ± 0.74 (−2.2 SD).
   - Joint round 13's rule, to the head's most proximal point, reads −0.25. The plate's level is 0.81 mm beyond that point, and a least-squares rim plane would be 1.18 mm beyond.
4. **Reported, not weighed** (no unknown moves them):
   - radial styloid beyond the rim 8.08 mm (6.73 ± 1.35, +1.0 SD);
   - olecranon beyond the radial head's top 23.55 mm (29.08 ± 2.98, −1.9 SD; R24a's 22.86 was in the seated frame with the radius slide);
   - notch arc 187.3° (180 ± 15, +0.5 SD).

**Why the difference does not move to −0.44 SD (computed here; `styloid_axes.py`, `out_styloid_axes.txt`, and the inputs lines of `out_joint_fit_r24a.txt`).**
- **The atlas styloid's projection depends on the axis it is read along.**
  - Along the radius's distal-shaft axis, the CT wrists' own rule, it is **2.08 mm** (0.5 mm samples; 1.78 on the vertices).
  - Along the ulna's own principal axis it is 0.44 mm. Along the seated forearm axis, which `../jr13/forearm_lengths.py` used for the atlas line R24a quoted, it is 0.00.
  - So like for like the atlas styloid already stands at the CT mean, and R24a's "0.00" read the atlas in another frame.
- **The model's ulna M1 is the extent along the ulna's own axis**, as `hong2021` measures it. Along that axis the styloid tip is the most distal point, 0.44 mm beyond the dome, so M1 already ends at the styloid tip.
- **With `s` free the fit moves it +0.33 mm and gains 0.1.** AIC rejects it (83.0 against 81.1), so **no ulna mesh changes** and the builder's ulna check is untouched.
- **The difference reads −1.09 SD** in the measured SD (13.7 mm against 17.2 ± 3.17). The rest is an elbow-end question that R24a left open.

## 4. The weighted fit of the rigs (task item 1; computed here, `rig_fit.py`)

**Readings and their measured spreads** (`RESIDUALS` in the script):

| Reading | Measured mean (SD) | Source |
|---|---|---|
| T4h mean film share | 57.8 % (13.0) | `smithson2021` |
| T6h ulnotrochlear film area, 12 conditions | 77 (33) mm² | `smithson2021` |
| T4k, 60° pronation, 1,000 N | 57.2 % (18.2) | `kahmann2023` |
| Markolf varus / neutral / free | 18.3 (10.3) / 75 (2) / 90.0 (2.6) % | three studies' means and their SD (constructed) / `pfaeffle2005` / as varus |
| Roth intact / released secant, slides free | 1.335 (0.12) / 0.52 (0.20) N·m/° | `roth2021`'s two groups (constructed) |
| Roth intact / released slope | 2.225 (0.74) / 1.075 (0.52) | `roth2021`, pooled |
| Solitro intact slope, AOL slope, neutral zone; secant ≤ 0.41 | 1.52 (0.51), 1.26 (0.32), 3.69 (1.65) | `solitro2021` |
| Biewener anterior / lateral / posterior | 1.5 (1.08) / 0.7 (1.28) / 1.6 (1.57) mm | `biewener2019` |
| T5m head travel, 0 N and 10 N | 1.17 (0.56) mm | `kim2011` |

**Evaluations.**
- Each evaluation runs the rigs as their tests do, through `ELBOW_VARIANT` (`offset:`, `lateral-at:`, `long-axis:`) and `FOREARM_PATHS` (`ring-net:`, `druj-across:`). These switches were added to `tests/common/`. One evaluation takes about 5 s.
- **Grid** (`out_rig_grid.txt`): the offset from 0.60 to 1.12 mm and the lateral pose from −60° to +60°.
  - The misfit is least at offset 1.12 for every pose, and lowest between −30° and −10°.
  - A quadratic through −45° to +30° has its least at −8°, with ± 18° for one unit.
  - The fine scan (`out_rig_scan.txt`, −35° to −10°) is flat to the film's ± 0.3 noise, with its quadratic least at −19°.
- **Adopted** (judgement on those numbers): offset 1.12 mm, the lateral pose −15°.
- The five-parameter Levenberg–Marquardt fit, with the ring free, gave 1.12 / −18.5° / a ring within 1 N/mm (`out_rig_fit5.txt`). Its fitted anterior ring (26.5 N/mm) would exceed the whole joint's 25.8, which a ring net of the fibres cannot. So the ring stays at its own rig's values.

| Reading | Base (offset 1.00, 0°) | **Adopted (1.12, −15°)** | Band as the test holds it |
|---|---|---|---|
| T4h mean | 71.4 % FAIL | **69.6 % pass** | 44.8–70.8 |
| T6h | 8 of 12 | **10 of 12** (fail: 0° and 30° flexion at 45° pronation, 28.7 and 39.8 mm²) | 44–110 mm² each |
| T2h | pass | pass | larger in pronation |
| T4k | 52.7 % | 60.0 % | 39.0–75.4 |
| Markolf varus / neutral / free | 23.7 / 74.9 / 73.0 % | 20.2 / **73.8** / 72.8 % | 7–27 / 73–77 / 88–93 |
| Roth released secant, slides free | 0.67 FAIL | 0.67 FAIL (rigid radius) | 0.38–0.66 |
| Roth intact secant | 1.37 | 1.37 | 1.25–1.42 |
| Solitro (capsule on): intact, AOL slope, neutral zone, secant | 1.80, 0.99, 1.68°, 0.44 | the same (rigid radius) | 1.01–2.03, 0.94–1.58, 2.04–5.34, ≤ 0.41 |
| Biewener | 1.50 / 0.70 / 1.60 | the same | ± 0.15 |
| T5m, 0 N / 10 N | 1.18 / 0.66 mm | **1.22 / 0.79 mm** | `kim2011` 0.61–1.73 (deciding) |
| Weighted misfit (34 terms) | 55.75 | **55.46** | – |

**Which parameters moved, and are they still in range?**
- **Head centre offset: 1.00 → 1.12 mm.**
  - It is at the top of its derived range: 0.60 (`kim2011`'s 1.17 mm) to 1.12 (`baeyens2006`'s 1.96 + 0.24 mm), over `matsuki2010`'s arc.
  - The fit presses on that bound. **(judgement)** Going past it would leave every measured travel.
- **The pose in which the centre lies lateral: 0° → −15°.** It had no measured value. It is now fitted, ± 18°.
- **Ring net:** unchanged, at its own rig's values.
- **Long axis, DRUJ laxity, membrane, restraints, seat:** unchanged (measured means or derived values, not fitted).
- **The bands:** none loosened.
  - T5m's "R17 target 1.2–2.0" was only ever printed (since joint round 5, `kim2011` decides). It runs from `kim2011`'s static mean to `baeyens2006`'s active mean, so it is not a measured band. The print now says so.

**The rest of the suites** (rounds 3, 4, 5, 8, 9, 14, seating and `real_elbow`, `--include-ignored`, the end-of-flexion strain survey skipped) fail in the same functions as the base:
- round 3's six;
- round 4's one (`solitro_rig_with_flexion_free_logs_the_tie_and_the_pivot`);
- round 5's one (`solitro_rig_as_a_closed_chain`);
- round 9's `t4h_hand_loaded_share_with_t2_and_t6_rejudged`, now only on T6h's two cases;
- seating's two.

The FAIL marks in round 9's log fall from 122 to 97. The real elbow's curl is unchanged to the printed digit: fibre work 8.637 and 8.723 J, 881 and 2018 steps.

## 5. Reproducibility

- `python3 -I tools/research/jr16/rig_fit.py grid` and `… once offset=1.12,lateral_at=A` (after building `real_elbow_round3`, `4` and `9` in the `measure` profile) reproduce section 4's tables.
- `out_rig_adopted.txt` is the adopted model's evaluation.
- `python3 -I tools/research/jr16/druj_rotation.py [--ulna atlas|short] [--seat C,DR,DV] [--path out_druj_path.txt]`: section 2 (about five minutes each).
- `.tools/opensim-env/bin/python3 -I tools/research/jr15/joint_fit.py --start tools/research/jr16/in_jr15_fit.json --only 6,10` (R24a's relations) and `… --floor 0.38 --both-starts --only 6,7,10` (the floor): the tables of sections 2 and 3.
  - About 80 minutes each on this round's loaded machine.
  - `--write` would overwrite joint round 15's `out_joint_fit.json`, which still builds the seat, so this round's outputs are kept in `tools/research/jr16/`.
- `cargo run -p arm_builder -- --check` and `write_seating.py --check`: section 6.

## 6. Checks

(The workspace run and the tools are listed in section 6.1, written after the final merge.)

### 6.1 Workspace and tools

PENDING

## 7. For the owner

1. **The radius's path through the DRUJ.**
   - On the model's fixed axis, the radius passes up to 1.9 mm into the ulnar head mid-arc. The atlas's open joint did the same (1.7 mm).
   - Should the DRUJ get cartilage contact, so that the lax joint's slides carry the radius round the head as it turns? That would make the floor a property of the joint, not of one pose.
   - The cost is a contact pair on the slides, and every forearm suite re-run.
2. **The floor in the wrist fit.** A 0.38 mm floor costs 10–13 units of misfit, and AIC then prefers lengthening the radius (4.2 mm) to shortening the ulna. Should the CT DRUJ space (0.12–0.28 mm, below one cartilage layer) be read as a segmentation artefact of the smoothed meshes, and dropped or floored? The carpal spaces of 0.07–0.20 mm suggest the same.
3. **Doornberg's relation (−2.2 SD).** It needs Doornberg's full text: the exact planes and the SD. Until then, should the radius's place (p) stay out of the fit's choice?
4. **Roth's released secant (0.67 against 0.38–0.66).** It runs on a rigid radius and depends on the forearm's axial paths (0.62 with them off). No fitted parameter reaches it, and the band is like for like. It stays a known failure unless the axial seat is revisited.

## Sources

| Id | Citation | Read |
|---|---|---|
| Registered | `biewener2019`, `baeyens2006`, `kim2011`, `matsuki2010`, `deschrijver2019`, `smithson2021`, `kahmann2023`, `markolf1998`, `shepard2001jbjs`, `markolf2000`, `pfaeffle2005`, `roth2021`, `solitro2021`, `orbay2021`, `lamas2023`, `miyamura2020`, `hong2021`, `andreassen2026data`, `doornberg2006`, `vanriet2007`, `multis-simtk`, `cdc-normal-rom` | as registry |
| `ross2017` (not registered; a lead) | Ross M, Wiemann M, Peters SE, Benson R, Couzens GB (2017). The influence of cartilage thickness at the sigmoid notch on inclination at the distal radioulnar joint. Bone Joint J 99-B(3):369–375. doi:10.1302/0301-620X.99B3.38051. MRI, 100 wrists of 98 people (43 y, 16–67; 53 % men) | abstract page; no thickness values on it |
