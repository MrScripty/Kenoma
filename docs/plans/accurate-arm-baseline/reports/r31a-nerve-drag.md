# R31a: the radial nerve's drag in the spiral groove, Mihata's protocol, and the nerve embedding table

Research lane R31a, 2026-11-28, base `feature/accurate-arm-baseline` (fast-forwarded at the start). Reading and web
research only: no cargo, no build, no test, no simulation. One research helper searched the radial nerve literature
(question 1); the lane read `mihata2025` itself, checked the embedding table against Gray's text and modern series, and
wrote everything here. The questions come from `reports/neurovascular-volume-2.md` section 5.

**Words used here.**
- *Excursion*: how far a point of the nerve slides along its course, measured against something named (bone, skin,
  a muscle). In the model it is distal positive.
- *Bed ground*: what a nerve's bed grips against. The *ground offset* is how far that ground has moved, along the
  nerve, from where the bone-carried bed would put it.
- *Gauge*: the stretch of nerve over which a strain is measured.
- *Slack length*: a nerve's length with no load (the model's rest length; Mihata's length after harvest).
- *Like for like*: the model's quantity, posture and condition made to match the measured ones before comparing.

*(measured)*, *(derived: how)* and *(judgement)* label each value. "n" is specimens or subjects.

---

## Summary

1. **The 9.2 mm drag is plausible for muscle, but the lateral head is not the radial nerve's bed.**
   - No study measures what the model's offset is: tissue next to the nerve, moving relative to the humerus.
     No study measures the nerve against the triceps either.
   - Anatomy puts the nerve's deep side on bone. It lies on the periosteum in 27 of 27 specimens (`carlan2007`), or
     on periosteum or medial-head fibres near their origin (56 % and 44 %, `qawasmi2023rn`).
   - Gray places the groove between the heads' **bony origins** (p. 444) and "between the Triceps and the humerus"
     (p. 943).
   - By the table's own rule (a nerve *between* bellies is not given the muscle), this stretch should be grounded on
     the bones.
   - The direction is also wrong. The model's own line slides **proximally** at the septum in flexion (−9.41 mm
     frictionless, 10° → 90°). The one bone-referenced measurement, `suwannaphisit2021`, also moves the nerve
     proximally there (2.2–3.4 mm by 90°). The ground drags it **distally** (+9.2 mm).
2. **Mihata's like-for-like posture is the wrist-extended one (6.39 %), and it also fails** (band 6.7–11.9).
   - Table 3 is "forearm supinated and wrist extended". The Discussion calls this "maximum forearm supination, and
     maximum wrist extension".
   - The model's reference forearm is already supinated by 78°. So the 6.30 % run differs from the like-for-like run
     only in the wrist.
   - Four parts of the protocol are not yet matched (section 2.4):
     - the strains are chords against the harvested length, and are negative in extension;
     - the beads were placed at 45°;
     - Tables 4 and 5 add a wrist and a forearm series on the same seven specimens;
     - the model's no-slide upper bound has not been printed.
3. **No other measured ulnar or median strain series can be pooled with Mihata** under the like-for-like rule (section
   2.5). The nearest is the same group's `mihata2019`, in a throwing posture with valgus torque and read in abstract only.
4. **The embedding table** (section 3).
   - Every `gray1918` page cited was checked in the text and is right.
   - One row disagrees with modern anatomy and with the table's own rule: the radial nerve in the spiral groove.
   - Two rows carry loose labels with no mechanical effect:
     - the median nerve "in" the medial septum;
     - the radial nerve "in" the lateral septum for its whole course to the division.
   - The pronator-teres row agrees with modern series. But the model's body is the humeral head only, which lies
     superficial to the nerve.
5. **Ranked plan** (section 4):
   - ground the spiral groove on the bones;
   - assert Mihata in its own posture;
   - print four Mihata diagnostics, and Mihata's wrist and forearm series like for like;
   - print `suwannaphisit2021` as a radial reference.
   - New sources: 12 entries in `reference/sources/r31a.toml`; `mihata2025`'s note extended. Data requests are listed,
     not sent.

