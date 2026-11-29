# R37a: muscle architecture beyond Holzbaur's second-hand table

Written 2026-11-28 by research lane R37a on `worktree-agent-afa6dc57d85733de2`, from `feature/accurate-arm-baseline` (fast-forwarded at the start).

**The brief.** Gap ranks 5, 6 and 23 (`models/arm/register/gaps.toml`) list the muscles whose fibre lengths, pennation, operating lengths or volumes still rest on one source. For each, the lane was asked:
- to find sarcomere-normalised fibre lengths and pennation, sarcomere lengths at stated joint angles, and a second living-adult MRI series of forearm volumes;
- to apply R26a's pooling rule (judged): **a value moves only where a second sarcomere-normalised series of five or more specimens joins the first**;
- to compare each pooled value with `models/arm/spec.toml` (read only), in SD and per cent, and to give the effect on peak force.

**How it was done.**
- One research helper searched for shoulder series and forearm volumes. Its readings are marked "(helper)". Every number used here was re-read by the lane: page images for the scanned papers, two independent text extractions for the PMC manuscripts.
- Downloads are in `local/research-data/r37a/` and `r37a-helper/`. Nothing in them was run.
- No cargo, builds, tests or simulations were run (low-resource mode). No model, spec, Rust, book, lab or proof file was changed.
- `tools/research/r37a/r37a_architecture.py` computes every number below. Run it with `python3 -I`; it checks 21 of 21 values and exits 1 on a mismatch. Its output is `out_r37a.txt`.

**Labels.**
- **Measured**: read from a source.
- **Derived**: computed from sourced values. Examples: rescaling to 2.7 µm by 2.7/s; SD = SEM × √n; compartments reduced to one length by weighting with cross-section (PCSA); pools weighted by specimens.
- **(judgement)**: a reading of the evidence.

**Words used.**
- *Sarcomere*: the repeating contractile unit of a muscle fibre.
- *Normalised fibre length*: a dead fibre's length scaled to a standard sarcomere length (here 2.7 µm). It is the model's optimal fibre length L₀.
- *Pennation*: the angle of the fibres to the line of pull.
- *Pooled SD*: the spread of all specimens of all series together. It is the mixture SD, √((Σ(nᵢ−1)sdᵢ² + Σnᵢ(mᵢ−M)²)/(N−1)) (derived).

## Summary

1. **Three originals were read in full.**
   - **Lieber 1992 Table I** is now transcribed for every muscle on the list. It gives n 5–9 per muscle with SEM; the fibres are normalised to 2.2 µm; donor sex and age are not reported.
   - **Jacobson 1992 Table I** is open through the Lieber laboratory's archived folder. It gives APL and EPB with n 9 and SD. Its normalisation is not printed; 2.2 µm is derived from `holzbaur2005`'s renormalisation.
   - **Friden & Lieber 2001** gives the posterior deltoid and all three triceps heads (n 7, 2.5 µm).
   - Still closed: Langenderfer 2004 and Kleinbreteler 1999. Kleinbreteler's data stay cited through the CC0 deposit `veeger2024-4tu`. Lieber 1990 and Burkholder 2001 had already been read by R26b.
2. **New series.**
   - `viladieguez2026` (Ward laboratory, 12 shoulders aged 50 y, 2.7 µm) covers the deltoid's three parts, teres major and two parts of pectoralis major.
   - **Its four cuff rows equal `mathewson2014`'s human rows to the last digit.** They are one series of 12 shoulders, not two. This also supplies `mathewson2014`'s missing donor data.
   - `langenderfer2006` (10 shoulders) divides a *fresh* fascicle length by the sarcomere length of *excised, fixed* fascicles. That is judged not like for like, and it is given as a sensitivity only. Its lengths are 1.2–1.7 times `ward2006cuff`'s.
3. **R26a's rule now moves seven muscles** (section 2, table below; the change applies to every head of a muscle). It moves none of the forearm muscles on the list.
4. **APL and EPB conflict.** Like-for-like cadaver data (Jacobson, n 9) give 7.1 and 6.8 cm. The model uses living ultrasound without normalisation (`benoit2025`), 3.8 and 3.7 cm. Only one normalised multi-specimen series exists, so the rule does not apply. The model's values break the rule's like-for-like condition, which R26a adopted after those values were set. Taking the cadaver pool would cut both muscles' peak forces by about 40 %. This is for the owner (section 2.3).
5. **Supinator** has no normalised multi-specimen series. The two single donors give 2.48 cm; the model has 3.3 cm (An 1981, unnormalised, through `holzbaur2005`).
   **Anconeus** has only one normalised donor (2.1 cm); the model has `stevens2014`'s living 4.4 cm.
6. **Sarcomere lengths at stated postures** (section 4):
   - The cuff's operating lengths now pool two like-for-like series. Supraspinatus moves 1.196 → 1.172 and teres minor 1.037 → 1.067; the others change by under 0.03.
   - The extensor digitorum's living sarcomeres are 3.26 µm with the fingers flexed and 3.11 µm with them extended (`llewellyn2008`, 3 adults; wrist angle not stated).
