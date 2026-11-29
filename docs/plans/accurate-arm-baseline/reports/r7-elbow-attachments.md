# R7 — Where the elbow muscles' pull reaches bone, and what the bodies must be judged against

Collected 2026-11-14 by a delegated literature task, before the engineering round that will change how a deformable muscle body passes its pull to bone. Every number below was read in the source named, at the depth recorded for it in the registry (`reference/sources/elbow-attachments.toml`, and the existing entries `murray1995`, `murray2000`, `murray2002`, `ettema1998`, `pappas2002`, `nelson2016`, `herbert1995`, `rudroff2008`, `hallock2018`, `hodges2003`, `wiegner1986`, `eby2015`, `blemker2005`, `gray1918`): `full` (body text and tables read in the source), `abstract` or `registry`. A value from an abstract is a lead, not a target (`reference/sources/README.md`). Inferences of this report's own are marked **(inference)**. No code, chapter, model or plan file was changed.

| Table | Contents |
|---|---|
| `i_elbow_attachment_footprints.csv` | Q1: origin and insertion footprints, tendon and aponeurosis lengths of the eight muscles (cadaveric and imaging studies) |
| `i_elbow_in_vivo_leverage_thickness_passive.csv` | Q2–Q4: moment arms measured in living people, thickness under contraction, slack angles, passive elbow stiffness and torque, the lateral triceps tendon |
| `i_elbow_fe_muscle_models.csv` | Q5: what published finite-element muscle models used and reported (constants, fixation, contact, lever arms, passive forces) |
| `i_elbow_body_targets.csv` | The targets of section 6, each with the sources it rests on and whether it is measured or inferred |

Cadaver moment arms already in the repository are not copied again: `a_murray2000_table2_elbow_muscle_summary.csv`, `a_murray2002_table3_peak_moment_arms.csv`, `a_ettema1998_table2_elbow_forearm_moment_arms.csv`, `a_murray1995_*`. Pappas' biceps shortening is in `f_pappas2002_biceps_shortening.csv`.

## Summary

The three faults measured on the bodies all have a published counterpart, and each points the same way:

- **Leverage.** In cadavers the brachialis moment arm peaks at 26 ± 3 mm (range 21–30 mm, 10 specimens) near 88° of flexion (`murray2000`, `murray2002`), and even its most distal fibres keep 17–24 mm at 95° (`ettema1998`, 3 specimens). Its 8–12 mm attachment moment arm, and a resultant on the extending side at 110°, are therefore not anatomical. The biceps' 34.9 mm at 90° is 7 mm below the lowest of ten cadavers (42–54 mm). The line muscles (26.8 and 48.1 mm) are inside the measured ranges.
- **Passive force.** The relaxed elbow comes to rest near 107 ± 10° with a passive stiffness of only 0.40–1.8 N·m/rad (`wiegner1986`, abstract), and the biceps is slack at any flexion beyond about 95° (`lacourpaille2013`). A relaxed lateral head pulling 117 N at 90° and 212 N at 110° would alone produce about 2–4 N·m of extending torque that nothing in the relaxed arm opposes **(inference)**. The published finite-element model that calibrated its pre-stretch reports 16.5–35.8 N of passive triceps force (`avci-rohrle-2024`); the one that did not reports 365–508 N (`sprenger2015thesis`).
- **Shape.** The biceps' uniform 21 % shortening contradicts the 7 % and 26 % that Pappas measured at two places along it (`pappas2002`, already registered).

The finite-element literature read (section 5) does not bind a muscle wherever it lies near bone. Every model read fixes only a defined **footprint**, taken from anatomy and imaging, or fixes the **end face of the tendon**, and lets the rest of the muscle slide in frictionless contact. Where a model computed leverage from the resultant of the force at the attachment face rather than from length change (`sprenger2015thesis`), its biceps lever arm came out 2.5 times smaller, about 13.5 mm against 27–41 mm. That is the same failure as the bodies show here. A 10 mm shift of a footprint changed a shoulder muscle's moment arm by up to 19 mm (`hoffmann2020`).

**Recommendation in one line:** bind each body to bone only over the published footprint of its tendon (section 1), deliver its pull through a tendon or aponeurosis that is stiffer than the muscle, let the rest of the body slide in contact with bone and with the brachialis, and judge leverage both by length change and by the line of the attachment force against the measured ranges of section 6.

## 1. Where and how the tendons attach

All specimens are cadaveric unless marked *in vivo*. Means ± SD unless stated. The full set (96 rows) is in `i_elbow_attachment_footprints.csv`.

### Brachialis

| Quantity | Value | n | Source (read) |
|---|---|---|---|
| Ulnar footprint, surface length | 33.3 ± 3.7 mm (22.6–40.1); men 35.6, women 31.2 | 23 (embalmed, 3D digitiser) | `kamineni2015-brachialis` (full), Tables 2–3 |
| Ulnar footprint, surface width | 9.6 ± 2.3 mm | 23 | same |
| Ulnar footprint, surface area | 224.5 ± 67.1 mm² (128–398) | 23 | same |
| Shape | proximally narrow, distally wide in 30 of 50; the reverse in 15 | 50 | same |
| Deep fibres attached directly to the anterior capsule | 19 of 50 | 50 | same, Discussion |
| Insertion length, most proximal to most distal | 27.9 ± 2.1 mm | 11 (fresh-frozen) | `cucchi2022` (full) |
| Bony insertion length | 26.3 mm | 20 | `cage1995` (abstract) |
| **Coronoid tip to proximal margin of the bony insertion** | **11 mm** | 20 | `cage1995` (abstract) |
| Coronoid tip to the anterior capsule's insertion | 6.4 mm | 20 | `cage1995` (abstract) |
| Two distinct distal tendons on MRI | 25 of 30 volunteers (*in vivo*) | 30 | `tagliafico2013` (full) |
| Tendon cross-section at insertion | deep head 8.3 ± 3.1 mm²; superficial head 4.8 ± 2.2 mm² | 3 | `tagliafico2013` (full) |

