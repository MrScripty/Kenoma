# R24b: the elbow end and the distal ends on nine MULTIS donors

Written on 2026-11-28 by research lane R24b (research only; no model code changed), on branch `worktree-agent-ab5c5bf6c0fa04667` from `feature/accurate-arm-baseline`. It follows `r24a-elbow-end-lengths.md`. One research helper read the literature; its readings are marked "(helper)".

**Labels.**
- **Computed here** marks `tools/research/r24b/`. Every number below is re-derived by `check_r24b.py` (standard library, exit 1 on a mismatch): 196 of 196 match.
- **Derived** marks a value computed from measured values plus a stated assumption.
- **Constructed** marks a rule chosen here.
- **(judgement)** marks a reading of the evidence.

## Summary

1. **Data.** The owner-approved slabs are on disk: the elbow and wrist CT slabs of MULTIS donors 004 and 008–012, 975 MB. The manifest records URL, byte range and sha256. The terms are CC BY 4.0 with no added restriction (section 1).
   - The lead's widened scope (the whole-arm CT and MRI of all nine donors, 7.6 GB) was **refused by the session's permission check**. `fetch_full.py` is ready but has not been run.
2. **Why R24a's wrist segmentation failed, and the fix.**
   - In these osteopenic distal ends, the bone above 550 HU breaks into pieces. R24a treated each piece as a bone of its own, as if it were a carpal, so the radius and ulna lost their styloids and parts of their heads.
   - A seeded watershed on intensity fixes it. Pieces are merged by the brightness of the path between them, the radius and ulna are split slice by slice, and the holes are filled in three orientations.
   - All nine wrists and elbows were checked by eye. Changing MERGE between 280 and 400 HU changes nothing.
3. **Elbow end, n 9 (4 F, 5 M, 39–65 y).**
   - The olecranon tip stands **29.78 ± 1.65 mm** beyond the radial head's top along the ulna's axis. The atlas reads 22.86 (**−4.2 SD**).
   - Age has no effect: r 0.04; under 50 y the mean is 29.71, at 55–65 y it is 29.84.
   - The coronoid lies −2.32 ± 0.94 mm from the head's top; the atlas reads +1.07.
   - By Doornberg's plane the coronoid reads −2.42 ± 1.12 mm, against Doornberg's +0.8 mm.
   - Trochlear groove radius 9.88 ± 1.07 mm; capitellum sphere radius 11.47 ± 1.31 mm; notch arc 189.6 ± 8.7°.
4. **Distal ends.** The styloid's projection depends on the rule and on the measuring direction by about 2 mm. **R24a compared unlike frames.** Its atlas 0.00 was read along the forearm axis, and its CT 2.08 along the radius's axis.
   - Like for like along each radius's distal-shaft axis, the atlas reads 2.08, Andreassen 1.92 ± 0.61 and MULTIS 2.72 ± 1.83.
   - Along the ulna's own axis (the frame of M1, the bone's maximum length), MULTIS reads 2.55 ± 1.86 and the atlas 0.44.
   - The variance reads −1.13 ± 2.68 mm. The radial styloid stands 7.23 ± 1.60 mm beyond the sigmoid notch's rim; the atlas reads 7.72.
   - MULTIS's own ulna − radius M1 is **18.05 ± 3.17 mm**, which matches the populations.
5. **Re-judged.**
   - **The styloid relation holds** (2.55 − 0.44 = 2.1 mm, measured in the right frame).
   - **The olecranon should move**, but by its span to the coronoid, not by the projection. The span, measured from the olecranon tip to the coronoid tip, is 27.46 ± 1.52 mm; the atlas reads 23.93.
   - A fit weighed against the span and the lengths' difference gives **o = 3.12 mm** (derived).
   - The radial head's 3.4 mm offset from the coronoid conflicts with Doornberg, so it stays reported only. Section 6 gives the numbers.

## 1. Data, terms and what was fetched

