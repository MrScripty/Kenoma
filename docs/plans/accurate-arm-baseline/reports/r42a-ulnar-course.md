# R42a: the ulnar nerve's course round the elbow, its regional strain, the cubital tunnel, and vein room at large flexion

Research lane R42a, 2026-11-29, base `feature/accurate-arm-baseline` (fast-forwarded at the start; it equals GitHub's
`main`). Reading and web research only: no cargo, no build, no test, no simulation. One research helper searched the
vein literature (question 4); the lane did questions 1–3 itself and re-read `mihata2025`'s tables from the copy in
`local/research-data/r31a/mihata/`. The questions come from `reports/neurovascular-volume-3.md` (NV3) sections 1.3,
3 and 6.

**Words used here.**
- *Cubital tunnel*: the passage behind the medial epicondyle (the bony knob on the inner side of the elbow). The ulnar
  nerve runs through it from the upper arm into the forearm.
- *Retrocondylar (epicondylar) groove*: the bony gutter on the back of the medial epicondyle that the nerve lies in.
- *Cubital tunnel retinaculum (CuTR), Osborne's ligament*: the fibrous band that roofs the groove, from the medial
  epicondyle to the olecranon (the point of the elbow). Distal to it the roof is the aponeurosis (flat tendon sheet)
  between the two heads of flexor carpi ulnaris (FCU). The names are used loosely in the literature (Wali et al. 2018's
  topic, not registered here); this report says which structure each source means.
- *Arcuate ligament*: an older name, used by some authors for the retinaculum and by others for the FCU aponeurosis.
- *Anconeus epitrochlearis*: a small extra muscle that replaces the retinaculum in some people.
- *Subluxation / dislocation (instability)*: the nerve rides onto the tip of the epicondyle (subluxation) or right over
  it to the front (dislocation) when the elbow bends.
- *Excursion*: how far a point of the nerve slides along its course against something named (here bone).
- *Gauge*: the stretch of nerve over which a strain is measured. *Slack length*: its length with no load.
- *Waviness (slack)*: a nerve that is shorter than its path is not straight; it lies in gentle curves, which straighten
  before the nerve itself stretches.
- *No-slide bound*: the strain a gauge would have if the nerve could not slide through either end of it.
- *Like for like*: the model's quantity, posture and condition made to match the measured ones before comparing.

*(measured)*, *(derived: how)* and *(judgement)* label each value. "n" is specimens or subjects. "Abstract" means only
the abstract was read: such a value is a lead or a printed reference, never an acceptance target
(`reference/sources/README.md`).

---

## Summary

1. **Where the path lengthens.** Every study that looked finds the nerve's lengthening and its strain peak **behind
   the medial epicondyle and in the 2–4 cm just above it**:
   - the largest strain directly behind the epicondyle (`toby1998`, 20 cadavers; `grewal2000`, 23 %; `mahan2015`,
     28 ± 1 % in the articular segment);
   - the largest excursion 2 cm above it, 10.5 mm (`nagashima2021`);
   - a point at the epicondyle does not move against it, while 3 cm above it the nerve slides 7 ± 3 mm and 14 cm above
     it 2 ± 2 mm (`novak2012`, 11 fresh cadavers): a "slack region" just above the epicondyle is taken up.
   - The model puts the whole elbow crossing **distal** to its tunnel station (a wrap of radius 9.74 mm about the
     flexion axis after the station at the epicondyle–olecranon midpoint). Above that station the path is a straight
     humerus-carried line, which is why NV3's no-slide bound is 0.
2. **Mihata's segments, re-read.** The rise from 6.4 to 14.1 % is part slack and part stretch (Table 3):
   - in extension the segment next to the tunnel is the slackest (−9.2 ± 3.7 SEM %);
   - at 90° the most stretched segments are 1–3 cm above the tunnel entrance (+8.9 and +7.6 %), not the last one
     (+4.9 %).
   - So the gradient needs both a lengthening path above the tunnel station and a slack (waviness) region there. Bed
     grip alone cannot make it (NV3 1.3).
   - Mihata's Table 1 gives the gliding of each segment with wrist motion: at 90° and supinated, 1.9 → 5.4 mm, rising
     distally. It is a full-text, like-for-like series that no test uses yet.
3. **The tunnel's roof and groove** have measured sizes:
   - roof length 32.1 ± 4.8 mm (`munro2024`, 60 embalmed elbows; men 34.1, women 29.6);
   - the retinaculum lengthens by 45 % from full extension to full flexion (`schuind1995`) and starts to stretch at 60°
     (`james2011`);
   - the groove's angle runs from 168° (flat) at mid-epicondyle to 97–109° (deep) at its ends (`przyklenk2024`, 400
     CTs). No source gives the groove's radius or the nerve's distance from the flexion axis.
4. **Instability is common but not the default.** Rates are 37 % by examination (`calfee2010`, 400 elbows) and 11–56 %
   by ultrasound in healthy adults. The default stays a nerve held in its groove *(judgement)*.
