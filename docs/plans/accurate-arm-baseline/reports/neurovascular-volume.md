# Neurovascular lane: the veins' channels in the volume (vessels round 4) and the nerve lines in the filler (nerves round 3)

Lane NV, 2026-11-28. Base `main` at `66e76ca0`, fast-forwarded to `feature/accurate-arm-baseline` at `af85a62f`
(tissue round 19, F0, merged). One helper agent (branch `worktree-agent-ac39e4ede74e8479e`, merged) did the
nerve line-model items of section 3. It did not fork.

**Words used here.**
- *Channel*: the space the labelled volume keeps for a deep vein: the vein's station radius plus the bundles' 0.5 mm
  sheath of loose tissue.
- *Wall*: the faces of a tissue body that border a channel.
- *Room*: a channel's cross-section now: its built area plus the area its walls have moved out by.
- *Free lumen*: the vein's tube-law lumen at its venous pressure with only the interstitial pressure (0 mmHg)
  outside.
- *Held*: a vein whose walls have closed below its free lumen. The walls then hold it at the room's area, with the
  pressure the tube law needs for that (`biomech::vessel::channel::holding_pressure`).
- *Bed ground*: what a nerve's bed grips against. Until now it was the bone-carried stations; now, where there is
  tissue, it is the tissue round the nerve.

Values marked *measured* are printed by this round's runs (logs `/tmp/nv-*.log`, not committed). *(judgement)*
marks a reading no measurement decides. Registry ids are in `reference/sources/`.

---

## Summary

1. **The deep veins have their own volume label, `vein_channel`.**
   - The six venae comitantes are split from `neurovascular_bundles` into the new label, listed after it so the
     arteries keep the voxels where the atlas draws a vein through them.
   - Volume: 5.90 cm³ of channels; the bundles keep 12.7 cm³ (was 17.6 cm³ for both together).
   - `arm_builder --volume` writes each body's wall triangles, by vein station, into `tissue-volume.json`
     (`channel_walls`). There are 94 walls on five bodies (brachialis 712 triangles, pronator teres 266, biceps
     short head 108, ECRL 42, brachioradialis 8). 77 of the 266 stations have a wall; the rest lie where the model
     has no body (most of the forearm).
2. **What a vein reads is the pressure of the walls on it, not the tissue's stress.**
   - The normal traction recovered at the walls themselves, `−n·σ·n`, is still −620 to +470 mmHg on single faces
     at rest (8 mm lattice). A free surface must carry nothing, so this is recovery error.
   - A channel's wall is a free surface. It presses on the vein only once it closes below the vein's free lumen.
     A station therefore reads the interstitial pressure while its channel has room. Once the walls close, it reads
     the pressure that holds the vein at the room's area.
3. **One-way validation passes. `veins=channels` is now the default.**
   - Resting lumen: the brachial pair at `shima1992`'s site A′ is **2.82 mm** across (2.7 ± 0.75).
   - Hanging the arm: the area rises **+30.9 %** (27.2–41.8 %, `cappelletti2022`).
   - With the flexors at 0.30, the walls close on 3 brachial stations, to 0.83–0.90 of the free lumen, holding them
     at up to 10.3 mmHg. The brachial pair's volume changes by under 0.6 %. The intramuscular-pressure lead
     (`vedsted2006`, 30–42 mmHg, abstract) is not met (section 2.4).
4. **The two-way load is built, minimal and additive, and off.** See section 2.5.
   - In `crates/biomech/src/tissue/coupled.rs` (owned by solver P20) it adds 12 lines: one field, one term list
     and one loop.
   - The term itself is in a new file, `coupled/node_loads.rs`: `CoupledTissue::set_node_loads` sets a dead load
     per node, held through each balance.
   - `WallReader::wall_loads` turns the held pressures into loads.
   - At rest it changes nothing (no vein is held). The 0.30 result is in section 2.5. It stays staged
     (`veins=two-way`) and runs in static states only.