---

## 1. The radial nerve's drag in the spiral groove

### 1.1 What the model's offset is

`nerves/ground.rs` binds each gripped radial node in the spiral-groove stretch to the surface points of
`triceps_lateral` and `triceps_medial` within the nerve's radius + 2.5 mm, in the atlas pose. All 69 bound nodes reach
the lateral head and none reaches the medial head (`neurovascular-volume-2.md` 1.1).

On the recorded curl (`elbow-curl.kenrun`), a node's **ground offset** has three parts:
- the mean displacement of its bound lateral-head points since the atlas pose;
- less the bone-carried bed point's displacement;
- projected on the nerve's present tangent, distal positive.

The humerus does not move in the curl, so the offset is in effect **the lateral head's deep-surface displacement
relative to the humerus, along the nerve**. It reaches +9.22 mm.

It is a property of the bed's ground, not of the nerve. The nerve's own excursion is what the bed solves, and in the
living bed it changed by at most 0.003 mm, because the living bed is very weak (*f* = 0.05 N/m).

### 1.2 What has been measured

| Source (read) | n, sex, age; preparation | Method | Site and reference | Motion | Quantity and value |
|---|---|---|---|---|---|
| `wright2005` (abstract; second-hand detail through `duman2021`) | 10 arms of 5 fresh-frozen transthoracic cadavers; sex, age not given | laser on a caliper fixed to bone; a strain device of unstated gauge | radial nerve "proximal to the elbow before it bifurcated", **against bone** | elbow 10° → 90° | nerve excursion **8.8 mm** *(measured)*, direction and spread not given; 14.2 mm with shoulder, elbow, wrist and fingers combined; strain 28 % over an unstated gauge |
| `suwannaphisit2021` (full) | 20 limbs of 10 fresh-frozen cadavers, 8 M 2 F, 74.1 ± 5.7 y | triceps split (posterior bed opened), digital caliper, goniometer | lateral epicondyle to the nerve at the lateral septum: **nerve against humerus** | elbow 0, 30, 60, 90, 120°; prone and lateral decubitus | prone 122.00, 123.21, 124.55, 125.38, 119.92 mm; decubitus 122.00, 124.94, 125.08, 124.24, 124.71 mm *(measured)*. So the nerve sits **2.2–3.4 mm more proximal at 90°** than at 0° *(derived: difference of unpaired means)*. Spreads labelled SD, but minima 5–9 "SD" below the means: the spread type is doubtful |
| `chen2018radial` (abstract) | 8 paired fresh-frozen limbs; sex, age not given | nerve **cut** at the spiral groove, end pulled at 100 g | pull-out of the cut end against the specimen | elbow 0 → 90°, lateral septum intact, then released | slack available, not sliding: about 2× with flexion and 3× with flexion and septal release *(measured, ratios only)*. The septum tethers the nerve |
| `duman2021` (full) | 10 fresh male cadavers, 35–47 y | clip on the nerve and a K-wire in the humerus, tape measure | just above the elbow, **against humerus** | composite neck, shoulder, wrist and finger motion, with the elbow nearly still | 29.75 mm (25–36) *(measured)*. Not an elbow motion |
| `kasehagen2016` (abstract) | healthy adults; n not given | ultrasound cross-correlation | site not given; against the probe | wrist flexion, ulnar deviation | 0.41–4.03 mm. **No elbow motion**: the only in vivo radial sliding study found (`kasehagen2018`'s review lists none with elbow motion) |
| `nelson2016` (full, registered) | 11 adults, 6 F 5 M, 23–71 y | extended-field-of-view ultrasound, relaxed | lateral head, distal half | elbow 80° → 25° | fascicle **length** shortens 15.3 mm (SE 1.9) *(measured)*: a length change, not a displacement against bone |
| `murray2000` (abstract, registered) | 10 specimens | moment arms | triceps | 0–120° | long-head moment arm 2.3 cm, so roughly 40–48 mm of tendon excursion over 0–120° *(derived: arc length = moment arm × angle; the helper's arithmetic)* |

**Nothing measures the model's quantity.** No ultrasound, speckle-tracking or MRI study tracks triceps tissue against
the humerus, for any head, and none tracks the radial nerve at the spiral groove during elbow flexion. These are data
requests (section 5).

### 1.3 How the nerve is fixed

- **In the groove, its deep side is bone.**
  - `carlan2007` (abstract; 27 specimens, 18 embalmed, 9 fresh-frozen): the nerve is "in direct contact with the
    periosteum in all specimens" over **6.3 ± 1.7 cm**, from 17.1 ± 1.6 to 10.9 ± 1.5 cm above the lateral epicondyle.
    No true groove was seen. The tissue model already builds this strip as an unbound gap of the heads' origins
    (`tissue-spec.toml`, `[radial_groove]`).
  - `qawasmi2023rn` (abstract; 18 fresh-frozen): on periosteum in 56 %, on a layer of **medial-head** fibres in 44 %;
    no palpable groove in 89 %.
  - Gray p. 444: the lateral head arises above "the groove for the radial nerve" and the medial head below it.
- **The lateral head is superficial to the nerve.** It is joined to the nerve only through loose tissue, and in 15 of
  20 arms through a fibrous band at its humeral attachment, 1.1–2.2 cm long, at the proximal groove (`jenkins2021`,
  abstract, 10 fresh-frozen cadavers).
  - The band's tension changes with posture: all were lax with the elbow extended and the forearm neutral.
  - Its displacement was never measured. It is attached to the humerus.
- **At the lateral septum the nerve hardly moves.**
  - It has "very little mobility", wedged between the oblique septum and the humerus (`carlan2007`).
  - Releasing the septum raises its available excursion (`chen2018radial`).
  - It pierces through a defect of about 1 cm (`tubbs2009`, abstract), roughly 10–14 cm above the lateral epicondyle
    depending on landmark (`carlan2007` 10.9; `suwannaphisit2021` 12.0–12.5 *(measured)*; `gerwin1996` 14.2).
  - The tunnel's length and stiffness are not measured.

### 1.4 Like for like

| Quantity | Model | Measured | Comparable? |
|---|---|---|---|
| Ground (lateral head next to the nerve) against the humerus, along the nerve, recorded curl | +9.22 mm, distal | nothing | — |
| Nerve at the lateral septum against the humerus, elbow 0 → 90° | cadaver bed −0.06 mm; frictionless −9.41 mm (both 10° → 90°, `nerves.rs`, printed) | proximal 2.2–3.4 mm (`suwannaphisit2021`; posterior bed opened by the triceps split) | **nearly**: same site and reference. The model's start is 10° not 0°, and its bed is intact posteriorly. A printed reference, not a target (spread type doubtful, caliper, unpaired means) |
| Nerve proximal to the elbow against bone, 10° → 90° | the same prints | 8.8 mm, direction not given (`wright2005`, abstract) | same quantity; the bed state and site are unknown without the full text (already a printed reference) |
| Cut nerve's pull-out at 100 g | — | ratios (`chen2018radial`) | no: a slack test, not sliding |

### 1.5 Judgement

1. **As muscle motion, 9.2 mm is plausible** *(judgement)*.
   - The triceps' tendon moves about 40–48 mm over 0–120° *(derived, `murray2000`)*.
   - The lateral head's distal fascicles change 15 mm over 55° (`nelson2016`).
   - So deep lateral-head tissue a few centimetres from its origin can move several millimetres to a centimetre.
2. **As the nerve's bed ground it is not supported.**
   - The nerve's deep side is periosteum, or medial-head fibres beside their bony origin (`carlan2007`,
     `qawasmi2023rn`, Gray p. 444), and both stay nearly still against the humerus.
   - The lateral head covers the nerve and slides over it, as biceps slides beside the median nerve
     (`buenogracia2022`). That was the very reason round 4 stopped grounding on bellies.
3. **The table breaks its own rule here.** `embedding.rs` reads "through or within" strictly: a nerve that lies on,
   beneath or **between** bellies is not given the muscle (musculocutaneous between biceps and brachialis → stations).
   Gray's radial nerve lies "in a groove … **between** the medial and lateral heads" (p. 943), "the groove between the
   Triceps brachii and the humerus" (p. 943, posterior branch). Read by the rule, that is stations.
   - Gray's only "within" statement here is about a branch: the dorsal antebrachial cutaneous nerve "perforates the
     lateral head … at its attachment to the humerus" (p. 944). It is not the trunk, and it lies at a bone-fixed
     attachment.
4. **The sign is opposite to the nerve's own sliding** *(derived from the model's prints and `suwannaphisit2021`)*.
   - The radial nerve crosses the elbow in front of the flexion axis. Flexion shortens its bed there, so the arm
     segment slides **proximally**: −9.41 mm at the septum frictionless; 2.2–3.4 mm measured.
   - A ground dragged +9.2 mm **distally** would pull the nerve against that.
   - With today's weak living bed this costs nothing. In the cadaver bed (*f* = 18.7 N/m), or with any stronger living
     bed later, it would.
