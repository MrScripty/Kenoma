# Tissue round 18, volume side: the vessels displace the muscles; where the volume curl loses its moment

Lane T helper, 2026-11-19. Two tasks of tissue round 18 (tasks 3 and 4), for the lead to fold into
`reports/tissue-round18.md`. Every number is measured by a run named here, cited by registry id, or marked
**(judgement)**. No 2 kg curl was run.

**Words used here.** A *bundle* is a vessel or nerve trunk with its sheath of loose tissue. A *tube* is the
space within a bundle's radius plus its 0.5 mm sheath of its centreline. The *budget* is the intermuscular
filler's measured share of each section inside the deep fascia (6.2 %, `gallagher2014`, R14f 1.3, which
already counts the bundles). A *share group* is a `[[share]]` of `volume-rules.toml`: its members grow (or,
in an `atlas` group, give up voxels) toward their measured share. The *pull ratio* is a body's pull on its
insertion over its line muscle's in the same state; the *lever* is the body's moment from its bindings over
its pull.

---

## 1. Task 3: the vessels displace the muscles the atlas draws over them

### 1.1 What was built

- **A toggle on the around-bundles rule**, `[gap.displace]` of `[[gap]] neurovascular_bundles`
  (`arm_volume::rules::DisplaceRule`; `bundles = "vessels"`, `"all"` or `"none"`). Every muscle voxel inside a
  chosen bundle's tube becomes the bundles' filler, where the bundle's centreline runs inside the deep fascia's
  envelope, in the rule's levels (0.20–0.92 and 1.12–2.5; an optional `levels` widens them). The rule's
  voxels count toward the budget of their section (`grow::Space::reserved`), as tissue round 17's empty-space
  voxels do.
  - Code: `bundles::which` (each voxel's bundle), `bundles::runs` (the stretches of a centreline inside the
    fascia), `bundles::displacing` (the chosen bundles), `bundles::displace` (the relabelling), called from
    `label::build` before the gap rules.
  - **Off**: delete the `[gap.displace]` table or set `bundles = "none"`; the volume is then tissue round 17's,
    voxel for voxel (measured: the `none` build's labels table and growth table equal the round-17 committed
    report's).
- **Tendons stay.** A voxel the tendon rule makes tendon keeps its label (`keep_tendons = true`): a tendon
  keeps its course to its bone **(judgement)**. 1.28 cm³ of tendon lies inside vessel tubes (radial artery in
  the pronator teres and brachioradialis tendons, 0.39 and 0.21 cm³).
- **Which bundles.** The vessels only. R18b (section 2.1) and `reports/vessels-geometry-interim.md` (section 3)
  checked the atlas vessels against measurement: the brachial artery's diameters and the bifurcation level
  (31.3 mm below the epicondyles against 35.2 ± 9.4 mm, `haladaj2018`) are within the measured ranges; the
  radial and ulnar arteries are about one standard deviation small; the deep brachial artery (3.42 against
  2.86 ± 0.5 mm, `vandepol2016`) and the single medial brachial vein (one 5.3 mm tube for a pair of about
  2.8 mm) are too large. Nothing checks where the atlas's muscle surfaces run over them. So where the two
  conflict, the vessel wins (the owner's rule).
  - **The basilic vein does not displace** (`displaces = false` on its bundle). With it, the vein took
    1.32 cm³ of flexor carpi ulnaris and 0.67 cm³ of the medial head of triceps (measured, scratch build). The
    vein is subcutaneous below its hiatus at mid-arm and in the whole forearm (R18b 1.2; the hiatus level is not
    measured), so there the atlas has drawn the vein, not the muscle, out of place **(judgement)**. It keeps
    only empty space, as before.
  - **The nerves do not displace.** R18a's paths are coarse (the ulnar and musculocutaneous nerves one straight
    segment each, not snapped to the artery: R18a 2.4 is not applied, tissue round 17 section 3.2). A coarse
    path through a muscle would carve a channel where no nerve runs **(judgement)**. They keep only empty space,
    as in tissue round 17. `bundles = "all"` would let them displace once R18a's corrected paths are built.
- **The share growth gives the volume back.** In an `atlas` group (the elbow group, measured as shares of the
  upper-limb muscle volume, `holzbaur2007vol`) the group's total now leaves out the displaced voxels (the atlas
  drew muscle over its own vessel there; the measured shares are of muscle). In a `space` group (the forearm,
  measured volumes) a member's target keeps the voxels it lost, so it grows them back where there is room.
