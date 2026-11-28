# Soft-tissue round ST1: the intermuscular filler as the elbow bodies' pair laws, and the bursae

Soft-tissue lane, round ST1, 2026-11-28. Base `feature/accurate-arm-baseline` at `af85a62f` (tissue round 19 and F0 merged). Brief: build R25a's round ST1 (`r25a-soft-tissue-design.md` section 3.1 and 3.8, the build table of section 6): the filler along the shafts as F0's per-pair sliding interface law with R25a's k_t 2 × 10⁶ Pa/m and τ_max 300 Pa (re-derived), septa and fleshy origins bonded, the bursae as interface laws on their pairs; staged; validated against R25a section 4's like-for-like targets; made the default if it meets them; the 2 kg curl's claims, contact checks and cost reported.

**Labels.** *Measured* is a number this round's runs printed (logs in the worktree's `target/st1/`, not committed). **(judgement)** marks a reading no measurement decides. *(our arithmetic)* marks a number computed here, in `tools/research/st1/st1_checks.py` (25 values, all agree). Registry ids are in `reference/sources/`. Machine load 12–25 from other lanes throughout; wall times are for the record.

**Jargon.**
- *Pair law*: the law that holds two neighbouring bodies' surfaces together (F0's `CoupledTissue::set_pair_law`).
- *Tied normal*: the surfaces may not part or press into each other (an equality on the gap).
- *Saturating shear (S T1)*: a shear traction τ_max tanh(k_t s / τ_max) against the slip s: stiff (k_t) for the first fraction of a millimetre, never more than τ_max.
- *Tether*: this round's law, the saturating shear alone, with the pair's contact keeping the normal.
- *Bursa*: a closed synovial sac that lets a tendon or the skin glide over bone.

## Summary

| Item | Outcome |
|---|---|
| Constants | **Re-derived and kept** (derived): k_t 2 × 10⁶ Pa/m (the four estimates' geometric mean 2.7 × 10⁶, lowered for the two upper bounds; the two that are not bounds give 2.5 × 10⁶), τ_max 300 Pa (three routes' centres 329 Pa). **The code still had R13c's 10⁶; now 2 × 10⁶.** `yoshitake2018`: abstract only (full text refused to tools), direction of coupling, no numbers; registered |
| Law | **A tether** (`InterfaceLaw::Tethered`): R14i's saturating shear with the pair's contact as the normal, not R25a's tied normal, which fails on the atlas's rest gaps (judgement, section 2.1). Tested against the tied-normal law on F0's blocks: 0.4 % apart |
| Pairs | 11 tethered pairs of the nine bodies (biceps heads, biceps on brachialis, brachioradialis on brachialis and ECRL, pronator teres, the triceps heads); 3 pairs across the septa and the fleshy origins as they were (bound); the subtendinous and bicipitoradial bursae as frictionless contact on their bones (no arm bursa friction is measured; synovium 0.042, tendon in pulley 0.016) |
| Curl, pre-merge, 30 W (A on / B off) | **MET both:** 0.15° / 0.06° off, stray 1.19° / 1.11°, contact 0.40 / 0.48 / 0.37 mm against 0.40 / 0.40 / 0.40; **cost ×1.04–1.12 in counts (×1.08 iterations)**, ×1.13 step time: inside R25a's ×1.0–1.5 |
| Curl, merged, 45 W (C on) | **MET**, 0.07° off, stray 0.96°, contact under 0.4 mm; re-recorded. The off run (D) stopped at 0.74 s for the owner: to there the filler took 0.89 of its iterations |
| T-I2 | passive moment −4.7 (20°) and −10.7 mN·m (50°): within R14f's 12 mN·m bound |
| T-I1 | the volume's filler 0.052 against the nine donors' 0.048 (+0.2 SD): passes; the atlas bodies' void 0.13 (+4.3 SD) |
| T-I3 | sleeve over biceps 30.7–33.8 mmHg (A) in 30–49; on the merged base the short head reads 22.7 |
| Biceps–brachialis slip (no measurement exists) | tethered points 17.2 mm mean; bellies' shortening differs by 22.8 mm; anatomy's demand 25.1 mm (Murray's moment arms); the face's pull 0.29 N, saturated |
| T-B1 | **fails in near-extension:** the tendon lies 4–7.5 mm off the olecranon tip at 20–45° (atlas geometry), on it from about 65° |
| Default | **On** (`BodySettings::filler`): the curl met with its checks, T-I2 and T-I3 hold |
| Checks | workspace 1,409 passed, 34 failed (1 this round's: the sliding-strips lab's chapter number); clippy, builder checks, sources, book, labcheck pass. After the last merge: not run |

## 1. The constants, re-derived

`tools/research/st1/st1_checks.py` section A rebuilds R14i section 5.1's two numbers from the inputs R14i read (each estimate's depth as R14i recorded it):

