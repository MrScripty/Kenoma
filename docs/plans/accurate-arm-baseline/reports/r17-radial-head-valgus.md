# R17: the radial head's long axis, its play in the ring, the restraints left at large valgus, and Eckstein's contact denominator

Collected on 2026-11-17 by one delegated literature task (research round R17). It takes up four questions left by elbow joint round 3 (`joint-round3-radial-head.md`, section 7). It extends `r15-radial-head-dish.md` (R15) and `r16-pb-footprints-annular.md` (R16) and does not repeat them: a value they hold is cited by registry id or by report, not copied again.

No code, spec, register, book, plan, issue, ledger or registry file was changed, and no cargo was run. Every "computed here" number comes from one of two scripts in `tools/research/r17/` (`python3 -I`, standard library; see its README):

- `r17_arithmetic.py`: 46 of 46 values match;
- `r17_atlas_head_orientation.py`: 6 of 6 values match, plus two printed failures.

**Labels**, as in R10a and R16:

- `full`: the methods and the passages the numbers come from were read.
- `abstract`: only the indexed abstract was read. Its numbers are leads, not model inputs.
- "Computed here": this report's arithmetic, in the scripts above.
- **Derived**: a value no source gives, obtained from sourced values plus a stated assumption.
- **(judgement)**: a reading of the evidence that no single source states.

## Summary

1. **The long axis of the radial head (its larger diameter).**
   - **Where it points.** In neutral rotation it points about 33° away from the ulna's radial notch. It points straight at the notch at about 30° of pronation (`deschrijver2019`, full: 33.46 ± 13.91°; 27 living adults, CT).
   - **Against the radius itself,** it lies square to the plane through the forearm's rotation axis and the radial styloid: 5.3 ± 15.1° off square. `katchky2013` (abstract, 50 CT elbows) gives 82 ± 29° from the styloid. Pooled, that is 83.8° (standard error 2.4°; computed here).
   - **The bicipital tuberosity** is a poor reference. It lies 50 ± 6° (`zhang2024pruj`, full) or 65 ± 28° (`katchky2013`) from the long axis.
   - **Older and indirect work disagrees.** `vanriet2003` (cadavers, abstract) puts the long axis at the notch in neutral. `zhang2024pruj` puts the short axis there, but only by a construction.
   - **Recommendation:** set `long_axis_at_notch` to **+33° (pronation)**, range 20–47° (±1 SD), measured relative to the notch.
2. **The play of the radial head in its ring.** There is no evidence of free play (a slack zone) larger than about 0.2 mm.
   - The low-load points are as stiff as the 40 N points (49 N/mm at 10 N; 19–47 N/mm at 20 N). `mingo2025` *softens* with load, from 49 to 33 to 14 N/mm per added kilogram (computed here), the opposite of a toe region. No force–displacement curve of the ring itself exists.
   - So the ~2 mm of travel through rotation is not slack taken up. It is mostly kinematic.
     - Cutting the ring raises it by only 24 % front to back (`galik2007`, abstract).
     - A head centre 1.0 mm off the rotation axis gives 1.96 mm with no stretch (computed here).
     - It was measured under active rotation, where muscles load the radius.
   - Stretching the ring alone by 1.96 mm would need 51 N at 25.8 N/mm (computed here).
   - **Recommendation:** do not soften the ring. Test the travel under the muscles that turned the forearm, and against `kim2011` (1.17 mm, n = 12, static) as well as `baeyens2006`.
3. **What restrains a 90° elbow after the anterior bundle is cut.** In the cadavers, the joint stays stiff after the cut. `solitro2021` (full) gives 1.26 ± 0.32 N·m/° from 0.5 to 5 N·m and about 7° at 5 N·m (corners 4.9–10.1°; computed here). The model opens to 56° (5.5 times the high corner).
   - **The posterior bundle.** With it intact the joint gaps only 0.9 ± 0.6 mm more at 90°. Cut it too, and every specimen dislocates (`shukla2016`, abstract).
   - **The radial head.** Excising it doubles or quadruples the laxity of an MCL-deficient elbow (`king1999`, `jensen2003`, `morrey1991`, abstracts).
   - **The transverse ligament** adds no stiffness (`solitro2021`).
   - **The flexor–pronator group** counts only when it is active (`park2004`, `lin2007`).
   - **Reading (judgement).** The radial head sets the pivot, and the posterior bundle is the tie. A 52 N/mm bundle needs an effective moment arm of about 37 mm to give 1.26 N·m/°. It needs at least 31 mm to carry 5 N·m below its 158.9 N failure load (computed here).
   - **Next check:** in the model's Solitro rig, record the bundle's strain, the radiocapitellar force and the pivot's position from 2 to 5 N·m.
4. **Eckstein's denominator.**
   - **What it was.** `eckstein1994` (full) divided the contact by "the entire area of the potential articular surface" of the trochlear notch, traced on foil. That is the notch's outline, coronoid tip (0°) to olecranon tip (180°), with the bare furrow and without the radial notch. One notch measured 1090 mm².
   - **The model's patch** is a rectangle in angle and axial position, 19.4 mm × 191°, 736 mm² (computed here). It is not a larger face than Eckstein's (0.675 of that one notch). It may still include corners outside the real outline.
   - **Recommendation:** use the patch cells under the ulna's own articular surface as the denominator. Report the absolute area beside the fraction. Bracket "contact" by gap thresholds of 0, 0.05 and 0.1 mm, because Eckstein did not define a cast threshold.

Terms used in the summary:

- **Secant stiffness:** force divided by total displacement from zero load.
- **Toe region:** a soft start of a ligament's curve, where crimped fibres straighten.
- **Neutral zone:** the rotation reached at the smallest test load (here 0.5 N·m).
- **Moment arm:** the perpendicular distance from the pivot to a force's line.

## 1. Where the radial head's long axis points