5. **The tunnel narrows.** Its area falls by 30–41 % and the nerve's by 33–50 % from extension to 135° (`gelberman1998`,
   20 cadavers). Pressure rises past 90° (`gelberman1998`, `green1999`, `macnicol1982`). No healthy living value was
   found.
6. **Veins (helper):** **no study measured any arm vein at more than one elbow angle.** The only geometry at 90–120° is
   the brachial artery's distance from the humerus (`salihov2022`, full, 30 unfixed cadavers). That gap widens by
   1.5–1.7 mm from 0° to 90° and narrows by only 0.6–1.0 mm to 120°. So the cubital fossa's contents are rearranged in
   flexion, not squeezed out. A room that goes to −14 × the free lumen contradicts that.
7. **New sources:** 18 entries in `reference/sources/r42a.toml`; R42a notes added to 18 entries. Data requests are in
   `data-requests.md` 1.R42a. `sources.py check`: 2,455 ok.

---

## 1. The nerve's course round the elbow

### 1.1 The model today (`models/arm/nerves/nerves.json`, `nerve-spec.toml`)

| Station | Body | Provenance |
|---|---|---|
| 6 arcade of Struthers, 48.2 mm above the medial epicondyle | humerus | measured (`patra2026`) |
| 7 cubital tunnel, the epicondyle–olecranon midpoint "under Osborne's band" | humerus | judged (`odriscoll1991`, R18a 8) |
| wrap after station 7: radius 9.74 mm about the flexion axis, on the humerus | humerus | derived: the tunnel point's offset from the axis |
| 8 between the heads of FCU, 30 mm below the inter-epicondylar line | ulna | judged (no measured distance) |

- Between stations 6 and 7 the line is straight and carried by the humerus, so its bed cannot lengthen. That is NV3's
  no-slide bound of +0.00 %.
- All the elbow's lengthening of the path happens distal to station 7, about the wrap.
- Mihata's gauge (Struthers to the tunnel's entrance) therefore sees only nerve drawn out through the station, and that
  is uniform along the free span.

### 1.2 What is measured about the course

| Source (read) | n, sex, age; preparation | Method | Values |
|---|---|---|---|
| `patra2026` (full; already used) | 46 limbs of 23 formalin cadavers, 17 M 6 F, 55–75 y | dissection | arcade present in 80.4 %, 5.23 ± 1.13 cm long, 4.82 ± 1.25 cm from the medial epicondyle *(measured)* |
| `odriscoll1991` (abstract) | 27 cadaver elbows | dissection | the roof's proximal edge is a band **about 4 mm wide** from the epicondyle to the olecranon, square to the FCU aponeurosis. Type 0 (absent) 1/27; **Ia, lax in extension and taut in full flexion, 17/27**; Ib, tight short of full flexion (90–120°), 6/27; II, anconeus epitrochlearis, 3/27 *(measured)* |
| `munro2024` (full, CC BY) | 60 elbows of 30 embalmed donors, 17 M 13 F; elbow angle not controlled | dissection, calipers | roof length (epicondyle to olecranon) **32.1 ± 4.8 mm** (20.2–44.1, n 60); men 34.1 ± 4.1, women 29.6 ± 4.6 (P < 0.001); width 23.4 mm (n 48); thickness median 0.18 mm; tunnel diameter median 7.9 mm (n 48); anconeus epitrochlearis 5 % (5.0–13.3 % in five other series, its Table 8) *(measured)*. The nerve's diameter is shrunk by fixation and not taken |
| `schuind1995` (abstract) | cadavers, n not given | stereophotogrammetry | the retinaculum lengthens **45 %** from full extension to full flexion. The nerve above the tunnel elongates significantly; below it, not *(measured)* |
| `james2011` (abstract) | 11 fresh-frozen arms | lengths at 15, 30, 45, 90, 120 and 135°; 3-D digitised tunnel at 15, 45, 90 and 135° | retinaculum and nerve lengths both rise with flexion and are greater at 90–135° than at 15–30°. The retinaculum **begins to stretch at 60°**. Tunnel area less at 135° than at 45° or 90°. No values in the abstract |
| `przyklenk2024` (full, CC BY) | 400 elbow CTs, 232 M (42.5 y), 168 F (47.3 y) | groove angle at its deepest point, four axial planes | mid-epicondyle 168.1 ± 13.6°; midway 144.8 ± 16.7°; the groove's proximal end 108.9 ± 18.5°; the epicondyle's distal end 96.8 ± 20.2° (SD) *(measured)*. Flatter in men distally. No depth or radius |
| `patel1998` (abstract) | fresh cadavers | MRI at 0°, 90° and full flexion, 1 mm, 3-D | the nerve is **tortuous in extension and straightens progressively with flexion**. It shifts forward in the tunnel and flattens against the epicondyle. The tunnel turns from round to elliptical, and fat surrounds the nerve except next to the epicondyle |
| `hasegawa2022` (abstract) | 10 fresh cadavers | ultrasound probe fixed to the ulna, 0–120° | Osborne band to trochlea distance falls at every angle; nerve to trochlea falls 0 → 90°; the nerve flattens significantly from 60° |
| `saeki2026` (abstract) | 15 healthy adults, 11 M 4 F | 3 T MRI at 0°, 45° and 90°, 3-D models averaged on the humerus | median–ulnar nerve distance 20 mm above the epicondyle: 35.3, 33.6, 33.3 mm (n.s.) *(measured)*. The only living 3-D trajectory of the nerve through flexion found |
| `yang2013` (abstract) | 13 healthy controls (and 26 patients) | ultrasound, extension and flexion | at the tunnel's inlet the nerve moves **1.76 ± 1.51 mm** (SD) toward the epicondyle (patients 4.22 ± 3.79) *(measured)* |