- **Use terms (read 2026-11-28).**
  - The SimTK downloads page's licence for the in vitro static dataset reads: "Copyright (c) [2019], [Cleveland Clinic Foundation] This work is available under the Creative Commons Attribution 4.0 International Public License".
  - It allows sharing and adapting "for any purpose, even commercially", with attribution and "No additional restrictions".
  - The archive's `license.txt` says the same. Its link to the wiki's Licensing page returns 404.
  - `acknowledgements.txt` asks that the US Army MRMC award (W81XWH-15-1-0232) and its disclaimer be credited, as R25b also read. That is a credit request, not a restriction.
  - Nothing forbids derived meshes or commercial use. Credit: MULTIS on SimTK, A. Erdemir and colleagues (`multis-simtk`, `schimmoeller2020`).
- **Fetched** with `fetch_slabs.sh` and joint round 6's range fetcher, one request per slab:
  - the elbow slab (200 slices) and the wrist slab (110 slices) of 004 and 008–012, each donor in a new `local/research-data/multis-ct-r24b-d<d>/`;
  - 975,175,680 bytes; `manifest_slabs.json` has the URLs, byte ranges and sha256, and `manifest.py` re-checks them (12 of 12).
  - Slab placement (constructed) uses bone round 2's ends, picked by eye. Donors 005–007 use the earlier rounds' slabs.
- **Not fetched:** the whole-arm CT and MRI. The lead widened the scope after the owner's approval. The permission check refused the download because the approval reached this lane only as an agent message.
  - `fetch_full.py` is ready for it: resumable 64 MiB range requests, one file at a time, a free-space check per donor (stop under 15 GB), sha256 into `manifest.json`.
  - Files: `WA_CT.nii` 603–763 MB, `WA_MRI_T1` and `_FS` 77–100 MB each; 011 and 012 have no fat-saturated series. Total 7.58 GB.
  - Wanted: the owner's approval in a session.
- **What full data would add** (judgement):
  - For the own-mesh pipeline (R22a, stage 1), the whole radius, ulna and humerus of nine donors at full resolution. That gives true M1 lengths, both ends of each bone in one scan, and meshes with cortex and marrow by this round's watershed. `boneseg.py` is the segmentation such a pipeline needs at the joints.
  - For the soft-tissue design (R25a): the 3 T T1 and fat-saturated MRI of the same nine arms (0.47 mm in-plane, 3 mm pitch) give fat, muscle and septum boundaries.
    - The CT gives skin and fat by HU.
    - MULTIS's own ultrasound thickness at 24 sites per limb checks both on the same donors.
    - Donors 011 and 012 lack the fat-saturated series, so their fat comes from T1 and CT only.

## 2. Segmentation

- **Why R24a's distal ends failed** (`boneseg.py` docstring; seen on 005–007 and the new donors).
  - Seeds above 550 HU, eroded once, fragment an osteopenic epiphysis. In 005 the radius's distal end fell into five pieces and the ulnar head into two.
  - Every piece was kept as its own bone, carpals included, and grown by distance, not intensity.
  - So the radius lost its styloid, and the boundaries missed the joint spaces.
  - Joint round 6's elbow rule (threshold, erode, components) also fails on the more osteopenic new elbows. In 008–010 the humerus and ulna fused at 400 HU, and the condyles broke into pieces at 450 HU.
- **The rule here** (constructed): seeds as before, then a flood by falling intensity down to 200 HU.
  - **Merging.** Touching regions merge where the brightest path between them is at least 330 HU, never joining different anchor groups (humerus; radius with ulna).
  - **Radius and ulna.** The pair is split slice by slice from their shafts. A pass alone put the ulnar head with the radius in 004 and 006, because the distal radio-ulnar joint's contact was as bright as the ulnar neck.
  - **Holes.** At the wrist they are filled in all three slice orientations. At the elbow only axial filling is used, so that the olecranon fossa is not closed over the tip.