| Estimate | Basis | Value |
|---|---|---|
| `iatridis2003` (abstract) | rat subcutis E 2.75 kPa, G = E/3, over a 0.3 mm layer | 3.1 × 10⁶ Pa/m |
| `osamura2007` (abstract) | human carpal-tunnel loose tissue (SSCT) G 2.7 kPa over 0.48 mm (thickness unverified); an upper analogue | 5.6 × 10⁶ |
| `bernabei2016` (full) | rat intermuscular pathway 239.8 mN/mm over 50–150 mm² (area assumed); active, so an upper bound | 1.6–4.8 × 10⁶ |
| MR-elastography slip bound (R14i 3.3, derived) | clear slip at 30–90 Hz in `hojo2024`/`hojo2026` fits k_t ≲ 2–3 × 10⁶ | 2 × 10⁶ |
| **Geometric mean** (low ends of the ranges) | R14i's 2.7 × 10⁶, reproduced (2.72 × 10⁶) | |
| with each range's centre | | 3.3 × 10⁶ |
| of the two that are not upper bounds (iatridis, MRE) | | 2.5 × 10⁶ |

- **k_t = 2 × 10⁶ Pa/m stands** (derived; range 5 × 10⁵–10⁷): R14i lowered the 2.7 × 10⁶ mean for its two upper bounds, and the two estimates that are not upper bounds give 2.5 × 10⁶. **The code had R13c's 10⁶** (`LOOSE_TISSUE_SHEAR_STIFFNESS`), never moved to R14i's value; it is now 2 × 10⁶. It hardly matters in the arm: the law saturates at τ_max/k_t = 0.15 mm, and past 0.45 mm it is within 0.5 % of τ_max.
- **τ_max = 300 Pa stands** (derived; 30–1000): three routes, each an upper bound (a force at most so large spread over an assumed area): `tian2012` (abstract) 333–1000 Pa, `diong2019` (full) 47–140 Pa (central), `bernabei2016` passive 442–1325 Pa. The geometric mean of their centres is **329 Pa** *(our arithmetic)*.
- **`yoshitake2018`** (13 young men, shear-wave elastography of biceps and brachialis with the forearm turned at elbow 100° and 160°): the full text could not be read (the publisher's page is closed; the accepted manuscript on CORE refused automated fetches, HTTP 403). The abstract, read through NCBI E-utilities and now registered, gives the direction (brachialis softer as biceps is stretched by pronation, most distally at 160°) and no numbers. It supports a coupling across the biceps–brachialis face but cannot set or check k_t or τ_max, and R25a's T-I4 needs forearm rotation in the tissue runs in any case. It stays a lead and stays on `data-requests.md`.

## 2. What was built

### 2.1 The law: a tether, not a tied normal (judgement)

R25a section 3.1 asks for S T1 as R13c and R14i wrote it: a **tied normal** with the saturating shear. On the elbow's bodies that is the law round P10 built and that failed on the atlas's surfaces: each point keeps the gap or overlap it had at rest, and after tens of millimetres of slip it lies over a part of its neighbour where the gap is different, so the tied normal pulls or pushes it back to its old gap (P10 measured pressures up to 1.9 MPa; `book/src/interfaces/interface-laws.md`). R25a itself leaves the pairs the atlas draws more than about 2 mm apart in contact "until the volume surfaces close them". The surfaces the committed curl runs on are the atlas's (`tissue.json`); this round measured how open they are where the tendon should lie on bone (section 4.3: 4–7 mm at 20–45°).

So the filler is built as a **tether** (`InterfaceLaw::Tethered`, `PairLaw::LooseTether`, `loose_tether` in the table): **R14i's saturating shear on the slip from each point's anchor, with no normal term, while the pair keeps the contact that keeps it apart, both ways.** Where the surfaces touch, this is S T1 with a unilateral normal instead of a tied one; where they part, the loose tissue's pull is at most τ_max. The tied-normal law stays in the code (`sliding_loose`) for the volume's gap-free shared surfaces.
- A test (`biomech/tests/tissue_pair_laws.rs`, `a_tethered_pair_keeps_its_contact_and_adds_the_loose_tissues_bounded_shear`): on F0's sheared blocks the tether holds the slider back by 3.288 × 10⁻² N against the tied normal's 3.302 × 10⁻² N with the same shear (0.4 % apart), below the limit τ_max × face = 6.0 × 10⁻² N, and its own account of its shear (3.238 × 10⁻² N) is what holds the slider (the contact alone holds 3 × 10⁻¹² N).
- The two existing pair-law tests pass with k_t 2 × 10⁶ (the saturating law's hold moves from F0's 2.96 × 10⁻² to 3.30 × 10⁻² N, within the asserted limit).

### 2.2 Code (write set)

| File | Change | Owner's area |
|---|---|---|
| `crates/biomech/src/tissue/interface.rs` | `InterfaceLaw::Tethered { stiffness, limit }`, `InterfaceLaw::loose_tether()`; its energy, gradient and exact stiffness are the saturating shear's on the anchor offset; `load` reports no depth for it (the contact does); `LOOSE_TISSUE_SHEAR_STIFFNESS` 1e6 → 2e6 with R14i's derivation | shared tissue code (minimal) |
| `crates/biomech/src/tissue/coupled/pair_laws.rs` | a pair whose zones are all tethers keeps its contact both ways; tethers are not re-paired | F0's file |
| `crates/biomech/src/tissue/coupled.rs` | **three lines**: a pair's zoned interfaces are added to its terms whether or not its contact is replaced (before, only a pair whose contact was replaced had them). With no pair law nothing changes | **P20's file: said here, kept minimal** |
| `crates/biomech_arm/src/tissue_definition.rs` | `PairLaw::LooseTether`; `TissueDefinition::filler` (checked: both bodies exist) | |
| `crates/biomech_arm/src/tissue_arm.rs` | `BodySettings::filler` (the toggle); the filler's laws join the definition's when it is on | |
| `crates/arm_builder/src/tissue_forearm.rs`, `tissue.rs` | `filler_laws`: the table's non-contact rows between two committed bodies, written into `tissue.json` and `tissue-volume.json` | |
| `models/arm/tissue-interfaces.toml` | 5 names, 16 rows (section 2.3) | |
| `crates/biomech_arm/tests/tissue_lift.rs`, `tests/common/mod.rs` | `TISSUE_FILLER=on|off`; the curl prints each tethered pair's slip, force and the bellies' shortening; `measure_the_filler_on_a_passive_sweep` (T-I2); `measure_the_triceps_tendon_on_the_olecranon_in_the_recorded_curl` (T-B1) | |

`crates/arm_volume` is untouched; so are `economy`, `newton` and `near_balance`.

### 2.3 The pairs (R25a 3.1, R13c section 7)

Areas are R22b's rule (1 mm voxels, a 2 mm growth into empty space) run on the nine atlas files (`st1_checks.py --pairs`).

| Pair (first on second) | Atlas shared area | Law | Basis |
|---|---|---|---|
| biceps short on biceps long | 47.2 cm² | tether | R13c rows 1–2: separate bellies in loose tissue; the fused distal part is already tied (the short head inserts into the long head) |
| biceps long on brachialis | 38.5 | tether | R13c row 3, R25a; `yoshitake2018` (coupling exists, abstract) |
| biceps short on brachialis | 18.3 | tether | as above |
| brachioradialis on brachialis | 7.3 | tether | R13c row 4 |
| brachioradialis on ECRL | 13.8 | tether | R13c row 4, R10b (mobile wad); origins stay bound (judgement) |
| pronator teres on brachialis | 2.2 | tether | R25a |
| pronator teres on brachioradialis | 12.5 | tether | the cubital fossa's borders (judgement) |
| pronator teres on biceps long | 0.9 | tether | the biceps tendon in the fossa (judgement) |
| triceps lateral on long, medial on long, medial on lateral | 41.2, 22.5, 7.5 | tether | R13c row 7 (S T1, bracket bonded); the committed heads insert separately |
| brachialis / triceps medial, brachioradialis / triceps lateral, brachialis / triceps lateral | 4.9, 3.4, 2.7 | contact (as now) | across the intermuscular septa, from which they arise (R13c rows 12–13; R25a: septa and fleshy origins bonded, already bound) |
| triceps medial / ulna | 4.5 | contact (as now) | the subtendinous olecranon bursa (section 4.3) |
| biceps long / radius | 0.9 | contact (as now) | the bicipitoradial bursa (R14e: unilateral contact, as today) |

**Septa and fleshy origins** need nothing new: the origins on the humerus and on the septa are bound (`tissue.json`'s attachments), and tissue round 18's septa membranes are bonded to the bodies arising from them.

**The bursae's values** (R25a 3.8, R14e sections 3 and 6): S T0 (a tied normal without friction) for the subtendinous and subcutaneous olecranon bursae, unilateral frictionless contact for the bicipitoradial. No arm bursa's friction is measured. The nearest measurements are synovium on glass, 0.042 ± 0.024 (`gangi2024`, partial; 5 men, 29 y), and canine tendon in its pulley, 0.016 ± 0.005 (`uchiyama2008`, partial); R14e's judged composite is μ 0.03 (0.01–0.1). At the one measured elbow-tendon pressure (23.3 kPa, `rausch2020press`, abstract), that is 0.37–0.98 kPa of shear *(our arithmetic)*: under 0.1 N over about 1 cm². The default is frictionless; the healthy gap is under 0.2 mm (derived, R14e). The subcutaneous olecranon bursa waits for the skin (ST3).

## 3. Toggle and default

| Toggle | Before | This round |
|---|---|---|
| `BodySettings::filler` (`TISSUE_FILLER=on|off` in the measurements) | — | staged off, then **on by default** (section 5's gates met) |
| `LOOSE_TISSUE_SHEAR_STIFFNESS` | 1 × 10⁶ (R13c) | 2 × 10⁶ (R14i) |

The committed recording (`models/arm/recordings/elbow-curl.kenrun`) is the filler-on curl of section 5 (run A).

## 4. Validation (R25a section 4, like for like)

| Id | Target | Measured here | Reading |
|---|---|---|---|
| **T-I1** (geometry) | the filler's share of the subfascial section over the shaft (levels 0.36–0.82 of the humerus): **0.048** on nine MULTIS cadaver arms (R25b M2, CT best estimate; SD about 0.02; donors 0.024–0.091; 4 F / 5 M, 39–65 y) | the volume (`arm-surfaces.json`, the filler's grow-to-budget rule): **0.052**, +0.2 SD. The atlas surfaces the curl runs on: void in the hull of their sections **0.13**, +4.3 SD (an upper bound: the hull bridges concavities; R14f 1.2) *(our arithmetic, section D of the script)* | **Passes for the volume.** The atlas bodies leave two to three times the real filler as empty space; the tethers bridge only what lies within the 2 mm reach. R25b's recommendation stands: keep the volume's 6.2 % budget, 0.048 as the measure |
| **T-I2** (model check) | the filler moves the passive elbow moment by under 1 % (R25a), R14f section 3.3's bound: a bonded filler of μ 1 kPa gives a mean moment of about **12 mN·m**, 0.3 % of a held 3.9 N·m (36 mN·m at 3 kPa) | passive sweep, resting activations, turned by hand (section 4.1): **−4.7 mN·m at 20° and −10.7 mN·m at 50°** (2° turns); −7.0 mN·m at 20° (1° turns) | **Passes R14f's bound.** As a share of the passive moment itself, −0.5 % at 20° but −6.1 % at 50°, where the passive moment passes near zero (0.18 N·m); "1 % of a moment near zero" is not a like-for-like mark, so the absolute bound R14f derived it from is the test (judgement). Against the curl's tissue moment (4–8 N·m) the change is 0.1–0.3 % |
| **T-I3** | sleeve pressure: 8 mmHg (2–15) at rest; 30–49 mmHg in biceps at 10 % MVC (`blangsted2005`, `vedsted2006`), less beneath the fascia (`sejersted1984`); tissue round 18's reading "of the measured order" | first balance: biceps long 1.24, short 5.94, brachialis 3.23 mmHg (off: 1.13, 6.23, 3.23). End of the curl: biceps long **33.8** (off 40.0), short **30.7** (off 34.9), brachialis 24.7 (off 27.6) | **Unchanged in kind from round 18:** over biceps inside 30–49 mmHg in both runs; the filler lowers the pressures under the sleeve by 10–16 % |
| **T-I4** | brachialis shear modulus change with passive pronation (`yoshitake2018`) | — | not run: needs forearm rotation in the tissue runs, and the paper's numbers are unread (section 1) |
| Biceps–brachialis slip (no measurement exists, R14i section 1) | the anatomy's demand: R13c 25–35 mm over 20–120°; over this curl's 20–110°, Murray's mean moment arms (`murray2000`, 37 and 21 mm) give **25.1 mm** *(our arithmetic)* | biceps long's tethered points on brachialis slid **17.2 mm** on average (largest point 26.5 mm); the bellies shortened 52.8 and 30.1 mm, a difference of **22.8 mm** | the bodies slide past each other as the anatomy asks; the tethered points' mean is below the bellies' difference because they lie nearer the origin and the side (judgement). The pull across the face, **0.29 N**, is τ_max over its 9.9 cm²: saturated, as R14i expected (0.38 % of biceps long's 77 N halfway, 0.83 % of its 35 N at the end) |
| **T-B1** (bursa) | the subtendinous olecranon bursa: largest gap at the tendon's deep face over the olecranon tip under 0.2 mm through the curl (derived, R14e) | the triceps bodies' vertices within 10 mm of the tip, outside the insertion (section 4.3): **4–7.5 mm open at 20–45°**, closing to 0.02–0.33 mm from about 65° on, in both runs | **Fails in near-extension, a geometry finding:** the atlas draws the tendon above the tip; in flexion it comes onto the bone and the frictionless contact holds it there, which is S T0 while the walls touch. A tied normal here would drag the tendon 5–7 mm onto the bone. Waits for the gap-free surfaces and ST2's fat pads |
| T-B2, T-B3 | radioulnar clearance in pronation (`matsuki2020`, lead); joint moment change S T0 against μ 0.1 (computed, R14e) | — | not run: T-B2 needs active pronation; T-B3 is moot while the bursa is contact without friction (μ ≤ 0.042 gives under 0.1 N over 1 cm², section 2.3) |

### 4.1 The passive sweep (T-I2)

`measure_the_filler_on_a_passive_sweep`, resting activations (0.02), the elbow turned by hand from the first balance, 0.01 s solves, the curl's physics (`tissue_defaults`). The first run (1° turns, 20° and 35°) was cut by its own time limit after the filler-on 20°; the second (2° turns) was stopped at 50° under machine load 28–37 and its filler-on half run on its own (`TISSUE_FILLER=on`). Same protocol in each pair compared.

| Elbow | Turns | Off | On | Change | Tethers on: points, area, mean slip from the first balance, net shear |
|---|---|---|---|---|---|
| 20° | 1° | +1.0445 N·m | +1.0375 N·m | −7.0 mN·m (−0.67 %) | 1,198, 40.1 cm², 3.66 mm, 0.75 N |
| 20° | 2° | +0.9283 | +0.9236 | −4.7 mN·m (−0.51 %) | 1,198, 40.1 cm², 3.60 mm, 0.74 N |
| 50° | 2° | +0.1758 | +0.1651 | −10.7 mN·m (−6.1 %) | 1,198, 40.1 cm², 7.31 mm, 0.96 N |

Counts of the two 2° halves to 50° (each with its build, first balance and the turn to 20°): off 23 solves to 35° in the first run; on 20 solves and 747 iterations to 50°. The off half's counts to 50° were not printed (stopped).

### 4.2 Where the filler acts

Of the 214 cm² the nine bodies share in the atlas (R22b's rule), **40.1 cm²** lies within the 2 mm reach at the first balance and is tethered (1,198 points): the rest of the atlas's faces are more than 2 mm apart once the bodies are relaxed and kept apart. Pronator teres on brachialis and the medial on the lateral head of triceps get no points at all; the short head of biceps on the long head gets 0.6 of 47.2 cm² (most of their face lies where the short head is tied into the long head, or apart). **The volume's gap-free shared surfaces would bring most of the shared faces within reach** (R25a's own condition; `tissue-volume.json` carries the laws).

### 4.3 The olecranon tip (T-B1)

`measure_the_triceps_tendon_on_the_olecranon_in_the_recorded_curl`: each recorded frame, the triceps bodies' vertices outside their insertions within 10 mm of the olecranon tip (the arm's `olecranon` landmark; R14e's judged patch), their smallest distance to the ulna (unsigned, so a vertex pressed into the bone by the 0.4 mm contact tolerance reads as a small gap).

| Recording | Long head: first frame, closest (at), most open (at), last | Lateral | Medial |
|---|---|---|---|
| tissue round 19's committed curl | 1.05, 0.01 (0.80 s), 5.30 (0.10 s), 0.01 mm | —, 0.01 (0.90 s), 3.91 (0.45 s), 0.33 mm | 7.05, 0.00 (0.90 s), 7.17 (0.10 s), 0.15 mm |
| B, this base, filler off | 7.29, 0.05 (0.75 s), 7.42 (0.10 s), 0.15 | —, 0.40 (1.65 s), 6.12 (0.50 s), 0.40 | 7.35, 0.04 (0.90 s), 7.44 (0.10 s), 0.13 |
| A, filler on | 7.26, 0.02 (0.80 s), 7.36 (0.10 s), 0.02 | —, 0.33 (1.70 s), 6.13 (0.50 s), 0.33 | 7.38, 0.02 (0.90 s), 7.49 (0.10 s), 0.13 |

At 20° only one or no vertex of each head lies within 10 mm of the tip (the insertion covers the rest); the tendon reaches the bone from about 65–75° (0.75–0.9 s).

## 5. The 2 kg curl

`tissue_lift.rs`, `measure_the_tissue_elbow_curling_a_two_kilogram_weight`, measure profile, `--features biomech/parallel`, 8 threads, `nice -n 10`, `TISSUE_VERBOSE=1`, recordings to `target/st1/`. **Both runs at the CPU's 30 W power limit** (before the owner raised it to 45 W at about 09:25 MST): B 04:51–06:33, A 06:34–08:28 MST, machine load 12–25 for both; their wall times are comparable with each other, not with later runs. Base `af85a62f` (before the merge of section 6).

| | **B. Filler off** (this base) | **A. Filler on** (ST1) | A / B |
|---|---|---|---|
| Claim | **MET**, 110.1°, 0.06° off (0.022 rad/s) | **MET**, peak 110.1°, **0.15°** off (0.005 rad/s) | |
| Largest stray: lead-in; from the move's start | 1.24°; 1.11° | 1.23°; **1.19°** | |
| At the end: wanted; model-error estimate; tissue; line muscles in the same state | 6.82; −15.10; 5.76; 20.72 N·m | 6.80; **−15.24**; 5.67; 20.81 N·m | |
| Brachialis at the end: activation | 0.550 | 0.552 | |
| Into bone; paired muscles (1 mm limits); deepest overlap of any two | 0.40; 0.40; 0.40 mm | **0.40; 0.48; 0.37 mm** | |
| Work: tissue, line muscles on the skeleton; skeleton gained; unaccounted | 10.043, 1.072; 10.419; −0.0000 J | 10.048, 1.078; 10.429; −0.0000 J | |
| Contact updates in place | +4.00 J | +4.44 J | |
| **Counts** (the curl's work): searches; Newton iterations; assemblies; factorisations; line-search trials | 688; 10,267; 10,955; 22,355; 22,372 | 769; 11,063; 11,832; 23,606; 23,362 | **1.12; 1.08; 1.08; 1.06; 1.04** |
| Iterations a solve (344 solves) | 16.1 | 17.7 | 1.10 |
| Steps; whole run (30 W) | 5,581 s (16.4 s a step); 6,154 s | 6,300 s (18.5 s a step); 6,847 s | 1.13; 1.11 |
| Peak memory | 502 MB | 589 MB | 1.17 |

**Readings.**
- **The filler costs ×1.04–1.12 in counts** (×1.08 in iterations and assemblies) and ×1.13 in step time at equal power and similar load: inside R25a's ×1.0–1.5.
- **The claim and the checks barely move:** end 0.15° against 0.06°, stray 1.19 against 1.11°, the model-error estimate −15.24 against −15.10 N·m, the deepest contact between paired muscles 0.48 against 0.40 mm (limit 1 mm), the skeleton's energy closing to 0.0000 J in both. The tissue's moment is 27–28 % of the line muscles' in both.
- **The default after tissue round 19 is better on this base than it was** (B against round 19's B: stray 1.11 against 1.75°, paired contact 0.40 against 1.00 mm, model-error −15.1 against −20.3 N·m): the merges between (hand H2b and the rest) changed it, not this round.
- **The tethers' work is small:** their net pull is 0.1–0.3 N per pair (table below), saturated within the first half-millimetre; the active fibres delivered 12.675 J against 12.630 J.

The tethers over the curl (run A; slip since the curl's start at 20°):

| Pair (first on second) | Points | Area | Mean slip: largest (at), last | Largest point | Net shear: largest, last | Largest gap change | Bellies' shortening: first, second, difference |
|---|---|---|---|---|---|---|---|
| biceps long on brachialis | 214 | 9.9 cm² | 17.2 mm (1.20 s), 16.9 | 26.5 | 0.289, 0.287 N | 2.27 mm | 52.8, 30.1, 22.8 mm |
| biceps short on brachialis | 148 | 6.5 | 27.3 (1.70 s), 27.3 | 40.8 | 0.187, 0.185 | 1.77 | 43.4, 30.1, 13.3 |
| biceps short on biceps long | 9 | 0.6 | 6.4 (1.05 s), 5.9 | 7.4 | 0.018, 0.018 | 1.58 | 43.4, 52.8, −9.4 |
| brachioradialis on brachialis | 187 | 2.7 | 5.7 (1.70 s), 5.7 | 11.4 | 0.079, 0.079 | 2.19 | 57.6, 30.1, 27.5 |
| brachioradialis on ECRL | 465 | 5.7 | 33.5 (1.70 s), 33.5 | 44.6 | 0.169, 0.169 | 1.94 | 57.6, 7.6, 49.9 |
| pronator teres on brachioradialis | 21 | 1.4 | 16.8 (0.80 s), 9.9 | 28.2 | 0.042, 0.040 | 1.99 | −1.0, 57.6, −58.6 |
| pronator teres on biceps long | 1 | 0.5 | 8.8 (1.00 s), 8.2 | 8.8 | 0.015, 0.008 | 1.26 | — |
| pronator teres on brachialis | 0 | — | — | — | — | — | — |
| triceps lateral on long | 121 | 8.2 | 4.1 (1.70 s), 4.1 | 7.6 | 0.113, 0.083 | 1.97 | −33.4, −32.1, −1.3 |
| triceps medial on long | 32 | 4.6 | 10.5 (1.55 s), 10.5 | 15.3 | 0.134, 0.132 | 1.72 | −27.9, −32.1, 4.2 |
| triceps medial on lateral | 0 | — | — | — | — | — | — |

The "largest gap change" (up to 2.3 mm) is how far a tethered point's distance to its neighbour moved from its first-balance value: with contact as the normal, the surfaces may part where the tied normal would hold them. R14f puts the real loose layers at 0.1–0.5 mm; whether parting by 2 mm is real or the atlas's geometry is not settled here **(judgement: the latter, as T-I1 and T-B1 show the atlas bodies' spacing is not the arm's)**.

### 5.1 On the merged base (after the 45 W change)

After merging `feature/accurate-arm-baseline` at `c263d35b` (R26a's forearm fibre lengths, which change ECRL's body; vessels round 4; the hand rounds), the default curl was run again with the filler on (**C**, 11:20–13:30 MST, **45 W**, load 19–32) and re-recorded; a filler-off run on the same base (**D**, 45 W, load 29–32) was **stopped at t 0.74 s** when the owner asked for the machine back.

| | C. Filler on, merged | D. Filler off, merged (to 0.74 s) |
|---|---|---|
| Claim | **MET**, peak 110.2°, **0.07°** off (0.029 rad/s) | — (stopped) |
| Stray: lead-in; from the move's start | 1.27°; **0.96°** | to 0.74 s: within 0.6° of C at every printed time |
| End: wanted; model-error; tissue; line muscles | 6.75; −15.04; 5.75; 20.61 N·m | — |
| Into bone; paired; overlap | 0.40; 0.40; 0.35 mm | — |
| Skeleton energy unaccounted | −0.0000 J | — |
| Contact updates in place | **+57.71 J** (A: +4.44 J) | — |
| Counts over the whole curl: searches; iterations; assemblies; factorisations; line-search trials | 759; 13,719; 14,478; 29,136; 40,771 (27.3 a solve over 345 solves) | — |
| Newton iterations to t 0.74 s (the printed per-step counts summed) | **2,785** | **3,123** |
| Steps; whole run (45 W) | 7,045 s (20.7 s a step); 7,766 s | — |
| Sleeve pressure at the end over biceps long, short, brachialis | 44.2, 22.7, 34.5 mmHg | — |
| Tethers | 1,193 points over 40.0 cm²; biceps long on brachialis 270 points, 16.9 cm², mean slip 17.3 mm (largest point 29.8 mm), 0.49 N; the bellies' shortening 53.2 and 29.3 mm, difference 23.9 mm | — |

**Readings.**
- **The merged base costs more than the pre-merge one with the filler on** (13,719 against 11,063 iterations, 40,771 against 23,362 line-search trials, +57.7 J of contact updates against +4.4 J), **but not because of the filler:** to t 0.74 s the filler-off run on the same base took 3,123 iterations against the filler-on run's 2,785 (0.89). The merge's other changes (ECRL's new fibre length and force, R26a) are the likely cause **(judgement; not separated)**. Tissue round 20 is diagnosing the default curl's cost.
- The claim and checks hold on the merged base: 0.07° off, stray 0.96°, contact under 0.4 mm. The sleeve over the short head of biceps fell to 22.7 mmHg (below 30–49), over the long head 44.2 (inside); T-I3 holds over the long head only on this base.
- Which pairs are within reach changes with the first balance: on the merged base the lateral head of triceps gets no points on the long head (8.2 cm² before) and the short head of biceps 2.5 cm² on the long head (0.6 before).

## 6. What remains, and how to resume

- **Not finished (the owner needed the machine):** run D, the filler-off curl on the merged base, to the end (`TISSUE_FILLER=off TISSUE_RECORDING_OUT=<scratch> cargo measure -p biomech_arm --test tissue_lift -- --ignored --nocapture --exact measure_the_tissue_elbow_curling_a_two_kilogram_weight`), to give the merged base's like-for-like cost and pressures; the passive sweep's 80° and 110° (`TISSUE_SWEEP=80,110 TISSUE_SWEEP_STEP=2`, both halves, about 3 h at load 30); T-B1 on recording C (`TISSUE_RECORDING=elbow-curl.kenrun`, the committed file, about a minute).
- **The workspace tests after the last merge were not run** (the lead's wind-down). The run after the first merge is section 7's.
- **Next build:** the filler on the volume's gap-free shared surfaces (`surfaces=volume`; `tissue-volume.json` carries the laws), where the tied normal of R25a's design (`sliding_loose`) can be tried against the tether; then ST2 (the fat pads, which should also close the tendon's gap at the olecranon tip, T-B1).

## 7. Checks

- **Workspace tests** (measure profile, `--no-fail-fast`, after the first merge of `c263d35b`, before the 45 W runs C and D): **1,409 passed, 34 failed** (the lanes' base was about 35). By cause:
  - **this round, one:** `biomech_labs` `interfaces.rs` `the_strips_reproduce_the_worked_example` ("A's end ahead of B's: expected 0.3001, read 0.2282"): the sliding-strips lab reads `LOOSE_TISSUE_SHEAR_STIFFNESS`, now 2 × 10⁶; the chapter's worked example (`interface-laws.md`) quotes the 10⁶ run. A chapter number to re-measure (book-pass item), not loosened.
  - **not this round** (no pair law or shear constant reaches them): `tissue_muscles` `a_muscle_held_at_both_ends…` (triceps long alone, no pairs: body over line 1.008 against its 0.85–1.0 window; the merge's fibre lengths); `interfaces_remesh` `the_laboratory_reproduces_the_chapter` (2,320 triangles against 2,344, in the base list); `atlas_forearm` 4 (wrist strength ×3, fibre lengths), `atlas_shoulder` 1, `grasp` 2, `hand_h2` 2, `hand_h2_grip` 1, `real_elbow` 1, `arm` 1, `arm_catchup` 3, `arm_part` 10, `joints` 5 — the line model, hand and joint lanes' areas and chapter quotes, as their reports list.
- **After the last merge: not run** (the lead's wind-down).
- Unit and integration tests added, passing: `tissue_pair_laws.rs` `a_tethered_pair_keeps_its_contact_and_adds_the_loose_tissues_bounded_shear`; the two existing pair-law tests pass with the new k_t.
- `cargo clippy -p biomech -p biomech_arm -p arm_builder --all-targets`: clean. rustfmt on every changed file (one pre-existing unformatted function in `arm_builder/src/tissue.rs`, `main_part`, left as it was).
- `arm_builder --check` and `--volume --check`: pass (after the first merge; `tissue-volume.json` rebuilt then, as R26a's fibre lengths had not reached it).
- `python3 tools/book/sources.py check`: 2,188 sources ok. `./book/build.sh`: built. `node tools/labcheck/labcheck.mjs`: 109 laboratories, 0 failed. `tools/research/st1/st1_checks.py`: 25 of 25.
- **Timings:** runs A, B and the first sweep at 30 W; the second sweep spans the 45 W change; C and D at 45 W. Costs are compared by counts.

## 8. For the owner

1. **The filler is built as a tether, not R25a's tied normal.** On the atlas's surfaces the tied normal holds each point's rest gap after it has slid (round P10's failure); the tether keeps the contact and adds the loose tissue's bounded shear. On the volume's gap-free surfaces the tied normal can be tried; should it be, once the volume surfaces are the default?
2. **Only 40 of the 214 cm² the nine bodies share in the atlas are tethered**, because the rest is more than 2 mm apart after the first balance. The atlas bodies leave 13 % of the subfascial section empty against the nine donors' 4.8 % (T-I1). The volume (5.2 %) is the geometry for which the filler is like for like.
3. **The subtendinous bursa cannot be checked on these bodies:** the triceps tendon lies 4–7.5 mm off the olecranon tip at 20–45° (T-B1 fails in near-extension); it rests on the tip from about 65°. The bursa stays frictionless contact.
4. **T-I2 as written ("under 1 %" of the passive moment)** is not well posed where the passive moment passes near zero (−6.1 % of 0.18 N·m at 50°); the test used is R14f's absolute bound (12 mN·m), which it meets (4.7–10.7 mN·m).
5. The filler's cost: ×1.08 in iterations before the merge; on the merged base, fewer iterations with it than without to t 0.74 s. The merged base itself costs more (tissue round 20's question).

## Sources

| Id | Citation | Read | Use |
|---|---|---|---|
| `yoshitake2018` (new, `reference/sources/soft-tissue-st1.toml`) | Yoshitake Y, Uchida D, Hirata K, Mayfield DL, Kanehisa H (2018). J Biomech 74:150–155 | abstract (NCBI E-utilities; Crossref record) | coupling across the biceps–brachialis face (direction only); T-I4 lead |

Also cited, already registered: `iatridis2003`, `osamura2007`, `bernabei2016`, `tian2012`, `diong2019`, `gray1918`, `gangi2024`, `uchiyama2008`, `rausch2020press`, `matsuki2020`, `canoso1983`, `draghi2007us`, `gallagher2014`, `murray2000`, `multis-simtk`, `schimmoeller2020`. Cited through R14i only (not registered, not inputs): `hojo2024`, `hojo2026`.