5. **The nerve lines are the volume's nerve bundles.**
   - They replace R18a's coarse trunks: `NerveSet::reference_course`, the lines' courses in the reference pose,
     round their held cylinders.
   - The posterior interosseous and superficial radial lines are added.
   - The space they keep is 7.24 cm³ (was 6.27). `nerve-paths.json` and its generator are removed.
6. **Nerves (the helper's work, section 3).**
   - The living bed's ground moves with the tissue on the recorded curl. Excursions change by at most 0.25 mm.
   - `mihata2025` like for like (cut at the cords, shoulder 60°, cadaver bed): **+7.03 %** against 9.3 ± 2.6,
     **pass**. This replaces round 2's shoulder-at-rest assertion.
   - The opened-bed mechanism for dissected specimens is built. The Wright series stay printed references, because
     the full texts are not in hand.
   - Not built, because the measurements are missing: the plexus's own bed and slack, and the living ulnar
     nerve's waviness.
7. **The 2 kg curl, tests and cost:** section 4.

---

## 1. The volume

### 1.1 The channels (`models/arm/volume/volume-rules.toml`, `crates/arm_volume`)

- **The new rule.** A second around-bundles gap rule, `vein_channel` (kind filler, the same levels and 0.5 mm sheath
  as the bundles, `displace` the vessels, tendons kept). It holds the six venae comitantes from
  `vessels_interim/centrelines.json`, on vessels round 3's centrelines:
  - the brachial pair at 2.82 mm;
  - the generated radial vein at 1.30 mm (`leclerc2026`);
  - the ulnar pair.
- **What stays in `neurovascular_bundles`.** The basilic vein above its hiatus, which is not one of the deep veins
  `biomech_arm::veins` models, stays there.
- **Order (judgement).** The rule comes after `neurovascular_bundles`. Where the atlas draws a vein through its
  artery (the ulnar vein, z 818–1024 mm; the medial brachial vein, z 1020–1061 mm), the artery keeps the voxels.
- **Budget.** The channels count toward the filler's measured share, as the bundles do.
- **Displacement.** The muscle displaced by vessels is unchanged at 11.35 cm³. Tendon voxels left: 2.13 cm³ (was
  2.00).
- **The channels' neighbours** (cm² of shared surface): brachialis 11.5, pronator teres 3.7, biceps short head 1.8,
  ECRL 0.6, brachioradialis 0.1. No triceps head borders a channel.
- **Volumes.** The nine bodies' volumes move by at most 0.2 cm³: brachialis 131.7 → 131.9 cm³, pronator teres
  27.2 → 27.4 cm³. The cause is the re-surfacing at the new three-label lines and the nerve lines' changed space.

### 1.2 The walls (`crates/arm_builder/src/tissue/channel_walls.rs`)

- **How a wall triangle is found.** A triangle of a body's written surface is a wall triangle if its three corners
  are those of a triangle on the `vein_channel` interface. The match uses rounded coordinates and either winding,
  because the volume's bodies share vertices bit for bit.
- **Which station it belongs to.** Each wall triangle goes to the deep-vein station nearest its centre.
- **Where they are written.** `TissueDefinition::channel_walls` (`ChannelWallDefinition`: muscle, vein, station,
  triangles), checked by `TissueDefinition::check`. It is skipped when empty, so `tissue.json` is unchanged.

| Vein | Stations | On a wall | Wall triangles |
|---|---|---|---|
| brachial, medial | 46 | 12 | 246 |
| brachial, lateral | 46 | 27 | 564 |
| radial, medial | 44 | 17 | 175 |
| radial, lateral | 44 | 15 | 117 |
| ulnar, lateral | 43 | 4 | 25 |
| ulnar, medial | 43 | 2 | 9 |

`shima1992`'s site A′ (5 cm above the epicondylar line) has a wall on the lateral brachial vein (station 29) and
none on the medial one (station 28).

### 1.3 The nerve lines in the filler

- **The courses.** Each nerve bundle's centreline is now its line's course in the reference pose, which is the
  atlas pose the volume is built in: `biomech_arm::nerves::NerveSet::reference_course`, new in
  `nerves/course.rs`.
  - It is the path's polyline through the stations and the arcs it lays on its held cylinders.
  - Behind the elbow the ulnar course bows round its cylinder. The straight chord passes 7.3 mm from the axis,
    against the 9.7 mm radius.
  - `arm_volume` now depends on `biomech_arm`, so the courses come from the committed `arm.json` and `nerves.json`.
- **Sizes.** These are unchanged: the rules' measured areas for the upper arm and the forearm (`fisse2021`,
  `chen2014radial`, `bae2021`).
