# Neurovascular lane, round 3: the radial groove on bone, Mihata like for like, and the vein tube law on a transmural axis

Lane NV, 2026-11-28. Branch `worktree-agent-a3d69e127e6782188`, fast-forwarded to `feature/accurate-arm-baseline` at
`26fc146d` at the start. No helper was used. The work follows R31a's ranked plan (`reports/r31a-nerve-drag.md` section
4), R40a part B (`reports/r40a-cartilage-veins.md`) and round 2's resume list (`reports/neurovascular-volume-2.md`
section 4), under the lead's decisions for this round.

All timings are at the CPU limit of 45 W, with the machine's load at 20–25 from the other lanes. They are comparable
only with other 45 W runs at that load. Solver cost is given in counts where the run prints them. Logs are in
`/tmp/nv3-*.log` (not committed). *(judgement)* marks a reading that no measurement decides.

**Words used here.**
- *Cuff pressure*: the pressure in a cuff round the upper arm. `oue2017` plots the vein's area against it.
- *Intravenous pressure*: the blood's pressure inside the vein.
- *Transmural pressure*: the intravenous pressure less the pressure outside the vein. A tube law's argument.
- *Tissue pressure*: the pressure of the tissue fluid round a vein (the model's `INTERSTITIAL`).
- *No-slide bound*: the strain change a gauge would have if the nerve could not slide through either end of it, which
  is the bed's own lengthening over the gauge's slack length.
- *Like for like*: the model's quantity, posture and condition made to match the measured ones before comparing.

---

## Summary

1. **Nerves (R31a's plan, all six items).**
   - The radial nerve's spiral-groove stretch is grounded on the bones (`carlan2007`, `qawasmi2023rn`, `gray1918`
     pp. 444, 943). Its round-4 triceps ground is kept as a printed sensitivity (`TissueBinding::with_ground`).
   - `mihata2025` is asserted at Table 3's posture, maximum supination and maximum wrist extension: **+6.39 % against
     9.3 ± 2.6 % (band 6.7–11.9). FAIL.** The band is unchanged.
   - The diagnostics locate the failure. **The no-slide bound is +0.00 %**: both ends of the gauge are humerus-carried,
     so the model's bed between them does not lengthen at all. Every bit of the 6.39 % is nerve drawn out past the
     tunnel. The six segments are uniform (+6.39 % each, against Mihata's 6.4 → 14.1 % rising distally). The strains
     from slack are +8.14 % and +14.53 % against −4.6 % and +4.7 %. The 45° bead gauge gives the same +6.39 %. So the
     shortfall is in the **path** behind the medial epicondyle, not in the bed.
   - Table 4 (wrist) **fails**: +0.12 % against +2.8 ± 1.9 %. Table 5 (forearm) **passes**: +0.01 % against −0.1 ±
     0.5 %. Both are new tests.
   - `suwannaphisit2021` is printed. The model's nerve at the lateral septum moves up 0.13–0.17 mm in the cadaver bed
     and 3.6–10.6 mm frictionless; the measurement (1.2–3.4 mm) lies between.
   - The embedding table's labels are fixed: the median nerve's neurovascular sheath, the radial nerve's piercing and
     interval, Gray p. 445 for the axillary row, and the pronator teres humeral-head caveat.
2. **Veins (R40a).**
   - **The law's axis was the cuff pressure.** `oue2017`'s methods plot area against "cuff pressure" and say "we did
     not verify intravenous pressure directly". It is now converted like for like: intravenous = 0.95 × cuff − 0.3
     mmHg (`halliwill1999`), less the tissue pressure.
   - **The tissue pressure is 2.03 mmHg** (`ryder1944`, full: 27.60 ± 3.98 SE mmH₂O, 36 readings in normal
     individuals, supine, by the collapsed-vein method on the forearm's dorsum; sex and age not given). It replaces
     `wiig1983`'s 0 mmHg outside the arm's veins.
   - **Like for like, the tissue pressure cancels in an open vein.** It stands both about Oue's vein and about the
     model's, so it cannot raise the distension. The hanging distension at site A′ is **+29.4 %** (it was +30.9 %).
     **R40a's predicted 36.9 % reproduces (+37.0 / +36.8 %) only if the tissue pressure is put outside the model's vein
     and not Oue's.** That is not like for like. With the law alone it would give 43.9 % at Cappelletti's 23 mmHg,
     outside the measured 27.2–41.8 %.
   - Heights: site A′'s stations lie 0.212 and 0.210 m below the humeral head's centre (columns of 16.4 and 16.3 mmHg).
     Like for like with Cappelletti's probe, 0–6 cm above the elbow of a 30 cm arm, the law gives **31.5–34.7 %**, and
     34.5 % at the elbow (it was 36.6 %). All pass, and the probe range is now a test of its own.
   - A held vein's channel term pushes with its holding pressure's excess over the tissue pressure, so the force is
     continuous as the walls first close.
3. **The curl-angle sweep (`VEIN_ANGLES=60,110`)** took 4.3 h and **failed turning from 60° to 110°**: the tissue did
   not converge (0.887 N after 400 iterations). **110° is not measured.**
   - At 60°, bending alone holds 6 brachial and 11 forearm wall stations at rest, at up to 29 mmHg.
   - The forearm pairs' linear room goes negative (to −14.4 × the free lumen), so the room is not valid at large wall
     motion.
   - Two way against one way at 60°: the rooms differ by −2.7 to +4.9 % station by station, and the largest held
     pressures fall by up to 1.1 mmHg.
4. **The two-way load stays staged.** The change it needs in `tissue_elbow.rs` is written up for the tissue owner in
   section 4.
5. **Checks:** 1,468 passed and 32 failed in the workspace. 2 of the failures are this lane's (the Mihata assertions), and 30 come from the merged base (section 5). Clippy, `arm_builder --check`, sources, book and labcheck are clean. `--volume --check` fails from the base's `000ca2ea`.

---

## 1. Nerves

### 1.1 The spiral groove on bone (`nerves/embedding.rs`, `ground.rs`)

- The radial row "spiral groove → through the lateral septum" is now `Ground::Stations`, with these reasons:
  - "between" the heads' bony origins and "between the Triceps and the humerus" (`gray1918` pp. 444, 943);
  - on periosteum in 27/27 (`carlan2007`, abstract) and 56 % (`qawasmi2023rn`, abstract; the rest on medial-head
    fibres beside their origin);
  - the lateral head covers the nerve, joined by a band in 15/20 (`jenkins2021`, abstract).
- `TissueBinding::with_ground(nerves, arm, names, surfaces, (line, from), ground)` binds as `new` does, with one
  stretch given another ground. It is used for the printed sensitivity only. An unknown stretch is an error.
- `tests/nerves.rs`, `the_bed_moves_with_the_tissue_on_the_recorded_curl`:
  - the radial groove's bound nodes are asserted to be 0 (69 with the triceps ground);
  - the median nerve's pronator stretch still binds 8 of 33.
- On the recorded curl the ground offsets are now **−10.54 to +1.66 mm**, the median nerve's only.
  - Round 2's −8.66 to +1.93 mm was on the curl before tissue round 19's re-recording: the merged recording differs.
  - Round 3's any-body rule gives −64.56 to +30.26 mm on this recording.
- The sensitivity, with the groove on triceps:
  - radial offsets −0.57 to +3.59 mm on this recording (round 2 printed +9.22 on the older one);
  - the radial nerve at the septum −8.796 mm start to end in the living bed (−8.800 with the triceps ground);
  - PIN at Frohse +2.195 (+2.194);
  - the radial peak strain is unchanged in the living bed; in the cadaver bed it is −0.000 % against +0.832 % with
    the triceps ground.
  - So in a gripping bed the drag did matter, and in the wrong sign (R31a 1.5).
- The living-bed slides change from the bones-only bed by at most 0.003 mm (median nerve). Every measured comparison
  runs on bone frames and is unchanged.

### 1.2 Mihata at Table 3's posture (asserted)

`ulnar_strain_proximal_to_the_cubital_tunnel_with_elbow_flexion`. The specimen is unchanged from round 4: the line cut
at the medial cord, the shoulder at 60°, the cadaver bed, and the bed opened from 30 mm above the arcade of Struthers
to the tunnel. Only the posture changes: forearm −85° (`cdc-normal-rom`) and wrist −79° (`moromizato2016`), the
model's range ends standing for "maximum forearm supination, and maximum wrist extension" (`mihata2025`,
Discussion).

| Run | Strain change, Struthers → tunnel, 0° → 90° |
|---|---|
| **Table 3's posture, bed opened (asserted)** | **+6.39 %** against 9.3 ± 2.6 (SD; band 6.7–11.9): **FAIL** |
| Round 4's assertion: forearm at the reference −78°, wrist neutral, bed opened | +6.30 % |
| Bed intact (round 3) | +7.03 % (tension at the start 1.186 N) |
| Cut at the upper arm, bed intact | +7.22 % |
| Round 2, root tied: shoulder at rest / 60° | +7.22 % / +5.87 % |

### 1.3 The four diagnostics (printed; R31a 2.4)

| Diagnostic | Model (Table 3's run) | Mihata (Table 3, SD = SEM × √7) |
|---|---|---|
| No-slide bound: bed length Struthers → tunnel over its slack length (45.24 mm) | 48.86 → 48.86 mm: **+8.00 → +8.00 %, change +0.00 %** | the band starts at 6.7 % |
| Absolute strain from slack, 0° and 90° | +8.14 % and +14.53 % | −4.6 ± 4.0 % and +4.7 ± 3.2 % |
| Six 1 cm segments ending at the tunnel, proximal → distal | +6.39 % each | 6.4, 5.7, 7.2, 10.8, 11.2, 14.1 % |
| Bead gauge laid at 45° with the forearm and wrist neutral (60 mm on the bed then; 58.08 mm of reference material) | +6.39 % (segments +6.39 each); from slack +8.14 → +14.53 % | 9.3 ± 2.6 % |

**What it means** *(derived from the prints, with one judgement)*:
- Both stations, the arcade and the tunnel, are carried by the humerus (`nerves.json`). Between them the bed does not
  lengthen with the elbow, so the gauge's strain change is all nerve drawn distally out of it past the tunnel. Opened,
  the gauge is a free span and its strain is uniform.
- No bed rule, however strong the grip, can raise the no-slide bound above 0. So R31a's test is settled: **the fix
  lies in the path behind the medial epicondyle (stations, wrap), not in the bed.**
- In the specimens the strain rises towards the tunnel, so their nerve's path lengthens above the tunnel too, most near
  it *(judgement: the retro-epicondylar course begins above the model's tunnel station)*.
- The absolute strains differ by about 12.7 points throughout. The model has an 8 % in situ strain at the reference
  pose (`nerve-spec.toml`) and no waviness. Mihata's harvested nerve is slack in extension (`patel1998`: it
  straightens with flexion). Half the measured change is slack taken up.
- The bead gauge laid at 45° changes nothing, because the opened span is uniform.

Not changed here: the path is the anatomy lane's geometry (`nerves.json` stations and wraps). It is a recommendation
(section 6).

### 1.4 Mihata's wrist (Table 4) and forearm (Table 5) series, like for like (new tests, asserted)

Both use the same specimen as Table 3: cut at the cord, shoulder 60°, bed opened, cadaver bed, elbow 90°.

| Test | Motion | Model | Mihata | Result |
|---|---|---|---|---|
| `ulnar_strain_with_wrist_extension_at_90_degrees_in_mihata_s_specimens` | forearm −85°; wrist +87° → −79° (the range ends) | **+0.12 %** (from slack +14.41 → +14.53 %) | +2.8 ± 0.7 SEM (SD 1.9); +1.9 → +4.7 % | **FAIL** |
| `ulnar_strain_with_forearm_pronation_at_90_degrees_in_mihata_s_specimens` | wrist −79°; forearm −85° → +76.9° | +0.01 % (+14.53 → +14.54 %) | −0.1 ± 0.2 SEM (SD 0.5) | pass |

- The old print in `reported_comparisons_without_a_spread` is removed: wrist ±60°, root tied, shoulder at rest, bed
  intact, +0.09 %. It compared unlike conditions.
- **Why the wrist fails** *(judgement)*: the forearm's bed below the tunnel is intact and grips at the cadaver 18.7
  N/m, so the wrist's pull dies away before the elbow. In the specimens it reached the cubital segment. This points to
  the same two causes as 1.3:
  - the fresh-frozen bed, where the cadaver bed is `kleinrensink1995`'s, embalmed;
  - the path at the tunnel.

### 1.5 `suwannaphisit2021` (printed)

- The measured quantity is the lateral epicondyle to the radial nerve at the lateral septum, by caliper (20 limbs of
  10 fresh-frozen cadavers, 8 M 2 F, 74.1 ± 5.7 y, after a triceps split).
- The model is run like for like as far as the paper allows: root tied (whole bodies), cadaver bed opened from the
  groove to the septum, shoulder at rest (the two positions' shoulder angles are not given).

| Elbow | 30° | 60° | 90° | 120° |
|---|---|---|---|---|
| Model, opened (proximal slide from 0°, mm) | +0.13 | +0.16 | +0.17 | +0.18 |
| Model, bed intact | +0.08 | +0.09 | +0.10 | +0.10 |
| Model, frictionless | +3.58 | +7.12 | +10.61 | +14.06 |
| Measured, prone (distance from 0°, mm) | +1.21 | +2.55 | +3.38 | −2.08 |
| Measured, lateral decubitus | +2.94 | +3.08 | +2.24 | +2.71 |

- The sign agrees: proximal.
- The measurement lies between the cadaver bed and frictionless.
- It is printed only (unpaired means, caliper, doubtful spread type).

### 1.6 The embedding table's labels (R31a section 3)

- New `Fascia::MedialSheath` for the median nerve's upper-arm stretch: "neurovascular sheath along the medial
  intermuscular septum", held to it, not in it (`won2011` added).
- `Fascia::LateralSeptum` now reads "lateral intermuscular septum at the piercing, then the brachialis–brachioradialis
  interval".
- The axillary row cites Gray pp. 934, 445.
- The pronator-teres row records the caveat: the body is the humeral head only, superficial to the nerve, and the
  ulnar head is not a body (`caetano2017pt`, `sharma2022pt` added).
- All carriers are unchanged (bones). The registry test now reads `bone-tissue.toml`, `arm-muscle-geometry.toml` and
  `r31a.toml` too.

### 1.7 Test results (`tests/nerves.rs`, measure profile)

- **16 tests: 14 pass, 2 fail.** The two failures are the like-for-like assertions above:
  - Mihata Table 3: 6.39 %;
  - Mihata Table 4: 0.12 %.
- Run time 3.5 s at 45 W.
- The `biomech_arm` library's nerve unit tests: 14/14.

---

## 2. Veins

### 2.1 Cuff or transmural: the sources' methods

- **`oue2017`** (full, re-read in `local/research-data/r40a/oue2017/PMC5408284.xml`):
  - "Compliance (CPL) was calculated as the numerical derivative of the cuff pressure and CSA curve."
  - "The relationship between cuff pressure and CSA (i.e., pressure‐CSA curve) was generated from the data points
    between 60 mmHg and 10 mmHg."
  - In its limitations: the measurement "was based on a report (Halliwill et al. 1999) showing that the collecting cuff
    pressure was nearly equal to the intravenous pressure, but we did not verify intravenous pressure directly in our
    study."
  - **So the axis is cuff pressure**: not intravenous, and not transmural.
- **`halliwill1999`** (abstract; closed, a library request): during the same deflation protocol, antecubital
  intravenous = (−0.3 ± 0.7) + (0.95 ± 0.02) × cuff mmHg, r = 0.99. That is the measured relation; subjects are not
  in the abstract.
- **`ryder1944`** (full; the PDF's text layer re-read here):
  - In Table I's "two groups of normal individuals", the collapsed-vein method on the dorsum of the forearm, supine with
    the forearm above the atrium, gives 27.60 ± 3.98 (SE) mmH₂O over 36 readings. That is **2.03 mmHg; SD 1.76 mmHg
    (derived)**.
  - Burch and Sodeman's injection method gives 23.60 ± 3.14 mmH₂O over 10 readings (volar forearm, sitting), not
    significantly different.
  - Sex and age are not given.
  - (The "all stages of health and disease" of R40a's summary is the paper's dynamic studies, not Table I.)

### 2.2 The conversion (`biomech::vessel::tube_law`)

- `CuffFit` holds the four fitted constants on the cuff axis (unchanged: A₀ 3.6092 mm², ΔA 4.5331 mm², p_c 21.552
  mmHg, c_s 0.00677 mm²/mmHg). The digitisation and the CSV are unchanged.
- `VenousTubeLaw` maps a transmural pressure p to the cuff pressure that gave it: `c = (p + TISSUE_PRESSURE + 0.3
  mmHg) / 0.95`.
  - The distension branch is `fit.area(c)`.
  - The collapse branch hangs from `A(0) = fit.area(2.45 mmHg) = 4.139 mm²`, with the same K_p (0.0841 mmHg).
- `area_integral` gives the closed form on both branches. It replaces `HeldVein`'s own copy.
- The reference transmural pressure is 11.3 − 2.03 = **9.27 mmHg** (cuff 12.21 mmHg).
- Constants: `HALLIWILL_SLOPE` (0.95), `HALLIWILL_OFFSET_MMHG` (−0.3) and `TISSUE_PRESSURE` (2.760 cmH₂O = 2.030
  mmHg). `biomech_arm::veins::INTERSTITIAL` is now `TISSUE_PRESSURE`.
- Every free-lumen computation in the arm takes `venous − INTERSTITIAL` (`tests/veins.rs` site A′, the `veins.rs` and
  `walls.rs` unit tests). A wall station is "held" when it reads more than `INTERSTITIAL` (it was more than 0).
- **Why the tissue pressure must stand on both sides** *(derived)*:
  - The law is a property of the wall: area against inside less outside.
  - Oue's subjects had a tissue pressure too. The best-informed value for both is the one measurement.
  - With the same value on both sides, a vein in the arm with Oue's intravenous pressure has Oue's area exactly
    (`the_axis_is_the_transmural_pressure_of_the_measured_cuff_pressure`). The tissue pressure then matters only where
    a vein closes: a vein whose own pressure is below 2.03 mmHg is shut by the tissue alone.
  - New check in `channel.rs`: upright, 4 cm above heart level, the channel is under a fifth of its reference volume.
    `ryder1944`'s Fig. 7 saw a raised forearm vein collapse 4 cm above the atrium in one supine subject.
- **The held vein's push** (`HeldVein`, `ChannelTerm`):
  - It is now the holding pressure's excess over `outside`, and its energy is `∫ (p − outside) da`. With outside 2.03
    mmHg the old form jumped from 0 to 2.03 mmHg as the walls first closed: a discontinuous force.
  - The tissue bodies carry no interstitial pressure of their own *(judgement)*.
  - The readings (`held_pressure`, `WallReader::read`) add `INTERSTITIAL` back. The unit test of the energy's
    derivatives passes against `holding_pressure − outside`.

### 2.3 The hanging distension, again

| Variant | Law alone, +23 mmHg (`cappelletti2022`'s column to the elbow) | Law at the probe, 0–6 cm above the elbow of a 30 cm arm (18.7–23.4 mmHg) | Arm model at site A′ (two stations) |
|---|---|---|---|
| Rounds 3–5: cuff axis as transmural, 0 outside | +36.6 % | 33–37 % (R40a) | +31.0 / +30.9 % (now re-run: +31.0 / +30.9 %) |
| **This round, like for like: the axis converted, 2.03 mmHg on both sides** | **+34.5 %** | **31.5–34.7 %** | **+29.5 / +29.3 %, mean +29.4 %** |
| R40a item 8: 2.03 mmHg outside the model's vein only, cuff axis kept | +43.9 % (outside 27.2–41.8) | — | +37.0 / +36.8 % (R40a predicted 36.9 %) |

- All the like-for-like numbers pass `cappelletti2022`'s 27.2–41.8 % (30 adults, 13 M 17 F, 39 ± 9 y; a transfer from
  the superficial to the deep veins).
- The probe range is a new test, `the_law_at_cappelletti_s_probe_lies_between_the_arm_veins_measured`, asserted at 0,
  2, 4 and 6 cm. The probe distance is a judgement from the arm's other deep-vein studies (`oue2017`'s 5–6 cm,
  `shima1992`'s 5 cm). Cappelletti does not state it (data request, section 6).
- Halliwill's conversion alone, without the tissue pressure, gives the same numbers as the like-for-like row. The
  tissue pressure cancels exactly in an open vein.
- **Heights** (`measure_the_deep_veins_on_their_channel_walls`, at rest):
  - the medial brachial vein's station 28 at 0.2121 m below the humeral head's centre (column 16.39 mmHg);
  - the lateral vein's station 29 at 0.2104 m (16.26 mmHg).
  - The atlas humerus is 26.3 cm from the head's centre to the epicondyles (R40a), against Cappelletti's 30 ± 2 cm.

### 2.4 The arm re-run (`measure_the_deep_veins_on_their_channel_walls`, asserted, passes)

- Settings: `TISSUE_PATH=surfaces=volume`, 8 mm, default activations 0.02 and 0.30, upright, hanging; 2,148 s.
- **Resting lumen 2.82 mm** (2.7 ± 0.75, `shima1992`): pass. **Hanging +29.4 %**: pass.
- At rest no wall station is held. The rooms are 1.22–3.09 times the free lumen.
- Flexors at 0.30, reached straight from rest:
  - 2 of 39 brachial wall stations are held: medial up to 9.0 mmHg, lateral up to 5.7 mmHg;
  - the tightest room is 0.85 of the free lumen;
  - no forearm station is held.
  - Round 2's 3 stations at 8.1 / 11.0 mmHg came by way of 0.15 and before the tissue pressure. The path and the
    creep (round 2, 3.5) change single stations.
- The pressure inside the bodies at 0.30 stays unreadable: biceps long −470 mmHg mean (10th–90th −1,714 / +725), and
  brachialis +118.

### 2.5 The lab and the chapter

- The `vein-tube-law` lab:
  - opens at 9.27 mmHg across the wall;
  - draws Oue's points at their converted transmural pressures (7.17–52.77 mmHg);
  - cites `ryder1944`;
  - labels its share readout "Share of the resting area (9.27 mmHg across the wall)".
- `book/src/arm/vessels.md`:
  - a new paragraph, "From the cuff to the wall";
  - the worked example redone: 6.017 mm², 2.77 mm, +34.5 %, the squeeze 0.487 mm² (8.1 %);
  - the check table (2.77 mm, 2.45 mm upright, 34.5 %, and the new probe row 31.5–34.7 %);
  - the chamber leads, now 3.4 % and 8.6 %;
  - the tissue section's heights, 29.4 %, the contraction re-run and the push's excess;
  - the summary.
- `crates/biomech_labs/tests/arm_vessels.rs` pins every one of these (9/9 pass). Its header now says which tissue-run
  numbers it does not pin.

---

## 3. The curl-angle sweep at 60° and 110°

`measure_the_deep_veins_through_the_curls_angles`, `VEIN_ANGLES=60,110`. Settled at rest at 12°, then turned at rest
in 1° parts. Upright, the arm hanging, on the volume's bodies at 8 mm, at 45 W and a load of 10–25. **The run took
15,409 s (4.3 h, not the 1.5 h estimated) and failed turning from 60° to 110°.** It was the only long run in progress.

- **12° → 60° at rest:** 5,800 s from the test's start, 4,700 s of it turning. The counts were 266 searches, 6,784
  iterations (5,327 of the exact steps failed and were replaced by positive ones), 7,050 assemblies, 15,029
  line-search trials, 1,501 analyses and 12,111 factorisations.
- **60° → 110° at rest: did not converge.** The tissue was left with 0.887 N unbalanced after 400 iterations, at a node
  near (0.101, 1.180, 0.183) m (`CoupledError::NotConverged`, all ten bodies). **110° is not measured.** That is a
  solver failure on the volume's bodies at large flexion (the same lattice, settings and solver as the default
  channels), for the solver owner. A smaller turn step, or the curl's own time steps instead of `bring`'s static
  parts, are the obvious retries *(judgement)*.

**At 60°** (one way unless stated):

| Vein (wall stations) | At rest: room (× free lumen), held, largest | Flexors 0.30: room, held, largest | 0.30 two way, same step: held, largest |
|---|---|---|---|
| Brachial, medial (12) | 1.00–1.73; 1; 2.1 mmHg | 0.60–2.14; 1; 17.1 | 1; 16.0 |
| Brachial, lateral (27) | 0.14–2.01; 5; 22.7 | −1.24–3.41; 3; 24.6 | 3; 24.6 |
| Radial, medial (17) | 0.64–1.67; 8; 23.4 | 0.67–1.58; 9; 22.1 | 9; 21.7 |
| Radial, lateral (15) | **−14.38**–5.83; 2; 28.9 | −13.88–7.28; 2; 28.9 | 2; 28.9 |
| Ulnar, lateral (4) | 1.06–1.22; 0 | 1.05–1.23; 0 | 0 |
| Ulnar, medial (2) | **−2.22**–3.52; 1; 29.1 | −1.98–3.38; 1; 29.1 | 1; 29.1 |

- Volumes against the supine reference at 60° at rest: brachial 1.135 and 1.097, radial 1.261 and 1.290, ulnar 1.335
  and 1.330.
- **Flexing to 60° holds veins at rest.** It holds 6 brachial and 11 forearm stations, which at 12° were all free
  (rooms 1.20–3.06). Bending the elbow closes the channels' walls before any muscle works.
- **Negative rooms are not physical** (radial lateral to −14.4 × the free lumen, ulnar medial −2.2, brachial lateral
  −1.2 at 0.30). The room is the built room less the walls' movement onto the channel, linear in the nodes
  (`WallChannel`, round 2, 3.1). A wall face that moves onto the channel by more than the channel's radius in the
  carrying bone's frame, or slides along the vein so that its normal no longer faces it, drives the linear room
  through zero.
  - The settle at 12° already printed resting rooms of −0.78 and −1.27 of the built room on the radial pairs' worst
    stations.
  - The held pressures at those stations are capped at the shut lumen (28.9–29.1 mmHg: venous plus 2.6 mmHg), so the
    readings stay bounded. But the station's room is then not a measurement *(derived)*.
  - **Finding for the next vessels round:** the linear room is valid only for small wall motion. At large flexion the
    forearm channels want either the room re-based at each angle (re-settle `WallReader` in the new pose) or the
    walls' contact with the vein's own surface, rather than a projection.
- **Two way against one way at 60°, 0.30, the same step:**
  - the held stations' rooms differ by −2.65 to +4.93 %, as at 12° in round 2: not resolved station by station at
    10 mN;
  - the largest held pressures fall by up to 1.1 mmHg (brachial medial 16.1 → 16.0, radial medial 22.7 → 21.7);
  - the step cost 5 searches, 124 iterations, 235 factorisations and 233 line-search trials, against the one-way
    step's state.
- Site A′ at 60°: the lateral brachial station's room is 1.12 of the free lumen at rest and 1.56–1.81 at 0.30. It is
  not held.

---

## 4. For the tissue owner: the two-way load in the curl (not edited; tissue round 20 owns `tissue_elbow.rs`)

**What is needed.** `veins=two-way` must set the channels between the curl's steps. A channel is a
`biomech::tissue::coupled::WallChannel`, from `WallReader::channels(&veins, &reading)`. The reading comes from
`WallReader::read(&veins, &binding, &elbow.bodies, &elbow.activations, &pose)`. The channels are then set with
`elbow.bodies.tissue.set_channels(..)`. The venous pressure at each station depends on its height, which moves with
the curl, so they must be reset at each step. `TissueElbow::follow` (`crates/biomech_arm/src/tissue_elbow.rs` line
about 1037) hands its per-step callback `&Self`:

```rust
pub fn follow(
    &mut self,
    plan: &CurlPlan,
    mut each: impl FnMut(&ElbowSample, &Self) -> Result<(), ElbowError>,
) -> Result<Vec<ElbowSample>, ElbowError>
```

so the callback cannot call `set_channels`.

**The proposed change** (smallest first):

1. **Change the callback to `&mut Self`**: `mut each: impl FnMut(&ElbowSample, &mut Self) -> Result<(),
   ElbowError>`, called as `each(&sample, self)?` (an implicit reborrow, since no borrow of `self` is live at the
   call).
   - The three callers compile unchanged, because their closures' parameter types are inferred and they only read:
     - `tests/tissue_lift.rs:1131`;
     - `tests/volume_moment.rs:330`;
     - `tests/solver_cost.rs:231`.
   - A run with no channels is the same bit for bit: nothing in `follow` changes.
2. Or, if the owner prefers not to widen the callback, a **pre-step hook**: an `Option<Box<dyn FnMut(&mut
   CoupledTissue, &ArmPose) -> Result<(), CoupledError>>>` field in `TissueElbow`, called just before each step's
   tissue solve. Then `veins=two-way` installs the channel refresh there, and `follow`'s signature is untouched. This is
   cleaner for ownership: the veins never see the controller. It needs the hook to receive the pose and the bodies'
   state that `WallReader::read` takes.
3. Either way, `set_channels` resets the factorisations (round 2, 3.2). A refresh at every 10 ms step costs one fresh
   symbolic analysis per step while any station is held. Refreshing only when the set of held stations changes
   (otherwise updating the venous pressures in place) would avoid it. That would need a `WallChannel::set_venous`, in
   this lane's `coupled/channels.rs`, which this lane can add once (1) or (2) lands.

**Expected effect** (round 2, 3.5): the push opens a held brachial vein by 0.01–0.02 % of its volume. So the curl's
moments should not move measurably. The value of running it is to book the channels' energy in the curl's ledger.

---

## 5. Checks

All checks ran at 45 W, after merging `feature/accurate-arm-baseline` at `a8bdc746` (merge `64fb93c8`). The merge's
conflicts were in `data-requests.md` and `book-pass-numbers.md` (both sides kept) and in the header of
`arm_vessels.rs` (the base's wording kept, naming this round).

- **Workspace tests** (measure profile, `--no-fail-fast`, no `biomech/parallel`): **1,468 passed, 32 failed, 123
  ignored.**
  - **This lane's failures (2), both like-for-like assertions against measurement, left failing:**
    - `nerves` `ulnar_strain_proximal_to_the_cubital_tunnel_with_elbow_flexion`: 6.39 % against 9.3 ± 2.6. It
      replaces round 2's 6.30 %; the same test.
    - `nerves` `ulnar_strain_with_wrist_extension_at_90_degrees_in_mihata_s_specimens`: 0.12 % against 2.8 ± 1.9. New.
  - **The other 30 are not from this lane.** None reads a vessel, a vein or a nerve. They come from the merged base:
    - the 11 comparisons with measurement the integration lane lists (wrist strength ×3, fibre ranges ×3, `grasp`,
      ECU's moment arm, `atlas_arm` Frey-Law 2.03 SD, the index fingertip forces);
    - and, since `26fc146d`, the hand round H2h tests (`hand_h2_grip` ×5: CMC laxity, thumb-tip forces, pinch, the two
      envelopes) and `joint_round20` ×2 (carpal and DRUJ spaces against CT windows);
    - chapter-number tests that later merged rounds moved (`biomech_labs` `arm_part` ×7, `arm_catchup` ×2, `arm`
      `weight_curl…`, `joints` `the_real_elbow…`, `interfaces_remesh` triangles 2,346 against 2,320);
    - `kenoma_desktop` headless `every_lab_renders_as_a_whole_window` (`shot.time > 0`). The vein lab's time logic is
      unchanged, and labcheck renders and plays `vein-tube-law` and `nerve-bed` (below).
  - This lane's other tests pass:
    - `biomech` lib, vessel and coupled: 25/25 (two new: the axis conversion, and the probe test);
    - `tissue_channel_walls` 1/1;
    - `biomech_arm` lib: the nerve 14/14 and vein 4/4;
    - `biomech_labs` `arm_vessels` 9/9 and `arm_nerves` 3/3;
    - `nerves`: 14 of 16, the 2 above failing; Table 5 (new) passes.
- **Ignored measurements run:**
  - `measure_the_deep_veins_on_their_channel_walls`: pass, 2,148 s;
  - `measure_the_deep_veins_through_the_curls_angles`: **failed to converge** turning to 110°, 15,409 s (section 3).
- **Clippy** (`biomech`, `biomech_arm`, `biomech_labs`, all targets, measure profile): clean.
- **rustfmt:** on this lane's files.
- **`arm_builder --check`:** passes.
- **`arm_builder --volume --check`: FAILS, not from this lane.** `tissue-volume.json` differs from a fresh build only
  in the muscle origins' fibre-length rules and areas: for example brachialis 104.2 → 104.3 mm, and a scapular origin
  140.4 → 154.2 mm. Those follow from the merged base's `000ca2ea` ("persad2021's passive curve and the measured
  operating lengths"), which changed `arm.json`'s fibre lengths. This lane changes no generator input. The rebuilt
  files were not committed: they were restored. For the lead: whoever owns `000ca2ea` should regenerate.
- **`python3 tools/book/sources.py check`:** 2,342 sources ok.
- **`./book/build.sh`:** built. There are no KaTeX errors in `arm/vessels.html` or `arm/nerves.html`. The only warning
  is mdbook-katex's version note.
- **`node tools/labcheck/labcheck.mjs`:** 112 laboratories, 0 failed, `vein-tube-law` and `nerve-bed` included.
- **Proofs:** not touched.

---

## 6. For the lead

1. **Mihata: the fix is in the path, not the bed.** The gauge's ends are both on the humerus, and the no-slide bound is
   0. Proposal for the anatomy or nerves lane: place the start of the nerve's retro-epicondylar course (a station or
   wrap that lengthens with flexion) above the tunnel station, from a measured course. Candidates: the arcade-to-tunnel
   geometry in `patra2026` and `ferremartinez2023`, and Mihata's own bead positions (data request: the authors). Do
   not tune it to Mihata. The Table 3 and Table 4 assertions stay failing until then.
2. **The 8 % in situ strain against Mihata's −4.6 % from slack in extension.** The model has no waviness. Mihata's
   absolute strains are a second measured target, printed only. Should they become a target once waviness is modelled
   (R31a section 4, item 7)?
3. **R40a's 36.9 % is not like for like** (section 2.3). The like-for-like distension falls from 30.9 to 29.4 % and
   still passes. The tissue pressure shifts only collapse and the held pressures (by +2.03 mmHg).
4. **Data requests** (added to `data-requests.md`):
   - `halliwill1999` in full (subjects; whether the relation holds below 10 mmHg cuff, where the law's zero lies at
     2.45 mmHg);
   - a modern full-text measurement of the tissue pressure about a deep arm vein (`ryder1944` is 1944, forearm,
     subcutaneous);
   - Cappelletti's probe distance (already listed).
5. **The sweep's 110° failure (solver owner).** Turning the volume's bodies at rest from 60° to 110° in 1° static
   parts fails to converge (0.887 N after 400 iterations). Retry with a smaller turn step, or through the curl's own
   time steps. Until then the forearm pairs' channels are measured only to 60°.
6. **The linear room breaks at large flexion (next vessels round).** At 60° the forearm pairs' rooms go negative (to
   −14.4 × the free lumen). Re-base the room at each angle, or read the walls' contact with the vein's own surface.
   The held pressures stay bounded at the shut lumen, so no reading blows up, but those stations' rooms are not
   measurements.
7. **`arm_builder --volume --check` fails on the merged base** (`000ca2ea`'s fibre lengths). This lane did not
   regenerate it.
8. **The stress-recovery fix (one volume law per aggregate, R34a)** was not started, as instructed.

## Sources

No new registry entry. The ids used:
- nerves: `gray1918`, `carlan2007`, `qawasmi2023rn`, `jenkins2021`, `won2011`, `caetano2017pt`, `sharma2022pt`,
  `mihata2025`, `suwannaphisit2021`, `kleinrensink1995`, `patel1998`, `cdc-normal-rom`, `moromizato2016`;
- veins: `oue2017`, `halliwill1999`, `ryder1944`, `wiig1983` (replaced), `shoemaker1999`, `thalhammer2007`,
  `cappelletti2022`, `shima1992`.

**Register:**
- `code.toml`: new `TISSUE_PRESSURE` (ryder1944 used, wiig1983 not) and `HALLIWILL_SLOPE`; `INTERSTITIAL` 0 → 2.03
  mmHg; the `oue2017_brachial` and `REFERENCE_VENOUS_PRESSURE_MMHG` entries say how the axis is converted.
- `gaps.toml`: rank 22 note.