**Not found** (searched in PubMed and Europe PMC): the groove's radius of curvature; the nerve's distance behind the
flexion axis; and the nerve's path length across the elbow by angle in living people. `apfelberg1973`'s "5 mm per 45°"
for the epicondyle–olecranon distance is quoted by reviews. The PubMed record has no abstract, so it is not taken.

### 1.3 Instability (subluxation and dislocation)

| Source (read) | Subjects | Method | Rate |
|---|---|---|---|
| `calfee2010` (abstract re-read; R18a read it in full) | 400 elbows of 200 volunteers | examination by three blinded examiners | hypermobile in **37 %** of elbows, bilateral in 30 % of subjects *(measured)* |
| `childress1975` (abstract) | elbows examined (count not in the abstract) | examination | 16.2 % *(measured)* |
| `vandenberg2013` (abstract) | 70 healthy controls (342 patients) | ultrasound | subluxation 5.7 %, dislocation 5.7 % *(measured)* |
| `cornelson2019` (abstract) | 42 asymptomatic adults, 25 M 17 F, 22–40 y | ultrasound, three positions | 56 % of subjects *(measured)* |
| `nakagawa2026` (abstract) | 74 healthy children (144 elbows), 7–12 y | ultrasound at 0, 30, 60, 90 and 120° | stable in more than 97 % at 0–30°; unstable in 60.4 % at 90° and 94.4 % at 120°. Female sex OR 3.61 *(measured; children)* |

The rates differ with method and definition. Taking 11–56 % in healthy adults by ultrasound, and 37 % by examination, a
stable nerve is the majority in every adult series but one (`cornelson2019`, 56 %, n 42). **The default stays a nerve
held behind the epicondyle at all angles** *(judgement)*. Instability is recorded as subject metadata (sex, laxity) for
later personalisation, not built.

---

## 2. Regional strain and excursion with flexion (and wrist and shoulder posture)

### 2.1 Mihata's protocol, re-read by segment (`mihata2025`, full; Tables 1–3)

Seven fresh-frozen limbs, 2 F 5 M, 66.4 y; shoulder 60° in the scapular plane; beads 1 cm apart sutured at 45°.
Segment 1 is proximal and segment 6 ends at the tunnel's entrance. Values are mean ± SEM; the SD is SEM × √7
*(derived)*.

| Segment (distance above the entrance) | 1 (5–6 cm) | 2 (4–5) | 3 (3–4) | 4 (2–3) | 5 (1–2) | 6 (0–1) |
|---|---|---|---|---|---|---|
| Strain from slack, extension, % | −5.5 ± 2.4 | −2.2 ± 4.0 | −3.8 ± 2.0 | −1.9 ± 1.7 | −3.6 ± 3.2 | **−9.2 ± 3.7** |
| Strain from slack, 90°, % | +1.0 ± 3.0 | +3.5 ± 1.9 | +3.4 ± 1.6 | **+8.9 ± 1.2** | **+7.6 ± 4.3** | +4.9 ± 2.2 |
| Change, % (SD derived) | 6.4 ± 1.4 (3.7) | 5.7 ± 2.8 (7.4) | 7.2 ± 3.1 (8.2) | 10.8 ± 2.2 (5.8) | 11.2 ± 2.6 (6.9) | 14.1 ± 3.1 (8.2) |
| Length change, mm | 0.7 | 0.6 | 0.8 | 1.2 | 1.0 | 1.4 |
| Gliding with wrist flexion → extension, elbow 90°, supinated, mm (Table 1; SD derived) | 1.9 ± 0.4 (1.1) | 2.0 ± 0.4 (1.1) | 2.6 ± 0.3 (0.8) | 2.3 ± 0.5 (1.3) | 3.8 ± 0.6 (1.6) | 5.4 ± 1.1 (2.9) |
| The same, elbow extended, supinated | 1.4 ± 0.4 | 0.7 ± 0.2 | 0.4 ± 0.1 | 0.9 ± 0.2 | 0.8 ± 0.1 | 1.1 ± 0.2 |
| The same, elbow 90°, pronated | 1.4 ± 0.3 | 1.7 ± 0.3 | 1.8 ± 0.3 | 1.9 ± 0.4 | 2.9 ± 0.6 | 4.0 ± 0.7 |
| Gliding with forearm supination → pronation, wrist neutral, 90° (Table 2) | 0.3 ± 0.1 | 0.3 ± 0.1 | 0.4 ± 0.1 | 0.4 ± 0.1 | 0.3 ± 0.1 | 0.6 ± 0.2 |