- **Heads.**
  - Leonello 2007 (`leonello2007`, abstract, 11 limbs): two heads in every limb. The larger superficial head arises more proximally on the anterolateral humerus and inserts by a thick round tendon on the **ulnar tuberosity**. The smaller deep head is fan-shaped and inserts by an **aponeurosis on the coronoid process**.
  - Tagliafico 2013 (full, 3 cadavers) and Sanal 2009 (`sanal2009`, abstract, MRI): the superficial head inserts distal to the deep head; the deep head inserts more broadly, over the tuberosity and the coronoid.
  - Ma and Chang 2011 (`ma-chang-2011`, abstract, 8): the deep head inserts as a medial aponeurosis, a lateral aponeurosis and fibres directly on bone.
  - Kamineni 2015: on the bone the two heads form one blended footprint, mostly medial to the line from olecranon tip to coronoid tip.
- **Distance from the joint.** Only Cage 1995 (abstract) gives it: the bony footprint runs from about 11 to 37 mm distal to the coronoid tip **(sum: inference)**, and the capsule lies between the tip and the footprint. No source gives the distance of either head's footprint from the **flexion axis**.
- **Origin.** Gray (`gray1918`, p. 444): the lower half of the front of the humerus, to within about 2.5 cm of the articular margin. No quantitative origin footprint was found.
- **Disagreements.**
  - Ilayperuma 2019 (`ilayperuma2019`, abstract, 240 limbs) pairs the heads the other way: superficial to the coronoid, deep to the tuberosity.
  - Footprint length ranges from 21.8 mm (Ma and Chang) to 44 mm (Leonello). Both values were seen only as quoted in Kamineni 2015 Table 1, so neither is taken.

### Biceps brachii

| Quantity | Value | n | Source (read) |
|---|---|---|---|
| Footprint start, distal to the radial-head articular margin | 23 mm | 15 | `athwal2007` (abstract) |
| Footprint length × width | 21 × 7 mm; 20.5 ± 2.0 × 9.7 ± 1.3 mm; 22 × 7 mm; 18.7 × 3.7 mm | 15; 25; 30; 20 | `athwal2007`, `cho2011`, `forthman2008`, `hutchinson2008` (abstracts) |
| Footprint area | 108 mm² (long head 48, proximal; short head 60, distal); 156.3 ± 29.4 mm² (long 71.4 ± 11.3, short 88.3 ± 24.1); long 59 ± 15, short 94 ± 44 mm² | 15; 25; 6 | `athwal2007`, `cho2011`, `jarrett2012` (abstracts) |
| Radial tuberosity | 22 ± 3 × 15 ± 2 mm; the footprint covers 63 % of its length | 178 dry radii, 18 elbows | `mazzocca2007` (abstract) |
| Arc of the footprint about the radius | 59° (15–100) | 30 | `forthman2008` (abstract) |
| Tendon in two separable parts | 10 of 17; 48 %; 41 % | 17; 25; 17 | `eames2007`, `cho2011`, `dirim2008` (abstracts) |
| External tendon, myotendinous junction to tuberosity | 69 mm (SD 6.7 in the text, 8.67 in Table 2; 47–92); women 64, men 71 | 85 (*in vivo* MRI, arm overhead) | `beeler2021` (full) |
| Bellies separate until | about 7.5 cm above the elbow joint | — | `gray1918` (full), pp. 443–444 |
| Bicipital aponeurosis, length | 4.5–6.2 cm | 58 | `caetano2018` (full) |
| Bicipital aponeurosis, width | 0.5–2.6 cm; 15.7 mm at its start; median 18 mm (6–34) | 58; 16; 279 (*in vivo* MRI) | `caetano2018` (full), `joshi2014` (abstract), `balaban2023` (abstract) |
| Bicipital aponeurosis, thickness | median 0.7 mm (0.4–1.8) | 279 (*in vivo* MRI) | `balaban2023` (abstract) |

- **The aponeurosis changes the biceps' leverage, by an unsettled amount and sign.** Miller 2025 (`miller2025`, abstract, 10 specimens) found that the intact aponeurosis raises the flexion moment arm below 40° and lowers it beyond 80°, by more than 50 % at some angles. Snoeck 2021 (`snoeck2021`, abstract) reports that it increases the lever arm. Neither prints values in the abstract. Murray's 42–54 mm was measured on the tendon. Whether the aponeurosis was intact there was not re-read.
- **Width disagrees between studies** (3.7 to 9.7 mm), with measurement method (fresh against embalmed, calliper against digitiser).

### Triceps brachii