- **Unit test** `bundles::tests::a_vessel_displaces_muscle_but_not_tendon_bone_or_its_stretch_outside`: a
  vessel and a nerve on the same path through a muscle beside a bone; with `vessels` exactly the muscle voxels
  of the vessel's tube inside the fascia's stretch change, the tendon voxel, the bone, the gap and the stretch
  outside do not; with `none` nothing is chosen.
- **Report** (`volume-report.md`): a table of the voxels each vessel took from each muscle, and a bundles
  column and a filler-plus-bundles share in the per-section table.

### 1.2 What it does (measured: `arm_volume`, committed build, against tissue round 17's committed report)

**Reserved for the bundles.** Before: 5.94 cm³ (empty space only). After: **18.82 cm³**, of which 5.93 cm³ is
empty space and **12.88 cm³ was muscle** (plus 1.28 cm³ of tendon left as tendon inside the tubes). Of tissue
round 17's estimate of about 58 cm³ in the tubes, the rest is outside the fascia (most of the basilic vein's
course), in the basilic vein's tube where it does not displace (2.0 cm³ of muscle), in the elbow's levels
0.92–1.12 (fat already), in the nerves' tubes, or where the tubes overlap each other **(not split further)**. Widening the levels to the elbow (scratch build,
`levels = [[0.20, 2.5]]`) adds 0.42 cm³ (pronator teres under the brachial artery and vein): not adopted, as
the elbow's levels hold fat by their own rule **(judgement)**.

**Which muscles lost voxels to which vessels (cm³; ≥ 0.05):**

| Vessel | Muscle | Displaced | Tendon left |
|---|---|---|---|
| medial brachial vein | biceps short | **4.21** | 0.00 |
| brachial artery | biceps short | 1.42 | 0.00 |
| brachial artery | brachialis | 1.10 | 0.00 |
| brachial artery | coracobrachialis | 0.17 | 0.00 |
| deep brachial artery | triceps medial | 0.72 | 0.10 |
| ulnar vein | FDS humero-ulnar | 1.27 | 0.04 |
| ulnar artery | FDP | 0.93 | 0.06 |
| ulnar artery | FDS humero-ulnar | 0.70 | 0.09 |
| anterior interosseous artery | FDP | 0.62 | 0.00 |
| radial artery | pronator teres | 0.53 | 0.39 |
| radial vein | pronator teres ulnar head | 0.38 | 0.04 |
| radial vein | FDS radial head | 0.15 | 0.05 |
| radial artery | brachioradialis | 0.11 | 0.21 |
| ulnar vein | FDP | 0.17 | 0.00 |

The largest, the medial brachial vein in the short head of biceps, is the atlas's single 5.3 mm tube for a pair
of veins of about 2.8 mm each (R18b 1.2, a lead only): its area is about 1.8 times the pair's **(our
arithmetic)**, so part of this 4.21 cm³ is the vein's own oversize, kept as the atlas has it
(`vessels-geometry-interim.md` section 7).

**Muscle volumes** (final voxels, cm³, round 17 → round 18) and the share growth's final ÷ target:

| Muscle | Round 17 | Round 18 | Share group: final ÷ target (round 17 → 18) |
|---|---|---|---|
| biceps long + short | 68.24 + 58.99 | 67.66 + 56.66 | elbow: 1.01 → 1.00 (target 125.8 → 124.2) |
| brachialis | 128.24 | 126.61 | elbow: 1.00 → 1.00 (target 128.1 → 126.4) |
| brachioradialis | 59.07 | 57.21 | elbow: 1.05 → 1.03 (target 56.2 → 55.4) |
| pronator teres (humeral + ulnar) | 25.80 + 7.93 | 25.78 + 7.51 | elbow: 1.00 → 1.00 (target 33.7 → 33.3) |
| triceps (three heads, tendon) | 318.6 | 317.9 | kept as drawn (deep brachial artery: −0.72) |
| ECRL | 31.32 | 31.69 | forearm: 0.81 → 0.82 |
| FDP | 65.06 | 64.54 | forearm: 0.69 → 0.68 |
| FPL | 9.23 | 9.69 | forearm: 0.52 → 0.55 |
| FCR; PQ | 27.10; 9.59 | 27.00; 9.59 | forearm: 0.75 → 0.75; 0.83 → 0.83 |
| coracobrachialis (no share) | 21.27 | 21.11 | — |

