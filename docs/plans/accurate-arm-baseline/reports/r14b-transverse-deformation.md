# R14b: how the elbow flexors change shape across their fibres when they contract

Research round of 2026-11-17 (base commit `5f0b1479`). Tissue round 10 (`tissue-round10-fibre-fields.md`, Checks against data and Owner's decision 2) found two failures:

- Brachialis pennation is right when relaxed (8.2–9.5° against 9.0 ± 2.0°) but too small when fully active at 90° (11.1° against 22–30°, mean 24.7 ± 2.4°).
- The long head of biceps widens (36.5 → 40.0 mm) where `akagi2011` was read as saying it narrows.

R13a (`r13a-distal-attachments.md`, section 5, rank 7) showed that attachments are not the cause, and that a constant-thickness planar muscle adds only about 4°. This round asks what the literature measures about thickness, width and cross-section during contraction, what aponeuroses do, how stiff active muscle is across its fibres, which mechanisms set "gearing", and which modelling features reproduce the data.

Nothing was built or run. No code, spec, register, chapter, plan, issue, ledger or data file was changed, and no cargo was run. Proposed CSV rows and subject records are in section 8, not written to `reference/`.

**Labels** (as in `r10a-connective-tissue.md`):

- `full`: the methods and the parts the numbers come from were read. `abstract`: only the abstract was read; its numbers are leads, not inputs (I41).
- "As quoted": read in one paper and attributed to another.
- "Computed here": this project's arithmetic.
- "Read by eye": read from a raster figure, not digitised. The reading error is given.
- "Derived": a value no source gives. It is obtained from simulation plus measured values and must be labelled as such wherever it is used.
- **(judgement)**: a reading of the evidence that no single source states.

## Corrections (reproducibility check, 2026-11-17)

A rerun of this report's "computed here" arithmetic (`reports/reproducibility-r13-r14.md`) gives the values below. The text that follows is kept as written; read these values in place of the printed ones.

| Where | Printed | Recomputed | Checked by |
|---|---|---|---|
| akagi2011 group cross-section change | +7 % to 0 (summary: 0–7 %) | 0 to +9 % (largest +9.1 % at 2 cm) | `tools/research/r14/r14b_arithmetic.py` |
| OpenArm load change, subjects pooled | 6 (Sub3–Sub10) | 7 (3, 4, 5, 6, 7, 9, 10) | `tools/research/r14/r14b_openarm_load.py` |
| OpenArm load change, p5 thickness SD | 5.5 | 5.4 | `tools/research/r14/r14b_openarm_load.py` |

## Summary

1. **The biceps "narrowing" target was misread. It applies to the elbow flexors as a group, lying supine.** `akagi2011` was read in full this round (J-STAGE PDF; previously abstract only).
   - The study measured the outline of biceps, brachialis and brachioradialis *together*, because "the three muscles … could not be clearly distinguished".
   - Thickness is measured from the top of the flexors to the top of the humerus.
   - The setup: 11 young men, supine, elbow at 80°, MRI, 30 % MVC.
   - At 0–5 cm distal to 60 % of upper-arm length, group thickness rose 35–39 % (3.0–3.45 → 4.0–4.8 cm, read by eye) and group width fell 9–21 % (7.0–6.6 → 6.4–5.25 cm). CSA rose 0–7 %.
   - The authors attribute much of this to the relaxed muscles sagging sideways under gravity in the supine position: "the cross-sectional shape of the relaxed muscle at rest sags in this direction owing to slackness".
   - The tissue arm's relaxed shape is the atlas shape, without gravity sag, so the two cannot be compared directly.
2. **For the biceps alone, the best data say it thickens far more than it widens; they do not say it narrows.**
   - Zhong 2008 (`zhong2008`, full) measured strain on the long head's centreline during active flexion. Its first principal strain is −0.23 and its in-plane second principal strain +0.34 (Lagrangian, as the source states).
   - With constant volume, that implies an out-of-plane (width) stretch of about 1.05 *(computed here)*: thickening about six times the widening.
   - OpenArm 2.0 under load (hanging arm, 0–50 % MVC, computed by us in `data-import-2026-11-17.md`): mid-belly width change −1 to −3 mm ± 5–8 mm. The scan-to-scan volume scatter (±20 %) is larger than any effect, so these data cannot settle the sign.
   - The model's biceps thickens 14 % and widens 10 %, a ratio of 1.5. The measured ratio is about 4–6 (biceps; MG fascicles 3.7, `kinugasa2012`).
3. **Brachialis: thickening is measured but its size is not, except as the flexor-group figure.**
   - `herbert1995` (full) saw the muscle thicken.
   - `hodges2003` (abstract) says brachialis and biceps thickness change most up to 30 % MVC and little beyond.
   - `rudroff2008` (abstract) gives 27.7 → 30.9 mm, but during fatigue, starting from an already active state.
   - None of the papers read gives brachialis thickness at rest and at MVC in the same subjects as Herbert's pennation. `hodges2003` (paywalled) is the one paper that does.
4. **The planar arithmetic shows a gap in the data themselves** *(computed here)*.
   - For a fibre between two aponeuroses, sin α = t / L. Going from 9.0° to 24.7° needs (t′/t) / (1 − s) = 2.67, where s is the fraction by which the fibre shortens.
   - With the group's measured thickening (×1.35–1.39) and plausible fibre shortening of 20–30 %, the planar model reaches only 15–18°.
   - Reaching 24.7° needs either about 50 % fibre shortening, or a local brachialis thickening of ×1.9–2.1 (+90–110 %).
   - Herbert's own explanation is that the relaxed brachialis is slack, which inflates the apparent shortening. `thom2017` later found it not slack.
   - So 24.7° should remain the measured target, but a model that thickens as much as measured may still fall short. That would be a finding, not necessarily a model failure **(judgement)**.
5. **What makes muscle bulge in one direction more than the other.** Every in vivo 3-D measurement finds the cross-fibre expansion is *anisotropic* (larger in one cross-fibre direction than the other):
   - planar strain in tibialis anterior, with one cross-fibre principal strain near zero (`englund2011`, abstract);
   - 22 % in-plane against 6 % through-plane fascicle thickening (`kinugasa2012`, abstract);
   - one direction bulging while the other thins in lateral gastrocnemius (`randhawa2018`, abstract).
   - Aponeuroses stretch far more across than along when active: about 4× in turkey (`azizi2009biax`); in rabbit, transverse 0–15 % against longitudinal 1–2 % (`walter2026`, abstract). The human tibialis anterior aponeurosis widens 6.2 ± 3.3 mm while the muscle does not widen and thickens 2.5 mm (`raiteri2016`).
   - "Variable gearing" (`azizi2008`, full summary): the ratio of muscle to fibre velocity is about 1.4 at low force and about 1 at high force. It is attributed to connective tissue resisting width increase. Cutting the aponeurosis lowers high-force gearing by 19 % (`eng2018`).
6. **Active transverse stiffness is small and barely changes with activation.**
   - Brachialis in vivo, supersonic shear imaging (`gennisson2010`, full, author copy). Along the fibres the shear modulus rose from 5.9 to 101 kPa (0 → 4 kg). Across the fibres it stayed at 1.1–2.0 kPa.
   - So adding an "active transverse stress" or stiffness is not supported. Cross-bridge radial forces are symmetric in the cross-section and could not make it anisotropic anyway **(judgement)**.
7. **FE models with an isotropic base material under-rotate fibres too.** The *base material* is the tissue around the fibres (matrix, cells, fluid) as modelled.
   - Wakeling et al. 2020 (`wakeling2020`, full; MG with DTI fibres and 1–2 mm aponeuroses): +3° against +11° measured at 20 % torque.
   - Hodgson et al. 2012 (`hodgson2012`, full summary) changed the matrix from isotropic to stiff in the aponeurosis plane. Aponeurosis separation then became nearly constant and force rose by up to about 80 %.
   - No published model reproduces brachialis's 9 → 25°.
8. **A likely model defect found this round** *(from the code; judgement on the effect)*.
   - Brachialis's "superficial aponeurosis" is built as every cube centre within 1.5 cubes (12 mm) of the outer surface over the distal 75 mm. On 8 mm cubes that is one or two layers of tendon material, 8–16 mm thick, in a muscle about 23 mm thick.
   - A measured aponeurosis is 0.4–0.9 mm thick (`shan2019`; R12b).
   - Its transverse bending stiffness is about 600–5000× that of a real aponeurosis *(computed here)*. A slab that cannot bow cannot let the muscle beneath it thicken.

**Recommendation** (ranked; section 7):

1. Measure what the experiments measured: the ultrasound-plane pennation against the humerus, and the group outline at Akagi's sites in Akagi's posture, with tissue weight on.
2. Replace the 8–16 mm tendon slab with a thin, biaxially anisotropic aponeurosis: stiff along (about 200 MPa), soft across (about 1 MPa), about 0.5 mm thick. This is the main candidate.
3. Add the brachial fascia sleeve and neighbour contact (already planned in R10a, R12b and P10) as the width constraint.
4. Only if 1–3 fail, add a derived, tension-only cross-fibre reinforcement in the aponeurosis plane, fitted to `kinugasa2012`, `englund2011` and `zhong2008`.
5. Do not add active transverse stress.

## 1. Measured shape changes of the elbow flexors

### 1.1 Brachialis

| Quantity | Value | n, subjects, method | Source (depth) |
|---|---|---|---|
| Pennation, relaxed | 9.0 ± 2.0° (6.5–12.9), no effect of elbow angle | 8 adults; 80 mm 5 MHz linear array, sagittal images | `herbert1995` (full; in data) |
| Pennation, MVC at 90° | 24.7 ± 2.4° (22–30); rise non-linear with torque; small with the elbow fully extended; no hysteresis at 0.2 MVC/s | same | same |
| Planar model test | 30 % fibre shortening adds about 4°; the observed rise needs 61 %; muscle thickened; "simple planar models … underestimate the increases in pennation" | same; authors' analysis | same |
| Authors' interpretation | relaxed brachialis is slack over much of its range | same | same; disputed by `thom2017` (full, via R13a) |
| Thickness change vs % MVC | "changed markedly with contractions up to 30 % MVC but changed little at higher levels"; thickness detects a 5 % MVC change in EMG | biceps, brachialis and others; ultrasound + fine-wire EMG; n not in abstract | `hodges2003` (abstract) |
| Thickness during sustained 20 % MVC | 27.7 ± 5.7 → 30.9 ± 3.5 mm; pennation 10.9 ± 3.5 → 16.5 ± 4.8° | 10 subjects; ultrasound; elbow angle not in abstract; start and end of a fatiguing contraction, not rest vs active | `rudroff2008` (abstract; in data) |
| Pennation rise to MVC | about +50 % (torque/pennation slope 2.02 ± 0.53) | 7 men; humerus–fascicle angle | `shi2008` (full; R7, inference) |
| Shear modulus along / across fibres, rest | 5.86 ± 0.20 / 1.58 ± 0.15 kPa | volunteer 1 of 5; elbow 90°, prone forearm; supersonic shear imaging, Voigt fit | `gennisson2010` (full, author copy), Table 1 |
| Same at 1, 2, 3, 4 kg isometric load | along 41.3, 57.6, 96.3, 100.8 kPa; across 1.07, 1.97, 1.12, 1.12 kPa | same | same; "elasticity … is constant perpendicularly to the fibers from 0 to 4 kg"; group velocities in 5 volunteers ×3 along, ×1.5 across (Fig. 5) |
| Fascicle passive lengthening share | 0.65 (IQR 0.49–0.90); not slack | 15 adults | `thom2017` (full; R13a) |

**What is not measured (plainly):**

- brachialis thickness at rest and at MVC in the same subjects as a pennation measurement (only in `hodges2003`, paywalled);
- brachialis width in contraction;
- brachialis fascicle shortening at MVC;
- any aponeurosis strain in an elbow flexor.

### 1.2 Biceps and the elbow-flexor group

| Quantity | Value | n, subjects, method | Source (depth) |
|---|---|---|---|
| Group (BB + BR + BRD outline) thickness, rest → 30 % MVC, at 0, 1, 2, 3, 4, 5 cm distal to 60 % upper-arm length | 3.00, 3.00, 3.15, 3.28, 3.38, 3.45 → 4.03, 4.22, 4.40, 4.63, 4.73, 4.77 cm (+34 to +41 %) | 11 men (22.8 ± 2.0 y, 1.722 ± 0.051 m, 62.8 ± 5.9 kg), right arm, supine, elbow 80°, forearm neutral; 1.5 T MRI, 10 mm slices | `akagi2011` (full this round), Fig. 3, read by eye ± 0.1 cm |
| Group width, same sites | 7.00, 7.15, 7.10, 6.95, 6.82, 6.62 → 6.37, 6.33, 6.07, 5.80, 5.52, 5.25 cm (−9 to −21 %) | same | same, ± 0.1 cm; all sites p < 0.01 |
| Group CSA, same sites | 18.7, 19.2, 19.8, 20.4, 20.8, 20.9 → 20.0, 20.9, 21.6, 21.9, 21.7, 20.8 cm² (+7 % to 0) | same | same, ± 0.5 cm²; n.s. at 5 cm |
| Authors' explanation | relaxed muscle sags in the AP (gravity) direction in supine; contraction removes slackness; tendon stretch shortens the belly, raising CSA at the belly | — | same, Discussion |
| Group CSA vs % MVC | changes greatly at low intensity, small above 60 % MVC; larger around the belly, smaller distally when contracted | 14 men; MRI 8 sites; 10–80 % MVC | `akagi2015` (abstract) |
| Biceps long-head in-plane principal strains, centreline, active flexion | E1 −0.23 ± 0.07, E2 +0.34 ± 0.14 (Lagrangian); anterior E1 −0.15, E2 +0.03 | 6 adults; cine DENSE MRI, oblique sagittal plane; flexion against forearm weight | `zhong2008` (full; in data) |
| Implied out-of-plane (width) stretch at the centreline | λ1 = 0.735, λ2 = 1.296 → λ3 = 1.050 if isochoric and the out-of-plane direction is principal | — | computed here; engineering-strain reading would give 0.97 |
| Biceps segment shortening, 7 → 86° flexion | anterior uniform 21 %; centreline 3.7–28 % by site | 12 (5–15 % MVC); cine PC MRI | `pappas2002` (full; in data) |
| Biceps under wrist load, one subject | ΔCSA up to 5.9 cm² (54 %) about 10 cm from the proximal end; thickness change "on the order of 0.4 cm", noisy | 1 man; volumetric ultrasound 30, 60, 90° | `hallock2018` (full; in data) |
| Biceps under wrist load, OpenArm 2.0 | mid-belly (40–60 %) width change: p0 +1.7 ± 5.0, p1 −1.0 ± 7.6, p3 −0.5 ± 5.5, p5 −3.1 ± 6.3 mm; thickness +1.3 ± 3.7, −0.7 ± 4.9, −0.6 ± 4.6, −2.9 ± 5.5 mm; volume change −3 to +8 % ± 18–23 % | 6 subjects (Sub3–Sub10), usable pairs only, n 11–16 pairs per load, pooled over 0–90°; arm hanging; network segmentation | computed here from `f_openarm2_biceps_load_change.csv` |
| Biceps relaxed peak thickness and width by elbow angle (fully supported) | 0°: 30.1 ± 2.5, 52.1 ± 2.6; 30°: 33.0 ± 4.3, 56.6 ± 5.8; 60°: 30.3 ± 1.8, 55.8 ± 4.0; 90°: 31.8 ± 6.5, 60.2 ± 9.1 mm | 4–6 scans per angle | `f_openarm2_biceps_summary.csv` (ours) |
| Statistical shape: active vs passive | active deformation best captured by cross-section size, passive (angle) by shape; thickness in the leading modes of both | OpenArm 2.0; PCA on Procrustes-aligned sections | `sueltz2025` (abstract/poster page; preliminary) |
| Relaxed CSA profiles | biceps peak about 48 % of length, about 7.2 cm²; brachialis plateau 50–65 %, about 8.3 cm² | 21 adults, MRI, arm extended, relaxed | `kobayashi2026` (full; in data). No contraction data |
| In vivo moment arms rise with contraction, attributed to thickening | 50, 80, 110°; 20 and 60 % MVC | 10 men, MRI | `akagi2012` (abstract; in R7) |

**Reading (judgement).**

- *Group-level narrowing is real in supine MRI but confounded.* Gravity sag of the relaxed tissue, shared by all three muscles, is part of it; the authors say so.
- *For the biceps alone:*
  - The DENSE data favour strongly anisotropic expansion: thickness ≫ width, with width about constant (+5 % to −3 %).
  - The OpenArm data are compatible with anything from −10 % to +10 % in width.
  - The biceps test should therefore be "thickness increase at least about 4× width increase, with width change between −20 % and +5 %", not "width must fall".
  - The model's +10 % width fails even that looser test.
- *Elbow-angle effect on the relaxed biceps* is within OpenArm's scatter. `sueltz2025` suggests angle mainly changes shape, not size. Nothing quantitative is usable.

## 2. Aponeurosis strain during contraction

| Quantity | Value | n, subjects, method | Source (depth) |
|---|---|---|---|
| Transverse vs longitudinal strain, active | transverse about 4× longitudinal; plateaus above about 20 % Po; passive stretch narrows the aponeurosis; longitudinal stiffness higher when biaxially loaded (P = 0.004) | 4 turkeys, LG in situ, biplanar fluoroscopy | `azizi2009biax` (full; in data) |
| Human TA central aponeurosis, 5/10/25/50 % MVIC | width −0.8, +1.0, +4.4, +6.2 ± 3.3 mm; length +1.6, +3.1, +4.3, +6.0 ± 1.5 mm; muscle thickness +2.5 ± 0.8 mm, width +0.4 ± 1.7 (n.s.) at 50 % | 12 adults, 3-D freehand ultrasound | `raiteri2016` (full; in data) |
| Human TA aponeurosis apparent stiffness | rises with MTU length and force; 30 ± 16 to 134 ± 69 N/mm; stiffer aponeurosis → less fascicle shortening for the same force; attributed partly to "greater transverse aponeurosis strains" | ultrasound + elastography, 3 MTU lengths | `raiteri2018` (abstract; stiffness as quoted by `hulm2024`) |
| Rabbit aponeuroses (GASM unipennate, PLA multipennate) | passive: longitudinal elongation, transverse narrowing; isometric: longitudinal 1–2 %, transverse 0–15 %; longitudinal strain linear in force | 99 contractions; 3-D digital image correlation | `walter2026` (abstract) |
| Aponeurosis can shorten in regions | FE: at 25° pennation it lengthens; at 47° mixed; explained by the fibres' transverse expansion (Poisson effect) acting on the aponeurosis in proportion to pennation | 2-D FE of MG geometry | `chi2010` (abstract) |
| Human aponeurosis moduli | longitudinal 196–323 MPa; transverse 0.4 (0.4–2.3) MPa; thickness 0.40–0.57 mm | 25 units, 13 embalmed donors (82 y) | `shan2019` (full; in data) |
| Cutting the aponeurosis | high-force gear ratio 1.05 → 0.82 (−19 %); no change at 10 % Po; Po −9 % | 7 turkeys | `eng2018` (full; in data) |

**Reading (judgement).** Aponeuroses are about 100–500× stiffer along than across. When the muscle is active they widen much more than they lengthen. The muscle under them can stay the same width (TA) while the sheet widens, so the sheet is not what holds width constant in TA.

The variable that matters for thickening is whether the sheet can **bow** (curve away from the bone) and **slide** relative to the fibres' ends, not only how much it stretches. No aponeurosis strain has been measured in any elbow flexor.

## 3. Transverse stiffness and anisotropy of active muscle

| Quantity | Value | Source (depth) |
|---|---|---|
| Brachialis transverse shear modulus vs load (0–4 kg) | 1.1–2.0 kPa, no trend; along-fibre 5.9 → 101 kPa | `gennisson2010` (full) |
| Biceps shear modulus vs EMG | linear (R² 0.94 ± 0.05); 21.7 kPa at 3 % and 42.6 kPa at 7 % max EMG (along fibres) | `nordez2010` (abstract) |
| Biceps relaxed shear modulus, 90° | 5.23 ± 1.86 kPa (the model's ground substance) | `eby2015` (full; spec) |
| In-plane vs through-plane fascicle thickening, MG | about 22 % vs about 6 %; through-plane thickness −6.0 % passive, −3.3 % eccentric | `kinugasa2012` (abstract) |
| Planar strain in TA at 50 % MVC | deep: εN −40.4 ± 4.3 %, εP +35.1 ± 3.5 %; superficial: −24.3 ± 3.9 %, +6.3 ± 4.9 %; third principal strain about 0; shortening direction 24–40° off the DTI fibre direction | `englund2011` (abstract; 7 adults) |
| LG fascicles bulge in the ultrasound plane while thinning orthogonally; MG symmetric | qualitative; attributed to aponeurosis stiffness, surrounding connective tissue, internal and external compression | `randhawa2018` (abstract; 12 adults) |
| Isolated endo/perimysial ECM is direction-dependent; variability explained by ECM fraction | qualitative in abstract | `kohn2021` (abstract) |
| Tension–compression asymmetry: tissue about 130 at 13.5 % strain vs fibres 6–14; ECM makes tissue more incompressible | porcine | `bol2022tca` (abstract) |
| Fascicle-level micromechanics are transversely *an*isotropic (fibre level is transversely isotropic) | rabbit RF and soleus histology models | `sharafi2010` (abstract) |
| Upper-extremity bundle vs single fibre modulus | 462.5 vs 28.2 kPa (as quoted from Lieber 2003) | `gillies2011` (full; registry) |

**Reading (judgement).**

- The material across the fibres is soft (kPa) at small strain and is not stiffened by activation.
- The anisotropy of the cross-section's deformation is large in every 3-D study.
- So the asymmetry must come either from structures whose stiffness rises steeply at finite strain (collagen networks, aponeuroses, fascia), or from geometry and boundaries (aponeurosis orientation, neighbouring muscles, bone, gravity). It does not come from small-strain matrix moduli.
- At the model's peak stress of 5.08 × 10⁵ Pa, a 5 kPa matrix is 1 % of the fibre stress. It cannot steer shape whatever its anisotropy, unless it stiffens by about 100× at the strains involved *(computed here)*.

## 4. What sets gearing: matrix, aponeurosis, fluid

| Mechanism | Evidence | Source (depth) |
|---|---|---|
| Shape change varies with force: thickness rises at low force, falls at high force; gear ratio about 1.4 → about 1 | turkey LG, 4 birds; P < 0.0001; holds at constant velocity | `azizi2008` (full text via PMC, summarised by tool; numbers mostly in figures) |
| "Resistance of connective tissue elements to increases in muscle width" controls shape | authors' hypothesis | same |
| Human MG: higher force → less thickness bulging, less pennation rise; velocity does not matter | cycling, ultrasound | `dick2017` (abstract) |
| MG thins, LG thickens during plantarflexion; gearing rises with torque | 20 adults | `randhawa2013` (abstract) |
| 1-D (constant thickness), 2-D (constant area) and 3-D (constant volume) panel models: only 3-D can predict opposite thickness changes in MG and LG; with mean parameters no better than 1-D | 2015 | `randhawa2015` (abstract) |
| Radial constraint: rigid perforated tube around frog palmaris longus | shortening −38 to −40 %, work −50 to −54 % at 25–50 % Fmax; isometric Fmax −5 % (n.s.) | `azizi2017` (full via PMC; percentages computed here) |
| Fibre-wound cylinder model | collagen at < about 40–45° to the axis limits shortening; ECM 2 % (healthy) to 20 % (fibrotic); collagen E 550 MPa; pressure 20 mmHg | same |
| External pressure (260 mmHg cuff) mid-contraction | force −11.9 % P0 at 0.9 L0; +3.1 % at 1.25 L0; none at 1.1–1.15 L0; physical models reproduce it by fibre orientation | `sleboda2020` (abstract) |
| Transverse load on human calf | force −3 to −16 % depending on load and direction; FE: loss from resisted bulging | `siebert2018`, `stutzig2019`, `ryan2020` (registry, R9) |

**Reading (judgement).** The literature agrees that what the fibres meet in the cross-section decides how pennation and gearing change:

- connective tissue that resists widening;
- aponeuroses with biaxial behaviour;
- fluid kept at constant volume;
- external loads.

None of these is an active transverse force. The strongest *causal* experiments are the cuts (`eng2018`), the tube (`azizi2017`) and the cuff (`sleboda2020`). All are in animals.

## 5. FE models: which features reproduce shape change

| Model | Features | What it reproduced / failed | Source (depth) |
|---|---|---|---|
| Blemker 2005 biceps | transversely isotropic, cross-fibre shear moduli 500 Pa; aponeurosis/tendon same law, 50 kPa; κ 1e7 | non-uniform fibre strain along the biceps (Pappas); shape not validated | `blemker2005` (full; registry) |
| Wakeling 2020 (Energy I) | fibre-reinforced; isotropic Yeoh base material fitted to cross-fibre tension (Mohammadkhah 2016); aponeurosis 1–2 mm hexes with tendon fibres and Yeoh base fitted to Azizi 2009; κ 1e6 muscle, 1e8 aponeurosis; σ0 200 kPa; DTI fibres | pennation +3° vs +11° (DTI, 20 % torque); width/depth change matched on average at 10 %; at 20 %, the DTI-fibre model missed the measured depth decrease, while a uniform β0 = 25° model matched depth and bulging; base material energy suppresses force more at high pennation; authors: isotropic base material "unlikely to capture" anisotropy | `wakeling2020` (full) |
| Hodgson 2012 | 2-D plane strain; matrix hydrostatic, soft isotropic, stiff isotropic (Mooney–Rivlin-type C10 6.43 N/cm²) or "vertically reinforced" Cv(λv² − 1)², Cv = 20 N/cm² (200 kPa) along the aponeurosis plane | passive matrix changes force by up to about 80 %; reinforced model keeps aponeurosis separation nearly constant (−0.14 to −0.74 mm vs −1.9 to −2.5 mm hydrostatic at 47°) and gives the highest force; proposes costamere-like anisotropy | `hodgson2012` (full via PMC, summarised; partly figures) |
| Chi 2010 | 2-D FE | aponeurosis shortening at high pennation; separation increases at small pennation, decreases at large | `chi2010` (abstract) |
| Knaus 2022 soleus | aponeurosis 1.5 mm solid, Mooney–Rivlin + in-plane fibres; stiffness of aponeurosis changes fascicle behaviour | registry (full) | `knaus2022` |
| Rehorn 2010 | aponeuroses 1–3 mm solids tied by coincident nodes | registry (full) | `rehorn-blemker-2010` |
| Ryan 2020 (Energy II) | blocks; transverse load | force loss from resisted bulging | `ryan2020` (registry) |

**No published model reproduces in vivo brachialis pennation under MVC, and none reproduces an elbow-flexor cross-section shape change quantitatively** (none found).

The features with evidence of effect are:

- aponeurosis stiffness and geometry (Wakeling, Knaus, Eng's cuts);
- matrix anisotropy in the aponeurosis plane (Hodgson, 2-D only);
- the initial pennation field (Wakeling's β0 = 25° vs DTI);
- transverse boundary loads (Ryan, Siebert).

## 6. The Kenoma model against this evidence

### 6.1 The planar bound, made explicit (computed here)

For a straight fibre of length L between two parallel sheets a distance t apart, sin α = t / L. With fibre shortening s and thickening ratio r = t′/t: sin α′ = r sin α / (1 − s).

| s (fibre shortening) | r needed for 9.0° → 24.7° |
|---|---|
| 0.1 | 2.40 |
| 0.2 | 2.14 |
| 0.3 | 1.87 |
| 0.4 | 1.60 |
| 0.5 | 1.34 |

| r (thickening) | s = 0.2 | s = 0.3 |
|---|---|---|
| 1.10 | 12.4° | 14.2° |
| 1.35 (Akagi group, 30 % MVC) | 15.3° | 17.6° |
| 1.39 | 15.8° | 18.1° |

- The model's brachialis goes from 9.5° to 11.1° at fully active 90°. At constant thickness that implies s ≈ 0.14 *(computed here)*: the body behaves exactly like a constant-thickness planar muscle.
- Even if the model matched the group's measured thickening, the planar relation gives 15–18°, not 25°.
- The remaining gap must come from regional brachialis thickening beyond the group mean, from fascicle curvature, or from slack in the relaxed muscle (Herbert's view). None of these is measured **(judgement)**. `hodges2003`'s same-subject thickness and fascicle-length data would decide it.

### 6.2 The brachialis "aponeurosis" is a thick slab (from the code; effect is judgement)

- `tissue_arm.rs` builds the brachialis internal tendon with `Band::AwayFrom { depth: AWAY_DEPTH_CUBES * spacing }` (1.5 × 8 mm). All cube centres within 12 mm of the outermost centre of each station, over the distal 75 mm (`tissue-spec.toml`), become tendon material.
- That is one or two cube layers, 8–16 mm thick. The atlas brachialis is about 23 mm thick at 90° (round 10).
- Real aponeuroses: 0.40–0.57 mm (`shan2019`); porcine triceps 0.51–0.63 mm (`grega2020`, R12b).
- Bending stiffness per unit width, E h³/12:
  - model across fibres (E = 3 × 50 kPa): 6.4 × 10⁻³ N·m (8 mm) to 5.1 × 10⁻² N·m (16 mm);
  - real aponeurosis across (E about 1 MPa, h 0.5 mm): 1.0 × 10⁻⁵ N·m;
  - real along (200 MPa): 2.1 × 10⁻³ N·m.
- So the model's slab is about 600–5000× too stiff in transverse bending. Along the fibres, the slab carries the tendon curve on 8–16 mm instead of 0.5 mm; with the same axial stiffness, bending stiffness scales with h², about 250–1000× too stiff *(computed here)*.
- R12b (section 1.5, row "Plain bricks, thin") already warned that thin sheets on 8 mm cells lock. This is the concrete case.
- **Expected effect (judgement):** the superficial surface cannot bow outward, so the fibre layer cannot thicken, and its fibres can only rotate by the planar constant-thickness amount. The model reproduces that amount exactly.

### 6.3 The biceps has no width constraint

- The long head's internal tendon is a 12 mm core band. There is no brachial fascia, so nothing resists widening except contact with neighbours. The relaxed reference shape has no gravity sag.
- In vivo the biceps is wrapped by the brachial fascia (R10a), sits on brachialis, and is loaded by skin and fat.
- Measured ratio of thickening to widening is about 4–6. The model's is 1.5.

## 7. Recommended changes, with expected size and tests

| Rank | Change | Evidence | Expected effect | Test |
|---|---|---|---|---|
| 1 | **Measure like the experiments.** (a) Brachialis pennation as the fascicle angle to the humeral surface in a sagittal plane through mid-belly (Herbert; `shi2008`'s definition). (b) Group outline (BB + BR + BRD) thickness and width at 60 % of upper-arm length + 0…5 cm, supine, elbow 80°, 30 % activation, with tissue weight on (P5). (c) Biceps centreline in-plane/out-of-plane stretch ratio in a long-head sagittal plane | `herbert1995`, `akagi2011`, `zhong2008` | unknown; could shift pennation by a few degrees and width by the sag. It costs no model change | Compare with section 1 rows; pass bands: thickness +34 to +41 % ± 10 %, width −9 to −21 % ± 10 % (group, by eye); biceps λ2/λ3 ≥ 4 |
| 2 | **Thin, biaxial aponeurosis for brachialis** (and the biceps' internal tendon where it is a sheet): about 0.5 mm, longitudinal modulus about 200 MPa, transverse about 1 MPa, bonded to muscle. Build it as an embedded membrane or sub-cell surface (R12b's membrane element), not as cube layers | `shan2019`, `grega2020`, `azizi2009biax`, `raiteri2016`, `wakeling2020`, `knaus2022` | removes a layer 250–5000× too stiff in bending. Brachialis should thicken; by the planar relation, pennation reaches 12–18° if thickening is 10–39 % at s 0.2–0.3 *(computed here)*. Upper bound unknown | Fully active brachialis alone at 90°: thickness gain > 0 and growing with activation, saturating above about 30–60 % (`hodges2003`, `akagi2015`); pennation (rank 1a) toward 24.7 ± 2.4°; the 2 kg curl still converges |
| 3 | **Brachial fascia sleeve and neighbour contact** (R10a, R12b, P10 interfaces) as the width constraint | R10a; `akagi2011`; `randhawa2018` (surrounding connective tissue); `ryan2020` | lowers biceps widening, raises its thickening; size unknown. Sleeve stiffness data are in R9/R10a | biceps width change within −20 to +5 % at 30 % activation; thickening ≥ 4× widening |
| 4 | **Only if 2–3 fall short: derived cross-fibre reinforcement in the aponeurosis plane.** A tension-only fibre family along w = a × n (fibre × aponeurosis normal), exponential stiffening so its stress reaches about 10⁵ Pa at 5–10 % stretch (Hodgson's 200 kPa coefficient). Label it derived and fit one coefficient to `kinugasa2012` (22 % / 6 %), `englund2011` (planar strain) and `zhong2008` (λ2/λ3 about 6) | `hodgson2012`, `purslow2020` (perimysial collagen ±55°), `azizi2017`, `kohn2021` | Hodgson: up to about 80 % force change and constant aponeurosis separation, which is the wrong direction for brachialis unless the stiff axis is the width. **Risk:** wrong orientation suppresses thickening; there is no measured value | Fit on a block lab (section 9), then check biceps and brachialis as in ranks 1–3. Report force loss (Wakeling: base-material energy reduces force at high pennation) |
| 5 | **Do not add active transverse stress or stiffness** | `gennisson2010` (transverse modulus flat 1–2 kPa under load); cross-bridge radial forces are symmetric in the cross-section (Williams et al. 2010, as quoted by `wakeling2020`) **(judgement)** | none expected on anisotropy | — |
| 6 | **Keep incompressibility as it is** (κ 1e8); no fluid model needed for this target. Intramuscular pressure is already the Lagrange part of the solid. Fluid effects (`sleboda2020`) change force by ±3–12 % only under external pressure | `wakeling2020`, `ryan2020`, `sleboda2020` | none on shape | volume change < 2 % (A7) at full activation |
| 7 | **Revisit the brachialis fibre field once rank 2 is in.** Wakeling found the initial pennation field decides whether depth change is reproduced; R13a's two-head split gives each head its own aponeurosis | `wakeling2020`, R13a rank 4 | unknown | relaxed pennation stays 9.0 ± 2.0° at all angles |

**Order (judgement):** 1 → 2 → 3 → (4) → 7. Rank 1 is analysis only. Rank 2 is the cheapest real test: shrink `AWAY_DEPTH_CUBES` to the minimum one layer and give that layer biaxial properties, before building a membrane. If pennation does not move at all, the slab is not the cause.

## 8. Proposed CSV rows

Proposed file `reference/measurements/f_multi_transverse_deformation_r14b.csv`, in R10a's long format. Not written.

```csv
quantity,group,value,unit,spread,spread_type,n,condition,locator,read_depth,note,source_id
elbow flexor group thickness at the reference site (60 % upper-arm length),young men,3.00,cm,0.1,reading error (by eye),11,"rest; supine; elbow 80 deg; forearm neutral; 1.5 T MRI 10 mm slices; outline of biceps+brachialis+brachioradialis; thickness = top of flexors to top of humerus",Fig. 3 (raster),full,read by eye; 1-5 cm distal: 3.00 3.15 3.28 3.38 3.45,akagi2011
elbow flexor group thickness at the reference site,young men,4.03,cm,0.1,reading error (by eye),11,30 % MVC isometric elbow flexion; otherwise as above,Fig. 3 (raster),full,1-5 cm distal: 4.22 4.40 4.63 4.73 4.77; p < 0.001 at every site,akagi2011
elbow flexor group width at the reference site,young men,7.00,cm,0.1,reading error (by eye),11,rest; as above; width = left to right end of the flexor outline,Fig. 3 (raster),full,1-5 cm distal: 7.15 7.10 6.95 6.82 6.62,akagi2011
elbow flexor group width at the reference site,young men,6.37,cm,0.1,reading error (by eye),11,30 % MVC; as above,Fig. 3 (raster),full,1-5 cm distal: 6.33 6.07 5.80 5.52 5.25; p < 0.01 at every site,akagi2011
elbow flexor group CSA at the reference site,young men,18.7,cm2,0.5,reading error (by eye),11,rest; as above,Fig. 3 (raster),full,1-5 cm distal: 19.2 19.8 20.4 20.8 20.9,akagi2011
elbow flexor group CSA at the reference site,young men,20.0,cm2,0.5,reading error (by eye),11,30 % MVC; as above,Fig. 3 (raster),full,1-5 cm distal: 20.9 21.6 21.9 21.7 20.8; n.s. at 5 cm,akagi2011
elbow flexor group thickness-CSA correlation,young men,0.551 to 0.856,r,,range,11,rest vs 30 % MVC (0.711 to 0.922),Table 1,full,authors attribute the shape change partly to gravity sag of relaxed muscle in supine,akagi2011
brachialis shear modulus along fibres vs isometric load,living,5.86,kPa,0.20,SD (within ROI),1,"volunteer 1 of 5; elbow 90 deg, forearm prone, upper arm on support; supersonic shear imaging 5 MHz; Voigt fit; loads 0,1,2,3,4 kg","Table 1",full,"1-4 kg: 41.32, 57.58, 96.28, 100.80 kPa",gennisson2010
brachialis shear modulus across fibres vs isometric load,living,1.58,kPa,0.15,SD (within ROI),1,as above,"Table 1",full,"1-4 kg: 1.07, 1.97, 1.12, 1.12 kPa; 'constant perpendicularly to the fibers from 0 to 4 kg'",gennisson2010
brachialis shear-wave group velocity rise rest to 5 kg,living,3 (along) and 1.5 (across),ratio,,not applicable,5,5 healthy volunteers; as above,"Results, Fig. 5",full,modulus ratio about 9 and 2.25; maximum contraction not reached,gennisson2010
biceps long head implied out-of-plane stretch at the centreline during active flexion,young adults,1.050,stretch,,none,6,from E1 -0.23 and E2 +0.34 (Lagrangian) assuming isochoric deformation and a principal out-of-plane axis,derived from Table 1,full,computed here; engineering-strain reading gives 0.97,zhong2008
biceps mid-belly width change under wrist load (pooled 0-90 deg),living,-3.1,mm,6.3,SD,11,50 % MVC at the wrist vs fully supported; arm hanging; network segmentation; usable pairs,f_openarm2_biceps_load_change.csv,full,computed here; p0 +1.7 +/- 5.0 (13); p1 -1.0 +/- 7.6 (16); p3 -0.5 +/- 5.5 (16); volume change scatter +/- 18-23 % exceeds the effect,openarm_simtk
gear ratio at low vs high force,turkey,1.4 to about 1,ratio,,not applicable,4,LG in situ; isotonic; sonomicrometry,Results,full,thickness rises with fibre shortening at low force and falls at high force; fixed-architecture model 1.2,azizi2008
radial constraint effect on shortening (25 % Fmax),frog,6.88 to 4.29,mm,,none,4,palmaris longus in vitro; rigid perforated tube; 100 pps; 400 ms isotonic,Results,full,-38 % (computed here); work 3.01 to 1.38 mJ; isometric Fmax n.s.,azizi2017
pennation increase at 20 % plantarflexion torque: FE vs DTI,young women,3 vs 11,deg,,none,4,"MG; FE with isotropic Yeoh base material, 1-2 mm aponeuroses, DTI fibres; supine MRI/DTI",Results (Fig. 10 text),full,model with uniform beta0 25 deg matched DTI better,wakeling2020
TA principal strains at 50 % MVC (deep compartment),living,-40.4 and +35.1,%,4.3 and 3.5,SE,7,spatial tagging MRI + DTI,Abstract,abstract,superficial -24.3 and +6.3 %; third principal strain about 0 (planar),englund2011
MG fascicle cross-section deformation in-plane vs through-plane,living,22 vs 6,%,,none,,"VE-PC MRI, passive and eccentric",Abstract,abstract,through-plane thickness -6.0 % passive and -3.3 % eccentric,kinugasa2012
aponeurosis strain in isometric contraction (rabbit GASM and PLA),rabbit,1-2 (longitudinal) and 0-15 (transverse),%,,range,,3-D digital image correlation; 99 contractions,Abstract,abstract,passive: elongation and transverse narrowing,walter2026
isometric force change with 260 mmHg external pressure at 0.9 L0,animal,-11.87,% P0,,none,,pneumatic cuff mid-contraction,Abstract,abstract,+3.08 % at 1.25 L0; none at 1.1-1.15 L0; species not in abstract,sleboda2020
```

### Proposed subject records

```toml
[akagi2011]
source = "akagi2011"
tables = ["f_multi_transverse_deformation_r14b"]
provenance = "primary"
read = "full"
n_subjects = 11
n_specimens = 11
subject_type = ["living"]
age_y = { mean = 22.8, sd = 2.0, min = "not reported", max = "not reported" }
height_m = { mean = 1.722, sd = 0.051, min = "not reported", max = "not reported" }
body_mass_kg = { mean = 62.8, sd = 5.9, min = "not reported", max = "not reported" }
bmi = "not reported"
body_fat_percent = "not reported"
sex = { male = 11, female = 0, unit = "subjects" }
side = "right"
dominance = "not reported"
condition = "sedentary to moderately active, no regular exercise programme, no orthopaedic abnormality of the right arm"
preparation = "not applicable"
method_class = ["in vivo imaging", "in vivo dynamometry"]
method_detail = "supine in 1.5 T MRI (GE Signa), PD FRFSE, 10 mm slices; elbow 80 deg, forearm neutral, custom torque meter; rest then 30 % MVC held about 20 s; elbow flexors outlined together; six sites 0-5 cm distal to 60 % of acromion-lateral epicondyle length"
basis = "Methods (J-STAGE PDF)"

[gennisson2010]
source = "gennisson2010"
tables = ["f_multi_transverse_deformation_r14b"]
provenance = "primary"
read = "full"
n_subjects = 5
n_specimens = 5
subject_type = ["living"]
age_y = "not reported"
height_m = "not reported"
body_mass_kg = "not reported"
bmi = "not reported"
body_fat_percent = "not reported"
sex = "not reported"
side = "not reported"
dominance = "not reported"
condition = "healthy volunteers"
preparation = "not applicable"
method_class = ["in vivo imaging", "in vivo dynamometry"]
method_detail = "supersonic shear imaging (Aixplorer-type ultrafast scanner, 5 MHz linear probe); elbow 90 deg, forearm prone strapped to a dynamometer; loads 0-5 kg; probe along and across fibres; Voigt-model dispersion fit; Table 1 values are volunteer 1"
basis = "Materials and methods (author-posted PDF, Institut Langevin)"

[wakeling2020]
source = "wakeling2020"
tables = ["f_multi_transverse_deformation_r14b"]
provenance = "primary"
read = "full"
n_subjects = 4
n_specimens = 4
subject_type = ["living", "computational"]
age_y = { mean = 29, sd = 4, min = "not reported", max = "not reported" }
height_m = "not reported"
body_mass_kg = "not reported"
bmi = "not reported"
body_fat_percent = "not reported"
sex = { male = 0, female = 4, unit = "subjects" }
side = "right"
dominance = "not reported"
condition = "no recent musculoskeletal disease or injury"
preparation = "not applicable"
method_class = ["in vivo imaging", "finite element model"]
method_detail = "3 T mDixon MRI and DTI at rest, 10 % and 20 % plantarflexion torque, supine, knee slightly flexed; FE (deal.II) of MG with DTI fibre field and 1-2 mm aponeuroses"
basis = "Methods (Europe PMC XML, PMC7487973)"
```

Records for `azizi2008`, `azizi2017`, `hodgson2012`, `englund2011`, `kinugasa2012`, `walter2026`, `sleboda2020`, `randhawa2018`, `dick2017` would follow the same form. Abstract-only fields would read "not reported in abstract".

## 9. Book, labs and Lean

### Proposed book sections

| Title | Principle taught | Prerequisites already in the book |
|---|---|---|
| "Where the volume goes" | An incompressible fibre that shortens by s must grow its cross-section by 1/(1 − s); *where* that area goes (thickness, width, along the sheet) decides pennation and gearing. Planar relation sin α = t/L; the table of section 6.1 | pennation and PCSA; incompressibility (mean dilatation); the fibre law |
| "Sheets that steer" | Aponeuroses are 100–500× stiffer along than across, widen when active, and must bow for the muscle to thicken; why a thick stiff layer (the 8 mm slab) locks shape. Bending stiffness E h³/12 | R12b's membrane material; the tendon chapter |
| "Measured shape is posture-dependent" | Relaxed muscle sags under gravity; contraction rounds it; what Akagi's "narrowing" does and does not mean for a single muscle | tissue weight (P5); data appendix conventions |
| "Gearing" | Muscle velocity / fibre velocity varies with load (Azizi 2008); cuts, tubes and cuffs show it is set by what resists bulging | force–velocity; pennation |

### Proposed labs

1. **Planar pennate panel.** Sliders: α₀, s, thickness ratio r, width ratio w (with volume conserved, r = 1/(w a), where a is the aponeurosis length ratio). Shows α′ and the 22–30° band, and the Akagi and model points. Closed form; trivial in WASM.
2. **Block with a sheet.** A 3-D pennate block (about 10 × 10 × 30 hexes, about 3,000 unknowns) with a superficial sheet whose thickness (0.5 mm membrane to 16 mm slab) and transverse modulus the reader changes. A cross-fibre reinforcement toggle and orientation are optional. Readouts: Δα, thickness, width, force. Newton per activation step; about 1–3 MB; interactive at a few steps per second in WASM *(judgement)*. This is also the fitting rig for rank 4.

### Proposed Lean statements

- **Provable.** For t > 0 and 0 < L, sin α = t/L. Under shortening s ∈ [0, 1) and thickness ratio r > 0: sin α′ = r sin α / (1 − s).
  - α′ is increasing in r and s.
  - Lemma (interval arithmetic): with α = 9°, s ≤ 0.3 and r ≤ 1.39, α′ < 18.2°. So a planar muscle with the group's measured thickening cannot reach 22°.
- **Provable.** For an incompressible prism (volume = A·t·w), t′/t = 1/((A′/A)(w′/w)). Thickening requires the aponeurosis to shorten or the width to fall (or volume to move along the muscle).
- **Provable.** Bending stiffness per unit width scales as E h³/12; at fixed axial stiffness E h it scales as h².
- **Test, not proof.** That the thin aponeurosis raises brachialis pennation and thickness; that the biceps' thickness/width ratio reaches about 4; the fitted value of any derived cross-fibre reinforcement.

## Sources

| Proposed registry id | Citation | URL / DOI | Licence | Read depth |
|---|---|---|---|---|
| `akagi2011` (registered; upgrade) | Akagi R, Iwanuma S, Fukuoka M, Kanehisa H, Fukunaga T, Kawakami Y (2011). Methodological issues related to thickness-based muscle size evaluation. Journal of Physiological Anthropology 30(4):169–174 | 10.2114/jpa2.30.169; https://www.jstage.jst.go.jp/article/jpa2/30/4/30_4_169/_pdf | free on J-STAGE; licence not checked | **full** (was abstract) |
| `gennisson2010` (new) | Gennisson JL, Deffieux T, Macé E, Montaldo G, Fink M, Tanter M (2010). Viscoelastic and anisotropic mechanical properties of in vivo muscle tissue assessed by supersonic shear imaging. Ultrasound in Medicine and Biology 36(5):789–801 | 10.1016/j.ultrasmedbio.2010.02.013; author copy https://www.institut-langevin.espci.fr/IMG/pdf/2010_viscoelastic_and_anisotropic_mechanical_properties_of_in_vivo_muscle_tissue_assessed_by_supersonic_shear_imaging.pdf | author-posted | full |
| `wakeling2020` (new) | Wakeling JM, Ross SA, Ryan DS, Bolsterlee B, Konno R, Domínguez S, Nigam N (2020). The energy of muscle contraction. I. Tissue force and deformation during fixed-end contractions. Frontiers in Physiology 11:813 | 10.3389/fphys.2020.00813; PMC7487973 | CC BY | full (Europe PMC XML) |
| `azizi2008` (new) | Azizi E, Brainerd EL, Roberts TJ (2008). Variable gearing in pennate muscles. PNAS (volume and pages not checked) | 10.1073/pnas.0709212105; PMC2234215 | PNAS free | full (PMC HTML, through a summarising fetch; numbers mostly in figures) |
| `azizi2017` (new) | Azizi E, Deslauriers AR, Holt NC, Eaton CE (2017). Resistance to radial expansion limits muscle strain and work. Biomechanics and Modeling in Mechanobiology (volume and pages not checked) | 10.1007/s10237-017-0909-3; PMC5889119 | author manuscript | full (PMC HTML, summarising fetch) |
| `hodgson2012` (new) | Hodgson JA, Chi SW, Yang JP, Chen JS, Edgerton VR, Sinha S (2012). Finite element modeling of passive material influence on the deformation and force output of skeletal muscle. J Mech Behav Biomed Mater (volume and pages not checked) | 10.1016/j.jmbbm.2012.01.010; PMC4075494 | author manuscript | full (first 100k characters via summarising fetch; rotation numbers in figures) |
| `chi2010` (new) | Chi SW, Hodgson J, Chen JS, Edgerton VR, Shin DD, Roiz RA, Sinha S (2010). Finite element modeling reveals complex strain mechanics in the aponeuroses of contracting skeletal muscle. J Biomech (volume and pages not checked) | 10.1016/j.jbiomech.2010.01.005; PMC2857665 | author manuscript | abstract |
| `englund2011` (new) | Englund EK, Elder CP, Xu Q, Ding Z, Damon BM (2011). Combined diffusion and strain tensor MRI reveals a heterogeneous, planar pattern of strain development during isometric muscle contraction. Am J Physiol Regul Integr Comp Physiol (volume and pages not checked) | 10.1152/ajpregu.00474.2010; PMC3094039 | author manuscript | abstract |
| `kinugasa2012` (new) | Kinugasa R, Hodgson JA, Edgerton VR, Sinha S (2012). Asymmetric deformation of contracting human gastrocnemius muscle. J Appl Physiol (volume and pages not checked) | 10.1152/japplphysiol.00666.2011; PMC3289422 | author manuscript | abstract |
| `randhawa2018` (new) | Randhawa A, Wakeling JM (2018). Transverse anisotropy in the deformation of the muscle during dynamic contractions. J Exp Biol 221(15):jeb175794 | 10.1242/jeb.175794 | not stated | abstract |
| `randhawa2015` (new) | Randhawa A, Wakeling JM (2015). Multidimensional models for predicting muscle structure and fascicle pennation. J Theor Biol (volume and pages not checked) | 10.1016/j.jtbi.2015.06.001 | closed | abstract |
| `randhawa2013` (new) | Randhawa A, Jackman ME, Wakeling JM (2013). Muscle gearing during isotonic and isokinetic movements in the ankle plantarflexors. Eur J Appl Physiol (volume and pages not checked) | 10.1007/s00421-012-2448-z | closed | abstract |
| `dick2017` (new) | Dick TJM, Wakeling JM (2017). Shifting gears: dynamic muscle shape changes and force-velocity behavior in the medial gastrocnemius. J Appl Physiol (volume and pages not checked) | 10.1152/japplphysiol.01050.2016; PMC5814684 | author manuscript | abstract |
| `sleboda2020` (new) | Sleboda DA, Roberts TJ (2020). Internal fluid pressure influences muscle contractile force. PNAS (volume and pages not checked) | 10.1073/pnas.1914433117; PMC6983394 | PNAS | abstract |
| `raiteri2018` (new) | Raiteri BJ, Cresswell AG, Lichtwark GA (2018). Muscle-tendon length and force affect human tibialis anterior central aponeurosis stiffness in vivo. PNAS (volume and pages not checked) | 10.1073/pnas.1712697115; PMC5889624 | PNAS | abstract |
| `walter2026` (new) | Walter F, Leichsenring K, Siebert T, Böl M (2026). Aponeurosis shape change as an indirect indicator for the force transmission mechanics in pennate muscles — a pilot study. J Mech Behav Biomed Mater 107514 | 10.1016/j.jmbbm.2026.107514 | closed | abstract |
| `kohn2021` (new) | Kohn S, Leichsenring K, Kuravi R, Ehret AE, Böl M (2021). Direct measurement of the direction-dependent mechanical behaviour of skeletal muscle extracellular matrix. Acta Biomater (volume and pages not checked) | 10.1016/j.actbio.2020.12.050 | closed | abstract |
| `bol2022tca` (new) | Böl M, Kohn S, Leichsenring K, Morales-Orcajo E, Ehret AE (2022). On multiscale tension-compression asymmetry in skeletal muscle. Acta Biomater (volume and pages not checked) | 10.1016/j.actbio.2022.03.034 | closed | abstract |
| `sharafi2010` (new) | Sharafi B, Blemker SS (2010). A micromechanical model of skeletal muscle to explore the effects of fiber and fascicle geometry. J Biomech (volume and pages not checked) | 10.1016/j.jbiomech.2010.07.020; PMC2993247 | author manuscript | abstract |
| `nordez2010` (new; `nordez2009` is a different paper) | Nordez A, Hug F (2010). Muscle shear elastic modulus measured using supersonic shear imaging is highly related to muscle activity level. J Appl Physiol (volume and pages not checked) | 10.1152/japplphysiol.01323.2009 | closed | abstract |
| `sueltz2025` (new) | Sueltz G, Athithan V, Hallock LA (2025). Differentiating ultrasound-measured active and passive muscle deformation via statistical shape modeling. IEEE/RAS-EMBS ICORR (abstract) | https://hrelab.mech.utah.edu/publication/2025-icorr-sueltz-abstract/ | not stated | abstract (lab page) |
| `herbert1995`, `hodges2003`, `rudroff2008`, `shi2008`, `zhong2008`, `pappas2002`, `hallock2018`, `openarm_simtk`, `kobayashi2026`, `akagi2012`, `akagi2014`, `akagi2015`, `azizi2009biax`, `eng2018`, `raiteri2016`, `shan2019`, `grega2020`, `hulm2024`, `eby2015`, `blemker2005`, `knaus2022`, `rehorn-blemker-2010`, `ryan2020`, `siebert2018`, `stutzig2019`, `gillies2011`, `purslow2020`, `thom2017` (R13a proposal), `pallareslopez2026` | registry | registry | registry | registry depth |

Seen and not used: `pallareslopez2026` (registered; transverse brachialis–triceps ultrasound with tracked points during reaching, 36 subjects). It is a possible source of brachialis cross-section area change in motion. It was not analysed this round.

## Access needed

| Citation | DOI / URL | What it would give | Who to ask |
|---|---|---|---|
| Hodges PW, Pengel LHM, Herbert RD, Gandevia SC (2003). Muscle & Nerve 27(6):682–692 | 10.1002/mus.10375 | Brachialis and biceps thickness, pennation and fascicle length at 0–100 % MVC in the same subjects: the data that would close the planar gap of section 6.1 | library (Wiley); or R. Herbert (NeuRA) |
| Akagi R et al. (2015). J Strength Cond Res 29(6):1741–1747 | 10.1519/jsc.0000000000000793 | Elbow flexor CSA at 8 sites, rest and 10–80 % MVC: the saturation curve of shape change | library (LWW); or R. Akagi (Shibaura) |
| Akagi R et al. (2014). J Appl Biomech 30(1):134–139 | 10.1123/jab.2012-0145 | Thickness at 7 sites, rest vs 60 % MVC, 80° | library (Human Kinetics) |
| Rudroff T et al. (2008) (`rudroff2008`) | registry | Brachialis thickness and pennation by elbow angle and time | library |
| Randhawa & Wakeling (2018). J Exp Biol 221:jeb175794 | 10.1242/jeb.175794 | Two-plane fascicle cross-section strains (magnitudes) | JEB articles are often free after 6 months; try the publisher page, or Randhawa's SFU thesis (summit.sfu.ca, author-posted) |
| Kinugasa et al. (2012); Englund et al. (2011) | PMC3289422; PMC3094039 | Full numbers (author manuscripts on PMC; our XML fetch failed with HTTP 500) | retry via PMC HTML; no request needed |
| Herbert & Gandevia (1995) | PMC1157912 | Thickness values and the pennation definition. The registry read it in full, but its thickness numbers were not recorded; the PMC PDF is behind a bot check for our tools | owner's browser download |