| Quantity | Value | n | Source (read) |
|---|---|---|---|
| Footprint, total | crescent 53.4 mm wide (38.2–70.3), 16.6 mm high (10.9–21.2), 524 mm² (323–743); medial part 274, lateral part 250 mm² | 22 | `kamineni2024` (full) |
| Superficial (tendinous) insertion | 218.2 ± 41.2 mm², height 12.0 ± 1.5 mm | 82 (embalmed) | `wegmann2022` (full), Table 1 |
| Deep (muscular) insertion, between capsule and tendon | 138.1 ± 30.2 mm², height 5.5 ± 1.3 mm | 82 | same |
| Posterior capsule on the olecranon | 159.3 ± 30.2 mm², height 7.4 ± 1.5 mm | 82 | same |
| Olecranon height × width | 26.7 ± 2.3 × 25.3 ± 2.4 mm | 82 | same |
| Order at the olecranon tip, proximal to distal | capsule 9.4 ± 1.6, a small deep muscle bundle 7.6 ± 0.9, common tendon 9.6 ± 1.5 mm | 10 | `yamamoto2026` (full), Table 1 |
| Olecranon tip to tendon footprint | 14.8 mm; footprint 20.9 × 13.4 mm; tendon 6.8 mm thick at insertion | 36 | `keener2010` (abstract) |
| Footprint area | 466 mm² | 27 | `yeh2010` (abstract) |
| Free tendon of long and lateral heads, olecranon tip to the first muscle–tendon junction | 40 ± 15 mm | 54 (embalmed, elbow 90°) | `wahlers2026` (full) |
| Medial and lateral aponeuroses from the olecranon tip | 150 ± 17 and 115 ± 18 mm | 54 | `wahlers2026` (full) |
| Lateral-head tendon, olecranon to its distal muscle–tendon junction | 108 ± 14 mm (78–125) | 9 (*in vivo* ultrasound, 90°) | `murata2008` (full), Table 1 |

- **Fleshy fibres on bone.** Only the long head reaches bone through a true central tendon. The medial and lateral heads insert as muscle on bone, under a superficial aponeurosis (Kamineni 2024, full). Madsen 2006 (`madsen2006`, abstract) also describes the medial head as inserting separately, deep and muscular, and Wegmann 2022's deep insertion is that part.
- **One insertion or two.** Belentani 2009 (`belentani2009`, abstract) found a bipartite appearance on MRI but a single insertion on histology. On in vivo MRI, Negrão 2026 (`negrao2026`, full) classified 35 of 44 as single.
- **Disagreement on tendon length.**
  - Wahlers measured 40 ± 15 mm to the first visible muscle–tendon junction in fixed cadavers.
  - Murata measured 108 ± 14 mm in vivo, to the junction of the lateral head's fascicles with their aponeurosis.
  - **(inference)** The two measure different things: free tendon against free tendon plus aponeurosis. The lateral aponeurosis (115 ± 18 mm, Wahlers) matches Murata's value.
- **Origins.** No quantitative origin footprint was found. From Gray (p. 444):
  - long head: the infraglenoid tuberosity;
  - lateral head: the posterior humerus between the insertion of teres minor and the radial groove;
  - medial head: the posterior humerus from the insertion of teres major to within about 2.5 cm of the trochlea;
  - the tendon begins about the middle of the muscle as two aponeurotic laminae (pp. 444–445).

### Brachioradialis, pronator teres, extensor carpi radialis longus

| Quantity | Value | n | Source (read) |
|---|---|---|---|
| ECRL humeral origin area | 451.2 mm² (95 % CI 363.5–538.8) | 10 (fresh-frozen, male) | `bernholt2020` (full), Table 2 |
| ECRL origin, most proximal and most distal points from the lateral epicondyle | 50.8 and 16.9 mm | 10 | same |
| Lateral epicondyle to radiocapitellar joint line | 20.8 mm | 10 | same |
| Brachioradialis insertion | starts 17 mm from the radial styloid tip, extends 15 mm proximally, 11 mm wide | 18 | `koh2006` (abstract) |
| Pronator teres | humeral head also from the medial intermuscular septum in 72 %; ulnar head present in 86 %; head lengths about 135 and 94 mm | 50 | `olewnik2018` (full) |

- Not found: footprint sizes of the brachioradialis origin, the pronator teres insertion and the ECRL insertion. Their locations come from Gray (pp. 446, 451, 452).
- Olewnik's Table 1 labels the 135 mm head "radial head"; it is probably the humeral head, and the paper does not say.
- Murray 2000 (`a_murray2000_table2_elbow_muscle_summary.csv`, cadaver, full) already gives tendon lengths: brachioradialis 16.9 ± 1.7 cm, ECRL 24.8 ± 1.0, pronator teres 12.0 ± 1.6, brachialis 11.6 ± 1.3 cm. How Murray defined "tendon length" (free tendon only, or with the aponeurosis) was not re-read for this report, so those values are not compared with the free-tendon lengths above.

## 2. Measured moment arms the bodies must meet

### Cadaveric tendon excursion (already registered, read in full)

| Muscle | Peak moment arm, mm (Murray 2000/2002, 10 specimens, mean ± SD, range) | Angle of peak, ° flexion | Ettema 1998 at 95°, mm (3 specimens) |
|---|---|---|---|
| Brachialis | 26 ± 3 (21–30) | 88 (76–102) | distal fibres 17–24; intermediate 30–40; proximal 38–58 |
| Biceps brachii | 47 ± 4 (42–54) | 88 (80–93) | long head 45–62; short head 46–59 |
| Brachioradialis | 77 ± 7 (70–90) | 108 (100–118) | distal 50–75; proximal 76–116 |
| Extensor carpi radialis longus | 32 ± 5 (26–45) | 106 (99–115) | 20–36 |
| Pronator teres | 17 ± 3 (13–20) | 100 (94–113) | 17–25 |
| Triceps brachii | 23 ± 3 (18–28), extension | 44 (31–62) | long head 18–29; lateral head 21–30; medial head 19–30 |

