# Hand round H2q: why the gathered pinches meet only at the thumb CMC's flexion end; the squeeze test's share; FPB's path continuity

Lane H, round H2q, 2026-11-30. Base: `feature/accurate-arm-baseline` at `1fda5f60` (H2p merged; own-mesh stage 3 merged), fast-forwarded. Inputs read: `hand-h2p.md`, `hand-h2o.md`, `hand-h2m.md`, `hand-h2l.md` (the continuity fix), `data-requests.md` 1.H2m–1.H2p and the roadmap. The lead's three decisions on H2p were carried out in the order given.

One research helper searched for measured hand segment lengths by sex, `cooney1981`'s zero and its other joints, a measured three-jaw chuck, the radial sesamoid and FPB's insertion, and in-vivo FDP:FDS ratios. Its downloads are in git-ignored `local/research-data/h2q-helper/`; none is committed. H2q re-read `kalshoven2024`'s methods itself (the PMC manuscript H2h saved) and took every new citation from its Crossref record. Two of the helper's working titles were wrong (`zouzias2011` is a paper on treating hyperextension, whose abstract gives the volar plate's anatomy; `xu2024` is on dorsal dislocation). Both are corrected in `reference/sources/hand-h2q.toml`.

**Labels.**
- *Measured*: a source's number, or a number this round's runs printed (`cargo test --profile measure`).
- *Derived*: computed from measured numbers by a stated rule.
- *Judged*: no source gives it.

**Timing.** The CPU limit was 45 W throughout. No solver cost or wall time is compared.

**Terms.**
- **Joint coordinate system (JCS)**: Grood and Suntay's way of giving a joint's posture as three successive turns. For the thumb CMC: flexion about the trapezium's radial axis (Z), then abduction about the axis square to Z and to the metacarpal (the "floating" axis), then rotation about the metacarpal's own length (Y). The trapezial frame is `halilaj2013`'s: +X volar, +Y proximal, +Z radial. These are the *measured angles* below.
- **The model's coordinates**: turns about `crisco2015`'s two kinematic axes (FE, then AA), then about the metacarpal's length.
- **Gathered posture**: a pinch posture whose joints come from different studies.
- **Collapse motion**: H2m's Farkas certificate. It is a virtual motion that no muscle with capacity resists while the pinch's load does work.

## Summary

| Task | Outcome |
|---|---|
| 1. The cause: geometry? | **No.** At each gathered posture the least change of the thumb's and touched fingers' link lengths that closes the pads' gap is 33–79 mm per link (chuck) and 125–198 mm (key). Links scatter by 2–5 mm SD. The model's links are close to measured hands (section 1.2). The one study that measured a whole pinch, `goislard2014`, fits within 0.30 of its SDs. |
| 1. The cause: how postures are combined? | **Yes, in two ways.** (a) **Frame fault, fixed.** The measured CMC angles (`cooney1981`'s postures, `kalshoven2024`'s ranges and stiffness) are JCS Euler angles. The model set them as its coordinates, which turn about Crisco's oblique axes. That put Cooney's tip-pinch metacarpal 13.4° from where he measured it. It also put Kalshoven's 35.47° flexion stop where the *coordinate* reached 35.47°, a measured flexion of about 31°. (b) **Gathering, not fixable in the anatomy.** Each borrowed joint adds a gap: the chuck's thumb IP (−12°, from a submaximal tripod pick-up) where the fingers' own study flexed it 46.8°; the middle finger judged equal to the index; Cooney's CMC with another study's digits. Even in the corrected frame the chuck meets only at Kalshoven's measured flexion end. |
| 1. Anatomy changed | **The CMC's flexion and abduction laws are now of the measured JCS angles** (`biomech_arm::hand::CmcAngles`; spec `jcs = true`). The builder lays Crisco's axes in the trapezial frame. Each law loads all three CMC coordinates by its angle's slope, so the moments stay the energy's slopes. Each coordinate's range is where it, moved alone, brings its angle to Kalshoven's ends: flexion −40.42 to +39.83°, abduction −48.28 to +32.45° (derived). Pinch postures are set at the measured angles exactly. The posture search holds the CMC within the measured angle ranges. The rotation law stays on its coordinate (H2e's decision). |
| 1. Pinches | **Tip 0.16 kg (−2.61 SD)**, inside the range, 1.6 N held unrestrained (0.21 kg, −2.59, in H2p). **Chuck 0.88 kg (−2.89 SD)**, at Kalshoven's measured flexion end (1.06 N·m carried), nothing unrestrained (0.67 kg at the coordinate's stop in H2p). **Key 0.72 kg (−3.29 SD)**, meeting *inside* the range (flexion 26.1°) and holding 0.32 kg unrestrained (no collapse motion), but its CMC abduction ends 5.5 of Cooney's SD from his. All fail; none is a pass. |
| 2. The squeeze test with FDP:FDS held at 1.6 | **3.58 N/N, inside 1.5–3.9. The pass stands.** Free least squared activation gives 3.62 N/N at FDP:FDS 2.30. FDS's and FDP's knuckle levers (12.4, 11.5 mm) are nearly equal, so the share hardly changes their sum. New test `grasp::the_squeeze_with_fdp_to_fds_held_at_the_measured_ratio` (passes). The default criterion is unchanged. |
| 3. FPB continuity | **Fixed in the anatomy.** FPB's path ended 4 mm past the MCP's centre (the generic lead), inside the metacarpal's head. It now ends at its insertion on the proximal phalanx's base, 7.28 mm past the centre: the CT's head radius 6.78 × 1.0745, derived. The donor's measured insertion is "the proximal phalanx's base" (`mirakhorlo2016data`). The radial sesamoid FPB runs into lies 2.2 (0.2) mm proximal of that base (`zouzias2011`, abstract) and moves with the phalanx (`xu2024`, 30 M, 30 F). `hand_h2k`: 1,492 sweeps, **0 breaks**. `wrap.rs` is untouched. No pinch moved. |
| 4. Tests | See section 4. T-P3 counts 0 of 10: the key dorsal push (13.1 N, +0.95 SD) is inside 1 SD only because the CMC yields 40° into adduction, to within 3.4° of its measured end, under a restraint `valerio2024` finds far too soft (a fault pass). T-P4 −1.93 SD, T-P5 −1.74 SD, `valerio2024` +2.0 to +13.4 SD: all fail, worse or similar. Grip tests unchanged. |
| Default | **H1 stays the default.** Only arm.json's `hand` key changed. |

## 1. Why every gathered pinch needs the CMC's flexion stop

### 1.1 The trace (`hand_h2_grip::why_the_gathered_pinches_meet_only_at_the_cmcs_flexion_stop`, an ignored diagnosis; measured)

For each pinch at its gathered posture, the test prints three things:
- the gap left between the pads;
- the least change of link lengths that would close it (each link moves the pulp only along itself; minimum norm);
- where the least change of angle meets the pads.

Final model:

| Pinch | Gap at the gathered posture | Least link-length change, mm | Met at (CMC, measured angles, °) | Posture's CMC |
|---|---|---|---|---|
| Tip (`goislard2014`, one study) | 6.2 mm | MC1 −7, PP 0, DP +7; index −2, −2, +2 | 10.6, −5.0, 19.7, inside | 8.8, −6.2, 18.7 |
| Chuck (five studies) | 51.5 mm | MC1 −79, PP +68, DP −33; index −7, −25, −10; middle −20, −14, +21 | 35.5 (the measured end), 3.2, 28.8 | 28.0, −18.2, 18.7 |
| Key (three studies) | 37.1 mm | MC1 +125, PP −198, DP +155 | 26.1, 4.5, 25.0, inside | 20.5, −23.2, 13.6 |
| Chuck, the thumb's MCP and IP from `shimawaki2020` (the fingers' study) | 37.2 mm | up to 18 mm per link | 32.3, 1.9, −3.1, inside, but the contact 119° round the thumb pad (on the nail's side) | 28.0, −18.2, 18.7 |
| `shimawaki2020`'s tip pinch (thumb MCP, IP and index from one study) with Cooney's CMC | 20.7 mm | up to 11 mm | 23.8, −0.9, 6.3, inside (0.3, 1.7 and 1.4 of Cooney's SD from his) | 28.0, −18.2, 18.7 |

**Reading.**
- A link's length can only slide the pulp along that link. The chuck's and key's gaps lie across the links, so closing them would need links 30–200 mm longer or shorter. That is far outside any measured spread (section 1.2). The geometry does not cause the stop dependence.
- The gaps are made by borrowing:
  - The chuck's thumb IP, −12° (hyperextended), comes from `curran2019`'s submaximal tripod pick-up. In the light tip pinch whose fingers the chuck takes (`shimawaki2020`), the same hands flexed the IP 46.8°. Taking that study's thumb MCP and IP closes 14 of the 51.5 mm.
  - `shimawaki2020`'s own two digits with Cooney's CMC leave 20.7 mm. They then meet inside the range, with the CMC within 1.7 of Cooney's SD.
  - The other 16 mm come from the middle finger (judged equal to the index) and the third jaw.
- The key pinch's CMC ends 27.7° of abduction from Cooney's lateral pinch (SD 5). Its index (`chao1989`) and thumb (`valerocuevas2003`) come from other people.
- `cooney1981`'s "lateral pinch" is its *resting* position (helper; Table III), measured "comfortably", not at maximal effort. Its MCP and IP are given only as "10 to 15°" at rest.

### 1.2 The links against measured hands (measured; helper's sources)

| Link, mm | Model (joint centre to joint centre; the last to the tip landmark) | `buryanov2010` (66 adults, sex not reported; radiographic bone lengths) |
|---|---|---|
| Thumb metacarpal | 43.2 (Crisco's FE axis to the MCP's centre) | 46.2 (3.9) |
| Thumb proximal / distal | 33.7 / 26.4 | 31.6 (3.1) / 21.7 (1.6) |
| Index proximal / middle / distal | 46.1 / 24.6 / 20.7 | 39.8 (4.9) / 22.4 (2.5) / 15.8 (2.3) |
| Middle proximal / middle / distal | 51.5 / 30.2 / 21.4 | 44.6 (3.8) / 26.3 (3.0) / 17.4 (1.9) |

- The model's lengths are the CT hands' (`andreassen2026data`, 1 M, 2 F, the sexes weighted equally) scaled by 1.0745 to the atlas's third metacarpal. They are joint-centre lengths. Bone lengths are shorter by about the next joint's head radius, which accounts for most of the difference (judged).
- Ratios do not depend on scale. `hamilton2002` (abstract; joint centres from dissection) gives knuckle-to-PIP : PIP-to-tip = 1.0 in every finger; the model has 1.02 (index) and 1.00 (middle). It gives PIP-to-DIP : DIP-to-tip ≈ 1.3; the model has 1.19 and 1.41.
- `greiner1991` (1,304 women, 1,003 men) gives crease-to-crease surface lengths: thumb over index 0.91 (women), 0.93 (men). These are not comparable with joint centres.
- **Sex:** `buryanov2010` and `hamilton2002` do not report it. `greiner1991` splits by sex, but its lengths are surface ones. A joint-centre table by sex (`buchholz1992`) is a data request.
- **Other geometry:** the CMC's axes lie inside Crisco's spread (H2i), the metacarpal's seat matches the Brown database (H2k: 0.54 against 0.57 (0.25) mm), and the MCP axes are the CT's.

### 1.3 The frame fault (derived; `kalshoven2024` methods re-read in full by H2q)

`kalshoven2024`'s methods state the joint coordinate system: "the TCS flexion/extension axis (Z axis), the MCS internal/external rotation axis (Y axis), and a floating abduction/adduction rotation axis (X axis) perpendicular to the Y and Z axes (Grood and Suntay, 1983)". The frames are `halilaj2013`'s: +X volar, +Y proximal, +Z radial. `cooney1981` (helper, full) gives Euler angles from the "mid-position", where the metacarpal's and trapezium's long axes are colinear. Negative signs mean extension, adduction or supination.

The model's FE axis, in that frame at the CMC's zero, is (−0.424, 0.358, 0.832). It lies 27° from Z in the X–Z plane and is raised 21°. The AA axis is (−0.904, 0.422, 0.065). The model's assembled axes match (FE–AA angle 54.01°; each along the long axis 0.358 and 0.422).

| | Measured angles (flexion, abduction, rotation), ° | Through H2p set as coordinates | which is, in measured angles | Exact coordinates |
|---|---|---|---|---|
| `cooney1981` tip pinch | 28.0, −18.2, 18.7 | 28.0, −18.2, 16.3 | 20.9, −6.7, 20.7 (13.4° off) | 40.9, −34.5, 14.0 |
| `cooney1981` lateral (rest) | 20.5, −23.2, 13.6 | 20.5, −23.2, 16.0 | 14.8, −13.4, 14.8 (11.2° off) | 29.6, −37.0, 16.0 |
| `goislard2014` pulp | 8.8, −6.2, 18.7 | 8.8, −6.2, 18.1 | 6.8, −2.1, 18.9 (4.6° off) | 11.7, −12.0, 19.1 |

At the coordinate's old stop (35.47°, abduction 0) the measured flexion is 31.4° and the measured abduction 11.0°. The pinches have leaned on that stop since H2m. It was about 4° short of Kalshoven's measured end, and in another direction.

**The change.** In `crates/biomech_arm/src/hand.rs`:
- `CmcAngles` gives the measured angles of the coordinates, their slopes and the inverse.
- `JcsArgument` on a `JointMomentDefinition` makes a law of a measured angle.
- `JointMoment` loads each CMC coordinate by moment × slope.

In `crates/arm_builder/src/hand.rs` the builder lays the axes in the trapezial frame and checks that the axial rotation is about +Y. It derives the coordinates' ranges and emits `jcs` for `[[hand.passive]]` entries marked `jcs = true` (flexion and abduction). The tests' restraint (`CmcLaw`, `cmc_passive`, the LP's free mode and `deflected`) uses the same slopes. **Not changed:** the axial rotation's law stays on its coordinate (H2e: the axes' conjunct rotation is in-vivo motion and is not resisted; whether the living joint resists it is a data request). The judged "middle of the range" rule for the thenar muscles' operating lengths now uses the derived coordinate ranges. The middles moved from +1.51° to −0.30° (flexion) and from −7.21° to −7.92° (abduction), so the thenar muscles' slack lengths moved a little.

### 1.4 What the change did to the pinches (measured, measure profile)

| Pinch | H2p | Postures in exact angles only | **H2q (laws in the measured angles too)** |
|---|---|---|---|
| Tip | 0.21 kg (−2.59) | 0.16 kg (−2.62) | **0.16 kg (−2.61)**, CMC 10.6 / −5.0 / 19.7°, every joint within 0.30 SD, 1.6 N unrestrained |
| Chuck | 0.67 kg (−2.98), coordinate at its stop, 30-round cap | 0.47 kg (−3.06), coordinate at its stop | **0.88 kg (−2.89)**, at the measured flexion end, 1.063 N·m carried; abduction 3.2°, 2.1 of Cooney's SD from his; 0 N unrestrained |
| Key | 0.71 kg (−3.29), at the coordinate's stop | 0.72 kg (−3.29), inside | **0.72 kg (−3.29)**, inside (flexion 26.1°, 0.266 N·m), 3.1 N unrestrained |

- The tip pinch's posed-restraint LP returns no solution in the final model (printed NaN).
  - The free LP finds the posed moments at 1.6 N in 2 rounds.
  - This is a numerical quirk of the posed form; it changes no verdict. Before, posed and unrestrained both gave 2.0 N.
- The chuck's pass would rest on a stop either way. By the fault-pass rule it would not count, but it fails anyway (−2.89 SD).
- The key pinch no longer needs the stop, so it is now an honest failure:
  - it holds 0.32 kg on muscles alone;
  - the restraint adds 0.40 kg, well inside its range.

## 2. The squeeze test with FDP:FDS held at the measured ratio

`grasp::held_weight_shares` is shared by both tests. It computes least squared activation with an optional Lagrange constraint F_FDP = r · F_FDS. With r = 1.6 (`kursa2005`, full: the index's FDP 2.4 (0.7) and FDS 1.5 (1.0) N per newton of tip force; 10 women and 5 men; a fingertip press, not a grip; the 1.6 is a ratio of means, derived) the result is:

| | FDS (two parts), N | FDP, N | Interossei, N | FDP:FDS | FDS + FDP per newton |
|---|---|---|---|---|---|
| Free (the test's criterion) | 21.5 | 49.5 | 26.5 | 2.30 | **3.62** |
| Held at 1.6 (sensitivity) | 27.0 | 43.2 | 27.2 | 1.60 | **3.58** |

Both lie inside R18e's 1.5–3.9. **The pass stands**: it does not rest on the share. No in-vivo FDP:FDS in a power grip exists (helper): `schuind1992` gives about 4.6 in a tip pinch (5 patients), and `dennerlein1998` gives FDS only.

## 3. FPB's path continuity (`hand_h2k::every_hand_path_is_continuous_over_every_joint_it_crosses`)

- **Cause** (as in H2l). FPB's held MCP pulley had points 4 mm either side of the joint's centre at 6.3 mm from the axis. The after point, on the phalanx, lay inside the metacarpal's head. At 17.8° of abduction the abduction offset (8.7 mm) tilts the cord. The two points then came level at 59.4–59.65° of flexion, inside the 60° range, and the held cord's length jumped by twice its rise.
- **Anatomy** (helper; the sources table): FPB runs into the radial sesamoid in 64 % of 25 thumbs (`balaji2020`, 9 M, 4 F). The sesamoid lies 2.2 (0.2) mm proximal of the proximal phalanx's base (`zouzias2011`, 11 cadavers, abstract), its distal edge 1.4 (F) to 2.1 (M) mm proximal of the joint space (`xu2024`). It moves with the phalanx (inferred from its fixed distance and its displacement in dislocation). The donor's measured insertion is the phalanx's base.
- **Built** (derived): `IntrinsicSpec.held` (as H2l's `HandTendonSpec.held`). Both heads get `held = { mcp_flexion = { after_share = 0.216 } }`: the base, at the head's radius past the joint's centre, 6.78 mm (CT volar floor) × 1.0745 = 7.28 mm of the phalanx's 33.71 mm. The point before the joint keeps the generic 4 mm (judged: FPB has no sheath there). No data gives FPB's insertion distance itself (data request).
- **Result:** 1,492 sweeps, 0 breaks. The three `hand_h2k` tests pass. The pinch numbers did not change at their printed digits.

## 4. Tests and checks

All runs used the measure profile at 45 W.

**Hand tests on the final model** (`grasp`, `hand_h2`, `hand_h2k`, `hand_h2_grip`):
- `grasp`: 12 passed, 1 failed (`mogk2003`, 12.3 % against 43.6 %, unchanged), 1 ignored. The new held-ratio test passes. Grip 434 N (+0.24 SD) and 360 N at 40°, unchanged.
- `hand_h2`: 11 passed, 1 failed (T-F2, unchanged).
- `hand_h2k`: 3 passed (**the path check passes**).
- `hand_h2_grip`: 6 passed, 5 failed, 2 ignored (the export and the new diagnosis):
  - pinches (section 1.4);
  - T-P3: **0 of 10 counted**. The key dorsal push, 13.1 N (+0.95 SD), lies within 1 SD, but nothing holds it without the CMC's restraint. The CMC yields to flexion 18.6°, adduction 39.8° (Kalshoven's end 43.16°, its wall 38.16°) and rotation −5.8°. That is 40° of yield under a 13 N push, where living thumbs yield 7° under 11 N (`valerio2024`, +13.4 SD in adduction). By the fault-pass rule it is not counted. The others are key palmar 4.6, distal 9.4, medial 6.0, lateral 9.8; opposition dorsal 15.6 (+1.51), palmar 6.8, distal 1.0, medial 0.6, lateral 6.4 N. In H2p none was counted: 6.0 to 52.4 N, the key distal cell at the 30-round cap;
  - T-P4 5,704 N² (**−1.93 SD**; −1.73 in H2p);
  - T-P5 2,901 N², 50.9 % (**−1.74 SD**; −1.66);
  - `valerio2024` 0.375 / 0.384 / 0.790 / 0.516 rad (**+9.17 / +2.04 / +13.40 / +4.61 SD**; +11.3 / +3.0 / +13.3 / +4.6);
  - the H2 grip on the phalanges 339 N (−0.48 SD), unchanged.
- No measured test was loosened. Nothing was re-pinned in these files.

**Workspace** (`cargo test --profile measure --workspace --no-fail-fast`, the final model before the hand-back merge): **1,510 passed, 35 failed, 130 ignored.**
- The 35 are H2p's 36 after its merge with LG1, less `hand_h2k::every_hand_path_is_continuous_over_every_joint_it_crosses`, which now passes:
  - `atlas_arm` ×3 (Frey-Law; Pinter ×2); `atlas_forearm` ×7; `atlas_shoulder` ×1 (`shoulder_fibre_lengths_over_the_ranges_of_motion`);
  - `carpus_round4` (ECU); `carpus_round5` (FCU at 20°); `carpus_round6` ×2; `flexor_sharing` ×4;
  - `grasp` ×1 (`mogk2003`, 12.3 %); `biomech_labs::arm_catchup` ×1 (`bhardwaj2011`, 5.7 %);
  - `hand_h2` (T-F2); `hand_h2_grip` ×5 (pinches, T-P3, T-P4, T-P5, `valerio2024`, with H2q's numbers);
  - `joint_round20` ×2; `nerves` ×2;
  - LG1's three measured elbow failures (`joints` ×2, `real_elbow` ×1);
  - `kenoma_desktop::headless::every_lab_renders_as_a_whole_window` (environmental).
- New: `grasp::the_squeeze_with_fdp_to_fds_held_at_the_measured_ratio` (passes); `hand_h2_grip::why_the_gathered_pinches_meet_only_at_the_cmcs_flexion_stop` (ignored, a diagnosis).
- No chapter-number test moved (only arm.json's `hand` key changed), so nothing was re-pinned.
- So 34 fail against measurement and 1 is the desktop check. The construction check no longer fails.

**Other checks:**
- `cargo clippy --profile measure -p biomech_arm -p arm_builder -p biomech_labs --all-targets -- -D warnings`: clean.
- rustfmt: this round's four Rust files are clean. `cargo fmt` on the packages would also reformat another lane's `crates/arm_builder/src/elbow/seating.rs`; that change was reverted and not committed.
- `arm_builder --check`: passes. `--volume --check`: not run (the volume does not read the hand).
- `python3 tools/book/sources.py check`: 2,526 sources ok.
- `./book/build.sh`: built. `node tools/labcheck/labcheck.mjs`: 113 laboratories, 0 failed.
- Proofs: not touched (`Grasp.lean` does not read the thumb).

## 5. For the owner and the lead

1. **The gathered pinches cannot be fixed in the anatomy.** The geometry is excluded (section 1.1). The frame fault is fixed, and with it the chuck meets at the CMC's *measured* end rather than a misplaced one. What remains is the gathering itself. The next step is one study's whole chuck and key pinch (data requests 1.H2q; `arauz2017`, `lee2016jung` from 1.H2p). A real choice for the lead: until then, should the chuck take its thumb's MCP and IP from `shimawaki2020` (the same hands as its fingers; light pinch) instead of `gryson2023` and `curran2019` (maximal or tripod, other hands)? The gap falls 51.5 → 37.2 mm, but the contact then sits on the nail's side, so it is not adopted here.
2. **The squeeze test's pass stands** at the measured share (3.58 N/N).
3. **The CMC's axial-rotation law** is the one law still on a coordinate. Kalshoven measured it in the same JCS. Moving it would resist the axes' conjunct rotation, which H2e judged in-vivo motion. This needs a measurement (data request), not a choice.
4. **T-P3's key dorsal cell is within 1 SD but not counted.** It rests on the CMC yielding to near its measured adduction end under a cadaver restraint that is far softer than living thumbs. The cell's assertion still passes within the failing test, which fails on its other nine cells.

## Sources

**New** (`reference/sources/hand-h2q.toml`; citations from Crossref): `buryanov2010`, `greiner1991` (no DOI), `hamilton2002`, `zouzias2011`, `xu2024`, `balaji2020`, `dennerlein1998`.

**Used, already registered:** `kalshoven2024` (methods re-read), `cooney1981`, `halilaj2013`, `crisco2015`, `goislard2014`, `shimawaki2020`, `curran2019`, `gryson2023`, `chao1989`, `valerocuevas2003`, `mirakhorlo2016data`, `andreassen2026data`, `kursa2005`, `schuind1992`, `massywestropp2023`, `li2004block`, `valerio2024`, `mogk2003`.

**Read by the helper, not registered (leads):** `cooney1977` (abstract; its joint-angle table unread), `buchholz1992` (blocked), `jahn2013`, `jarquebou2020` (an open glove dataset, CC BY-SA; data request), Alabi 2020 (403), `edsfeldt2015`, Zhou 2024 (J Bionic Eng; thumb IP in tip pinch 67.2 (8.4)°, snippet only).

**After merging the base** (`274d9af2`: tissue lane S1, research round R44a). The only conflict was the append-only `book-pass-numbers.md`; both sides were kept. The merge changed no hand file and not arm.json.
- `arm_builder --check`: passes.
- `grasp`, `hand_h2`, `hand_h2k` and `hand_h2_grip`: the same failures by name, with the same numbers (pinches 0.16 / 0.88 / 0.72 kg; T-P4 −1.93, T-P5 −1.74 SD; the path check passes).
- `sources.py check`: 2,534 sources ok. `./book/build.sh`: built.
- The full workspace was not re-run after the merge.