5. **Recommendation:** ground the spiral-groove stretch on the **bones** (`Ground::Stations`, with the sourced reason
   that the bed is the periosteum). Keep the lateral-head binding as a printed sensitivity.
   - Binding to `triceps_medial` instead, as for the 44 % with a medial-head layer, would change nothing: no node
     reaches that body, and its fibres there are at their origin.

---

## 2. Mihata's protocol (`mihata2025`)

### 2.1 The source as registered

`mihata2025` in `reference/sources/nerves.toml`: Mihata T, Akeda M, Künzler M, McGarry MH, Lee TQ (2025), Clin Shoulder Elb
28(2):137–145, doi 10.5397/cise.2024.00934, PMC12151652, CC BY-NC 4.0 (numbers only), read in full. R31a re-read the
full text from Europe PMC's open XML: Methods, Tables 1–5 and the Discussion. The copy is kept in
`local/research-data/r31a/mihata/` (not committed). The registry note is extended with what follows.

### 2.2 The protocol, exactly

| Item | Mihata 2025 | Where |
|---|---|---|
| Specimens | 7 fresh-frozen upper extremities "from the scapula to the fingers", 2 F 5 M, 66.4 ± 1.6 y (SEM; SD 4.2, *derived*) | Methods |
| Mounting | scapula screwed to a plate at **60° glenohumeral abduction in the scapular plane**; humerus by two screws through its midshaft; radius by two cross pins distally; hand sutured to the rig | Methods |
| Muscle loads | 40 N in all, by cross-sectional area ratio: biceps 6, brachialis 9.2, triceps 24.8 N | Methods |
| Exposure | muscle-splitting approach to the nerve **in the intermuscular septum 3 cm proximal to the arcade of Struthers**; then exposed distally **along the septum** to the cubital tunnel; epineurium and Osborne's fascia intact | Methods |
| Gauge | **7 metallic beads 1 cm apart** sutured beneath the epineurium, **at 45° of elbow flexion, neutral forearm rotation, neutral wrist**, from the septum distal to the arcade to the tunnel's entrance: **6 segments, about 60 mm** | Methods |
| Length | each segment's length is the **chord** between two beads (3-D digitiser, 0.3 mm accuracy, reference screw in the medial epicondyle); the total is their sum | Methods |
| Strain | e = (l − l₀)/l₀, with l₀ the segment's length **after harvest, at rest** (the slack length) | Methods, eq. 5 |
| Elbow series (Table 3) | elbow **extension** (angle not stated; Fig. 1B shows full extension) → **90°**, **forearm supinated, wrist extended**: "maximum forearm supination, and maximum wrist extension" (Discussion) | Table 3 footnote; Discussion |
| Table 3 results | total 57.3 ± 0.5 → 62.8 ± 0.7 mm (change 5.6 ± 0.6); strain **−4.6 ± 1.5** → **+4.7 ± 1.2** %; change **9.3 ± 1.0** %. Segments 1 → 6 change 6.4, 5.7, 7.2, 10.8, 11.2, 14.1 %, rising distally. All mean ± SEM, n 7: SD = SEM × √7 *(derived)*: 4.0, 3.2 and **2.6** % | Table 3 |
| Wrist series (Table 4) | elbow 90°, forearm supinated, wrist full flexion → full extension: 61.2 → 62.8 mm, strain +1.9 → +4.7 %, change **+2.8 ± 0.7** % (SEM; SD 1.9 *derived*) | Table 4 |
| Forearm series (Table 5) | elbow 90°, wrist extended, supination → pronation: change **−0.1 ± 0.2** % (SEM; SD 0.5 *derived*) | Table 5 |
| Gliding (Tables 1–2) | segment glides during wrist and forearm motion, against the epicondyle screw | Tables 1–2 |

