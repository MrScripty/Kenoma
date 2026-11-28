# R26a: the forearm muscles' optimal fibre lengths from the sarcomere-normalised cadaver series

Written 2026-11-28 by research lane R26a on `worktree-agent-a84642c343e5be5da`, from `feature/accurate-arm-baseline` at 0522dfbc (the forearm share round), merged forward to f532fc30 (hand H2d, the volume regeneration) and then to f7b81b71 (joint round 17, the neurovascular lane, R27a, the publish audit).

The task came from the forearm share round (`line-model-forearm-shares.md` section 4.6). The forearm set now has measured volume shares. The model kept `holzbaur2005` Table 1's fibre lengths, so three things looked wrong:
- its FDS cross-section (PCSA) is +1.4 SD above `holzbaur2007vol`'s in vivo PCSA;
- the index fingertip's palmar force overshoots (T-F2, +3.6 SD);
- wrist flexion is +2.1 SD above `delp1996`.

The lead's rule (owner's rules):
- keep the volume shares;
- take optimal fibre lengths from measured, like-for-like data: fibre lengths normalised by a measured sarcomere length;
- use the mean of the measured distribution, with subject metadata.

One research helper read the literature. Its readings are marked "(helper)". Everything else was computed here.

**Labels.**
- **Computed here** marks `tools/research/r26a/r26a_fibre_lengths.py`. Run it with `python3 -I` from the repository root. It prints every number this report quotes beside the printed value and exits 1 on a mismatch: 98 of 98 match. It also checks that `spec.toml` holds the rule's values.
- **Derived** marks a value computed from sourced values plus a stated assumption.
- **(judgement)** marks a reading of the evidence.

**What "normalised" means here.** A sarcomere is the repeating contractile unit of a muscle fibre. A fibre measured in a dead or fixed muscle can be stretched or shortened, so laboratories measure its sarcomere length (by laser diffraction or microscopy) and scale the fibre to a standard sarcomere length. The standard used for the optimal (strongest) length is 2.7 µm in this model. A fibre length scaled this way is the optimal fibre length L₀. Lengths normalised to 2.2, 2.5 or 2.8 µm are rescaled here by 2.7/s.

## Summary

1. **`holzbaur2007vol`'s PCSA is not a like-for-like target.**
   - Its Methods (p. 744) divide each subject's MRI volume by the MRI muscle length times a ratio of fibre length to muscle length taken from cadaver studies. For FDS and FDP the ratio is the compartments' average.
   - The authors say "we used an estimate of fiber length rather than optimal fiber length" (p. 746).
   - The implied lengths, 12.4 cm for FDS and 10.9 cm for FDP, are longer than every measured normalised series (computed here).
   - So the "+1.4 SD" compares unlike quantities. It is not evidence for 12.4 cm.