### 1.1 What is measured

| Quantity | Value | Subjects, method | Source (read) |
|---|---|---|---|
| Long axis vs the PRUJ plane's normal, neutral, corrected for the scanned rotation ("corrected LARH-X") | **33.46 ± 13.91°** (−5.37 to 63.09) | 27 healthy Caucasian volunteers (24 M, 3 F; 27.65 ± 9.25 y), left side; CT 0.45 × 0.45 × 0.6 mm. The head's rim is fitted by a plane, and the axes come from an encircled axial section. The PRUJ plane passes through the notch's anterior and posterior corners and its lowest point | `deschrijver2019` (full) |
| PRUJ plane vs the neutral plane ("PRUJ-Neu") | 28.18 ± 7.11°; the notch is "always pronated" relative to the neutral plane | as above. Neutral plane: square to the humeral plane (capitellum centre, medial trochlear circle centre, a shaft point) and through the rotation axis (capitellum sphere centre to distal ulnar sphere centre) | `deschrijver2019` |
| Long axis vs the neutral plane's normal ("LARH-Neu") | 5.28 ± 15.09°; not different from 0 (p = 0.329). In neutral the long axis is square to the forearm plane (axis + radial styloid) | as above; + = supination | `deschrijver2019` |
| Authors' conclusion | long axis "perpendicular to the PRUJ plane when the forearm is on average in 30° of pronation"; 28.18 + 5.28 = 33.46 (computed here) | – | `deschrijver2019` |
| Long axis vs landmarks | 65 ± 28° from the bicipital tuberosity, 119 ± 38° from the biceps footprint, **82 ± 29° from the radial styloid**, 76 ± 28° from the volar distal radius; all more variable than 10° | CT of 50 elbows (subjects not in the abstract) | `katchky2013` (abstract) |
| Long-axis ends vs the tuberosity's prominence, mid-head section | −131.26 ± 5.44° and **+50.32 ± 6.19°**; short-axis ends −41.92 ± 4.37° and 140.54 ± 5.72° | 30 adults with distal humerus fractures (17 M, 13 F; 25–41 y), CT 0.8 mm; z-axis from three section centres between the head and the tuberosity | `zhang2024pruj` (full) |
| Head curvature at the notch's middle | 14.72 (pronation), 9.74 (neutral), 14.58 mm (supination); notch 17.48 ± 2.33 mm radius | as above; **the contact points are constructed**, from published safe-zone angles (84°, 154°) and an assumed symmetric rotation, not measured in rotated poses | `zhang2024pruj` |
| Orientation in cadavers | "the long axis is perpendicular to the radial notch with the forearm in neutral rotation" | 27 cadaveric upper extremities; axes defined against the notch in neutral | `vanriet2003` (abstract) |
| Effect of orientation | Turning a custom native-shape prosthesis by 90° changed ulnar axial rotation, but not valgus laxity under gravity | 6 fresh-frozen upper extremities, simulated active motion | `vanriet2004` (abstract) |
| Tuberosity to the PRUJ "safe zone" | safe zone 122 ± 19° wide, starting 84 ± 24° from the tuberosity | 18 fresh-frozen elbows (6 M, 3 F donors; 69 y) | `couture2019` (full, numbers only) |

**Reading the disagreement (judgement).**

- **Each author's sign.**
  - `deschrijver2019` gives both a notch-relative angle and a radius-relative angle, with signs, in one in vivo study.
  - `vanriet2003` used cadavers, and "neutral" was set by hand.
  - `zhang2024pruj` measured only the neutral scan. Its "short axis at the notch in neutral" follows from constants taken from elsewhere.
  - `katchky2013` gives unsigned angles.
- **Which number to trust.** Deschrijver's +33° is the only measured notch-relative value with a stated sense and spread. It matches the paper's own statement that the head is most congruent with the notch at 30° of pronation.
- **Dried bone.** `martin1958` (full; the registry) found the anteroposterior diameter of dried radii 1–1.5 mm larger than the transverse one. That fits the long axis pointing roughly front to back at a supinated, anatomical-position reading. It is consistent with Deschrijver's long axis lying square to the styloid plane. **(judgement)**: a weak check.

**The radius-fixed rule, pooled (computed here).** The long axis lies 84.72° (Deschrijver, 90 − 5.28) and 82° (Katchky) from the styloid. Weighted by n/SD², the pooled value is **83.8°**, with a standard error of the mean of 2.4°. The individual spread is about 15–29°.

### 1.2 Applied to the atlas (computed here, `r17_atlas_head_orientation.py`)

- **The pose check.** The atlas pose's `forearm_pronation`, computed as in `skeleton.rs`, is −77.32°, against the −77.4° the builder prints. The builder uses welded world-frame meshes.
- **The head's own oval: failure.** The release 4.0 radius has 388 vertices in all: 23, 10 and 7 in the 2 mm slabs 3–9 mm below the head's tip. No oval of 1–2 mm can be read from that. The atlas cannot say where its own long axis points.
- **The tuberosity: failure.** Its prominence, sought as the vertex farthest from its slab's centroid, jumps from −103° to +128° about the axis as the window moves. The tuberosity rules cannot be applied.
- **The notch direction.** It was taken from ulna vertices 4–8 mm below the head's tip, within 2 mm of the nearest. It lies at 167° in the plane square to the forearm axis, with a spread of 161–187° (±13°) over the windows tried.
- **The styloid rule.** The long axis is square to the styloid's direction. It then points at the notch at forearm_pronation **−8.5°**, or −3.3° with Deschrijver's 5.28° mean offset.
- **The atlas's own "PRUJ-Neu".** Its notch lies −8.5° from the neutral plane's normal, against Deschrijver's +28.18 ± 7.11°. That is 37° off, about 5 SD of Deschrijver's sample, and outside the ±13° windowing spread.