Every other forearm member is within 0.02 of its round-17 final ÷ target. The elbow group's targets fall by its
shares of the displaced 7.4 cm³ and every member reaches its target again; the forearm members already short
of theirs (ECRL, FDP, FPL, FCR, PQ: no room to grow, as in round 17) stay as short. The bodies the solver
reads (`tissue-volume-report.md`): biceps long 70.6 → 70.1, short 61.4 → 59.2, brachialis 133.1 → 131.0,
brachioradialis 61.5 → 59.5, pronator teres 27.0 → 27.0, ECRL 33.1 → 33.4, triceps medial 65.8 → 65.2 cm³.

**The budget holds.** Per section (every 10th layer of the report), filler plus bundles is at most 6.2 % in
every section where the gap allows it, as before. Where the atlas's gap is already smaller than the budget (the
upper arm at levels 0.34–0.76, z 1114–1224 mm) the share rises toward the budget and stops below it: for
example z 1164.5 mm 3.9 → 5.4 %, z 1124.5 mm 3.7 → 5.3 %, z 1114.5 mm 4.6 → 6.2 %. In the forearm the bundles'
part of the 6.2 % grows (z 963.5 mm: 0.15 → 0.66 cm² of 35.7 cm²) and the free filler shrinks by as much. The
one section over the budget, z 813.5 mm (14.7 %), was over it before (the gap no muscle can reach) and is
unchanged. Filler in all: 96.91 → 102.92 cm³ (bundles 18.82, intermuscular 84.10).

**Checks:** `cargo test -p arm_volume` (16 unit tests and the 2 committed-volume tests: surfaces closed and
shared) pass; `arm_volume --check` and `arm_builder --volume --check` pass on the committed files.

**Is it on?** **Yes**, in the committed rules: the volume's checks pass, every share member keeps its measured
share through the growth (the elbow group at 1.00, the forearm as before), and the budget holds. The
simulation's default (the atlas surfaces) does not read the volume, so no default run changes. Its effect on
the bodies the volume curl reads is in section 2.2 (one measurement: the brachialis's moment at the curl's
state rises from 3.12 to 4.39 N·m). No volume curl was run.

---

## 2. Task 4: where the volume curl loses its moment

Tissue round 17's volume curl stopped at 79.8° with the tissue giving 4.9 N·m where the controller's line
muscles would give 35.7 N·m. Everything in this section is on **tissue round 17's volume** (its
`tissue-volume.json`, kept for these runs as the untracked variant `KENOMA_VARIANT=r17volume`), except the
one row marked "round 18 volume". All on 8 mm cubes, the bones as obstacles, the measure profile.

### 2.1 Each body alone, fully active (`measure_where_each_body_loses_force_and_moment`)

`TISSUE_MUSCLES=biceps_long,brachialis,brachioradialis,pronator_teres,extensor_carpi_radialis_longus
TISSUE_ANGLES=60,80,90`, with and without `TISSUE_PATH=surfaces=volume` (4 and 12 min). Biceps short cannot
be measured alone (it ends on the long head). Moment = bindings + contact with bone (N·m); line = the body's
line muscle in the same state.