7. **Forearm volumes** (section 5): `riem2026` adds 102 living adults (53 F, 49 M, 30 y) by sex, against `holzbaur2007vol`'s 10.
   - The forearm-set totals agree: 436 mL against 445 cm³.
   - The shares do not. PQ is ×0.73 of Holzbaur's share, supinator ×0.84, anconeus ×0.86 and FDS ×0.88. FCR+PL is ×1.19, the deep extensors ×1.20 and ECU ×1.15.
   - Female and male shares differ by under 0.6 percentage points.
   - Riem's licence is non-commercial (CC BY-NC-ND), so its verbatim table stays in `local/`. Only derived shares are used here.

**Muscles that qualify under the rule.** Model values are from `spec.toml`; peak forces are from `models/arm/build-report.md`, scaled as volume over L₀ with the volume unchanged.

| Muscle | Pooled L₀, cm (SD, N) | Model, cm | Model vs pool | Peak force if moved |
|---|---|---|---|---|
| deltoid, spinal part | **11.91** (2.52, 20) | 13.7 | +15.1 %, +0.71 SD | ×1.151: 502.9 → 578.8 N |
| supraspinatus | **5.12** (1.10, 23) | 5.5 | +7.4 %, +0.35 SD | ×1.074: 533.9 → 573.4 N |
| infraspinatus (both parts) | **7.00** (1.44, 23) | 7.6 | +8.5 %, +0.41 SD | ×1.085: 463.7 → 503.1 N each |
| teres minor | **6.59** (1.48, 23) | 7.4 | +12.3 %, +0.55 SD | ×1.123: 218.3 → 245.2 N |
| subscapularis (three parts) | **6.09** (1.41, 23) | 6.2 | +1.7 %, +0.07 SD | ×1.017: 521.0 → 529.9 N each |
| triceps, lateral head | **7.92** (2.43, 16) | 9.0 | +13.6 %, +0.45 SD | ×1.136: 847.2 → 962.4 N |
| triceps, long head | **10.58** (3.00, 17) | 13.4 | +26.6 %, +0.94 SD | ×1.266: 583.7 → 739.0 N |

- All seven model values lie inside 1 SD of the pools.
- Every move makes a muscle stronger, which is the direction of the model's measured shortfalls in shoulder abduction (0.42 of Holzbaur's men) and elbow extension (0.69), as last quoted in `models/arm/build-report.md` (tissue round 14 refit text; not re-measured here).
- The cuff values replace R26a-style pools that included `zhang2024`'s DTI lengths. DTI (diffusion-tensor MRI) gives fascicle lengths that are not normalised to sarcomere length.

## 1. What was read