- **The two new branches.** The posterior interosseous and superficial radial lines each take half the radial
  trunk's 5.14 mm², i.e. 2.57 mm². That is the model's own division rule; it is derived, since no area of either
  branch is registered.
- **Left out.** The anterior interosseous and axillary lines, which have no area.
- **Nerves still do not displace muscle (judgement).** Between their stations the lines run straight. Those
  stretches are 30–200 mm long and not a measured course.
- **Space kept.** The bundles keep 7.24 cm³ of empty space (was 6.27).
- **Removed.** `models/arm/volume/nerve-paths.json` and `tools/meshes/nerve_paths_from_annotations.py`, now that
  nothing uses them.

### 1.4 Regenerated on the merged base (the lead's request)

- **Why.** The forearm-share round found `arm_builder --volume --check` failing on the base: the volume predated
  joint rounds 15–16.
- **What was done.** After merging `feature/accurate-arm-baseline` at `0522dfbc`, the volume and
  `tissue-volume.json` were rebuilt (commit `3338bc66`). `arm_builder --check` passed on the merged base before
  that.
- **What moved** (cm³, voxels unless stated):
  - **posterior capsule:** 1.92 → 2.85 (surface 2.20 → 3.64); anterior capsule 1.40 → 1.41;
  - **triceps:** long 128.94 → 128.50 and lateral 125.46 → 124.98, through their overlaps with the capsule. The
    medial head keeps 1.10 cm³ the atlas also draws in the posterior capsule (was 0.93).
  - **builder bodies:** brachialis 131.9 → 131.8, triceps long 134.9 → 134.4, triceps lateral 129.8 → 129.3. The
    other six bodies move by under 0.05.
  - **fat:** elbow fat pads 3.42 → 3.52, cubital fossa fat 19.85 → 19.90.
  - **unchanged:** the displaced tissue (11.35) and the channel walls (94 walls, 1,136 triangles).
- **Not counted.** The contact pairs a run keeps are picked when the run builds its bodies; they were not re-counted.

## 2. The veins

### 2.1 Why the walls' stress cannot be read (measured, `tests/veins.rs`)

These are static states of the nine volume bodies, 8 mm lattice, elbow at 12°, with the other bodies at rest. The
recovered normal traction is taken on the wall faces, `−n·σ·n` from the nodal Cauchy stress at the faces' corners.

| Flexors | By station (mmHg) | By face (mmHg) |
|---|---|---|
| 0.02 | brachial −349 to +385; radial −765 to +69; ulnar −531 to −79 | −932 to +469 |
| 0.30 | brachial −478 to +1,533; radial −930 to +62 | −1,815 to +1,888 |

- **Better than round 3, but not usable.** These ranges are narrower than round 3's mean-stress reading (−2,300 to
  +240 mmHg at rest).
- **What it should read.** A wall is a free surface: the solver applies no load there, so its traction should be
  nil.
- **What the values are.** The recovery's error where a surface cuts its cubes (8 mm cubes, 2–4 mm channels).
- **Kept.** It stays a diagnostic (`WallStation::traction`).

### 2.2 The reading (`crates/biomech_arm/src/veins/walls.rs`)

- **Room.** Room = π (r + 0.5 mm)² + ΔA. ΔA is minus each face's movement along its normal, times its area, over
  the station's length, measured from a reference shape (`WallReader::area_changes`).
- **The rest of the round (judgement).** Where no body borders the channel (filler, fat, septum, bone), the round
  is taken as still.
- **Held pressure.** `held_pressure` gives:
  - 0 (the interstitial pressure, `wiig1983`) while room ≥ free lumen;
  - otherwise the venous pressure less the tube law's transmural pressure at room / reference area.
  - It is held at a tenth of the zero-pressure lumen, round 3's "fully compressed" (`thalhammer2007`, abstract).
  - Unit test: `the_walls_hold_a_vein_only_once_they_close_on_it`.