How Mihata measures gliding (Methods): the distance from each segment's midpoint, along the segment's line, to the
plane through the epicondyle's reference screw, less the segment's own length change. It is the nerve's slide against
the humerus, at each segment.

**What the table says** *(derived from the table, with one judgement)*:
- **Slack.** In extension the segment next to the tunnel is the slackest (−9.2 %). Of its 14.1-point change, 9.2 points
  are slack taken up. For segments 4 and 5 it is 1.9 and 3.6 points.
- **Stretch.** At 90° the most stretched material lies **1–3 cm above the entrance** (+8.9, +7.6 %), against +1.0 to
  +3.5 % further up. A stretch gradient in a sliding nerve needs a tether or friction between the segments. Here that
  is the nerve's contact as it turns round the epicondyle, which begins above the tunnel's entrance *(judgement,
  agreeing with `toby1998`, `nagashima2021` and `novak2012` below)*.
- **The wrist's pull reaches the elbow at 90°, not in extension.** At 90° the gliding with the wrist rises distally to
  5.4 mm. With the elbow straight it is 0.4–1.4 mm. The model's Table 4 strain change is +0.12 % against +2.8 % (NV3
  1.4). The gliding table is the like-for-like test of the same fault, segment by segment.

### 2.2 Other regional series (cadaver unless stated)

| Source (read) | n; preparation | Gauge and site | Motion | Values |
|---|---|---|---|---|
| `toby1998` (abstract) | 20 unembalmed intact cadavers | microstrain gauge implanted through a small incision, **5 positions round the elbow** | flexion to maximum | the maximum strain is **directly behind the medial epicondyle** at maximum flexion, less above and below it; maxima 0–14 %, over 10 % in 25 % of nerves *(measured)* |
| `grewal2000` (abstract) | cadavers, n not given | elongation and excursion by region | flexion | the greatest elongation **23 %** and excursion **14 mm** are in the epicondylar groove; in situ decompression cuts the groove's elongation to 6 % and raises the elongation above it to 19 % *(measured)* |
| `mahan2015` (abstract) | 7 fresh arms | markers 1 cm apart, centred on the retrocondylar region | elbow flexion and wrist extension, combined | the articular segment strains more than the segments above and below: maximum **28 ± 1 %**, with **11.6 ± 1.8 mm** of distal translation. Tethering to the retinaculum moves the peak distally *(measured)* |
| `nagashima2021` (abstract; open text blocked to our tools) | 4 fresh-frozen | displacement sensor at 8 points 20 mm apart | 0 → 120° | excursion largest **2 cm above the epicondyle, 10.5 mm**; small and alike below it. Strain 2–4 cm above: 15 % (0–60°) and 3 % (60–120°); 6–8 cm above: 5 % and 9 % *(measured)* |
| `nagashima2022` (full, re-read) | 6 fresh-frozen transthoracic, 5 M 1 F, 77 y (61–95) | coil gauge, needles 15 mm apart, 2 cm above the epicondyle, laid in extension | 0 → 125°; shoulder 110° abduction with 90° external rotation, maximum forearm rotation and wrist extension | **13.2 ± 6.9 %** (control). "We could not evaluate movement within 2 cm of the medial epicondyle because the nerve was bent with elbow flexion" *(measured)* |
| `novak2012` (abstract) | 11 fresh cadavers | clips at the epicondyle (A), 3 cm (B) and 14 cm (C) above | full extension → full flexion | A does not move against the epicondyle (it moves with the forearm round it); **B 7 ± 3 mm**, **C 2 ± 2 mm**. The nerve did not stretch: a slack region above the epicondyle was taken up. Releasing the septum and the canal of Struthers changed nothing *(measured)* |
| `aoki2005` (abstract) | 7 fresh-frozen transthoracic | caliper and gauge at the proximal tunnel | 45 → 90 → 120° → maximum, four throwing postures | movement up to **12.4 ± 2.4 mm**, strain up to 13.1 ± 6.1 % at maximum flexion *(measured)* |
| `wright2001` (abstract) | 10 arms of 5 fresh-frozen transthoracic | laser on a caliper fixed to bone; DVRT strain device | elbow 10 → 90°; shoulder 30 → 110° abduction; wrist 60° extension → 65° flexion | at the elbow **5.1 mm** for the elbow, **4.9 mm** for the shoulder; 13.6 mm at the wrist for the wrist; 21.9 mm at the elbow for all combined; strain of 15 % or more at the elbow with flexion *(measured)* |
| `schuind1995` (abstract) | cadavers | stereophotogrammetry | full extension → full flexion | the nerve above the tunnel lengthens significantly; below it, not *(measured)* |
| `vinitpairot2019` (abstract) | 30 fresh-frozen elbows | elongation | daily-activity postures | phone posture 6.3 %; +69.1 % with gliding restricted *(measured)* |
| `bauknight2024` (abstract) | 8 fresh-frozen limbs | nerve clamped 8 cm above; load cell at 8 → 1 cm below, the tissue cut back 1 cm at a time | full flexion, 0–5 % distraction | tension greatest when the distal clamp is **4–6 cm below the epicondyle**: the forearm's first 6 cm hold the nerve back *(measured, no values in the abstract)* |
| `dilley2007` (abstract, in vivo) | living adults | ultrasound | wrist 40° extension, elbow 90°, shoulder 50° abduction | the wrist slides the nerve up to 4 mm in the forearm; elbow flexion and shoulder abduction slide it "remarkably little" there |
| `saeki2026`, `yang2013` (abstracts, in vivo) | 15 and 13 healthy adults | MRI 3-D; ultrasound | 0, 45, 90°; extension → flexion | see 1.2 |