- **Checks.**
  - **Pass summaries.** `out_passes.txt` lists per donor the weakest link taken and the strongest link refused. Coronal and sagittal check images of all nine elbows and wrists were judged by eye.
  - **Margins.** The carpal regions left out touch the radius–ulna group at 274 HU at most (004; 008: 233).
    - At the elbow the humerus touches the forearm group at up to 772 HU (008) and 571 HU (009). There the anchor groups, not the passes, keep the bones apart, and the flood's meeting surface is the boundary.
  - **MERGE.** 280 and 400 HU change no reading. STOP 150 and 250 HU change the readings as section 4 shows.
  - **Elbow against R24a.**
    - With R24a's own labels and this round's shafts, 005–007 read 28.48, 32.30 and 26.36 mm, against R24a's 28.54, 32.29 and 26.41.
    - The watershed reads 28.77, 32.35 and 27.21.
    - The notch arc moves +3.7, +2.9 and +12.1°: 007's notch ends differ.
  - **Unresolved.** 004's olecranon tip along the forearm axis lies 30.1 mm from the flexion axis, at −116°. That is on the olecranon's back, perhaps a spur; it was not checked by eye. Its projection along the ulna's axis (29.44) is in line with the rest.

## 3. The elbow end, n 9 (computed here; R24a's rule unchanged plus two added)

Donors (Configuration XML): 004 F 56 y 157.5 cm; 005 M 65 y 162.6 cm; 006 M 55 y 177.8 cm; 007 F 55 y 157.5 cm; 008 F 62 y 180.3 cm; 009 M 44 y 188.0 cm; 010 F 44 y 145.0 cm; 011 M 46 y 177.8 cm; 012 M 39 y 198.1 cm. All are right arms, fresh-frozen, elbow straight; age 51.8 ± 8.9 y. The CT has 0.31–0.56 mm pixels and 0.6 mm slices. The forearm rotation proxy runs from 18° to 112°; the atlas's is 18°.

| Quantity | 004 | 005 | 006 | 007 | 008 | 009 | 010 | 011 | 012 | Mean ± SD (F; M) | Atlas (z) | Literature |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Olecranon tip beyond the radial head's top, ulna axis (mm) | 29.44 | 28.77 | 32.35 | 27.21 | 31.42 | 29.98 | 27.92 | 30.89 | 30.06 | **29.78 ± 1.65** (29.00; 30.41) | 22.86 (−4.2) | olecranon height 23.6 ± 3.2 (anterior–posterior, `hopf2020`; another quantity) |
| Coronoid tip beyond the head's top, ulna axis (mm, + distal) | −2.04 | −0.78 | −3.36 | −1.73 | −2.19 | −1.91 | −3.27 | −3.72 | −1.89 | −2.32 ± 0.94 | +1.07 (+3.6) | `vanriet2007` −0.02 |
| Coronoid tip beyond the head's rim plane (Doornberg, constructed) | −1.98 | −1.08 | −3.10 | −1.11 | −1.50 | −4.14 | −3.18 | −3.59 | −2.07 | −2.42 ± 1.12 (−1.94; −2.79) | −0.08 (+2.1) | `doornberg2006` +0.8 (17, SD under 1 mm per `baxi2025`); `baxi2025` 2.2 ± 1.5 proximal of the head's equator (radiographs, 50) |
| Olecranon tip to coronoid tip, ulna axis (mm) | – | – | – | – | – | – | – | – | – | **27.46 ± 1.52** | 23.93 | – |
| Notch arc (°) | 186.7 | 175.4 | 177.5 | 201.8 | 195.5 | 188.4 | 194.3 | 195.8 | 190.8 | 189.6 ± 8.7 | 187.3 (−0.3) | 182 (`giannicola2015`) |
| Trochlear groove's least radius (mm) | 9.16 | 9.70 | 10.87 | 8.39 | 11.32 | 11.27 | 9.16 | 8.94 | 10.11 | 9.88 ± 1.07 | 8.31 (−1.5) | 8.45 (`giannicola2017`, MRI, 21–32 y) |
| Capitellum, sphere radius (mm) | 11.51 | 11.19 | 12.19 | 9.94 | 11.20 | 13.39 | 9.33 | 11.45 | 13.05 | 11.47 ± 1.31 (10.50; 12.26) | 10.05 (−1.1) | 11.6 ± 1.4 (`sabo2011`), 10.7 ± 1.1 (`giannicola2022lc`); model sphere 11.4 |
| Flexion axis to forearm axis (°) | 86.3 | 89.4 | 89.9 | 88.0 | 87.8 | 84.1 | 87.7 | 88.5 | 81.1 | 87.0 ± 2.8 | 79.8 (−2.6) | – |