### 2.3 Which model posture is like for like

- The model's reference pose has `forearm_pronation` at −1.365 rad (−78.2°, supinated) and `wrist_flexion` at −0.18°
  (`models/arm/arm.json`). The asserted run sets neither. So "wrist neutral" (6.30 %) is already supinated by 78°, with
  the wrist neutral.
- The variant at forearm −85° and wrist −79° (6.39 %) is the model's range ends:
  - supination −85°, `cdc-normal-rom`;
  - wrist extension −79°, `moromizato2016`.
  - That is **Table 3's posture**, "maximum supination, maximum extension". The Discussion's wording removes the
    judgement the test comment records, except that the model's range ends are living ranges, not the specimens'.
- **Like for like is the 6.39 % run.** It also fails: 6.39 < 6.7. Asserting it instead of the 6.30 % run corrects the
  posture and does not loosen the band.

### 2.4 What the test does not yet match

1. **The quantity.**
   - Mihata's strain is a sum of 1 cm **chords** against the **harvested** length. The model's
     `strain_between_stations` is material length along the bed against the slack length. Both are changes against a
     slack length, so the *change* is comparable.
   - But Mihata's nerve is **below** its slack length in extension (−4.6 %). Its chords are short because the nerve
     is slack and tortuous there; `patel1998` (MRI) shows it straightening with flexion. So half of the 5.6 mm is slack
     taken up, not stretch *(derived: −4.6 → 0 and 0 → +4.7)*.
   - The model has no waviness and applies +8 % in situ strain at the atlas pose (`nerve-spec.toml`,
     `law.in_situ_strain`).
   - The **absolute** strains at 0° and 90° (−4.6 ± 4.0 and +4.7 ± 3.2 % SD) are measured, like for like, and not
     printed.
