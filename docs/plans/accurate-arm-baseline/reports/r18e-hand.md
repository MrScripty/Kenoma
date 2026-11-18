# R18e: the hand — intrinsic muscles, finger and thumb joints, the extensor mechanism, the pulleys, the palm, open hand models, and a staged path from the rigid hand

Collected on 2026-11-18 by one delegated literature task (research round R18e). It supplies the research for the hand, which the line model (`models/arm/arm.json`) carries as one rigid body below the wrist, with the extrinsic finger tendons ending on it. It extends `r14k-remaining-muscles.md` (R14k: the extrinsic finger and thumb muscles, their atlas surfaces and the architecture leads), `r14h-skin.md` (R14h: skin of the arm), `r14e-bursae.md` (R14e: synovial friction, including tendon–pulley friction) and `r10a-connective-tissue.md` (R10a: retinacula, flexor retinaculum). A value they hold is cited by registry id or report, not copied again.

No code, spec, register, book, plan, issue, ledger or registry file was changed, and no cargo was run. Every "computed here" or **derived** number comes from one of two scripts in `tools/research/r18e/` (`python3 -I`, standard library; see its README):

- `r18e_atlas_hand.py`: 81 of 81 values match;
- `r18e_arithmetic.py`: 59 of 59 values match.

**Labels**, as in R10a and R17:

- `full`: the methods and the passages the numbers come from were read.
- `abstract`: only the indexed abstract was read. Its numbers are leads, not model inputs.
- `secondary`: the number was read in another paper's table, named beside it. The primary is listed under Access needed.
- "Computed here": this report's arithmetic, in the scripts above.
- **Derived**: a value no source gives, obtained from sourced values plus a stated assumption.
- **(judgement)**: a reading of the evidence that no single source states.

How sources were read: PMC articles through the PMC OAI full-text service, Europe PMC records for abstracts, the TU Delft, KU Leuven and Valero-Cuevas lab repositories for author or publisher PDFs (read in a scratch folder, not in the repository). No shadow library was used.

## Summary

Terms first, in one line each:

- **Intrinsic muscle:** a muscle that starts and ends inside the hand (thenar, hypothenar, interossei, lumbricals, adductor pollicis). **Extrinsic:** starts in the forearm and sends a tendon into the hand.
- **PCSA (physiological cross-sectional area):** muscle volume divided by its optimal fibre length; peak force is PCSA times a specific tension (the project uses 50.8 N/cm², `saul2015`).
- **Moment arm:** the perpendicular distance from a joint's axis to a tendon's line; tendon excursion is moment arm times joint rotation.
- **Extensor mechanism (extensor hood):** the sheet of tendon on the back of each finger into which the long extensor, the interossei and the lumbrical all insert, and which splits into a central slip (to the middle phalanx) and a terminal tendon (to the end phalanx).
- **Pulley:** a fibrous band (annular A1–A5, cruciform C1–C3) that holds a flexor tendon against the bone. **Bowstringing:** the tendon lifting away from the bone when a pulley is cut or fails, which lengthens its moment arm and shortens its excursion per degree.
- **Volar plate:** the thick fibrocartilage on the palm side of the MCP and PIP joint capsules that stops hyperextension.
- **Capstan friction:** the tension lost by a cord sliding over a curved surface, T₂ = T₁ e^(μθ).