- **The reference shape is the resting balance (judgement).** The atlas's built shape is not a balance. The first
  balance leaves the wall stations 0.31–1.29 of their built room (brachial pair; median 0.98–1.03), and −1.28 to
  1.13 for the radial pair (median 0.24–0.56).
  - A body that borders one side of a channel cannot tell a squeeze from its own shift. So `WallReader::settle`
    takes the resting balance as the channels' measured size.
  - In a motion, a body carried by the forearm shifts the same way. The reading is therefore validated in static
    states at the resting angle only.
- **Station positions.** Each station moves with its walls' mean.
- **The atlas bodies.** `tissue.json` has no walls, so every station reads the interstitial pressure there.

### 2.3 Validation, like for like (`measure_the_deep_veins_on_their_channel_walls`, asserted)

| Target | Model | Measured | Result |
|---|---|---|---|
| Resting lumen, brachial pair at site A′, supine, arm at heart level (11.3 mmHg) | 2.82 mm (medial 2.83, no wall; lateral 2.82, room 12.13 mm²) | 2.7 ± 0.75 mm (`shima1992`, full, 59 cadaver sides, circumference / π) | **pass** |
| Distension with the arm hanging, supine (column from the shoulder's centre, 27.6 mmHg at A′), same stations | +30.9 % (+31.0, +30.9) | between the basilic +27.2 % and cephalic +41.8 % (`cappelletti2022`, full, 30 adults; a transfer from the superficial veins, as in round 3) | **pass** |

- **Upright, hanging (the model's posture).** The volumes are 1.14 (brachial pair) and 1.36 (forearm pairs) of
  the supine reference, and no station is held at rest.
- **Why rest and posture do not test the walls.** At rest every wall station has 1.21–3.13 times the room its free
  lumen needs, so the walls hold nothing. The two passes test the tube law and the posture inside the volume's
  channels. Only contraction tests the walls.
- **Run time** (CPU limit 30 W, before the owner raised it to 45 W at 09:25 MST; load about 20): the rest state took 430 s, and 0.30 took a further 924 s.

### 2.4 Contraction (flexors 0.30; printed, not asserted)

- **Brachial pair.** The room falls to 0.83–0.90 of the free lumen at 3 of 39 wall stations, held at up to 4.8
  (medial) and 10.3 mmHg (lateral). The volume ratios are 1.137 and 1.156, against 1.140 and 1.162 at rest.
- **Forearm pairs.** No station is held (room 1.15–2.89).
- **The intramuscular-pressure lead is not met.**
  - Measured: biceps at 10–20 % MVC, 30–42 mmHg (`vedsted2006`, abstract).
  - A held vein's pressure is bounded by its venous pressure plus a few mmHg. It cannot read an intramuscular
    pressure; it can only collapse.
  - The model's walls close on few stations and only a little. The bodies make only part of a channel's round: the
    rest is filler, which is not a body and does not press.
  - `sadamoto1983`'s qualitative "flow stops in contracting muscle" is not reproduced at 0.30.
  - What would decide it: the filler round the bundles as a soft solid (R25a 3.2), and a deep-vein ultrasound
    during contraction (data request, round 3).

### 2.5 The two-way load (`measure_the_deep_veins_pushing_on_their_walls`, staged)

- **The hook.** `CoupledTissue::set_node_loads(body, Option<Vec<force per node>>)`, in
  `crates/biomech/src/tissue/coupled/node_loads.rs`.
  - Each load is a `NodeLoads` energy term `−Σ f·x` in the group's system.
  - With none set it is bit for bit the old solve. Unit test: `a_node_load_is_a_dead_load`.
  - The energy ledger does not book these loads. A run that keeps the ledger and sets them shows their work as
    unaccounted (documented).
  - **For P20:** 12 additive lines in `coupled.rs` (module, field, init, `GroupTerms` entry and the loop in
    `system_with`). The rest is in the new file.
- **The coupling.** The held pressure is turned into nodal loads, `−p a n` per wall face spread over its corners'
  cubes (`WallReader::wall_loads`). Each pass sets the load half way to the new reading and balances again (four
  passes per state).
- **Rest (supine, hanging).** No vein is held, so the load is nil. The two-way volumes equal the one-way ones to
  1e-4.
  - Measured: re-balancing with no load moves the lateral vein's room by ±0.03, which is the solver's tolerance.
- **Flexors 0.30 (measured, supine, hanging).** The same 3 brachial stations are held. Over the passes, their
  largest load rises 17.0 → 19.9 → 21.4 → 22.4 → 23.0 mmHg. Instead of pushing the walls back, the load is
  followed by slightly closer walls.
  - The brachial pair's volume ends 0.35 % and 0.9 % below the one-way result. The forearm pairs are unchanged.
  - **Not converged, and not resolved (judgement).** A held station's wall is about 30 mm², carrying 2–3 kPa, so
    about 0.07 N spread over some ten lattice nodes: a few mN per node (*our arithmetic*). That is at or below
    the balance's 10 mN force tolerance per node.
  - What the passes show is therefore the solver's tolerance, not the vein's push-back. Deciding it needs a finer
    lattice at the channels or a tighter tolerance.
- **Cost.** About 100–240 s a pass at 0.30 (30 W, load about 20); no counts were recorded for the static passes.
- **Why it stays staged.** It is measured in static states only, it is not wired into the curl's steps, and its
  rest result equals the one-way result.

### 2.6 Default and toggle

`biomech_arm::veins::Veins`:
- `channels` is the **default**: one way, the walls where they exist;
- `two-way` is staged;
- `off`.

No run reads the setting yet besides the measurement (`tests/common/solver.rs`). A run with the veins one way is the
same, bit for bit, as one without.

## 3. The nerves (helper)

1. **The bed's ground moves with the tissue** (`nerves/ground.rs`; `NerveSet::follow_recording`, with
   `follow_recording_on_bones` kept for comparison).
   - **Binding.** Each gripped node is bound, in the atlas pose, to the tissue surface points within the nerve's
     radius + 2.5 mm (`TISSUE_REACH`, the veins' wall rule; registered, chosen).
   - **Nodes bound** (of those gripped): median 134/851, ulnar 46/805, radial 127/475, posterior interosseous
     15/90, superficial radial 64/209, musculocutaneous 75/427.
   - **Offsets** reach −61 to +31 mm. The largest are for nodes bound only to the biceps short head, which slides
     3–6 cm up the humerus. Brachialis nodes move 2–8 mm.
   - **Living bed on the recorded curl, tissue against bones:**
     - excursions change by at most 0.25 mm (median upper arm −5.40 against −5.15 mm; cubital 7.89 against 7.80);
     - peak strains by at most 0.1 %;
     - the largest moment is still 0.18 % of gravity's.
   - **Cadaver bed** (a sensitivity check only): peak strains of 4–7.6 %.
   - **Default.** It is the default for recorded motions. The measured comparisons are set motions with no tissue
     states, so they stay on bone frames.
   - **New source.** `buenogracia2022`, abstract: the median nerve slides independently of biceps.
2. **`mihata2025` like for like** (`NerveFile::cut_at`, `Origin::Free`).
   - The ulnar line is cut at the medial cord. The methods do not say where the plexus was cut, so the place is a
     judgement.
   - The free end retracts in the cadaver bed. Then the shoulder goes to 60° and the elbow 0° → 90°.
   - Struthers → cubital tunnel: **+7.03 %** against 9.3 ± 2.6 (SD; 7 fresh-frozen, 2 F 5 M, 66.4 ± 1.6 y; beads,
     digitised). **Pass.**
   - This replaces round 2's shoulder-at-rest assertion. The band is unchanged.
   - Printed beside it:
     - cut at the upper arm: 7.22 %;
     - root tied, shoulder 60°: 5.87 % (3.07 N at the start, against 1.19 N with the root cut);
     - the septal stretch the methods say was exposed, opened: 6.30 %.
3. **Plexus bed and slack: not built.**
   - `vasilevskis2011`: abstract only (strain 3–23 %; site and gauge not given).
   - `kam2018`: abstract only (cord tensions).
   - Missing: plexus excursion against abduction, an in-situ gliding resistance, and the plexus's slack or
     undulation.
4. **Living ulnar waviness (`dilley2007`): not built.**
   - The abstract reports folding without numbers. The 0.7 ± 0.2 mm figure is from the group's 2005 abstract,
     which could not be read.
   - It stays a printed reference (model 6.75 mm).
   - Missing: path length over straight length, by posture.
5. **The cadaver condition split** (`NerveSet::opened(line, from, to)`).
   - No bed over a named stretch. Unit test: `an_opened_bed_does_not_hold_the_nerve`.
   - The Wright full texts are not in `local/` or the registry. So `wright1996`, `wright2001` and `wright2005` stay
     printed references, with frictionless as the bound for a fully opened nerve.

Tests: `nerves` 14 of 14 and the nerve unit tests 7 of 7 pass (helper, before the merge; re-run after it, section 4).

## 4. Checks, the 2 kg curl and cost

### 4.1 The 2 kg curl (default, atlas surfaces)

Run on this lane's branch before the last base merge (`eea1d9ca`): `tissue_lift.rs`,
`measure_the_tissue_elbow_curling_a_two_kilogram_weight`, measure profile, 8 threads, `nice -n 10`, machine load
about 20, the recording written to `/tmp`.

| Claim or check | Result |
|---|---|
| The curl | **MET**: the peak is 110.1°, and it ends 0.06° from 110°, turning at 0.022 rad/s |
| Largest stray | 1.24° in the lead-in; 1.11° from the move's start |
| Contact | 0.40 mm into bone (brachialis in humerus); 36 pairs kept apart, deepest 0.40 mm; deepest overlap of any two surfaces 0.40 mm (brachioradialis in brachialis at 1.15 s); all within the 1 mm limits |
| Work | the tissue did 10.043 J, the line muscles 1.072 J and damping took 0.696 J; the skeleton gained 10.419 J, unaccounted −0.0000 J |
| Cost (counts) | 340 steps, 344 solves, 16.1 iterations a solve: 10,267 iterations, 10,955 assemblies, 22,355 factorisations, 22,372 line-search trials; 555 MB. Wall time 4,650 s of steps, 5,109 s in all, at the CPU limit of 30 W (before the 45 W change at 09:25 MST), load about 20: not comparable with later runs |

- **What this lane changes in the curl: nothing, by construction.**
  - The atlas bodies have no channel walls, so the veins read the interstitial pressure there and push nothing.
  - No node load is set, so `GroupTerms::node_loads` is empty and the assembled system is the old one.
  - Neither the nerve lines nor their bed act on the tissue.
- **No byte-for-byte comparison.** The run's recording is not identical to the committed `elbow-curl.kenrun`. That
  file was recorded by tissue round 19 on an earlier model, and the merges since then changed its numbers.
  Tissue round 19 printed a 1.75° stray and 0.72 mm into bone; this base gives 1.11° and 0.40 mm.
  - A comparison with the base itself would need a second 85-minute run on it, which was not done.
- **The veins' reading in a run costs nothing yet,** because nothing reads them in the curl. The static
  measurements cost:
  - the one-way wall reading: one stress recovery per walled body per state (seconds);
  - two-way: 100–240 s a pass at 0.30 (30 W);
  - the rest state: 430 s; flexors at 0.30: a further 924 s (30 W). The counts of the default curl are not changed by this lane: the veins and nerves add no term to its system.

### 4.2 Checks

All on the merge with `0522dfbc`, unless stated.

- **Workspace tests** (measure profile, `--no-fail-fast`): **1,404 passed, 31 failed.**
  - **None of the failures is this lane's.** The failing binaries are:
    - `arm_part` 9, `joints` 6, `atlas_forearm` 4, `arm_catchup` 3, `grasp` 2;
    - `atlas_shoulder`, `hand_h2`, `hand_h2_grip`, `tissue_muscles`, `arm`, `interfaces_remesh` 1 each.
  - These are the base's chapter numbers and its known disagreements:
    - the wrist strength tests;
    - the forearm share round's two grasp checks;
    - H2's index-fingertip and pinch tests;
    - joint round 16's new `tissue_muscles` failure (the long triceps' body pulls 1.008 of its line muscle,
      against 0.85–1).
  - None of them reads a vein, a channel wall or the volume. The `tissue_muscles` failure is on the atlas
    surfaces, whose `tissue.json` this lane does not change.
  - **This lane's binaries pass:** `nerves` (14), `veins` (the measurements are ignored; run separately,
    section 2), the `biomech_arm` and `biomech` library tests (including `the_walls_hold_a_vein_only_once_they_close_on_it`,
    `a_course_runs_through_its_stations_and_round_its_cylinders`, `a_node_load_is_a_dead_load`), `arm_volume`
    and `arm_builder` (including `a_triangle_is_the_same_wound_either_way`).
  - The base's count was about 35 by the brief, 30 on the forearm-share round's merge.