2. **The gauge's placement.**
   - The beads were set at 45°, neutral forearm, neutral wrist.
   - The model's gauge is the material between two stations in the reference pose: elbow 12°, forearm −78°.
   - The 60 mm gauge ending at the tunnel matches the length (6.30 %). It does not match the pose it was laid in.
3. **The no-slide bound.** The cadaver bed gives 7.03 % intact and 6.30 % opened. If the gauge's **bed length** grows
   by less than 6.7 % of its slack length from 0° to 90°, no bed rule can reach Mihata's band. The failure would then
   lie in the path behind the epicondyle (stations, wrap), not in the bed. That bound is one subtraction away and is
   not printed.
4. **The other two series.**
   - `nerves.rs` prints the wrist effect as +0.09 % against +2.8 %. It does so with the root tied, the shoulder at
     rest, the bed intact and the wrist at ±60°.
   - Mihata's own condition is: cut at the cord, shoulder 60°, septal stretch opened, forearm fully supinated, elbow
     90°, wrist full flexion (+87°) to full extension (−79°).
   - Table 5's forearm rotation (−0.1 ± 0.5 % SD) is not run at all.
   - Both are full-text measurements on the same seven specimens.
5. **Not modelled, and not to be:** the 40 N muscle loads. The nerve lines do not read muscle force.

### 2.5 Series that could be pooled with Mihata

The like-for-like rule needs the following:
- the ulnar nerve between the septum distal to the arcade of Struthers and the cubital tunnel entrance;
- elbow extension → 90°;
- forearm supinated and wrist extended;
- an intact bed in fresh tissue;
- strain against a slack or harvested length;
- a full text.