1. **Architecture of the intrinsic muscles is known from three cadaver sets of very different size.**
   - **Jacobson 1992** (`jacobson1992`, 9 hands per muscle by its abstract's count of 180 muscles in 20 muscles): only the interossei and lumbricals were read, through Wang 2014's reprint of the table (`wang2014-lumbrical`, secondary). Example rows: first dorsal interosseus 4.67 ± 1.17 g, fibre 31.7 mm, PCSA 1.50 cm²; lumbrical 1 0.57 g, fibre 55.4 mm (0.85 of the muscle's length), PCSA 0.11 cm². The thenar and hypothenar rows were not found in an open copy.
   - **Mirakhorlo 2016** (`mirakhorlo2016`, full, CC BY 4.0; one woman aged 87): every intrinsic muscle, with origin, insertion, fibre length, tendon length, pennation, mass and PCSA. Its PCSA follows from its own formula to within 0.6 mm² (computed here). R14k transcribed its forearm rows; this report adds the intrinsic rows (section 1.1, CSV in section 8).
   - **Kerkhof 2017** (`kerkhof2017`, full in the thesis-chapter version; one man aged 60): 7 T MRI and CT with dissection; its MRI volumes are usable, but its Table 1 is garbled in the deposited copy, and its printed percentage differences do not follow from its own volumes (computed here).
   - **Thenar PCSA** as used in the Valero-Cuevas thumb model (`valerocuevas2003`, full; drawn from Lieber 1992, Jacobson 1992 and Brand 1981): adductor 4.00 ± 0.80, opponens 1.02 ± 0.35, abductor pollicis brevis 0.68 ± 0.58, flexor pollicis brevis 0.66 ± 0.20 cm² (secondary).
   - **Recommendation:** use Jacobson's PCSA and fibre lengths where read (interossei, lumbricals), Valero-Cuevas's thenar PCSA, and Mirakhorlo's for the hypothenar muscles, with Mirakhorlo's single donor as the attachment and fibre-length source for all. Peak force at 50.8 N/cm²: first dorsal interosseus 76 N, all interossei 341 N, all four lumbricals 17 N, adductor pollicis 203 N (computed here).
2. **The atlas's intrinsic muscle surfaces are far too small to set force from volume.** BodyParts3D 4.0 has twelve intrinsic surfaces (the interossei and lumbricals each as one merged file). They enclose 20.5 cm³ in all (computed here). Against cadaver masses the dorsal interossei are 0.38 of Jacobson's and 0.37 of Mirakhorlo's, the palmar interossei 0.22, the hypothenar muscles 0.45–0.52 and adductor pollicis 0.69; only the lumbricals (1.57) and flexor pollicis brevis (1.27) are larger. So the R14k rule (peak force from atlas volume / fibre length) **must not be used in the hand**; use cadaver PCSA. The atlas bones are usable for lengths (index proximal phalanx 41.4 mm, middle 25.9, distal 19.3, largest extent, computed here) but enclose 0.61 of Kerkhof's CT volume for the third metacarpal.
3. **Moment arms.** Index MCP flexion (`lee2015-finger`, full, CC BY, derived from `an1979` attachments, mean over 0–90°): FDS 12.4, FDP 11.5, dorsal (radial) interosseus 6.6, lumbrical 3.5, palmar (ulnar) interosseus 2.0 mm; extensor −7.4 mm. Thumb (`smutz1998` through `valerocuevas2003` Table 1, secondary; 7 cadaver hands): adductor pollicis CMC flexion 32.0 ± 10.6 mm in key pinch, the largest of any thumb muscle. Intrinsics give 8, 13 and 28 % of the MCP flexion moment potential of the middle, ring and little fingers (`koh2006b`, abstract, 11 hands).
4. **Joints.** Thumb CMC moves about two fixed axes that are neither perpendicular nor intersecting (`hollister1992`, abstract, 7 hands); thumb MCP likewise has two fixed, non-perpendicular axes and the IP one axis oblique to the phalanx (`hollister1995`, abstract). Functional finger range: MCP 19–71°, PIP 23–87°, DIP 10–64° (`bain2015`, abstract, 10 volunteers). The passive moment at the index MCP comes mostly from the capsule and ligaments, not the muscles (`kuo2012`, abstract, 10 subjects), but at the extremes the extrinsic tendons dominate unless the wrist slackens them (94 % extrinsic near MCP extension with the wrist extended 60°, 14 % with it flexed 60°; `knutson2000`, abstract, 8 subjects). Ligament tensile data for the finger joints were not found in open text (section 2.3).
5. **The extensor mechanism is a tendon network whose output depends on posture and on the mix of input tensions.**
   - With 11.8 N in the index long extensor, 72 % reaches the central and terminal slips with the finger straight, 28 % with PIP 45° and DIP 30° (computed here from `lee2008-extensor`, full, 5 hands); the rest leaks into the surrounding tissue. Terminal:central stays near 1.7:1 (0.63 of the total to the terminal slip).
   - The proportion of tension reaching the central and terminal slips reverses as the input mix of interossei to extensor changes at a constant 40 N total (`valerocuevas2007`, full, 2 middle fingers): the network acts like a switch. A fixed-geometry network of tendons cannot do this; the switching comes from the network's deformation (computed and stated in the paper; section 3.2 states the linear-statics argument).
   - Hood tissue: clamp tangent modulus 53 MPa over the MCP to 101 MPa at the central slip; ultimate strain 28–39 %; ultimate load 96 N proximal to the MCP down to 37 N at the terminal slip (`qian2014`, full, 19 hoods).
   - Including the network cuts the computed intrinsic muscle forces by 22–61 % in pressing, mainly in flexed postures, and changes joint contact force by under ±9 % at the PIP and DIP (`hu2014`, full, CC BY, 6 men).
6. **Pulleys.** Native A2 fails at 375 ± 70 N in the crimp posture (`halat2025`, full, CC BY, 9 fingers) against 407 N (Lin 1990, as quoted there). The in vivo A2 load reaches 116 N, about three times the fingertip force (`schweizer2001`, abstract). Cutting A2 raises the tendon-to-bone distance from 0.95 to 3.66 mm (medians; `iruretagoiena2023`, full, CC BY, 24 fingers). Losing A4 cost 85 % of work and excursion efficiency (`rispler1996`, abstract). Tendon–pulley friction is about 0.016 (canine, `uchiyama2008` via R14e); the human coefficient of `uchiyama1995` is still unread.
7. **Palm.** The palmar aponeurosis is thickest and stiffest near the capitate and thins towards the creases, with a Boltzmann-like fall along each longitudinal band (`xu2022-pa`, abstract, 14 subjects, shear-wave elastography). Cutting the palmar aponeurosis pulley alone changes nothing measurable; with A1 and A2 it adds bowstringing at the MCP (`phillips1996`, abstract). The fingertip pulp is compliant below 1 N and stiffens steeply above (`serina1997`, abstract, 20 subjects). Few quantitative palm-skin numbers were found in open text (section 5.2).
8. **Open hand models.**
   - **ARMS hand and wrist model** (`mcfarland2023`, full; 23 DOF, 43 muscles, intrinsics as lines to the proximal phalanx, no extensor mechanism): SimTK, "Custom Use Agreement" with no licence text on the page. Simulated maximal grip 436.4 ± 6.9 N against 402.1 ± 131.4 N measured; middle finger 42.2 % of the force.
   - **2nd-Hand** (`lee2015-finger`; finger attachments with the extensor bands as separate paths): SimTK, "MIT Use Agreement".
   - **MoBL-ARMS** (`holzbaur2005`): SimTK, "Creative Commons ANC Use Agreement" (non-commercial).
   - **MyoHand** (`myo-sim`; 23 DOF, 39 muscles; MuJoCo; derived from MoBL-ARMS and 2nd-Hand): **Apache 2.0** for the repository, but it is derived from a non-commercial source **(judgement: the upstream terms should be checked before we take numbers from it rather than from the papers)**.
   - **MANO** (hand surface model): non-commercial research licence, no redistribution. Not usable.
9. **What the arm needs to hold a weight.** The extrinsic finger flexors carry the held load into the forearm. For 2–10 kg they need 29–382 N, which gives them a wrist flexion moment of 0.41–5.35 N·m that the wrist extensors must balance (**derived**, tension-to-load ratio 1.5–3.9; section 7.3). Measured in vivo: 2.4 N in FDP and 1.5 N in FDS per newton at the fingertip (`kursa2005`, abstract, 15 patients); up to 118 N in a flexor tendon in tip pinch (`schuind1992`, abstract). Grip strength: men's peak median 51 kg (500 N), women's 31 kg (304 N) (`dodds2014`, abstract, 49 964 people).
   - **Recommendation (judgement):** stage H1 (section 7): keep the hand rigid, add one lumped "grasp" coordinate per hand that the extrinsic finger flexors close and the extensors open, with a handle contact, so that a held weight loads FDS, FDP and FPL and through them the wrist and elbow. Full digits (H2), the extensor network (H3), pulleys with friction (H4) and solid intrinsics, palm and skin (H5) come later and are not needed for the arm to hold weights.

## 1. The intrinsic muscles

### 1.1 Architecture

**Mirakhorlo 2016, Table 2, intrinsic rows** (`mirakhorlo2016`, full; one fresh-frozen right arm, woman, 87 y; muscles fixed in 4 % formalin after dissection; fibre and tendon length by calliper; sarcomere length by laser diffraction at three points per fibre; fibre length normalised to 2.7 µm; pennation recorded only above 10°; PCSA = mass / (1.0567 g/cm³ × optimum fibre length)). Values as printed; "MC" metacarpal, "PP" proximal phalanx, "ExtWrap" the extensor web.

| Muscle | Origin | Insertion | Optimum fibre (mm) | Tendon (mm) | Pennation (°) | Mass (g) | PCSA (mm²) |
|---|---|---|---|---|---|---|---|
| Opponens pollicis | MC3 (model segment) | MC1 | 29.9 | 255 (as printed) | 0 | 3.7 | 117.1 |
| Adductor pollicis, oblique | MC3 | PP1 | 30.7 | 0 | 0 | 4.2 | 129.3 |
| Adductor pollicis, transverse | MC3 | PP1 | 40.8 | 24 | 24 | 2.3 | 53.3 |
| Flexor pollicis brevis, superficial | MC3 | PP1 | 49.6 | "14,8 7,1" (as printed) | 0 | 1.1 | 21.0 |
| Flexor pollicis brevis, deep | MC3 | PP1 | 23.0 | 12 | 0 | 0.4 | 16.5 |
| Abductor pollicis brevis | MC3 | PP1 | 49.7 | 24.5 | 0 | 2.3 | 43.8 |
| Lumbrical I | FDP2 | ExtWrap | 78.4 | — | — | 0.6 | 7.2 |
| Palmar interosseus II | MC2/MC3 | PP2 | 25.6 | 25 | 0 | 1.4 | 51.7 |
| Dorsal interosseus 1, MC1 head | MC1 | PP2 | 39.6 | 10.5 | 15 | 2.6 | 62.1 |
| Dorsal interosseus 1, MC2 head | MC2 | PP2 | 19.6 | 21.7 | 40 | 2.3 | 110.9 |
| Lumbrical II | FDP2/MC3 (as printed) | ExtWrap | 73.7 | 0 | 0 | 1.0 | 12.8 |
| Dorsal interosseus 2 | MC3/MC4 | PP3 | 19.9 | 41 | 15 | 2.6 | 123.5 |
| Dorsal interosseus 3 | MC2/MC3 (as printed) | PP3 | 16.9 | 36 | 25 | 2.0 | 112.2 |
| Lumbrical III | FDP IV | ExtWrap | 68.8 | 0 | 0 | 0.8 | 11.0 |
| Palmar interosseus III | MC4 | PP4 | 20.9 | 10 | 19 | 1.3 | 58.9 |
| Dorsal interosseus IV | MC4/MC5 | PP4 | 18.2 | 28 | 20 | 2.2 | 114.2 |
| Opponens digiti minimi | MC3 | MC5 | 16.7 | 36 | 0 | 2.3 | 130.2 |
| Abductor digiti minimi | MC3 | PP5 | 37.7 | 19.5 | 0 | 3.6 | 90.4 |
| Lumbrical V (fourth) | FDP V | PP5 | 61.1 | 0 | 0 | 0.5 | 7.7 |
| Palmar interosseus V | MC5 | PP5 | 17.6 | 24.5 | 0 | 1.2 | 64.6 |
| Flexor digiti minimi | MC3 | PP5 | 33.6 | 6 | 0 | 0.4 | 11.3 |

Notes on this specimen (`mirakhorlo2016`): palmaris brevis and the first palmar interosseus were absent; the "MC3" origin of the thenar and hypothenar muscles is the model segment that carries the carpus, not the third metacarpal itself **(judgement from the paper's segment scheme)**. Its PCSA follows from its formula for every intrinsic row checked (ten rows, within 0.6 mm², computed here).

**Jacobson 1992 through Wang 2014** (`jacobson1992`, primary not read; values from `wang2014-lumbrical` Table 1, secondary; an NIH author manuscript with no reuse licence, so numbers only). Means ± SD; Jacobson's abstract gives 180 muscles in 20 muscle types (9 per type), fresh cadaver hands **(n inferred from the abstract's totals)**.

| Muscle | Mass (g) | Muscle length (mm) | Fibre length (mm) | PCSA (cm²) | Fibre/muscle length |
|---|---|---|---|---|---|
| L1 | 0.57 ± 0.19 | 64.9 ± 10.0 | 55.4 ± 10.2 | 0.11 ± 0.03 | 0.85 ± 0.03 |
| L2 | 0.39 ± 0.22 | 61.2 ± 17.8 | 55.5 ± 17.7 | 0.08 ± 0.04 | 0.90 ± 0.05 |
| L3 | 0.37 ± 0.16 | 64.3 ± 8.9 | 56.2 ± 10.7 | 0.08 ± 0.04 | 0.87 ± 0.07 |
| L4 | 0.23 ± 0.11 | 53.8 ± 11.5 | 50.1 ± 8.4 | 0.06 ± 0.03 | 0.90 ± 0.05 |
| DI1 | 4.67 ± 1.17 | 61.9 ± 2.5 | 31.7 ± 2.8 | 1.50 ± 0.4 | 0.51 ± 0.05 |
| DI2 | 2.65 ± 1.01 | 62.8 ± 8.1 | 25.1 ± 6.3 | 1.34 ± 0.77 | 0.41 ± 0.13 |
| DI3 | 2.01 ± 0.66 | 54.9 ± 4.6 | 25.8 ± 3.4 | 0.95 ± 0.45 | 0.47 ± 0.07 |
| DI4 | 1.90 ± 0.62 | 50.1 ± 5.3 | 25.8 ± 3.4 | 0.91 ± 0.38 | 0.52 ± 0.11 |
| PI2 | 1.56 ± 0.22 | 55.1 ± 5.0 | 25.0 ± 5.0 | 0.75 ± 0.25 | 0.45 ± 0.08 |
| PI3 | 1.28 ± 0.28 | 48.2 ± 2.9 | 26.0 ± 4.3 | 0.65 ± 0.26 | 0.54 ± 0.08 |
| PI4 | 1.19 ± 0.33 | 45.3 ± 5.8 | 23.6 ± 2.6 | 0.61 ± 0.23 | 0.52 ± 0.10 |

- **Consistency check (computed here).** Mass / (1.056 g/cm³ × printed fibre length) gives 0.097 cm² for L1, 1.40 for DI1 and 0.59 for PI2; the printed PCSA is 1.13, 1.08 and 1.27 times that. So the printed fibre lengths are raw and the PCSA used fibre lengths normalised to an optimal sarcomere length that Wang's table does not reprint. Use the printed PCSA, not one recomputed from the printed fibre length.
- **Jacobson's abstract (read):** lumbricals have a very high fibre/muscle length ratio (designed for excursion); first dorsal interosseus and adductor pollicis have PCSA comparable to extrinsic muscles; the interossei have high PCSA and low fibre/muscle length ratios (designed for force).
- **Scale against the extrinsic flexors (computed here).** FDP's four slips in Holzbaur 2005 (in `reference/measurements`, at 45 N/cm²) have a PCSA of 6.53 cm²; lumbrical 1 is 0.072 of the index FDP slip (Wang states 1/10 to 1/20, secondary). The seven interossei together, 6.71 cm², match the whole of FDP.

**Thenar PCSA in the Valero-Cuevas thumb model** (`valerocuevas2003`, full, Table 1; values "from Lieber et al. 1992; Jacobson et al. 1992; Brand et al. 1981", secondary; specific tension used there 35.4 N/cm²): FPB 0.66 ± 0.20, ADD 4.00 ± 0.80, APB 0.68 ± 0.58, OPP 1.02 ± 0.35 cm² (and for the extrinsics FPL 2.08, EPB 0.47, EPL 0.98, APL 1.93). Bone lengths measured in its participants: thumb metacarpal 52.9 ± 9.0, proximal phalanx 40.3 ± 6.2, distal phalanx 30.7 ± 3.1 mm.

**Kerkhof 2017** (`kerkhof2017`, full in the KU Leuven thesis-chapter version of the J Anat paper; one un-embalmed left forearm and hand, man, 60 y; 7 T MRI at 0.38 mm, CT 0.625 mm; volumes by submersion; sarcomere length by confocal microscopy, normalised to 2.6 µm; data stated to be on MorphoSource, licence not stated):

- Table 3, MRI 3-D model vs submersion (mm³): abductor digiti minimi 8 979 / 10 000; adductor pollicis 15 745 / 17 000; flexor + abductor pollicis brevis 13 484 / 12 500; first interosseus 7 854 / 9 000; lumbricals 1–4 4 100 / 4 000; opponens pollicis 4 292 / 4 500.
- The printed "difference (%)" column (+10, +13, +10, +11, +1, +2) does not follow from these volumes: (submersion − MRI)/MRI is 11.4, 8.0, −7.3, 14.6, −2.4 and 4.8 % (computed here). Use the volumes, not the percentages.
- Its Table 1 (fibre length, mass, PCSA per muscle) is column-shifted in the deposited PDF's text and was not used. The J Anat version (`kerkhof2017`, DOI 10.1111/joa.12877) should be read for it (Access needed).
- Its adductor pollicis volume (15.7 cm³) is 2.6 times the 6.2 cm³ that Mirakhorlo's 6.5 g implies (computed here): a 60-year-old man against an 87-year-old woman. This spread is the subject variation the owner's data policy asks us to record, not average away.

**Composite (judgement).**

| Muscle | PCSA for the model (cm²) | Optimal fibre length (mm) | Source of each |
|---|---|---|---|
| Dorsal interossei 1–4 | 1.50, 1.34, 0.95, 0.91 | 31.7, 25.1, 25.8, 25.8 (raw; see check above) | `jacobson1992` (secondary) |
| Palmar interossei (index, ring, little) | 0.75, 0.65, 0.61 | 25.0, 26.0, 23.6 | `jacobson1992` (secondary) |
| Lumbricals 1–4 | 0.11, 0.08, 0.08, 0.06 | 55.4, 55.5, 56.2, 50.1 | `jacobson1992` (secondary) |
| Adductor pollicis | 4.00 ± 0.80 | 30.7 (oblique), 40.8 (transverse) | `valerocuevas2003` (secondary); `mirakhorlo2016` |
| Opponens pollicis | 1.02 ± 0.35 | 29.9 | same |
| Abductor pollicis brevis | 0.68 ± 0.58 | 49.7 | same |
| Flexor pollicis brevis | 0.66 ± 0.20 | 49.6 / 23.0 | same |
| Abductor digiti minimi | 0.904 | 37.7 | `mirakhorlo2016` |
| Opponens digiti minimi | 1.302 | 16.7 | `mirakhorlo2016` |
| Flexor digiti minimi | 0.113 | 33.6 | `mirakhorlo2016` |

The hypothenar rows rest on one 87-year-old donor and should be replaced by Jacobson's when its full text is read.

**Specific tension.** The ARMS model (`mcfarland2023`, full) computed the intrinsic finger muscles' peak force from PCSA at 50.8 N/cm², the value the project already uses (`saul2015`). The only in vivo intrinsic force read is adductor pollicis's F0 91.0 ± 1.9 N (`jones2006`, in the registry); that is a force at the thumb under ulnar-nerve stimulation, not a muscle force, so it cannot check the specific tension without the moment arms **(judgement)**.

### 1.2 The atlas surfaces

BodyParts3D 4.0 (`bodyparts3d-2009`, CC BY 4.0) has every intrinsic group, already committed under `models/atlas/bodyparts3d/original/release4.0_isa_obj99/` (selection group "intrinsic hand"). The interossei and lumbricals are each one merged file, so per-muscle surfaces need splitting. The deep head of flexor pollicis brevis (FJ1469) is labelled "Left" in the atlas but lies on the right; the manifest already notes this.

Computed here (`r18e_atlas_hand.py`), enclosed volume and mass at 1.0567 g/cm³, set against the cadaver masses:

| Surface | File | Volume (cm³) | Mass (g) | Atlas / cadaver mass |
|---|---|---|---|---|
| Abductor pollicis brevis | FJ1483 | 1.82 | 1.9 | 0.84 (Mirakhorlo) |
| Flexor pollicis brevis, superficial / deep | FJ1514 / FJ1469 | 0.96 / 0.85 | 1.0 / 0.9 | 1.27 (both heads, Mirakhorlo) |
| Opponens pollicis | FJ1501 | 2.02 | 2.1 | 0.58 (Mirakhorlo) |
| Adductor pollicis, oblique / transverse | FJ1481 / FJ1515 | 1.19 / 3.04 | 1.3 / 3.2 | 0.69 (both heads, Mirakhorlo) |
| Abductor digiti minimi | FJ1466 | 1.78 | 1.9 | 0.52 (Mirakhorlo) |
| Flexor digiti minimi brevis | FJ1470 | 0.65 | 0.7 | — |
| Opponens digiti minimi | FJ1482 | 0.98 | 1.0 | 0.45 (Mirakhorlo) |
| Lumbricals (all four) | FJ1510 | 2.31 | 2.4 | 1.57 (Jacobson, sum 1.56 g) |
| Dorsal interossei (all four) | FJ1509 | 4.07 | 4.3 | 0.38 (Jacobson, sum 11.23 g); 0.37 (Mirakhorlo, 11.7 g) |
| Palmar interossei (all) | FJ1511 | 0.85 | 0.9 | 0.22 (Jacobson, sum 4.03 g) |
| All twelve | | 20.5 | | |

- Against Kerkhof's MRI volumes the atlas surfaces are 0.20–0.56 (computed here).
- Each file's header volume agrees with the enclosed volume within 1 % (computed here), so the meshes are closed and the small volumes are the atlas's own shapes, not a reading error.
- **Reading (judgement).** The atlas draws the interossei as thin sheets between the metacarpals, and our 8 mm hex cells could not resolve them anyway (R14k found 23 of 35 forearm surfaces under two cells thick). For the line model, set force from cadaver PCSA. For a later solid model, inflate the atlas surfaces to cadaver volume inside the intermetacarpal spaces, or segment new ones from an open MRI set (none with a usable licence was found).

### 1.3 Moment arms

**Index finger MCP** (`lee2015-finger`, full, CC BY 4.0; Table 2; moment arms computed by the partial-velocity method from An 1979's measured attachments and checked against An 1983's 7 cadaver specimens; mean over the range, mm; flexion and abduction positive):

| | FDP | FDS | EDC | LU | RI (dorsal) | UI (palmar) |
|---|---|---|---|---|---|---|
| MCP flexion (0–90°) | 11.5 | 12.4 | −7.4 | 3.5 | 6.6 | 2.0 |
| RMS difference from An 1983 | 0.2 | 0.1 | 0.7 | 0.8 | 0.3 | 0.3 |
| MCP abduction (0–30°) | −2.8 | 2.2 | 2.5 | 4.3 | 4.1 | −6.8 |
| RMS difference | 0.8 | 3.4 | 2.6 | 1.5 | 3.1 | 2.0 |

- An 1983's measured SD is 2.5 mm for extrinsic and 1.7 mm for intrinsic abduction moment arms (as quoted by `lee2015-finger`). Moment arms of FDP, FDS and the intrinsics grow with flexion; those of the extensors fall.
- The middle, ring and little fingers have **no measured moment-arm curves** except FDS; Lee computed them from An 1979's attachments. Their ordering follows finger size (middle largest, little smallest).
- **Intrinsics' share of MCP flexion:** 8, 13 and 28 % of the moment potential in the middle, ring and little fingers at 0° (`koh2006b`, abstract; 11 fresh cadaver hands; tendon excursion; moment potential = moment arm × Brand's tension fraction). Buford's model put the interossei at about 22 % and the lumbricals at 2–3 % of index MCP flexion (`buford2005`, as quoted by `wang2014-lumbrical`, secondary).

**Thumb** (`smutz1998`, 7 fresh-frozen hands, excursion method; values as tabulated in `valerocuevas2003` Table 1, secondary; mm, mean ± SD in key pinch):

| Joint (positive) | FPB | ADD | APB | OPP | FPL | EPB | EPL | APL |
|---|---|---|---|---|---|---|---|---|
| CMC flexion | 13.50 ± 7.56 | 32.00 ± 10.56 | 3.93 ± 3.10 | 12.90 ± 3.87 | 14.30 ± 4.00 | 13.00 ± 2.47 | 8.07 ± 2.58 | 7.17 ± 3.44 |
| CMC abduction | 10.50 ± 6.83 | 18.80 ± 15.42 | 16.50 ± 6.93 | 4.80 ± 4.99 | 0.20 ± 4.90 | 3.20 ± 6.69 | 9.50 ± 7.13 | 10.50 ± 3.26 |
| MP flexion | 5.30 ± 1.59 | 4.90 ± 4.12 | 0.70 ± 2.90 | — | 10.90 ± 1.74 | 8.60 ± 0.69 | 9.30 ± 1.12 | — |
| MP abduction | 8.70 ± 3.31 | 5.00 ± 4.90 | 11.10 ± 4.44 | — | 0.10 ± 2.40 | 1.40 ± 0.90 | 4.40 ± 1.80 | — |
| IP flexion | — | — | — | — | 8.00 ± 1.52 | — | 5.20 ± 0.52 | — |

The signs of the extensors' moment arms are given in the table's legend as "(extension −)" per joint and are not reproduced here; take the sign from Smutz's abstract (EPL extends and adducts, EPB extends and mildly abducts, APL extends and abducts, APB mainly abducts, adductor flexes and adducts, opponens flexes and abducts).

### 1.4 Attachments

- **Interossei.** Dissection of 14 fresh cadaver hands (`eladoumikdachi2002a`, abstract): insertions go to bone (base of the proximal phalanx), to the extensor apparatus and to the volar plate ("assemblage nucleus", Zancolli). The palmar interossei, taught as inserting only into the extensor apparatus, also insert into bone and the volar plate; 38 % of palmar and 75 % of dorsal interossei had more than one head, with up to three heads each going to a different destination.
- **Lumbricals.** From the FDP tendons (variably, and sometimes bipennate) to three destinations: bone, volar plate and extensor apparatus (`eladoumikdachi2002b`, abstract, 56 lumbricals in 14 cadavers). The classic description (FDP tendon to the radial lateral band) is the common case, not the only one. Because its origin moves with FDP, a lumbrical shortens when FDP pulls and so slackens FDP's hold on the finger while tightening the extensor network **(judgement; the mechanism in `wang2014-lumbrical`)**.
- **Thenar and hypothenar.** From the flexor retinaculum and the trapezium, scaphoid (thenar) or hamate and pisiform (hypothenar), to the first or fifth metacarpal (opponens) or the base of the proximal phalanx and the sesamoids (abductors, short flexors) (`gray1918` level; the per-muscle segment assignments in Mirakhorlo's table above). Adductor pollicis from the capitate and third metacarpal (oblique head) and the third metacarpal shaft (transverse head) to the ulnar sesamoid and the base of the thumb's proximal phalanx, with a slip to the extensor apparatus whose projection angle onto EPL Valero-Cuevas set at 35° (`valerocuevas2003`, Table 1).

### 1.5 Do they matter for the arm?

- **For grip strength:** blocking the median and ulnar nerves at the wrist, which removes all intrinsics except the lumbricals' median half, cut grip by 49 % and key pinch by 85 % (`kozin1999`, abstract; 21 volunteers). After an ulnar block alone, grip fell 38 % and key pinch 77 %.
- **For the arm's motion:** the intrinsics cross no joint proximal to the carpus, so they put no moment on the wrist, elbow or shoulder. Their only path into the arm is through grip: they set how much of a held load the extrinsic flexors must carry **(judgement)**.
- **So:** for an arm that holds weights, the intrinsics can be lumped into the grasp (stage H1, section 7), and their 49 % share of grip strength is one bound on how much load a lumped grasp can hold before the extrinsics alone must carry it.

## 2. The finger and thumb joints

### 2.1 Axes and segment geometry

- **Thumb CMC (trapeziometacarpal).** Two fixed axes: flexion–extension in the trapezium and abduction–adduction in the first metacarpal. They are not perpendicular to each other or to the bones and do not intersect (`hollister1992`, abstract; 7 cadaver thumbs, mechanical axis finder). The ARMS and MoBL models use this two-axis description (`mcfarland2023`).
- **Thumb MCP and IP.** MCP: a fixed flexion–extension axis just distal and volar to the epicondyles, and an abduction–adduction axis through the proximal phalanx between the sesamoids, neither perpendicular to the phalanges. IP: one axis parallel to the flexion crease and oblique to the phalanx, which explains the ulnar deviation and pronation that come with IP flexion (`hollister1995`, abstract).
- **Thumb MCP shape matters.** In 28 cadaver thumbs, flat MCP joints flex as a hinge with the axis at 29 % of metacarpal height and 96 % of length; round joints at 40 % and 86 %. The ulnar collateral ligament's largest elongation is 111 % of its neutral length at 40° (flat) or 117 % at 60° (round, accessory portion) (`sircar2024`, abstract).
- **Finger MCP:** two DOF (flexion, ab/adduction); PIP and DIP: one each. ISB defines the coordinate frames (`wu-isb-upper-limb-2005`, in the registry). The ARMS model has 23 independent DOF: IP flexion for every digit, MCP flexion and ab/adduction for the fingers, MCP flexion for the thumb, two CMC DOF for the thumb, one coupled CMC flexion for the ring and little fingers, and two wrist DOF (`mcfarland2023`, full).
- **Segment lengths from the atlas** (computed here, largest vertex-to-vertex distance, which overstates the joint-to-joint length by the condyles): metacarpals 1–5: 47.9, 71.4, 68.8, 61.2, 56.8 mm; proximal phalanges thumb to little: 32.8, 41.4, 45.6, 42.5, 35.3; middle phalanges index to little: 25.9, 31.0, 30.5, 23.0; distal phalanges thumb to little: 25.1, 19.3, 18.8, 16.3, 16.3 mm. Total bone volume of the 27 hand bones 50.5 cm³ (carpals 10.9), against Kerkhof's CT of one third metacarpal (9 248 mm³), 0.61 (computed here). The atlas bones are coarse (110–418 vertices), so their joint surfaces will need a finer source for contact **(judgement)**.

### 2.2 Ranges of motion

| Quantity | Value | Subjects, method | Source (read) |
|---|---|---|---|
| Functional range (90 % of 20 Sollerman tasks) | MCP 19–71°, PIP 23–87°, DIP 10–64°; 48, 59 and 60 % of the active range | 10 volunteers, computerised electrogoniometer | `bain2015` (abstract) |
| Functional flexion postures | MCP 61°, PIP 60°, DIP 39°; thumb MCP 21°, IP 18° (32 % of the available flexion) | 11 activities of daily living, electrogoniometer | `hume1990` (abstract) |
| Lateral pinch posture used for simulation | CMC 15° extension, 20° adduction, MP 20° flexion, IP 40° flexion | model setting | `mcfarland2023` (full) |
| Key pinch posture measured | CMC flexion 30.0 ± 8.5°, MP flexion 17.0 ± 10.4°, IP flexion 23.0 ± 11.7° | participants of the thumb study | `valerocuevas2003` (full) |

Active anatomical ranges per finger joint (for joint limits) were **not obtained from an open primary source** this round; the CDC Joint Range of Motion data set (`cdc-normal-rom`) does not include the fingers. Hume 1990's table of active ranges is the lead (Access needed).

### 2.3 Collateral ligaments, volar plate and passive moments

- **Anatomy (judgement from the reviews read).** The MCP and PIP joints each have a proper collateral ligament (dorsal, to the base of the next phalanx) and an accessory collateral (palmar, to the volar plate), and a volar plate that stops hyperextension. At the MCP the condyle is eccentric (cam-shaped), so the proper collateral tightens in flexion; this is why the MCP is splinted flexed. At the PIP the collateral origins lie near the axis, so their length changes little (`irismetova2026`, abstract, a narrative review of 21 cadaver and imaging studies).
- **Thumb CMC ligaments.** Sixteen were identified in cadavers; the dorsoradial and deep anterior oblique ("beak") ligaments stabilise the joint, the beak acting as a pivot for pronation in palmar abduction (`bettinger1999`, abstract).
- **Tensile properties.** No open measurement of finger collateral or volar plate stiffness was found. Thumb UCL repair studies (`dar2023`, abstract; 15 cadavers) measured native stiffness and load to failure but give no numbers in the abstract. **Unknown; Access needed.**
- **Passive joint moment, measured, which is what a joint model needs first.**
  - The capsule–ligament complex, not the muscle–tendon units, gives most of the passive stiffness at the index MCP (MTUs under 50 % of the passive work in all 10 subjects; intrinsics negligible). Fitted with a double exponential (`kuo2012`, abstract).
  - Near the MCP's extension limit the extrinsic tissues give a median 94 % of the passive moment with the wrist extended 60° and 14 % with it flexed 60°; near the flexion limit 40 % and 88 % (`knutson2000`, abstract, 8 subjects, wrist in 7 positions).
  - ARMS implements passive moments as position-dependent torques for every flexion DOF; for the PIP and DIP of the middle, ring and little fingers no data existed, and they scaled the index finger's (`mcfarland2023`, full).
- **Reading (judgement).** Model the finger joints first as hinges (or a two-axis MCP) with passive moment curves from Kuo 2012 / Knutson 2000 and the extrinsic tendons' own passive force, not as ligament solids; the tenodesis effect (fingers close when the wrist extends) then falls out of the extrinsic tendons, which `mcfarland2023` reproduced.

## 3. The extensor mechanism and hood

### 3.1 Anatomy

The long extensor (and EIP or EDM) runs over the MCP, held centred by the sagittal bands, and spreads into the hood. The interossei and the lumbrical join from the sides as lateral bands. The central band continues as the central slip to the base of the middle phalanx; the lateral bands, with fibres from the central band, run either side of the PIP, are held dorsally by the triangular ligament, join as the conjoined lateral bands and end as the terminal tendon on the distal phalanx. Landsmeer's oblique retinacular ligament couples PIP and DIP extension (`qian2014`, `lee2008-extensor`, `hu2014` introductions, full). Winslow's rhombus is the idealised topology: four strings and two inputs on each side (`valerocuevas2007`, full).

Geometry: 7 cadaver fingers in 5 configurations by stereophotogrammetry; the bands change length little between postures but their spatial orientation varies considerably (`garciaelias1991a`, abstract).

### 3.2 Mechanics

**Tissue properties** (`qian2014`, full, Table 1; 19 extensor hoods, 9 index and 10 middle, fresh-frozen, age and sex not available; punched dog-bone samples 10 × 2 mm along the fibres, to failure at 0.5 mm/s; mean ± SD):

| Location | Clamp modulus (MPa) | Ultimate clamp strain (%) | Local modulus (MPa) | Linear stiffness (N/mm) | Ultimate load (N) | Thickness (mm) |
|---|---|---|---|---|---|---|
| A, proximal to MCP | 76.22 ± 24.53 | 39 ± 7 | 89.44 ± 54.50 | 55.47 ± 15.13 | 96.00 ± 29.66 | 2.23 ± 0.57 |
| B, over MCP | 53.16 ± 21.24 | 35 ± 11 | 81.99 ± 43.86 | 44.38 ± 14.83 | 77.96 ± 33.96 | 2.21 ± 0.54 |
| C, central band | 100.61 ± 50.82 | 33 ± 10 | 114.03 ± 61.34 | 45.84 ± 26.17 | 63.74 ± 33.69 | 1.38 ± 0.29 |
| D, central slip | 100.76 ± 46.77 | 28 ± 7 | 125.31 ± 62.06 | 39.72 ± 23.11 | 57.60 ± 40.61 | 1.20 ± 0.31 |
| E, terminal slip | 89.67 ± 48.29 | 28 ± 7 | 96.97 ± 51.29 | 29.71 ± 17.84 | 36.55 ± 25.23 | 1.07 ± 0.20 |
| F, sagittal band | 54.68 ± 14.13 | 30 ± 7 | 64.87 ± 29.30 | 20.62 ± 16.71 | 27.97 ± 26.27 | 1.19 ± 0.33 |
| G, lateral band | 105.38 ± 85.06 | 33 ± 10 | 157.02 ± 138.37 | 27.62 ± 15.89 | 53.32 ± 31.51 | 1.20 ± 0.39 |

- The modulus about doubles from over the MCP to the central slip (1.90×, computed here); the terminal slip's ultimate load is 0.38 of the proximal hood's (computed here). The moduli are about a tenth of the Achilles tendon's and a third of the knee collateral ligaments'; the ultimate strains are about twice theirs (`qian2014`).
- Whole-structure stiffness is higher: central band segments 275 N/mm and central-to-lateral fascicles 40 N/mm (`garciaelias1991b`, abstract, 7 fingers), six times Qian's strip value for the central band (computed here). Qian attributes this to their 2 mm strips against whole bands up to five times wider, and to tissue connections in the intact preparation.

**Force transmission** (`lee2008-extensor`, full; 5 fresh-frozen hands, 3 F and 2 M; index finger; 11.8 N on EDC or EIP, about 30 % of their capacity; slip forces solved from the fingertip force and moment; Table 3, N):

| PIP, DIP | EDC terminal slip, MCP 0 / 30 / 60° | EDC central slip, MCP 0 / 30 / 60° |
|---|---|---|
| 0°, 0° | 5.05 / 4.66 / 3.40 | 3.44 / 2.67 / 1.43 |
| 30°, 20° | 2.30 / 2.31 / 2.38 | 1.22 / 1.30 / 1.31 |
| 45°, 30° | 1.78 / 1.85 / 1.93 | 1.55 / 1.50 / 1.04 |

- Of the 11.8 N, 72 % reaches the two slips with the finger straight, 41 % with the MCP at 60° and the IP joints straight, 28 % with PIP 45° and DIP 30° (computed here). The rest is dissipated into the sagittal bands, the MCP capsule, the juncturae and connections to the phalanges, which become taut in IP flexion.
- Terminal : total is 0.63 ± 0.09 (0.59 in the straight posture, computed here), not the 0.5 of the 25:50:25 split often assumed; terminal : central stays about 1.7 : 1 across postures (`lee2008-extensor`).
- Passive flexion alone strains the hood 2–3 % (`lee2008-extensor`, as quoted by `qian2014`).

**The network as a switch** (`valerocuevas2007`, full; 2 fresh cadaver hands, middle finger at MCP 45°, PIP 45°, DIP 10°; inputs EE, DI2 and DI3 with a constant 40 N total and the interossei:extensor ratio swept from 0 to 12; output tensions measured at the proximal and terminal slips with buckle transducers):

- The ratio of proximal to terminal slip tension changes dramatically and **reverses** as the input ratio changes.
- A simulated Winslow's rhombus of elastic strings (1 GPa, radius 0.5 mm; bones as rods of 8 GPa; MCP, PIP, DIP at 45°, 45°, 10°; metacarpal, proximal, middle and distal lengths 40, 50, 31, 20 mm) shows the same qualitative reversal; simple tendon paths cannot.
- **Why (a theorem candidate, section 9):** with the network's geometry fixed and every string taut, its statics are linear, so each output tension is a fixed linear function of the inputs. As the input ratio sweeps at a fixed total, the output ratio is then a linear-fractional function of it, which is monotone wherever it is defined. A rise followed by a fall therefore needs the geometry to move (bands migrating over the joints) or the set of taut strings to change (a tension-only member going slack). Valero-Cuevas attributes the switching to the network's deformation. **(judgement on the precise statement; to be proved.)**

**Its effect on muscle and joint loads** (`hu2014`, full, CC BY 4.0; 6 men, 26 ± 1 y; maximal isometric index pressing in 4 postures with motion capture and a force plate; a statically determinate minimal model and a full model with the network):

- Joint contact forces are 7.7–9.8 times the fingertip load at the DIP and PIP and 10.5–17.0 times at the MCP.
- Muscle forces are 1.2–7.0 times the fingertip load.
- The network lowers the intrinsic muscle forces by 22–61 %, most in flexed postures; it changes DIP and PIP contact forces by under ±9 %.
- In ARMS, omitting the network left EDC as the only IP extensor, so EDC's activation exceeded EMG and the PIP and DIP reserve actuators had to supply flexion torque (`mcfarland2023`, full).

### 3.3 Does it matter for the arm?

Only for finger motion and finger-joint loads. It carries no load across the wrist except through EDC, EIP and EDM, which are already line muscles in `arm.json`. For holding a weight, the extensors' job is to balance the flexors at the wrist; the network's internal split does not change that **(judgement)**. Stage H3.

## 4. The flexor pulleys and sheaths

### 4.1 Anatomy and dimensions

- A synovial sheath with visceral and parietal layers runs from the metacarpal neck to the DIP. Over it lie the palmar aponeurosis pulley, five annular and three cruciform pulleys (61 cadaver fingers under the microscope; `doyle1988`, abstract). The A1 and the cruciform pulleys vary most.
- In 55 cadaver digits, Doyle's description held. Serial pulley sectioning showed two kinds of bowstringing: over the concave palmar surfaces of the proximal and middle phalanges, costing 15 % of motion for a fixed tendon excursion; and at the PIP, only after 30° of flexion because of the condyles' convexity (`lin1989`, abstract).
- A2 length: 17.1 ± 2.2, 15.8 ± 1.7 and 16.3 ± 2.5 mm in three groups of 9 index, middle and ring fingers (`halat2025`, full, CC BY).
- Thumb pulleys (A1, oblique, A2, variable annular) were not read this round.

### 4.2 Strength and stiffness

| Quantity | Value | Subjects, method | Source (read) |
|---|---|---|---|
| Native A2, load at failure, crimp posture, curvilinear loading of both flexors | 375 ± 70 N | 9 fingers, 3 hands | `halat2025` (full) |
| A2 maximum strength | 407 N | cadaver pulleys, custom loading device | `lin1990` (as quoted by `halat2025`, secondary) |
| Ranking | A2 strongest, A1 and A4 next; A3 equal in strength per length but weaker in absolute load; A4 least compliant; A2 and A4 stronger and stiffer than A1, A3, A5 | cadaver | `lin1990` (abstract) |
| Ranking (older) | A1 and A4 strongest, A2 weakest | 10 fresh cadaver specimens | `manske1977` (abstract) |
| In vivo A2 load | up to 116 N, about 3 × the fingertip force, crimp grip; bowstringing over A2's distal edge grew 0.6 mm (30 %) during a warm-up | 16 fingers, 4 climbers | `schweizer2001` (abstract) |

Native A2 strength is 3.2 times the highest in vivo A2 load measured (computed here). The two older studies disagree on the ranking; `halat2025` sides with `lin1990` by measurement.

### 4.3 Friction

- Canine FDP on A2: 0.016 ± 0.005 (range 0.008–0.023) (`uchiyama2008`, via R14e, partial).
- Human: `uchiyama1995` (registry, record) measured 9 index digits with the capstan model but its coefficient has not been read. **Access needed.**
- Synovium on glass 0.042 ± 0.024 (`gangi2024`, via R14e).
- **What it means (computed here; the 90° wrap is an assumption):** over a 90° wrap at μ = 0.016 the tension changes by e^(0.016·π/2) − 1 = 2.5 %, so pulley friction is negligible for force but sets the hysteresis in a slow flexion–extension cycle **(judgement)**.

### 4.4 Bowstringing and efficiency

- Cutting a single minor pulley (A1 or A5) does not change work or excursion efficiency; cutting A1, A3 and A5 together does. A2 + A3 + A4 together are near normal; losing A4 cost 85 % of work and excursion efficiency (`rispler1996`, abstract; cadaver hands, skin removed).
- Cutting the palmar aponeurosis pulley alone does nothing measurable; with A1 and A2 it adds bowstringing at the MCP (`phillips1996`, abstract).
- Tendon-to-bone distance at the base of the proximal phalanx (ultrasound, medians, IQR): intact 0.95 mm (0.77–1.33); 5 mm A2 cut 2.11; 10 mm 2.28; 15 mm 3.06; complete 3.66 mm (3.55–4.76) (`iruretagoiena2023`, full, CC BY; 30 in vitro fingers in 5 groups, 24 analysed). A complete cut gains 2.71 mm (computed here).
- A model of the A2 and A4 loads (`roloff2006`, abstract) finds the pulley's position relative to the PIP centre the most influential parameter.

### 4.5 Representation (judgement)

- **Line model:** pulleys as via points or short wrap cylinders fixed to the phalanges, so FDP and FDS keep their measured moment arms (Lee 2015's 11.5 and 12.4 mm at the index MCP). That is what ARMS and MoBL do.
- **Later:** a pulley as a tie with the measured stiffness and failure, so bowstringing (2.7 mm with A2 cut) and A2 rupture (375 N) become testable outcomes, and capstan friction μ ≈ 0.016 at each contact.

## 5. The palmar aponeurosis and the skin of the palm

### 5.1 Palmar aponeurosis

- **Anatomy.** A triangular sheet continuous with palmaris longus and the flexor retinaculum, with four longitudinal pretendinous bands, transverse fibres and vertical septa (Legueu–Juvara) to the deep transverse metacarpal ligament that wall off the flexor tendons and lumbricals (`bojsen1974`; record only: the 1974 J Anat scan in PMC could not be read as text this round).
- **Thickness and stiffness.** Thickness and shear-wave Young's modulus fall along each longitudinal band from a maximum at the capitate to a minimum at the palmar creases, following a Boltzmann-like curve (R² > 0.910 in every subject; ICC 0.974 and 0.985) (`xu2022-pa`, abstract; 14 subjects). The numbers themselves were not in the abstract. **Access needed.**
- **Pulley role.** See section 4.4 (`phillips1996`).
- **Tensile properties of normal palmar fascia:** not found in open text this round. Dupuytren's-disease studies measure the diseased cord, not normal fascia.

### 5.2 The skin and soft tissue of the palm

- **Fingertip pulp:** viscoelastic, rate-dependent, hysteretic; compliant below 1 N and stiffening rapidly at higher forces; dependent on loading angle; little effect of fingertip size, sex or age (`serina1997`, abstract; 20 subjects tapping at 0.25–3 Hz and 0°, 45°, 90°). The fingerpad's pressure distribution is close to an inverted paraboloid, exponential in displacement and relaxing over time, fitted by a viscoelastic sphere with a nonlinear modulus (`pawluk1999`, abstract, 0–2 N).
- **Contact parameters a hand model has used:** skin Young's modulus 12.3 MPa, Poisson's ratio 0.48, friction coefficient 0.29 against the dynamometer (`mcfarland2023` Table I, citing Tomlinson 2007, Li 2012 and Pawlaczyk 2013; secondary). The modulus is a dermis value, not that of the palm's composite of skin and fat pad **(judgement)**.
- **Thenar and hypothenar soft tissue** is thicker in men than in women even after adjusting for hand size (`sgardelis2025`, abstract; MRI of 78 adults). No numbers in the abstract.
- **Not found:** palm skin thickness, palm fat pad stiffness and friction of palm skin against a handle as a function of load and moisture. R14h's arm-skin constants do not transfer to glabrous skin, which has a far thicker epidermis and fibrous septa binding it to the aponeurosis **(judgement)**.

### 5.3 Do they matter for the arm?

The aponeurosis and the palm's skin set the contact patch and friction between hand and handle. For a horizontal dumbbell handle the load hangs on flexed fingers and friction matters little; for a vertical handle or a pinch the required grip force is W / (2μ) at least, so μ sets the flexor force directly **(judgement; the condition is a Lean candidate)**. Stage H1 needs one friction coefficient; H5 needs the rest.

## 6. Existing open hand models and their licences

| Model | What it represents | Data provenance | Licence (as stated) | Use for us |
|---|---|---|---|---|
| ARMS hand and wrist (`mcfarland2023`; SimTK `arms_hand_model`) | 22 rigid bodies, 23 DOF, 43 Hill-type muscles (intrinsics, extrinsics, wrist); intrinsics insert on the proximal phalanx and cross only the MCP; no extensor mechanism; passive moments for all flexion DOF; elastic-foundation contact for grip | Holzbaur 2005 kinematics plus measured kinematics of digits 3–5; intrinsic PCSA from Jacobson 1992 and Kerkhof; 50.8 N/cm² | "ARMS model and tutorial", tooltip "Custom Use Agreement"; no licence text on the page | read the paper (full, author manuscript in PMC, fair-use notice); ask the ARMS lab before taking files |
| 2nd-Hand (`lee2015-finger`; SimTK `hand_muscle`) | attachments of FDP, FDS, EDC, lumbrical, both interossei, and the extensor bands (terminal extensor, extensor slip, radial and ulnar bands) as separate paths for all four fingers | An 1979 attachments, An 1983 moment arms, fitted by optimisation | paper CC BY 4.0; model "2nd_Hand_Model", tooltip "MIT Use Agreement" | usable with attribution once the agreement text is read **(judgement)** |
| MoBL-ARMS (`holzbaur2005`; SimTK `upexdyn`) | upper limb with thumb and index finger | as published | "MoBL-ARMS Dynamic Upper Limb", tooltip "Creative Commons ANC Use Agreement" | numbers from the paper only (already the project's practice) |
| MyoHand / MyoArm (`myo-sim`) | MuJoCo; MyoHand 23 DOF, 39 muscles; MyoArm 38 DOF, 63 muscles, carpals, metacarpals, phalanges; contact geometries designed by hand | converted from MoBL-ARMS and 2nd-Hand, then adjusted | repository **Apache 2.0**; upstream non-commercial for MoBL | cross-check only until the upstream question is settled **(judgement)** |
| Mirakhorlo hand model (`mirakhorlo2016`, 2018 CMBBE model) | linked-segment hand and wrist in the Delft Shoulder and Elbow Model with extensor mechanism and all intrinsics | the one donor above | paper CC BY 4.0; model files not checked | the paper's tables are usable now |
| Kerkhof digital forearm and hand (`kerkhof2017`) | MRI and CT surfaces of bones, cartilage and muscles, DICOM and STL on MorphoSource | one donor | not stated on the deposited copy | check MorphoSource's terms (Access needed) |
| BodyParts3D 4.0 (`bodyparts3d-2009`) | all hand bones and intrinsic muscle surfaces (interossei and lumbricals merged); no pulleys, aponeurosis, hood or ligaments | TARO-based atlas | CC BY 4.0 | geometry now, with the volume caveat of section 1.2 |
| MANO (MPI) | hand surface shape model | scans | non-commercial research only, no redistribution | not usable |

Not checked this round: NIMBLE, the AnyBody hand, Goislard de Monsabert's hand model, Sobinov & Bensmaia's model and finite-element hands.

## 7. A staged path from the rigid hand, and the minimum for grip

### 7.1 Where the model is

`arm.json` has the hand as one body on two wrist coordinates (flexion, deviation), mass 0.3965 kg (`deleva1996`). FDS (two parts), FDP, FPL, ED, EDM, EI, EPL, EPB and APL end on it; their provenance note says the finger joints are not modelled. Acceptance A5 holds a 1 kg mass "in the hand" by attachment; the finger flexors carry none of it.

### 7.2 Does the hand matter mechanically for the arm?

- **The held load goes through the finger flexors.** Holding a mass, the hand does not hang the load on the wrist; the fingers do, and their muscles are in the forearm. FDS starts on the medial epicondyle, so it also crosses the elbow (R14k).
- **Size of the effect (derived, `r18e_arithmetic.py`):** take the extrinsic flexor tension per newton of held load k = 1.5 (load near the joints, a hook grip; assumption) to 3.9 (FDP 2.4 + FDS 1.5 per newton at the fingertip, `kursa2005`). With the flexors' wrist moment arm 0.014 m (Holzbaur 2005 Table 1 `ma_ave`: FDS 0.015–0.016, FDP 0.012–0.013 m; the paper does not say about which coordinate, and wrist flexion is inferred from the signs, `reference/measurements/b_holzbaur2005_average_moment_arm_definition.csv`; the line model's own FDS and FDP wrist moment arms should replace it when the stage is built):

| Held mass | Flexor tension, k = 1.5 | k = 3.9 | Wrist flexion moment, k = 1.5 | k = 3.9 |
|---|---|---|---|---|
| 2 kg | 29 N | 76 N | 0.41 N·m | 1.07 N·m |
| 10 kg | 147 N | 382 N | 2.06 N·m | 5.35 N·m |

- That wrist moment is of the same order as the weight's own moment about the wrist, and the wrist extensors must cancel it: the co-contraction that `goislard2012` (abstract) and ARMS both predict in power grip. So **without** the grasp, the model underestimates the forearm muscles' forces and the elbow and wrist joint loads whenever it holds something **(judgement)**.
- **Upper bound on the load:** grip strength (500 N men, 304 N women, peak medians) and the 49 % of it that needs the intrinsics (`kozin1999`).

### 7.3 Stages

| Stage | What is added | Representation | Data it needs (this report) | Validation targets |
|---|---|---|---|---|
| **H0** (now) | rigid hand, load welded to it | — | — | A5 as now |
| **H1** (minimum for grip) | one lumped grasp coordinate: the four fingers flex together on a handle; FDS and FDP (and FPL for the thumb) close it, ED, EI, EDM open it; a lumped intrinsic actuator with the summed interosseous PCSA (6.71 cm²) adds closing force; the handle held by contact with one friction coefficient | line muscles already in `arm.json` re-ended on a lumped finger body; a revolute grasp joint with a passive moment curve; contact (or a tie whose tension is the handle force) | flexor moment arms at MCP (11.5, 12.4 mm), wrist moment arms (Holzbaur), intrinsic PCSA, μ ≈ 0.3–0.5 (to be sourced) | grip strength 402.1 ± 131.4 N in the self-selected wrist posture (O'Driscoll 1992 via `mcfarland2023`, secondary); about 27 % (107.9 N) weaker with the wrist shifted into flexion (same); tenodesis (passive closing when the wrist extends); FDP:FDS ≈ 1.6 (`kursa2005`, computed here); finger shares 42/23/23/12 % (ARMS) |
| **H2** | four fingers with MCP (2 DOF), PIP, DIP; thumb CMC (2 non-orthogonal axes), MCP, IP; extrinsic tendons with pulleys as via points; intrinsics as lines to the proximal phalanx (ARMS style) | rigid bodies on the 19 atlas bones (carpus kept rigid, or 2 CMC DOF for digits 4–5); passive moments (Kuo, Knutson) | sections 1.1–1.3, 2.1–2.3; joint axes from Hollister and ARMS | index MCP moment arms (An 1983 via Lee 2015); thumb moment arms (Smutz); key and opposition pinch postures and thumbtip force directions (Valero-Cuevas 2003); lateral pinch 51.9 ± 20.4 N measured against 66.3 ± 2.3 N simulated (`mcfarland2023`); passive MCP moment vs wrist angle (Knutson) |
| **H3** | extensor mechanism as a string network (Winslow's rhombus) with tension-only members whose nodes slide on the phalanges | tension-only line elements meeting at sliding nodes (the "rod" or "tie" family), with Qian 2014 stiffness per region | section 3 | Lee 2008 slip forces vs posture (72 % → 28 %); Valero-Cuevas 2007 ratio reversal; Hu 2014 intrinsic force reduction |
| **H4** | pulleys as compliant ties with friction and failure | ties with stiffness, capstan friction (μ ≈ 0.016) | section 4 | bowstringing +2.7 mm with A2 cut; A2 load ≈ 3 × fingertip force in crimp; A2 failure 375 ± 70 N; Rispler's efficiency losses |
| **H5** | solid intrinsics, palm fat pad and glabrous skin, palmar aponeurosis as a membrane, finger pulp | solids (inflated atlas surfaces) and a membrane, contact with the handle | sections 1.2, 5; much still missing | pulp force–displacement (Serina 1997); palm contact pressure; aponeurosis stiffness map (Xu 2022) |

**Recommendation (judgement).** Build H1 next if the model is to hold weights with its own muscles; it uses muscles the model already has and adds one joint and one contact. H2–H5 serve finger function, not the arm, and can follow the other tissues of the arm.

### 7.4 Build steps for H1

1. Add a body `fingers` (mass from de Leva's hand split, or 0 with the hand keeping its mass) hinged to the hand at the four MCP heads' mean axis (from the atlas metacarpal heads, BodyParts3D).
2. Re-end FDS, FDP (and their two parts) and ED, EI, EDM on `fingers`, with a via point at the MCP so that their MCP moment arms match 11.5–12.4 mm (flexors) and −7.4 mm (extensor) at the index (Lee 2015); keep their wrist paths, so their wrist moment arms stay those R14k set.
3. Add one lumped intrinsic actuator (PCSA 6.71 cm², fibre ≈ 25 mm, MCP moment arm 6.6 mm as the dorsal interosseus) between hand and `fingers`.
4. Add a passive moment on the grasp joint (Kuo 2012's double exponential when read; meanwhile ARMS's index MCP curve).
5. Model the handle as a cylinder (diameter 48 mm, as ARMS's dynamometer) with contact against `fingers` and the palm, friction μ from a read source.
6. Tests: (a) maximal grip in the self-selected wrist posture within 402 ± 131 N; (b) holding 2 and 10 kg, the controller finds FDS + FDP tension between the derived bounds and the wrist extensors' force rises with the load; (c) tenodesis: with all muscles off, wrist extension closes the grasp.

## 8. Proposed CSV rows

For a new file `reference/measurements/b_multi_intrinsic_hand_architecture_r18e.csv`, in the columns of `b_mirakhorlo2016_table2_forearm_muscle_architecture.csv` plus `n` and `sex_age`:

```
muscle_as_printed,origin_as_printed,insertion_as_printed,optimum_fibre_length_mm,tendon_length_mm,pennation_deg,mass_g,pcsa_mm2,n,sex_age,population,method,notes,locator,source_id
Opponens Pollicis,MC3,MC1,29.9,255,0,3.7,117.1,1,F 87 y,"one fresh-frozen right arm",calliper after 4 % formalin; laser diffraction; normalised to 2.7 um; PCSA = mass/(1.0567 g/cm3 x Lfo),"tendon length as printed",Table 2 p. 46,mirakhorlo2016
Adductor Pollicis Oblique,MC3,PP1,30.7,0,0,4.2,129.3,1,F 87 y,"one fresh-frozen right arm",as above,,Table 2 p. 46,mirakhorlo2016
Adductor Pollicis Transverse,MC3,PP1,40.8,24,24,2.3,53.3,1,F 87 y,"one fresh-frozen right arm",as above,,Table 2 p. 46,mirakhorlo2016
Abductor Digiti Minimi,MC3,PP5,37.7,19.5,0,3.6,90.4,1,F 87 y,"one fresh-frozen right arm",as above,,Table 2 p. 46,mirakhorlo2016
Opponens Digiti Minimi,MC3,MC5,16.7,36,0,2.3,130.2,1,F 87 y,"one fresh-frozen right arm",as above,,Table 2 p. 46,mirakhorlo2016
Flexor Digiti Minimi,MC3,PP5,33.6,6,0,0.4,11.3,1,F 87 y,"one fresh-frozen right arm",as above,,Table 2 p. 46,mirakhorlo2016
DI 1,,,31.7,,,4.67,150,9 (inferred),not given,fresh cadaver hands,"Jacobson 1992 via Wang 2014 Table 1 (secondary); fibre length raw, PCSA from normalised fibre length","SD: mass 1.17, fibre 2.8, PCSA 0.4 cm2",wang2014 Table 1,jacobson1992
L1,,,55.4,,,0.57,11,9 (inferred),not given,fresh cadaver hands,as above,"SD: mass 0.19, fibre 10.2, PCSA 0.03 cm2; FL/ML 0.85",wang2014 Table 1,jacobson1992
```

(The remaining Mirakhorlo and Jacobson rows of section 1.1 follow the same pattern.) And for `i_multi_extensor_hood_r18e.csv`: the seven `qian2014` rows of section 3.2 (n per cell as printed; age and sex "not available"), and the 18 `lee2008-extensor` slip forces (5 hands, 3 F 2 M, 11.8 N input).

## 9. Proposed book sections, labs and Lean statements

### Book sections

| Title | Principle taught | Prerequisites in the book |
|---|---|---|
| Holding something: the grip as part of the arm | a held load is carried by the finger flexors, which cross the wrist and elbow; co-contraction | line muscles, moment arms, wrist joint |
| Small muscles, big cross-sections | PCSA vs volume; why the interossei are strong and the lumbricals long; the atlas's thin sheets | PCSA chapter (muscle architecture) |
| The pulley and the bowstring | a tendon held to the bone keeps its moment arm; cutting a pulley lengthens the moment arm and shortens the excursion per degree | moment arm as excursion per angle |
| Friction around a curve | the capstan law and why pulley friction is small but not zero | friction at contacts |
| A tendon network that computes | Winslow's rhombus; linear statics of a fixed network; switching needs geometry change or slack members | statics of strings; tension-only members |
| Two crooked axes: the thumb | non-orthogonal, non-intersecting fixed axes and the motion they produce | joint coordinate systems (ISB) |

### Labs

| Lab | What the reader does | What it shows | Compute size (WASM) |
|---|---|---|---|
| Grip load | sets a mass and a tension-to-load ratio; watches flexor tension and wrist moment, then the extensor force that cancels it | 2–10 kg → 29–382 N, 0.4–5.4 N·m | trivial |
| Bowstring | removes pulleys from a 2-D finger and flexes it | moment arm and excursion change; A2 vs A4 | 2-D geometry, trivial |
| Capstan | wraps a cord round a cylinder at μ and θ | e^(μθ); finger pulleys vs a rope on a bollard | trivial |
| Winslow's rhombus | moves the interossei:extensor ratio at fixed total tension with tension-only strings on sliding nodes | the output ratio reverses only when strings go slack or nodes move | small nonlinear solve, ≤ 20 nodes |
| Tenodesis | extends the wrist of a passive finger chain | fingers close by the extrinsic tendons' passive force | 3–4 DOF forward dynamics |

### Lean statements

- **Capstan bound (provable):** for a tension-only cord on a fixed curve with Coulomb friction μ, the ratio of end tensions lies in [e^(−μθ), e^(μθ)], θ the total turning angle. Statement over the ODE dT/dθ = ±μT.
- **Linear statics of a fixed tendon network (provable):** if the network's geometry is fixed and every member stays in tension, output tensions are a linear function of input tensions; hence along a ray of input ratios the output ratio is a Möbius (linear-fractional) function of the input ratio and is monotone. So a reversal of the output ratio, as Valero-Cuevas measured, requires a change of active set (a member going slack) or of geometry. (Proof by linearity and the monotonicity of a linear-fractional map without a pole in the range.)
- **Pulley chord (provable):** for a tendon wrapped over a convex joint, removing a pulley that held it to an arc cannot decrease its moment arm about that joint at any angle (the free chord lies outside the arc).
- **Grip friction condition (provable):** an object of weight W held by two opposed flat contacts with friction μ and normal force N each stays put only if 2μN ≥ W.
- **Must be tested, not proved:** the slip-force fractions vs posture (Lee 2008), grip strength vs wrist angle (O'Driscoll via ARMS), and any number that depends on measured stiffness.

## Sources

Existing registry ids used: `mirakhorlo2016`, `jacobson1992`, `lieber1992`, `holzbaur2005`, `saul2015`, `jones2006`, `myo-sim`, `wu-isb-upper-limb-2005`, `cdc-normal-rom`, `bodyparts3d-2009`, `bodyparts3d-licence`, `deleva1996`, `gray1918`, `uchiyama1995`, and from R14e `uchiyama2008`, `gangi2024`.

| Proposed id | Citation | URL / DOI | Licence | Read |
|---|---|---|---|---|
| `wang2014-lumbrical` | Wang K, McGlinn EP, Chung KC (2014). A biomechanical and evolutionary perspective on the function of the lumbrical muscle. Journal of Hand Surgery (Am) 39(1):149–155 | 10.1016/j.jhsa.2013.06.029; PMC4155599 | NIH author manuscript, no reuse licence | full (Table 1 and text) |
| `valerocuevas2003` | Valero-Cuevas FJ, Johanson ME, Towles JD (2003). Towards a realistic biomechanical model of the thumb: the choice of kinematic description may be more critical than the solution method or the variability/uncertainty of musculoskeletal parameters. Journal of Biomechanics 36:1019–1030 | https://valerolab.org/Papers/Valero-CuevasJOB03Thumb.pdf; 10.1016/S0021-9290(03)00061-7 | publisher PDF on lab site | full (Table 1) |
| `valerocuevas2007` | Valero-Cuevas FJ, Yi JW, Brown D, McNamara RV, Paul C, Lipson H (2007). The tendon network of the fingers performs anatomical computation at a macroscopic scale. IEEE Transactions on Biomedical Engineering 54(6):1161–1166 | https://valerolab.org/usc-bbdl.github.io/Papers/04203030.pdf; 10.1109/TBME.2006.889200 | publisher PDF on lab site | full |
| `lee2015-finger` | Lee JH, Asakawa DS, Dennerlein JT, Jindrich DL (2015). Finger muscle attachments for an OpenSim upper-extremity model. PLoS ONE 10(4):e0121712 (correction 2022, e0267620) | 10.1371/journal.pone.0121712; PMC4390324 | CC BY 4.0 | full (Table 2, methods) |
| `lee2008-extensor` | Lee SW, Chen H, Towles JD, Kamper DG (2008). Effect of finger posture on the tendon force distribution within the finger extensor mechanism. Journal of Biomechanical Engineering 130(5):051014 | 10.1115/1.2978983; PMC2711535 | NIH author manuscript | full |
| `qian2014` | Qian K, Traylor K, Lee SW, Ellis B, Weiss J, Kamper D (2014). Mechanical properties vary for different regions of the finger extensor apparatus. Journal of Biomechanics 47(12):3094–3099 | 10.1016/j.jbiomech.2014.06.035; PMC5034858 | NIH author manuscript | full |
| `hu2014` | Hu D, Howard D, Ren L (2014). Biomechanical analysis of the human finger extensor mechanism during isometric pressing. PLoS ONE 9(4):e94533 | 10.1371/journal.pone.0094533; PMC3986208 | CC BY 4.0 | full (results, figures' text) |
| `garciaelias1991a` | Garcia-Elias M, An KN, Berglund L, Linscheid RL, Cooney WP, Chao EY (1991). Extensor mechanism of the fingers. I. A quantitative geometric study. J Hand Surg Am 16(6):1130–1136 | 10.1016/S0363-5023(10)80079-6 | closed | abstract |
| `garciaelias1991b` | Garcia-Elias M et al. (1991). Extensor mechanism of the fingers. II. Tensile properties of components. J Hand Surg Am 16(6):1136–1140 | 10.1016/S0363-5023(10)80080-2 | closed | abstract |
| `mcfarland2023` | McFarland DC, Binder-Markey BI, Nichols JA, Wohlman SJ, de Bruin M, Murray WM (2023). A musculoskeletal model of the hand and wrist capable of simulating functional tasks. IEEE Transactions on Biomedical Engineering 70(5):1424–1435 | 10.1109/TBME.2022.3217722; PMC10650739; model https://simtk.org/projects/arms_hand_model | author manuscript, fair-use notice; model "Custom Use Agreement" | full |
| `kerkhof2017` | Kerkhof FD, van Leeuwen T, Vereecke EE (2018). The digital human forearm and hand. Journal of Anatomy 233(5):557–566 (read in the KU Leuven thesis-chapter version, "submitted as … (2017)") | 10.1111/joa.12877; https://lirias.kuleuven.be/retrieve/339e6ee8-3aaf-4d9e-a282-627ba8da1197 | "other-oa" per Unpaywall; data on MorphoSource, terms not checked | full (thesis version) |
| `kozin1999` | Kozin SH, Porter S, Clark P, Thoder JJ (1999). The contribution of the intrinsic muscles to grip and pinch strength. J Hand Surg Am 24(1):64–72 | 10.1053/jhsu.1999.jhsu24a0064 | closed | abstract |
| `koh2006b` | Koh S, Buford WL, Andersen CR, Viegas SF (2006). Intrinsic muscle contribution to the metacarpophalangeal joint flexion moment of the middle, ring, and small fingers. J Hand Surg Am 31(7):1111–1117 | 10.1016/j.jhsa.2006.03.003 | closed | abstract |
| `buford2005` | Buford WL Jr, Koh S, Andersen CR, Viegas SF (2005). Analysis of intrinsic–extrinsic muscle function through interactive 3-dimensional kinematic simulation and cadaver studies. J Hand Surg Am 30(6):1267–1275 | 10.1016/j.jhsa.2005.06.019 | closed | secondary (via `wang2014-lumbrical`) |
| `smutz1998` | Smutz WP, Kongsayreepong A, Hughes RE, Niebur G, Cooney WP, An KN (1998). Mechanical advantage of the thumb muscles. Journal of Biomechanics 31(6):565–570 | 10.1016/S0021-9290(98)00043-8 | closed | abstract; values secondary via `valerocuevas2003` |
| `an1979` | An KN, Chao EY, Cooney WP, Linscheid RL (1979). Normative model of human hand for biomechanical analysis. Journal of Biomechanics 12(10):775–788 | 10.1016/0021-9290(79)90163-5 | closed | record (used through `lee2015-finger`) |
| `an1983` | An KN, Ueba Y, Chao EY, Cooney WP, Linscheid RL (1983). Tendon excursion and moment arm of index finger muscles. Journal of Biomechanics 16(6):419–425 | 10.1016/0021-9290(83)90074-X | closed | abstract |
| `eladoumikdachi2002a` | Eladoumikdachi F, Valkov PL, Thomas J, Netscher DT (2002). Anatomy of the intrinsic hand muscles revisited: part I. Interossei. Plastic and Reconstructive Surgery 110(5):1211–1224 | 10.1097/01.PRS.0000024442.72140.56 | closed | abstract |
| `eladoumikdachi2002b` | Eladoumikdachi F et al. (2002). … part II. Lumbricals. Plastic and Reconstructive Surgery 110(5):1225–1231 | 10.1097/00006534-200210000-00002 | closed | abstract |
| `hollister1992` | Hollister A, Buford WL, Myers LM, Giurintano DJ, Novick A (1992). The axes of rotation of the thumb carpometacarpal joint. Journal of Orthopaedic Research 10(3):454–460 | 10.1002/jor.1100100319 | closed | abstract |
| `hollister1995` | Hollister A, Giurintano DJ, Buford WL, Myers LM, Novick A (1995). The axes of rotation of the thumb interphalangeal and metacarpophalangeal joints. Clinical Orthopaedics and Related Research 320:188–193 | 10.1097/00003086-199511000-00031 | closed | abstract |
| `sircar2024` | Sircar K, Hägermann C, Scaal M, Müller LP, Dargel J, Wegmann K (2024). Thumb metacarpophalangeal joint kinematics and elongation of the ulnar collateral ligament. J Hand Surg Am 49(1):8–14 | 10.1016/j.jhsa.2023.10.001 | closed | abstract |
| `bain2015` | Bain GI, Polites N, Higgs BG, Heptinstall RJ, McGrath AM (2015). The functional range of motion of the finger joints. J Hand Surg Eur 40(4):406–411 | 10.1177/1753193414533754 | closed | abstract |
| `hume1990` | Hume MC, Gellman H, McKellop H, Brumfield RH (1990). Functional range of motion of the joints of the hand. J Hand Surg Am 15(2):240–243 | 10.1016/0363-5023(90)90102-W | closed | abstract |
| `kuo2012` | Kuo PH, Deshpande AD (2012). Muscle-tendon units provide limited contributions to the passive stiffness of the index finger metacarpophalangeal joint. Journal of Biomechanics 45(15):2531–2538 | 10.1016/j.jbiomech.2012.07.034 | closed | abstract |
| `knutson2000` | Knutson JS, Kilgore KL, Mansour JM, Crago PE (2000). Intrinsic and extrinsic contributions to the passive moment at the metacarpophalangeal joint. Journal of Biomechanics 33(12):1675–1681 | 10.1016/S0021-9290(00)00159-7 | closed | abstract |
| `bettinger1999` | Bettinger PC, Linscheid RL, Berger RA, Cooney WP, An KN (1999). An anatomic study of the stabilizing ligaments of the trapezium and trapeziometacarpal joint. J Hand Surg Am 24(4):786–798 | 10.1053/jhsu.1999.0786 | closed | abstract |
| `irismetova2026` | Irismetova D, Tolibov M, Saloydinov S, Madatov U, Nurmatova I (2026). Why the proximal interphalangeal joint stiffens: a morphological synthesis of osseous geometry, collateral ligament mechanics and the volar plate. Morphologie 110(371):101245 | 10.1016/j.morpho.2026.101245 | closed | abstract |
| `dar2023` | Dar QA, Avoricani A, Hayes WT, Levy KH, Wang H, Koehler SM (2023). Biomechanical comparison of 3 thumb ulnar collateral ligament repair methods. J Hand Surg Am 48(1):89.e1–89.e9 | 10.1016/j.jhsa.2021.09.028 | closed | abstract |
| `doyle1988` | Doyle JR (1988). Anatomy of the finger flexor tendon sheath and pulley system. J Hand Surg Am 13(4):473–484 | 10.1016/S0363-5023(88)80082-0 | closed | abstract |
| `lin1989` | Lin GT, Amadio PC, An KN, Cooney WP (1989). Functional anatomy of the human digital flexor pulley system. J Hand Surg Am 14(6):949–956 | 10.1016/S0363-5023(89)80043-7 | closed | abstract |
| `lin1990` | Lin GT, Cooney WP, Amadio PC, An KN (1990). Mechanical properties of human pulleys. J Hand Surg Br 15(4):429–434 | 10.1016/0266-7681(90)90085-I | closed | abstract; 407 N secondary via `halat2025` |
| `manske1977` | Manske PR, Lesker PA (1977). Strength of human pulleys. The Hand 9(2):147–152 | 10.1016/S0072-968X(77)80009-0 | closed | abstract |
| `rispler1996` | Rispler D, Greenwald D, Shumway S, Allan C, Mass D (1996). Efficiency of the flexor tendon pulley system in human cadaver hands. J Hand Surg Am 21(3):444–450 | 10.1016/S0363-5023(96)80361-3 | closed | abstract |
| `phillips1996` | Phillips C, Mass D (1996). Mechanical analysis of the palmar aponeurosis pulley in human cadavers. J Hand Surg Am 21(2):240–244 | 10.1016/S0363-5023(96)80107-9 | closed | abstract |
| `schweizer2001` | Schweizer A (2001). Biomechanical properties of the crimp grip position in rock climbers. Journal of Biomechanics 34(2):217–223 | 10.1016/S0021-9290(00)00184-6 | closed | abstract |
| `roloff2006` | Roloff I, Schöffl VR, Vigouroux L, Quaine F (2006). Biomechanical model for the determination of the forces acting on the finger pulley system. Journal of Biomechanics 39(5):915–923 | 10.1016/j.jbiomech.2005.01.028 | closed | abstract |
| `halat2025` | Halát G et al. (2025). Biomechanical evaluation of a novel V-shaped A2 pulley reconstruction technique using a free palmaris longus tendon graft tenodesis. Journal of Clinical Medicine 14(4):1092 | 10.3390/jcm14041092; PMC11857019 | CC BY 4.0 | full (methods, validation, results) |
| `iruretagoiena2023` | Iruretagoiena X, Schöffl V, Balius R, Blasi M, et al. (2023). High-resolution ultrasound tendon-to-bone distances in partial and complete finger flexor A2 pulley ruptures simulated in human cadaver dissection. Frontiers in Bioengineering and Biotechnology 11:1123857 | 10.3389/fbioe.2023.1123857; PMC10282126 | CC BY 4.0 | full |
| `bojsen1974` | Bojsen-Møller F, Schmidt L (1974). The palmar aponeurosis and the central spaces of the hand. Journal of Anatomy 117(1):55–68 | PMC1231433 | PMC free scan | record |
| `xu2022-pa` | Xu R, Qian Z, Wu J, Liu J, Ren L, Ren L (2022). Noninvasive in vivo study on the morphology and mechanical properties of palmar aponeurosis. Journal of Biomechanics 135:111027 | 10.1016/j.jbiomech.2022.111027 | closed | abstract |
| `serina1997` | Serina ER, Mote CD, Rempel D (1997). Force response of the fingertip pulp to repeated compression — effects of loading rate, loading angle and anthropometry. Journal of Biomechanics 30(10):1035–1040 | 10.1016/S0021-9290(97)00065-1 | closed | abstract |
| `pawluk1999` | Pawluk DT, Howe RD (1999). Dynamic contact of the human fingerpad against a flat surface. Journal of Biomechanical Engineering 121(6):605–611 | 10.1115/1.2800860 | closed | abstract |
| `sgardelis2025` | Sgardelis P, Giddins G (2025). An anatomical study of thenar and hypothenar soft tissue thickness in men and women. J Hand Surg Eur 50:826–827 | 10.1177/17531934241286388 | closed | abstract |
| `schuind1992` | Schuind F, Garcia-Elias M, Cooney WP, An KN (1992). Flexor tendon forces: in vivo measurements. J Hand Surg Am 17(2):291–298 | 10.1016/0363-5023(92)90408-H | closed | abstract |
| `kursa2005` | Kursa K, Diao E, Lattanza L, Rempel D (2005). In vivo forces generated by finger flexor muscles do not depend on the rate of fingertip loading during an isometric task. Journal of Biomechanics 38(11):2288–2293 | 10.1016/j.jbiomech.2004.07.035 | closed | abstract |
| `kong2011` | Kong YK, Lee KS, Kim DM, Jung MC (2011). Individual finger contribution in submaximal voluntary contraction of gripping. Ergonomics 54(11):1072–1080 | 10.1080/00140139.2011.620176 | closed | abstract |
| `dodds2014` | Dodds RM, Syddall HE, Cooper R, et al. (2014). Grip strength across the life course: normative data from twelve British studies. PLoS ONE 9(12):e113637 | 10.1371/journal.pone.0113637; PMC4256164 | CC BY 4.0 | abstract |
| `mathiowetz1985` | Mathiowetz V, Kashman N, Volland G, Weber K, Dowe M, Rogers S (1985). Grip and pinch strength: normative data for adults. Archives of Physical Medicine and Rehabilitation 66(2):69–74 | PMID 3970660 | closed | abstract |
| `goislard2012` | Goislard de Monsabert B, Rossi J, Berton E, Vigouroux L (2012). Quantification of hand and forearm muscle forces during a maximal power grip task. Medicine and Science in Sports and Exercise 44(10):1906–1916 | 10.1249/MSS.0b013e31825d9612 | closed | abstract |
| `simtk-hand-muscle` | SimTK project "Human hand muscle attachments for an OpenSim upper-extremity model" (2nd-Hand), licence "2nd_Hand_Model" (MIT Use Agreement) | https://simtk.org/projects/hand_muscle | MIT Use Agreement (text not read) | registry |
| `simtk-arms-hand` | SimTK project ARMS hand and wrist model and tutorials | https://simtk.org/projects/arms_hand_model | Custom Use Agreement (text not read) | registry |
| `simtk-upexdyn` | SimTK project Upper Extremity Dynamic Model (MoBL-ARMS) | https://simtk.org/projects/upexdyn | Creative Commons ANC Use Agreement | registry |
| `mano-licence` | MANO model licence page, Max-Planck-Gesellschaft | https://mano.is.tue.mpg.de/license.html | non-commercial scientific research only; no redistribution | full (licence page) |
| `myo-sim` (update) | MyoHub myo_sim README, models/arm/README.md and README_hand.md: MyoHand derived from MoBL-ARMS and 2nd-Hand; LICENSE Apache 2.0 | https://github.com/MyoHub/myo_sim | Apache 2.0 | full (READMEs and LICENSE) |

## Access needed

| Citation | DOI / URL | What it would give | Who to ask |
|---|---|---|---|
| Jacobson MD et al. 1992, J Hand Surg Am 17:804–809 (`jacobson1992`) | 10.1016/0363-5023(92)90446-V | the thenar, hypothenar and adductor rows (mass, fibre and sarcomere length, pennation, PCSA) with n and specimen data; the normalisation behind its PCSA | library / interlibrary loan; or R. L. Lieber's lab |
| Kerkhof FD et al. 2018, J Anat 233:557–566 (`kerkhof2017`) and its MorphoSource data | 10.1111/joa.12877 | a clean Table 1 (intrinsic architecture) and the MRI/CT surfaces; MorphoSource's licence for the meshes | the journal (likely open); MorphoSource |
| Uchiyama S et al. 1995, J Orthop Res 13:83–89 (`uchiyama1995`) | 10.1002/jor.1100130113 | the human FDP–A2 friction coefficient | library |
| An KN et al. 1979 and 1983, J Biomech (`an1979`, `an1983`) | 10.1016/0021-9290(79)90163-5; 10.1016/0021-9290(83)90074-X | attachment coordinates of all finger muscles; measured index moment-arm curves vs angle | library |
| Smutz WP et al. 1998, J Biomech (`smutz1998`) | 10.1016/S0021-9290(98)00043-8 | thumb moment arms with signs and posture dependence, at first hand | library |
| Hume MC et al. 1990 (`hume1990`) | 10.1016/0363-5023(90)90102-W | active ROM of each finger and thumb joint (joint limits) | library |
| Lin GT et al. 1989 and 1990; Manske & Lesker 1977 (`lin1989`, `lin1990`, `manske1977`) | as in Sources | pulley lengths, breaking loads and stiffness per pulley | library |
| Garcia-Elias M et al. 1991 I and II (`garciaelias1991a/b`) | as in Sources | band geometry in 5 postures; stiffness of each band | library |
| Kuo & Deshpande 2012; Knutson et al. 2000 (`kuo2012`, `knutson2000`) | as in Sources | passive MCP moment–angle curves and fitted parameters | library |
| Xu R et al. 2022 (`xu2022-pa`) | 10.1016/j.jbiomech.2022.111027 | palmar aponeurosis thickness and modulus maps | library or the authors |
| Tomlinson SE et al. 2007 (friction of finger skin vs normal force) and Derler & Gerhardt 2012 (review) | not verified here | skin friction against handles vs load and moisture | library |
| ARMS lab (W. M. Murray) | https://simtk.org/projects/arms_hand_model | the text of the Custom Use Agreement; whether numbers and paths may be reused in an Apache-licensed project | the model's SimTK page contact |
| Doyle & Blythe 1977; Bayat 2002 (thumb pulleys) | not verified | thumb pulley anatomy | library |