- **Clippy** (`biomech`, `biomech_arm`, `arm_volume`, `arm_builder`, all targets): clean, after two negated-comparison
  warnings in `walls.rs` were fixed.
- **rustfmt:** rustfmt ran on the changed crates. Its edits to two files this lane does not own were reverted.
- **Generators:** `arm_builder --check`, `arm_builder --volume --check` and `arm_volume --check` pass, again after the last merge (`f532fc30`, hand H2d and `nv-regen-only`), with `nerves` 14/14, the `biomech_arm` library 65/65 and `sources.py check` 2,152 ok re-run there.
- **`python3 tools/book/sources.py check`:** 2,131 sources ok.
- **`./book/build.sh`:** built (WASM and mdBook).
- **labcheck:** 109 laboratories, 0 failed.
- **Not run:** `proofs/check.sh`, because no proof was touched.
- **The base-only regeneration** for the lead: branch `nv-regen-only`, commit `886c60b3`, on `0522dfbc`, with the
  base's rules and code. Its `--volume --check` passes.

## 5. For the lead and the owner

1. **P20 (the solver owner).** `set_node_loads` adds 12 lines to `coupled.rs` plus `coupled/node_loads.rs`. It is
   a dead load per balance and is not booked in the energy ledger.
2. **Channel room in motion.** A one-sided wall cannot tell a squeeze from the body's shift. The reading is
   validated at rest and in static contraction only. For curls, the room should be measured relative to the
   station's carrying bone, and ideally with the filler as a body (R25a 3.2).