| Source (read) | n, preparation | What it measured | Pool? |
|---|---|---|---|
| `mihata2019` (abstract) | 8 fresh-frozen, same rig | strain at 90° in a throwing posture under 2 N·m valgus: 3.9 ± 0.9 % intact | **no**: posture, valgus load, a strain at one angle. Its full text may hold a neutral series (data request) |
| `aoki2005` (abstract) | 7 fresh-frozen transthoracic (plexus intact) | strain gauge at the proximal cubital tunnel, 45 → 90 → 120° → maximum, throwing phases; up to 13.1 ± 6.1 % | no: range starts at 45°, gauge unknown, shoulder postures |
| `nagashima2022` (full) | 6 fresh-frozen, 77 y | 15 mm gauge 2 cm above the epicondyle, 0 → 125°, ULNT3 posture: +13.2 % | no: gauge, site, range, posture (already printed) |
| `nagashima2021` (abstract; open text blocked) | 4 fresh-frozen | segment strains 2–4 and 6–8 cm above, 0 → 60 → 120° | no: no 90° point in the abstract |
| `toby1998`, `wright2001`, `grewal2000`, `mahan2015`, `schuind1995` (abstracts) | cadavers | strains to maximum flexion or of unstated gauge | no: read depth and range |
| `byl2002` (abstract) | 4 fresh cadavers | median and ulnar strain in ULNT positions | no: posture |
| `ochi2013` (abstract) | 20 patients, in surgery | ulnar strain in the elbow flexion test | no: pathology |
| `dilley2003`, `julius2004` (in vivo, median) | living | forearm strain for wrist or shoulder motion | no: other nerve and joint (already their own target) |

**None can be pooled.** The target stays `mihata2025` alone (n 7). The median nerve has no measured strain series for
elbow motion that could be: `wright1996` says strain at the elbow was not measurable.

---

## 3. The nerve embedding table (`crates/biomech_arm/src/nerves/embedding.rs`)

Every page of `gray1918` that the table cites was found in the local text of the 20th edition. The checks used the
page headers, and each statement sits on the page given:
- p. 935: musculocutaneous;
- p. 938: median;
- p. 940: the ulnar nerve piercing the septum;
- p. 941: the ulnar groove;
- pp. 943–944: radial;
- p. 446: pronator teres;
- p. 444: the triceps origins.