- Murray: forearm neutral, unembalmed specimens, moment arm = d(tendon excursion)/d(angle) over 20–120°; average over that range: brachialis 21 ± 3, biceps 37 ± 3, triceps 20 ± 2 mm (`a_murray2000_table2_elbow_muscle_summary.csv`).
- Ettema: embalmed specimens with the muscles replaced by strings along segments of each muscle; valid only over 70–120°. Its angle convention is ambiguous (the existing table records this). Its value here is that it separates **regions of one muscle**: the brachialis fibres that insert nearest the joint have about half the moment arm of its proximal fibres, but none falls below about 14 mm anywhere in 70–120°.
- Murray 2002: the peak moment arm is predicted by the shortest distance from the flexion axis to the muscle's attachment sites (peak = 0.957 Ds + 0.162 cm, six muscles pooled, r² = 0.97 as printed in Fig. 2; `a_murray2002_scaling_relations.csv`). This is the published link between where a footprint is and how much leverage it gives.

### In living people

| Source | Read | n | What was measured | Values |
|---|---|---|---|---|
| `sugisaki2010` | abstract | 18 | Triceps moment arm on sagittal MRI, centre of the trochlea to the line through the centre of the tendon, at 30, 50, 70, 90 and 110° | 23.9 ± 1.4 mm at 30°, falling to 17.4 ± 1.3 mm at 110°; correlated with the triceps' maximal cross-section (r = 0.55–0.80) |
| `sugisaki2015` | abstract | 11 | Triceps moment arm before and after 12 weeks of training | Cross-section +33.6 ± 11.9 %; the moment arm changed much less than the cross-section relation predicted |
| `akagi2012` | abstract | 10 | Biceps, brachialis and brachioradialis moment arms on sagittal MRI at 50, 80, 110°, at rest and at 20 % and 60 % MVC | No numbers in the abstract. Moment arms rose with contraction in most conditions, most at the flexed angles, attributed to thickening |
| `akagi2014` | abstract | 9 | Distal biceps moment arm and flexor thickness at seven levels, 80°, rest and 60 % MVC | Only thickening near the muscle–tendon junction (60 mm distal to 60 % of upper-arm length) tracked the moment-arm increase |

- The in vivo triceps values (17–24 mm) agree with the cadaver ones (18–28 mm), with the moment arm falling as the elbow flexes.
- **Contraction does not shorten flexor moment arms; it lengthens them** (Akagi 2012, abstract), and the lengthening is tied to thickening of the flexors near the distal biceps tendon (Akagi 2014, abstract). A body whose activated belly sinks toward the humerus moves the wrong way.
- **The distance of a muscle's centroid line from the axis at stated angles** was not found in any source that could be read. An 1981 (`an1981`, not read) is reported to give centroid lines from serial sections; Kawakami 1994 (`kawakami1994`, abstract) used MRI moment arms but prints none in its abstract.

## 3. Muscle thickness in front of and behind the elbow

| Source | Read | n | Condition | Values |
|---|---|---|---|---|
| `shi2008` | full (abstract numbers only) | 7 men | Biceps-to-humerus thickness, transverse ultrasound with a stand-off so the tissue is not pressed, 90° flexion, ramp to MVC | Normalised torque : normalised thickness change 9.79 ± 3.01, i.e. about 10 % thicker at MVC **(inference)**; brachialis pennation rises about 50 % **(inference from 2.02 ± 0.53)** |
| `rudroff2008` (registered) | abstract | 10 | Brachialis and brachioradialis thickness during a sustained 20 % MVC contraction | Brachialis 27.7 ± 5.7 → 30.9 ± 3.5 mm; brachioradialis 22.8 ± 4.8 → 25.5 ± 3.4 mm; angle not in the abstract |
| `herbert1995` (registered) | full | 8 | Brachialis pennation, relaxed and at MVC, 90° | 9.0 ± 2.0° relaxed, independent of elbow angle; 22–30° at MVC |
| `hallock2018` (registered) | full | 1 man | Volumetric ultrasound of the biceps at 30, 60, 90°, supported and loaded | Largest cross-section 46 % of muscle length from the proximal end; up to 54 % more cross-section under load; thickness change "on the order of 0.4 cm" and noisy |
| `akagi2014` | abstract | 9 | Axial MRI thickness at seven levels, 80°, rest and 60 % MVC | No numbers in the abstract |
| `hodges2003` (registered) | abstract | — | Biceps and brachialis thickness against % MVC | Values not read (paywalled) |

- No source read gives the **absolute** anterior or posterior tissue depth at the elbow at stated angles, relaxed and contracted. The open route to it is the OpenArm volumetric ultrasound data set (`openarm_simtk`, ten subjects, biceps, brachialis and humerus segmented in part), from which it would have to be computed.
- What the sources do settle **(inference)**: the brachialis is a thick layer (about 28 mm in the one in vivo value read) lying between the humerus and the biceps over the distal arm, and it thickens and steepens when it contracts. A biceps body allowed to rest on the humerus has lost that layer; the 13 mm by which its pull lies closer to the axis than the line muscle's is of the order of the brachialis' thickness.

## 4. Passive resistance of the relaxed elbow