| Body | Surfaces | Pull ratio 60 / 80 / 90° | Lever (mm) at 80° (line) | Moment 60 / 80 / 90° | of it, contact with bone, at 80° | Line moment 60 / 80 / 90° |
|---|---|---|---|---|---|---|
| biceps long | atlas | 0.77 / 0.81 / 0.90 | 38.1 (47.9) | 8.88 / 7.84 / 6.61 | 0.00 | 13.63 / 12.22 / 9.63 |
| | volume | 0.82 / 0.87 / 1.01 | 33.1 (47.9) | 8.06 / 7.35 / 6.38 | 0.00 | 13.57 / 12.17 / 9.59 |
| **brachialis** | atlas | 0.70 / 0.59 / 0.56 | 24.9 (25.2) | 12.29 / 12.63 / 12.05 | 0.00 | 17.87 / 21.73 / 22.15 |
| | **volume** | **0.27 / 0.18 / 0.14** | 24.1 (25.2) | **4.95 / 3.86 / 3.07** | 0.00 | 18.56 / 22.57 / 23.00 |
| brachioradialis | atlas | 1.14 / 0.86 / 0.79 | 46.8 (66.1) | 6.51 / 7.49 / 7.66 | 0.00 | 7.95 / 12.29 / 13.92 |
| | volume | 1.05 / 0.86 / 0.80 | 44.2 (66.1) | 5.94 / 7.56 / 7.91 | −0.20 | 8.71 / 13.46 / 15.25 |
| pronator teres | atlas | 0.54 / 0.57 / 0.60 | 8.8 (15.4) | −0.29 / −1.49 / −1.72 | −2.91 | 4.24 / 4.35 / 4.04 |
| | volume | 0.57 / 0.58 / 0.66 | 16.3 (15.4) | −0.52 / −2.31 / −3.31 | −5.30 | 4.78 / 4.91 / 4.56 |
| ECRL | atlas | 0.49 / 0.48 / 0.51 | −12.0 (25.2) | −0.47 / −0.42 / −0.33 | +0.65 | 3.34 / 4.65 / 4.94 |
| | volume | 0.56 / 0.57 / 0.60 | −35.3 (25.2) | −1.01 / −1.09 / −1.07 | +3.79 | 4.37 / 6.09 / 6.46 |

- **The volume's brachialis is the body that fails**: its pull is 0.14–0.27 of its line muscle's (atlas body
  0.56–0.70) with the right lever (24.1 against 25.2 mm), so at 80° it turns the elbow with 3.86 N·m where the
  atlas body gives 12.63 and its line 22.57. Its pull hardly grows with activation: 90 N at 0.47, 129 N at
  0.75, 153 N at 0.94, 160 N at 1.0 (the runs below and above).
- Biceps long and brachioradialis are as on the atlas (within 0.9 N·m).
- Pronator teres (at twice the atlas's size) and ECRL turn the elbow the wrong way on both surfaces, more on
  the volume: their contact with the forearm bones gives −5.30 and +3.79 N·m and their bindings +2.99 and
  −4.88 N·m at 80°; net −2.31 and −1.09 N·m against +4.91 and +6.09 for their lines. At the curl's
  activations (0.10–0.19) each falls short of its line by about 1 N·m (section 2.2).

**Why the brachialis's pull is lost** (`measure_how_a_body_turns_the_elbow`, brachialis, 80°, fully active,
`KENOMA_VARIANT=r17volume` and the atlas; this test now reads the variant's or `TISSUE_PATH`'s tissue, its
default unchanged):

| | Atlas body | Volume body |
|---|---|---|
| Insertion pull; lever; moment | 508.0 N; 24.7 mm; 12.56 N·m | **158.6 N**; 24.2 mm; 3.84 N·m |
| Bound origin: nodes; extent up the humerus | 153; 76.8–184.5 mm | 222; 73.8–195.8 mm |
| Origin pull summed over its nodes; its resultant | 3,967 N; 522 N | **8,304 N; 178 N** |
| Belly length; where the belly ends (of 58 stations) | 106 mm; between stations 9 and 12 | 140 mm; between stations 24 and 27 |
| Tension carried across the belly's stations (every third) | 534, 538, 440, 860 N, then 233–508 N in the tendon | 302, 189, 399, **88**, 159, 159, 159, 159 N, then 159 N in the tendon |
| Cubes with fibres beyond 1.2 of optimal length | 12.7 % of the volume | **30.9 %**, at 46.7° to the line path, 7.7 mm from a bound origin node |

The volume body's fibres pull mostly on its own fleshy origin: the forces on the bound origin nodes sum to
8.3 kN and cancel to 178 N, and less than 160 N crosses the distal half of the belly to the ulna. Nearly a third
of it is stretched beyond 1.2 of optimal length, obliquely, next to the origin. This is the body tissue
round 16 found (139 mm long, fibres longer than the measured 86 mm, `holzbaur2005`); the volume grows it to its
measured share (`holzbaur2007vol`) into the biceps's deep half, and the builder binds its whole deep surface to
the humerus.

