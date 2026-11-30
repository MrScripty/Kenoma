# Hand round H2n: the short thumb muscles' fibre lengths; the thumb MCP's sideways axis

Lane H, round H2n, 2026-11-29. Base: `feature/accurate-arm-baseline` at `c2760d82` (H2m and W8 merged), fast-forwarded. Inputs: `hand-h2m.md`, `hand-h2l.md`, `hand-h2k.md`, `data-requests.md` 1.H2j–1.H2m and the roadmap, all read in full. One research helper read the thumb MCP's sideways axis, levers and restraint (section 2). Its downloads are in git-ignored `local/research-data/h2n-helper/`, and none is committed. H2n re-read these sources itself: `jacobson1992` Table I (page image), `mirakhorlo2016` Table 2, `wu2009thumb` Fig. 3, `cooney1981` p. 1377, and `mckeon2013` and `lin2021thumbmcp` (methods and intact values).

**Labels.**
- *Measured*: a source's number, or a number this round's runs printed (`cargo test --profile measure`, or the scripts named).
- *Derived*: computed from measured numbers by a stated rule.
- *Judged*: no source gives it.

**Timing.** The CPU limit was 45 W throughout. No solver cost or wall time is compared.

**Terms.**
- **Thenar muscles**: APB (abductor pollicis brevis), FPB (flexor pollicis brevis, superficial and deep heads), OP (opponens pollicis) and AdP (adductor pollicis, oblique and transverse heads).
- **l/l₀**: a fibre's length as a fraction of its optimal length. A muscle makes almost no active force below about 0.5.
- **The operating rule**: `[operating.middle]` for the hand's intrinsic muscles (`biomech_arm::hand`, `with_hand`). The fibres are at optimal length at the middle of the path's length range over one named coordinate (the *sweep*), with every other coordinate at the atlas reference. It is chosen, not measured.
- **RCL / UCL**: the thumb MCP's radial and ulnar collateral ligaments. In the model's terms, MCP adduction (ulnar deviation of the phalanx) stretches the RCL, and abduction stretches the UCL.

## Summary