| Stretch | Ground | Gray | Modern | Verdict |
|---|---|---|---|---|
| Median: root → bicipital groove | stations | p. 938 ✓ | — | agrees |
| Median: groove → above the elbow | medial septum (bones) | pp. 442, 589, 938 ✓ | lies in the medial bicipital neurovascular sheath along the septum, in the anterior compartment, on coracobrachialis then brachialis (`won2011`; R18a 4.3). Not *in* the septum | **label loose, no effect**: the sheath is held to the septum, and both are bone-carried. Say "the neurovascular sheath along the medial septum" |
| Median: above the elbow → pronator teres | lacertus (bones; off by default) | p. 938 ✓ | — | agrees |
| Median: between the pronator teres heads → FDS arch | within `pronator_teres` | pp. 446, 938 ✓ (p. 446 also lists "absence of ulnar head" as a variation) | between the heads in 72 of 100 limbs (84 % where both heads exist), through the ulnar head 11, behind both 3, ulnar head absent 14 (`caetano2017pt`); 74 % between, 26 % under (`olewnik2018`, 50 formalin-fixed); 92.6 % between (`sharma2022pt`, 54) | **agrees on the course**. Caveat: the model's body is the **humeral head only** (`tissue-spec.toml`), which lies superficial to the nerve. The ulnar head, the nerve's deep wall, is not a body. So the 8 bound nodes grip the roof only. Between two heads of one muscle that unite round it is a passage through the muscle, unlike the triceps groove (*judgement*) |
| Median: FDS arch → end | stations | p. 938 ✓ | — | agrees |
| Anterior interosseous | stations | p. 938 ✓ | — | agrees |
| Ulnar: root → upper arm | stations | pp. 939–940 ✓ | — | agrees |
| Ulnar: upper arm → arcade of Struthers | medial septum (bones) | p. 940 ✓ ("pierces the medial intermuscular septum" at mid-arm) | pierces in the middle third (`won2011`, 100 arms) | agrees |
| Ulnar: arcade → cubital tunnel | medial septum (bones), on the medial head | p. 941 ✓ | the medial head arises from the whole septum (`ferremartinez2023`); arcade in 80.4 %, 5.23 ± 1.13 cm long (`patra2026`, formalin) | agrees. The arcade's roof includes deep fascia and, in some types, medial-head fibres. The nerve is still on the head, not in it |
| Ulnar: tunnel → end | stations | p. 941 ✓ | — | agrees |
| **Radial: spiral groove → lateral septum** | **within `triceps_lateral` + `triceps_medial`** | pp. 943–944 ✓, but p. 943 says "**between** the medial and lateral heads" and "the groove between the Triceps … and the humerus"; p. 444 (not cited) puts the groove between the heads' **bony origins** | on periosteum in 27/27 (`carlan2007`), 56 % periosteum and 44 % medial-head fibres (`qawasmi2023rn`); lateral head superficial, tied by a band at its humeral attachment in 15/20 (`jenkins2021`) | **disagrees** with modern anatomy and with the table's own "between" rule. Proposed: stations (bones), adding p. 444, `carlan2007` and `qawasmi2023rn` |
| Radial: through the lateral septum → division | lateral septum (bones) | pp. 442, 943 ✓ | pierces through a defect of about 1 cm (`tubbs2009`) and is wedged there with "very little mobility" (`carlan2007`); the septum tethers it (`chen2018radial`). Over the remaining 8–10 cm it lies in the brachialis–brachioradialis interval | **label loose, no effect**: the ground is right at the piercing. Below it, it is the interval: stations by the rule, also bone-carried |
| Posterior interosseous; superficial radial | stations | pp. 943–944 ✓ | — | agrees |
| Musculocutaneous | stations | p. 935 ✓ | not checked against a modern series in this lane | agrees with Gray |
| Axillary | stations | p. 934; the quadrangular space's bounds are on p. 445 | — | agrees; add p. 445 |

Only the radial row changes what the model computes. The label changes are documentation only, because the carrier
stays the bones.

---

## 4. Ranked plan for the next neurovascular round

1. **Ground the spiral groove on the bones.**
   - Change the radial row in `embedding.rs` to `Ground::Stations`, citing `gray1918` pp. 444, 943, `carlan2007` and
     `qawasmi2023rn`.
   - Print the lateral-head binding as a sensitivity.
   - Expected: radial offsets on the curl go to 0 and every measured comparison is unchanged, since all run on bone
     frames (*derived*: the measured comparisons never read the binding).
   - Cheap, and it removes the one row that breaks the table's rule.
2. **Assert Mihata in its own posture.** That is the 6.39 % run: forearm at full supination and wrist at full
   extension, cut at the medial cord, shoulder 60°, septal stretch opened.
   - It is a posture correction, not a loosening.
   - It still fails, and the failure is recorded as known.
   - The band stays 9.3 ± 2.6 % (SD).
3. **Print the four Mihata diagnostics** (section 2.4):
   - the gauge's no-slide bound (bed-length change over slack length, 0° → 90°);
   - the absolute strains from slack at 0° and 90°, against −4.6 ± 4.0 and +4.7 ± 3.2 %;
   - the six 1 cm segment changes, against 6.4 → 14.1 %;
   - the gauge laid at 45° with the forearm and wrist neutral.
   - The bound says whether the fix is in the bed or in the path behind the epicondyle. Do this before any bed change.
4. **Mihata's wrist and forearm series like for like.**
   - Table 4: wrist full flexion → extension at 90°, +2.8 ± 1.9 % SD.
   - Table 5: supination → pronation at 90°, −0.1 ± 0.5 % SD.
   - Run both in the specimen condition. They are full text, the same seven specimens and the same gauge, so they are
     candidates for assertion once printed. Today's wrist print (+0.09 %, ±60°, root tied) is not like for like.