| Source | Status before | Read now | What it gives |
|---|---|---|---|
| `lieber1992` | full for PT and PL only (R26b, R30a) | Table I (p. 791) transcribed from the page image | Rows for PQ, EDC I, M, R and S, EDQ, EIP, EPL, PL, FPL and BR, each with n, SEM, pennation, mass and PCSA. Methods (pp. 788–789): 18 cadaver specimens and 154 muscles. Immersion-fixed 24–48 h with the elbow at 90°, wrist neutral, forearm supinated and fingers free. Normalised to 2.2 µm. No per-muscle sarcomere lengths, sex or age. |
| `jacobson1992` | not read (closed) | Full, from the scanned laboratory PDF in the Internet Archive | Table I (p. 806, mean ± SD, n 9): APL 58.1 ± 7.4 mm, 7.5°; EPB 55.0 ± 7.5 mm, 7.2°. Nine cadaver limbs; sex and age not given. Its Methods cite Lieber 1990 and 1992; no normalising length is printed. `holzbaur2005`'s 7.1 and 6.8 cm equal these values × 2.7/2.2, so 2.2 µm is **derived**. |
| `friden2001deltoid` | abstract | Full, laboratory PDF in the Internet Archive | Table 2 (p. 151, mean ± SEM): posterior deltoid 123.1 ± 7.8 mm (0°); triceps medial 64.5 ± 3.8 (14.5°), lateral 66.5 ± 5.4 (8.3°), long 85.3 ± 9.5 (6.3°). Fresh cadavers perfusion-fixed through the carotid artery. Three of 10 specimens were excluded for poor fixation, leaving n 7. Normalised to 2.5 µm. The earlier subject record said "embalmed"; that is corrected. |
| `viladieguez2026` (new) | – | Full text, two text extractions of the PMC author manuscript | 12 middle-aged shoulders (5 F, 7 M; 50 ± 6 y; 1.71 m; 73.4 kg), fixed at 0° abduction, flexion and rotation; normalised to 2.7 µm; mean ± SE. The deltoid's three parts, teres major, two pectoralis parts and the cuff (= `mathewson2014`). Its elderly group is cited as "20 elderly" from `ward2006cuff`, which reports 10: a conflict, recorded. |
| `langenderfer2006` (new) | – | Full text, two extractions (PMC author manuscript) | 10 fresh-frozen shoulders (7 M, 3 F); supraspinatus and infraspinatus sub-regions and teres minor; normalised to 2.8 µm. Lengths were measured fresh. The muscles were then fixed off the bone, and the sarcomeres were measured in fascicles dissected from the fixed interior (section 2.5). |
| `llewellyn2008` (new) | – | Full, authors' laboratory PDF | Extensor digitorum sarcomeres in 3 living adults (section 4). |
| Langenderfer 2004 | abstract | still closed | Neither the helper nor the lane found an open copy: Unpaywall, Europe PMC, Deep Blue, the Internet Archive and searches. Holzbaur's shoulder fibre lengths still rest on it, unread. |
| Kleinbreteler 1999 | abstract | not re-read | Its values stay cited through `veeger2024-4tu` (owner's rule). One embalmed man, so it cannot be a second multi-specimen series. |
| Veeger 1991 and 1997 | registered | abstracts only (helper) | No sign that sarcomere lengths were measured; not usable. |
| Lieber 1990, Burkholder 2001 | full (R26b) | unchanged | – |

**Left out as not like for like** (no sarcomere normalisation). These are registered as candidates:
- `dediego2022`: anconeus 3.3 ± 0.4 cm; 5 men aged 86 y.
- `gomez2022`: deltoid 7.5, 4.5 and 9.2 cm; 6 men aged 81–91 y.
- `normand2025`: thumb muscles; 19 hands.
- `vetter2023`: infraspinatus by DTI.
- Peterson 2011 and Fung 2009: abstracts only, no sarcomere normalisation.

## 2. Muscles × sources (optimal fibre length, cm at 2.7 µm)

**Notation.** Each cell is a series mean (SD) with its n. "1d" marks a single elderly donor (`mirakhorlo2016`, 87 y; `ruggiero2016`, 104 y). Bracketed values are not normalised and are left out of the pool. Rule: ✔ means two normalised series of n ≥ 5 exist.

### 2.1 Forearm (PL, PQ, FPL, ED, EDM, EI)

| Muscle | Lieber 1992 (n) | Other normalised | Not normalised | Pool (SD, N) | Rule | Model | Model vs pool | Force × if moved |
|---|---|---|---|---|---|---|---|---|
| PL | 6.38 (0.93) n 6 | Mirakhorlo 8.92 (1d) | – | 6.74 (1.28, 7) | – | 6.40 | −5.1 %, −0.27 SD | 0.949 |
| PQ | 2.82 (0.69) n 8 | Mirakhorlo 2.99, Ruggiero 2.30 (1d) | – | 2.79 (0.64, 10) | – | 2.80 | +0.5 %, +0.02 SD | 1.005 |
| FPL | 5.52 (0.77) n 9 | 5.90, 4.70 (1d) | [`benoit2025` 6.5 (0.8), n 18, living] | 5.48 (0.75, 11) | – | 5.50 | +0.3 %, +0.02 SD | 1.003 |
| ED | 6.79 (0.98) n 6.5* | 4.20, 3.90 (1d) | – | 6.14 (1.50, 8.5) | – | 6.77 | +10.2 %, +0.42 SD | 1.102 |
| EDM | 6.75 (1.20) n 7 | 4.35, 3.10 (1d) | – | 6.08 (1.72, 9) | – | 6.80 | +11.9 %, +0.42 SD | 1.119 |
| EI | 5.89 (0.69) n 6 | 4.50, 4.70 (1d) | – | 5.57 (0.84, 8) | – | 5.90 | +6.0 %, +0.40 SD | 1.060 |

\* ED is Lieber's four slips reduced by PCSA: 6.79 cm (derived). `holzbaur2005`'s force-weighted value is 6.77. The n is the slips' mean, 6.5 (derived).

- **None qualifies.** Only the two single elderly donors join Lieber's series, so the rule keeps the model's values.
- **What changes from R26a** is the record, not the values. Lieber's n per muscle is now read rather than taken as 154/21 = 7.33. The pools differ from R26a's by at most 0.05 cm (ED's 6.19 is now 6.14).
- **Every model value lies within 0.45 SD of its pool.** The single donors pull ED, EDM and EI 6–12 % shorter. R26a's tenodesis run warns that a shorter EI overstretches in the grasp, so those values should wait for a second series.

### 2.2 Supinator and anconeus

| Muscle | Normalised series | Not normalised | Pool | Model (source) | Model vs pool |
|---|---|---|---|---|---|
| supinator | Mirakhorlo 2.66, Ruggiero 2.30 (1d each) | An 1981 3.3 (n 4, via `holzbaur2005`) | 2.48 (0.25, 2) | 3.3 (An 1981) | +33 %, +3.2 SD of two donors |
| anconeus | Ruggiero 2.10 (1d) | `stevens2014` 4.4 ± 0.9 at 90° (living, 10 men); `dediego2022` 3.3 ± 0.4 (5 men, 86 y) | 2.10 (1 donor) | 4.4 (`stevens2014`) | +110 % |

- **Neither muscle has a normalised multi-specimen series.** The SD for the supinator is that of two donors and is not meaningful.
- The supinator's model value is An's unnormalised cadaver length. Taking the two donors' 2.48 cm would raise its peak force ×1.33 (307.5 → 409.3 N).
- The anconeus's 4.4 cm is a living fascicle length at 90° without sarcomere normalisation. Its operating rule (`anconeus`: 1.00 at 90°) makes that length optimal by assumption.
- **Neither is moved.** Both need a series (data requests).

### 2.3 APL and EPB: like-for-like cadaver data against living ultrasound

| Muscle | `jacobson1992` (n 9) | Single donors | `benoit2025` (living, not normalised, n 18) | Normalised pool (SD, N) | Model | Model vs pool | Force × if moved |
|---|---|---|---|---|---|---|---|
| APL | 7.13 (0.91) | 5.01, 3.40 | 3.8 (0.4) | 6.60 (1.48, 11) | 3.8 | −42.4 %, −1.89 SD | 0.576 (161.3 → 92.9 N) |
| EPB | 6.75 (0.92) | 4.05, 2.70 | 3.7 (0.5) | 6.14 (1.62, 11) | 3.7 | −39.7 %, −1.50 SD | 0.603 (61.3 → 37.0 N) |

- **Before R26a** the model took `benoit2025`, pooled with the two donors (finding `thumb-extensor-abductor-fibre-length`, 2026-11-16). That was before the like-for-like rule.
- **Under R26a's rule** `benoit2025` is excluded, as it was for ECU. But only one normalised multi-specimen series remains, so the rule moves nothing. **The model therefore holds a value the rule itself would not have chosen.**
- **Why they differ** (judgement):
  - Benoit's subjects sat with the elbow at 120–140° and the thumb at rest, and fascicle length is not optimal length.
  - Jacobson fixed the limbs with the fingers flexed. Normalising should remove fixation stretch, but only if the measured sarcomeres represent the whole fibre.
  - The two single donors fall between the two series.
- **Not resolved here.** It is listed as a decision for the owner (section 6, item 4) and as a data request: a normalised series, or living sarcomere lengths in APL or EPB.

### 2.4 Shoulder (deltoid, cuff, teres major, pectoralis major, coracobrachialis)

| Muscle | Series (normalised) | Pool (SD, N) | Rule | Model (source) | Model vs pool | Force × if moved |
|---|---|---|---|---|---|---|
| deltoid, clavicular | `viladieguez2026` 12.14 (1.58) n 12; Ruggiero 9.7 | 11.95 (1.65, 13) | – | 9.8 (Langenderfer via Holzbaur) | −18.0 %, −1.30 SD | 0.820 |
| deltoid, acromial | `viladieguez2026` 10.20 (2.87) n 12; Ruggiero 9.2 | 10.12 (2.76, 13) | – | 10.8 | +6.7 %, +0.25 SD | 1.067 |
| **deltoid, spinal** | `friden2001deltoid` 13.29 (2.23) n 7; `viladieguez2026` 11.39 (2.37) n 12; Ruggiero 8.4 | **11.91 (2.52, 20)** | ✔ | 13.7 | +15.1 %, +0.71 SD | 1.151 |
| **supraspinatus** | `ward2006cuff` 4.50 (1.01) n 10; `mathewson2014` = `viladieguez2026` 5.65 (0.96) n 12; Ruggiero 5.0 | **5.12 (1.10, 23)** | ✔ | 5.5 (pool with `zhang2024` DTI) | +7.4 %, +0.35 SD | 1.074 |
| **infraspinatus** | 6.57 (1.04) n 10; 7.60 (1.41) n 12; Ruggiero 4.2 | **7.00 (1.44, 23)** | ✔ | 7.6 (Langenderfer via Holzbaur) | +8.5 %, +0.41 SD | 1.085 |
| **teres minor** | 6.09 (1.11) n 10; 7.25 (1.40) n 12; Ruggiero 3.7 | **6.59 (1.48, 23)** | ✔ | 7.4 | +12.3 %, +0.55 SD | 1.123 |
| **subscapularis** | 6.00 (1.49) n 10; 6.36 (1.27) n 12; Ruggiero 3.8 | **6.09 (1.41, 23)** | ✔ | 6.2 (pool with DTI) | +1.7 %, +0.07 SD | 1.017 |
| teres major | `viladieguez2026` 10.74 (2.86) n 12; Ruggiero 3.6 | 10.19 (3.38, 13) | – | 10.9 (MRI muscle-length bound) | +7.0 %, +0.21 SD | 1.070 |
| pectoralis major, clavicular | `viladieguez2026` 13.81 (2.86) n 12 | 13.81 | – | 14.4 | +4.3 %, +0.21 SD | 1.043 |
| pectoralis major, sternocostal | `viladieguez2026` 16.30 (2.71) n 12 | 16.30 | – | 13.8 | −15.3 %, −0.92 SD | 0.847 |
| pectoralis major, abdominal | none | – | – | 13.8 | – | – |
| coracobrachialis | Ruggiero 8.8 (1d) | – | – | 9.3 | – | – |

**Reading** (judgement):
- **Posterior deltoid.** Two Lieber–Ward laboratory series qualify, one perfusion-fixed and one immersion-fixed. The model's 13.7 cm sits above both means. The pooled 11.91 cm would make the posterior deltoid 15 % stronger.
- **Front and middle deltoid, teres major and the pectoralis parts.** Each has one new multi-specimen series. `viladieguez2026` puts the front deltoid's fibres 18 % longer than the model's and the sternocostal pectoralis 15 % longer. It supports the model's teres major (10.9 cm, set in round M-A from an MRI bound) within 0.2 SD.
- **Cuff.** The model's supraspinatus and subscapularis pools (2026-11-16) included `zhang2024`'s living DTI fascicles. R26a's like-for-like rule leaves those out; that rule was adopted on 2026-11-28, after the cuff pools.
  - Normalised cadaver series only: supraspinatus 5.12 cm (−7 %), subscapularis 6.09 cm (−2 %).
  - Infraspinatus (7.6 → 7.00 cm) and teres minor (7.4 → 6.59 cm) were kept on 2026-11-16 as "within the series". They lie above both normalised means.
- **`mathewson2014` is `viladieguez2026`'s 12 shoulders** (identical masses, lengths, PCSA and errors). The 2026-11-16 cuff pool counted `mathewson2014` once, which was right.

### 2.5 `langenderfer2006`: why it is a sensitivity, not a series

**What it did.** Lengths were measured on fresh muscle "immediately following dissection". The muscles were then fixed in formalin for a week, off the bone. The sarcomeres were measured in fascicles dissected from the fixed interior, and the fresh fascicle length was scaled by 2.8 µm over that sarcomere length.

**Why that is not like for like (judgement).** An excised, unloaded muscle can shorten before or during fixation. Its sarcomeres would then read shorter than they were when the fascicle was measured, and the normalised length would be too long.

The lengths fit that bias:
- supraspinatus 7.75 cm, against 4.50 and 5.65 in the in situ series;
- infraspinatus 8.53 cm, against 6.57 and 7.60;
- teres minor 8.10 cm, against 6.09 and 7.25.

**If it is counted anyway** (computed here; N 33):
- supraspinatus 5.92 cm (model −7.0 %);
- infraspinatus 7.46 cm (+1.8 %);
- teres minor 7.05 cm (+5.0 %).

**What it may say about Holzbaur's values.** Langenderfer 2004, the source of every Holzbaur shoulder length, is the same group's work. If it used the same method, the same bias would explain why Holzbaur's supraspinatus (6.8 cm) and subscapularis (8.7 cm) were longer than every in situ series (finding `cuff-fibre-length-series`). That is a judgement, and the 2004 paper is closed (data request).

### 2.6 Triceps

| Head | Series (normalised) | Pool (SD, N) | Rule | Model (source) | Model vs pool | Force × if moved |
|---|---|---|---|---|---|---|
| medial | `friden2001deltoid` 6.97 (1.09) n 7; Ruggiero 3.2 | 6.50 (1.67, 8) | – | 8.5 (derived, R14a2) | +30.9 %, +1.20 SD | 1.309 (443.0 → 579.9 N) |
| **lateral** | Friden 7.18 (1.54) n 7; `murray2000` 8.97 (2.70) n 8; Ruggiero 4.7 | **7.92 (2.43, 16)** | ✔ | 9.0 (`murray2000`) | +13.6 %, +0.45 SD | 1.136 |
| **long** | Friden 9.21 (2.71) n 7; `murray2000` 12.25 (2.03) n 9; Ruggiero 5.2 | **10.58 (3.00, 17)** | ✔ | 13.4 (`holzbaur2005`, "Murray 2000") | +26.6 %, +0.94 SD | 1.266 |

- **The medial head stays on one multi-specimen series.** Its model value is R14a2's derivation, 85 mm. R14a2 used Friden's *abstract* length (64.5 mm, which is at 2.5 µm) as a ratio. At 2.7 µm Friden's medial head is 69.7 mm, and the head ratios R14a2 used are unchanged by the rescaling. Its 85 mm is 1.2 SD above the two-specimen pool.
- **The lateral and long heads** were not on the list, but they qualify now that Friden's full text is read.
- **The long head's 13.4 cm is not `murray2000`'s mean.** Murray's mean is 12.7 cm at 2.8 µm, which is 12.25 cm at 2.7. The pattern matches ECRL and PT, where `holzbaur2005` took one digitised specimen (R26a, R26b). That is inferred, not read.
- **The effect on elbow extension.** The model holds 0.69 of Holzbaur's men in elbow extension, so moving these heads is in the measured direction. R29b's slack lengths and the relaxed-elbow stiffness depend on the triceps' L₀, so the two must be re-run together (section 6).

## 3. Pennation

Only where two or more series exist (computed here, weighted by specimens). These are surface angles measured by goniometer on fixed cadaver muscle.

| Muscle | Series, ° | Pool, ° | Model, ° (source) | cos ratio (force along the tendon) |
|---|---|---|---|---|
| deltoid, spinal | Friden 0, Vila-Dieguez 10.0 | 6.3 | 18 (Langenderfer via Holzbaur) | 1.045 |
| supraspinatus | Ward 5.1, Mathewson 8.0, Langenderfer 2006 11.0 | 8.0 | 17 (`zhang2024`, in vivo DTI) | 1.035 |
| infraspinatus | 1.4, 11.8, 17.2 | 10.2 | 20 (`zhang2024`) | 1.047 |
| teres minor | 0.6, 6.8, 11.0 | 6.2 | 22 (`zhang2024`) | 1.072 |

- The cuff's angles were chosen on 2026-11-16 by population, as living 3-D angles to the aponeurosis (finding `cuff-pennation-by-method`). The cadaver surface angles are a different measurement, so they are not proposed (judgement).
- The posterior deltoid's 18° has no read source. Both read series give less, and the difference in force is under 5 %.
- Other muscles: `viladieguez2026`'s pectoralis angles (25.7° and 31.9°) are larger than the model's 17° and 25°. Its front and middle deltoid angles (9.3°, 5.0°) are smaller than the model's 22° and 15°. Each is one series, so nothing moves.

## 4. Sarcomere lengths at stated postures

### 4.1 Rotator cuff, arm at the side (cadaver, fixed in situ)

| Muscle | `ward2006cuff` (n 10) | `viladieguez2026` = `mathewson2014` (n 12) | Pool, µm | Pooled n = SL/2.7 | Model `operating` (`ward2006cuff` only) |
|---|---|---|---|---|---|
| supraspinatus | 3.23 | 3.11 | 3.165 | **1.172** | 1.196 |
| infraspinatus | 3.18 | 3.19 | 3.185 | **1.180** | 1.178 |
| teres minor | 2.80 | 2.95 | 2.882 | **1.067** | 1.037 |
| subscapularis | 2.52 | 2.38 | 2.444 | **0.905** | 0.933 |

- Both series fixed the shoulder at 0° abduction, flexion and rotation, so they are like for like. This answers gap rank 6 for the cuff. The changes are 0.03 or less.
- `langenderfer2006` (posture assumed: 10° abduction, neutral rotation; fixed off the bone) reads 2.92, 3.01 and 2.66 µm. It is shown, not pooled.

### 4.2 Extensor digitorum in life

- `llewellyn2008` imaged 3 healthy adults by microendoscopy (a needle-borne microscope) with the wrist braced.
- Fingers fully flexed: 3.15, 3.39 and 3.25 µm, mean 3.26 (1.21 of optimal).
- Fingers fully extended: 2.97, 3.24 and 3.12 µm, mean 3.11 (1.15).
- So the extensor digitorum sits on the descending limb (beyond optimal length) in both postures.
- The model sets ED's tendon by `middle` (1.00 at the middle of its range). The wrist angle is not stated, so the value cannot yet set an operating length (data request).

### 4.3 Fixation postures, now read

- Lieber 1992: elbow 90°, wrist neutral, forearm supinated, fingers free.
- Friden 2001: perfusion; posture not stated.
- Jacobson 1992: not restated.
- None prints a sarcomere length per muscle.
- No triceps, anconeus, supinator or pronator quadratus sarcomere length at a stated angle was found (gap rank 6 stands for those).

## 5. Forearm volumes in living adults: a second series

**`riem2026`.**
- 102 healthy adults: 53 F and 49 M, 30 ± 9 y (19–50), 1.72 m, 71.2 kg; four sites.
- Whole-body Dixon MRI with AI segmentation and manual review; left and right averaged.
- Table 3 gives volumes by sex, read from the rendered page.
- Groups:
  - "digit extensors" is taken as ED + EDM, and "deep forearm extensors" as APL + EPB + EPL + EI (judged; the parts are not listed);
  - ECRL and ECRB form one row, and so do FCR and PL.
- Licence CC BY-NC-ND: the verbatim table is in `local/research-data/r37a/` only. Shares below are derived.

The 12 groups cover the model's 18-muscle forearm set exactly. Their totals are 435.9 mL (Riem) against 445.3 cm³ (`holzbaur2007vol`).

| Group | Riem share | Holzbaur share | Ratio | Female / male share (Riem) | Pooled share (n 102 + 10) | Factor on the model's volume* | Peak force now → if moved* |
|---|---|---|---|---|---|---|---|
| pronator quadratus | 1.83 % | 2.52 % | 0.728 | 1.86 / 1.81 % | 1.89 % | ×0.726 | 206.1 → 149.6 N |
| supinator | 3.71 % | 4.42 % | 0.838 | 3.72 / 3.70 % | 3.77 % | ×0.823 | 307.5 → 253.1 N |
| anconeus | 2.09 % | 2.43 % | 0.860 | 2.10 / 2.08 % | 2.12 % | ×0.842 | 126.4 → 106.4 N |
| FDS | 14.65 % | 16.66 % | 0.879 | 14.28 / 14.90 % | 14.83 % | ×0.860 | 452.4 → 389.1 N (both parts) |
| FDP | 19.45 % | 20.57 % | 0.946 | 19.47 / 19.42 % | 19.55 % | ×0.918 | 559.1 → 513.3 N |
| FPL | 3.70 % | 3.84 % | 0.965 | 3.76 / 3.67 % | 3.72 % | ×0.935 | 160.2 → 149.8 N |
| ECRL + ECRB | 13.02 % | 13.27 % | 0.981 | 12.69 / 13.24 % | 13.04 % | ×0.949 | 400.2 → 379.8 N |
| FCU | 8.76 % | 8.33 % | 1.052 | 8.80 / 8.71 % | 8.72 % | ×1.011 | 374.7 → 378.8 N |
| ED + EDM | 9.16 % | 7.99 % | 1.146 | 9.23 / 9.11 % | 9.06 % | ×1.094 | 270.6 → 296.0 N |
| ECU | 4.40 % | 3.82 % | 1.151 | 4.43 / 4.37 % | 4.34 % | ×1.099 | 191.6 → 210.6 N |
| FCR + PL | 11.95 % | 10.06 % | 1.188 | 12.34 / 11.72 % | 11.78 % | ×1.131 | 392.8 → 444.3 N |
| APL + EPB + EPL + EI | 7.28 % | 6.09 % | 1.197 | 7.33 / 7.25 % | 7.18 % | ×1.139 | 323.9 → 368.9 N |

\* "Factor" is the pooled share over Holzbaur's share, times the change in the forearm set's total. The model sets that total at the measured proportion of the elbow set. That proportion is 0.564 in Riem and 0.584 in Holzbaur (×0.966). Holzbaur's split is kept inside each group.

- **Sex.** Female and male shares differ by at most 0.6 percentage points (ECRL + ECRB and FCR + PL). The forearm set's internal shares are therefore nearly the same in both sexes, which is what the composite model needs.
- **Other differences** (recorded, not acted on):
  - Riem's absolute volumes are larger in men: the forearm set totals 528.6 mL in men against 338.6 mL in women (derived, sums of the 12 groups).
  - Riem's elbow set has the biceps 1.21 times the brachialis (154.0 against 127.8 mL). Holzbaur has them equal, and the model adopted that from Holzbaur. This is for the elbow set's owner.
- **Shoulder set** (same comparison, recorded):
  - subscapularis ×0.77 and teres major ×0.76 of Holzbaur's shares;
  - supraspinatus ×1.17, coracobrachialis ×1.14, pectoralis major ×1.08;
  - deltoid ×1.005.
- **Caveats** (judgement):
  - The AI segmentation of the smallest muscles is the least repeatable. The helper read a Dice score (an overlap measure between repeated segmentations) of about 0.83 for PQ.
  - The group definitions are judged.
  - Holzbaur's PL/FCR and ECRL/ECRB splits stay unconfirmed.

**Other volume sources.**
- `vidt2012` (18 older adults) gives FCR, FCU, PT, BR, anconeus, supinator and PQ individually, but groups the rest. It is an older population and is not pooled.
- `saul2015strength` (10 adults aged 46–60) gives groups only.
- Smeulders 2010 is an abstract (FCU and ECU, n 10).
- Gillespie 2026 (J Biomech 207:113557) pools Holzbaur's and Saul's subjects without a sex split. It was read only as a summary and is not registered.

## 6. Ranked implementation plan (for a modelling round; nothing is changed here)

Ranked by how much the model moves, times how firm the evidence is (judgement). Each step needs `arm_builder --check` and the tests named. **No measured test is to be loosened.**

1. **Triceps lateral and long heads → 7.92 and 10.58 cm.**
   - Evidence: two normalised series each (rule ✔).
   - Effect: extension force ×1.14 and ×1.27, in the measured direction (0.69 of Holzbaur's men).
   - Must be run together with R29b's triceps operating length (0.789 at 10°), because the relaxed-elbow stiffness depends on L₀.
   - Tests: `atlas_arm` (Holzbaur's men, Frey-Law), `strength_refit`, `real_elbow_round19`, the triceps tissue body, `atlas_shoulder`.
   - Re-examine the medial head's R14a2 ratio derivation against Friden's full text at the same time.
2. **Cuff fibre lengths, normalised series only.**
   - Values: supraspinatus 5.12, infraspinatus 7.00, teres minor 6.59, subscapularis 6.09 cm.
   - Operating lengths at the side: 1.172, 1.180, 1.067, 0.905.
   - Effect: forces +2 to +12 %.
   - Tests: `atlas_shoulder` fibre ranges (supraspinatus already fails at 0.37–0.38; shorter fibres move it further out — run it, do not loosen it), shoulder strength against Holzbaur's men (abduction 0.42).
   - The owner should confirm that the 2026-11-16 DTI pooling gives way to R26a's like-for-like rule.
3. **Posterior deltoid → 11.91 cm** (force ×1.15).
   - Same tests as item 2.
   - Pennation stays at 18° until Langenderfer 2004 is read, or until the owner chooses the cadaver 6°.
4. **APL and EPB.** This is a decision for the owner, not a pooling step. Options:
   - (a) keep the living 3.8 and 3.7 cm, recorded as an exception to the like-for-like rule;
   - (b) take the normalised cadaver pool, 6.60 and 6.14 cm: forces ×0.58 and ×0.60, wrist radial deviation and the thumb tests move;
   - (c) wait for a normalised series.

   The recommendation is (c) with (a) meanwhile, because the living data are the target population (judgement).
5. **Forearm volume shares from `riem2026` pooled with `holzbaur2007vol`** (section 5 factors).
   - Largest moves: PQ ×0.73, supinator ×0.82, FDS ×0.86, FCR + PL ×1.13, the deep extensors ×1.14. ECU ×1.10 helps the −1.2 SD ulnar deviation.
   - Tests: `atlas_forearm` (Delp wrist strength: flexion is +1.9 SD now, and FDS ×0.86 lowers it), `grasp.rs`, `hand_h2` (T-F2 palmar +2.7 SD, which FDS and FDP lower), forearm rotation strength (none exists yet).
   - The NC licence allows derived shares in the model but not the table in git.
   - Ask Riem's authors for the group definitions first (data request).
6. **Supinator and anconeus.** These are records only until a normalised series exists.
   - Mark both as "unnormalised source" in the register. The supinator's two donors would give ×1.33 force; the anconeus's one donor ×2.1.
7. **Front and middle deltoid, teres major and the pectoralis parts.** One series each (`viladieguez2026`). Keep, and record the comparison:
   - front deltoid +18 % longer than the model in the series;
   - sternocostal pectoralis +15 %.

   They are the first candidates once Langenderfer 2004 is read.
8. **Not proposed:** PL, PQ, FPL, ED, EDM, EI (all inside 0.45 SD); the medial triceps (one series); coracobrachialis and the abdominal pectoralis (no series).

## 7. Data requests (listed in `data-requests.md` section 1.R37a, not sent)

- Langenderfer 2004: its normalisation method, deciding whether Holzbaur's shoulder values carry `langenderfer2006`'s bias.
- `viladieguez2026`'s published Table 1, per-muscle n, and the 20-against-10 elderly count.
- `riem2026`'s group definitions, any individual APL, EPB, EPL, EI, EDM, ECRL, ECRB, FCR and PL volumes, per-subject data, and a licence that allows derived tables in git.
- `friden2001deltoid`'s donor details and fixation posture.
- `llewellyn2008`'s wrist and elbow angles.
- A second normalised multi-specimen series for every muscle in section 6, item 8, and for APL and EPB.

**Rows answered in section 1.1** (annotated there):
- Lieber 1992 Table I, transcribed;
- Jacobson 1992, open and read; its hypothenar rows are not yet transcribed.

## 8. Sources

| Id | Used for | Read |
|---|---|---|
| `lieber1992` | Table I for PL, PQ, FPL, ED slips, EDM, EI, EPL, BR | full (page images, archived laboratory copy) |
| `jacobson1992` (upgraded) | APL, EPB (n 9) | full (page images, archived laboratory copy) |
| `friden2001deltoid` (upgraded) | posterior deltoid, triceps heads (n 7) | full (archived laboratory copy) |
| `viladieguez2026` (new) | deltoid parts, teres major, pectoralis parts; the cuff (= `mathewson2014`) | full (PMC author manuscript, two text extractions) |
| `langenderfer2006` (new) | cuff sensitivity; normalisation method | full (PMC author manuscript, two text extractions) |
| `riem2026` (new) | forearm and shoulder volume shares by sex (102 adults) | full (published version, Table 3 page image) |
| `llewellyn2008` (new) | extensor digitorum sarcomeres in life | full (authors' copy) |
| `dediego2022`, `gomez2022`, `normand2025`, `vetter2023` (new) | candidates, not normalised | full (helper for `gomez2022`, `vetter2023`) |
| `ward2006cuff`, `mathewson2014`, `murray2000`, `mirakhorlo2016`, `ruggiero2016`, `benoit2025`, `stevens2014`, `zhang2024`, `holzbaur2005`, `holzbaur2007vol`, `vidt2012`, `saul2015strength` | as registered | as registered |

**Committed table (ours, derived):** `reference/measurements/b_r37a_series_at_2p7um.csv`.
- It has one row per series, muscle and compartment for `lieber1992`, `jacobson1992`, `friden2001deltoid`, `viladieguez2026`, `langenderfer2006` and `llewellyn2008`.
- Each row gives the optimal fibre length rescaled to 2.7 µm and its SD (SEM or SE × √n), the PCSA weight and pennation the pooling uses, and the sarcomere means.
- `tools/research/r37a/derive_series.py` builds it, and checks it with no argument.

**Local only** (owner's rule of 2026-11-28: third-party data files stay out of git). These are the verbatim transcriptions of the six published tables, in `local/research-data/r37a/transcriptions/`:
- `b_lieber1992_table1_forearm_architecture_r37a.csv`
- `b_jacobson1992_table1_thumb_extrinsic_architecture.csv`
- `b_friden2001deltoid_table2_deltoid_triceps_architecture.csv`
- `b_viladieguez2026_table1_shoulder_architecture.csv`
- `b_langenderfer2006_table2_external_rotator_architecture.csv`
- `h_llewellyn2008_text_extensor_digitorum_sarcomere.csv`

They are also copied to the main checkout's `local/`.

**Subject and method records:** `reference/measurements/subjects/r37a-architecture.toml`. The `friden2001deltoid` record moved there and was corrected from "embalmed" to fresh and perfusion-fixed. The `lieber1992` record is updated.

**Local only (licence):** `local/research-data/r37a/riem2026_table3_upper_limb_volumes.csv` (CC BY-NC-ND).

## 9. Checks

- `python3 -I tools/research/r37a/derive_series.py`: the derived table matches the local transcriptions.
- `python3 -I tools/research/r37a/r37a_architecture.py`: 21 of 21. Output in `tools/research/r37a/out_r37a.txt`. Section 4 needs the local Riem table and is skipped with a message without it.
- `python3 tools/book/sources.py check`: passes (see the ledger entry for the count after the final merge).
- `mdbook build book`: run (text only, no book change).
- **Not run:** the full book build (`./book/build.sh`), labcheck, any cargo build or test, `arm_builder`. The owner's low-resource instruction applies; the lead runs them later.
- No model, spec, Rust, book, lab or proof file was changed.