### 2.2 The flexors together at about 80° (`measure_the_flexors_together_at_the_front_of_the_elbow`, new)

The round-17 curl's activations are not recorded (its run log was not kept). The new ignored test takes the
committed atlas curl's (`models/arm/recordings/elbow-curl.kenrun`, the first frame at or past 80°: t 0.800 s,
80.8°): biceps long 0.299, short 0.228, brachialis 0.470, brachioradialis 0.229, pronator teres 0.101, ECRL
0.118; and the same times 1.6 (`TISSUE_SCALE=1.6`), at which the six line muscles give 35.4 N·m on the round-17
volume, the failed curl's line estimate (35.7 N·m). Moments in N·m (bindings + contact with bone, each body's
own link forces through the skeleton's Jacobian; they add to the tissue's joint force); line = the six line
muscles in the same state (biceps short's line counted with biceps; its body pulls through the long head).

At the atlas curl's activations (×1; line 22.85 N·m on the round-17 volume, 21.60 on the atlas):

| Body | Line (volume; atlas) | Atlas, no pairs | Atlas, pairs | Volume, no pairs | **Volume, pairs** | Volume, pairs but not biceps–brachialis |
|---|---|---|---|---|---|---|
| biceps (both heads) | 7.11; 6.82 | 3.78 | 3.60 | 3.57 | **0.63** | 2.83 |
| brachialis | 10.81; 10.41 | 6.25 | 5.39 | 2.16 | **1.38** | 0.28 |
| brachioradialis | 3.50; 3.20 | 2.27 | 2.39 | 2.31 | 1.66 | 1.70 |
| pronator teres | 0.59; 0.52 | −0.33 | +0.05 | −0.59 | +0.88 | +0.83 |
| ECRL | 0.84; 0.65 | −0.09 | −0.35 | −0.23 | −0.20 | −0.19 |
| **all six** | 22.85; 21.60 | 11.89 | 11.08 | 7.23 | **4.35** | 5.45 |
| run time | | 88 s | 467 s | 115 s | 2,106 s | 1,129 s |

At the failed curl's line estimate (×1.6; line 35.36 N·m on the round-17 volume, 33.43 on the atlas, 34.73 on
round 18's volume):

| Body | Line (volume; atlas) | Atlas, no pairs | Atlas, pairs | Volume, no pairs | **Volume, pairs** | Round 18 volume, no pairs |
|---|---|---|---|---|---|---|
| biceps (both heads) | 10.87; 10.44 | 5.64 | 5.37 | 5.38 | did not balance | 5.69 |
| brachialis | 17.08; 16.44 | 9.61 | 8.73 | 3.12 | — | 4.39 |
| brachioradialis | 5.26; 4.81 | 3.30 | 3.42 | 3.34 | — | 3.09 |
| pronator teres | 0.88; 0.78 | −0.42 | +0.05 | −0.67 | — | −0.67 |
| ECRL | 1.26; 0.97 | −0.12 | −0.44 | −0.30 | — | −0.30 |
| **all six** | 35.36; 33.43 | 18.00 | 17.14 | 10.87 | **FAILED** | 12.20 |
| run time | | 2 min | 572 s | 3 min | stopped at 4,934 s | 3 min |

Also measured: the round-17 volume without pairs at ×2 (line 43.58 N·m): 13.05 N·m, brachialis 3.69 against
its line's 21.25.

**Contact pairs** (force of the first body on the second, N), at ×1:

| Pair | Atlas | Round-17 volume |
|---|---|---|
| biceps long on brachialis | 15.4 | **90.5** (deepest 0.71 mm, 90 points) |
| biceps long ↔ short | 2.8 / 4.5 | 31.6 / 14.2 |
| pronator teres on biceps long | 6.4 | 31.3 |
| brachialis on pronator teres; back | 56.1; 19.8 | 11.8; 34.7 |
| brachialis on brachioradialis | 25.7 | 19.7 |

Moment of the other bodies' pressure on each body about the elbow's axis, at ×1 (N·m): atlas biceps long −3.10,
brachialis +2.30, brachioradialis +1.15, pronator teres +0.57; volume **biceps long −7.88, brachialis +6.01**,
pronator teres +2.37.

**Leaving the biceps–brachialis pairs out** (`TISSUE_DROP=biceps_long+brachialis,biceps_short+brachialis`, ×1)
gives the biceps its moment back (0.63 → 2.83 N·m) but not the arm's: the brachialis, no longer held back by
the biceps, bulges forward onto pronator teres (77.1 N on it; the other bodies' pressure on the brachialis
−1.95 N·m) and its lever falls to 8.0 mm (0.28 N·m). The loss moves between the pairs of the front of the
elbow; it is not one pair's.

### 2.3 Diagnosis

At the atlas curl's activations the six flexors on the round-17 volume give **4.35 N·m with their pairs**, near
the failed curl's 4.9 N·m (nine bodies, with triceps), against 22.85 N·m for their lines. Split (measured, ×1):

| Where | Loss (N·m) | Evidence |
|---|---|---|
| **The brachialis body itself** | **8.65** against its line; **4.09** more than the atlas body (of the 4.66 by which the volume's six fall short of the atlas's, without pairs) | alone at 80° fully active: pull ratio 0.18 (atlas 0.59), lever right (24.1 mm); its pull saturates near 160 N at any activation; its fibres pull on its own fleshy origin (8.3 kN on the bound nodes, 178 N resultant) and 31 % of its volume is stretched beyond 1.2 of optimal length next to the origin |
| **The pairs at the front of the elbow** | **2.88** (atlas 0.81) | biceps long pressed on the brachialis with 90.5 N (atlas 15.4 N); the biceps's pull 108.5 → 30.8 N and lever 32.9 → 20.4 mm (−2.94 N·m); brachialis −0.78, brachioradialis −0.65, pronator teres +1.47 |
| the other bodies against their lines | biceps 3.54, brachioradialis 1.19, pronator teres 1.18, ECRL 1.07 (no pairs) | as on the atlas (3.04, 0.93, 0.85, 0.74): the bodies' levers shorter than their lines' (biceps 33 against 48 mm, brachioradialis 44 against 66 mm), and pronator teres and ECRL turning the elbow the wrong way through their contact with the forearm bones |

At the failed curl's line estimate (×1.6) the same order holds without pairs: the brachialis gives 3.12 N·m
against 9.61 for the atlas body and 17.08 for its line, 6.49 of the 7.13 N·m by which the volume's six fall
short of the atlas's. **With their pairs at ×1.6 the volume's six bodies did not balance**: held at 80° after the
ramp, the search left 0.26 N unbalanced after 400 iterations and three halvings of the step (stopped at
4,934 s; the atlas's six balanced in 572 s). That is the failed curl's state, and the curl slowed and shook
there too; the measurement fails the same way, so this run gives no moments.

**Diagnosis.** The volume curl loses its moment first in **the volume's brachialis** (55 and 57 % of the six
bodies' shortfall against their lines at ×1 and ×1.6, and 88 and 91 % of their shortfall against the atlas
bodies), and second in **the biceps–brachialis interface** (about 3 N·m at the curl's activations, three and a
half times the atlas's pair loss). Pronator teres at twice the atlas's size is not the loss at the curl's
activations (−0.6 N·m without pairs, +0.9 with them); fully active it would be (−2.3 N·m at 80°, its bone
contact −5.3 N·m).

**What would fix it (judgement).**
1. **The brachialis body, in the builder, not the volume rules.** The volume gives it its measured share
   (`holzbaur2007vol`) by growing it into the biceps's deep half, which makes it 140 mm long against the atlas's
   106 mm and leaves its deep surface bound to the humerus over 222 nodes. R13a's anatomy (two heads: a
   superficial head on a round tendon to the ulnar tuberosity, a deep head fanning to the coronoid; the origin
   firmly adherent in the deep head and loosely in the superficial, `gray1918`; fibres 86 mm, `holzbaur2005`)
   would let the superficial part carry its force to the ulna instead of to its own origin. That is tissue
   round 16's open step for this muscle, and it would also loosen the biceps–brachialis interface: a loosely
   held superficial head moves with the biceps instead of pushing its pressure into the humerus.
2. **No volume-rule change is built.** The one candidate in the volume's rules, keeping a muscle that takes
   voxels from a share partner within the levels of its own atlas belly (as the growth into the gap already
   does), would hold the brachialis near the atlas's length, but no measured brachialis length is in the
   registry to set it, and the measured largest section (8.3 cm², `kobayashi2026`) is already below the
   volume's (9.09 cm² in round 17, 9.06 now), so a shorter body at the same volume would move that further
   off. It needs a measurement first.
3. **Retry the volume curl only after item 1.** Task 3's rebuild alone moves the brachialis at ×1.6 from 3.12
   to 4.39 N·m and the six from 10.87 to 12.20 N·m (no pairs): better, not enough.

---

## 3. Runs, checks and toggles

| Run | Settings | Time |
|---|---|---|
| bodies alone, atlas and round-17 volume | `measure_where_each_body_loses_force_and_moment`, five bodies, 60/80/90° | 4 and 12 min |
| brachialis turning, atlas and round-17 volume | `measure_how_a_body_turns_the_elbow`, 80°, activation 1.0 | 1–2 min each |
| flexors together | `measure_the_flexors_together_at_the_front_of_the_elbow`: atlas and round-17 volume at ×1 and ×1.6, with and without pairs (the volume with pairs at ×1.6 did not balance); round-17 volume at ×2 without pairs and at ×1 without the biceps–brachialis pairs; round-18 volume at ×1.6 without pairs | 1.5–35 min each; the failed one 82 min |
| volume builds | `arm_volume --quick --out` (scratch): `none`; vessels with and without the basilic vein; with the elbow's levels; then the committed `arm_volume` and `arm_builder -- --volume` | 1.5 min each |

- `cargo test -p arm_volume`: 16 unit tests (one new) and the 2 integration tests pass.
- `arm_volume --check` and `arm_builder --volume --check`: pass on the committed files.
- `cargo clippy -p arm_volume -p arm_builder -p biomech_arm --all-targets`: clean; rustfmt on the changed files.
- New: `bundles::tests::a_vessel_displaces_muscle_but_not_tendon_bone_or_its_stretch_outside`; the ignored
  measurement `measure_the_flexors_together_at_the_front_of_the_elbow` (`TISSUE_MUSCLES`, `TISSUE_ANGLES`,
  `TISSUE_ACTIVATIONS`, `TISSUE_SCALE`, `TISSUE_PAIRS=none`, `TISSUE_DROP=a+b,...`). Changed:
  `measure_how_a_body_turns_the_elbow` reads `common::variant::tissue()` (the variant's or `TISSUE_PATH`'s
  tissue; the committed atlas tissue by default, as before).
- The round-17 volume used here (`models/arm/variants/r17volume/`) is git-ignored and was deleted after the
  runs; `git show 556b43eb:models/arm/tissue-volume.json` restores it.

| Toggle | Committed | Off |
|---|---|---|
| `[gap.displace]` of `neurovascular_bundles` | `bundles = "vessels"` | `bundles = "none"`, or no table: tissue round 17's volume, voxel for voxel |
| a bundle's `displaces` | `false` on the basilic vein | omit it (true) |
| `[gap.displace] levels` | the rule's own levels | `[[0.20, 2.5]]` adds the elbow's levels (+0.42 cm³) |

## 4. For the owner

1. **The vessels now displace the muscles** in the committed volume rules (12.88 cm³ of muscle; the budget and
   the measured shares hold). Keep it on? My reading: yes; it is the volume's anatomy, and no default run
   reads the volume.
2. **The basilic vein is left out** of the displacement, because its subfascial stretch is not measured and
   the atlas draws it through flexor carpi ulnaris. A measured level for its hiatus would let it in above it.
3. **The medial brachial vein** is one 5.3 mm tube for a pair of veins (about 1.8 times their area) and takes
   4.21 cm³ of the biceps's short head. Splitting it into the measured pair needs their spacing and size,
   which are unmeasured (R18b 1.2).
4. **The volume curl should not be retried yet.** Its moment is lost mainly in the volume's brachialis body and
   secondly in the biceps–brachialis interface (section 2.3); both point to R13a's two-headed brachialis in
   the builder.
5. The nerves will displace muscle once R18a's corrected paths are built (`bundles = "all"`).
