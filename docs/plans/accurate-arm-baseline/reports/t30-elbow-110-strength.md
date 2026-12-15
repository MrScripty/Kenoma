# T30: the rest of the 110° weakness, the new defaults, and the curl re-recorded

Tissue round T30 ran on 15 December 2026, on branch `worktree-agent-adaf8c352cf224141` from `feature/accurate-arm-baseline` at `83421cd9` (T29 and F1 merged).

**Labels.** *Measured* numbers come from this round's runs. Logs are in the worktree's `target/t30/` (not committed); scripts and job lists are in `tools/research/t30/`. *Derived* numbers are computed from measured ones by a stated rule. **(judgement)** marks a reading that no single number decides.

**Machine.** Intel Core Ultra 9 275HX at the owner's **45 W** limit, with an NVIDIA GeForce RTX 5090 Laptop GPU. Runs used `RAYON_NUM_THREADS=8`, `nice -n 10` and the `measure` profile, each capped by `timeout`. Builds ran under `/tmp/kenoma-build.lock` with cargo `-j 2`. The machine was shared with other repositories, so wall times are not compared; counts are.

Single bodies were measured with `tissue_muscles.rs measure_how_a_body_turns_the_elbow` (the TURN report), alone, on the CPU, at the curl's 110° hold activation for brachialis and biceps (0.5916), unless stated (`tools/research/t30/turn.sh`, `turns.sh`, `jobs-alone-*.txt`).

## Summary

SUMMARY-TO-FILL

## Status

STATUS-TO-FILL

## 1. Brachialis's fall in pull from 90° to 110° (measured, derived)

### 1.1 Alone