5. **`suwannaphisit2021` as a printed radial reference.**
   - Nerve at the lateral septum against the lateral epicondyle, 0/30/60/90/120°, posterior bed opened (triceps
     split), with the bed opened over the groove to match.
   - Printed only: caliper, unpaired means, doubtful spread type.
6. **Documentation of the embedding labels** (section 3):
   - the median "sheath along the medial septum";
   - the radial "septum at the piercing, then the brachialis–brachioradialis interval";
   - add Gray p. 445 to the axillary row;
   - record the pronator teres humeral-head caveat.
7. **Waits for data, not built:**
   - a fresh-frozen calibration of the cadaver bed, which is `kleinrensink1995`'s, embalmed;
   - waviness of the ulnar nerve in extension;
   - triceps displacement against bone.
   - These are section 5's requests.

---

## 5. Data requests (listed in `data-requests.md`, not sent)

- **Full texts (library):**
  - `chen2018radial`: excursion values by angle, with and without septal release.
  - `wright2005`: radial excursion direction, SD, and how much of the bed was opened.
  - `carlan2007`: nerve mobility in the groove and at the septum.
  - `qawasmi2023rn`: the medial-head layer's thickness and extent.
  - `mihata2019`: any neutral-posture extension → 90° series with the UCL intact, in the same rig.
  - `aoki2005`: gauge type and length.
  - `nagashima2021` is already on R23a's list.
- **Authors of `mihata2025`:** extends the existing section 4 row with:
  - the extension angle;
  - the supination and wrist-extension angles in Table 3;
  - each bead's distance from the arcade and from the tunnel at 45°;
  - per-specimen strains.
- **New measurement (section 5):**
  - Ultrasound speckle tracking, in living adults, of the radial nerve and the deep lateral and medial triceps heads
    against the humerus at the spiral groove, through passive elbow flexion 0–120°.
  - A fresh-frozen cadaver marker study of the same, with the bed intact (beads under the epineurium, radiographic or
    CT tracking).

---

## 6. Sources

**New** (`reference/sources/r31a.toml`, 12 entries, each checked against Crossref on 2026-11-28):
- `suwannaphisit2021` (full, CC BY);
- `duman2021` (full, licence not stated);
- `chen2018radial`, `kasehagen2016`, `kasehagen2018`, `qawasmi2023rn`, `mihata2019`, `aoki2005`, `patel1998`,
  `hasegawa2022` (abstracts, closed);
- `caetano2017pt` (abstract, CC BY-NC-ND, numbers only);
- `sharma2022pt` (abstract, CC BY).

**Extended:** `mihata2025`'s note: bead posture, chords, the Discussion's "maximum", loads, SEM to SD, Tables 4–5.

**Used, already registered:** `gray1918`, `carlan2007`, `jenkins2021`, `gerwin1996`, `tubbs2009`, `wright2005`,
`nelson2016`, `murray2000`, `buenogracia2022`, `won2011`, `ferremartinez2023`, `patra2026`, `olewnik2018`,
`nagashima2021`, `nagashima2022`, `toby1998`, `wright2001`, `grewal2000`, `mahan2015`, `schuind1995`, `byl2002`,
`ochi2013`, `dilley2003`, `julius2004`, `wright1996`, `kleinrensink1995`.

**Read and not registered:** a 2025 review of cubital tunnel mechanics (PMC12768107, CC BY-NC-SA). Its "4–8 mm at
90°" is second-hand through a 2005 review, so it was not taken. Also a Research Square preprint (Martínez et al. 2020)
on the radial nerve's aponeurotic links, unreviewed, so not taken.

## 7. Checks

- `python3 tools/book/sources.py check`: ok.
- `mdbook build book`: run before hand-back. No chapter was changed; the result is in the ledger entry.
- **Not run:** no cargo, build, workspace test, simulation, full book build or labcheck. The lead runs them later.
- No model, spec, Rust, book or lab file was touched.
