# R18f: bone as a tissue: material, mass, marrow, periosteum, entheses, and how far the arm's long bones bend

Collected on 2026-11-18 by one delegated research task (round R18, the complete arm). The model treats the humerus, ulna and radius as rigid bodies. This report gathers what the bones are made of, what they weigh, and how much they bend and twist under the arm's own muscle loads. It then answers whether the rigid treatment is justified, and where it is not. It extends `r14f-filler-tissues.md` (periosteum thickness, the bonded and sliding map), `r13c-tissue-interfaces.md` (fleshy origins on periosteum), `r12b-membranes-tendons-contact.md` (the graded enthesis as a lead) and `p5-tissue-dynamics.md` (segment masses with the tissue's mass removed). It does not repeat them.

No code, spec, register, book, plan, issue, ledger or registry file was changed, and no cargo was run. Every "computed here" number comes from `tools/research/r18f/r18f_bones.py`, using the standard library under `python3 -I` (see its README). **146 of 146 values match.**

**Labels**, as in R10a and R17:

- `full`: the methods and the passages the numbers come from were read.
- `abstract`: only the indexed abstract was read. Its numbers are leads, not model inputs.
- "Computed here": arithmetic done in the script.
- **Derived**: a value no source gives, obtained from sourced values plus a stated assumption.
- **(judgement)**: a reading of the evidence that no single source states.

**Access this round.** NCBI E-utilities returned PubMed abstracts and some PMC full texts. Europe PMC's full-text service returned HTTP 500 all session, and PMC web pages returned a CAPTCHA. Several open papers (Benjamin 2006, Moffat 2008, Apostolakos 2014) therefore stayed at abstract depth. They are listed under Access needed.

## Summary

1. **Material.** Bone here means two tissues.
   - **Cortical bone** is the dense shell. It is stiffest along the shaft and is treated as *transversely isotropic*: one stiffness along the bone and another, equal in every direction, across it.
     - Along the shaft: 17.9 ± 3.9 GPa (Reilly & Burstein) and 18.16 ± 1.88 GPa (Mirzaali), human femur (`morgan-bone-2018` Table 1, full).
     - Across the shaft: 5.65–10.1 GPa.
     - Shear modulus: 3.3 or 6.07 GPa.
     - It yields in tension at 0.67 % strain and 71.6 MPa, and fails at 93–135 MPa in tension and 154–205 MPa in compression.
     - Nothing comparable was found for the humerus, radius or ulna. The femoral values are the best-informed composite **(judgement)**.
   - **Trabecular bone** is the spongy lattice in the ends. Its modulus follows a power law of density, `E = a ρᵇ`.
     - The exponent is 1.49–2.18. The leading coefficient depends on the site, by up to about 50 % (`morgan2003`, abstract; 142 specimens).
     - No humerus coefficients were read. A study of normal humeral heads fits a power law with r² = 0.87 (`knowles2020`, abstract).
     - Strength and modulus scale with strain rate to the power 0.06 (`morgan-bone-2018`, full). At the arm's speeds that is negligible.
2. **Mass (derived; computed here).** Cortex, marrow and trabecular ends were filled into the closed atlas meshes.
   - The humerus weighs **0.224 kg** (range 0.196–0.252), the ulna **0.057** and the radius **0.058 kg**.
   - That is 12.7 %, 9.9 % and 12.3 % of the model bodies' masses, which are de Leva whole-segment masses.
   - Yellow (fatty) marrow fills the shafts: about 18 g in the humerus and about 5–6 g in each forearm bone.
   - In adults, red (blood-forming) marrow remains only in the proximal humerus (`kricun1985`, `cristy1981`, abstracts). No mass for it was read.
3. **Model inertia.**
   - De Leva's segment values are correct while soft tissue is lumped into the bones. P5 already subtracts the simulated tissue's mass. As more tissue is simulated, each body should converge on the bone masses above.
   - **One defect.** The model gives the ulna and radius bodies the same centre of mass, 1.6 mm from the pronation axis. The bones' own centroids are 54 mm apart, and the radius's lies 13.4 mm off that axis (computed here).
4. **How far the bones bend (computed here).** The numbers come from beam theory on the atlas sections and the model's muscle lines.
   - **A 2 kg object held in the hand** (daily task), upper arm vertical and forearm horizontal:
     - The humerus rotates its distal end 0.69° relative to its proximal end. The forearm bones rotate 1.22° from elbow to wrist.
     - Peak shaft strains are 625 and 920 *microstrain* (millionths of length change).
     - The hand moves **7.8 mm** from where rigid bones would put it.
   - **Maximal elbow flexion** (79.5 N·m, men, `holzbaur2007mom`) held with the arm unsupported:
     - The estimate gives 6–9° in the humerus and about 14° in the forearm. Forearm strains exceed the yield strain.
     - That cannot be right, because forearms do not yield in maximal curls. The estimate is missing the relief from the wrist and finger flexors and from the fleshy origins along the shafts. The atlas forearm may also be slender.
   - **Anchored to measured strains instead.** Human in vivo strains reach about 2000 microstrain in the tibia in vigorous running (`burr1996`, abstract). In the distal radius they reach 1345–3146 in push-ups and falls (`foldhazy2005`, abstract).
     - At 2000 microstrain the humerus shaft rotates at most 2.2° and the radius 3.0°. Mid-shaft sag is 0.9 mm.
   - **Torsion.** The humerus twists 0.20–0.24° per N·m over its shaft. That is 2° at 10 N·m and about 20° at a pitcher's 92 N·m (`sabick2004`).
     - The stiffness is 4.1–4.9 N·m/°, against 2.0 N·m/° secant (stiffness averaged up to failure) in cadaver humeri twisted to failure (`khalid2020`, abstract). That agrees in order of magnitude.
   - **Lowest bending frequency.** With the shoulder or the elbow held fixed, it is 14 Hz for the humerus and 16 Hz for the forearm.
5. **Is rigid bone justified?**
   - **Joint and muscle results: yes (judgement).**
     - Bending moves an attachment relative to its joint by about 1 mm or less in daily tasks, under 3 % of the elbow flexors' moment arms.
     - Treating bones as rigid changed knee contact variables by under 2 % in finite-element models (models built from small linked pieces) (`donahue2002`, abstract).
     - Bone flexing at 14–16 Hz is above the few hertz of voluntary movement.
   - **Hand and wrist positions: no.** Elastic bones would change them by millimetres in daily tasks and by centimetres at maximal effort. That matters for validating against motion capture and for any end-point task.
   - **Elastic bone would also change** impacts (a fall on the outstretched hand, catching), the loads shared between radius and ulna, humeral torsion in throwing, and any output that is a bone strain.