| Source | Read | n | Values |
|---|---|---|---|
| `wiegner1986` (registered) | abstract | 19 normal | Passive stiffness 0.40–1.8 N·m/rad, scaling with arm volume (r = 0.85); the relaxed elbow comes to rest at 107 ± 10° with no external torque (convention not in the abstract) |
| `given1995` | abstract | controls and stroke | Passive elbow torque–angle loop linear, much less stiff than the ankle, independent of speed; no numbers in the abstract |
| `ellis2023` | full | about 7 non-paretic arms | Torque zeroed at 90° flexion; mean over 90°–30° flexion 0.82 ± 0.88 N·m (paretic 1.63 ± 1.49); rises as the elbow extends. Not a healthy population |
| `lacourpaille2013` | full | 10 men | Biceps slack angle: long head 95.5 ± 6.3°, short head 95.3 ± 8.2° of flexion; passive tension only when more extended |
| `eby2015` (registered) | full | 45 aged 20–29 | Relaxed biceps shear modulus 5.23 ± 1.86 kPa at 90°, 16.13 ± 4.51 kPa fully extended |
| `nelson2016` (registered) | full | 11 | Relaxed lateral-triceps fascicles (distal half) shorten 1.53 ± 0.19 cm (SE) as the elbow extends from 80° to 25°; longest subject mean 7.53 cm |
| `murata2008` | full | 9 men | Lateral-triceps free tendon 108 ± 14 mm from olecranon to muscle–tendon junction at 90°; tendon stiffness 83 ± 22 N/mm; strain at MVC 8.2 ± 1.7 % |

- **No measured passive torque curve of healthy elbows over the full range** could be read. Wiegner 1986 and Given 1995 are scans that PMC serves only after a browser check; Hayes and Hatze 1977 (`hayes1977`) is closed.
- **Nothing found apportions passive elbow torque to the extensors directly.** No in vivo sarcomere length of any triceps head against elbow angle was found; the only triceps sarcomere figure in the registry is Murray 2000's *assumed* 2.1 µm at 10° of flexion.
- **What the evidence implies for a relaxed triceps of 100–200 N (inference):**
  1. With the elbow resting at 107 ± 10° and a stiffness of at most 1.8 N·m/rad, the net passive torque at 90° or 110° is at most about 0.5–0.9 N·m.
  2. At 110° the biceps is slack (Lacourpaille), and the brachialis is shorter still, so little flexor tension can balance an extensor pull there.
  3. At a triceps moment arm of 17–20 mm (Sugisaki, Murray), 0.5–0.9 N·m corresponds to a total passive triceps force of about 25–50 N, and for the lateral head alone (about a third of the triceps by cross-section: the 0.322 share that `murata2008` takes from Kawakami 1994) about 10–20 N.
  4. The body's 117 N (90°) and 212 N (110°) would give 2.3–3.7 N·m by themselves, three to seven times that bound. The line muscle's 22 and 27.5 N are within the bound for the whole triceps and at the edge of the bound for the lateral head.
  5. Relaxed lateral-triceps fascicles at 80° are at most 7.5 cm (Nelson), against an optimal fascicle length of 9.3 cm in cadavers (`murray2000`). Extrapolating Nelson's slope to 110° adds about 0.8 cm. The fascicles thus stay below optimal length, where passive fibre force is small.

## 5. How published finite-element muscle models transmit force to bone

| Model | Read | Tendon and aponeurosis | Fixation to bone | Contact | Leverage, and how it was checked |
|---|---|---|---|---|---|
| `blemker2005`, biceps long head | full | Same solid as muscle with stiffer constants (Table 2: G 5×10⁴ Pa against 5×10² Pa for muscle, K 10⁸ Pa) | No bones: proximal end held axially, distal end pulled 4 cm (Sec. 2.3) | None | None; strains checked against Pappas |
| `blemker-delp-2005`, hip muscles | full | Tendon regions in the mesh at 100 times the muscle's shear moduli | "The nodes in the origin and insertion areas ... attach rigidly to their corresponding bone"; areas from MRI and anatomy (p. 666) | Frictionless penalty contact, muscle–bone and muscle–muscle | Per fibre, dl/dθ of a polynomial fit; against tendon-excursion data and MR surfaces (errors 1.7–5.2 mm, Table 1) |
| `blemker-delp-2006`, quadriceps | methods | Aponeurosis given tendon's constants | Footprints | Penalty contact including the patella | Centreline path |
| `webb2014`, deltoid and rotator cuff | full | Muscle and tendon in one continuous mesh | "Rigidly attaching the element faces of the tendon to the bone surface" | Penalty (0.1) with augmented Lagrangian; bone master over muscle, deeper muscle master over superficial | Per fibre dl/dθ at 10–30 % activation, against cadaver data and the Holzbaur line model |
| `sprenger2015thesis`, Stuttgart biceps and triceps | chapters 7, 9, 10, 11 | Stiffer tendon material with a transition zone; triceps aponeurosis a central row of elements | Distal tendon end-face nodes fixed to the forearm; proximal face held axially with a few central nodes fixed | Frictionless penalty contact with the humerus only; nothing between biceps and humerus | Two lever arms: tendon displacement (biceps 27–41 mm, triceps about −20 mm) and the line of the resultant end-face force (biceps 10–15 mm, triceps −30 to −8 mm, changing sign beyond 130°); they move the predicted equilibrium angle by 40°; neither compared with measurements |
| `rohrle2017` | abstract | — | — | Muscle–humerus contact force up to 71 % of muscle force | — |
| `avci-rohrle-2024`, five elbow muscles | full | Muscle, transition zone and tendon in one law | "Tight contact" of the end regions with bone | Mortar contact, muscle–muscle and muscle–bone; two 1 mm shell bands (E 100 MPa) hold biceps and brachioradialis, which otherwise "bend unnaturally" | No moment arms; reached 80.2° of motion against 150° |
| `teran2005`, 30 upper-limb muscles | full | Stiffer passive tetrahedra; the distal biceps tendon rebuilt | Footprint tetrahedra fixed; first guessed "by simply using a proximity threshold", then corrected by growing and hand selection from anatomy texts (Sec. III-C) | "Fascia links" hold muscles in frictionless contact | None |
| `hoffmann2020`, rotator cuff and deltoid | full | Fascia as a shell | Continuous mesh to the humerus; nodal rigid bodies at the origins | Penalty contact only between anatomically neighbouring pairs | Joint centre to the line's first contact point, crossed with its direction; errors up to 31 mm against the same subject's MRI; **moving a footprint about 10 mm changed a moment arm by 19.3 mm** |
| `rehorn-blemker-2010`, `knaus2022` | full | Aponeurosis as a separate thin solid tied at shared nodes (about 3 mm proximal, 1 mm distal; 1.5 mm) | Knaus fixes it only over its bony attachment seen on MRI | None | None |
| `ranjan2025` | full | Aponeurosis as a tendon-material sub-volume | Tendon end faces fixed | — | — |
| `hardy2026` | full | Lines and sheets wrapped in FEBio (not volumetric) | — | — | Moment arm from the last node in contact with bone and the line's direction there; within 0.3 mm on a test sphere |
| `blemker2007jmri` | relevant sections | — | — | — | Proposes checking volumetric models against measured deformation, dynamic-MRI moment arms and joint moments, not cadaver excursion alone |