**No living study measures the ulnar nerve's strain or excursion at the elbow during elbow flexion.** The systematic
review by Szikszay et al. (2017) (one ulnar study among 22; not registered) agrees.

**The common picture** *(judgement from the table)*:
- the path lengthens behind the epicondyle (`toby1998`, `grewal2000`, `mahan2015`);
- the nerve is drawn distally from above. Its slide is largest 2–3 cm above the epicondyle (`nagashima2021`,
  `novak2012`) and small at 14 cm (`novak2012`) and below the tunnel (`nagashima2021`, `schuind1995`);
- the material within 3 cm above the epicondyle carries slack in extension (`novak2012`, `patel1998`, Mihata segment
  6), and its stretch at 90° peaks 1–3 cm above the entrance (Mihata segments 4–5).

### 2.3 Like for like with Mihata

None of 2.2 can be pooled with `mihata2025` (R31a 2.5's rule): the gauges, postures, ranges or read depths differ.
`mihata2025` stays the only asserted ulnar strain target. The others are printed references until their full texts
are read.

---

## 3. The cubital tunnel: volume and pressure with flexion

| Source (read) | n; condition | Values |
|---|---|---|
| `gelberman1998` (abstract) | 20 cadavers; MRI at three levels; ultrasound-guided catheters 0–130° | extension → 135°: tunnel area **−30, −39, −41 %** (at the epicondyle, under the aponeurosis, under FCU); nerve area **−33, −50, −34 %**. Intraneural pressure above extraneural at 90–130° (+45 % at 130°), and 4 cm above the tunnel from 120° *(measured)* |
| `james2011` (abstract) | 11 fresh-frozen | tunnel area less at 135° than at 45° or 90°; at 90° the tunnel and nerve areas correlate at the epicondyle |
| `green1999` (abstract) | 19 cadaver elbows | pressure rises with flexion at the epicondyle and 3 cm distal; higher distally, under the common flexor aponeurosis; releasing the arcuate ligament lowers only the proximal pressure |
| `macnicol1982` (abstract; in `tunnel-pressures.toml`) | fresh cadavers | rises significantly beyond 90°, more with the shoulder abducted |
| `werner1985`, `iba2006` (in `tunnel-pressures.toml`) | patients | 9 → 63 mmHg at 120° (werner); 105 / 29 / 18 mmHg at 1 / 2 / 3 cm into the tunnel at 130° (iba) |
| `duan2022` (full; in `k_multi_nerves_r18a.csv`) | 16 living controls (7 F 9 M, 60.7 y; 30 elbows), ultrasound | nerve area at the tunnel 8.83 ± 3.03 mm² extended, 7.76 ± 2.45 mm² at 90° *(measured)* |

**Why it matters for the strain** *(judgement)*:
- The narrowing tunnel and the tightening retinaculum (from 60°) press the nerve against the epicondyle (`patel1998`,
  `hasegawa2022`).
- That pressure is what makes the turn a frictional contact, rather than a free pulley, from about 60° on. It fits
  Mihata's stretch peaking above the entrance.
- No source measures friction or contact force at the groove.
- Nothing here is a model input yet: the line model has no tunnel cross-section. The healthy, living pressure is still
  unmeasured (`tunnel-pressures.toml`, R23a 5.2).

---

## 4. Vein geometry and room at 60–140° (research helper)

The helper searched PubMed and Europe PMC (vein, Doppler, plethysmography, PICC, dialysis, venipuncture,
compartment-pressure terms; English and Japanese).

**No study measured any deep or superficial arm vein at more than one elbow angle**, by any method. What exists:

| Source (read) | n; method | Values |
|---|---|---|
| `salihov2022` (full, CC BY-NC-ND: numbers only) | 30 unfixed cadaver elbows, 16 F 14 M, 22–65 y; lead white in the artery; lateral radiographs; 30 living MRIs at 0° | brachial artery to the anterior humerus, median, mm, 0° / 90° / 120°: 5 cm above the joint line **26.9 / 28.6 / 27.8**; at the joint line **15.3 / 16.8 / 15.8**; at the radial neck **19.7 / 21.4 / 20.8**. MRI at the joint line 15.7, not different *(measured)*. So 0 → 90° adds 1.5–1.7 mm and 90 → 120° removes 0.6–1.0 mm *(derived: difference of medians)* |
| `enad2011` (not read; excerpt only) | 11 fresh-frozen; fluoroscopy | artery to the distal humerus 12.2, 17.7, 21.2, 21.7, 21.2 mm at 0/30/60/90/110°, levelling after 90°. Not verified at source |
| `hackl2015` (abstract) | 11 fresh-frozen; 3-D radiographs | median nerve to the coronoid tip 5.4 ± 1.3 mm extended, 9.1 ± 2.3 mm at 90° (SD) |
| `miller1995` (abstract) | 7 cadaver pairs, frozen at 90° or extended | nerves further from bone at 90° than in extension |
| `berger2024` (full, CC BY) | 57 patients (30 F), 40 y, supine, elbow extended | cubital vein 3.9 [3.4–5.1] mm (median [IQR]), unchanged by shoulder retroflexion; 4.8 mm with a 60 mmHg tourniquet; forearm cephalic 1.1 mm |
| `moore2014anae` (abstract) | 38 conscious adults; Doppler | the arteries round the cubital tunnel keep flowing at 120° of flexion |
| `antonio2025` (abstract) | 23 dialysis patients | fistula flow unchanged by elbow flexion (arterialised veins) |
| `battaglia2002` (abstract) | 29 children with fractures | forearm compartment pressures rise past 90° of flexion, most in the deep volar compartment near the elbow; no values per angle |

**What it means for the model's room** *(judgement)*:
- In passive flexion the neurovascular bundle in front of the elbow moves **away** from the humerus up to 90°. From
  90° to 120° it comes back only 3–6 % (`salihov2022`; `enad2011` and `hackl2015` agree on the direction).
- The cubital fossa's contents are rearranged, not removed. The artery stays open at 120° in healthy adults; reported
  flexion occlusions all have a pathological cause (the helper's case reports).
- So NV3's negative linear rooms (to −14.4 × the free lumen at 60°) are an artefact of the projection, as NV3 itself
  concluded (NV3 3).
- **Whether a vein closes at deep flexion is unmeasured.** The model's held stations at 60° (up to 29 mmHg) are neither
  supported nor ruled out. `battaglia2002` and `gelberman1998` show that tissue pressure rises past 90°, but they give
  no value a vein could be tested against.

---

## 5. How the model should use each value

| Value | Use | Label |
|---|---|---|
| `mihata2025` Table 3 total (9.3 ± 2.6 % SD) | asserted target, unchanged | measured |
| `mihata2025` Table 3 per segment (changes, and strains from slack) | printed now; segment changes are candidates for assertion once the path change (6.1 item 1) lands; strains from slack wait for waviness | measured |
| `mihata2025` Tables 1–2, gliding by segment | new like-for-like test (6.2 T2); a candidate for assertion | measured |
| Arcade 48.2 mm above the epicondyle (`patra2026`) | input, unchanged | measured |
| Roof (retinaculum) length 32.1 ± 4.8 mm; men 34.1, women 29.6 (`munro2024`) | check on the model's epicondyle–olecranon span; subject metadata by sex | measured (embalmed, posture uncontrolled) |
| Retinaculum +45 % extension → full flexion (`schuind1995`); stretch from 60° (`james2011`) | printed check of the bones' epicondyle–olecranon distance through flexion | measured, abstract |
| Groove angles 168 → 97° (`przyklenk2024`) | shape check of the model's humerus groove where the new wrap sits | measured |
| The turn starts above the tunnel's entrance (`toby1998`, `grewal2000`, `mahan2015`, `nagashima2021`, `novak2012`) | where to place the wrap's start; not a fitted number | judgement from measurements |
| Excursion profile: `novak2012` 0 / 7 ± 3 / 2 ± 2 mm; `nagashima2021` 10.5 mm at 2 cm; `aoki2005` 12.4 ± 2.4; `mahan2015` 11.6 ± 1.8; `wright2001` 5.1 mm (10 → 90°) and 4.9 mm (shoulder) | printed references | measured, abstracts |
| A slack region above the epicondyle (`novak2012`, `patel1998`, Mihata segment 6) | the place for waviness when it is modelled (NV3 6.2) | judgement from measurements |
| Instability 11–56 % (ultrasound), 37 % (examination) | default stays stable; metadata only | measured; default judged |
| Tunnel area −30/−39/−41 %, nerve −33/−50/−34 % (`gelberman1998`) | printed check once the tunnel is a volume channel | measured, abstract |
| Brachial bundle to humerus at 0/90/120° (`salihov2022`) | printed check of the volume's bundle path; supports a bounded room | measured |
| Cubital vein 3.9 mm extended (`berger2024`) | extension baseline, like `mahler2011` | measured |

---

## 6. Proposals for the next neurovascular round

### 6.1 Model changes (ranked)

1. **Start the elbow's turn above the tunnel station.** The anatomy lane owns `nerves.json`.
   - Replace the held cylinder after station 7 with a wrap on the back of the medial epicondyle: the groove of the
     model's humerus. Its contact begins at the groove's proximal end (`przyklenk2024`'s M3 plane, found on the model's
     own bone) and ends at the FCU heads.
   - Keep the retinaculum as the roof: a ring whose olecranon end is carried by the ulna, so that it tightens with
     flexion.
   - The radius comes from the bone surface, not from a fitted number.
   - Expected *(derived from the geometry, to be checked by the run)*: the bed between Struthers and the tunnel's
     entrance lengthens with flexion, so the no-slide bound becomes positive. Mihata's distal segments then take more
     of the change.
   - Do not tune it to Mihata. The test band is unchanged.
2. **Then a slack region above the epicondyle.** The model's line has no waviness. `novak2012` and Mihata segment 6
   locate the slack, but they do not size it per millimetre (Mihata's absolute strains are chords).
   - When waviness is modelled (R31a item 7), put it there, from a measured slack (data request: the authors'
     per-specimen bead coordinates).
   - Only then can the strains from slack (−9.2 → +4.9 % at segment 6) become a target.
3. **The forearm bed's cadaver grip.** The wrist's pull reaches the elbow in Mihata's specimens (Table 1 at 90°) but
   not in the model (Table 4, NV3 1.4).
   - After item 1, re-run Table 4 and the new gliding test before changing the cadaver bed (`kleinrensink1995`,
     embalmed).
   - `bauknight2024` puts the forearm's tethers within 6 cm of the epicondyle. That is where a fresh-tissue bed
     would differ.
4. **Veins: a room that cannot go negative.** Re-base `WallReader`'s room at each settled angle, or read the walls'
   contact with the vein's own surface (NV3 3). A bounded room agrees with `salihov2022`'s small 90 → 120° change.
   Vein closure at deep flexion stays labelled judged until a vein is measured.

### 6.2 Like-for-like tests

| # | Test (proposed name) | Condition | Target | Status |
|---|---|---|---|---|
| T1 | `ulnar_strain_proximal_to_the_cubital_tunnel_with_elbow_flexion` (exists) | unchanged | 9.3 ± 2.6 % (SD) | asserted, fails today (6.39 %) |
| T2 | `ulnar_gliding_by_segment_with_wrist_motion_in_mihata_s_specimens` | Mihata's specimen (cut at the cord, shoulder 60°, cadaver bed opened over the gauge); six segment midpoints; gliding = change in the along-segment distance to the plane through the medial epicondyle, less the segment's length change; wrist +87° → −79°; elbow 0° and 90°; supinated −85° and pronated +76.9° | Table 1 per segment (e.g. 90° supinated 1.9, 2.0, 2.6, 2.3, 3.8, 5.4 mm; SD = SEM × √7) | new; print first, then assert (full text) |
| T3 | `ulnar_gliding_by_segment_with_forearm_rotation_in_mihata_s_specimens` | as T2, wrist neutral, supination → pronation at 0° and 90° | Table 2 (90°: 0.3–0.6 mm) | new; print, then assert |
| T4 | Mihata's six segment changes, and the strains from slack | as T1 | Table 3 per segment | print now; assert the changes after 6.1 item 1; the strains from slack after waviness |
| T5 | `ulnar_excursion_above_the_epicondyle_novak` | root tied (whole cadavers), cadaver bed intact, shoulder at rest; material points at the epicondyle and 30 mm and 140 mm above it; full extension → the model's full flexion; also with the bed opened to Struthers | 0, 7 ± 3, 2 ± 2 mm (spread type unknown) | printed (abstract) |
| T6 | `ulnar_excursion_profile_nagashima2021` | 8 points 20 mm apart round the epicondyle, 0 → 120° | peak 10.5 mm at 2 cm above | printed (abstract; full text to download by hand) |
| T7 | Excursion at the proximal tunnel against bone | 10 → 90° (`wright2001`: 5.1 mm); to maximum (`aoki2005` 12.4 ± 2.4; `mahan2015` 11.6 ± 1.8; `grewal2000` 14) | as listed | printed (abstracts; postures differ) |
| T8 | `the_epicondyle_olecranon_span_through_flexion` | bones only: the medial epicondyle's posterior point to the olecranon's medial edge (the retinaculum's attachments) | 32.1 ± 4.8 mm in extension (`munro2024`; 34.1 men); +45 % to full flexion (`schuind1995`); stretch from 60° (`james2011`) | print; the length is full text (embalmed), the change abstract |
| T9 | The nerve stays behind the epicondyle | 0–140°, living bed | `yang2013` 1.76 ± 1.51 mm toward the epicondyle at the inlet; the stable majority (`calfee2010`) | printed |
| T10 | `saeki2026` median–ulnar distance 20 mm above the epicondyle | living bed, 0/45/90° | 35.3, 33.6, 33.3 mm | printed (abstract); the 3-D models are a data request |
| T11 | Vein rooms never negative | every wall station, 12° → 140° | room ≥ 0 | invariant (not a measurement) |
| T12 | `the_brachial_bundle_s_distance_from_the_humerus_through_flexion` | volume bodies at rest, the brachial artery's centreline to the anterior humeral cortex 5 cm above the joint line, at the joint line and at the radial neck, 0°, 90°, 120° | `salihov2022` medians (IQRs in the paper) and the sign of each change | printed (cadaver, like the model's bending at rest); 120° waits for NV3's 110° solver failure |

**No test is loosened.** T1's band is unchanged, and T2–T4 are the same specimens' own series.

---

## 7. Data requests (listed in `data-requests.md` 1.R42a, not sent)

- **Library (full texts):**
  - `james2011`: the retinaculum and nerve lengths at 15–135°, the retinaculum's thickness, and the tunnel areas;
  - `novak2012`: the marker distances and the angles of "full" extension and flexion;
  - `schuind1995`: n, and the nerve's elongation above and below the tunnel;
  - `toby1998`: the five positions' strains by angle;
  - `mahan2015`: segment strains and translations by position;
  - `grewal2000`: n and the segment definitions;
  - `gelberman1998`: the pressures by angle and the areas in mm² (already listed by R23a);
  - `green1999`: the pressures;
  - `yang2013`: the controls' distances;
  - `apfelberg1973`: the epicondyle–olecranon distance by angle;
  - `enad2011`, `battaglia2002`, `moore2014anae` (from the helper).
- **By hand:** `nagashima2021`'s open full text (MDPI refuses our tools; already on R23a's list).
- **Authors:**
  - Saeki et al.: the averaged 3-D ulnar nerve models at 0°, 45° and 90° in the humerus's frame, with the flexion axis.
    That is the measured path the wrap should be checked against.
  - Mihata et al.: each bead's coordinates against the epicondyle screw, per specimen (extends the existing request).
    It would give the slack per segment.
  - Salihov et al.: per-specimen values, and whether the brachial veins show on the radiographs or MRIs.
- **New measurement:** ultrasound areas of the brachial, radial and ulnar venae comitantes and the median cubital vein
  at 0°, 60°, 90°, 120° and 140° in living adults, with and without a cuff. None exists (the helper's main finding).
  Also in vivo MRI of the ulnar nerve's path length across the elbow at the same angles.

---

## 8. Sources

**New** (`reference/sources/r42a.toml`, 18 entries; each DOI checked on Crossref, PMIDs on PubMed, 2026-11-29):
- the lane: `james2011`, `green1999`, `apfelberg1973` (record only), `yang2013`, `nakagawa2026`, `cornelson2019`,
  `saeki2026`, `bauknight2024` (abstracts); `przyklenk2024`, `munro2024` (full, CC BY);
- the helper: `salihov2022` (full, CC BY-NC-ND, numbers only), `berger2024` (full, CC BY); `enad2011` (not read);
  `hackl2015`, `miller1995`, `moore2014anae`, `antonio2025`, `battaglia2002` (abstracts).

**Notes extended** (an "R42a" sentence each): `mihata2025` (Tables 1–3 per segment), `nagashima2022` (full re-read),
`novak2012`, `mahan2015`, `toby1998`, `wright2001`, `grewal2000`, `schuind1995`, `aoki2005`, `odriscoll1991`,
`gelberman1998`, `hasegawa2022`, `patel1998`, `calfee2010`, `vandenberg2013`, `childress1975`, `vinitpairot2019`,
`macnicol1982`.

**Used, already registered:** `patra2026`, `won2011`, `ferremartinez2023`, `nagashima2021`, `dilley2007`, `duan2022`,
`werner1985`, `iba2006`, `kleinrensink1995`, `mahler2011`, `mukai2020`, `shima1992`, `cappelletti2022`, `mapes1998`,
`enad2015`.

**Not registered:** Wali et al. 2018 (Osborne eponym review), Szikszay et al. 2017 (systematic review) and the helper's case
reports. They were used for orientation only.

**Downloads** (main checkout, git-ignored, nothing run): `local/research-data/r42a/nagashima2022/`, `groove2024/`
(`przyklenk2024`), `munro2024/`, all Europe PMC XML.

## 9. Checks

- `python3 tools/book/sources.py check`: 2,455 sources ok.
- `mdbook build book`: run before hand-back. No chapter was changed; the result is in the ledger entry.
- **Not run:** no cargo, build, workspace test, simulation, full book build (`./book/build.sh`) or labcheck. The lead
  runs them later.
- No model, spec, Rust, book or lab file was touched.