3. **The owner's two nerve questions** (helper):
   - Should a sliding belly (biceps short head, up to 6 cm) count as a nerve's bed ground?
   - Should Mihata's septal exposure be modelled as an opened bed? The test passes either way: 6.30 % against
     7.03 %.

## Sources

No new source is used by the veins or the volume. The ids used:
- veins and volume: `shima1992`, `decastrosantos2019`, `cappelletti2022`, `oue2017`, `shoemaker1999`,
  `thalhammer2007`, `wiig1983`, `vedsted2006`, `sejersted1984`, `sadamoto1983`, `leclerc2026`, `fisse2021`,
  `chen2014radial`, `bae2021`, `bodyparts3d-2009`;
- nerves: `mihata2025`, `dilley2007`, `vasilevskis2011`, `kam2018`, `wright1996`, `wright2001`, `wright2005`.

| Id | DOI | Read | Licence | Used for |
|---|---|---|---|---|
| `buenogracia2022` (new, helper) | 10.1016/j.clinbiomech.2021.105370 | abstract | publisher | the median nerve slides independently of biceps (`ground.rs`) |
| `vasilevskis2011` (updated) | 10.3390/medicina47100081 | abstract | CC BY 4.0 | plexus strain (missing values recorded) |
| `kam2018` (updated) | as registered | abstract | publisher | cord tensions (missing values recorded) |

**Register.** `code:crates/biomech_arm/src/nerves/ground.rs::TISSUE_REACH` (chosen).