- **Added rules** (constructed; `elbow_wrist_ct.py` docstring).
  - Doornberg's relation: the coronoid tip (R24a's rule) is measured along the normal of a plane fitted to the radial head's proximal rim. The plane is re-fitted 5 times on its own axis; its rim points scatter by 0.16–0.37 mm rms about it. Doornberg's text defines it no further.
  - The capitellum: a sphere is fitted to the humerus's outer surface over the radial head's span along the flexion axis, from −20° to +110° about it.
- **Age.** The olecranon's projection does not change with age (r 0.04; 0.08 mm a decade). It scales with size: r 0.66 with height, and it is 11.24 ± 0.86 % of the ulna's M1. At the atlas's ulna M1, 28.68 mm would be expected.
  - The literature (helper) agrees.
    - `hopf2020` (100 CTs, 63 ± 20 y) finds no age correlation of olecranon height.
    - `mariotti2004`: triceps enthesophytes rise with age, but in a minority (20 % at 1 mm or more over 40 y).
    - Those spurs grow from the olecranon's back, about 11 mm distal of the tip (`barco2017`), not from its apex.
  - **(judgement)** The atlas's short olecranon is not an age contrast; the 22-year-old atlas is short.
- **Rotation.** The coronoid-to-head relation tracks the rotation proxy (r −0.77, −0.22 mm per 10°): pronation draws the radius proximally. At the atlas's 18° the regression gives **−1.36 mm**. The olecranon's projection does not track rotation (r 0.06).

## 4. The distal ends (computed here)

Joint round 13's rules, as R24a applied them to Andreassen's wrists, were read along the radius's distal-shaft axis.

| Reading | MULTIS (n 9) | Atlas | Andreassen (n 3) | Largest change, STOP 150/250 |
|---|---|---|---|---|
| Ulnar styloid beyond the dome, radius's shaft axis, jr13 rule (mm) | 0.40, 5.60, 2.61, 0.00, 4.64, 2.87, 1.95, 2.53, 3.89: **2.72 ± 1.83** | 2.08 | own shaft axes 1.29, 1.96, 2.51: 1.92 ± 0.61; along z 2.08 ± 0.83 (R24a) | 4.64 (004) |
| Same, ulna's own axis (M1 frame), jr13 rule | 0.25, 5.84, 2.51, 0.10, 4.18, 2.93, 1.09, 2.79, 3.29: **2.55 ± 1.86** | **0.44** | – (short ulnae) | 4.25 |
| Same, neck rule (constructed), shaft axis; ulna axis | 2.72 ± 1.67; **1.87 ± 1.57** | 3.62; **0.59** | 0.73 ± 1.02 | 1.07; 1.78 |
| Ulnar variance, jr13 rule (mm) | 3.38, −1.03, −0.51, −4.20, 1.44, −5.40, −1.43, −2.28, −0.17: **−1.13 ± 2.68** | +2.77 (raw atlas; model −1.09 after c 3.86) | −0.77 ± 0.16 | 1.47 |
| Radial styloid beyond the rim (mm) | **7.23 ± 1.60** | 7.72 (+0.3 SD) | 6.73 ± 1.35 | 1.82 |
| Ulna − radius, M1 extents (mm) | 17.27, 21.87, 22.16, 15.43, 22.40, 14.68, 16.08, 16.94, 15.58: **18.05 ± 3.17** | 17.60 raw; 13.74 as built | – | – |