| Task | Outcome |
|---|---|
| 1. FPB's fibre length, traced | **Three causes, measured or derived.** (a) The four thenar muscles took their optimal fibre lengths from one donor (`mirakhorlo2016`, F, 87 y). The nine-limb series that already sets their PCSAs (`jacobson1992`) measured the same muscles longer at the same sarcomere length: FPB 50.9 against her 42.5 mm (both heads together), OP 43.6 against 29.9 mm, AdP 41.7 against 34.3 mm. (b) The pinch postures sit at the end of the sweep coordinate's range. CMC flexion is at 35.5°, against an optimum set at its middle, +1.5°. The CMC is also internally rotated 26–35° beyond the reference, and the MCP is at its +10° abduction stop. (c) The deep head carries the whole muscle's measured CMC lever, 18.4 mm, over a 23 mm fibre. On the base, CMC flexion alone gave the deep head −0.475 l₀, rotation −0.12 and MCP abduction −0.10. |
| 1. The fix, with measured architecture | **Adopted (derived).** Each thenar line's optimal fibre length is now the subject-weighted mean of `jacobson1992` (n 9, sex not reported, renormalised 2.2 → 2.7 µm) and `mirakhorlo2016` (n 1, F). This is the pooling hand H2h applied to the same muscles' PCSAs. Where the donor parted the heads, each head keeps her ratio to the whole muscle (judged). The values are in `tools/research/h2n/thenar_fibres.py` (`--check` passes): FPB superficial 49.6 → **58.4**, deep 23.0 → **27.1**, APB 49.7 → **50.9**, OP 29.9 → **42.2**, AdP oblique 30.7 → **36.7**, transverse 40.8 → **48.8** mm. No lever moved. The slack lengths follow by the existing rule (section 1.3). |
| 1. Is the fault gone? | **Not for the deep head.** In the pinches FPB deep now sits at **0.34–0.43** l₀ (base 0.22–0.33). FPB superficial is at 0.64–0.70 (0.58–0.64), OP at 0.73–0.75 (0.62–0.65), APB at 0.68–0.76 (0.67–0.76) and AdP at 0.99–1.14 (1.02–1.17). The deep head's remaining shortness comes from the posture at the range ends and the chosen rule. The only per-head measurement is one donor, and no thenar operating length has been published (section 1.4). Both are data requests. |
| 2. The MCP sideways axis: placement | **No open measurement.** `hollister1995`, `giurintano1995` and `smutz1998` are still closed. There are no CT or in-vivo axis studies of the thumb MCP's sideways axis (helper). Unchanged; the data requests stand. |
| 2. Moment arms | **Confirmed at 0°, angle-dependent (measured, figure-read).** `wu2009thumb` Fig. 3 re-plots Smutz's MCP abduction levers against MCP angle. At 0° they are APB +11.0 and FPB +8.7 mm (model 11.1, 8.7). At the pinches' 10° of abduction they are APB +8.7 and FPB +6.3 mm. The model's constant offsets give 10.4 and 8.6 mm there, 19–36 % more. The model therefore if anything overstates the sideways capacity. Not built: the sideways lever is a fixed offset in the builder (section 2.2). |
| 2. Restraint and range | **Nothing adoptable.** The collapse direction (adduction) is the RCL's. No open study gives its moment against angle (`carlson2013rcl` is closed). The open UCL data are in the other direction and give no stiffness: `mckeon2013` has no unloaded angle, and `lin2021thumbmcp`'s torque is printed as "10 N m". The UCL fails at 2.31 (1.15) N·m (`hogan2005thumb`, from a search snippet of the abstract), about what the tip pinch lacks (2.3 N·m). So no ligament could carry the missing moment. `cooney1981`'s in-vivo MCP sideways arc in tasks, 19 (8.8)°, agrees with the chosen ±10°. It is an arc used, not a limit, and is not adopted. |
| 2. Where the sideways demand comes from | **Mostly the contact geometry (derived diagnostic).** In the tip pinch the pads touch 65° round the thumb's pad from its centre (48° palmar). The push therefore asks 53.2 mm/N about the MCP's sideways axis and 9.0 mm/N about its flexion axis. The same push along the thumb pad's own normal at its centre would ask 16.0 and 49.5 mm/N (palmar: 46.2 / 23.3 → 16.5 / 49.5). That would be 0.91 N·m sideways at the norm's 56.9 N, against the muscles' 0.71. This is H2m's posture fault (the pads meet only at the ranges' ends), seen at the MCP. |
| 3. Tests re-run | Pinches 0.57 / 0.85 / 0.71 → **0.60 / 1.07 / 0.71 kg** (−2.41 / −2.80 / −3.29 SD). The palmar pinch still needs the CMC's abduction to yield 22.6° (2.3 Cooney SD). T-P3 1 → **0 of 10**. T-P4 −1.65 → **−1.66 SD**, T-P5 −1.68 → **−1.61 SD** (45.1 %). `valerio2024` and T-F2 are unchanged. Unrestrained: 0.15 / 0 / 0 → 0.35 / 0 / 0 kg. The collapse motions in the palmar and key pinches are unchanged, because no lever moved. All of these still fail, and none was loosened. No pass rests on a fault: nothing passes that failed. |
| Default | **H1 stays the default.** Only arm.json's `hand` key changed, so no H1 number moved. |

## 1. FPB's fibre length

### 1.1 The trace (measured; a scratch diagnostic, not committed)

**Source of the slack.** `ArmDefinition::with_hand` (`crates/biomech_arm/src/hand.rs`) sets each intrinsic muscle's tendon slack length at assembly. It sweeps the muscle's `sweep` coordinate over its range in 41 steps, with every other coordinate at the reference pose. It then sets slack = (shortest + longest)/2 − l₀·cos(pennation), with pennation 0 for every intrinsic. The value in `arm.json` is a placeholder (= l₀) that is overwritten. FPB's two heads and OP sweep `thumb_cmc_flexion`. APB and both AdP heads sweep `thumb_cmc_abduction`.

**The reference.** These are the atlas posture's angles: CMC flexion 12.75°, abduction −12.29°, rotation −9.74°, MCP flexion 17.37°, MCP abduction −5.76°, IP 2.76°. The middle of CMC flexion is +1.51°, from the range −32.45 to +35.47°.

**Path and attachments.** The origin and insertion are `mirakhorlo2016data`'s measured points, mapped by `h2g_thenar_map.py`. The levers are pulleys held on the joint axes, with radius equal to the lever: Smutz's levers re-expressed about Crisco's axes (H2h, H2l). Excursion per joint over its full range, base model:

| Line | l₀ (mm) | CMC flexion | CMC abduction | CMC rotation | MCP flexion | MCP abduction |
|---|---|---|---|---|---|---|
| FPB superficial | 49.6 | −23.0 mm (−0.46 l₀) | −7.8 | −14.3 | −6.3 | −3.0 |
| FPB deep | 23.0 | −21.9 mm (**−0.95 l₀**) | −6.0 | −9.7 | −6.3 | −3.0 |
| APB | 49.7 | −21.4 | −16.2 (−0.33 l₀) | −9.0 | −0.8 | −3.7 |
| OP | 29.9 | −16.6 (−0.56 l₀) | +1.6 | −7.3 | 0 | 0 |
| AdP oblique | 30.7 | −3.4 | +36.3 (**+1.18 l₀**) | −2.4 | −5.8 | +1.7 |
| AdP transverse | 40.8 | −4.0 | +35.0 (+0.86 l₀) | −3.2 | −5.8 | +1.7 |

**The paths are long.** Their absolute lengths at the reference are 141–196 mm (FPB superficial 194.5, deep 181.1, APB 195.5, OP 141.2, AdP 174.2 / 184.2). The measured muscles are about 55–60 mm long (`jacobson1992`), with tendons of 0–25 mm (`mirakhorlo2016`). The length comes from the held pulleys. The CMC flexion pulley's radius is the lever, 14–18 mm, and the cord turns 2.3–2.5 rad around it, 32–46 mm of arc. Because a held cord's length changes by the radius per radian, the levers are right. With a rigid tendon (the pinch LPs) the absolute length does not matter. With a compliant tendon, slack lengths of 100–160 mm at the forearm tendons' 3–5 % strain stretch 3–8 mm at peak force, 0.1–0.3 l₀. This is a finding for any dynamic use of H2 and is not changed here.

**Where the pinches put the fibres** (linear decomposition, exact for held pulleys; tip pinch, base model, in l₀):

| Line | CMC flexion (35.5° vs 1.5°) | CMC abduction | CMC rotation (25.7° vs −9.7°) | MCP flexion | MCP abduction (10° vs −5.8°) | Sum → l/l₀ |
|---|---|---|---|---|---|---|
| FPB superficial | −0.232 | −0.032 | −0.102 | +0.022 | −0.048 | 0.61 (run: 0.58) |
| FPB deep | **−0.475** | −0.054 | −0.120 | +0.048 | −0.103 | 0.30 (run: 0.22) |
| APB (its sweep: abduction) | −0.215 | −0.068 | −0.074 | +0.003 | −0.057 | 0.59 (run: 0.67) |
| OP | −0.278 | +0.011 | −0.090 | 0 | 0 | 0.64 (run: 0.62) |

(The decomposition uses the pinch posture's levers about each coordinate. The differences from the run come from the levers varying along the way.)

**Reading.** Three things set FPB deep's 0.22:
- the posture, at the end of CMC flexion and internally rotated, with the MCP at its abduction stop (H2m: the pads meet only at the ranges' ends; Cooney's living tip pinch has CMC flexion 28 (13)°);
- the rule, which centres the optimum at the middle of one coordinate with the others at the atlas posture;
- a fibre of 23 mm under a whole-muscle lever of 18.4 mm.

Only the third has a measured alternative.

### 1.2 The architecture (measured; H2n re-read both tables)

| Source | Read | Subjects | Method | FPB | APB | OP | AdP |
|---|---|---|---|---|---|---|---|
| `jacobson1992` Table I (p. 806) | full (page image, re-read by H2n) | 9 cadaver limbs, sex and age not reported | formalin-fixed in situ, Sacks and Roy's method, normalised to 2.2 µm (derived by R37a from `holzbaur2005`) | 41.5 (5.2) mm | 41.6 (5.6) | 35.5 (5.1) | 34.0 (7.5), pennation 17.3° |
| the same at 2.7 µm (× 2.7/2.2) | derived | | | 50.9 (6.4) | 51.1 (6.9) | 43.6 (6.3) | 41.7 (9.2) |
| `mirakhorlo2016` Table 2 | full (PDF text, re-read by H2n) | 1 fresh-frozen right arm, F, 87 y | laser diffraction at three points per fibre, normalised to 2.7 µm | superficial 49.6 (1.1 g), deep 23.0 (0.4 g); mass-weighted 42.5 | 49.7 (2.3 g) | 29.9 (3.7 g) | oblique 30.7 (4.2 g), transverse 40.8 (2.3 g); mass-weighted 34.3 |

**The rule** (derived; `tools/research/h2n/thenar_fibres.py`). Each whole muscle takes (9 × Jacobson at 2.7 µm + 1 × the donor's whole muscle) / 10. A head takes the donor's head × pooled / donor whole, keeping her ratio between the heads (judged: the only head-by-head measurement). This matches hand H2h's pooling of these muscles' PCSAs (`jacobson1992` with `mirakhorlo2016`, subject-weighted). The sexes cannot be weighted equally, because `jacobson1992` does not report its donors' sex. This is recorded in the spec's notes and in the registry.

**The alternative not taken.** Both FPB heads could take the pooled whole-muscle value, 50.1 mm. That would set the deep head at 1 − 0.66 × 27.1/50.1 ≈ 0.64 l₀ in the tip pinch (exact for held pulleys: l/l₀ − 1 scales as 1/l₀). That would discard the one head-by-head measurement, and it would make the deep head's fibre pass a plausibility check only by assumption, so it was not taken.

### 1.3 Every length that moves (`models/arm/spec.toml [[hand.intrinsics]]`, rebuilt `arm.json`)

| Line | l₀ before → after (mm) | Slack before → after (mm, measure-profile run) |
|---|---|---|
| FPB superficial | 49.6 → 58.4 | 148.7 → 139.9 |
| FPB deep | 23.0 → 27.1 | 161.7 → 157.6 |
| APB | 49.7 → 50.9 | 144.7 → 143.5 |
| OP | 29.9 → 42.2 | 114.0 → 101.7 |
| AdP oblique | 30.7 → 36.7 | 146.0 → 140.0 |
| AdP transverse | 40.8 → 48.8 | 145.9 → 137.9 |

No lever, attachment, PCSA or other muscle moved. `arm.json` differs only in these six `optimal_fibre_length` values, their placeholder slacks and their notes.

### 1.4 Findings not acted on

- **The PCSA normalisation.** `jacobson1992`'s PCSAs (mass / (ρ · fibre length at 2.2 µm)) feed the thenar, hypothenar and interosseous PCSAs through R41a's × 1.573. On fibre lengths at 2.7 µm the same volumes give PCSAs 2.2/2.7 = 0.81 times as large. The specific tension (58.7 N/cm²) was fitted on 2.7 µm-normalised forearm PCSAs. So these hand PCSAs are probably about 23 % high relative to the forearm's, which would lower the thenar forces. This is cross-cutting (every Jacobson-based intrinsic) and a decision for the lead. Not changed.
- **The interossei and lumbricals** still take `jacobson1992`'s fibre lengths at 2.2 µm, unrenormalised (for example DI1 31.7 mm). That is inconsistent with the 2.7 µm convention. Not changed (outside this round's muscles).
- **Pennation** is 0 for every intrinsic. Jacobson measures AdP at 17.3° and Mirakhorlo the transverse head at 24°. Not changed.
- **The path lengths** (section 1.1).

## 2. The thumb MCP's sideways axis

### 2.1 What was searched and found (helper, checked where marked)

| Source | Read | Subjects (sex) | What it gives | Used? |
|---|---|---|---|---|
| `hollister1995` | abstract; full text closed (academia.edu behind Cloudflare, ResearchGate needs a login, no Unpaywall copy) | cadaver thumbs, n and sex not in the abstract | the axis rides on the phalanx, between the sesamoids, not perpendicular to it | no (data request stands) |
| `giurintano1995` | abstract; the uvic.ca PDF is gone (404, never archived) | model | — | no |
| Santos and Valero-Cuevas 2003 (SBC and EMBS, author copies) | full (helper) | Monte Carlo | Hollister reported no anthropometry; in 35–36 % of draws the MCP's FE axis lies proximal to its AA axis | lead |
| `wu2009thumb` Fig. 3 | full (CDC Stacks copy; **read by H2n from the page image**) | Smutz's 7 hands (5 M, 2 F per Goehler and Murray 2010, a lead read by H2l's helper) | the MCP abduction levers against MCP abduction, −15 to +15°, mean and 95 % CI (section 2.2) | as a check; not built |
| `smutz1998` | abstract | 7 fresh-frozen hands | the DOI is 10.1016/S0021-9290(98)00043-8 (the registry has it right) | — |
| `draganich2004thumb` | abstract | 11 cadavers | loading APB with FPL moves the phalanx radially and pronates it; AdP with FPL does not move the intact joint | qualitative |
| `cooney1981` p. 1377 | full (**re-read by H2n**) | 19 in vivo (9 M, 10 F), not split by sex for the MCP | the MCP's arcs from rest into the tasks: FE 56 (15)°, AA **19 (8.8)°**, rotation 22 (4)° | as a check of the chosen ±10° |
| `mckeon2013` | full (PMC; **checked by H2n**) | 62 thumbs: 35 M, 31 F, 2 unknown; 79 y | 8.8 N valgus, 1 cm proximal of the IP: intact angulation 20 (8.1)° at 0° of flexion, no unloaded angle | no (no stiffness derivable) |
| `lin2021thumbmcp` | full (PMC; **checked by H2n**) | 11 thumbs: 9 M, 2 F; 62.9 y | tendons loaded; valgus 10.8–13.4 (1.3–1.5)° at −10 to 30° of flexion under a torque printed as "10 N m" (implausible); varus only in Fig. 3 | no (unit unresolved) |
| `hogan2005thumb` | abstract numbers seen in a search snippet only | 11 thumbs, collaterals and volar plate isolated | at 30° of flexion, radial deviation to failure: 2.31 (1.15) N·m at about 33°; 76.7 (57.3) N·mm/° | as a bound only |
| `cervantes2018` (registered) | abstract | 8 in vivo (6 M, 2 F) | peak 213.5 (19.2) N·mm, 4.70 (0.39) N·mm/°, lever and flexion unknown | no |
| `bean1999thumb` | abstract | 8 cadavers | intact radial deviation range 18° | lead |
| `carlson2013rcl`, `patel2020ucl`, `dar2023` | Crossref record only | 15 RCLs; 8; 15 | the RCL's cyclic data; stepped-torque valgus curves; angles under 5 and 13 N | data requests |
| Engelhardt et al. 2016 (LMU copy) | full (helper) | 27 children | manual stress, 25° ulnar, 30° radial | no (children) |

No study loads the thumb MCP axially and measures its sideways stiffness.

### 2.2 The levers against angle (`wu2009thumb` Fig. 3, Smutz's means; read by eye, ±0.5 mm; abduction positive)

| Muscle | 15° abd. | 10° abd. | 0° | 10° add. | 15° add. | Model (constant; at the pinch posture) |
|---|---|---|---|---|---|---|
| APB | +7.5 | +8.7 | +11.0 | +12.5 | +14.5 | +11.1 (+10.35) |
| FPB | +6.0 | +6.3 | +8.7 | +12.0 | +13.5 | +8.7 (+8.59) |
| EPB | +1.0 | +1.0 | +1.5 | +1.0 | +1.2 | +1.8 |
| EPL | −4.7 | −4.6 | −4.4 | −3.8 | — | −3.9 |
| FPL | −3.3 | −2.2 | 0 | +2.3 | +3.6 | about 0 (+0.48) |
| AdP oblique / transverse | −4.0 / −6.0 | −4.6 / −5.9 | −4.3 / −6.1 | −1.2 / −4.0 | −0.2 / −1.7 | −5.0 (−4.57) |

- At 0° the model's levers are Smutz's. At the tip and palmar pinches' +10° of abduction the measured abductor levers are shorter, the adductors' about the same, and FPL becomes an adductor (−2.2 mm).
- The bound, at the tip pinch's capacities: APB loses (10.35 − 8.7) × 37.8 N ≈ 0.06 N·m and FPB superficial (8.59 − 6.3) × 15.7 N ≈ 0.04 N·m. FPL's −2.2 mm at up to 24 N used costs up to 0.05 N·m more. The model's sideways capacity would fall by about 0.1–0.15 N·m, from +0.71.
- Toward adduction, the collapse's direction, the abductors' levers grow: about +12.5 / +12.0 mm at 10° of adduction.
- **Not built.** The builder lays a sideways lever as a fixed offset along the flexion axis (`[hand].path_note`), so an angle-dependent lever needs a new mechanism. The values come from a figure read by eye, and the change cannot raise a pinch. Next step (section 4).

### 2.3 The demand (derived; scratch diagnostic on the exported tip and palmar postures)

| Pinch | Contact from the thumb pad's centre | Moment per N about MCP abd / MCP flex / CMC flex (gauge line) | The same push along the thumb pad's own normal at its centre |
|---|---|---|---|
| tip | 65° | −53.2 / −9.0 / −88.1 mm | −16.0 / −49.5 / −33.4 mm |
| palmar | 48° | −46.2 / −23.3 / −86.9 mm | −16.5 / −49.5 / −48.3 mm |

- At the tip norm's 56.9 N, the pad-normal push would ask 0.91 N·m sideways, against the 3.03 N·m the gauge line asks. The muscles give 0.71.
- This is not a posture the model reaches. The posture search ends with the pads meeting off-centre at the ranges' ends (H2m). It shows that the MCP's 4.3× shortfall is mostly a consequence of that posture, not a missing restraint or a weak abductor.
- Living tip pinches press pad to pad: `valerocuevas2003`'s force lies within about 16° of the plate's normal.

## 3. The tests (measured, measure profile; "base" is `c2760d82`, "H2n" the final model)

| Test | Measured | Base (H2m's model) | **H2n** | Verdict |
|---|---|---|---|---|
| Tip pinch, CMC free | 5.80 (2.16) kg | 0.57 kg (−2.43), CMC −5.0° flexion and −11.5° abduction from the posture | **0.60 kg (−2.41)**, the CMC held at its flexion end (0.0°) | fail |
| Palmar pinch | 7.50 (2.29) kg | 0.85 (−2.90), abduction yielding −31.7° (−3.17 SD) | **1.07 (−2.80)**, abduction yielding −22.6° (−2.26 SD): not a valid posture | fail |
| Key pinch | 8.45 (2.35) kg | 0.71 (−3.29) | **0.71 (−3.29)** | fail |
| Pinches, no restraint | | 0.15 / 0 / 0 kg | **0.35 / 0 / 0 kg** | reported |
| Pinches, the CMC's moment fixed at the posture's | | infeasible / infeasible / 0.71 kg | 0.60 / 1.07 / 0.71 kg | reported |
| T-P3 within 1 SD (`valerocuevas2003`) | 10 | 1 (key distal 43.9 N, −0.76) | **0**. Key distal 35.7 N (−1.05) stops at the 30-round deflection cap; its unrestrained value rose 43.2 → 48.9 N. Opposition distal 6.4 → 17.0 N, palmar 14.6 → 17.2 N | fail |
| T-P4 (`li2004block`) | 20,628 (7,747) N² | 7,849 (−1.65) | **7,793 (−1.66)**; flexion 41.7, abduction 71.2, extension 62.2, adduction 41.9 N (31.2 before) | fail |
| T-P5 | 10,700 (4,474) N² | 3,169 (−1.68), 40.4 % | **3,517 (−1.61), 45.1 %** (paper 51.9) | fail |
| `valerio2024` F / Ab / Ad / E | 0.10 / 0.20 / 0.12 / 0.24 rad | 0.439 / 0.469 / 0.784 / 0.515 | unchanged (passive only) | fail |
| IP report, CMC free: F / E / Ab / Ad | 104.8 / 26.0 / 59.9 / 48.4 N | 7.2 / 18.9 / 28.7 / 16.0 | 13.4 / 19.0 / 29.9 / 16.7 | reported |
| MCP abduction given, tip (asked) | | +0.61 (+3.03), 5.0× | **+0.71 (+3.03), 4.3×** | printed |
| CMC flexion given, tip (asked) | | +3.52 (+5.01), 1.4× | **+4.23 (+5.01), 1.18×**; OP now gives +1.00 N·m | printed |
| T-F2 (index), T-M1, CMC axes, conjunct rotation, thenar pronation, Franko, continuity | | T-F2 fails, the rest pass | unchanged | — |

**The collapse analysis** (`pinch_collapse.py` on the re-exported balances, seg-env's Python):
- tip: 1.50 → **3.47 N** unrestrained; no collapse motion.
- palmar and key: still 0 N, with the same collapse motions as H2m's. In the palmar pinch: CMC flexion +0.62, MCP flexion −0.53, MCP abduction −1, IP +0.26. In the key pinch: +0.56, −0.46, −1, +0.28. APB and FPB deep stay neutral along them, and OP, both AdP heads, EPB and FPB superficial shorten. The least passive CMC moment per newton is unchanged (palmar −0.0029 flexion or +0.037 abduction; key −0.023 flexion).
- With the CMC's moment fixed at the posture's, the tip pinch becomes feasible (5.9 N), as does the palmar (10.5 N).

**Reading.**
- The pooled fibres raise OP's and FPB's capacities (OP 37 → 72 N in the tip pinch). That relieves the CMC's flexion (1.4× → 1.18× short) and lifts the tip and palmar pinches slightly.
- The collapse is a property of the levers, not of the capacities, so it is unchanged.
- The key pinch is capped as before: at the CMC's flexion stop and by the index's extensors.
- T-P3's one cell within 1 SD was lost. Key distal now stops at the deflection loop's 30-round cap at a lower value. The new fibres are not tuned and that cell was not a protected pass. It is reported as found.

## 4. For the owner and the lead

1. **The thenar fibre lengths now use all measured limbs** (10, not 1). That raised the short muscles' fibres from 0.2–0.6 to 0.34–0.76 of optimal in the pinches, but FPB's deep head is still implausibly short (0.34–0.43). What remains is the posture at the ranges' ends and the chosen operating rule. Both dissection studies measured sarcomere lengths that would give an operating length, but did not print them: data requests to the Delft and Lieber groups.
2. **The thumb MCP's sideways shortfall is not a missing ligament or a weak abductor.** The missing 2.3 N·m equals the UCL's cadaver failure moment. Measured levers make the abductors weaker, not stronger, at the pinch's 10° of abduction. Most of the demand comes from the pads touching 65° off the thumb pad's centre. This sharpens H2m's lesson: the next pinch round needs a whole-hand pinch posture from one study (BHaM, `nataraj2013a`) in which the pads meet near their centres. More anatomy at the MCP will not close it.
3. **A cross-cutting normalisation question** (section 1.4): the hand's Jacobson-based PCSAs and the interossei's fibre lengths are on 2.2 µm, the rest of the model on 2.7 µm.
4. **Next for the MCP:** angle-dependent sideways levers (a builder mechanism, `wu2009thumb`'s curves) once Smutz's table can be read. The RCL's moment–angle (`carlson2013rcl`) once obtained.

## 5. Checks

Measure profile only, 45 W.

**Workspace** (`cargo test --profile measure --workspace --no-fail-fast`, the final model before the hand-back merge): **1,501 passed, 33 failed, 128 ignored.**
- **The 33 are H2m's 33, by name and cause:** `atlas_arm` ×3 (Frey-Law; Pinter ×2); `atlas_forearm` ×7; `atlas_shoulder` ×1; `carpus_round4` (ECU); `carpus_round5` (FCU at 20°); `carpus_round6` ×2; `flexor_sharing` ×4 (LS1); `grasp` ×2 (the squeeze; the held-wrist grip against `mogk2003`); `hand_h2` (T-F2, unchanged); `hand_h2_grip` ×5 (the pinches, T-P3, T-P4, T-P5, `valerio2024`, with H2n's numbers in section 3); `joint_round20` ×2; `nerves` ×2; `biomech_labs::arm_catchup` (the bent-wrist grip); `kenoma_desktop::headless::every_lab_renders_as_a_whole_window` (environmental).
- No new test, none loosened, none re-pinned. The ignored count is one more than H2m's (127) from the base, not this round.
- No Rust source changed (only `spec.toml`, `arm.json`, a research script and documents). The scratch diagnostics in section 1.1 and 2.3 were a temporary test file, not committed.

**Other checks:**
- `cargo clippy --profile measure -p biomech_arm -p arm_builder --all-targets -- -D warnings`: clean.
- `arm_builder --check`: passes. `--volume --check`: not run (the volume does not read the hand).
- `python3 -I tools/research/h2n/thenar_fibres.py --check models/arm/spec.toml`: 0 differences.
- `pinch_collapse.py` on the base's and the final model's exported balances (section 3).
- `python3 tools/book/sources.py check`: 2,507 sources ok.
- `./book/build.sh`: built (the usual mdbook-katex version warning). `node tools/labcheck/labcheck.mjs`: 113 laboratories, 0 failed.
- Proofs: not touched.

## Sources

**New** (`reference/sources/hand-h2n.toml`; citations checked against Crossref): `hogan2005thumb`, `lin2021thumbmcp`, `bean1999thumb`, `draganich2004thumb`, `carlson2013rcl`, `patel2020ucl`.

**Updated notes:** `jacobson1992`, `mirakhorlo2016`, `wu2009thumb`, `cooney1981`, `mckeon2013`, `dar2023`.

**Used, already registered:** `smutz1998`, `valerocuevas2003`, `hollister1995`, `giurintano1995`, `santos2006dh`, `cervantes2018`, `kalshoven2024`, `holzbaur2005`.

**Read by the helper, not registered (leads):** Santos and Valero-Cuevas 2003 (SBC, EMBS), Law et al. 1989 (Mayo, MCP abduction moment arms, qualitative), Engelhardt et al. 2016 (children), Malik et al. 2009 and Patel et al. 2013 (side-to-side differences only), Coonrad and Goldner 1968, Heyman et al. 1993.