Leads not read: `assila2024` (abstract), `lee2009-upperbody` (record only); Röhrle and Pullan 2007, Fernandez 2005, Oberhofer 2009 and ArtiSynth muscle papers were not pursued.

What the models have in common:

- **Fixation is to a footprint or a tendon end face, never to every node near bone.** Teran's proximity threshold was explicitly a first guess, corrected from anatomy.
- **Tendon and aponeurosis are always solids, never lines.** They are either stiffer elements inside the muscle's mesh (10 to 1000 times its constants) or a thin solid sheet tied to it.
- **The rest of the muscle slides.** Contact is frictionless, against bone and against neighbouring muscles. Where muscle–muscle contact or fascia is missing, muscles sag onto bone (Sprenger, Teran) or bend (Avci), and models add shells or links to stop it.
- **Leverage is computed from length change in every model that compares it with data.** The one model that also computed the line of the attachment force found it 2.5 times smaller for the biceps and flagged the discrepancy, without resolving it against measurement.

## 6. Recommendation for the engineering round

### Where each body's pull should reach bone

This is a recommendation, built on the evidence of section 1; the choices in it are marked.

- **Replace "every node within 2 mm of bone" with a published footprint per muscle and bone.** Bind the body only where its tendon or aponeurosis meets bone in the source anatomy. Bind it nowhere else: not near the joint, not along the shaft where the belly merely lies on the bone. This is what every finite-element model read does (section 5).
- **Brachialis (ulna).**
  - Bind over a footprint of 33 ± 4 mm length and 10 ± 2 mm width (about 225 mm²) on the ulnar tuberosity and the base of the coronoid.
  - Its proximal edge should be **no closer than about 11 mm to the coronoid tip** (Cage, abstract). It lies mostly medial to the olecranon–coronoid line (Kamineni 2015).
  - The 6–11 mm next to the tip is joint capsule, not bone. The deep fibres that reach the capsule (19 of 50 elbows) should not be bound to bone. **(chosen)**
  - Model the two heads as one footprint, with the superficial head's tendon at its distal part. The heads blend on bone, and the sources disagree on which head goes where.
  - Check against Murray 2002 **(inference)**: the pull should reach bone 20–30 mm from the flexion axis, the distance that the measured 21–30 mm peak moment arms imply. The present 8–20 mm is the binding reaching the capsule and the coronoid tip.
- **Biceps (radius).**
  - Bind over the rough posterior part of the radial tuberosity (Gray pp. 443–444): footprint about 19–22 mm long and 4–10 mm wide, 108–156 mm², starting about 23 mm distal to the radial-head articular margin (abstracts only).
  - The short head is distal and the long head proximal (Athwal, abstract).
  - Give it a free tendon of 69 ± 7 mm from the muscle–tendon junction (Beeler, in vivo).
  - The bicipital aponeurosis (4.5–6.2 cm long, 0.5–2.6 cm wide, about 0.7 mm thick) runs to the forearm fascia, not to bone. It should not be bound to the ulna. **(inference)** Its effect on leverage is unsettled (Miller 2025 against Snoeck 2021, both abstracts), so leave it out of the first round and say so. **(chosen)**
- **Triceps (olecranon).**
  - Bind the long and lateral heads over the superficial tendinous insertion: 218 ± 41 mm², 12 mm high on the proximal–posterior olecranon, starting about 15–17 mm from the tip (Keener, abstract; Yamamoto, full).
  - Bind the medial head as muscle on bone over the deep insertion: 138 ± 30 mm², 5.5 mm high, between the capsule and the tendon (Wegmann).
  - Leave the first 7–9 mm from the tip free: that is the posterior capsule (Wegmann, Yamamoto).
  - Lateral-head tendon plus aponeurosis: about 108 mm in vivo (Murata) and 115 mm in cadavers (Wahlers). The free tendon is about 40 mm (Wahlers).
