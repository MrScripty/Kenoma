# Neurovascular lane, round 4: the ulnar nerve's turn on the epicondyle's groove, the tunnel as a roof, and a vein room that cannot go negative

Lane NV, 2026-11-29. Branch `worktree-agent-a9a6693b95feb6966`, fast-forwarded to `feature/accurate-arm-baseline` at
`3f0952a4` at the start. No helper. The work follows R42a's ranked plan (`reports/r42a-ulnar-course.md` sections 5–6),
with NV3 (`reports/neurovascular-volume-3.md`) and R31a (`reports/r31a-nerve-drag.md`) as background. Other lanes
running at the same time: tissue round 21 (which may touch `TissueElbow::follow`), hand H2i and carpus round 6. This
lane changed nothing in `tissue_elbow.rs`: its changes are the nerve path, the nerve bed and the vein room.

All timings are at the CPU limit of 45 W, with the machine's load at 15–20 from the other lanes. Solver cost is given
in counts where the run prints them. Logs are in `/tmp/nv4/*.log` (not committed). *(measured)*, *(derived: how)* and
*(judgement)* label each value; "n" is specimens or subjects.

**Words used here.**
- *Retrocondylar groove*: the bony gutter on the back of the medial epicondyle that the ulnar nerve lies in.
- *Retinaculum (Osborne's band)*: the fibrous roof of the cubital tunnel, from the medial epicondyle (humerus) to the
  olecranon (ulna).
- *Roof station*: a station of a nerve line that is not a point of one bone but the place where the line passes
  nearest the edge of a roof between two bones. It moves along the course as the bones turn.
- *No-slide bound*: the strain change a gauge would have if the nerve could not slide through either end of it: the
  bed's own lengthening over the gauge's slack length.
- *Waviness*: a nerve shorter than its path lies in gentle curves, which straighten before the nerve stretches.
- *Room*: a vein channel's cross-section between its walls, against the vein's free lumen (its area with only the
  tissue pressure outside).
- *Re-base*: measure a channel's room afresh in the present shape, along its walls' present normals and areas.

---

## Summary

1. **The ulnar nerve's turn now starts on the groove, above the tunnel** (R42a 6.1 item 1).
   - The line enters its groove at the groove's proximal end, a ring on the humerus. That is `przyklenk2024`'s M3,
     found on the model's own humerus at the medial epicondyle's proximal end, 24.0 mm up the humerus from the flexion
     axis *(derived from the atlas bone; judged that the groove runs the epicondyle's height)*.
   - The cubital tunnel is a **roof station**: the retinaculum from the epicondyle to the olecranon tip (31.25 mm in
     the reference pose; `munro2024` 32.1 ± 4.8 mm, 31.85 mm with the sexes weighted equally). It moves 9.5 mm distally
     along the course from 0° to 90°.
   - The nerve is held in its groove by default (judged, per R42a; instability is not the default).
   - **Mihata Table 3 now passes: 6.85 % against 9.3 ± 2.6 % (it was 6.39 %, failing; 6.84 % after the final
     merge, section 6b).** The no-slide bound is +21.0 %
     (it was +0.00 %). The band was not touched.
   - The six segments are still uniform (+6.85 % each, against 6.4 → 14.1 %), because the opened gauge has no grip.
     A gradient needs a grip of the groove on the nerve, which is unmeasured.
   - The turn's radius is unmeasured. It stays derived (9.74 mm). Sensitivity: 9.2 mm gives 6.56 % (outside the band),
     12.6 mm gives 8.25 %.
2. **Like-for-like tests** (R42a 6.2): Mihata Table 1's wrist gliding, asserted, **fails**. The model glides 0.13 to
   0.17 mm against 1.9 → 5.4 mm. Table 2's forearm gliding is printed (0.01 against 0.3–0.6 mm). The epicondyle–
   olecranon span is printed (+36 % to 145° against `schuind1995`'s +45 %). The slide against bone at the groove's entry
   is printed for `wright2001` (5.09 against 5.1 mm) and for `aoki2005`, `mahan2015` and `grewal2000`. `novak2012`
   still passes (7.78 and 1.37 mm). Table 4 (wrist) still **fails** (0.10 %). No measured test was loosened.
3. **Waviness is staged, not built** (no measured value sizes it per millimetre). `Layout::slacken` and
   `NerveSet::with_waviness` are off in every atlas line. A printed sensitivity is sized from Table 3's extension
   strains *(judgement)*: the gauge change rises to 10.20 %, still uniform.
4. **The vein room is re-based between the parts of a motion and cannot go negative.**
   - `WallChannel::rebased` and `WallReader::rebase`: a rigid turn of a closed wall keeps 97.3 % of its room re-based
     every degree. Measured once, the room is −100 % by 90°.
   - The curl-angle sweep was re-run with a re-base after every part and with no room below nought (T11). The
     brachial bundle's move from the humerus is printed against `salihov2022` (T12).
   - **90° is now measured** (NV3 failed turning from 60°). No room is below nought: NV3's −14.4 and −2.2 times the
     free lumen are now 0.00 and 0.57. The lateral brachial vein moves +3.09 mm from the humerus by 90° at rest, against
     the artery's +1.7 mm.
   - **Turning from 90° to 120° failed to converge** (6.0 N after 400 iterations, at the cubital fossa), so 120° is not
     measured.
5. **Checks:** workspace 1,493 passed, 24 failed, 124 ignored. This lane's 2 failures are both the Mihata wrist series,
   left failing. The other 22 are the merged base's. Clippy, `arm_builder --check` and `--volume --check`, sources,
   book and labcheck are clean. **`arm_volume --check` fails from this lane**: the regenerated `nerves.json` moves the
   volume's nerve bundles. It is not rebuilt here (cross-lane; section 6).

---

## 1. The ulnar nerve's path

### 1.1 What changed (`nerves.json`, `nerve-spec.toml`, `nerves_from_annotations.py`, `biomech_arm::nerves`)

| Station | Before | Now |
|---|---|---|
| 6 arcade of Struthers | humerus, 48.2 mm from the epicondyle (`patra2026`) | unchanged |
| new: retrocondylar groove, proximal end | — | a ring on the humerus at M3 (`przyklenk2024`). On the model's bone that is the epicondyle's proximal end, 24.0 mm up the humerus from the flexion axis; its distal end is −2.75 mm, so the height is 26.75 mm, with its middle (M1) 10.6 mm against the landmark's 11.4. The point lies on the course from the arcade to the old tunnel point at that level, held the nerve's radius (1.37 mm, from `fisse2021`'s 5.9 mm²) behind the bone (moved 0.09 mm). *(derived)* |
| 7 cubital tunnel (Osborne's band) | a ring on the humerus at the epicondyle–olecranon midpoint (R18a 8, judged) | a **roof station**: the roof's edge is the chord from the medial-epicondyle landmark (humerus) to the olecranon tip (ulna), and the station is where the line passes nearest that chord. *(judgement: the tip-to-tip chord stands for the retinaculum's attachment line)* |
| the held cylinder | after station 7, radius 9.74 mm about the flexion axis | after the groove's entry, the same radius *(derived: the tunnel point's offset from the axis, unchanged)*. Its turn window now starts at −45°, because the turn from the groove's entry to the FCU heads runs about 139° to 284° over 0–145° |
| 8 between the heads of FCU | ulna, 30 mm below the inter-epicondylar line (judged) | unchanged |

**How the roof station works** (`line_bed`, `Roof`):
- It is not a path point. The line's path runs from the groove's entry round the cylinder to the FCU heads.
- In each pose the station's **mark** is the place on that span nearest the roof's edge: the segment-to-segment closest
  points (`closest_between`, after Ericson 5.1.9).
- The **bed's ground** stays the bone's course. The station's node keeps its reference share of the span between the
  two bone stations either side, with the arc, moment arm and polyline vertex that share gives.
- An earlier try put the node at the moving mark. Then the bed between the groove's entry and the mark stretched by
  about 70 % and dragged the nerve with it in the cadaver bed. The slide 3 cm above the tunnel fell to 0.9 mm, against
  `novak2012`'s 7 ± 3. A bed that stretches where the real bed is bone is not physical, so that version was dropped.
- `StationState::arc` is the mark: the bed's length to the roof's edge, which is what the no-slide bound reads.
  `StationState::excursion` is the nerve's slide past the roof's edge.
- The slide **against bone** at the elbow is now read at the groove's entry, a humerus ring.
- `NerveSet::excursion_beyond` refuses a place on a span that ends at a roof station, because that is not a fixed point
  of the bed.
- `reference_course` (the volume's nerve bundles) is the path through the bone stations. Its test checks that the
  course passes within the tunnel's radius of the roof's midpoint (2.5 mm against `munro2024`'s median diameter of
  7.9 mm).

**The groove's shape on the model's bone** (`przyklenk2024`'s shape check, R42a 5). The atlas humerus (BodyParts3D
FJ3368, 2,233 vertices) was cut square to the humerus at M1–M4. Behind the epicondyle its posterior profile is flat or
convex at every level (at 10 mm: −8.9 mm at the tip, a plateau of −11.3 mm, then the olecranon fossa). **The model's
bone has no retrocondylar groove**, where 400 CTs measure 168.1 ± 13.6° (M1), 144.8 ± 16.7° (M2), 108.9 ± 18.5° (M3)
and 96.8 ± 20.2° (M4). So the bone cannot give the groove's radius. The turn's radius stays the derived 9.74 mm, and the
bone's shape is a finding for the bone-replacement work (*measurement beats atlas*: recorded, not used).

### 1.2 Mihata at Table 3's posture (asserted)

`ulnar_strain_proximal_to_the_cubital_tunnel_with_elbow_flexion`: the specimen and posture are unchanged from NV3. The
line is cut at the medial cord, the shoulder at 60°, the forearm at −85° and the wrist at −79°, in the cadaver bed, with
the bed opened from 30 mm above the arcade to the tunnel.

| Reading | Before (NV3) | Now | Mihata (SD = SEM × √7) |
|---|---|---|---|
| **Strain change, Struthers → tunnel, 0° → 90° (asserted)** | 6.39 %: **fail** | **6.85 %: pass** | 9.3 ± 2.6 (band 6.7–11.9) |
| Round 4's posture (forearm −78°, wrist neutral) | 6.30 % | 6.79 % | — |
| Bed intact | 7.03 % | 7.80 % | — |
| Cut at the upper arm, bed intact | 7.22 % | 8.01 % | — |
| Root tied, shoulder at rest / 60° | 7.22 / 5.87 % | 8.01 / 6.45 % | — |
| No-slide bound: the bed from Struthers to the tunnel | 48.86 → 48.86 mm, **+0.00 %** | 47.45 → 56.90 mm over 44.98 mm of slack, **+21.00 %** | the band starts at 6.7 |
| Absolute strain from slack, 0° and 90° | +8.14, +14.53 % | +7.95, +14.80 % | −4.6 ± 4.0, +4.7 ± 3.2 |
| Six 1 cm segments ending at the tunnel | +6.39 each | +6.85 each | 6.4, 5.7, 7.2, 10.8, 11.2, 14.1 |
| Bead gauge laid at 45° | +6.39 % | +6.85 % | 9.3 ± 2.6 |
| Turn radius 9.2 mm (bone behind the axis + nerve radius) | — | 6.56 % (bound +20.86 %) | — |
| Turn radius 12.6 mm (clears the bone 5 mm above the axis) | — | 8.25 % (bound +21.17 %) | — |
| Staged waviness, sized from Table 3's extension strains (judged) | — | 10.20 %, from slack +0.79 → +10.98 %, uniform | — |

What it means *(derived from the prints, with one judgement)*:
- The fix lies in the path, as NV3 found. The bed between the gauge's ends now lengthens, so the bed can put the nerve
  between the frictionless and tied limits, and it does.
- It passes near the band's low edge (6.85 against 6.7). The derived radius was not tuned: the sensitivity shows that
  the result rests on the unmeasured radius (6.56 to 8.25 % over 9.2 to 12.6 mm).
- The gradient is still flat. Mihata's gauge was opened in the model, so nothing grips it between the arcade and the
  tunnel. In the specimens the nerve still lay on bone in its groove, and the stretch peaks 1–3 cm above the entrance,
  where it turns. A grip of the groove on the nerve (contact friction) would be needed. No source measures it (R42a 3).
- The absolute strains still differ by about 12 points. The model's in situ strain is +8 % (judged, `kwan1992`); the
  specimens' nerve was slack in extension. Waviness alone, sized to close that gap, raises the change to 10.20 %, but it
  stays uniform.

### 1.3 Mihata's wrist and forearm, by strain and by segment (Tables 1, 2, 4, 5)

| Test | Condition | Before | Now | Mihata | Result |
|---|---|---|---|---|---|
| Table 4, `ulnar_strain_with_wrist_extension_…` (asserted) | 90°, supinated, wrist +87° → −79° | +0.12 % | +0.10 % | +2.8 ± 1.9 | **fail** |
| Table 5, `ulnar_strain_with_forearm_pronation_…` (asserted) | 90°, wrist −79°, forearm −85° → +76.9° | +0.01 % | +0.01 % | −0.1 ± 0.5 | pass |
| **Table 1, `ulnar_gliding_by_segment_with_wrist_motion_…` (new, asserted)** | 90°, supinated, wrist +87° → −79°; each bead segment's midpoint slide against the humerus, towards the tunnel | — | +0.13, +0.14, +0.15, +0.16, +0.16, +0.17 mm | +1.9, +2.0, +2.6, +2.3, +3.8, +5.4 (SD 1.1, 1.1, 0.8, 1.3, 1.6, 2.9) | **fail**, every segment |
| Table 1, printed | elbow extended, supinated | — | +0.02 to +0.03 mm | +1.4, +0.7, +0.4, +0.9, +0.8, +1.1 | — |
| Table 1, printed | 90°, pronated | — | +0.14 to +0.19 mm | +1.4, +1.7, +1.8, +1.9, +2.9, +4.0 | — |
| Table 2, `ulnar_gliding_by_segment_with_forearm_rotation_…` (new, printed) | 90°, wrist neutral, supination → pronation | — | +0.01 each | +0.3, +0.3, +0.4, +0.4, +0.3, +0.6 | — |

- The gliding test is the like-for-like, segment-by-segment re-test of the wrist series. The beads are laid at 45° with
  the forearm and wrist neutral, as in the methods. Gliding is read as the midpoint's slide along the model's course,
  which the humerus carries over the gauge *(judgement: Mihata's "distance to the plane through the epicondyle's screw,
  less the segment's length change" is that slide)*.
- **Why it fails** *(judgement, as NV3 1.4)*: the forearm's bed below the tunnel is intact and grips at the cadaver
  18.7 N/m (`kleinrensink1995`, embalmed). The wrist's pull dies in the forearm, and the gauge sees a tenth of it.
  Mihata's rising profile (1.9 → 5.4 mm) says the pull reached the elbow in fresh tissue. The next step is R42a 6.1
  item 3: a fresh-tissue bed for the forearm's first 6 cm (`bauknight2024`). That calibration is a data request.

### 1.4 The other regional series (R42a 6.2 T5–T8)

| Test | Before | Now | Measured | Status |
|---|---|---|---|---|
| T5 `novak2012`, 0° → 140°, cadaver bed: 3 cm and 14 cm above the tunnel (asserted) | 7.12, 1.16 mm | **7.78, 1.37 mm** | 7 ± 3, 2 ± 2 | pass |
| Its other prints | at the tunnel ring 9.93 mm; tension at 140° 2.43 N, 0.99 % of the gravity moment | past the roof 0.92 mm; at the groove's entry 9.34 mm; 2.40 N, 0.97 % | about 0 at the epicondyle | printed |
| T6 `nagashima2021`, 2 cm above, 0° → 120° | 6.49 mm | 7.16 mm | 10.5 | printed (abstract) |
| `nagashima2022`, 15 mm gauge 2 cm above, 0° → 125°, ULNT3 | +5.21 % | +5.57 % | +13.2 | printed |
| T7 `wright2001`, at the elbow, 10° → 90° | 5.51 mm (tunnel ring); frictionless 6.96 | **5.09 mm at the groove's entry** (past the roof −2.44); frictionless 6.78 | 5.1 | printed (abstract) |
| T7 at the groove's entry to maximum flexion | — | 0° → 140° 9.34 mm; 45° → 140° 6.99 mm | `aoki2005` 12.4 ± 2.4 (45° → maximum); `mahan2015` 11.6 ± 1.8; `grewal2000` 14 | printed (abstracts; postures differ) |
| T8 `the_epicondyle_olecranon_span_through_flexion` (new) | — | 30.7, 32.5, 35.3, 38.3, 40.6, 41.7 mm at 0, 30, 60, 90, 120, 145°: +36 % | 32.1 ± 4.8 (`munro2024`; 31.85 sexes equal); +45 % (`schuind1995`); stretch from 60° (`james2011`) | printed |
| T9 the nerve stays behind the epicondyle | — | held by construction (no subluxation built) | `yang2013`, `calfee2010` | not a test |
| T10 `saeki2026` median–ulnar distance | — | not run (`NerveState` gives no world positions) | 35.3, 33.6, 33.3 mm | open |
| `dilley2007`, forearm, living | −6.75 mm | −6.78 mm | 0.7 ± 0.2 | printed |
| Frictionless round-1 window (the model's own) | ulnar +2.05 % | +2.06 % | — | **re-pinned**, with a comment |
| `the_motion_step_is_fine_enough` | 3 cm 7.121 mm; gauge 9.49 % (0 → 140°) | 7.785 mm; 10.14 % | — | passes (1° and 0.25° steps equal) |

---

## 2. Waviness (task 3): staged, judged

- **No measured value sizes it.** `novak2012` and Mihata's segment 6 locate a slack region above the epicondyle.
  `patel1998` sees the nerve tortuous in extension. Mihata's strains from slack are chords against the harvested length,
  and they mix waviness with the cadaver's lost in situ tension. No source gives the extra length per millimetre, or the
  stretch taken up before tension (R31a 4.7, R42a 6.1 item 2).
- **Staged:** `bed::Layout::slacken(chain, from, to, extra)` lengthens the slack length of the material between two
  reference arcs by `extra` of its course. `NerveSet::with_waviness` and `NerveSet::slack_between` give the chord strain
  against the wavy slack.
  - Unit test: a wavy half of a line carries nothing at rest and is taken up when stretched.
  - Off in every atlas line. Nothing in `nerves.json` uses it.
- **Sensitivity** (printed in the Mihata test; *judgement: the whole difference in extension read as waviness*): each
  of the six segments' extra length makes its chord strain at 0° Mihata's.
  - The gauge's change rises to 10.20 %, against 6.85 % without it.
  - The six segments stay uniform, and the chord strain from slack at 0° is +0.79 % (the cut nerve relaxes), not
    −4.6 %.
  - So waviness can raise the change, but not shape it, while the gauge is opened. The in situ strain (+8 %, judged
    from rabbit) is the larger unknown.
- **For the lead:** adopt it only with Mihata's per-bead coordinates (the existing request), which would size the slack
  per segment.

---

## 3. The vein room at large flexion (task 4)

### 3.1 The change (`biomech::tissue::coupled::WallChannel`, `biomech_arm::veins::WallReader`)

- The linear room `A = room₀ − (1/L) Σ a₀ n₀ · Δc̄` is the room's first-order change from the shape it was measured
  in. A face that turns, or slides round the channel, moves along its old normal without closing anything. That is
  how NV3's forearm rooms reached −14.4 times the free lumen at 60°.
- `WallChannel::rebased(tissue, kinematics)` measures the channel afresh in the present shape: the room now (not below
  nought), along the faces' present normals and areas. The channel keeps its faces for this.
- `WallReader::rebase(arm, kinematics)` re-bases every wall station. `WallReader::read` reports the room clamped at
  nought: walls that have met leave none.
- Followed in parts with a re-base between them, the room sums the volume the walls sweep part by part. Each part's
  error is second order in its motion.
- The two-way term (`ChannelTerm`) is unchanged within a balance. The re-based channel is what `WallReader::channels`
  hands out next.
- **Test** (`tissue_channel_walls.rs`, `a_rebased_channel_keeps_its_room_through_a_large_turn_of_its_wall`): a closed
  square wall, 10 mm across, still, read in the frame of a link that turns 90° about the channel's axis. Its room
  stays 1 cm².
  - Measured once: −1.000 cm², the closed form `A − 2A(1 − cos θ)`, asserted to 1e-9.
  - Re-based every degree: 0.9726 cm². Every half degree: 0.9863 cm². The error halves with the part.
  - A re-base of a room below nought starts at nought.

**Bounded by measured geometry.** `salihov2022` (full, CC BY-NC-ND, numbers only; 30 unfixed cadaver elbows, 16 F 14 M,
22–65 y) is the only geometry at 90–120°. Its medians move the brachial artery 1.7 mm (5 cm above the joint line) and
1.5 mm (at it) away from the humerus from 0° to 90°. By 120° it comes back 0.8 and 1.0 mm. The cubital fossa's contents
are rearranged, not squeezed out (R42a 4). The sweep prints the brachial veins' move against those numbers (T12). Their
direction and size bound what the walls can do to the room there. No vein was measured at more than one angle, so no
room is asserted against a measurement. The invariant (T11) is that no room is below nought.

### 3.2 The sweep (`measure_the_deep_veins_through_the_curls_angles`)

Settings: `VEIN_ANGLES` now defaults to 60, 90 and 120°, adding `salihov2022`'s two angles to NV3's 60°. Each motion is
followed in the elbow's own parts (1° turns, 0.025 activation changes) with a re-base after each. `VEIN_HALVINGS=6`: a
failing part may be halved six times (the elbow's default is 3; NV3's turn to 110° failed). `RAYON_NUM_THREADS=6`. The
run used the test binary directly, so that cargo's lock did not hold the nerve work, and `/tmp/nv4/sweep.log`.

The results are in section 4.

---

## 4. The sweep's results

**The run took 30,471 s (8.5 h).** It reached 60° and **90°**: NV3's turn from 60° failed. **Turning from 90° to 120°
failed to converge.** The tissue was left 6.0 N out of balance after 400 iterations, at a node near (0.106, 1.055, 0.206)
m: the front of the elbow at the joint's level, the cubital fossa, all ten bodies. **120° is not measured.**
- 12° → 60° at rest: 6,438 s from the start. 48 parts, each re-based. 235 searches, 6,124 iterations (5,421 exact steps
  failed and replaced by positive ones), 6,359 assemblies, 17,775 line-search trials, 1,665 analyses, 11,545
  factorisations.
- 60° → 90°, at rest from the flexed state: reached at 16,270 s. 31 parts, re-based. 200 searches, 10,824 iterations,
  11,024 assemblies, 31,060 line-search trials, 2,344 analyses, 20,680 factorisations.
- The two-way step (the push, the same step): at 60°, 4 searches, 142 iterations, 252 factorisations, 256 line-search
  trials; at 90°, 4, 104, 178 and 171.
- What got the turn to 90° through is not separated: `VEIN_HALVINGS=6` (the run prints no halving), or the stop at
  90° on the way to 110°. The re-base does not enter the one-way solves. The failure at 120° is for the solver owner, as
  NV3's was.

**Rooms (× the free lumen), stations held and the largest holding pressure.** One way. NV3's linear room at 60° is
beside it.

| Vein (wall stations) | NV3 60°, rest | **60°, rest** | **90°, rest** | NV3 60°, flexors 0.30 | **60°, 0.30** | **90°, 0.30** |
|---|---|---|---|---|---|---|
| Brachial, medial (12) | 1.00–1.73; 1; 2.1 mmHg | 1.16–1.68; 0 | 1.38–2.06; 0 | 0.60–2.14; 1; 17.1 | 0.99–2.12; 1; 2.7 | 1.35–2.07; 0 |
| Brachial, lateral (27) | 0.14–2.01; 5; 22.7 | 0.14–2.15; 2; 22.6 | 0.29–4.01; 3; 22.3 | −1.24–3.41; 3; 24.6 | 0.00–3.65; 2; 24.4 | 0.00–5.58; 2; 24.2 |
| Radial, medial (17) | 0.64–1.67; 8; 23.4 | 0.78–1.64; 4; 17.2 | 0.00–1.81; 8; 28.2 | 0.67–1.58; 9; 22.1 | 0.84–1.59; 2; 14.1 | 0.27–1.76; 5; 25.7 |
| Radial, lateral (15) | **−14.38**–5.83; 2; 28.9 | 0.00–4.18; 2; 28.9 | 0.00–5.41; 2; 28.2 | −13.88–7.28; 2; 28.9 | 0.15–4.74; 3; 26.8 | 0.00–6.38; 2; 28.1 |
| Ulnar, lateral (4) | 1.06–1.22; 0 | 1.07–1.22; 0 | 0.92–1.61; 1; 9.1 | 1.05–1.23; 0 | 1.13–1.22; 0 | 1.01–1.59; 0 |
| Ulnar, medial (2) | **−2.22**–3.52; 1; 29.1 | 0.57–3.80; 1; 25.3 | 7.18–7.59; 0 | −1.98–3.38; 1; 29.1 | 0.92–3.97; 1; 9.1 | 6.85–7.62; 0 |

- **T11 holds: no room is below nought** at any state (asserted in the run; the test's failure is the solver's at 120°,
  not the assertion). The rooms of 0.00 are stations whose walls have met: the radial pairs' worst stations (NV3's −14.4
  and −2.2) and the lateral brachial's tightest at 0.30.
- With the re-base, NV3's negative rooms become small or nought, and the held counts change little. They are the same
  walls, measured along their present normals. The held pressures stay capped at the shut lumen (28–29 mmHg: venous
  plus 2.6 mmHg), as before.
- At 90° the radial medial vein has 8 stations held at rest (4 at 60°), up to 28.2 mmHg. The ulnar medial pair opens
  (7.2–7.6 × the free lumen). Flexing closes the radial channels at the front of the elbow, before any muscle works.
  Whether a vein closes there is unmeasured (R42a 4), so these are model readings, not tests.
- Two way against one way, the held stations' rooms differ by +0.02 to +16.8 % at 60° and +1.3 to +71.8 % at 90°. One
  entry at 60° is 0/0 (a shut station: NaN in the print). The push opens the held stations more at 90°, where the walls
  are softer against the vein *(judgement)*. Two way stays staged.

**T12, `salihov2022` (printed).** The brachial veins' move away from the humerus since the settle at 12°, along the
forward direction square to each vein:

| Station | 60° rest | 90° rest | 60° flexors 0.30 | 90° flexors 0.30 | `salihov2022`, the artery |
|---|---|---|---|---|---|
| Lateral vein at site A′ (5 cm above the epicondylar line) | +1.43 mm | **+3.09 mm** | +4.03 mm | +4.97 mm | +1.7 mm from 0° to 90°, 5 cm above the joint line; −0.8 mm by 120° |
| Medial vein at site A′; both at the epicondylar line | +0.00 | +0.00 | +0.00 | +0.00 | +1.5 mm at the joint line |

- The direction agrees: away from the humerus. The size is about twice the artery's median from a later start (12°, not
  0°). The two sites differ by about 1 cm (the epicondylar line against the joint line), and the reading is of veins, not
  the artery *(judgement: like enough for a printed check, not for a test)*.
- The +0.00 rows are stations without a wall. They are carried by no body in the reading (`WallReader::read` moves only
  wall stations), so they cannot report a move. That is a limit of the reading, not a result.
- 120° was not reached, so `salihov2022`'s return (0.6–1.0 mm from 90° to 120°) is not compared.

---

## 5. Data requests (listed in `data-requests.md` 1.NV4, not sent)

- **Authors of `przyklenk2024`:** the groove's depth and its sagittal radius at M1–M4, or the segmented CT surfaces. That
  would give the turn's radius (the model's bone has no groove, so it cannot).
- **Authors of `saeki2026`** (already in 1.R42a): the averaged 3-D ulnar nerve at 0°, 45° and 90° with the flexion axis.
  That would give the nerve's distance behind the axis, the other half of the radius, and T10.
- **Authors of `munro2024`:** each donor's roof length with sex and side, and where the retinaculum attaches on the
  epicondyle and the olecranon. The model's roof edge is the tip-to-tip chord.
- **New measurement:** the ulnar nerve's contact pressure or friction in its groove through flexion, in fresh tissue.
  It would give the grip that makes Mihata's gradient.
- **New measurement (extends R31a 5):** a fresh-frozen calibration of the forearm bed's first 6 cm below the
  epicondyle (`bauknight2024`'s tethers). It is what the wrist gliding test (Table 1) and Table 4 point to.
- **Library:** the `nagashima2021` full text (by hand, already listed) and `aoki2005`'s gauge (already listed).
- `mihata2025` per-bead coordinates (already in 1.R42a): they would size the waviness.

---

## 6. Checks

All at 45 W, after merging `feature/accurate-arm-baseline` at `7a2f491c` (hand H2i; merge `482663fc`, no conflicts;
`nerves_from_annotations.py --check` ok on the merged arm).

- **Workspace tests** (measure profile, `--features biomech/parallel`, `--no-fail-fast`): **1,493 passed, 24 failed,
  124 ignored.**
  - **This lane's failures (2), both like-for-like comparisons with measurement, left failing:**
    - `nerves` `ulnar_strain_with_wrist_extension_at_90_degrees_in_mihata_s_specimens`: 0.10 % against 2.8 ± 1.9 (it
      was 0.12 %, failing, in NV3);
    - `nerves` `ulnar_gliding_by_segment_with_wrist_motion_in_mihata_s_specimens` (new): 0.13–0.17 mm against
      1.9–5.4 mm.
  - **No longer failing:** `ulnar_strain_proximal_to_the_cubital_tunnel_with_elbow_flexion` (6.85 %).
  - **The other 22 are not from this lane.** None reads a nerve or a vein. They are the merged base's, as hand H2i and
    carpus round 5 list them:
    - the wrist and strength comparisons: `atlas_forearm` ×7, `atlas_arm` Frey-Law, `atlas_shoulder` fibre lengths,
      `carpus_round4` ECU;
    - the grasp ×2;
    - the staged hand: `hand_h2` index forces and `hand_h2_grip` ×5;
    - `joint_round20` ×2 (CT windows);
    - `arm_catchup`'s flexed-wrist grip (Q1's exposed miss);
    - `kenoma_desktop` headless `every_lab_renders_as_a_whole_window` (environmental).
- **This lane's own tests pass:**
  - `biomech` `tissue_channel_walls` (the new re-base test, and the term's);
  - the `biomech_arm` nerve library tests 17/17 (new: the segment closest points, the roof station, the wavy stretch)
    and the vein library tests;
  - `nerves` 17 of 19 (the 2 above fail): 2 new printed tests, and the frictionless window re-pinned;
  - `biomech_labs` `arm_nerves` 3/3, its quotes re-measured.
- **Ignored measurement run:** `measure_the_deep_veins_through_the_curls_angles`, 30,471 s. 60° and 90° measured; 90° →
  120° did not converge (section 4).
- **Clippy** (`biomech`, `biomech_arm`, `biomech_labs`, all targets, measure profile): clean, after one fix.
- **rustfmt:** on this lane's files.
- **`arm_builder --check`** and **`--volume --check`:** pass.
- **`arm_volume --check`: FAILS from this lane.** `nerves.json` is regenerated, so the volume's nerve bundles read a
  new ulnar course. They also read the merged base's wrist drift, which the regeneration takes in (the median's carpal
  moment arm 12.34 → 12.31 mm). On the base's `nerves.json`, `arm-surfaces.json` matches and only `volume-report.md`
  differs (an older drift).
  - A scratch build (`--quick`, `/tmp/nv4/vol`) changes 19 labels' volumes, most by under 0.1 %. The largest:
    abductor pollicis brevis 7.232 → 7.008 cm³ (the median's course at the wrist); FDS humeroulnar 57.66 → 57.86; the
    neurovascular bundles 12.72 → 12.75; filler 82.15 → 82.12.
  - **Not regenerated here.** A rebuild changes `arm-surfaces.json`, then `tissue-volume.json`, then every volume body
    that tissue round 21 and the vein runs use. That is a cross-lane step for the lead to schedule.
- **`python3 tools/book/sources.py check`:** 2,465 sources ok.
- **`./book/build.sh`:** built, twice (after the nerve chapter and after the vessels chapter). No KaTeX errors in
  `arm/nerves.html` or `arm/vessels.html`. The only warning is mdbook-katex's version note.
- **`node tools/labcheck/labcheck.mjs`:** 112 laboratories, 0 failed (`nerve-bed` and `vein-tube-law` included).
- **Proofs:** not touched.

---

## 6b. After the final merge (`614c3c59`: carpus round 6's measured pisiform, hands H2m and H2n)

The pisiform's new seat moves the ulnar line's Guyon's canal stations by about 2 mm. `nerves.json` was regenerated on
the merged arm (`--check` ok after). The prints that moved, before → after the merge:

| Reading | Before | After |
|---|---|---|
| Mihata Table 3 (asserted) | 6.85 % | **6.84 %: still passes** |
| Bead gauge; segments | 6.85 % each | 6.84 % each |
| From slack, 0° and 90° | +7.95, +14.80 % | +7.94, +14.77 % |
| Radius 9.2 / 12.6 mm | 6.56 / 8.25 % | 6.54 / 8.23 % |
| Staged waviness | 10.20 % | 10.18 % |
| Table 4, wrist (asserted) | 0.10 % | **0.08 %: fails** |
| Table 1 gliding, 90° supinated (asserted) | 0.13–0.17 mm | **0.10–0.14 mm: fails** |
| Table 1, extended / 90° pronated | 0.02–0.03 / 0.14–0.19 mm | 0.01–0.02 / 0.10–0.13 mm |
| Table 5, forearm (asserted) | +0.01 % | −0.00 %: passes |
| `nagashima2022` | +5.57 % | +5.54 % |
| `wright2001` frictionless at the groove's entry | 6.78 mm | 6.79 mm |
| Ulnar slack length; frictionless whole-line strain | 740 mm; 2.06 % | 738 mm; 2.07 % (the re-pinned window, 2.06 ± 0.01, holds) |
| The largest living moment in the wrist motion (the chapter) | 0.18 % (0.14 % on the base's stale file) | 0.16 % |

Unchanged: the no-slide bound (+21.00 %), `novak2012` (7.78 and 1.37 mm), the groove's entry (9.34 and 5.09 mm),
`nagashima2021` (7.16 mm), the roof span. `nerves` is 17 of 19 again (the same two wrist tests failing), and
`biomech_labs` `arm_nerves` is 3/3 with the chapter re-measured. The chapters (`arm/nerves.md`, `arm/limits.md`,
`accuracy/disagreements.md`, `accuracy/evidence.md`) quote the merged values. The workspace count of section 6 was taken
before this merge. The upstream lanes changed no nerve or vein code, so a full re-run was not repeated: the nerve and lab
tests that read the changed file were.

## 7. For the lead

1. **Mihata passes, near the band's edge, on an unmeasured radius.** 6.85 % against the band's 6.7. Over the bone's
   plausible radii (9.2–12.6 mm) it runs from 6.56 to 8.25 %. Should the turn's radius be a test input until
   `saeki2026`'s or `przyklenk2024`'s geometry arrives? The radius was not tuned.
2. **The gradient and the wrist need a grip, not a path.** The opened gauge cannot make a gradient. The wrist's pull
   dies in the forearm's cadaver bed. Two unmeasured things decide both: a groove contact grip and a fresh forearm bed.
   They are listed as data requests, not built.
3. **The model's humerus has no retrocondylar groove** (flat or convex at M1–M4 against 168–97°). It is for the
   bone-replacement work (*research beats the atlas*).
4. **The tunnel station's meaning changed.** Its slide is now past the moving roof. Bone-referenced comparisons read the
   groove's entry instead (`wright2001` 5.09 against 5.1 mm).
5. **The volume's nerve bundles** read the ulnar course, which now bends at the groove's entry.
   `arm_volume --check` fails. A rebuild (19 labels change, abductor pollicis brevis by 3 %, mostly from the base's wrist
   drift the regenerated file takes in) cascades into `tissue-volume.json` and the volume bodies. Should it be scheduled
   with tissue round 21?
6. **The two-way load in the curl** stays as NV3 section 4 wrote it, for the tissue owner (round 21).

## Sources

No new registry entry. Ids used:
- nerves: `przyklenk2024`, `munro2024`, `mihata2025`, `novak2012`, `nagashima2021`, `nagashima2022`, `toby1998`,
  `grewal2000`, `mahan2015`, `aoki2005`, `wright2001`, `schuind1995`, `james2011`, `patel1998`, `bauknight2024`,
  `kleinrensink1995`, `kwan1992`, `fisse2021`, `patra2026`, `odriscoll1991`, `calfee2010`, `yang2013`, `saeki2026`,
  `dilley2007`;
- veins: `salihov2022`.

The owner's rule of 2026-11-29 (sexes weighted equally) is applied to `munro2024`'s roof length: (34.1 + 29.6)/2 =
31.85 mm *(derived)*, against its pooled 32.1 mm.