- **R24a's styloid comparison was unlike.**
  - The atlas's 0.00 was read along the seated forearm axis (`../jr13/out_forearm_lengths.txt`). The CT wrists' 2.08 was read along their radius frame.
  - Along each radius's own distal-shaft axis the atlas reads 2.08. That is within the CT wrists (1.92 ± 0.61) and MULTIS (2.72 ± 1.83).
  - The quantity that matters for the ulna's M1 is the projection along the ulna's own axis. There MULTIS reads 2.55 ± 1.86 and the atlas 0.44. The model's ulna M1 therefore stops about **2.1 mm** short of a styloid tip. The neck rule gives 1.3 mm.
  - So R24a's number survives, but in the right frame and with a rule uncertainty of about 1 mm.
- **The styloid rules are fragile** (checked by eye on maximum-intensity projections of every distal ulna).
  - **004** has a styloid of about 5 mm. Along the ulna's axis both rules read 0.25: the distal 15 mm's centroid, or the neck line, falls on the styloid.
  - **007**'s styloid is too faint to segment; it reads 0.00–0.48.
  - Without these two, the ulna-axis readings are 3.23 ± 1.48 (jr13) and 2.30 ± 1.53 (neck).
  - **(judgement)** The n-9 jr13 value is a fair middle and is kept.
- **The variance.**
  - MULTIS's mean (−1.13) agrees with Andreassen (−0.77) and with joint round 12's cone-beam CT series (Waris 2023, 121 wrists, −1.6 ± 1.5; not registered).
  - Its spread is wider, 2.68, because the forearms lie in uncontrolled rotation (18–112°) and the rule is sensitive by up to 1.5 mm.
  - **(judgement)** The variance relation's SD stays at waris's 1.5.
- **Lengths.**
  - MULTIS's own ulna − radius, 18.05 ± 3.17, matches the populations' 17.2 and `hong2021`'s per-person SD of 3.17 (R24a).
  - This independently confirms R24a's SD. It also shows that these segmentations give sensible M1 lengths.

## 5. Re-judging R24a's decisions with n 9

1. **The ulnar styloid (derived).** Keep the relation, measured along the ulna's own axis:
   - target 2.55 ± 1.86 mm (MULTIS, n 9, jr13 rule);
   - the atlas's own value, s0, is **0.44**, not 0.00;
   - model difference 15.85 mm (−0.42 SD).
   - R24a's derivation (CT 2.08 against atlas 0.00) is withdrawn as unlike.