**Consequence (judgement).** The two published rules give different orientations in this atlas: −8.5° from the styloid, +33° from the notch. The atlas's notch faces about 37° more supinated, relative to its styloid, than Deschrijver's mean. The oval's job in the model is head-in-notch support (`OvalHead::support`), so **use the notch-relative value, +33°**. Record that the atlas's own styloid would give −8.5°.

What would settle it: a higher-resolution radius and ulna (BodyParts3D's 388-vertex radius cannot), or Deschrijver's per-subject data (Access needed).

### 1.3 What the change does to the model's head (computed here)

The support function is `OvalHead::support`, with semi-axes 11.975 and 10.93 mm, at the model's rotations:

| `long_axis_at_notch` | Supinated −77.4° | Neutral 0° | Pronated +76° | Range over −77.4…+76° |
|---|---|---|---|---|
| 0° (constructed, round 3) | 10.98 mm | 11.975 | 10.99 | 0.99 |
| **+33.5° (`deschrijver2019`)** | 11.07 | 11.67 | 11.51 | 1.045 (least 10.93 at −56.5°) |

- **What changes.** With +33.5°, the head stands 0.44 mm farther from the notch in pronation than in supination. With the constructed 0° the two ends are equal.
- **What does not.** The oval acts only towards the notch, which is lateral. So the change cannot fix T5's anteroposterior shortfall (section 2) **(judgement)**.

## 2. The radial head's play in the ring: slack, stretch or kinematics

### 2.1 Force against displacement: is there a toe region?

R16 has the joint values; this section reads them for the shape of the curve.

| Load | Displacement | Incremental or secant stiffness (computed here) | Subjects, preparation | Source (read) |
|---|---|---|---|---|
| 1 / 2 / 3 kg axial traction, neutral, 90° | 0.2 / 0.5 / 1.2 mm (probe between ring and head) | **49, 33, 14 N/mm** per added kg: softening | 25 (12 M, 13 F; 87.4 y); quadrate ligament and IOM removed | `mingo2025` (full) |
| 20 N anterior, lateral, posterior | 2–5 % of head diameter = 0.42–1.06 mm | 19–47 N/mm | 5 fresh-frozen (63 y); anterior capsule cut | `hayami2017` (full) |
| 40 N | 1.5 / 0.7 / 1.6 mm | 27 / 57 / 25 N/mm (R16) | 8 (81.6 y), stripped | `biewener2019` (full) |
| 50 N posterior, 0–90° | 0.97–1.47 mm | 34–52 N/mm (R16) | 8 (54–79 y), whole elbow | `edwards2018` (full) |

**Reading (judgement).**

- **No toe or slack.** The smallest loads (10–20 N) give stiffnesses as high as the 40–50 N loads, or higher. No source shows a slack zone. A free play larger than about 0.2 mm (Mingo's first step) is not supported.
- **Softening, not stiffening.** Mingo's curve softens as the load rises, and one pilot specimen failed at 4 kg. That is the opposite of a crimped ligament's toe region. It looks more like the ring riding up over the head's rim under traction, which would mean geometry rather than ligament. No paper says which.
- **No curve of the ring itself.** No tensile test of the annular ligament was found, as in R16 (search repeated 2026-11-17).

### 2.2 Travel through rotation, in vivo and in cadavers

| Measure | Value | Subjects, method | Source (read) |
|---|---|---|---|
| Head centre on the ulna, supination → pronation | 1.96 ± 0.24 mm | 3 F, active rotation, elbow extended, helical CT | `baeyens2006` (abstract; R16) |
| Head-centre translation at the PRUJ level, three static positions | **1.17 mm (0.16–2.06, SD 0.56)**; posterior in neutral, anterior in pronation (trend, not significant); notch congruence index best in supination | 12 healthy adult elbows, CT + CAD | `kim2011` (abstract) |
| Radius against humerus, supination → pronation | radial head centre moves anteriorly, proximally and laterally (values in the full text); PRUJ contact largest in supination | 12 normal elbows, extended, CT, markerless registration | `omori2016` (abstract) |
| Helical axis of the radius on the ulna | axis between the head's kinematic centre and the PRUJ; "variable"; proximal translation 0.1 mm supination → neutral, 1.4 mm neutral → pronation | 5 volunteers, both forearms, CT, 4 positions | `tay2010` (abstract; registry) |
| Cadaver, active rotation by pronator teres and biceps | 2.1 mm AP, 1.6 mm ML; +24 % AP, +44 % ML after annular section | 13 arms | `galik2007` (abstract; R16) |

**Kinematics, not stretch (computed here).**

- **The orbit.** A head centre that lies a distance e off the rotation axis travels 2e sin(arc/2) as the forearm turns. Over the 157° arc (`matsuki2010`), 1.96 mm needs e = 1.00 mm, and Kim's 1.17 mm needs e = 0.60 mm. That is with no ring stretch at all.
- **The ring's share.** If Galik's cut joint shows the ring-free travel, the intact ring removes only 19 % of it front to back and 31 % sideways. The travel is mostly not set by the ring.
- **Stretch alone.** At the model's 25.8 N/mm, stretching the ring by 1.96 mm would take 51 N, and by 1.17 mm 30 N. Active rotation can supply loads of that order (the biceps and pronator teres act on the radius). Unloaded rotation cannot.

**Composite and recommendation (judgement).**

- **The ring.** Keep R16's whole-joint secants, 25.8 and 57 N/mm, labelled derived. There is no evidence for a softer ring or for a slack zone.
- **The travel target.**
  - It is 1.2–2.0 mm: `kim2011` (n = 12, static) to `baeyens2006` (n = 3, active).
  - Neither is unloaded, so T5's "unloaded rest" is not like for like.
  - Run T5 under the muscles that turned the forearm, as in the in vivo and cadaver studies, or accept 1.2 mm as the lower bound.
- **The orbit as a test.** Separately, check where the model's forearm axis passes relative to the head's centre.
  - In the model it passes through the `radial_head_centre` landmark by construction (`skeleton.rs`), so e = 0.
  - In vivo, the axis runs through the head near its centre (`matsuki2010`) or between its kinematic centre and the PRUJ (`tay2010`), and 1.4 ± 1.9 mm medial of the capitellum's centre (`galik2007`).
  - An offset of 0.6–1.0 mm is within those reports **(judgement; derived)**. If the axis is fitted to the capitellum and ulnar-head sphere centres, as `deschrijver2019` does, the offset falls out of the bones.

### 2.3 The quadrate ligament

| Finding | Subjects | Source (read) |
|---|---|---|
| Present in all; 11 (8–14) × 8 (4–11) × 1 mm; taut at 95° supination and 30° pronation; cutting it adds 12° supination and 6° pronation | 30 formalin cadavers (60 sides), 50–85 y | `tubbs2006` (full; registry) |
| No quadrate ligament "worth the name": a thin fibrous layer only | 30 dissected joints | `martin1958` (full; registry) |
| After the annular ligament is cut, cutting the quadrate as well raises displacement under 20 N to 67 % (posterior) and 74 % (lateral) of head diameter, from 37 % and 46 % | 5 fresh-frozen | `hayami2017` (full; R16) |
| Cutting the annular and quadrate ligaments slightly raised anterior head translation (not significant) in an anterior Monteggia model | 8 arms (simulator) | `vannitamby2025` (full; no values taken) and the anterior Monteggia study PMID 32044251 (not read) |

**Reading (judgement).** The quadrate ligament matters once the ring has failed: it adds about 20–30 % of head diameter, roughly 4–6 mm under 20 N. Intact, its share of the joint's 25–57 N/mm is unmeasured. Mingo's 49 N/mm without it, against Hayami's 19–47 N/mm with it, suggests its share is small. Those preparations differ in other ways too. **Model it only as part of the ring's whole-joint secant.**

## 3. What restrains the elbow at large valgus after the anterior bundle is cut

### 3.1 Sectioning and excision studies

| Study | Preparation, load | Finding | n | Read |
|---|---|---|---|---|
| `morrey1983` | constrained displacement; extension and 90° | at 90° the MCL gives about 55 % of valgus stability; in extension MCL, anterior capsule and articulation share equally. The 90° split of the rest is not in the abstract | 4 | abstract (registry) |
| `hotchkiss1987` | load–displacement at 0, 45 and 90° | radial head excision alone lowers the valgus slope 30 %; the posterior part of the MCL contributes "minimal" | 30 | abstract (registry) |
| `sojbjerg1987` | osteoligamentous preparations | whole MCL cut: valgus up to 20.2° at 60–70° | 12 | abstract (registry) |
| `morrey1991` | simulated active motion, gravity valgus | MCL release +6–8°; MCL plus radial head: "gross abduction laxity and elbow subluxation"; radial head alone: no change | not in abstract | abstract (registry) |
| `callaway1997` | 2 N·m, 30–120° | AB cut: +3.2° at 90°; PB "secondary at 30° only", and loaded only once the AB is fully disrupted | 28 | abstract (registry) |
| `floris1998` | 3-D kinematics | entire AB cut: up to 14.2° valgus (70°); PB + posterior band cut: internal rotation only | 18 | abstract (registry) |
| `king1999` | simulator, gravity varus–valgus laxity | MCL cut: 18.0 ± 3.2°; then radial head excised: **35.6 ± 10.3°** (×1.98, computed here); metal implants restore it, silicone does not | 8 | abstract |
| `jensen2003` | 5 cadaver elbows | MCL division: +3.9 ± 1.5° valgus; then radial head excision: **+11.1 ± 7.3°** more | 5 | abstract |
| `beingessner2004` | simulator, gravity | ligament disruption increases laxity, and excision increases it further; arthroplasty without ligament repair does not restore it | 8 | abstract |
| `charalambous2006` | electromagnetic tracking, MCL divided | excision gives more valgus laxity than fixation or replacement | 5 | abstract |
| `shukla2016` | external rotation + valgus, 30/60/90° | after AB section: +4.2 ± 0.6 mm (30°), +2.6 ± 0.3 (60°), **+0.9 ± 0.6 mm (90°, not significant)**; after PB section too: **all dislocated**; PB limits subluxation to 6.6 mm | 5 | abstract (registry) |
| `pollock2009` | simulator | isolated PB cut: no change in supination; in pronation +3.5° varus–valgus laxity | 11 | abstract (R16) |
| `solitro2021` | load control, 0.5–5 N·m, 90°, flexor–pronator off, TL then AOL cut, PB intact | slope 1.52 → **1.26 ± 0.32 N·m/°** (AOL 100 %); TL: no slope change, neutral zone +0.77°; full AOL: neutral zone +3.69 ± 1.65° | 12 (71.8 y, 11 M) | full |
| `roth2021` | displacement 0–5°, 90°, supinated, lateral complex kept | released AB: slope 0.91 and 1.24 N·m/°, torque at 5° 1.90 and 3.31 N·m | 20 (41 y) | full (R16) |
| `park2004` | 6 cadavers, simulated muscle forces, MCL cut | valgus instability +4.8 ± 2.0° at 90°; FCU + FDS loading corrects it to 0.38 ± 2.3° | 6 | abstract |
| `lin2007` | muscles loaded singly | FCU, FDS and FCR relieve MCL strain; FCU the main dynamic stabiliser; PT none | 8 (73.8 y) | abstract |

**Solitro's rig, as read again in full today.**

- **Bone cuts.** Humerus and forearm were cut 15 cm from the olecranon tip.
- **Freedoms.** The humerus was driven in internal rotation and was "free to rotate around a medio-lateral axis", so flexion was free. The forearm stage was free in the horizontal plane and about the ulna's axis, with "valgus constraints".
- **Linearity.** The stiffness came from a linear fit from 0.5 to 5 N·m, and the curves were monitored for "drops in reaction loads". No specimen is reported to have yielded, so the cut joint stayed roughly linear to 5 N·m.
- **Angle at 5 N·m (computed here).** It is 3.69 + 4.5/1.26 = **7.26°** above the intact 0.5 N·m position. The SD corners give 4.89–10.13°.
- **The model.** It opens to 56° at 5 N·m, 5.5 times the high corner.
- **A difference from the model's rig.** Round 3 held flexion in the copy, because it ran away with no muscles. Solitro left the humerus free about the medio-lateral axis.

### 3.2 What carries the moment (judgement, with derived numbers)

- **A pure moment needs a couple.** A valgus moment on the cut joint must be resisted by compression laterally and tension medially, or by contact forces on opposed sloping faces.
- **The roles.** The radiocapitellar contact (the "bony buttress") is the lateral half of the couple. It sets the pivot and so the tension member's moment arm. The medial half has to be a tie: the posterior bundle, the medial capsule, or the flexor–pronator origin if present.
- **The excision studies agree.** With the head gone (`king1999`, `jensen2003`, `morrey1991`), the pivot moves medially to the trochlea, the medial ties lose their lever, and the laxity doubles to quadruples.
- **What the bundle would need (computed here).**
  - 1.26 N·m/° is 72.2 N·m/rad.
  - A single tie of stiffness k on an effective arm r gives k r². With the posterior bundle's 52.2 N/mm (`miguel2017`, as quoted in R14l; traced to Regan 1991), r must be **37 mm**.
  - To carry 5 N·m below its 158.9 N failure load (`vantrigt2021` quoting Regan), the bundle needs r ≥ **31 mm**. At 2 N·m it needs r ≥ 13 mm.
  - The capitellum centre to medial epicondyle distance in the atlas landmarks is about 53 mm (computed here). An effective arm of 31–37 mm therefore needs the pivot at the radiocapitellar joint, not the trochlea, and a bundle line with a large proximodistal component **(judgement)**.
- **Shukla's gap.** 0.9 mm at 90° is 1.3–1.7° about a pivot 30–40 mm lateral (computed here). The intact posterior bundle stops the cut joint within a few degrees at 90°.

**Ranking for the model's 2–5 N·m give-way (judgement).**

1. **Posterior-bundle tension at 90° with the joint opened.**
   - `shukla2016`: dislocation only when it is cut. `camp2018` and R16: the bundle is near its shortest at 51° and lengthening by 90°.
   - Round 3's test (a) found a sub-band 2.3–4.3 % strained at 10° unloaded, which points to an end-point or line problem rather than a missing bundle.
   - Measure: the bundle's strain and line against the valgus angle in the Solitro copy.
2. **The radiocapitellar buttress.**
   - If the model's radius rim-loads or slides away (round 3's slides and play are free in the rig), the pivot may move medially.
   - Measure: the radiocapitellar force and the pivot's position against the angle.
3. **Flexion freedom.** Solitro left the humerus free about the medio-lateral axis; the model held flexion. Holding it can stop the joint finding its own seat. That affects the neutral zone more than the 2–5 N·m slope **(judgement)**.
4. **Transverse ligament, flexor–pronator, capsule.**
   - The transverse ligament adds no stiffness (`solitro2021`).
   - The flexor–pronator group was detached in Solitro and is active-only elsewhere.
   - The capsule is ambiguous in Solitro (R16). At 90° Morrey and An credit the anterior capsule little.
   - None of these is a candidate for the missing 1.26 N·m/°.

**What is unknown.** No paper quantifies the posterior bundle's force or strain under valgus with the anterior bundle cut. No paper quantifies the radiocapitellar force in that state, or the cut joint's curve beyond 5 N·m. `hassan2015` (abstract) measured posteromedial contact, not the bundle.

## 4. How Eckstein measured the contact fraction

From `eckstein1994` (full, author copy, Methods and Table I):

- **The load.** The radius was removed. The ulna was positioned so that the coronoid and olecranon tips stood at the same height, and the humerus was loaded through the notch. A polyether cast set under each load (10, 20, 40, 80, 160, 320, 640 and 1280 N; the text lists seven and omits 640).
- **The denominator.** "A piece of aluminium foil was cut to cover the entire area of the potential articular surface of the ulna." The contact areas seen on the cast were transferred to the foil. "The ratio of the contact area to the whole surface of the trochlear notch was calculated." The foil was split into quadrants along the trochlear ridge and the transverse furrow, and areas were measured by image analysis (Vidas IPS).
- **What the denominator includes (judgement).**
  - It is the notch's outline: the whole potential articular surface from 0° (coronoid) to 180° (olecranon).
  - It includes the bone-floored transverse furrow of group A, which came into contact centrally at high loads.
  - It excludes the radial notch, because the ratio is to the trochlear notch and the quadrants follow its ridge and furrow.
- **Scale.** In Table I one ulna under 20 N gave a total surface of 1090 ± 24.6 mm² and contact of 159 ± 9.5 mm² (14.58 %; 159/1090 = 14.6 %, computed here). No group-mean notch area is printed.
- **"Contact".** It is "the actual contact areas seen on the polyether cast". No thickness threshold is given in either paper. `eckstein1993` measured cast thickness in 0.3 mm classes at 50 points, which is a different measurement.

**Against the model (computed here).**

- **The patch.** It is the (axial, angular) rectangle `notch_along` × `notch_angles` of `elbow-seated.json`: 19.39 mm × 191.4°, 736 mm² (a mean radius of 11.4 mm).
  - It is 0.675 of Eckstein's one notch by area and 0.82 by length. It is therefore not a larger face than Eckstein's.
  - It may still include corners where the real notch is narrower than the trochlea's full profile, at its waist and at the furrow **(judgement)**.
  - At 1280 N the model's 54.7 % is 403 mm². Eckstein's 73 % of that one 1090 mm² notch is 796 mm² (scale only).
  - The congruent model's 70 % at 1280 N against Eckstein's 64–73 % shows that the untouched rim fraction is like Eckstein's.
- **Recommended T3 denominator:**
  1. Count only patch cells whose ulna surface lies within the notch's articular outline. The builder's own `measure_notch` selection (atlas ulna points within `notch_reach_mm` 6.5 mm that face the trochlea) is the nearest proxy. Report the fraction both ways.
  2. Map the model's 191° arc onto Eckstein's 0–180°, as round 3 does.
  3. Count "contact" at gap ≤ 0, 0.05 and 0.1 mm. These thresholds bracket what a set polyether cast shows as a hole; they are chosen, not sourced.
  4. Print the absolute area beside the fraction. Eckstein's 159 mm² at 20 N is for one notch of 1090 mm². Scale it by the patch's area ratio before comparing (derived).

## 5. Proposed measurement rows

Columns as in R16 (`structure` first). For `reference/measurements/i_multi_elbow_ligament_geometry_round3.csv`, or a new `i_multi_elbow_r17.csv`:

```csv
structure,quantity,value_printed,unit_printed,spread_printed,si_value,si_spread,si_unit,n,population,method,locator,source_id,read_depth,notes
radial head,long axis vs PRUJ-plane normal in neutral (corrected LARH-X),33.46,deg,SD 13.91 (-5.37 to 63.09),0.5840,0.2428,rad,27,"27 healthy Caucasian volunteers (24 M, 3 F; 27.65 +/- 9.25 y), left side","CT 0.45 x 0.45 x 0.6 mm; rim-plane section; PRUJ plane by notch corners and lowest point; rotation corrected to neutral",Table 2,deschrijver2019,full,long axis points at the notch at about 30 deg pronation; + = pronation
radial head,PRUJ plane vs neutral plane (PRUJ-Neu),28.18,deg,SD 7.11,0.4918,0.1241,rad,27,as above,"neutral plane square to the humeral plane, through capitellum and distal ulnar sphere centres",Table 2,deschrijver2019,full,notch always pronated relative to neutral
radial head,long axis vs neutral-plane normal (LARH-Neu),5.28,deg,SD 15.09,0.0922,0.2634,rad,27,as above,as above,Table 2,deschrijver2019,full,not different from 0 (p 0.329); + = supination; long axis square to the axis-styloid plane
radial head,long axis from bicipital tuberosity; from biceps footprint; from radial styloid; from volar distal radius,65; 119; 82; 76,deg,SD 28; 38; 29; 28,,,rad,50,50 elbows (subjects not in abstract),CT,Abstract,katchky2013,abstract,lead; unsigned
radial head,long-axis ends vs tuberosity prominence; short-axis ends,-131.26 and 50.32; -41.92 and 140.54,deg,SD 5.44 and 6.19; 4.37 and 5.72,,,rad,30,"30 adults with distal humerus fracture (17 M, 13 F; 25-41 y)","CT 0.8 mm, mid-head section, axis from three section centres",Results,zhang2024pruj,full,sense read as pronation-positive (judgement); contact points constructed
radial head,long axis from radial styloid (pooled),83.8,deg,SE 2.4,1.463,0.041,rad,77,deschrijver2019 + katchky2013,inverse-variance of means (n/SD^2),section 1.1,derived:r17,derived,computed here
radial head,centre translation at the PRUJ over three static rotations,1.17,mm,SD 0.56 (0.16-2.06),0.00117,0.00056,m,12,12 healthy adult elbows,"CT in full supination, neutral, full pronation; CAD",Abstract,kim2011,abstract,lead
proximal radioulnar joint,incremental stiffness under axial traction 0-1; 1-2; 2-3 kg (neutral),49; 33; 14,N/mm,,49000; 33000; 14000,,N/m,25,"25 (12 M, 13 F; 87.4 y)","probe between annular ligament and head; quadrate and IOM removed",Table 2,mingo2025,full,computed here; softening
radial head,head-centre offset from rotation axis giving the measured travel with no stretch,0.60-1.00,mm,,0.0006-0.0010,,m,,,"travel = 2 e sin(arc/2), arc 157 deg (matsuki2010)",section 2.2,derived:r17,derived,from kim2011 and baeyens2006
medial valgus (90 deg),angle at 5 N m above the intact 0.5 N m position after AOL + TL cut,7.26,deg,4.89-10.13 (SD corners),0.1267,,rad,12,"12 fresh-frozen, 71.8 +/- 19.8 y, 11 M 1 F","3.69 deg NZ + 4.5 N m / 1.26 N m/deg",Results,solitro2021,full,computed here
medial valgus (90 deg),valgus-varus laxity MCL cut; plus radial head excised,18.0; 35.6,deg,SD 3.2; 10.3,0.314; 0.621,0.056; 0.180,rad,8,8 cadaveric elbows,"simulator, gravity-loaded varus-valgus",Abstract,king1999,abstract,lead
medial valgus,valgus gain MCL division; further gain radial head excision,3.9; 11.1,deg,SD 1.5; 7.3,0.068; 0.194,0.026; 0.127,rad,5,5 cadaver elbows,electromagnetic or goniometric (not in abstract),Abstract,jensen2003,abstract,lead
medial elbow (90 deg),medial gap increase after AB cut; after AB + PB cut,0.9; dislocation,mm,SD 0.6,0.0009,0.0006,m,5,5 cadaveric elbows,external rotation moment and valgus force,Abstract,shukla2016,abstract,lead; not significant at 90 deg
MCL posterior bundle,effective moment arm needed for 1.26 N m/deg at 52.2 N/mm; least arm for 5 N m below 158.9 N,37; 31,mm,,0.037; 0.031,,m,,,"k r^2 = 72.2 N m/rad; M / F_fail",section 3.2,derived:r17,derived,computed here
humeroulnar joint,trochlear notch total articular surface; contact at 20 N; proportion,1090; 159; 14.58,mm2; mm2; %,SD 24.6; 9.5; 0.826 (six casts),0.001090; 0.000159; 0.1458,,m2; m2; 1,1,one ulna (of 16 formalin-fixed),"polyether casts; foil cut to the potential articular surface; Vidas image analysis",Table I,eckstein1994,full,denominator = whole trochlear notch outline
```

## 6. Proposed book sections

| Title | Principle taught | Prerequisites already in the book |
|---|---|---|
| An oval in a socket | The radius's head is an ellipse whose long axis turns with the forearm. Where it points (relative to the notch or to the styloid) sets when the head is most congruent; two references can disagree on one bone | forearm rotation axis; contact |
| Travel without stretch | A point off the rotation axis orbits it: 1 mm of offset gives 2 mm of travel over 157° with no ligament strain. Measured "translation" is not automatically ligament compliance | rigid-body rotation |
| A couple needs two halves | A pure moment is resisted by compression on one side and tension on the other. The buttress sets the pivot and the tie's lever; removing either loses the moment | joint statics; tension-only springs |
| What a fraction is a fraction of | Contact area fractions depend on the denominator (outline, rectangle, cartilage only) and on what counts as contact | contact area and pressure |

## 7. Proposed labs

| Lab | What the reader does | What it shows | Compute (WASM) |
|---|---|---|---|
| Oval head orientation | Sets the long axis's angle relative to the notch; sweeps the forearm from −77° to +76°; reads the head's standoff from the notch | Where the head stands farthest from the notch; why +33° and 0° differ at the ends | closed form, trivial |
| Orbit or stretch | Sets the head-centre offset e and the ring stiffness; reads the travel unloaded and under a muscle-like transverse force | 1 mm of offset gives the measured travel unloaded; stretch alone needs about 50 N | 2-D, trivial |
| Buttress and tie | A 2-D elbow with a lateral pivot, a medial tie (stiffness, slack, line) and an optional buttress; applies 0–5 N·m | Removing the buttress moves the pivot and roughly doubles the opening; a slack tie gives a neutral zone then a slope | 1-DOF plus contact, trivial |

## 8. Proposed Lean statements

What can honestly be proved:

1. **The orbit bound.** A point at distance e from an axis, turned through Δθ, moves a chord of 2e·sin(Δθ/2). So a measured travel T over Δθ with no other motion forces e = T / (2 sin(Δθ/2)).
2. **The couple.** For a planar rigid body loaded by a pure moment M and held by one compressive contact at P and one tension member with line ℓ, equilibrium requires the tension T = M / d(P, ℓ). With d → 0, T → ∞, which is the formal content of "the buttress sets the lever".
3. **Tie stiffness.** For small rotations, a linear tie of stiffness k at perpendicular distance r gives rotational stiffness k r².
4. **The ellipse support function** (already proposed in R16): its range over a full turn is a − b. Over a partial arc [φ₁, φ₂] it is that of √(a² cos² φ + b² sin² φ) on the arc.

What must be tested instead:

- the orientation's effect in the 3-D model (T2, T5);
- the posterior bundle's line and strain in the Solitro copy;
- the radiocapitellar pivot's position under valgus;
- T3's fraction under the new denominator and thresholds.

## Sources

| Proposed registry id | Citation | URL / DOI | Licence | Read depth |
|---|---|---|---|---|
| `deschrijver2019` (proposed in R16) | Deschrijver M, Lamquet S, Planckaert G, Vermue H, De Wilde L, Van Tongel A (2019/2020). Positioning of longest axis of the radial head in neutral forearm rotation. Shoulder & Elbow 12(5):362-367. | 10.1177/1758573219831285; PMC7545526 | © BESS (no open licence) | full (Methods, Results, Tables 1-2, Discussion; numbers only) |
| `katchky2013` (new) | Katchky RN, King GJ, Johnson JA, Athwal GS (2013). The bicipital tuberosity and distal radius are unreliable landmarks for radial head implant alignment. J Shoulder Elbow Surg 22(9):1242-1247. | 10.1016/j.jse.2013.02.013; PMID 23643585 | closed | abstract |
| `vanriet2003` (new) | van Riet RP, Van Glabbeek F, Neale PG, Bortier H, An KN, O'Driscoll SW (2003). The noncircular shape of the radial head. J Hand Surg Am 28(6):972-978. | 10.1016/s0363-5023(03)00426-x; PMID 14642513 | closed | abstract |
| `vanriet2004` (new) | van Riet RP, Van Glabbeek F, Baumfeld JA, Neale PG, Morrey BF, O'Driscoll SW, An KN (2004). The effect of the orientation of the noncircular radial head on elbow kinematics. Clin Biomech 19(6):595-599. | 10.1016/j.clinbiomech.2004.03.002; PMID 15234483 | closed | abstract |
| `couture2019` (new) | Couture A, Hébert-Davies J, Chapleau J, Laflamme GY, Sandman E, Rouleau DM (2017, print 2019). Involvement of the proximal radial ulnar joint in partial radial head fractures: a novel three-dimensional computed tomography scan evaluation method. Shoulder & Elbow 11(2):121-128. | PMC6434964 | not checked (numbers only) | full (via summary of the PMC page; numbers only) |
| `kim2011` (new) | Kim HJ, Yi JH, Jung JW, Cho DW, van Riet R, Jeon IH (2011). Influence of forearm rotation on proximal radioulnar joint congruency and translational motion using computed tomography and computer-aided design technologies. J Hand Surg Am 36(5):811-815. | 10.1016/j.jhsa.2011.01.043; PMID 21527137 | closed | abstract |
| `omori2016` (new) | Omori S, Miyake J, Oka K, Tanaka H, Yoshikawa H, Murase T (2016). In vivo three-dimensional elbow biomechanics during forearm rotation. J Shoulder Elbow Surg 25(1):112-119. | 10.1016/j.jse.2015.07.002; PMID 26422527 | closed | abstract |
| `king1999` (new) | King GJ, Zarzour ZD, Rath DA, Dunning CE, Patterson SD, Johnson JA (1999). Metallic radial head arthroplasty improves valgus stability of the elbow. Clin Orthop Relat Res (368):114-125. | PMID 10613159 | closed | abstract |
| `jensen2003` (new) | Jensen SL, Deutch SR, Olsen BS, Søjbjerg JO, Sneppen O (2003). Laxity of the elbow after experimental excision of the radial head and division of the medial collateral ligament. J Bone Joint Surg Br 85(7):1006-1010. | 10.1302/0301-620x.85b7.14405; PMID 14516036 | closed | abstract |
| `beingessner2004` (new) | Beingessner DM, Dunning CE, Gordon KD, Johnson JA, King GJ (2004). The effect of radial head excision and arthroplasty on elbow kinematics and stability. J Bone Joint Surg Am 86(8):1730-1739. | 10.2106/00004623-200408000-00018; PMID 15292422 | closed | abstract |
| `charalambous2006` (new) | Charalambous CP, Stanley JK, Siddique I, Powell E, Ramamurthy C, Gagey O (2006). Radial head fracture in the medial collateral ligament deficient elbow; biomechanical comparison of fixation, replacement and excision in human cadavers. Injury 37(9):849-853. | 10.1016/j.injury.2006.04.125; PMID 16872610 | closed | abstract |
| `park2004` (new) | Park MC, Ahmad CS (2004). Dynamic contributions of the flexor-pronator mass to elbow valgus stability. J Bone Joint Surg Am 86(10):2268-2274. | 10.2106/00004623-200410000-00020; PMID 15466738 | closed | abstract |
| `lin2007` (new) | Lin F, Kohli N, Perlmutter S, Lim D, Nuber GW, Makhsous M (2007). Muscle contribution to elbow joint valgus stability. J Shoulder Elbow Surg 16(6):795-802. | 10.1016/j.jse.2007.03.024; PMID 17936028 | closed | abstract |
| `pollock2009`, `hassan2015`, `galik2007`, `baeyens2006` (proposed in R16) | see R16 | see R16 | closed | abstract |
| `eckstein1993`, `eckstein1994` (proposed in R15) | see R15 | https://epub.ub.uni-muenchen.de/7856/ ; https://epub.ub.uni-muenchen.de/7939/ | © publishers; repository copies | full (read again today: Methods, Table I) |
| Existing, read again today | `solitro2021` (full, Methods and Results), `zhang2024pruj` (full: tuberosity angles, contact-point construction) | registry | as registry | full |
| Existing, abstracts read again | `morrey1983`, `morrey1991`, `hotchkiss1987`, `sojbjerg1987`, `callaway1997`, `floris1998`, `shukla2016`, `tay2010`, `matsuki2010` | registry | as registry | abstract |
| Existing, cited | `mingo2025`, `hayami2017`, `biewener2019`, `edwards2018`, `tubbs2006`, `martin1958`, `vannitamby2025`, `roth2021`, `camp2018`, `miguel2017`, `vantrigt2021`, `wegmann2015`, `regan1991` | registry | as registry | as registry |
| Atlas | `bodyparts3d-2009` (release 4.0 meshes FJ3349, FJ3391; landmarks.json) | registry | CC BY 4.0 | committed files |

Downloaded copies of `eckstein1993`, `eckstein1994`, `zhang2024pruj` and `solitro2021` and the `deschrijver2019` page were kept in the session scratchpad only. Only numbers were taken from the closed and NC-ND texts. The `couture2019` numbers came through a summarising fetch of the PMC page, not a direct read of the text. Treat them as a lead until they are read.

## Access needed

| Citation | DOI / URL | What it would give | Who to ask |
|---|---|---|---|
| Deschrijver M et al. 2019, per-subject data | 10.1177/1758573219831285 | Per-subject LARH-X and PRUJ-Neu, to set a population distribution and to check the atlas's 37° outlier | the authors (Ghent University Hospital) |
| Katchky RN et al. 2013, J Shoulder Elbow Surg | 10.1016/j.jse.2013.02.013 | The angles' sense, which side, and the subjects; whether the tuberosity and styloid lie on opposite sides | a library |
| van Riet RP et al. 2003, J Hand Surg Am | 10.1016/s0363-5023(03)00426-x | How "neutral" and "perpendicular" were defined; the diameters | a library |
| Kim HJ et al. 2011, J Hand Surg Am | 10.1016/j.jhsa.2011.01.043 | Translation by direction and by position, per subject | a library |
| Omori S et al. 2016, J Shoulder Elbow Surg | 10.1016/j.jse.2015.07.002 | Radial head translation (mm) relative to the humerus, supination to pronation, in vivo | a library |
| Shukla DR et al. 2016, J Shoulder Elbow Surg | 10.1016/j.jse.2016.04.008 | Moment and force applied; gap against load with the PB intact and the AB cut | a library |
| King GJ et al. 1999; Jensen SL et al. 2003 | PMID 10613159; 10.1302/0301-620x.85b7.14405 | Applied moments, and angle against flexion for the MCL-cut joint with and without the radial head | a library |
| A higher-resolution radius and ulna (BodyParts3D's own higher-polygon release, or an open CT-derived set) | – | The atlas's own head oval and tuberosity, which the 388-vertex mesh cannot give | the owner: choose a dataset |