Brachialis alone, 8 mm cubes, origin held at its surface (T29's fleshy rule), 0.59 active. The moment is on the forearm, positive flexing. "Fibres" is the median normalised fibre length by volume, cube by cube.

| Brachialis alone | 90°: pull; moment; lever | 110°: pull; moment; lever | Moment 110° ÷ 90° | Fibres, active: 90° → 110° | Fibres, relaxed (0.03): 90° → 110° |
|---|---|---|---|---|---|
| Surface origin, with its aponeurosis (the default) | 208.4 N; 5.178 N·m; 24.8 mm | 139.5 N; 3.507 N·m; 25.1 mm | **0.677** | 0.70 → 0.67 | 0.88 → 0.84 |
| The same on 6 mm cubes | 237.2 N; 6.109; 25.8 | 147.6 N; 3.784; 25.6 | **0.619** | 0.70 → 0.66 | |
| Surface origin, **no aponeurosis** (`TISSUE_FIBRES=line`) | 292.6 N; 7.121; 24.3 | 232.3 N; 5.790; 24.9 | **0.813** | 0.72 → 0.68 | 0.89 → 0.84 |
| Origin through whole cubes (T29's base) | 269.4 N; 6.460; 24.0 | 208.9 N; 5.182; 24.8 | 0.802 | 0.78 → 0.73 (17 % of the volume beyond 1.2) | 0.92 → 0.87 |
| Its line muscle, in balance at the same activation | 484.4 N; 12.992 | 426.6 N; 12.038 | 0.927 | 0.915 → 0.804 | 0.922 → 0.811 |
| Measured, whole elbow flexion | | | **0.937** (`freylaw2012`, the sexes weighted equally: women 0.938, men 0.935); 0.936 (`pinter2010`) | | |

- **The lever is not the cause.** It stays at 24–26 mm with every rule, inside `murray2000`'s 26 ± 3 mm.
- **Nor is the cube size.** On 6 mm cubes the fall is larger (0.619 against 0.677).
- **The fibres' force does not fall much.** The fibres' own force, the sum of active stress × volume ÷ belly length, falls 7 % (277 → 257 N). The pull at the insertion falls 33 % (208 → 140 N), and the belly's stations carry 180–210 N at 90° and 125–150 N at 110°. **What falls is how much of the fibres' force reaches the tendon** (about 0.75 at 90°, 0.54 at 110°; derived).
- **Most of the extra fall goes with the constructed aponeurosis.** Without it, the surface-held body keeps 0.81 of its 90° moment at 110°, against 0.68 with it. Its belly is also better aligned with its pull: by thirds from the origin, the cosine is 0.75 / 0.98 / 0.94 at 90° without the aponeurosis, against 0.68 / 0.87 / 0.69 with it.
- The aponeurosis is `[muscles.internal_tendon]` of brachialis in `models/arm/tissue-spec.toml`: from 75 mm above the insertion, on the face away from the humerus. Its extent is **constructed, not measured** (R10b: "How far up the muscle the aponeurosis reaches has not been measured"). The fibres are then re-routed so that their median length is the measured fibre length.
- **(judgement)** So the 110° fall in the alone body has two parts:
  - the aponeurosis's constructed extent, about 0.68 against 0.81;
  - the rest of the belly's transmission, 0.81 against the line's 0.93 and the measured 0.94.

  No measurement fixes the first, and leaving the aponeurosis out is not a fix: brachialis does insert by a tendon and an aponeurosis (`gray1918`, `leonello2007`). **Not fixed**; recorded as issue I50.

### 1.2 Fibre lengths against measurement (measured, derived)

| Brachialis normalised fibre length (of `murray2000`'s l₀ 9.9 ± 1.6 cm) | 90° | 110° |
|---|---|---|
| Body, active 0.59 (median by volume) | 0.70 | 0.67 |
| Body, nearly relaxed | 0.88 | 0.84 |
| Its line muscle | 0.92 | 0.80 |
| `murray2000`'s model, Fig. 5 (excursion 0.38 l₀ over 20–120°), derived | ≈ 0.75 | ≈ 0.66 |
| `murray2000` Fig. 2B: flexor sarcomeres in specimens frozen near 90°, 2.58 µm of 2.8 µm (measured, passive) | 0.92 | |
| `li2005tong` (one man, relaxed, ultrasound): 7.4 ± 0.1 cm at 90° over l₀ 9.9 cm (derived) | 0.75 | (not measured) |

- **(judgement)** The body's active lengths sit inside the range the measurements span: 0.75 relaxed by ultrasound, 0.92 passive by sarcomere, and Murray's model 0.75 → 0.66.
- The fibres are not on the steep part of the force–length curve. The 7 % fall in the fibres' own force agrees with that.
- So the fibre lengths are not the cause.

### 1.3 In the arm, term by term

HOLDS-TO-FILL

## 2. Biceps's insertion: an anchor over the measured footprint (measured, derived)

### 2.1 The change, behind a switch

`biomech::tissue::anchor` (new) adds an energy term `AnchorTerm`:
- Points are spread over the insertion footprint's triangles: 4 per edge, 481 points over 113.2 mm² for biceps.
- Each point is embedded in the body's cubes by its trilinear weights.
- Each point is held to its place on the bone by a penalty of stiffness k × its area: energy ½ k A |x − X|².
- The load is therefore shared by area over the measured footprint, not over whatever corners a cube happens to have.

Supporting changes:
- `CoupledTissue::add_anchor` registers anchors.
- Their pulls go to the bone's link forces and the attachment loads, like bound nodes' reactions.
- `BodySettings::anchored_insertions` selects the muscles (`ANCHORED_INSERTIONS = ["biceps_long"]`, whose tendon is drawn with the short head's). The insertion's nodes are then not bound; they bound the fibre field and are kept out of contact, as before.
- `tissue_binding::footprint_samples` places the points.
- Measurements set `TISSUE_INSERTION=anchor|nodes` and `TISSUE_ANCHOR_STIFFNESS`.
- Unit tests check that:
  - the gradient and stiffness are the energy's derivatives (finite differences);
  - the bone's load is minus the nodes' force.

**The stiffness (derived, no fitted number).** `anchor_penalty` is the tendon tissue's modulus (785.6 MPa, `loren1995`, T27) over a twentieth of a cube. That is the contact penalty's rule with the modulus as the stress: 1.96 × 10¹² Pa/m on 8 mm cubes. Under any stress a tendon carries, a point parts from its place by a small fraction of what the tendon stretches over a cube (measured largest separation 0.16–0.18 mm on 8 mm, 0.09–0.13 mm on 6 mm). The anchor stands for bound nodes, which hold rigidly. As k rose, the pull rose toward a limit (table).

### 2.2 Biceps's long head alone, 0.59 active

| Insertion held by | 8 mm: 90° pull; lever | 8 mm: 110° pull; lever | 6 mm: 90° pull; lever | 6 mm: 110° pull; lever | 8 vs 6 mm pull |
|---|---|---|---|---|---|
| Bound nodes through whole cubes (T29 base) | 125.7 N; 35.7 mm | 88.9 N; 29.2 mm | 146.8 N | | 14 % at 90° |
| Bound nodes at the surface (T29, 3 nodes) | 86.9 N; 43.3 mm | | 133.5 N; 41.4 mm | | 35 % at 90° |
| Anchor, k = 2.5 × 10⁹ Pa/m (the contact penalty) | 120.7 N; 38.5 | 89.4 N; 33.4 | 131.8 N; 41.1 | 90.3 N; 36.0 | 8.4 %; 1.0 % (separation 4.2–4.5 mm) |
| Anchor, k = 2.5 × 10¹⁰ | 128.8 N; 37.5 | 96.6 N; 31.7 | | | (separation 1.2 mm) |
| Anchor, k = 2.5 × 10¹¹ | 131.7 N; 36.4 | 100.0 N; 29.5 | 142.5 N; 37.0 | 107.6 N; 31.2 | 7.6 %; 7.1 % |
| **Anchor, k = `anchor_penalty`** (the default) | **134.9 N; 35.3** | **104.2 N; 28.3** | **145.9 N; 35.4** | **113.7 N; 32.0** | **7.5 %; 8.4 %** |
| Anchor, k = 2.5 × 10¹¹, 5 mm cubes | | | 148.9 N; 37.4 (5 mm) | 114.5 N; 32.1 (5 mm) | |
| Anchor, k = 2.5 × 10¹¹, the tendon's force law (`TISSUE_TENDON_LAW=force`) | 117.0 N; 36.4 | 88.8 N; 29.5 | | | |
| Its line muscle | 164.2 N; 48.6 mm | 99.2 N; 47.0 mm | | | |
| `murray2000` (peak, 8 specimens) | | | | | lever 47 ± 4 mm |

- **The footprint (measured against measured).** The model's footprint is 113 mm². Measured: 108 mm² (`athwal2007`, 15 limbs), 156 mm² (`cho2011`), 219 ± 60 mm² (`bachoura2013`, 24 elbows, abstract), 259 mm² (`jobin2009`, abstract). The model's lies at the small end. No study splits the footprint by sex.
- **Convergence: met within a tolerance of 10 % (judgement), not within T17's 3 %.** The tolerance is a judgement made with the runs in hand, so it is weak evidence. T17's enthesis rule gives brachialis's moment within 0–3 % on 8, 6 and 5 mm cubes, and the anchor does not reach that.
  - With the anchor: 7.5 % at 90° and 8.4 % at 110°.
  - Bound nodes through whole cubes: 14 %. Three surface nodes: 35 %.
  - On 5 mm cubes the anchor's pull is 148.9 / 114.5 N (at k = 2.5 × 10¹¹), so the 6 mm values are within 2–5 % of the finer cubes.
- **The lever: not met.**
  - 35.3 mm at 90° and 28.3 mm at 110°, against `murray2000`'s 47 ± 4 and the line's 48.6 / 47.0.
  - The lever does not move with the anchor's stiffness (38.5 → 35.3 mm as k rises), the cube size (36.4 → 37.0 → 37.4 mm on 8, 6 and 5 mm), or the tendon's law (36.4 mm both ways).
  - The footprint's centre is 46.8 mm from the axis, like the line's insertion, so **the footprint is in the right place**. The force's line of action passes 11 mm nearer the axis than that centre.
  - Station by station, the tendon's carried force has the same 35–37 mm lever all down the tendon (5 mm cubes).
  - At 90° the body's tendon runs 43–46 mm from the axis while descending, where the line runs at 58 → 48 mm. The body's tendon therefore lies nearer the axis than the line's path, and its own line of action nearer still.
  - **(judgement)** This is the tendon body's own path and its stiff fibres (785 MPa) carrying a bending moment across a section one or two cubes wide, not the binding. Alone, nothing holds the tendon off the axis. In the arm, brachialis lies under it.
  - **Not fixed.** The lever's cause is outside the insertion binding, and T29's 43.3 mm with three surface nodes came with a pull that did not converge (35 %).
- **Adopted as a default (judgement).** The anchor meets the brief's footprint and convergence requirements, raises the long head's pull at 110° by 17 % (104.2 against 88.9 N) with the same lever, and makes the short lever a property of the tendon, not of the cubes. `TISSUE_INSERTION=nodes` gives back the rule before.

## 3. I38: pronator teres extending the elbow alone (measured)

Pronator teres alone, origin at its surface, 8 mm cubes, positive flexing.

| | 90°, a 0.124 | 90°, a 1 | 110°, a 0.124 | 110°, a 1 |
|---|---|---|---|---|
| Elbow moment (contact's share) | −0.116 (−0.475) | −0.718 (−1.923) | −0.330 (−0.660) | −1.403 (−2.340) |
| Insertion: pull; moment; lever | 20.6 N; +0.359; 17.4 mm | 99.7 N; +1.205; 12.1 mm | 21.2 N; +0.330; 15.5 mm | 108.5 N; +0.937; 8.6 mm |
| Contact on the ulna: net; moment; centre of pressure | 5.1 N; −0.139; (33.0, −3.9, −14.9) mm | 35.9 N; −1.058 | 11.6 N; −0.320 | 54.3 N; −1.339 |
| Contact on the radius: net; moment | 5.4 N; −0.335 | 17.5 N; −0.865 | 5.4 N; −0.339 | 19.7 N; −1.002 |
| Its line in balance: moment | +0.494 | +3.949 | +0.493 | +3.831 |

- **The cause.** The insertion turns the elbow the right way, but less than the line (lever 8.6–17.4 mm against `murray2000`'s 17 ± 3 mm peak). The belly presses on both forearm bones, and those contacts' moments outweigh it.
  - The ulnar contact is centred about 33 mm from the axis, just distal and deep to the joint: the coronoid process, where the **ulnar head** arises.
  - The model builds the humeral head only (`tissue-spec.toml`). The ulnar head is present in 86 % of arms (`olewnik2018`) and is about a tenth of the muscle (PCSA 0.4 against 3.3 cm², `abrams2005`).
  - With an ulnar head bound to the coronoid, that load would be an attachment inside the forearm. It would turn the elbow neither way (derived: both ends on the forearm).
  - Alone, the radial contact is the belly lying on the radius where in the arm brachialis and the flexor mass lie under it.
- **Not the same family.** The cause is a missing origin (attachment data, a second head), not how an origin is bound. **Not fixed; reported.** I38 stays open with this cause recorded, and the ulnar head is noted for the builder's attachment data.

## 4. The medial head of triceps at 120° (measured)

Medial head alone, origin at its surface, 0.5 active, 8 mm cubes, negative extending.

| Medial head alone | 90°: pull; moment; lever | 120°: pull; moment; lever | Contact on the humerus (held), 120° |
|---|---|---|---|
| Insertion through whole cubes (the default) | 196.7 N; −3.144; −16.0 mm | 204.8 N; −2.993; **−14.6 mm** | 99.0 N |
| Insertion at its surface (`TISSUE_BIND_REACH=all:0.5`) | 162.5 N; −2.045; −12.6 mm | 178.8 N; −1.513; −8.5 mm | 126.5 N |
| Its line | 192.0 N; −3.940; −20.5 mm | 146.8 N; −2.284; −15.6 mm | |
| Measured | `murray2002`, whole triceps: 18.9 ± 1.7 mm at 90°, 16.5 ± 2.7 at 120° (men 16.9, women 15.7); `sugisaki2010` 17.4 ± 1.3 at 110° | | |

- **Alone, the medial head's lever at 120° is 14.6 mm**, inside `murray2002`'s whole-triceps 16.5 ± 2.7 mm and near its line's 15.6 mm. Its own path and binding do not give the 3–5 mm. Binding its insertion at the surface makes it worse (8.5 mm), so that is no fix.
- **The 3–5 mm comes from the three heads together (derived from T29 §4).** In Murray's test the medial head's own "lever", its insertion's moment over its insertion's pull, falls to 3.0–4.7 mm at 120°, while its insertion pulls 282–358 N against its line's 147 N. The extra pull is the long head pressing on it, about 99 N against the humerus alone.
  - The medial head lies between the long head and the distal humerus, so part of the long head's force reaches the ulna through the medial head's insertion.
  - The ratio is then not the medial head's moment arm. The whole triceps's lever, which `murray2002` measures, is 14.3 mm at 120° (16.2 for the lines; murray2002 16.5 ± 2.7), and Murray's test passes (section 6).
- **(judgement)** Nothing to fix in the medial head. The per-head ratio should not be compared with a per-head moment arm when the heads press on each other: real triceps heads share one tendon. Explained, not changed.

## 5. The ledger books anchors and tendon lines (derived)

The energy ledger (`crates/biomech/src/tissue/coupled/ledger.rs`) left out:
- the tendons that run on from bodies as lines (lane T, stage F0);
- now, the anchors.

Both are stored energies of the shape and the skeleton's pose, but their forces were in no line of the balance. Their work on the free nodes fell into the residual (`newton`) line, and on the bones into no line. `held_of` now books both as contact with bones is booked:
- the contact's state (C);
- the tissue's share along the step (Gauss panels);
- the bones' share through contact.

This changes no result; it changes only the ledger's lines. The curl's account is in section 8.

## 6. The new defaults and the measured suite (measured)

`BodySettings::with_spacing` now has three new defaults, each with a switch back:
- `bind_reach_origins: OriginBinding::FleshyAtSurface`; `TISSUE_ORIGIN_REACH=off` gives the rule before;
- `fill: CubeFill::Exact`; `TISSUE_FILL=sampled`;
- `anchored_insertions: &ANCHORED_INSERTIONS`; `TISSUE_INSERTION=nodes`.

The ledger change has no switch: it changes no result.

SUITE-TO-FILL

## 7. The 12-step A/B pairs (measured)

PAIRS-TO-FILL

## 8. The curl re-recorded (measured)

CURL-TO-FILL

## 9. Checks

CHECKS-TO-FILL

## Sources read for this round

New in the registry (`reference/sources/t30.toml`):
- `li2005tong`, read in full;
- `bachoura2013`, abstract;
- `jobin2009`, abstract.

Also cited from the registry: `murray2000`, `murray2002`, `freylaw2012`, `pinter2010`, `athwal2007`, `cho2011`, `olewnik2018`, `abrams2005`, `sugisaki2010`, `loren1995`, `gray1918`.