2. **The measured series** (section 2): Lieber 1990 and 1992 (through `holzbaur2005`'s renormalisation; the tables are closed and still not read), `murray2000`, `liu2014`, `abrams2005`, `ward2006`, `mirakhorlo2016` and `ruggiero2016`.
   - In vivo ultrasound (`benoit2025`, `stevens2014`) and cadaver lengths without sarcomere normalisation (Brand 1981, An 1981, `campisi2023`) are left out: not like for like.
3. **Changed** (section 3), where a second multi-specimen series joins Lieber's:

   | Muscle | Model before, cm | Pooled, cm | Change |
   |---|---|---|---|
   | FCR | 6.30 | **5.74** | −8.8 % |
   | FDS (both parts) | 7.55 | **8.45** | +11.9 % |
   | FDP | 7.86 | **8.44** | +7.3 % |
   | ECRL | 8.10 | **8.93** | +10.2 % |
   | ECRB | 5.90 | **6.05** | +2.6 % |
   | ECU (both heads) | 4.10 | **4.57** | +11.4 % |
   | EPL | 5.40 | **5.26** | −2.7 % |

   - **Kept:**
     - FCU: 5.13 cm, the same as the model's 5.1 at the table's 1 mm.
     - PL, PQ, FPL, ED, EDM and EI: only the two single elderly donors join Lieber's series. The evidence is too thin (judgement, as carpus round 3 kept PL).
     - APL, EPB, anconeus and supinator: no confirmed normalised multi-specimen series.
   - **ECRB** moved by 1.5 mm, as the lead asked to be told.
4. **Tendon slack lengths** are re-derived by the builder from each muscle's unchanged operating rule, as for the elbow set (section 4). They change by 2 to 10 mm.
5. **What moved** (section 5). No measured test was loosened.

   | Comparison | Before | After | Measured |
   |---|---|---|---|
   | Wrist flexion peak (`delp1996`) | 19.9 N·m, +2.1 SD | 19.4 N·m, +1.9 SD | 12.2 (3.7) |
   | Flexion at 40° of flexion | 16.5 N·m, fails | 15.7 N·m, passes | 12.2 (3.7) |
   | Ulnar deviation | −1.0 SD | −1.2 SD, now the first failure | |
   | T-F2 palmar fingertip force | 42.8 N, +3.6 SD | 38.8 N, +2.7 SD | 27.9 (4.1) |
   | T-F1 Kursa's press | passes | passes, unchanged | |
   | Grip | 444 N | 412 N, +0.07 SD | 402 (131) |
   | Lumped grasp ask | 4.00 N per newton | 3.94 N per newton | band 1.5–3.9 |
   | FDP : FDS (lumped grasp) | 2.12 | 2.30 | |
   | Model force ratio FDP / FDS | 1.19 | 1.24 | volumes' 1.23 |

   - The grasp still fails, as before.
   - Garland's moment arms and the curl claims are unchanged.
   - The fibre-range check now fails on FCR (0.381 of optimal) and PL (as before). ECRL now passes it.
6. **What is missing** (section 6):
   - the Lieber 1990 and 1992 and Jacobson 1992 tables (n per muscle, SD, donors, fixation posture);
   - Jacobson's normalisation;
   - a normalised multi-specimen series for PL, PQ, FPL, ED, EDM, EI, APL, EPB, anconeus and supinator.

   Data requests are listed, not sent.

## 1. Why `holzbaur2007vol`'s PCSA is not the target

`holzbaur2007vol` (10 young adults, 5 F and 5 M, MRI) computes, in its equation 2 (p. 744),

PCSA = V / (L_meas / (L_m / L₀)).

Here V is the MRI volume, L_meas is the MRI centroid length from the muscle's first to its last appearance (tendon excluded), and L_m / L₀ is a ratio from cadaver studies (An 1981, Lieber 1990 and 1992, Jacobson 1992, Murray 2000, Langenderfer 2004). For muscles measured as compartments (FDS, FDP, ED and others) "average ratios" were used. The Discussion (p. 746) adds that no pennation factor is applied and that "we used an estimate of fiber length rather than optimal fiber length". The PDF was re-read here.

| Row | Mean volume over mean PCSA, cm | MRI length / that (implied L_m/L₀) |
|---|---|---|
| FDS | 12.37 | 1.98 |
| FDP | 10.90 | 2.15 |
| FCR | 8.92 | 2.53 |
| ECRB | 8.64 | 2.04 |
| FCU | 5.62 | 4.43 |

(computed here)

- FDS's and FDP's implied lengths are longer than every series in section 2: 6.50 to 9.87 cm after normalisation.
- A plausible cause is an average of compartment ratios applied to a whole-muscle MRI length (judgement; Lieber 1992's compartment muscle lengths are not read). The FDS compartments' bellies are shorter than the whole muscle's centroid path.
- The forearm share round's "+1.4 SD" therefore compares a PCSA from measured volume and normalised optimal fibre length with one from volume and an estimated fibre length. It is kept as a reported comparison, not a target.
- At the pooled lengths the model's FDS PCSA is 7.71 cm² (+0.9 SD of 6.0 (1.9)) and FDP's 9.53 cm² (+0.35 SD of 8.4 (3.2)) (computed here).

## 2. The measured series

| Series | n per muscle | Donors | Fixation | Normalised to | Read | Muscles here |
|---|---|---|---|---|---|---|
| Lieber, Fazeli, Botte 1990 (`lieber1990`) | 5 (25 muscles of 5 kinds, abstract) | not read | not read | 2.2 µm (`murray2000` Table 3 footnote, p. 950) | abstract; values through `holzbaur2005`'s renormalisation to 2.7 µm, and ECRL through `murray2000` Table 3 | FCR, FCU, ECRB, ECU, ECRL |
| Lieber et al. 1992 (`lieber1992`) | 154 muscles of 21 kinds (abstract): 7.33 per muscle (derived); `murray2000` gives N = 8 for BR and PT | not read | not read | 2.2 µm (same footnote) | abstract; values through `holzbaur2005` | FDS, FDP, PL, PQ, FPL, ED, EDM, EI, EPL |
| `murray2000` | 10 | 9 cadavers, 10 unembalmed arms; sexes per its Table 1 | frozen, then formalin | 2.8 µm | full (`a_murray2000_table2`) | ECRL 9.2 (1.8) cm |
| `liu2014` | 10 limbs | 5 donors (3 M, 2 F) of a study of 10 (6 M, 4 F, 26–49 y, mean 39.4) | formalin perfusion, 4 weeks | 2.7 µm (Table 1, after the 2015 erratum) | full text through page summaries (helper and the line-model round 2 helper agree on FCU and ECU) | FCR, FCU, ECRB, ECU by compartment |
| `abrams2005` (new) | 10 | 6 M, 4 F, 79 (3) y | fresh-frozen, then 10 % formalin 48–72 h in elbow extension and supination | 2.7 µm | full (helper; Internet Archive copy) | ECRB 6.17 (SE 0.27), EPL 5.44 (SE 0.25) cm |
| `ward2006` | 5 | not given | fresh-frozen, then fixed | 2.5 µm (p. 2816) | full (helper; Internet Archive copy) | FDS and FDP, digits 2–5. **Its fibre length is muscle length × Lieber 1992's L_f/L_m (p. 2816), not a dissected fibre** |
| `mirakhorlo2016` | 1 | F, 87 y | fresh-frozen, formalin after dissection | 2.7 µm | full | all but anconeus |
| `ruggiero2016` | 1 | F, 104 y | embalmed | 2.7 µm | full | all but PL. Measured sarcomere lengths run from 1.6 to 3.4 µm (helper's caution) |

**Left out, not like for like:**
- `benoit2025`: 18 living adults, ultrasound at rest, not normalised. It was the main input for ECU, APL and EPB.
- `stevens2014`: ultrasound, anconeus.
- `adkins2017`: ultrasound, ECU.
- `campisi2023`: FDS bundles, embalmed, not normalised.
- Li 2015: one embalmed donor, not normalised.
- Brand 1981 and An 1981: resting lengths.
- Hua 1999 and Lim 1999, quoted in `liu2014` Table 2: normalisation unknown.
- `friden2004`: abstract only, normalisation not stated.
- `kerkhof2018`: its table could not be read; it is normalised to 2.6 µm.

**Compartments.** A muscle measured as compartments is reduced to one length that keeps its total volume and cross-section: L = ΣV_i / Σ(V_i/L_i), the PCSA-weighted mean of the L_i. This is how the spec already weights `holzbaur2005`'s compartments, by peak force. For `ward2006` the weights are mass/L. `mirakhorlo2016`'s FDS II is two bellies in series, 52.1 + 34.9 mm, summed as in its own model.

## 3. Pooled values and the rule for changing the model

Each series is rescaled to 2.7 µm and weighted by specimens (computed here, cm):

| Muscle | Lieber | murray2000 | liu2014 | abrams2005 | ward2006 | Mirakhorlo | Ruggiero | Pooled | Model before | Applied |
|---|---|---|---|---|---|---|---|---|---|---|
| FCR | 6.3 (5) | | 5.17 (10) | | | 7.64 | 6.8 | **5.74** | 6.3 | yes |
| FCU | 5.1 (5) | | 4.75 (10) | | | 7.28 | 7.0 | 5.13 | 5.1 | kept (same at 1 mm) |
| ECRL | 9.35 (5) | 8.87 (10) | | | | 7.27 | 9.0 | **8.93** | 8.1 | yes |
| ECRB | 5.9 (5) | | 6.24 (10) | 6.17 (10) | | 3.51 | 6.3 | **6.05** | 5.9 | yes |
| ECU | 6.2 (5) | | 3.98 (10) | | | 4.56 | 2.3 | **4.57** | 4.1 | yes |
| FDS | 7.55 (7.33) | | | | 9.79 (5) | 7.05 | 9.71 | **8.45** | 7.55 | yes |
| FDP | 7.86 (7.33) | | | | 9.87 (5) | 6.50 | 7.44 | **8.44** | 7.86 | yes |
| EPL | 5.4 (7.33) | | | 5.44 (10) | | 4.40 | 3.2 | **5.26** | 5.4 | yes |
| PL | 6.4 (7.33) | | | | | 8.92 | – | 6.70 | 6.4 | kept |
| PQ | 2.8 (7.33) | | | | | 2.99 | 2.3 | 2.77 | 2.8 | kept |
| FPL | 5.5 (7.33) | | | | | 5.90 | 4.7 | 5.46 | 5.5 | kept |
| ED | 6.77 (7.33) | | | | | 4.20 | 3.90 | 6.19 | 6.77 | kept |
| EDM | 6.8 (7.33) | | | | | 4.35 | 3.1 | 6.14 | 6.8 | kept |
| EI | 5.9 (7.33) | | | | | 4.50 | 4.7 | 5.62 | 5.9 | kept |

- With Lieber 1992 at n = 8 instead of 7.33: FDS 8.41, FDP 8.41, ED 6.22, EPL 5.26 cm. The rule's answer is not sensitive to the unread n.
- **The Lieber values are renormalisations, not reads.** `holzbaur2005` says it renormalised the published lengths to 2.7 µm (p. 831). `murray2000` says Lieber's are at 2.2 µm. One cross-check: `liu2014` Table 2 quotes Lieber's ECU as 5.07 ± 0.25 cm (n 5). That is 6.22 cm at 2.7 µm, against `holzbaur2005`'s 6.2.
- **ECRL:** `holzbaur2005` took 8.1 cm from the one `murray2000` specimen whose bones it digitised (p. 831), not from the series mean. The series mean is 9.2 (1.8) cm at 2.8 µm, or 8.87 at 2.7. That alone breaks the owner's "mean of the measured distribution".
- **ECU:** round M-A's 4.1 cm was pooled with `benoit2025`'s living ultrasound. Like for like, `liu2014`'s young donors (3.98) and Lieber's (6.2) give 4.57 cm.
- **The rule for applying (judgement):**
  - A value moves only where a second multi-specimen series (n ≥ 5) joins Lieber's.
  - Where only the two single elderly donors join it, the pooled mean is reported but not applied. Two donors aged 87 and 104, one with sarcomere lengths of 1.6 to 3.4 µm, should not move a value that rests on seven to eight specimens. Carpus round 3 kept PL against one of them for the same reason (`palmaris-longus-operating-range-unvalidated`).
  - Applying the full pool was also tried. With ED, EDM and EI shortened, the extensor indicis overstretches in the grasp's full range: the tenodesis test stops with "no equilibrium below five times the maximum isometric force" (our run). That is a second reason to wait for Lieber's table.
- **Pennation** is kept at `holzbaur2005`'s values: FDS 5.8° and FDP 7.0° are the compartments' force-weighted means.

## 4. The model change

- **`models/arm/spec.toml`:** nine `fibres` entries for FCR, FDS ×2, FDP, ECRL, ECRB, ECU ×2 and EPL. Each locator lists every series with its n and normalisation.
- **`models/arm/register/arm.toml`:**
  - the nine parameters are now `pooled`, `several sources`, and their candidates are marked `used`;
  - new candidates for `liu2014`, `abrams2005`, `ward2006` and `murray2000`;
  - the finding `forearm-fibre-length-series`;
  - `ecu-fibre-length` is marked superseded;
  - `gaps.toml` drops the eight keys that now have several sources.
- **Data:**
  - `reference/measurements/b_liu2014_table1_forearm_compartment_architecture.csv`;
  - `b_abrams2005_table2_pt_ecrb_epl_architecture.csv`;
  - subject records for both;
  - the `abrams2005` source (`reference/sources/forearm-fibre-lengths.toml`);
  - notes added to `lieber1990`, `lieber1992`, `jacobson1992`, `ward2006`, `liu2014` and `holzbaur2007vol`.
- **Generated by the builder:** `arm.json`, `build-report.md`, `tissue.json`, `tissue-report.md`.

**Tendon slack lengths.** The builder sets each tendon slack length from the muscle's operating entry, so the fibres sit at the stated normalised length in the stated posture:
- `middle` for FCR, FDS, FDP, ECU and EPL;
- `elbow_flexors` (1.23 at 10° of elbow flexion) for ECRL;
- ECRB's own (1.26 at the neutral wrist, `lieber1997acta` and `cromie2013`).

This is the elbow set's way: its slack lengths follow its operating rules, not the cadaver studies' musculotendon lengths. Those are other bodies' paths and would not fit the atlas's. No operating rule changed.

| Muscle | L₀, cm | Peak force, N | Tendon slack length, mm |
|---|---|---|---|
| FCR | 6.30 → 5.74 | 284.6 → 312.3 | 211.4 → 217.0 |
| FDS (humero-ulnar) | 7.55 → 8.45 | 374.6 → 334.7 | 304.3 → 295.3 |
| FDS (radial) | 7.55 → 8.45 | 131.7 → 117.7 | 223.9 → 214.9 |
| FDP | 7.86 → 8.44 | 600.4 → 559.1 | 212.9 → 207.2 |
| ECRL | 8.10 → 8.93 | 238.5 → 216.3 | 207.4 → 197.2 |
| ECRB | 5.90 → 6.05 | 188.6 → 183.9 | 218.9 → 217.1 |
| ECU (humeral) | 4.10 → 4.57 | 132.2 → 118.6 | 250.1 → 245.4 |
| ECU (ulnar) | 4.10 → 4.57 | 81.4 → 73.0 | 84.0 → 79.3 |
| EPL | 5.40 → 5.26 | 63.0 → 64.6 | 155.5 → 156.9 |

- FDS (both parts) + FDP: 1106.7 → 1011.5 N.
- FDP / FDS in force: 1.19 → 1.24. The measured volume ratio is 1.23, because the two fibre lengths are now nearly equal.
- `holzbaur2007vol`'s PCSA ratio, 1.40, comes from its unequal estimated lengths (section 1).

**ECRL's tissue body** (`tissue.json`) takes the new force and length: peak force 238.5 → 216.3 N, tendon slack 207.4 → 197.2 mm (`tissue-report.md`). Its volume is unchanged. The 2 kg tissue curl is the lead's to re-run. ECRB has no committed body (staged by tissue round 19), and its 1.5 mm change is reported to the lead.

## 5. What moved

Release builds, on the merge before H2d (identical forearm model). Before is 0522dfbc; after is this round.

### 5.1 Wrist strength (`atlas_forearm.rs`)

| Comparison | Before | After | Measured |
|---|---|---|---|
| `delp1996` flexion peak | 19.9 N·m at −30° (+2.1 SD) | 19.4 at −35° (+1.9 SD) | 12.2 (3.7) |
| extension peak | 6.3 (−0.4 SD) | 6.2 (−0.4 SD) | 7.1 (2.1) |
| radial deviation | 9.3 (−0.8 SD) | 9.4 (−0.8 SD) | 11.0 (2.0) |
| ulnar deviation | 7.3 (−1.0 SD) | 7.0 (−1.2 SD) | 9.5 (2.2) |
| flexion at 40° of flexion | 16.5 (+1.16 SD, fails) | 15.7 (+0.95 SD, passes) | 12.2 (3.7) |
| `holzbaur2007mom`, five men, mean ratio | flexion 0.85, extension 0.46 | 0.83, 0.45 | window 0.9–1.1 / 0.45–0.7 |
| every study of men, weighted mean SD | ext −1.77, flex +1.22, ulnar −0.66, radial −0.52 | −1.87, +1.14, −0.90, −0.51 | each within ±1 |

- The same three strength tests fail before and after. `wrist_strength_compared_with_measurements` now stops at ulnar deviation (−1.16 SD), because flexion at 40° comes inside its window.
- Flexion falls with FDS (−11 %) and FDP (−7 %), offset by FCR (+10 %).
- Ulnar deviation loses ECU (−10 %).
- Extension loses ECRL (−9 %) and ECU.

**Fibre range** (`fibre_lengths_stay_within_reach…`, limits 0.40–1.70 of optimal): fails before (PL 0.372, ECRL 0.354) and after (PL 0.372, FCR 0.381). ECRL's longer fibres bring it inside. FCR's shorter fibres take it outside. Not loosened.

### 5.2 The hand (`hand_h2.rs`, H2's staged digits)

- **T-F1, Kursa's press:** passes, unchanged: FDP 1.98 N per N (−0.6 SD), FDS 1.57 (+0.1 SD). The press is statically determinate and the totals do not enter.
- **T-F2, `valerocuevas1998`'s index fingertip forces:** palmar 42.8 → 38.8 N against 27.9 (4.1), +3.6 → +2.7 SD.
  - The slips: FDP index 114 → 104 N; FDS index 97 + 35 → 88 + 32 N.
  - Medial 2.2, lateral 7.9 and dorsal 4.1 N are unchanged. They are set by the interossei (H2d).
  - Still failing. The palmar excess is now about two thirds of what it was. The rest is not the fibre lengths' to explain (judgement).
- `hand_h2_grip.rs`: the pinch fails before and after (H2c's and H2d's); the grip on the phalanges passes.

### 5.3 Grip and the lumped grasp (`grasp.rs`)

- **Grip** (`mcfarland2023` after `odriscoll1992`, 402.1 (131.4) N): strongest 444 → 412 N at 80° of extension (+0.32 → +0.07 SD). At 40° of flexion 337 → 328 N, 20 % weaker (27 % measured). Passes.
- **The held 2 kg:** FDS 25.1 → 23.4 N, FDP 53.2 → 53.8 N.
  - FDP:FDS 2.12 → 2.30. The model's own window is re-pinned from 2.0–2.25 to 2.2–2.4, with a comment.
  - 3.99 → 3.94 N of FDS + FDP per newton held, against R18e's 1.5–3.9. Still failing, not loosened.
  - The cause is the lumped grasp's least-squared-activation sharing (forearm share round, section 4.4).
- **The 2 kg curl:** the welded hand's flexors 38.6–43.6 → 34.5–38.7 N; the grip law's least 34.5 N.
  - Still failing. The assertion compares a strength-proportional tension with a load-set one, which is a model property (forearm share round).
  - A sensitivity run with FDS and FDP 20 % longer passed it.

### 5.4 Moment arms and the curl claims

- Paths are not changed. `carpus_round2` (FCU 13.4/14.3 mm), `carpus_round3` (Garland's 12 moment arms within 2 SD) and `atlas_forearm`'s moment-arm tests pass.
- `strength_refit` (58.7 N/cm²), `atlas_arm` (Frey-Law) and `atlas_lift` (line-model curl) pass.
- The workspace run's re-pinned curl quotes are in section 7.

## 6. What is missing (data requests, listed, not sent)

Added to `data-requests.md`, section 1:
- **Lieber et al. 1992** (J Hand Surg Am 17:787): the table, with n per muscle, SD, donor sex and age, fixation posture and the normalisation. It would replace the pooled weight of 154/21 and `holzbaur2005`'s renormalised means, and decide PL, PQ, FPL, ED, EDM and EI.
- **Lieber et al. 1990** (J Hand Surg Am 15:244): the wrist movers' table, including ECRL (seen only in `murray2000` Table 3), with SDs and donors.
- **Jacobson et al. 1992** (J Hand Surg Am 17:804): the sarcomere length it normalises to, so that APL and EPB can be pooled like for like. Until then they keep `benoit2025`'s living ultrasound.

Also wanted, not yet listed:
- a normalised multi-specimen series for anconeus and supinator (only `ruggiero2016`'s one donor, and An 1981 unnormalised);
- Campisi 2024's FDP table (PMC captcha);
- `kerkhof2018`'s Table 1 (garbled in the copies reached).

## 7. Tests and checks

**Workspace** (`cargo test --workspace --release --no-fail-fast`, after merging f532fc30, before the re-pins below): **1,389 passed, 38 failed, 110 ignored.**

- **33 fail on the base**: hand H2d's list (`hand-h2d.md` section 6), less grip strength and the grasp chapter, which this round's re-pin makes pass. H2d's list names 35 tests, though its text counts 34. The 33 are:
  - wrist strength ×3; fibre ranges ×2 (`atlas_forearm` now FCR and PL, `atlas_shoulder`'s supraspinatus);
  - stature; fit-to-person ×3; joint levers ×4; the anatomy chapter's tables ×2;
  - beside-the-bodies, held tendons, the laboratory's chapter, bone bending, six freedoms, ligament bundles;
  - the real elbow ×3, valgus stiffness, opening under a moment, the weight curl;
  - a muscle held at both ends;
  - `grasp.rs` ×2;
  - T-F2, the pinch and the index's abduction (H2d's).
  
  All are measured misses or chapter quotes of other lanes, and none is loosened. The anatomy chapter's table test still stops first at the deltoid's row; this round's nine rows were updated.
- **Five were this round's, all quotes of the model, re-pinned with their earlier values in comments:**
  - `atlas_shoulder.rs` `the_whole_arm_moves_a_held_kilogram_to_a_target_pose`: 0.42°, 0.05°, 8.85 and 7.99 J (were 0.41°, 0.02°, 8.87 and 8.00 J);
  - `…_with_stretching_tendons`: 0.03° and 9.31 J (were 0.01° and 9.32 J);
  - `tendons_reckoned_at_slack_length_leave_the_held_arm_off_its_target`: it pinned a runaway, which no longer happens. With ECU's fibres at 4.57 cm the run reaches its end, the wrist 12.5° off in deviation (strayed 15.0°). The test now pins that, as before round M-A it pinned 8.2° off in flexion;
  - `biomech_labs` `arm_catchup.rs` `grasp_reproduces_the_worked_example` and `grip_strength_against_measurement_and_the_flexed_wrist`: FDS 17.1, FDP 39.3, interossei 11.2 N, 2.88 N per newton, strongest 363 N, margin 4.80 N per newton; grip 412 and 328 N. They pass, with `arm/grasp.md` updated to match. H2d listed both as failing on its base. A probe run that printed every quote of `arm_catchup.rs` found only this round's numbers differing.
- **Re-run after the re-pins** (release): `atlas_shoulder` (those three and the girdle run) pass; `arm_catchup` 10 of 13 (beside-the-bodies, held tendons, bone bending, as on the base); `arm_part` as on the base.
- **Expected workspace count after the re-pins: 33 failures, all on the base.** The whole workspace was not re-run after the re-pins.

**Other checks:**
- `cargo clippy --release -p arm_builder -p biomech_arm -p biomech_labs --all-targets -D warnings`: clean. Clippy caught a field no test read since the reckoning test changed; it is now printed in the stopped run's message.
- rustfmt on the changed test files.
- `arm_builder --check`: passes (after the merge).
- `arm_builder --volume --check`: not run. The labelled volume does not read fibre lengths.
- `python3 -I tools/research/r26a/r26a_fibre_lengths.py`: 98 of 98.
- `python3 tools/book/sources.py check`: 2,152 sources ok (2,180 after the second merge).
- **After the second merge (f7b81b71):** `arm_builder` regenerated nothing new; `atlas_forearm`, `grasp`, `hand_h2`, `hand_h2_grip`, `carpus_round2`, `carpus_round3`, `strength_refit`, `atlas_arm`, `atlas_lift`, the four `atlas_shoulder` held-kilogram runs and `arm_catchup` were re-run in release, every number quoted here unchanged and the same tests failing; clippy clean. The book and labcheck were run before it.
- `./book/build.sh`: built. `node tools/labcheck/labcheck.mjs`: 109 laboratories, 0 failed.
- Proofs not touched.

## 8. For the lead and the owner

1. **The applying rule** (section 3): a second multi-specimen series must join Lieber's. Applying the full pool would also move PL (+4.7 %), ED (−8.6 %), EDM (−9.7 %), EI (−4.7 %), FPL and PQ (about 1 %), and makes EI overstretch in the grasp's range. Confirm the rule, or ask for the full pool.
2. **ECRB** moved from 5.90 to 6.05 cm (tissue round 20's body). Its tendon slack length is 217.1 mm (was 218.9).
3. **ECRL's tissue body** took the new length and force. The 2 kg tissue curl needs re-running.
4. **T-F2 palmar** is still +2.7 SD. The fibre lengths are now measured; the remaining excess is for the hand lane.
5. **Pronator teres** (elbow set, not changed here) has three normalised series that disagree with the model's 4.9 cm, which is again one `murray2000` specimen. `murray2000`'s mean is 5.5 (1.2) cm at 2.8 µm (n 9). `abrams2005` gives 7.02 (SE 0.49) cm (n 10). `liu2014` gives 7.65 and 5.66 cm by head (n 10). A like-for-like pool would lengthen it by about a quarter. That is for the elbow set's owner.

## Sources

| Id | Used for | Read |
|---|---|---|
| `abrams2005` (new) | ECRB and EPL normalised fibre length, n 10 | full (Internet Archive copy of the laboratory PDF) |
| `liu2014` | FCR, FCU, ECRB and ECU by compartment, n 10 | full, through page summaries |
| `ward2006` | FDS and FDP, n 5; its 2.5 µm normalisation and fibre-length method | full |
| `murray2000` | ECRL's series mean; Lieber's 2.2 µm and ECRL | full |
| `holzbaur2005` | Lieber's values renormalised to 2.7 µm; ECRL's one specimen | full |
| `holzbaur2007vol` | the PCSA method (section 1) | full |
| `lieber1990`, `lieber1992`, `jacobson1992` | n from the abstracts; values only through `holzbaur2005` and `murray2000` | abstract |
| `mirakhorlo2016`, `ruggiero2016` | single donors, normalised | full |
| `benoit2025`, `stevens2014`, `adkins2017`, `campisi2023` | in vivo or unnormalised: candidates, not pooled | as registered |
| `delp1996`, `holzbaur2007mom`, `valerocuevas1998`, `kursa2005`, `mcfarland2023`, `garland2018` | the comparisons of section 5 (unchanged entries) | as registered |