6. **Periosteum** (the bone's outer sheath).
   - The only tensile data are from sheep femur (`mcbride2011`, full), and they show strong *anisotropy* (direction dependence): 25.7 MPa along the bone, 4.4 MPa around it, after a 1.9 MPa toe region.
   - It is pre-stretched in place: it shrinks 33–47 % in length when cut free.
   - Muscle is bonded to it at fleshy origins and slides over it elsewhere. The map is in section 5.
7. **Entheses** (where tendon or muscle attaches to bone).
   - *Fibrocartilaginous* entheses pass through uncalcified and then calcified fibrocartilage into bone. Examples are the biceps on the radial tuberosity and the triceps on the olecranon.
   - *Fibrous* entheses attach through periosteum or straight to bone over large shaft areas. Examples are the brachialis and the triceps heads (`benjamin2006`, `benjamin1992`, abstracts).
   - At the model's peak forces the mean stress over measured footprints is 2.0 MPa (brachialis), 4.5–6.5 MPa (biceps) and 4.6 MPa (triceps).
     - The biceps footprint spreads the tendon's 30.6 MPa over 4.7–6.8 times its cross-section (computed here).
   - The local stress peaks inside an enthesis are a solid-mechanics question for later. The model needs the footprint area and the bonded constraint, which it has.

**Recommendation.**

- Keep bones rigid in the dynamics.
- Add three cheap things:
  - **post-processed beam strain** for each long bone, computed from the multibody section loads and checked against the in vivo strains in section 6;
  - **a bone-bending error budget** on hand position;
  - **separate ulna and radius mass properties.**
- An elastic bone is warranted for one later chapter: a few modes of a beam (a *rod* in our framework) per long bone, for impacts and for a "how much does the arm flex" lab.

## 1. Cortical and trabecular bone

### 1.1 Cortical bone: anisotropic elasticity and strength

`morgan-bone-2018` (full) Table 1, human femoral cortical bone, specimens about 1 cm across. Its sources:

- `reilly1975`: Reilly & Burstein 1975;
- `mirzaali2016`: elderly donors;
- `dong2012cortical`: transverse directions.

| Property | Longitudinal | Transverse |
|---|---|---|
| Elastic modulus | 17.9 ± 3.9 GPa (`reilly1975`); 18.16 ± 1.88 GPa (`mirzaali2016`) | 10.1 ± 2.4 GPa (`reilly1975`); 5.65 ± 1.61 circumferential, 6.49 ± 3.22 radial (`dong2012cortical`) |
| Poisson's ratio | 0.62 ± 0.26 (as printed) | 0.62 ± 0.26 |
| Shear modulus | 3.3 ± 0.4 GPa; 6.07 ± 0.57 GPa | — |
| Tensile yield | 71.56 ± 10.19 MPa at 0.67 ± 0.04 % (0.2 % offset) | — |
| Tensile ultimate | 135 ± 15.6 MPa; 92.95 ± 10.07 MPa; strain 1.9 ± 0.6 % | 53 ± 10.7 MPa |
| Compressive yield | 115.06 ± 16.36 MPa at 0.98 ± 0.09 % | 41.8–44.1 MPa at 0.83–0.84 % |
| Compressive ultimate | 205 ± 17.3; 153.59 ± 21.63 MPa; strain 1.3 ± 0.3 % | 131 ± 20.7; 63–65 MPa |
| Shear yield / ultimate | 40.95 MPa at 0.87 %; 65 ± 4.0 and 46.31 ± 5.82 MPa | — |

- **Constitutive law.**
  - Bone is linear elastic and transversely isotropic up to yield. In tension it is then bilinear, with linear hardening to fracture below 3 % strain. In compression it hardens rapidly, then softens (`morgan-bone-2018`, full).
  - Radial and circumferential properties differ little, so transverse isotropy is adequate.
  - Fatigue resistance is greater in compression than in tension. Nothing in the arm's voluntary loading approaches fatigue.
- **Computed here.**
  - Anisotropy ratio 17.9/10.1 = 1.77.
  - Compressive over tensile ultimate stress 205/135 = 1.52.
  - Yield strain over a 2000-microstrain in vivo peak: 3.35.
  - Yield stress over modulus, 71.56/18160 = 0.39 %, is below the printed 0.67 % yield strain. Yield is taken at a 0.2 % offset, so this is consistent.
- **Mismatch noted.** The printed Poisson's ratio of 0.62 is above the isotropic limit of 0.5. That is possible for an anisotropic solid, but it is probably one ratio of several. `reilly1975` itself is needed (Access needed).
- **Humerus, radius and ulna specifically.**
  - No open tensile or compression tests of arm cortical bone were found this round.
  - One lead is a hardness atlas of whole human skeletons. Vickers hardness (resistance to a diamond indenter) ranged from 24.5 HV (sacrum) to 53.2 HV (tibial shaft), and shafts were harder than metaphyses (`li2021hardness`, abstract; 3 donors). The arm values are in its full text.
  - **Best-informed composite (judgement):**
    - E_long 17.9 GPa (range 14–22);
    - E_trans 10 GPa (5.6–12);
    - G 3.3 GPa, with 6.1 as the upper alternative;
    - yield 0.67 % in tension and 0.98 % in compression.
  - These are the femoral values. Nothing found argues that arm diaphyseal bone differs by more than this spread.
- **Density.** Bone tissue is about 2.0 g/cm³ for both cortical and trabecular bone, and varies little in adults (`morgan-bone-2018`, full).
  - Cortical apparent density = 2.0 × (1 − porosity) ≈ 1.90 g/cm³ at 5 % porosity **(judgement; range 3–15 %)**.

### 1.2 Trabecular bone and the density–modulus relations

- **The relation.** `morgan-bone-2018` (full) summarises it as follows.
  - Volume fraction or apparent density explains 70–90 % of the variance in trabecular modulus and strength.
  - The modulus exponent lies between 2 and 3; strength goes as density squared.
  - Trabecular bone yields at about 0.7 % compressive strain but carries load to 50 % strain.
  - It is weaker in tension than in compression, and weakest in shear.
  - Its volume fraction runs from 60 % (femoral neck) down to under 10 % (elderly spine).
- **Site dependence.** `morgan2003` (abstract) measured 142 specimens from 61 donors (age 67 ± 15 years), on-axis.
  - The coefficients differ between sites, by up to about 50 %. The exponents do not differ significantly, at 1.49–2.18.
  - Ignoring site raised modulus errors by up to 65%.
  - The site coefficients are in the closed full text (Access needed).
  - Computed here: a 10 % fall in density lowers the modulus by 14.5–20.5 % over that range of exponents.
- **Humerus.**
  - `knowles2020` (abstract): 28 normal and 28 osteoarthritic humeral heads, micro-finite-element apparent moduli. Normal bone fits a power law (r² = 0.87); osteoarthritic bone fits more linearly (r² = 0.61). The coefficients are not in the abstract.
  - `poukalova2010` (abstract; 12 fresh-frozen humeri): modulus correlates with every micro-architectural measure.
- **Proposal (derived).** Until humeral coefficients are read:
  - Use E_trab = a ρᵇ with b = 1.8 (mid-range). Set a so that E at ρ = 2.0 g/cm³ (fully dense) equals the cortical 17.9 GPa, which gives a ≈ 5.1 GPa (g/cm³)^-1.8 (computed here).
  - Call it **derived** and check it against `knowles2020` when that is read.
  - At the judgement BV/TV of 0.15 (apparent density 0.30 g/cm³), E ≈ 0.6 GPa. That is about 3 % of cortical (both computed here).
- **Rate dependence.** Modulus and strength scale as strain rate to the power 0.06 (`morgan-bone-2018`, full, citing Carter & Hayes 1977 and Linde 1991).
  - Between 0.01/s (slow lifting) and 1/s (a fall), the modulus changes by 100^0.06 = 1.32× (computed here).
  - Viscous bone damping is irrelevant to an arm moved by muscle.

### 1.3 Cortical thickness distributions

| Bone, site | Value | Subjects | Read | Source |
|---|---|---|---|---|
| Humerus, proximal diaphysis (2 levels, radiograph) | 4.4 ± 1.0 mm; thicker at ≤ 70 y | 19 cadaver humeri | abstract | `tingart2003` |
| Humerus, proximal (average method) | 6 mm threshold rules out osteoporosis (sensitivity 93 %) | 108 patients with DXA | abstract | `mather2013` |
| Humerus diaphysis, 20–80 % of length | males thicker at every level (P ≤ 0.001); thinning proximally, plateau over the distal 50 %; 10 % thinner at 20 % in men over 40 | 58 pairs (43 M, 15 F; 18–74 y), CT | full (numbers only in Fig. 7) | `drew2019` |
| Humerus measurement sites | head diameter 15.5 (0.9) %, Tingart level 27.0 (4.1) %, Mather level 23.2 (3.8) % of length | 19 humeri, 16–73 y | abstract | `shelton2018` |
| Humerus, radius shafts in racquet players | playing arm: cortical area +12–32 %, wall thickness +5–25 %, moments of inertia +27–67 %; volumetric density unchanged | 12 male players + 12 controls, ~30 y, pQCT | abstract | `haapasalo2000` |
| Radius, ulna, 20/35/50/65 % | age-related expansion varies by direction and level | 126 living adults (78 F, 48 M), 40–80 y, pQCT | abstract | `wehrman2026` |

- **Forearm wall thickness.** No open number was found. The script uses 2.5 mm **(judgement; range 1.5–3.5)** and states the effect.
- **What the atlas gives (computed here).** The BodyParts3D bones are closed after welding:

| Bone | Envelope volume | Length | Midshaft area | Perimeter | Solid I_min / I_max | Cortical share with the wall above | Bredt J |
|---|---|---|---|---|---|---|---|
| Humerus | 155.6 cm³ | 309.4 mm | 327.0 mm² | 65.8 mm | 7291 / 10228 mm⁴ | 0.70 (4.4 mm) | 1.33 × 10⁴ mm⁴ |
| Ulna | 38.25 cm³ | 255.1 mm | 112.1 mm² | 40.3 mm | 681 / 1564 mm⁴ | 0.72 (2.5 mm) | 0.138 × 10⁴ mm⁴ |
| Radius | 39.39 cm³ | 237.6 mm | 112.9 mm² | 41.3 mm | 701 / 1600 mm⁴ | 0.74 (2.5 mm) | 0.132 × 10⁴ mm⁴ |

- **Length check.** The atlas humerus (309 mm) is within one SD of `drew2019`'s male mean biomechanical length, 298.3 ± 24.5 mm. Its midshaft equivalent diameter is 20.4 mm.
- **Forearm sections.** The ulna and radius meshes are coarse (419 and 338 welded vertices), so their sections are polygons of about 20 sides. Treat their I values as ±15 % **(judgement)**.

## 2. Marrow and the bone's mass

**Anatomy.**

- In adults the shafts hold yellow (fatty) marrow. Red (blood-forming) marrow persists in the axial skeleton and the proximal ends of the humeri and femora. Conversion runs from the ends of the shaft and from distal bones to proximal ones (`kricun1985`, abstract; the pattern is in the full text).
- `cristy1981` (abstract) built the age-dependent distribution of active marrow that ICRP uses. Its per-bone table (the upper humerus's share in adults) is in the full text (Access needed).
- The forearm bones hold no red marrow in adults **(judgement, from the conversion pattern)**.

**Densities used.**

- Yellow marrow: 0.96 g/cm³. That is the adipose value adopted in `r9-fat`; yellow marrow is mostly fat **(judgement)**.
- Mixed marrow in the ends: 1.00 g/cm³ (range 0.96–1.03) **(judgement)**.

**Mass by slabs (derived; computed here).**

- The model in each of 100 slabs along each bone:
  - cortex of thickness t on the outline (`A_c = P t − π t²`);
  - shaft (20–80 % of length): yellow marrow inside;
  - ends: a 1 mm shell **(judgement; 0.5–2 mm)** around trabecular bone at BV/TV 0.15 **(judgement; 0.08–0.30)**, the rest marrow.
- The wall tapers linearly from shaft to end over 10 % of length **(judgement)**.
- The slab volumes reproduce the mesh volumes to 0.1 %.

| Bone | Mass (central) | Cortex | Shaft marrow | All parameters low – high | % of model body mass |
|---|---|---|---|---|---|
| Humerus | 0.224 kg | 0.123 kg | 0.018 kg | 0.196 – 0.252 kg | 12.7 % |
| Ulna | 0.057 kg | 0.036 kg | 0.006 kg | ulna + radius: 0.096 – 0.133 kg | 9.9 % |
| Radius | 0.058 kg | 0.036 kg | 0.005 kg | (as above) | 12.3 % |

- **Mean densities.** The bones' mean densities come out at 1.44–1.49 g/cm³ (computed here).
- **Not checked against a weighing.** No wet weight of human humeri was found this round, so these masses have not been tested against measurement. This is the most useful missing check (Access needed: reference-skeleton tables).

## 3. Mass distribution and inertia against the model

The model's bodies carry de Leva segment values (`deleva1996`).

- That is right for a rigid-segment model, where muscle, fat and skin move with the bone.
- In the 3-D tissue simulation, P5 takes the simulated tissue's mass, first moment and inertia off the segments, so nothing is counted twice (`p5-tissue-dynamics.md` section 3.2). The removed shares are 0.628 kg (upper arm), 0.062 kg (ulna) and 0.050 kg (radius).
- What remains on each body should converge on the bone values here, plus the tissues not yet simulated.

| Quantity (computed here) | Humerus | Ulna | Radius |
|---|---|---|---|
| Bone moment about its own long axis | 0.365 kg·cm² | 0.027 kg·cm² | 0.028 kg·cm² |
| The same at uniform density over the mesh (check) | 0.365 | 0.026 | 0.027 |
| Model body's moment about that axis | 33.3 kg·cm² | 5.49 | 4.43 |

- **One defect in the forearm.**
  - `arm.json` gives `ulna` and `radius` the same centre of mass, because the forearm segment was split 0.55/0.45 by mass only.
  - The atlas bones' centroids are 54.3 mm apart.
  - The model radius's centre of mass lies 1.6 mm from the pronation axis. The radius bone's centroid lies 13.4 mm from it.
  - About the pronation axis, the model's radius body has 4.65 kg·cm²; the radius bone alone has 0.18 kg·cm².
  - Most of the forearm's soft tissue does not rotate rigidly with the radius, so neither number is the true pronation inertia.
  - The split matters for pronation–supination dynamics and for the gravity torque about the pronation axis in a horizontal forearm. The fix is to place each body's centre of mass from its own bone plus the tissue that rotates with it **(judgement)**.

## 4. How much do the long bones bend and twist?

### 4.1 Measured in humans

| Site and task | Strain | Subjects | Read | Source |
|---|---|---|---|---|
| Tibial midshaft, walking | about 670 microstrain (computed here: 2000 / 3) | 2 | abstract | `burr1996` |
| Tibial midshaft, uphill and downhill zigzag running | principal compressive and shear strains nearly 2000; strain rate up to 0.050/s | 2 | abstract | `burr1996` |
| Distal radius (dorsal metaphysis, bone staple), push-ups and falls on the hands | median peak compression 1345–3146 microstrain; falls 18,582–45,954 microstrain/s | 10 women (patients) | abstract | `foldhazy2005` |
| Ultradistal radius, finite-element models of 23 women, a 300 N palm load | 734 ± 278 energy-equivalent microstrain (227–1328); strongly lower with density (r = −0.89) | 23 women, 21–35 y | full text summarised by the fetch tool (lead) | `bhatia2014` |
| 24 in vivo studies, seven bones (none in the humerus or forearm shafts) | "mostly within the physiological zone of the mechanostat" | — | abstract | `alnazer2012` |
| Peak strains in vigorous activity across mammals | "remarkably uniform"; constant safety margins to yield | horse, dog radius and tibia | abstract | `rubin1982` |

No strain gauge has been fixed to a human humeral, ulnar or radial shaft (`alnazer2012`, abstract). Every humerus and forearm-shaft number is a model estimate.

### 4.2 Bounds anchored to measured strain (computed here)

- **Method.** A strain ε at the outer fibre, a distance c from the neutral axis, means a curvature κ = ε/c. Over the diaphysis (60 % of the length), the rotation from end to end is κL and the mid-span sag is κL²/8.
- **Why these are upper bounds.** Peak strain is local, not uniform along the shaft.

| Bone | at 1000 microstrain | at 2000 microstrain |
|---|---|---|
| Humerus (c = 11 mm, weakest direction) | 1.08°, sag 0.44 mm | 2.16°, sag 0.87 mm |
| Radius | 1.51°, sag 0.47 mm | 3.01°, sag 0.94 mm |

### 4.3 Load cases on the model's own geometry and forces (computed here)

**Set-up.**

- **Posture.** Upper arm vertical, forearm horizontal and supinated, a load W at the hand's centre of mass. The lever is 0.314 m from the elbow centre (`arm.json`).
- **The humerus** carries the moment W × 0.314 at every level, less the biceps' relief. The biceps is the only active muscle crossing the humeral shaft that inserts on the forearm.
- **The forearm** is a cantilever from the elbow. Radius and ulna share the load in parallel, in their anteroposterior plane, with brachioradialis relief.
- **Stiffness.** Each bone's stiffness profile comes from 61 atlas sections. Wall thicknesses are as in section 1.3. M/EI is integrated along each bone (the moment-area method). E is 17.9 GPa.

| Case | Humerus rotation | Humerus peak shaft strain | Forearm rotation (elbow to wrist) | Wrist deflection | Forearm peak strain | Hand displaced |
|---|---|---|---|---|---|---|
| 2 kg object (19.6 N), no relief | 0.69° | 625 | 1.22° | 2.58 mm | 920 | 7.8 mm |
| Maximal flexion (253 N; 79.5 N·m), no relief | 9.0° | 8070 | 15.8° | 33.3 mm | 11,880 | 101 mm |
| Maximal, biceps 703 N on the model's line (19 mm offset), brachioradialis 232 N | 7.5° | 6720 | 13.9° | 30.1 mm | 10,790 | 87 mm |
| Maximal, biceps at 35 mm (anatomical, judgement) + brachioradialis | 6.2° | 5570 | 13.9° | 30.1 mm | 10,790 | 80 mm |

**Reading the table.**

- **The daily case is credible.** Its strains (600–900 microstrain) sit where walking puts the tibia.
- **It is nevertheless not negligible for positions.** The hand moves 7.8 mm, about 1° per segment.
  - That is comparable to skin-marker motion-capture error. It is far larger than the sub-millimetre agreement the cartilage and joint-contact work aims for. It does not affect the joint itself, though, because the joint surfaces belong to the bone ends, which hardly deform.
- **The maximal case fails as a prediction.**
  - Its forearm strains are above the tensile yield strain (6700 microstrain) and its humeral strains near it. Healthy forearms do not yield in a maximal curl, so the estimate is wrong.
  - The likely reasons, in order **(judgement)**:
    1. **Missing muscle relief.** The wrist and finger flexors crossing the forearm are tensed to hold the load. Muscles with long fleshy origins on the shafts (FDP on the ulna, FPL on the radius, brachialis on the distal humerus) apply distributed forces that act as tension bands. The same effect is reported for the femur (Duda et al., cited in a preprint; lead only).
    2. **Posture.** Holzbaur's 79.5 N·m was measured with the arm supported. Unsupported, the shoulder flexors would limit the effort first.
    3. **Size.** The atlas subject weighs 65 kg against the 82 kg mean of Holzbaur's men. The atlas forearm bones may also be slender: a stiffness 3.6 times larger would bring the forearm peak down to 3000 microstrain (computed here).
  - The two strain-anchored rows of section 4.2 are therefore the better guide at maximal effort: **2–3° per long bone, about 1 mm sag**.
- **Axial loading.** Compression is negligible: 1 kN shortens the humeral shaft by 0.045 mm.

### 4.4 Torsion (computed here)

| Bone | Twist per N·m over the diaphysis (Bredt – polar) | At 10 N·m | At 92 N·m (`sabick2004`, pitching) |
|---|---|---|---|
| Humerus | 0.24 – 0.20° | 2.4 – 2.0° | 22 – 19° |
| Radius | 1.87 – 1.15° | — | — |

- **Bredt versus polar.** Bredt's thin-wall J (the torsion constant for a thin closed tube) is the softer estimate; the hollow polar moment is the stiffer one.
- **Humerus.** The shaft's elastic stiffness is 4.1–4.9 N·m/°.
  - Cadaver humeri twisted to failure give a secant of 2.0 N·m/°, at 54 ± 22 N·m and 26.9° (`khalid2020`, abstract; 13 pairs, with a tenodesis button). That includes the potting and the post-yield part, so the agreement in order is as expected.
  - `sabick2004` (abstract; 25 professional pitchers) puts the peak humeral axial torque at 92 ± 16 N·m, which they call 48 % of the theoretical torsional strength. That implies about 192 N·m (computed here).
  - Torsion is the one load where an elastic humerus would change a joint result by degrees: shoulder rotation in throwing.

### 4.5 Dynamics (computed here)

- **Stiffness as a spring.** As a cantilever, the humerus is a spring of 14.7 N/mm at the elbow, and the forearm bones one of 6.2 N/mm at the wrist.
- **Lowest bending frequency** with the shoulder or elbow fixed and the distal segments as a tip mass: 14 Hz for the humerus and 16 Hz for the forearm.
  - Voluntary movement and the model's activation dynamics lie below about 5 Hz, so the bones are quasi-static there.
  - Impacts excite these modes, as does the soft-tissue wobble at 5–15 Hz.
- **Sag under the arm's own weight.** With the arm horizontal, the forearm and hand's weight sags the humerus 0.97 mm.

### 4.6 Is a rigid bone justified, and where would elastic bone change results?

| Result | Effect of bone elasticity | Verdict |
|---|---|---|
| Joint angles (defined between rigid bodies) | none by definition; an "extra joint" of 0.7–1.2° per segment in daily tasks, 2–3° at maximal effort | rigid is fine; report the error |
| Muscle moment arms | attachments move ≤ 1 mm relative to the joint in daily tasks (sag 0.4–0.9 mm at 1000–2000 microstrain); under 3 % of a 35–45 mm flexor moment arm **(judgement)** | rigid is fine |
| Muscle forces from inverse dynamics | through moment arms only: under 3 % | rigid is fine |
| Joint contact pressure | whole-bone bending barely changes it (`donahue2002`, abstract: under 2 % at the knee; rigid bones with idealised constraints are worse, up to 19 %) | rigid is fine; subchondral stiffness may matter later |
| Hand position, end-point tasks | 7.8 mm (2 kg) to several cm (maximal) | **elastic, or an error budget** |
| Load sharing radius/ulna, interosseous membrane | set by the bones' relative bending and axial stiffness | **elastic** when the IOM is modelled |
| Throwing, humeral torsion | 2° at 10 N·m; tens of degrees at pitching torques | **elastic** for throwing |
| Impacts, falls on the hand | 14–16 Hz modes; strain rates of 18,000–46,000 microstrain/s | **elastic** |
| Bone strain as an output (validation, remodelling) | the quantity itself | post-process from rigid section loads |

## 5. Periosteum and where muscle is bound to it or slides over it

- **Anatomy.** The periosteum is two layers: an inner cellular cambium and an outer fibrous layer (`r14f-filler-tissues.md`; thickness measured only in aged femur and tibia, `moore2014`, abstract). Over a fibrous enthesis it becomes part of the attachment: muscle fibres insert into its collagen, which is anchored to bone (`benjamin2006`, abstract; `r13c`).
- **Mechanics** (`mcbride2011`, full author manuscript; skeletally mature sheep femora, 2-year-old ewes, 62–79 kg, tested at 0.004 mm/s).
  - **Pre-stress.** Excised samples shrank by 44–54 % in area, 33–47 % along the bone and 9–19 % around it. The periosteum is therefore stretched in place, more along the bone.
  - **Along the bone.** A toe region of 1.93 ± 0.14 MPa, then 25.67 ± 6.87 MPa to failure.
  - **Around the bone.** No toe region; 4.41 ± 1.21 MPa to failure.
  - Computed here: the stiff region is 13.3 times the toe region, and 5.8 times the circumferential stiffness. Cryopreservation made no difference.
  - **No human data were found.** Mechanically it is a pre-stretched anisotropic membrane tens of times softer than bone. In parallel with the cortex it adds nothing to bone stiffness: 25 MPa against 17.9 GPa.
- **Where muscle is bonded and where it slides (judgement, assembled from R13c, R14a, R14e, R14f, R14i and the atlas).**

| Region | Bound to periosteum (fleshy origin, fibrous enthesis) | Slides over bone or periosteum |
|---|---|---|
| Proximal humerus | — | deltoid over the greater tubercle (subacromial-subdeltoid bursa, R14e); biceps long head in the intertubercular groove (synovial sheath) |
| Humeral shaft, posterior | lateral and medial triceps heads over large areas (R14a) | radial nerve and profunda vessels in loose tissue on the spiral groove, 6.3 ± 1.7 cm (`carlan2007`, R14a) |
| Humeral shaft, anterior distal half | brachialis (fleshy, both septa) | biceps over brachialis (muscle-on-muscle, R14i), not on bone |
| Lateral and medial supracondylar ridges, epicondyles | brachioradialis, ECRL (fleshy); common extensor and flexor origins (fibrocartilaginous) | — |
| Olecranon | triceps insertion (fibrocartilaginous) | skin over the olecranon bursa (R14e) |
| Radial neck and tuberosity | supinator (fleshy, wraps the neck) | biceps tendon over the tuberosity's anterior face: bicipitoradial bursa (R14e); a sliding contact before the footprint |
| Ulna and radius shafts | FDP, FPL, APL, EPL, EPB, EI (fleshy); pronator quadratus | — |
| Pronator teres insertion (mid-lateral radius) | fibrous enthesis on the diaphysis | — |

- **Model rule (judgement).** Bond where a fleshy origin or fibrous enthesis is mapped. Elsewhere, a muscle surface over bone is a frictionless unilateral contact, as R14f row 2 and R13c already state.
  - The periosteum itself needs no element. Its pre-stretch and softness make it a kinematic interface, not a load path.

## 6. Entheses: where muscle meets bone in our model

**Two kinds** (`benjamin2006`, `benjamin1992`, `apostolakos2014`, abstracts; the classification is in their full texts).

- **Fibrocartilaginous entheses.** These are typical of tendons inserting at epiphyses and apophyses (bony knobs where tendons pull). They run through four zones: tendon, uncalcified fibrocartilage, a tidemark, calcified fibrocartilage, and bone.
  - The mineral and the fibre direction are graded across a few hundred micrometres, which is thought to reduce stress concentration (`genin2009`, abstract).
  - In the Achilles insertion, a 500 µm interface region carries local strains larger than the applied strain. Which fibres carry the load changes with the angle of pull (`rossetti2017`, abstract).
  - At the rat supraspinatus insertion, peak strain and the elastic coefficients of a quasi-linear viscoelastic model are higher at the tendon end than at the bone end (`thomopoulos2003`, abstract).
  - In bovine ACL insertions, the calcified zone is stiffer in compression than the uncalcified zone (`moffat2008`, abstract).
- **Fibrous entheses.** These attach directly to the shaft or through periosteum over large areas, as fleshy origins do.
- **The elbow** (`benjamin1992`, abstract, elderly cadavers):
  - the biceps insertion has the most uncalcified fibrocartilage;
  - the brachialis has the most calcified tissue and bone and the least fibrocartilage;
  - the triceps lies between.
- **What the model sees (computed here)**, from the model's peak forces and measured footprints (`reference/measurements/i_elbow_attachment_footprints.csv`):

| Attachment | Peak force (model) | Footprint | Mean stress | Note |
|---|---|---|---|---|
| Biceps, radial tuberosity | 703 N | 108 mm² (`athwal2007`) – 156.3 mm² (`cho2011`) | 6.5 – 4.5 MPa | the tendon itself carries 30.6 MPa over 23.0 mm² (`smart2021`); the footprint spreads it 4.7–6.8× |
| Brachialis, ulnar tuberosity | 453 N | 224.5 mm² (`kamineni2015-brachialis`) | 2.0 MPa | largely fibrous, calcified |
| Triceps, olecranon | 1621 N (three heads) | 218.2 + 138.1 mm² (`wegmann2022`) | 4.6 MPa | superficial tendinous and deep muscular parts |

- **Mechanics relevant to us.**
  - These mean stresses are well below the tendon's own failure stresses (R10b, `d_multi_tendon_failure.csv`) and far below bone's (not computed here).
  - The enthesis concentrates stress at the bone-side edge, and the grading lowers the peak. Neither changes joint moments: the load enters the bone over the footprint, whose area and centroid we already model (R7, R10b, R16).
  - Fibrocartilage forms where a tendon bends over bone near its insertion (`benjamin-ralphs-1998`). That is where the insertion angle changes with joint angle: the biceps across the tuberosity, the triceps at the olecranon.
- **Representation.**
  - **The tie:** a bonded tie over the measured footprint, which is the present plan (R12b).
  - **A wrap contact** just proximal to the footprint where the tendon passes over bone (biceps on the tuberosity), so that the line of action changes correctly with flexion and pronation.
  - **The graded zone** as a solid layer, only for a later enthesis chapter. It is a few hundred micrometres thick against our 8 mm cells.

## 7. Validation targets

1. **Bone strain at a gauge site.**
   - Radius: compression of 1345–3146 microstrain at the dorsal distal metaphysis in push-ups and falls (`foldhazy2005`).
   - 734 ± 278 microstrain at the ultradistal radius for a 300 N palm load (`bhatia2014`).
   - A post-processed beam strain for the radius under the same loads should land in these ranges.
2. **Humeral torsion.** 92 ± 16 N·m in pitching (`sabick2004`); failure at 54 ± 22 N·m and 26.9 ± 5.8° in cadavers (`khalid2020`). The beam stiffness of section 4.4 should sit between 2 and 5 N·m/°.
3. **Bone mass.** The humerus at 0.196–0.252 kg, the ulna and radius together at 0.096–0.133 kg. These need checking against a weighing (Access needed).
4. **Ulna/radius centres of mass** from their own bones: 54 mm apart, the radius 13.4 mm off the pronation axis.
5. **Contact insensitivity.** With bone elasticity switched on, elbow contact variables should change by under a few per cent (`donahue2002` analogue).

## 8. Proposed model representation and build steps

1. **Keep the bones rigid** in the multibody and tissue dynamics, as justified in section 4.6.
2. **Bone strain post-processor (beam).** For each long bone, take the joint and muscle forces from a solved frame and compute the section forces along the bone axis. Then read stress and strain from the section profile `I(x)`, `c(x)`, `J(x)`, `A(x)`. The profile comes from the atlas, as `r18f_bones.py` computes it, with wall thicknesses from section 1.3.
   - Output peak strain and site, so they can be compared with section 7 item 1.
   - Muscles with fleshy origins along the shaft must apply their force there, not at one point, or the strain is overstated (section 4.3).
3. **Error budget on positions.** Integrate `M/EI` along each bone to give the hand-position error of the rigid assumption. Report it beside every end-point result.
4. **Separate ulna and radius mass properties.** Give each bone its own centroid and inertia, plus the tissue that rotates with it. This replaces the shared centre of mass.
5. **Later, an elastic option.** Each long bone becomes a Timoshenko rod (a beam that also shears) with the measured profile, or two or three of its bending and torsion modes attached to the rigid frame. Use it for impacts, throwing and the "flexing arm" lab. Materials: E 17.9 GPa, G 3.3 GPa (6.1 alternative), cortical density 1.90 g/cm³, and composite section stiffness from the cortex plus the trabecular core (section 1.2).
6. **Entheses.** Keep the footprint ties. Add the tuberosity wrap contact for the biceps. Leave the graded zone as a documented omission.
7. **Periosteum.** No element. Bonded where mapped (section 5), contact elsewhere.

## 9. Proposed measurement rows

A proposed file `reference/measurements/l_multi_bone_tissue_r18f.csv`. Columns as in the k_ files:

```
quantity,group,value,unit,spread,spread_type,n,condition,locator,read_depth,note,source_id
cortical elastic modulus longitudinal,human femur,17.9,GPa,3.9,SD,,"specimens ~1 cm",Table 1,full,from Reilly & Burstein 1975,morgan-bone-2018
cortical elastic modulus longitudinal,human femur elderly,18.16,GPa,1.88,SD,,"specimens ~1 cm",Table 1,full,from Mirzaali 2016,morgan-bone-2018
cortical elastic modulus transverse,human femur,10.1,GPa,2.4,SD,,,Table 1,full,Reilly & Burstein,morgan-bone-2018
cortical shear modulus,human femur,3.3,GPa,0.4,SD,,,Table 1,full,second value 6.07 +/- 0.57,morgan-bone-2018
cortical tensile yield strain longitudinal,human femur,0.67,%,0.04,SD,,0.2% offset,Table 1,full,,morgan-bone-2018
cortical tensile yield stress longitudinal,human femur,71.56,MPa,10.19,SD,,0.2% offset,Table 1,full,,morgan-bone-2018
cortical compressive ultimate stress longitudinal,human femur,205,MPa,17.3,SD,,,Table 1,full,second value 153.59,morgan-bone-2018
bone tissue density,human adult,2.0,g/cm3,,,,"cortical and trabecular",section 2.2.2,full,varies little in adults,morgan-bone-2018
trabecular modulus-density exponent,"vertebra, tibia, trochanter, femoral neck",1.49-2.18,,,range,142,"61 donors, 67 +/- 15 y, on-axis",Abstract,abstract,coefficients site-specific,morgan2003
trabecular strain-rate exponent,human,0.06,,,,,"modulus and strength",section 2.2.4,full,,morgan-bone-2018
humerus proximal diaphysis cortical thickness,cadaver,4.4,mm,1.0,SD,19,radiograph two levels,Abstract,abstract,thicker at <=70 y,tingart2003
humerus biomechanical length,male,298.3,mm,24.5,SD,43,"cadaver pairs, 18-74 y, CT",Table 1,full,female 274.6 (21.1),drew2019
tibial midshaft peak strain vigorous,2 subjects,2000,microstrain,,about,2,implanted gauges zigzag running,Abstract,abstract,about 3x walking,burr1996
distal radius peak compressive strain push-ups and falls,women,1345-3146,microstrain,,median range,10,bone staple dorsal metaphysis,Abstract,abstract,,foldhazy2005
distal radius strain rate falls,women,18582-45954,microstrain/s,,range,10,bone staple,Abstract,abstract,,foldhazy2005
peak humeral axial torque pitching,professional pitchers,92,N m,16,SD,25,game situations,Abstract,abstract,48 % of theoretical strength,sabick2004
humerus torsional failure torque,cadaver with tenodesis button,54.11,N m,22.01,SD,13,1 deg/s external rotation,Abstract,abstract,26.87 +/- 5.83 deg at failure,khalid2020
periosteum axial modulus stiff region,sheep femur,25.67,MPa,6.87,SD,,"2 y ewes, 0.004 mm/s",Abstract,full,toe 1.93 +/- 0.14 MPa,mcbride2011
periosteum circumferential modulus,sheep femur,4.41,MPa,1.21,SD,,"2 y ewes",Abstract,full,no toe region,mcbride2011
periosteum axial shrinkage on excision,sheep femur,33-47,%,,range,,by aspect,Abstract,full,area 44-54 %, circumferential 9-19 %,mcbride2011
humerus bone mass (derived),BodyParts3D atlas,0.224,kg,,range 0.196-0.252,1,"slab composition model, r18f_bones.py",section 2,computed,derived,r18f
ulna bone mass (derived),BodyParts3D atlas,0.057,kg,,,1,as above,section 2,computed,derived,r18f
radius bone mass (derived),BodyParts3D atlas,0.058,kg,,,1,as above,section 2,computed,derived,r18f
```

## 10. Proposed book sections

| Title | Principle taught | Prerequisites already in the book |
|---|---|---|
| **Bone is a material, not a frame** | cortical and trabecular bone; transverse isotropy; yield and failure strains; why bones are a thousand times stiffer than muscle | the skeleton part (rigid bodies, `morgan-bone-2018` already cited there) |
| **How much does a bone bend?** | beam curvature from strain; moment-area integration; hollow sections (`1 − s⁴`); why 2000 microstrain is the measured ceiling | inertia tensor (`peraire-widnall-inertia-2009`); the joint chapters |
| **When is rigid good enough?** | error budgets: joint angles, moment arms and contact versus end-point position; quasi-static versus modal; the 14 Hz mode | the multibody and integrator chapters (P5, R14j) |
| **Where muscle meets bone** | fibrous and fibrocartilaginous entheses; footprint stress; graded interfaces; periosteum as a bonded or sliding interface | tendon and attachment chapters (R7, R10b, R12b, R13c) |

## 11. Proposed labs

| Lab | What the reader does | What it shows | Compute (WASM) |
|---|---|---|---|
| **bend-a-bone** | picks a bone, drags the load in the hand, the wall thickness and E | the bending-moment diagram, strain along the shaft, end rotation and hand error; the strain bar turns red above 2000 and above yield | about 60 sections × 400 integration steps, trivial |
| **density-to-modulus** | moves the apparent density and exponent b | E(ρ) curves for exponents 1.49–2.18; a 10 % density loss costs 14.5–20.5 % of modulus | trivial |
| **enthesis-spread** | changes the footprint area and angle of pull | mean stress at the footprint against the tendon's own; why the footprint is 5–7× the tendon's cross-section | trivial |
| **flexing-arm** (later) | toggles rigid or modal bones in a catch or impact | the 14–16 Hz ring, and that a voluntary curl barely excites it | a few modes per bone on the existing multibody: small |

## 12. Proposed Lean statements

- **Provable.**
  1. *Hollow section.* For an annulus with inner/outer ratio s in [0, 1], `I_tube / I_solid = 1 − s⁴`. That ratio is monotone decreasing in s and at least `1 − s²` (the area fraction). Pure algebra.
  2. *Moment-area bound.* If `0 ≤ M(x) ≤ M_max` and `EI(x) ≥ EI_min > 0` on `[0, L]`, the end rotation `θ = ∫ M/EI ≤ M_max L / EI_min`. That holds for integrable M (Mathlib's interval integral, monotonicity).
  3. *Strain-curvature.* For a linear-elastic Euler–Bernoulli section, outer-fibre strain `ε = κ c`. Hence with uniform κ, `θ = ε L / c`.
  4. *Power-law sensitivity.* For `0 < r < 1` and `b₂ > b₁ > 0`, `1 − r^{b₂} > 1 − r^{b₁}`. A larger exponent means more modulus lost for the same density loss.
- **Tested instead, not proved.**
  - The atlas section properties and mass composition (the script's checks).
  - The load-case estimates, which depend on muscle forces and offsets.
  - Agreement of post-processed strain with `foldhazy2005` and `bhatia2014`.

## Sources

| Proposed registry id | Citation | URL / DOI | Licence | Read |
|---|---|---|---|---|
| `morgan-bone-2018` (registered) | Morgan EF, Unnikrisnan GU, Hussein AI (2018). Bone mechanical properties in healthy and diseased states. Annu Rev Biomed Eng 20:119–143 | 10.1146/annurev-bioeng-062117-121139; PMC6053074 (author manuscript, via NCBI efetch) | author manuscript | full (Table 1, sections 2.1–2.2) |
| `reilly1975` | Reilly DT, Burstein AH (1975). The elastic and ultimate properties of compact bone tissue. J Biomech 8(6):393–405 | 10.1016/0021-9290(75)90075-5 | publisher | via `morgan-bone-2018` only |
| `mirzaali2016` | Mirzaali MJ, Schwiedrzik JJ, Thaiwichai S, et al. (2016). Mechanical properties of cortical bone and their relationships with age, gender, composition and microindentation properties in the elderly. Bone 93:196–211 | 10.1016/j.bone.2015.11.018 | publisher | via `morgan-bone-2018` only |
| `dong2012cortical` | Dong XN, Acuna RL, Luo Q, Wang X (2012). Orientation dependence of progressive post-yield behavior of human cortical bone in compression. J Biomech 45:2829–2834 | 10.1016/j.jbiomech.2012.08.034; PMC3582028 | author manuscript | via `morgan-bone-2018` only |
| `morgan2003` | Morgan EF, Bayraktar HH, Keaveny TM (2003). Trabecular bone modulus–density relationships depend on anatomic site. J Biomech 36(7):897–904 | 10.1016/s0021-9290(03)00071-x | publisher | abstract |
| `knowles2020` | Knowles NK, Kusins J, Columbus MP, Athwal GS, Ferreira LM (2020). Morphological and apparent-level stiffness variations between normal and osteoarthritic bone in the humeral head. J Orthop Res 38(3):503–509 | 10.1002/jor.24482 | stated free by the journal (not checked) | abstract |
| `poukalova2010` | Poukalova M, Yakacki CM, Guldberg RE, et al. (2010). Pullout strength of suture anchors: effect of mechanical properties of trabecular bone. J Biomech 43(6):1138–1145 | 10.1016/j.jbiomech.2009.12.007; PMC2849904 | author manuscript | abstract |
| `li2021hardness` | Li S, Wang JZ, Yin B, et al. (2021). Atlas of human skeleton hardness obtained using the micro-indentation technique. Orthop Surg 13:1417–1422 | 10.1111/os.12841; PMC8274143 | open (CC BY, to confirm) | abstract |
| `tingart2003` | Tingart MJ, Apreleva M, von Stechow D, Zurakowski D, Warner JJ (2003). The cortical thickness of the proximal humeral diaphysis predicts bone mineral density of the proximal humerus. J Bone Joint Surg Br 85(4):611–617 | 10.1302/0301-620x.85b4.12843 | publisher | abstract |
| `mather2013` | Mather J, MacDermid JC, Faber KJ, Athwal GS (2013). Proximal humerus cortical bone thickness correlates with bone mineral density and can clinically rule out osteoporosis. J Shoulder Elbow Surg 22(6):732–738 | 10.1016/j.jse.2012.08.018 | publisher | abstract |
| `shelton2018` | Shelton TJ, Steele AE, Saiz AM, Bachus KN, Skedros JG (2018). The circle-fit method helps make reliable cortical thickness measurements regardless of humeral length. Geriatr Orthop Surg Rehabil 9:2151459318818163 | 10.1177/2151459318818163 | open | abstract |
| `drew2019` | Drew AJ, Tashjian RZ, Henninger HB, Bachus KN (2019). Sex and laterality differences in medullary humerus morphology. Anat Rec 302:1709–1717 | 10.1002/ar.24138; PMC6767548 | CC BY-NC 4.0 (numbers only) | full |
| `haapasalo2000` | Haapasalo H, Kontulainen S, Sievänen H, et al. (2000). Exercise-induced bone gain is due to enlargement in bone size without a change in volumetric bone density: a pQCT study of the upper arms of male tennis players. Bone 27(3):351–357 | 10.1016/s8756-3282(00)00331-8 | publisher | abstract |
| `kontulainen2002` | Kontulainen S, Sievänen H, Kannus P, Pasanen M, Vuori I (2002). Effect of long-term impact-loading on mass, size, and estimated strength of humerus and radius of female racquet-sports players. J Bone Miner Res 17:2281–2289 | 10.1359/jbmr.2002.17.12.2281 | publisher | abstract |
| `wehrman2026` | Wehrman GJ, Gooding AF, Sylvester AD, Steadman DW, Auerbach BM (2026). Local variation in age-related cortical expansion within and between cross-sections of distal human long bones. Anat Rec | 10.1002/ar.70293 | publisher | abstract |
| `kricun1985` | Kricun ME (1985). Red-yellow marrow conversion: its effect on the location of some solitary bone lesions. Skeletal Radiol 14:10–19 | 10.1007/BF00361188 | publisher | abstract |
| `cristy1981` | Cristy M (1981). Active bone marrow distribution as a function of age in humans. Phys Med Biol 26:389–400 | 10.1088/0031-9155/26/3/003 | publisher | abstract |
| `mcbride2011` | McBride SH, Evans SF, Knothe Tate ML (2011). Anisotropic mechanical properties of ovine femoral periosteum and the effects of cryopreservation. J Biomech 44(10):1954–1959 | 10.1016/j.jbiomech.2011.04.036; PMC3742367 | author manuscript (text-mining licence) | full |
| `moore2014` (registered by R14f) | Moore SR, Milz S, Knothe Tate ML (2014). Periosteal thickness and cellularity in mid-diaphyseal cross-sections from human femora and tibiae of aged donors. J Anat 224:142 | 10.1111/joa.12133 | open | abstract |
| `burr1996` | Burr DB, Milgrom C, Fyhrie D, et al. (1996). In vivo measurement of human tibial strains during vigorous activity. Bone 18(5):405–410 | 10.1016/8756-3282(96)00028-2 | publisher | abstract |
| `foldhazy2005` | Földhazy Z, Arndt A, Milgrom C, Finestone A, Ekenman I (2005). Exercise-induced strain and strain rate in the distal radius. J Bone Joint Surg Br 87(2):261–266 | 10.1302/0301-620X.87B2.14857 | publisher | abstract |
| `bhatia2014` | Bhatia VA, Edwards WB, Troy KL (2014). Predicting surface strains at the human distal radius during an in vivo loading task: finite element model validation and application. J Biomech 47(11):2759–2765 | 10.1016/j.jbiomech.2014.04.050; PMC4248607 | author manuscript | full text, read through a fetch-tool summary (lead) |
| `alnazer2012` | Al Nazer R, Lanovaz J, Kawalilak C, Johnston JD, Kontulainen S (2012). Direct in vivo strain measurements in human bone: a systematic literature review. J Biomech 45(1):27–40 | 10.1016/j.jbiomech.2011.08.004 | publisher | abstract |
| `rubin1982` | Rubin CT, Lanyon LE (1982). Limb mechanics as a function of speed and gait: a study of functional strains in the radius and tibia of horse and dog. J Exp Biol 101:187–211 | 10.1242/jeb.101.1.187 | free (JEB archive) | abstract |
| `sabick2004` | Sabick MB, Torry MR, Kim YK, Hawkins RJ (2004). Humeral torque in professional baseball pitchers. Am J Sports Med 32(4):892–898 | 10.1177/0363546503259354 | publisher | abstract |
| `khalid2020` | Khalid MA, Morris RP, Black N, Maassen NH (2020). Biomechanical evaluation of humerus fracture after subpectoral biceps tenodesis with interference screw versus unicortical button. Arthroscopy 36(5):1253–1260 | 10.1016/j.arthro.2019.10.034 | publisher | abstract |
| `donahue2002` | Donahue TLH, Hull ML, Rashid MM, Jacobs CR (2002). A finite element model of the human knee joint for the study of tibio-femoral contact. J Biomech Eng 124(3):273–280 | 10.1115/1.1470171 | publisher | abstract |
| `benjamin2006` (proposed by R13c, R14a) | Benjamin M, Toumi H, Ralphs JR, Bydder G, Best TM, Milz S (2006). Where tendons and ligaments meet bone: attachment sites ('entheses') in relation to exercise and/or mechanical load. J Anat 208(4):471–490 | 10.1111/j.1469-7580.2006.00540.x; PMC2100202 | open (free at the journal) | abstract |
| `benjamin1992` (registered) | Benjamin M, Newell RL, Evans EJ, Ralphs JR, Pemberton DJ (1992). The structure of the insertions of the tendons of biceps brachii, triceps and brachialis in elderly dissecting room cadavers. J Anat 180:327–332 | PMID 1506288 | open scan | abstract |
| `apostolakos2014` | Apostolakos J, Durant TJ, Dwyer CR, et al. (2014). The enthesis: a review of the tendon-to-bone insertion. Muscles Ligaments Tendons J 4(3):333–342 | PMC4241425 | open | abstract |
| `rossetti2017` | Rossetti L, Kuntz LA, Kunold E, et al. (2017). The microstructure and micromechanics of the tendon–bone insertion. Nat Mater 16:664–670 | 10.1038/nmat4863 | publisher | abstract |
| `thomopoulos2003` | Thomopoulos S, Williams GR, Gimbel JA, Favata M, Soslowsky LJ (2003). Variation of biomechanical, structural, and compositional properties along the tendon to bone insertion site. J Orthop Res 21(3):413–419 | 10.1016/S0736-0266(03)00057-3 | publisher | abstract |
| `moffat2008` | Moffat KL, Sun WH, Pena PE, et al. (2008). Characterization of the structure–function relationship at the ligament-to-bone interface. PNAS 105(23):7947–7952 | 10.1073/pnas.0712150105; PMC2430342 | open | abstract |
| `genin2009`, `benjamin-ralphs-1998` (registered) | see `reference/sources/simulation-methods.toml` | — | — | abstract / registry |
| Registered and reused | `holzbaur2007mom`, `deleva1996`, `smart2021`, `athwal2007`, `cho2011`, `kamineni2015-brachialis`, `wegmann2022`, `carlan2007`, `bodyparts3d-2009` | see the registry | — | as registered |

## Access needed

| Citation | DOI / URL | What it would give us | Who to ask |
|---|---|---|---|
| Reilly & Burstein 1975 | 10.1016/0021-9290(75)90075-5 | the full set of anisotropic constants (all five transversely isotropic constants, the Poisson's ratios) and their specimen data | library (Elsevier) |
| Morgan, Bayraktar, Keaveny 2003 | 10.1016/s0021-9290(03)00071-x | site-specific coefficients `a` of `E = a ρᵇ` | library (Elsevier) |
| Knowles et al. 2020 | 10.1002/jor.24482 | humeral-head density–modulus coefficients (normal bone) | stated free at Wiley; open by hand |
| Haapasalo 2000; Kontulainen 2002 | 10.1016/s8756-3282(00)00331-8; 10.1359/jbmr.2002.17.12.2281 | measured humeral and radial shaft areas, wall thickness and I_min/I_max, to check the atlas sections (the forearm stiffness factor of section 4.3) | library |
| Drew et al. 2019, Fig. 7 data | PMC6767548 | humeral cortical thickness at 20–80 % of length by sex | authors (Bachus lab, University of Utah) |
| Wehrman et al. 2026 | 10.1002/ar.70293 | radius and ulna cortical geometry at 20/35/50/65 % (replaces the 2.5 mm judgement) | library |
| Cristy 1981; ICRP Publication 89 (reference skeleton) | 10.1088/0031-9155/26/3/003; icrp.org | red marrow in the upper humerus; reference skeletal and marrow masses, to test the derived bone masses | library; ICRP (free with registration) |
| Burr 1996; Földhazy 2005; Al Nazer 2012 | as above | per-subject, per-activity strains and gauge sites | library |
| Benjamin 2006; Apostolakos 2014; Moffat 2008 | PMC2100202; PMC4241425; PMC2430342 | enthesis zone thicknesses and moduli; the arm-specific classification (open, but blocked to automated fetching this session) | open by hand |
| A direct weighing of fresh human humerus, ulna and radius | — | the missing check on section 2's masses | anatomy department or body-donation programme |