2. **The olecranon (judgement).** It should move.
   - Nine donors across 39–65 y read 29.78 ± 1.65, with no age trend; the atlas reads −4.2 SD.
   - It is not the projection alone that is short:
     - the olecranon-to-coronoid span is 3.53 mm short (23.93 against 27.46 ± 1.52);
     - the radial head sits 3.40 mm too far distal of the coronoid (+1.07 against −2.32; 2.44 mm at the atlas's rotation).
   - Moving the olecranon alone by the projection's shortfall would put the difference at 22.78 mm (+1.76 SD), R24a's objection.
   - Moving it by the span instead is compatible: weighed against the span and the difference, the fit gives o = 3.12 mm, difference 18.97 (+0.56 SD) and span −0.27 SD (derived).
   - The projection then reads 25.98, still −2.3 SD. The rest is the radial head's place.
3. **The radial head against the coronoid (judgement).** No change yet.
   - MULTIS says the head stands 2.3–2.4 mm proximal of the coronoid by both rules: R24a's and Doornberg's plane as constructed here.
   - `doornberg2006` says 0.8 mm the other way; `baxi2025`'s radiographs side with MULTIS.
   - Doornberg's full text is still needed to settle the rule. Until then `head_coronoid` stays at 0.57 ± 0.74, with MULTIS reported beside it.
4. **The radial styloid.** No change: +0.3 SD against MULTIS.
5. **The humeral end.** The trochlear groove (−1.5 SD) and the capitellum (−1.1 SD) are slightly small against these elderly, partly tall donors. They lie within `giannicola2017`'s young adults (8.45) and the capitellum literature. **(judgement)** No change.

## 6. Numbers for joint round 16 (`tools/research/jr15/joint_fit.py`)

1. `RELATIONS["difference"] = (17.2, 3.17, "suzuki1967edo, hong2021, duangto2020, gocha2013 (means); SD hong2021 S1 per donor (R24a), confirmed by MULTIS n 9: 18.05 +/- 3.17 (R24b)")`.
2. New unknown `s`: the ulnar styloid's tip beyond its dome along the ulna's own principal axis, applied by a ramp to the styloid's points only.
   - `s0 = 0.44` (the atlas by `r24b/elbow_wrist_ct.distal`'s jr13 rule on the ulna axis).
   - `difference = lengths0[1] − c + max(0, s − s0) − (lengths0[0] + L)`; `ulna_m1` the same.
   - New relation `"styloid": (2.55, 1.86, "MULTIS in vitro CT n 9, 4 F 5 M, 39-65 y; jr13 rule along the ulna's own axis (R24b)")`, kind `styloid`, value `s`.
3. New unknown `o` (free): the olecranon's tip region moved proximally along the ulna's axis. It changes `ulna_m1` by `+o`.
   - New relation `"olecranon_span": (27.46, 1.52, "MULTIS n 9: olecranon tip to coronoid tip along the ulna's axis (R24b)")`, with model value `23.93 + o`.
   - Expected (derived): `o ≈ 3.12`, difference 18.97 (+0.56 SD).
4. Reported, not fitted:
   - `"olecranon_projection": (29.78, 1.65)` (atlas 22.86, or 25.98 with `o`);
   - MULTIS's coronoid relation, −2.32 ± 0.94 (head-top rule) and −2.42 ± 1.12 (rim plane), both rotation-dependent;
   - radial styloid beyond the rim, 7.23 ± 1.60 (n 9) and 6.73 ± 1.35 (n 3).
5. Unchanged: `head_coronoid (0.57, 0.74)`; `variance_sd 1.5`.

## 7. Checks

- `python3 -I tools/research/r24b/check_r24b.py`: 196 of 196 match (exit 0); `out_check_r24b.txt`.
- `python3 -I tools/research/r24b/manifest.py <research-data>`: 12 of 12 match.
- `elbow_wrist_ct.py --write`: about 50 minutes; its output is `out_elbow_wrist_ct.txt`.
- `python3 tools/book/sources.py check`: ok.
- No Rust, book or proof file was touched, so the workspace tests, clippy, the book build and labcheck were not run.

## Sources

| Id | Citation | DOI | Licence | Read |
|---|---|---|---|---|
| Registered | `multis-simtk` (note extended: terms re-read, slabs), `schimmoeller2020`, `andreassen2026`, `hong2021`, `doornberg2006` (note extended: method), `vanriet2007`, `hopf2020`, `barco2017`, `giannicola2015`, `giannicola2017`, `sabo2011`, `giannicola2022lc`, `bodyparts3d-2009`, `nagaoka2002` | as registry | as registry | as registry |
| `mariotti2004` (new) | Mariotti, Facchini, Belcastro 2004, Coll Antropol 28:145 | – (hrcak.srce.hr/26935) | not stated | full (helper) |
| `baxi2025` (new) | Baxi et al. 2025, SurgiColl 3(2) | 10.58616/001c.130861 | CC BY 4.0 | full (helper) |

Leads the helper read but did not register here: Milella 2012/2014 (entheseal change by age, 484 Italians), Rouleau 2010 (no age correlation of the proximal ulna's angle), Alvi 2014 (painful spurs 14 mm, from the olecranon's back), Dalal 2007 (olecranon osteophytes in arthritic elbows), Toprak 2018 (styloid on MRI). No source measures the olecranon's projection along the ulna's axis in young adults.