- **Humeral origins** (brachialis, medial and lateral triceps, brachioradialis, ECRL). No quantitative footprint was found except the ECRL's (`bernholt2020`: 451 mm², 17–51 mm proximal to the lateral epicondyle).
  - **(chosen)** Bind these along the origins Gray describes. For the brachialis and the medial head, stop about 2.5 cm above the articular surface (Gray p. 444).
  - They act far from the flexion axis, so their exact extent matters less for leverage than the insertions do. **(inference)**
- **Brachioradialis and pronator teres insertions** come only from Gray and one abstract (Koh 2006: brachioradialis inserting 17–32 mm from the radial styloid tip, 11 mm wide). They are far from the elbow axis, so these too matter less. **(inference)**

### How the pull should reach it

- **Tendon and aponeurosis as stiffer solid inside the body**, as in `blemker2005`, `blemker-delp-2005` and `avci-rohrle-2024`. Their lengths come from the anatomy of section 1 and from `murata2008` (lateral triceps free tendon 108 ± 14 mm at 90°).
- **Every other node slides.** Frictionless contact against the humerus, radius and ulna, and between neighbouring bodies: biceps on brachialis, brachialis on humerus, triceps heads on each other and on the humerus. Without the biceps–brachialis contact the biceps will keep lying on the humerus (the failure Sprenger names). If contact between bodies is not available in this round, the fallback the literature uses is a stiff thin band holding the belly in place (Avci), labelled as non-anatomical.
- **Pre-stretch calibrated to the relaxed state.** The relaxed elbow should rest near 107° with small passive torque (section 4). Avci's calibrated model gives 16.5–35.8 N of passive triceps force; Sprenger's uncalibrated one 365–508 N. **(inference)** The 117–212 N of the lateral head is more likely the pre-stretch or the over-wide binding than the material.

### How leverage should be judged

- **Two ways, side by side:** the moment arm from length change of the body's own path (d length / d angle, as all the models validated this way) and the moment arm of the line of the summed attachment force (as Sprenger 7.5). They should agree within the measured spread. A gap between them diagnoses binding or missing contact, as it did in Sprenger.
- **Against the measured ranges in section 6's targets table, not against the line muscle.**

### Targets

The targets are in `i_elbow_body_targets.csv`. Ranges are the measured mean ± 2 SD, or the reported range, at the stated angle; widening by specimen scatter is deliberate.

"Lead" means the value was read only in an abstract and should not yet gate a merge.

**Leverage.** Each moment arm is to be met both by length change and by the line of the attachment force.

| Target | Range | Basis | Kind | Present body / line muscle |
|---|---|---|---|---|
| Brachialis flexion moment arm at its peak (76–102°) | 20–32 mm | `murray2000`, `murray2002` | measured | 8–12 mm fails / 26.8 mm passes |
| Brachialis moment arm over 70–120° | flexing, ≥ 13.6 mm | `ettema1998` (distal fibres) | measured | extending at 110° fails |
| Biceps flexion moment arm at its peak (80–93°) | 39–55 mm | `murray2000`, `murray2002` | measured | 34.9 mm fails / 48.1 mm passes |
| Brachioradialis, ECRL, pronator teres at their peaks | 63–91, 22–42, 11–23 mm | `murray2000`, `murray2002` | measured | not measured on the bodies |
| Triceps extension moment arm at its peak (31–62°) | 17–29 mm | `murray2000`, `murray2002` | measured | — |
| Triceps at 110° and at 30° | 14.8–20.0 and 21.1–26.7 mm | `sugisaki2010` | lead (in vivo) | — |
| Flexor moment arm from rest to 20–60 % MVC at 80–110° | must not fall | `akagi2012` | lead (direction only) | — |
| Length-change and attachment-force moment arms of one body | agree within 4 mm | `murray2000` SD, `sprenger2015thesis` | inferred | — |
| Distance from the flexion axis to where the pull reaches bone | brachialis 20–30, biceps 42–55, triceps 17–28 mm | `murray2002` regression, inverted | inferred | brachialis 8–20 mm fails |

**Passive state.**

| Target | Range | Basis | Kind | Present body / line muscle |
|---|---|---|---|---|
| Net relaxed elbow torque at 90° and 110°, all bodies together | within ±0.9 N·m | `wiegner1986`, `ellis2023` | inferred from leads | — |
| Relaxed equilibrium angle, no gravity | 87–127° | `wiegner1986` | lead | — |
| Relaxed force of all triceps heads at 90–110° | 0–50 N | `wiegner1986`, `sugisaki2010`, `murray2000`, `nelson2016` | inferred | — |
| Relaxed force of the lateral head at 90–110° | 0–20 N | `murata2008` share, `wiegner1986` | inferred | 117 / 212 N fails; 22 / 27.5 N is at the edge |
| Biceps begins to carry relaxed tension, as the elbow extends, at | 83–108° | `lacourpaille2013` | measured | — |

**Shape.**

| Target | Range | Basis | Kind | Present body |
|---|---|---|---|---|
| Biceps shortening 7° → 86° at 20 % of muscle length from the distal tendon | −3 to 18 % | `pappas2002` (5 % MVC) | measured | 21 % fails |
| Same at 50 % | 14–39 % | `pappas2002` | measured | 21 % passes |
| Shortening at 50 % minus shortening at 20 % | clearly positive (measured means 26.3 against 7.3 %) | `pappas2002` | measured | 0 fails |

Pappas measured during active flexion at 5 % MVC, not relaxed. A relaxed comparison is the nearest available, and should be named as such.

**Geometry of the binding.**

| Target | Range | Basis | Kind |
|---|---|---|---|
| Brachialis ulnar footprint length, area | 26–41 mm; 90–360 mm² | `kamineni2015-brachialis`, `cucchi2022` | measured |
| Coronoid tip to proximal edge of brachialis bone binding | ≥ 11 mm | `cage1995` | lead |
| Biceps footprint length, area | 19–22 mm; 108–156 mm² | `athwal2007`, `cho2011`, `forthman2008`, `hutchinson2008` | leads |
| Biceps free tendon | 56–82 mm | `beeler2021` | measured (in vivo) |
| Triceps tendinous / muscular olecranon insertion areas | 136–301 / 78–199 mm² | `wegmann2022` | measured |
| Olecranon tip to triceps tendon footprint | ≥ 15 mm | `keener2010` (lead), `yamamoto2026` | lead, consistent with full text |
| Lateral-head tendon plus aponeurosis | 80–136 mm | `murata2008` | measured (in vivo) |
| Bicipital aponeurosis length | 45–62 mm | `caetano2018` | measured |

### What this round cannot be judged against

- The **contracted** moment arms of the individual flexors in living people (Akagi 2012) are behind a paywall; only their direction (larger with contraction) is known.
- No **absolute tissue depth** in front of or behind the elbow at stated angles was read; it must be computed from the OpenArm volumes or obtained from Akagi 2014.
- No measured **passive torque curve of healthy elbows** over the full range, and nothing that divides passive torque among the extensors.

## Gaps and sources not read

**Paywalled or closed; only the abstract was read** (numbers from abstracts are leads):

- **Moment arms, thickness, passive torque.**
  - Akagi 2012 and 2014 (J Appl Biomech): the per-muscle contracted moment arms and the thickness at seven levels. These are the most valuable missing values.
  - Sugisaki 2010 (J Biomech; the publisher refused automated access): triceps moment arms at 50, 70 and 90°.
  - Sugisaki 2015 (J Appl Biomech).
  - Kawakami 1994 (`kawakami1994`).
  - Hodges 2003 (`hodges2003`): biceps and brachialis thickness against % MVC.
  - Rudroff 2008 (`rudroff2008`): elbow angle.
  - Given 1995 and Wiegner 1986 (J Neurol Neurosurg Psychiatry): their scans in PMC are served only after a browser check.
  - Hayes and Hatze 1977 (`hayes1977`, not read).
- **Attachment anatomy.**
  - Leonello 2007 and Eames 2007 (JBJS Am).
  - Athwal 2007 (J Hand Surg Am).
  - Mazzocca 2007, Forthman 2008, Hutchinson 2008, Jarrett 2012, Keener 2010 (J Shoulder Elbow Surg).
  - Cho 2011 (Knee Surg Sports Traumatol Arthrosc).
  - Madsen 2006 and Yeh 2010 (Am J Sports Med).
  - Cage 1995 (Clin Orthop Relat Res): the only source of the brachialis footprint's distance from the coronoid tip.
  - Ma and Chang 2011, Balaban 2023 (Clin Anat).
  - Sanal 2009 (AJR).
  - Ilayperuma 2019, Snoeck 2014 and 2021 (`snoeck2014`, `snoeck2021`; Surg Radiol Anat).
  - Miller 2025 (J Biomech): the effect of the bicipital aponeurosis on the biceps moment arm.
  - Koh 2006 (J Hand Surg Am), Joshi 2014 (Folia Morphol), Dirim 2008, Belentani 2009, Kulshreshtha 2007 (`kulshreshtha2007`).
  - Windisch 2006 (`windisch2006`, Med Sci Monit, abstract read; possibly open on the journal site): triceps tendon 28.1 mm wide (19–42) in 100 specimens.
- **Finite-element models.**
  - Röhrle, Sprenger and Schmitt 2017 (Biomech Model Mechanobiol). The only copies found were unauthorised mirrors and were not used; the Sprenger 2015 thesis was read instead.
  - Assila 2024 (Ann Biomed Eng).
  - Lee, Sifakis and Terzopoulos 2009 (ACM TOG): record only.

**Not found in any source that could be read:**

- the distance of any elbow muscle's footprint, or of its centroid line, from the flexion axis at stated angles;
- absolute tissue depth in front of and behind the elbow at stated angles, relaxed and contracted;
- a healthy passive elbow torque–angle curve over the whole range, and any division of it among the muscles;
- sarcomere lengths of the triceps heads against elbow angle (in vivo or in situ);
- quantitative origin footprints of the brachialis, the three triceps heads and the brachioradialis;
- the insertion footprints of the pronator teres and the ECRL.

**Not pursued, for budget:** Benjamin 1992 (`benjamin1992`, abstract; PMC scan); Kuxhaus 2009 (3-specimen elbow-simulator moment arms); Röhrle and Pullan 2007, Fernandez 2005, Oberhofer 2009 and the ArtiSynth muscle papers; the OpenArm volumes (`openarm_simtk`), which would give biceps and brachialis depth against angle and load if segmented.

## Corrections to earlier records

- `hayes1977` (`joints.toml`) is recorded as "not read"; it remains the obvious primary source for passive elbow torque against angle and could not be obtained here either.
- `wiegner1986` is recorded in `reference/joints/joint_geometry.csv`; this report uses only its abstract values, as that file does.
