# R14a: the triceps — joins between the heads, the medial head's fibre length, the articularis cubiti, and the humeral footprints

Research round of 2026-11-17, base commit `5f0b1479`. It builds on R13a (`r13a-distal-attachments.md`: the medial head's 114 mm is copied from the lateral head; the articularis cubiti), R13c (`r13c-tissue-interfaces.md`: interface types and laws) and P10 (`p10-shared-interfaces.md`: shared-surface interfaces fail on the atlas surfaces). It does not repeat their rows. It builds nothing; no code, spec, registry, book, plan, issue or ledger file was changed, and no cargo was run.

**How to read the labels** (as in R10a):

- `full`: the methods and the parts the numbers come from were read.
- `abstract`: only the abstract was read. Its numbers are leads, not model inputs.
- "As quoted": a number read in one paper and attributed by it to another.
- "Computed here": this project's arithmetic.
- **(judgement)**: a reading of the evidence that no single source states.

Registry ids are used where they exist. Ids marked *(R13a)* were proposed in R13a and are not yet in the registry. Ids marked *(new)* are proposed in the Sources table at the end.

## Corrections (reproducibility check, 2026-11-17)

A rerun of this report's "computed here" arithmetic (`reports/reproducibility-r13-r14.md`) gives the values below. The text that follows is kept as written; read these values in place of the printed ones.

| Where | Printed | Recomputed | Checked by |
|---|---|---|---|
| §2.4, working range at 64.5 mm | 0.62–1.40 | 0.61–1.39 | `tools/research/r14/r14a_arithmetic.py` |

## Summary

1. **The three heads are joined through shared tendon sheets, not glued to each other along their whole length.** Their fibres end on two sheets of tendon:
   - a thin outer sheet over the back of the lower half of the muscle (an aponeurosis is a flat sheet of tendon);
   - a thick sheet inside the muscle, between the long and medial heads.

   The long and medial heads insert on the inner sheet from either side (`yamamoto2025`, abstract; `kawakami1993` *(R13a)*, abstract; `gray1918` pp. 444–445). The lateral and medial heads both attach to the outer sheet (`yamamoto2025`). Where two heads end on the same sheet they are bonded through it. Elsewhere they are separated by loose tissue that a surgeon can open with a finger. The radial nerve and the deep brachial artery run in that loose tissue between the lateral and medial heads (`gray1918` pp. 591, 943). Near the olecranon there is a cleavage plane between the medial head's deep insertion and the common tendon of the other two heads. Surgeons find it in every specimen (10 of 10, `barco2017`, full; 8 of 8, `madsen2006`, abstract). The two insertions still join at the bone (histology, `madsen2006` and `belentani2009`, abstracts).
2. **No measurement of motion between the heads exists.** I searched for ultrasound, MRI, DTI and speckle tracking and found none (section 1.4). This is a failure to find, not a finding of "no motion". The elbow's moment arms are almost the same for the three heads (`ettema1998`). Over 70–120° the heads' lengths change by amounts within about 1–2 mm of each other *(computed here)*. So elbow motion makes little slip between them; shoulder motion moves the long head against the other two. No finite-element model I read gives the heads separate bodies with interfaces. `rohrle2017` and `avci-rohrle-2024` model triceps as one body.
3. **The medial head's fibre length is unmeasured in young adults, but three direct values exist besides `ruggiero2016`'s 32 mm:**
   - **64.5 ± 3.8 mm**, 10 perfusion-fixed cadavers. The lateral head measured 66.5 mm in the same study (`friden2001deltoid`, abstract).
   - **8.8 ± 2.2 cm**, ultrasound of 5 healthy adults. The lateral head measured 11.0 cm (`li2016tong` *(new)*, full; the method of extrapolating beyond the 38 mm probe is not stated).
   - **14.5 cm**, as quoted from Langenderfer 2004 (two female cadavers, 28 and 91 y). This may be an optimal *muscle* (belly) length, not a fibre length: Langenderfer's group reports both, and Li and Tong's long-head value from the same source, 17.6 cm, is longer than any measured long-head fascicle **(judgement)**.

   The horse's medial head has fibres about 0.5–0.7 times as long as its lateral head's (`watson2007horse` *(new)*, abstract).
   - **Best-informed composite: 75 mm (range 60–95 mm).** Every human source but one puts the medial head's fibres at 0.68–0.97 of the lateral head's; scaled to Murray's lateral head, that gives 63–90 mm (*computed here*). A floor follows from the operating range: the fibres change length by about 50 mm over 0–145°, which needs about 60 mm or more (*derived*, section 2.4). That floor excludes 32 mm for the main body of the head, but not for the short distal deep fibres.
   - 114 mm lies outside every direct value except the doubtful 14.5 cm.
4. **The articularis cubiti: its anchors are known (R13a), but its fibre length, sarcomere length and stiffness are not.** (A sarcomere is the repeating contractile unit of a muscle fibre; its length sets where the fibre sits on its force–length curve.) Its muscle length is 45–54 mm (`benes2024` *(R13a)*). The knee's equivalent, articularis genus, has fascicles of 59 ± 10 mm (11 donors, `woodley2012` *(new)*, abstract). Its insertion moves 11 ± 2 mm under a maximal contraction in young adults (`saito2016` *(new)*, full): an articular muscle shortens a real amount because what it pulls on (bursa or capsule) gives way. No sarcomere length or passive stiffness was found for either muscle.
5. **Where the heads are anchored on the humerus.**
   - The lateral head is fleshy, from the back of the humerus above the radial groove, the lateral border and the lateral septum (`gray1918` p. 444).
   - The medial head is fleshy from the back of the humerus below the groove, from the level of the teres major insertion to within 2.5 cm of the trochlea, and from the medial border and the whole medial septum.
   - "Nearly the whole" back of the humerus is covered by the origins of these two heads (`gray1918` p. 212).
   - Three places where the heads lie on bone without being attached:
     1. **a strip along the radial nerve**: 6.3 ± 1.7 cm of nerve lies directly on the periosteum, 17.1 to 10.9 cm above the lateral epicondyle (27 cadavers, `carlan2007` *(new)*, abstract);
     2. **the last 2.5 cm above the trochlea and the olecranon fossa**: the posterior capsule and fat pad are there (R13a, R13c);
     3. **a bursa-like "pre-tricipital space" over the medial condyle**: about 4.3 cm from the olecranon and 1.5 cm long (41 elbows, `akamatsu2020` *(new)*, full). The medial head can snap over the medial epicondyle here (`xia2026` *(new)*, review).

   No paper measures the areas of these origins.

**Recommendation** (section 5):

1. Bond the heads to each other only where they share a tendon sheet, and let them slide elsewhere.
2. Set the medial head's optimal fibre length to 75 mm, labelled composite, with a sensitivity run at 60 and 95 mm.
3. Give the distal deep layer its own length of about 50 mm, as R13a proposed.
4. Bond the lateral head only above the radial groove and the medial head only below it, leave a strip along the nerve and the last 2.5 cm above the trochlea unbonded, and let the medial head slide over the medial epicondyle.

**Open questions for the owner:**

- Is the medial head's 75 mm (a composite, not a measurement) acceptable as an input until Langenderfer 2004 and Fridén 2001 are read?
- For elbow-only motions, should the three heads become one body with three fibre regions? The shared sheets and near-equal moment arms favour this. It would sidestep the interface problems P10 found.
- Who can obtain Langenderfer 2004, Fridén 2001, Yamamoto 2025 and Akima 2020? See "Access needed".

## 0. How a muscle is anchored, and where it only lies on bone (plain words)

A muscle holds on to bone in two ways.

- **Through a tendon at a small footprint.** The muscle's fibres end on a tendon, and the tendon goes into the bone over a patch of a few square centimetres or less. The triceps does this at the olecranon: 1.5–5 cm² in total, split into a superficial tendinous patch, a deep muscular patch and the capsule's patch (R7, R13a; `wegmann2022`, `barco2017`, `kamineni2024`). Where the tendon meets bone at the end of a long bone there is usually a layer of fibrocartilage, a tissue between tendon and bone in stiffness. The long head of the triceps has one at the scapula (`nasu2019`, full; R10b). The triceps, biceps and brachialis insertions also have one (`benjamin1992`, abstract).
- **Fleshy, over a large area of shaft.** Muscle fibres start directly from the bone's outer skin (the periosteum) or from a sheet of fascia, the intermuscular septum, over many square centimetres. Short collagen fibres pass from each muscle fibre's sheath into the periosteum. There is no tendon to see, but the muscle cannot slide there: to free it, a surgeon must cut it off or scrape it off the bone. "Muscles are connected with bones either directly or through tendons or aponeuroses" (`gray1918` p. 361). The lateral and medial heads of triceps arise this way from most of the back of the humerus.

**Lying on bone** is different. A muscle or tendon can lie on bone with something slippery between: loose areolar tissue (a sparse web of collagen and fluid), a fat pad, or a bursa (a closed sac of fluid). There it presses on the bone but can slide along it. Gray describes these as "relations", not "origins". Three triceps examples:

- **Over the olecranon fossa and the elbow's posterior capsule**, the medial head lies on the posterior fat pad. The fat pad moves into the fossa and up between muscle and bone as the elbow straightens (`kato2025`, full; R13c).
- **Over the medial condyle**, a small space filled with loose connective tissue lies under the medial head's lower edge (`akamatsu2020`). The medial head can snap over the medial epicondyle in some people (`xia2026`).
- **Along the radial nerve's path**, the nerve and the deep brachial artery lie on the periosteum in loose tissue between the origins of the lateral and medial heads. The lateral head covers them (`carlan2007`; `gray1918` p. 591). The muscle lies over that strip but is not attached to it.

**Between muscles** the same two cases apply.

- Two heads whose fibres end on the same tendon sheet are bonded through the sheet. They cannot slide past each other where both are attached to it.
- Where their bellies merely touch, a layer of loose tissue (each head's epimysium, the sheath round a whole muscle, and the areolar tissue between) lets them slide a little. The force passed across is small (R10a, R13c: under 1 % of maximal force between two human forearm muscles, `diong2019`).

**Why this matters for the model.** Today the builder bonds a muscle's origin wherever its atlas surface lies within the contact reach of a bone (`models/arm/tissue-spec.toml`, lines 12–16 and 101–107). That rule bonds the places where a muscle only lies on bone as well as its real origin. The model also bonds nothing between muscles; they meet only by contact. The anatomy asks for the opposite in both places:

- bond to bone only over the origin;
- bond head to head only along the shared tendon sheets;
- let everything else slide.

## 1. Are the three heads bonded to each other, or do they slide?

### 1.1 The tendon sheets the heads share

| Finding | Subjects, method | Source (read) |
|---|---|---|
| The tendon "begins about the middle of the muscle" as two aponeurotic laminae. One is subcutaneous, covering the back of the lower half; the other lies "more deeply seated in the substance of the muscle". They "join together above the elbow" after receiving the fibres. The long head's fibres "pass downward between the two other heads … and join with them in the tendon of insertion" | descriptive anatomy | `gray1918` pp. 444–445 (full; re-read this round in the Internet Archive text) |
| The distal tendinous structure is an **intramuscular tendon between the long and medial heads**, 2.2 ± 0.4 mm thick, curving medial to lateral and inserting broadly by fibrocartilage. Over it lies a **superficial aponeurosis "attached to the lateral and medial heads"**, 0.9 ± 0.2 mm thick, which merges distally with the anconeus aponeurosis | 25 elbows of 18 Japanese cadavers (21 analysed); micro-CT thickness in 6 | `yamamoto2025` (abstract; full text CC BY but the publisher refused automated access) |
| Pennation of the long and medial heads was measured "from the aponeurosis of long and medial heads": one aponeurosis, with fibres of the two heads arriving from either side | 32 men, B-mode ultrasound | `kawakami1993` *(R13a)* (abstract) |
| The free distal tendon of the long and lateral heads (olecranon tip to their musculotendinous junction) is 40 ± 15 mm. The medial aponeurosis reaches 150 ± 17 mm and the lateral 115 ± 18 mm from the tip. The deep medial head is "muscular almost to the bone" | 54 formalin arms, 90° | `wahlers2026` (full; R7/R13a) |
| The medial head ends on its own deep, muscular insertion with a "small amount of tendon blended with the muscle distally", separate on gross inspection from the common tendon of the long and lateral heads. Histology: the two are **confluent at the olecranon** | 8 fresh-frozen elbows | `madsen2006` (abstract) |
| A bipartite tendon on MRI in all 12; histology shows one insertion: the medial and common tendons unite "just before they inserted into bone" | 12 cadaveric elbows, MRI and histology | `belentani2009` (abstract) |
| **A cleavage plane between the deep muscular (medial head) and the superficial tendinous (long and lateral) insertions in all specimens.** "Blunt dissection carried toward the insertion can identify consistently a separate insertional area." Superficially, medial-head fibres insert obliquely into the most medial part of the triceps tendon | 10 fresh-frozen limbs (5 pairs, 72.4 y) | `barco2017` (full; Discussion and Results re-read this round) |
| A "fascial plane that distinctly separates the medial head" was found on dissection | 54 formalin arms | `wahlers2026` (full) |
| The insertion was single on MRI in 35 of 44 living elbows; a small distal medial-head tendon was seen but not resolved | 44 patients, 1.5 T | `negrao2026` (full; R7) |

**What this means (judgement).**

- The long and medial heads are bonded along the intramuscular tendon, in the distal half of the arm, where both sets of fibres end on it.
- The lateral and medial heads are bonded where both reach the superficial aponeurosis.
- The long and lateral heads join the same common tendon in its last 4 cm, and above that through the superficial lamina.
- Over the last 2–3 cm above the olecranon, the medial head's deep part and the common tendon are separate layers with a cleavage plane between them. They are rejoined at the bone.

### 1.2 What lies between the heads: planes, nerve and vessels

| Finding | Subjects, method | Source (read) |
|---|---|---|
| The radial nerve "winds around from the medial to the lateral side of the humerus in a groove with the a. profunda brachii, between the medial and lateral heads of the Triceps". The artery runs "between the medial and lateral heads … then along the groove for the radial nerve, where it is covered by the lateral head". One branch "ascends between the long and lateral heads"; the middle collateral branch "descends in the middle head" | descriptive anatomy | `gray1918` pp. 591, 943 (full; read this round) |
| 6.3 ± 1.7 cm of radial nerve lies in direct contact with the posterior humerus, 17.1 ± 1.6 to 10.9 ± 1.5 cm above the lateral epicondyle, centred at the distal deltoid tuberosity. It lies "in direct contact with the periosteum in all specimens", with no structural groove in any humerus | 27 cadaveric specimens (18 embalmed, 9 fresh-frozen) | `carlan2007` *(new)* (abstract) |
| The nerve crosses the back of the humerus from 20.7 ± 1.2 cm above the medial epicondyle to 14.2 ± 0.6 cm above the lateral. Several branches go to the lateral head as it crosses; no branch to the medial head arises on the back. The "posterior triceps-splitting approach" exposes 15.4 ± 0.8 cm of humerus below the nerve | 10 cadavers | `gerwin1996` *(new)* (abstract) |
| A fibrous or muscular band at the proximal humeral attachment of the lateral head arches over the nerve: 1.54 cm (1.1–2.2) long and 0.8 cm wide, present in 15 of 20 arms | 20 fresh-frozen arms | `jenkins2021` (abstract; R10b) |
| The medial head is supplied by one constant pedicle: the middle collateral artery (2.9 cm long, 1.5 mm calibre), two veins and a nerve. The head can be lifted out whole as a free flap. Its mean size is 10.7 × 2.5 × 3.3 cm and its mass 30.1 g | 27 fresh cadaver arms | `piquilloud2011` *(new)* (abstract) |
| The deep layer under the medial head is "loosely connected", "easily separated by blunt dissection" | 20 embalmed limbs | `benes2024` *(R13a)* (full) |
| Yamamoto's small deep bundle is separated from the medial head and common tendon by loose connective tissue proximally; the nerve to it runs between it and the medial head | 10 cadaveric elbows | `yamamoto2026` (full; read this round for this point) |

**What this means (judgement).**

- The planes between the bellies are loose areolar tissue: dissectible by finger, and carrying the nerves and vessels that must themselves slide when the arm moves.
- The lateral head's origin and the medial head's origin are separated on the bone by the strip where the nerve and artery lie.
- That a whole head can be lifted out on one pedicle shows that the medial head is a separate muscle body with its own epimysium. It is joined to the others only by the shared sheets and loose tissue.

### 1.3 How far the heads move against each other

**From elbow motion.** Ettema 1998 measured moment arms for each head and region on the same specimens (3 embalmed cadaver limbs; `ettema1998`, in `a_ettema1998_table2_elbow_forearm_moment_arms.csv`). The mean extension moment arms over the three specimens, in mm *(computed here from the CSV)*:

| Angle (as printed) | long | lateral prox. | lateral dist. | medial prox. | medial dist. |
|---|---|---|---|---|---|
| 70 | 19.5 | 16.9 | 18.3 | 19.3 | 17.4 |
| 95 | 24.5 | 25.5 | 25.9 | 24.3 | 24.2 |
| 120 | 26.6 | 34.8 | 30.0 | 29.2 | 30.7 |

Integrating by the trapezoid rule over 70–120° (0.873 rad), the muscle–tendon lengths change by:

- long head 20.8 mm;
- lateral proximal 22.4 mm;
- medial proximal 21.2 mm;
- medial distal 21.1 mm.

All four lie within 1.6 mm of each other *(computed here)*. Extended over 0–145° that is a few millimetres of slip at most. The spread between specimens is larger than the spread between heads. This supports R13c's judgement of "a few millimetres".

**From shoulder motion.** The long head crosses the shoulder; the other two do not. Kholinne 2018 found, with an OpenSim model driven by measured kinematics, that the long head's share of force falls and the medial head's rises above 90° of shoulder elevation (10 adults, 8 M, 2 F, 29.2 y; `kholinne2018aott` *(new)*, abstract). The model's shoulder is held, so this slip is not computed here.

### 1.4 Imaging of relative motion between the heads: none found

Searches (Europe PMC and web, standard and extended):

1. triceps heads with "relative displacement", "speckle tracking", "sliding" and "intermuscular", with ultrasound or MRI;
2. DTI tractography of the triceps;
3. triceps "myofascial force transmission".

Results:

- One DTI reliability study segmented the three heads in 6 healthy adults (3 M, 3 F, 30–52 y). It reports diffusion metrics only: no fascicle lengths, no motion (`chianca2023` *(new)*, full).
- `akima2020` *(R13a)* compared fascicle behaviour of the long and medial heads but measured each head's own fascicles, not the motion between heads.
- The only measured sliding in the arm's posterior compartment is the posterior fat pad's (`kato2025`).

**Result: failure to find.**

### 1.5 How finite-element models treated the heads

- `rohrle2017` (abstract) models the biceps and the triceps as one body each, with contact against the humerus.
- `avci-rohrle-2024` (full; registry) models triceps as one body from the Visible Human, with contact.
- `teran2005` (full; registry) builds muscles from the Visible Human, and P10 used the atlas's three separate heads.

None of the models read gives the heads separate bodies joined by sheets. P10's attempt on the atlas surfaces left the medial head 4.68 mm inside the lateral at the end of the curl (`p10-shared-interfaces.md`, Summary 5).

## 2. The medial head's fibre length

### 2.1 Every value found

| Value | What it is | Subjects | Source (read) |
|---|---|---|---|
| 114 mm | model input copied from TRIlat (renormalised 2.7 µm) | none | `holzbaur2005` (full; R13a) |
| 32 ± 15 mm optimal (25 ± 10 mm measured at 2.10 ± 0.20 µm) | 3 fascicles per 50 g of muscle | 1 embalmed woman, 104 y | `ruggiero2016` (full; R13a) |
| **64.5 ± 3.8 mm** "fiber bundle length" (lateral 66.5 ± 5.4; long 85.3 ± 9.5; posterior deltoid 123.1 ± 7.8). Sarcomere length was measured; the abstract does not give whether lengths were normalised to it, nor whether ± is SD or SEM | microdissection, high-pressure formaldehyde perfusion | 10 fresh cadaver specimens; sex and age not in the abstract | `friden2001deltoid` (abstract) |
| **8.8 ± 2.2 cm** "muscle optimal length" (lateral 11.0 ± 2.8, long 9.2 ± 2.3; no significant difference between heads, p = 0.34) | B-mode ultrasound (7.5 MHz, 38 mm probe) at mid-arm, at 90° elbow angle during maximal contraction. How fascicles longer than the probe were measured is not stated in the parts read | 5 healthy controls (age and sex not stated) | `li2016tong` *(new)* (full: Methods 2.3, Results, Table 2) |
| Same study, hemiparetic arms: 10.9 ± 2.1 cm (lateral 12.8 ± 1.9, long 10.5 ± 2.4) | as above | 5 chronic stroke survivors (3 M, 2 F, 44–63 y) | `li2016tong` (full) |
| **14.5 cm** (lateral 10.3, long 17.6), as quoted from Langenderfer 2004 under "muscle optimal length" | laser diffraction, 120 sarcomeres per muscle | 2 upper limbs, 28 y (65.9 kg) and 91 y (63.6 kg), both female (as described by `ruggiero2016`, full) | `langenderfer2004` as quoted by `li2016tong` (Table 2) |
| 6 cm (lateral 7, long 9) | estimates, not measurements | — | `winters1988` as quoted by `li2016tong` |
| 8.77 cm, one value for the whole triceps | estimates | — | `garner2003` as quoted by `li2016tong` |
| Murray 2000 did not study the medial head | — | 10 limbs | `murray2000` (full; R13a) |
| Medial head muscle 10.7 × 2.5 × 3.3 cm, 30.1 g | dissection | 27 fresh cadaver arms | `piquilloud2011` *(new)* (abstract) |
| Whole triceps only (no per-head values) | dissection, photographs | 5 male cadavers, 85.8 y (81–91) | `dediego2022` *(new)* (full; Methods) |
| Horse: medial head fibres 9–16.8 cm, lateral 17.5–24 cm, long 19–26.3 cm | dissection | horses | `watson2007horse` *(new)* (abstract) |

**On the Langenderfer value (judgement).** The same group's cuff paper (`langenderfer2005isb`, the ISB 2005 abstract read this round, `media.isbweb.org/.../0399.pdf`) lists "optimal muscle length and optimal fascicle length" as two different outputs. Li and Tong's column may hold the first. Their long-head value of 17.6 cm exceeds every measured long-head fascicle: Murray's range was 9.5–16.5 cm, and Fridén measured 8.5 cm. It does fit a belly length: the medial head's belly is 10.7 cm in Piquilloud. Until the table is read, 14.5 cm is not used.

**Other searches.** I searched for Amis 1979 and An 1981 medial-head values. Murray 2000's Table 3 lists both studies but only for the long and lateral heads, with the lateral PCSA combining the medial and lateral masses (`b_murray2000_table3_published_architecture.csv`). So neither appears to tabulate the medial head separately **(judgement; neither paper read)**. No Holzbaur 2007 or Ward-lab medial-head data were found. No DTI fascicle lengths for any triceps head were found (section 1.4). No region-by-region fibre lengths of the medial head were found.

### 2.2 Region by region

No source gives regional fibre lengths. The anatomy implies three regions **(judgement)**:

1. **Proximal and septal fibres.** They arise from the shaft below the groove and from the medial septum, and run down and in onto the intramuscular tendon (`gray1918`: "others converge to the tendon of insertion"; `yamamoto2025`). These are probably the longest.
2. **Superficial distal fibres.** They reach the superficial aponeurosis medially (`yamamoto2025`, `barco2017`: oblique insertion into the medial edge of the tendon).
3. **Deep distal fibres.** They are "directed downward to the olecranon" (`gray1918`), muscular to the bone (`madsen2006`, `wahlers2026`), and include the articularis cubiti, whose muscle is 45–54 mm long (`benes2024`).

Ruggiero's three fascicles were not located by region.

### 2.3 Ratios to the lateral head

Same-study ratios of medial-head to lateral-head fibre length *(computed here)*:

| Source | Ratio |
|---|---|
| Fridén 2001 | 64.5/66.5 = 0.97 |
| Li and Tong 2016 (healthy) | 8.8/11.0 = 0.80 |
| Li and Tong 2016 (hemiparetic) | 10.9/12.8 = 0.85 |
| Ruggiero 2016 | 3.2/4.7 = 0.68 |
| Horse (Watson) | about 0.5–0.7 |
| Langenderfer (doubtful, as quoted) | 14.5/10.3 = 1.41 |

The four human values other than Langenderfer's range from 0.68 to 0.97, mean 0.83. Applied to Murray's lateral head (93 mm at 2.8 µm, 96 mm at 2.7 µm; R13a), they give 63–93 mm, centre 77–80 mm.

### 2.4 A floor from the operating range (derived)

**The problem.** A fibre that joins bone or aponeurosis to the tendon must take up the muscle–tendon unit's length change (MTU: the muscle and its tendon together). It cannot be far shorter than that change.

**The MTU's length change.**

- The medial head's moment arm is about 17–31 mm over 70–120° (`ettema1998`). R13c used a mean of 20 mm.
- Over 0–145° (2.53 rad) the MTU changes by about 20 × 2.53 ≈ 51 mm (43–61 mm for 17–24 mm).
- With 10° pennation and little tendon stretch, as when relaxed, the fibres change by about 50 mm *(computed here)*.

**Two bounds on the fibre's working range.**

- If the fibres must stay within the active force–length range (about 0.5 to 1.6 of optimal length, R1a), the optimal length L must be at least 50/1.1 ≈ 45 mm.
- If they must stay within 0.7–1.3, where measured in-vivo operating ranges mostly lie (`murray2000`: 28 % change over 90° for the long head), L must be at least 50/0.6 ≈ 83 mm.

**What it shows.**

- 32 mm cannot belong to fibres that span the head's whole length change. It is possible only for the distal deep fibres, which insert closer to the axis on a shorter lever.
- 64.5 mm gives a 78 % range, about 0.62–1.40 of L, which is plausible.
- 75 mm gives 67 %.
- 114 mm gives 44 %, also plausible. The floor alone cannot choose between 75 and 114; the direct measurements do.

### 2.5 Composite

**Best-informed composite: 75 mm optimal fibre length (range 60–95 mm)**, for the main (proximal and superficial) body of the medial head, at the model's 2.7 µm convention.

- **Why 75.** The two multi-subject direct values are 64.5 mm (cadaver, n = 10) and 88 mm (ultrasound, n = 5). The ratio method gives 63–93 mm (centre 77–80). The operating-range floor is satisfied over the whole band.
- **Why not 64.5 alone.** Fridén's lateral head (66.5 mm) is 28–31 % shorter than Murray's (93–96 mm). Fridén's lengths may not be normalised to sarcomere length, or their fixation posture may differ. Taking his medial value absolutely while keeping Murray's lateral head would mix conventions **(judgement)**.
- **Distal deep fibres** (articularis cubiti and the fibres directed to the olecranon): about 50 mm, the layer's own length (R13a).
- **Label:** composite, not a measurement. Replace it when Langenderfer 2004's or Fridén 2001's tables are read.

**What it changes.** In the tissue model the fibres carry the line muscle's peak force (`tissue-report.md`, the belly law), so the force stays 624 N; only the fibre law's normalised length changes. In the line model, volume over fibre length gives PCSA (physiological cross-sectional area, the cross-section of all the fibres). Holding the volume, PCSA would rise by 114/75 = 1.52 *(computed here)*. Holzbaur's PCSA for TRImed (4.5 cm²) was itself set from the combined lateral and medial masses (Murray), so it is not independent either.

**A second effect.** The builder restricts an origin to the part of the contact area further from the insertion than the fibres are long. For the medial head that kept only 0.40 of the contact area (23.5 cm², `tissue-report.md` line 15). With 75 mm more of the real origin would bind. The distal origin should be handled by section 4's rule instead.

## 3. The articularis cubiti (deep distal layer)

R13a gives its anchors: origin on the posterior humerus above the olecranon fossa; insertion mainly on the upper olecranon (138 mm², 5.5 mm high, `wegmann2022`); winding connective bands to the posterior capsule; loosely joined to the medial head. This round looked for fibre length, sarcomere length and stiffness.

| Quantity | Value | Subjects, method | Source (read) |
|---|---|---|---|
| Muscle length (fibres parallel to it) | 54 ± 7 mm (41–64) cadaver; 45 ± 12 mm MRI | 20 limbs; 20 living | `benes2024` *(R13a)* (full) |
| Pulls on the capsule? | "retraction of the joint capsule was not noted but rather compression of the capsule" when the fibres were pulled; no distinct belly | 18 elbows, 9 cadavers | `tubbs2006subanc` *(R13a)* (abstract re-read this round) |
| Fibre length, sarcomere length, passive stiffness | **not found** | — | — |
| *Analogue:* articularis genus fascicle length | 5.9 ± 1.0 cm; whole-muscle CSA 1.5 ± 0.7 cm², bundle PCSA 0.2 ± 0.1 cm²; mixed fibre type (type I 39.9–76.4 %) | 22 limbs of 11 donors (6 M, 5 F, 83 y); MRI and dissection | `woodley2012` *(new)* (abstract) |
| *Analogue:* articularis genus deep-layer length | 5.4 ± 1.3 cm (all branches); 2.7 ± 0.5 branches; area 5.5 ± 2.6 cm² | 40 knees of 22 cadavers (13 M, 9 F) | `sakuma2014` *(new)* (abstract) |
| *Analogue:* articularis genus thickness and insertion motion | young: 2.38 ± 0.20 mm at rest, +93 ± 16 % in contraction; insertion moved 11.2 ± 2.1 mm in maximal isometric knee extension from 30°. Elderly: 9.7 ± 2.7 mm; knee OA: 5.3 ± 2.4 mm | 75 young (20.2 y), 50 elderly (71.2 y), 52 with OA (73.4 y); ultrasound | `saito2016` *(new)* (full; tables. Licence CC BY-NC-SA: summarised here, not copied into the repository) |
| *Analogue:* articularis genus layers and origins | 3 layers; superficial bundles arise from vastus intermedius and femur, deep from femur only; "not capable of generating enough force" to lift the bursa, from its architecture | 18 cadaveric limbs | `grob2017` *(new)* (abstract) |

**What can be said (judgement and derived values).**

- **Fibre length.** Both articular muscles are short, parallel-fibred layers about 5–6 cm long. Their fibres probably run nearly their whole length, so a fibre length near 50 mm is the best estimate for the articularis cubiti (*derived* from muscle length; no fibre count).
- **Contraction.** Saito's 11 mm on a 59 mm fascicle (different subjects) is about 19 % shortening during a maximal contraction *(computed here)*. These small muscles do shorten a real amount; they are not only stiff ties.
- **Sarcomere length.** None. *Derived* proposal: set it so the layer sits at its optimal length at mid-range (about 70° of flexion). Report the range it then covers over 0–145° as a check. With a 15 mm lever the range is about 38 mm, or 0.62–1.38 of 50 mm *(computed here; the lever is R13a's estimate)*.
- **Stiffness.** None. Use the passive fibre law of the other muscles, scaled to its own optimal length, plus R13a's slack-capable tie to the capsule. Tubbs's "compression, not retraction" suggests that the tie should carry no tension in extension.

## 4. Where the medial and lateral heads are anchored on the humerus

### 4.1 Origins (anatomy)

| Head | Origin (bonded) | Source |
|---|---|---|
| Lateral | back of the shaft "between the insertion of the Teres minor and the upper part of the groove for the radial nerve", the lateral border, and the lateral intermuscular septum. The fibres converge on the tendon. The upper half of the lateral border gives origin to the lateral head below the teres minor | `gray1918` pp. 211, 444 |
| Medial | back of the shaft "below the groove for the radial nerve; it is narrow and pointed above, and extends from the insertion of the Teres major to within 2.5 cm. of the trochlea". Also the medial border and "the back of the whole length of the medial intermuscular septum". The posterior lip of the medial supracondylar ridge is for the medial head | `gray1918` pp. 210–211, 444 |
| Both | "Nearly the whole of [the posterior] surface is covered by the lateral and medial heads of the Triceps brachii, the former arising above, the latter below the radial sulcus" | `gray1918` p. 212 |
| Medial head and the medial septum | arises along the whole septum; the arcade of Struthers (septum to medial head) is present in 80 % | R10a (`k_multi_deep_fascia_septa_r10a.csv`) |

**Areas:** no paper was found that measures the areas or outlines of these origins. Two derived values follow.

**The radial groove's band** *(computed here)*:

- the nerve crosses the back of the humerus from 20.7 cm above the medial epicondyle to 14.2 cm above the lateral (`gerwin1996`);
- it touches the bone from 17.1 to 10.9 cm above the lateral epicondyle (`carlan2007`);
- with a humerus of 33.5 ± 2.1 cm (`theeuwes2017`, R10a), the band lies about 33 % to 62 % of the humerus's length above the epicondyles.

So the lateral head's bony origin is the strip from the teres minor insertion down to the band's upper edge. The medial head's origin starts medially under the band and fills the shaft below it down to 2.5 cm above the trochlea.

**The atlas's numbers, for comparison** (`models/arm/tissue-report.md` line 14–15):

- lateral head: 32.2 cm² of origin, 0.97 of its contact area;
- medial head: 23.5 cm², 0.40 of its contact area (the rest was cut by the fibre-length rule, section 2.5).

These are areas within the contact reach, not anatomical origins.

### 4.2 Where they only lie on bone (not anchored)

| Place | What lies between | Evidence | Treat as |
|---|---|---|---|
| Strip along the radial nerve and deep brachial artery, about 6 cm long on the bone and at least 5–10 mm wide (nerve CSA about 5 mm², artery about 2.3 mm across: R10a) **(judgement on width)** | loose tissue, nerve, vessels; the lateral head covers it, the band of `jenkins2021` arches over it | `carlan2007`, `gerwin1996`, `gray1918` pp. 591, 943 | unbonded; muscle over it slides (non-separating contact) |
| Last 2.5 cm above the trochlea; olecranon fossa | posterior capsule, posterior fat pad | `gray1918` p. 444; `kato2025`; R13a, R13c | unbonded; sliding against the fat body; the articularis tied to the capsule |
| Over the medial condyle, about 4.3 ± 0.4 cm (men) or 4.4 ± 0.5 cm (women) above the olecranon, about 1.5 cm long | "virtual" pre-tricipital space with loose connective tissue, "suggesting a bursa or sac"; its floor the medial condyle, its roof the long head's tendon strip and the common tendon | 41 elbows (33 M, 8 F), phenol-formaldehyde fixed; plastination; MRI (kappa 0.14 between three readers) | `akamatsu2020` *(new)* (full) | sliding, frictionless |
| Medial epicondyle | the medial head's medial border can sublux over it in flexion ("snapping triceps"), often with the ulnar nerve | case series and reviews | `xia2026` *(new)* (full, skimmed: case table and discussion) | sliding; no bond on the epicondyle |
| Lateral head below its origin | lies on the medial head and the lateral septum, not on bone | `gray1918` p. 444 (the origin's lower limit) | muscle–muscle interface (section 5) |

## 5. What the model should change, ranked by evidence

| Rank | Change | Basis | Strength |
|---|---|---|---|
| 1 | **Medial head optimal fibre length: 114 → 75 mm (composite, range 60–95)**, labelled composite in the spec; sensitivity runs at 60 and 95 mm | `friden2001deltoid`, `li2016tong`, `ruggiero2016` (direct); ratio and range derivations (sections 2.3–2.4) | moderate: two multi-subject direct values, neither in a full read of its methods |
| 2 | **Bond each head to bone only over its anatomical origin.** Lateral head above the radial groove band; medial head below it to 25 mm above the trochlea. Leave unbonded (sliding, non-separating) a strip along the radial nerve, the last 25 mm above the trochlea and the fossa, and the medial epicondyle. The builder can express this with footprint windows measured along the humerus from the lateral epicondyle (the mechanism already used for brachioradialis) | `gray1918`, `carlan2007`, `gerwin1996`, `akamatsu2020`, R13a | strong for the existence of these regions; moderate for their exact limits (n = 10–27 cadavers) |
| 3 | **Head-to-head ties only along shared tendon sheets.** Long ↔ medial along the intramuscular tendon (distal half, within about 115–150 mm of the olecranon tip). Lateral ↔ medial and lateral ↔ long along the superficial lamina (lower half). Everything else sliding, tied-normal, with R13c's bounded shear. Implement the ties with the existing `tie.rs` anchors on the atlas surfaces' nearest points, which needs no gap-free surfaces, rather than with P10's shared surfaces | `yamamoto2025`, `kawakami1993`, `gray1918`, `barco2017`, `madsen2006` | moderate (anatomy clear, extent of each sheet measured only as aponeurosis lengths) |
| 3b | *Alternative for elbow-only motions:* **merge the three heads into one body with three fibre regions.** This removes the head–head interfaces altogether. The error is the millimetre-scale slip of section 1.3 and the loss of the long head's shoulder action. Revert before the shoulder moves | `ettema1998` (computed here) | judgement |
| 4 | **Distal deep layer (articularis cubiti) as its own region or body, about 50 mm optimal fibre length**, slack-capable capsule tie, sliding under the medial head | R13a; `benes2024`; analogues `woodley2012`, `saito2016` | strong for structure; fibre law values derived |
| 5 | **A cleavage plane between the medial head's deep insertion and the common tendon over the last 20–30 mm**, rejoined at the bone footprint (the two footprints are already separate in the spec) | `barco2017`, `madsen2006`, `belentani2009` | moderate |

**Cheapest test first (judgement).** Change 1 alone, then 1 + 2 on the curl. Pass mark, set beforehand: the relaxed medial head pulls no more than about twice its line muscle at 90–110° (R13a's 13–16 N), against round 10's 217–256 N. If 1 + 2 fail, try 3b before 3.

### What to measure or read next

1. Langenderfer 2004's table (medial head, laser diffraction): settles whether 14.5 cm is a fibre length or a belly length.
2. Fridén and Lieber 2001's full text: whether 64.5 mm is normalised, ± SD or SEM, and the sarcomere lengths.
3. Yamamoto 2025's full text: how far up each sheet extends, which heads attach to which.
4. Regional fascicle lengths of the medial head by extended-field-of-view ultrasound (proximal-septal, superficial distal, deep distal) in young adults. None exists. A study design: Nelson 2016's protocol (`nelson2016`) applied to the medial head at three sites.
5. Any measurement of motion between the heads (speckle tracking across the long–medial interface during passive shoulder flexion).

## 6. Proposed CSV rows

Proposed file `reference/measurements/k_multi_triceps_r14a.csv`, in R10a's long format. Not written.

```csv
quantity,group,value,unit,spread,spread_type,n,condition,locator,read_depth,note,source_id
triceps medial head fibre bundle length,cadaveric,64.5,mm,3.8,not stated (SD or SEM),10,"10 fresh cadaver specimens, high-pressure perfusion fixation (buffered formaldehyde); microdissection; sex and age not in abstract",Abstract,abstract,lateral head 66.5 +/- 5.4; long head 85.3 +/- 9.5; posterior deltoid 123.1 +/- 7.8 mm; normalisation to sarcomere length not stated in abstract,friden2001deltoid
triceps medial head optimal length by ultrasound,living,88,mm,22,SD,5,"5 healthy controls (age, sex not stated); B-mode 7.5 MHz 38 mm probe mid-arm; elbow 90 deg, maximal isometric extension","Results; Table 2",full,lateral 110 +/- 28; long 92 +/- 23 mm; extrapolation beyond the probe not described,li2016tong
triceps medial head optimal length by ultrasound (hemiparetic),living,109,mm,21,SD,5,"5 chronic stroke survivors (3 M, 2 F; 44-63 y; MAS 1-3); as above","Results; Table 2",full,lateral 128 +/- 19; long 105 +/- 24 mm,li2016tong
triceps medial head optimal length as quoted from Langenderfer 2004,cadaveric,145,mm,,none,2,"2 female upper limbs, 28 y 65.9 kg and 91 y 63.6 kg (donor data as described by ruggiero2016)","li2016tong Table 2",as quoted,lateral 103; long 176 mm; column headed 'muscle optimal length'; may be belly length (judgement),langenderfer2004
triceps medial head size,cadaveric,10.7 x 2.5 x 3.3,cm,,none,27,27 fresh cadaver arms (7 corrosion casts; 15 dissection; 5 latex),Abstract,abstract,mass 30.1 g; one pedicle (middle collateral artery 2.9 cm long; 1.5 mm calibre); dimension order not stated,piquilloud2011
triceps intramuscular tendon thickness,cadaveric,2.2,mm,0.4,SD,6,"25 elbows of 18 Japanese cadavers (21 analysed); micro-CT in 6",Abstract,abstract,lies between long and medial heads; superficial aponeurosis 0.9 +/- 0.2 mm attached to lateral and medial heads,yamamoto2025
cleavage plane between deep (medial head) and superficial (long+lateral) triceps insertions,cadaveric,10 of 10,count,,none,10,"10 fresh-frozen limbs (5 pairs; 3 M, 2 F; 72.4 +/- 11.9 y)","Results; Discussion",full,rejoined at the olecranon footprint,barco2017
radial nerve segment in direct contact with the posterior humerus,cadaveric,6.3,cm,1.7,SD,27,"27 adult specimens (18 embalmed, 9 fresh-frozen)",Abstract,abstract,from 17.1 +/- 1.6 to 10.9 +/- 1.5 cm proximal to the lateral epicondyle; centred within 0.1 +/- 0.2 cm of the distal deltoid tuberosity; on the periosteum in all; no structural groove,carlan2007
radial nerve crossing of the posterior humerus,cadaveric,20.7 to 14.2,cm,1.2; 0.6,SD,10,10 cadaveric specimens,Abstract,abstract,from 20.7 cm above the medial epicondyle to 14.2 cm above the lateral; triceps-splitting approach exposes 15.4 +/- 0.8 cm; no branches to the medial head on the posterior humerus,gerwin1996
distal pre-tricipital space distance from olecranon,cadaveric,43,mm,3.5,SD,33,"41 elbows (33 M, 8 F), 4 % phenol + 0.5 % formaldehyde; elbow about 30 deg; calliper",Results,full,women 44 +/- 4.5 mm (n 8); space about 15 mm long; floor medial condyle; filled with connective tissue,akamatsu2020
long-head tendon strip before joining the common tendon,cadaveric,30 x 10,mm,,none,41,as above,Results,full,translucent strip about 50 mm from the olecranon,akamatsu2020
triceps head-wise extension moment-arm spread (computed),cadaveric,1.6,mm,,range,3,"3 embalmed limbs; string excursion; 70-120 deg as printed",computed here from Table 2,full,MTU length change 70-120 deg: long 20.8; lateral prox 22.4; medial prox 21.2; medial dist 21.1 mm (trapezoid rule),ettema1998
articularis genus fascicle length (analogue),cadaveric,59,mm,10,SD,22,"22 limbs of 11 donors (6 M, 5 F; 83 y); MRI then dissection",Abstract,abstract,CSA 1.5 +/- 0.7 cm2; bundle PCSA 0.2 +/- 0.1 cm2; type I 39.9-76.4 %,woodley2012
articularis genus deep layer length (analogue),cadaveric,54,mm,13,SD,40,"40 knees of 22 cadavers (13 M, 9 F)",Abstract,abstract,2.7 +/- 0.5 branches; area 5.5 +/- 2.6 cm2,sakuma2014
articularis genus insertion displacement in maximal isometric extension (analogue),living,11.2,mm,2.1,SD,75,"75 young adults (20.2 y); ultrasound; knee 30 deg",Table 1,full,elderly 9.67 +/- 2.74 (n 50); OA 5.25 +/- 2.40 (n 52); licence CC BY-NC-SA: summarised,saito2016
horse triceps medial head fibre length (analogue),animal,90 to 168,mm,,range,not stated in abstract,horses; dissection,Abstract,abstract,lateral 175-240; long 190-263 mm,watson2007horse
triceps medial head optimal fibre length (composite),composite,75,mm,60 to 95,range,,"composite of friden2001deltoid, li2016tong, ruggiero2016 and same-study ratios to the lateral head; not a measurement",section 2.5 of this report,derived,distal deep fibres (articularis cubiti) about 50 mm separately,friden2001deltoid; li2016tong; ruggiero2016; murray2000
```

### Proposed subject records (for `reference/measurements/subjects/`)

```toml
[li2016tong]
source = "li2016tong"
tables = ["k_multi_triceps_r14a"]
provenance = "primary"
read = "full"
n_subjects = 10
subject_type = ["living"]
age_y = { min = 44, max = 63, note = "hemiparetic group only; controls not reported" }
sex = { male = 3, female = 2, unit = "subjects", note = "hemiparetic group; controls not reported" }
height_m = "not reported"
body_mass_kg = "not reported"
condition = "5 chronic stroke (>1 y, MAS 1-3) and 5 unimpaired"
method_class = ["in vivo imaging", "musculoskeletal model"]
method_detail = "B-mode ultrasound 7.5 MHz, 38 mm probe, mid-arm; elbow 0-105 deg in 15 deg steps; optimal length at 90 deg during maximal contraction"
basis = "Methods 2.1-2.3, Results, Tables 1-2 (Europe PMC XML, PMC5183538)"

[akamatsu2020]
source = "akamatsu2020"
tables = ["k_multi_triceps_r14a"]
provenance = "primary"
read = "full"
n_subjects = "not stated (41 elbows)"
n_specimens = 41
subject_type = ["cadaveric fixed", "plastinated", "living (MRI archive)"]
sex = { male = 33, female = 8, unit = "elbows" }
preparation = "4 % phenolic acid and 0.5 % formaldehyde; prone, elbow about 30 deg"
method_class = ["cadaver dissection measurement", "in vivo imaging"]
method_detail = "digital calliper; 6 plastinated elbows; 21 archived MRIs read by three radiologists (Fleiss kappa 0.138)"
basis = "Methods; Results; Table 2 (PMC7709896)"

[friden2001deltoid]
source = "friden2001deltoid"
tables = ["k_multi_triceps_r14a"]
provenance = "primary"
read = "abstract"
n_specimens = 10
subject_type = ["cadaveric fresh, perfusion-fixed"]
sex = "not in abstract"
age_y = "not in abstract"
method_class = ["cadaver dissection measurement"]
method_detail = "microdissection; laser diffraction sarcomere length (values not in abstract)"
basis = "Abstract (Europe PMC, PMID 11172382)"

[carlan2007]
source = "carlan2007"
tables = ["k_multi_triceps_r14a"]
provenance = "primary"
read = "abstract"
n_specimens = 27
subject_type = ["cadaveric embalmed (18)", "cadaveric fresh-frozen (9)"]
method_class = ["cadaver dissection measurement"]
basis = "Abstract (Europe PMC)"
```

## 7. Book, labs and Lean

### Proposed book sections

| Title | Principle taught | Prerequisites already in the book |
|---|---|---|
| "Held, or only lying there" | The difference between an origin (fleshy or tendinous) and a muscle that merely lies on bone over fat, a bursa or loose tissue. Why a model that bonds everything touching bone gets the wrong muscle | muscle, tendon, bone chapters (`gray1918` pp. 361, 376 already cited) |
| "Three heads, two sheets" | How muscles share tendons: bipennate heads on a common aponeurosis are bonded through it, not to each other. When near-equal moment arms make inter-head slip negligible | aponeuroses, pennation |
| "Estimating a number nobody measured well" | Composites with ranges. Ratios within one study cancel method bias. An operating-range bound gives a floor. A copied value is not a measurement | the data-appendix conventions; R13a's "What a data table really measured" |

### Proposed labs

| Lab | What the reader does | What it shows | Compute (WASM) |
|---|---|---|---|
| Fibre length and the elbow's range | Slides the medial head's optimal length (30–120 mm) and its moment arm (15–25 mm). Sees the fibre's normalised length over 0–145° drawn on the force–length curve, with markers for 32, 64.5, 75, 88 and 114 mm | Short fibres run off the curve; the operating-range floor | 1-D, about 150 points; instantaneous |
| Bonded, tied, sliding | Two 2-D strips (heads) with a shared sheet over a chosen length, pulled from one end. Toggles bonded, tied-normal and free | Where slip appears and how much force crosses. Bonding through a sheet differs from gluing whole faces | 2-D, a few hundred linear elements; under 50 ms per frame |
| Footprint map | An unrolled back of the humerus showing origin bands, the radial nerve's strip and the unbonded zones. The reader drags the nerve band's limits within the measured ranges | Which atlas vertices would be bonded | image and a vertex list; trivial |

### Proposed Lean statements

What can honestly be proved:

1. **Operating-range floor.** If a fibre's length changes by E over the joint's range, and its normalised length must stay in [a, b] with b > a > 0, then L_opt ≥ E/(b − a). Pure inequality.
2. **No slip through a shared inextensible sheet.** Two fibre families whose ends are fixed to the same rigid segment have zero relative displacement of those ends. Trivial in a 1-D or affine model.
3. **PCSA scaling.** For fixed volume V and pennation θ, PCSA = V cos θ / L is strictly decreasing in L. Replacing 114 mm by 75 mm multiplies PCSA by 114/75.

What must be tested instead:

- that the 3-D curl with the new footprints and ties converges and meets the pass mark;
- that the merged-body alternative reproduces the line model's moment within tolerance;
- that the interfaces' energy behaves under P5's integrators.

## Access needed

| Citation | DOI / URL | What it would give | Who to ask |
|---|---|---|---|
| Langenderfer J et al. (2004). Clin Biomech 19(7):664–670 | 10.1016/j.clinbiomech.2004.04.009 | Per-head triceps (and brachialis) fibre length, sarcomere length, muscle length; settles 14.5 cm | library / interlibrary loan; corresponding author R.E. Hughes (Univ. Michigan) |
| Fridén J, Lieber RL (2001). J Hand Surg Am 26(1):147–155 | 10.1053/jhsu.2001.20161 | Medial head fibre length normalisation, sarcomere lengths, PCSA, SD vs SEM | library; Lieber lab (author copies often posted at muscle.ucsd.edu, which refused connection this round) |
| Yamamoto R et al. (2025). J Shoulder Elbow Surg (CC BY) | 10.1016/j.jse.2024.11.023 | Extent of the intramuscular tendon and superficial aponeurosis; which heads attach where | the publisher's site refused automated access; the owner can open it in a browser |
| Akima H et al. (2020). J Electromyogr Kinesiol 54:102452 | 10.1016/j.jelekin.2020.102452 | Medial head resting fascicle length and pennation at 60/90/120° | library |
| Kawakami Y et al. (1993). J Appl Physiol 74(6):2740–2744 | 10.1152/jappl.1993.74.6.2740 | Medial head pennation and thickness per subject | library (APS may be free after embargo) |
| Carlan D et al. (2007). J Hand Surg Am 32(8) | 10.1016/j.jhsa.2006.07.001 | Full radial-nerve course, cross-sections showing which head lies on bone | library |
| Piquilloud G et al. (2011). Surg Radiol Anat | 10.1007/s00276-010-0739-9 | Medial head dimensions, region boundaries | library |
| Woodley SJ et al. (2012). J Bone Joint Surg Am 94(1) | 10.2106/jbjs.k.00157 | Articularis genus fascicle lengths per bundle | library |

## Sources

| Proposed registry id | Citation | URL / DOI | Licence | Read depth |
|---|---|---|---|---|
| `li2016tong` (new) | Li L, Tong RK (2016). Combined ultrasound imaging and biomechanical modeling to estimate triceps brachii musculotendon changes in stroke survivors. BioMed Research International 2016:5275768 | 10.1155/2016/5275768; PMC5183538 | CC BY | full (Methods 2.1–2.3, Results, Tables 1–2) |
| `akamatsu2020` (new) | Akamatsu FE, Negrão JR, Rodrigues MB, Itezerote AM, Saleh SO, Hojaij F, Andrade M, Jacomo AL (2020). Is there something new regarding triceps brachii muscle insertion? Acta Cirúrgica Brasileira 35(10):e202001007 | 10.1590/s0102-865020200100000007; PMC7709896 | CC BY | full |
| `carlan2007` (new) | Carlan D, Pratt J, Patterson JM, Weiland AJ, Boyer MI, Gelberman RH (2007). The radial nerve in the brachium: an anatomic study in human cadavers. Journal of Hand Surgery (Am) 32(8):1177–1182 | 10.1016/j.jhsa.2006.07.001 | not stated | abstract |
| `gerwin1996` (new) | Gerwin M, Hotchkiss RN, Weiland AJ (1996). Alternative operative exposures of the posterior aspect of the humeral diaphysis with reference to the radial nerve. Journal of Bone and Joint Surgery (Am) 78(11):1690–1695 | 10.2106/00004623-199611000-00008 | not stated | abstract |
| `piquilloud2011` (new) | Piquilloud G, Villani F, Casoli V (2011). The medial head of the triceps brachii. Anatomy and blood supply of a new muscular free flap: the medial triceps free flap. Surgical and Radiologic Anatomy 33(5):415–420 | 10.1007/s00276-010-0739-9 | not stated | abstract |
| `xia2026` (new) | Xia WZ, Abukar A, Moosavi H, Nandi N, Rashid A (2026). Snapping triceps syndrome: a review of the literature and proposed operative treatment algorithm. JSES Reviews, Reports, and Techniques 6(1):100580 | 10.1016/j.xrrt.2025.08.017; PMC12553053 | CC BY-NC-ND | full (skimmed: case table, discussion) |
| `kholinne2018aott` (new; `kholinne2018` is taken) | Kholinne E, Zulkarnain RF, Sun YC, Lim S, Chun JM, Jeon IH (2018). The different role of each head of the triceps brachii muscle in elbow extension. Acta Orthopaedica et Traumatologica Turcica 52(3):201–205 | 10.1016/j.aott.2018.02.005; PMC6136322 | CC BY-NC-ND | abstract |
| `chianca2023` (new) | Chianca V, Albano D, Rizzo S, Maas M, Sconfienza LM, Del Grande F (2023). Inter-vendor and inter-observer reliability of diffusion tensor imaging in the musculoskeletal system: a multiscanner MR study. Insights into Imaging 14:32 | 10.1186/s13244-023-01374-0; PMC9911574 | CC BY | full (subjects, ROI figure) |
| `dediego2022` (new) | de Diego M, Casado A, Gómez M, et al. (2022). Elbow extensor muscles in humans and chimpanzees: adaptations to different uses of the upper extremity in hominoid primates. Animals 12(21):2987 | 10.3390/ani12212987; PMC9655010 | CC BY | full (Methods) |
| `watson2007horse` (new) | Watson JC, Wilson AM (2007). Muscle architecture of biceps brachii, triceps brachii and supraspinatus in the horse. Journal of Anatomy 210(1):32–40 | 10.1111/j.1469-7580.2006.00669.x | not stated | abstract |
| `woodley2012` (new) | Woodley SJ, Latimer CP, Meikle GR, Stringer MD (2012). Articularis genus: an anatomic and MRI study in cadavers. Journal of Bone and Joint Surgery (Am) 94(1):59–67 | 10.2106/jbjs.k.00157 | not stated | abstract |
| `sakuma2014` (new) | Sakuma E, Sasaki Y, Yamada N, Wada I, Soji T (2014). Morphological characteristics of the deep layer of articularis genus muscle. Folia Morphologica 73(3):309–313 | 10.5603/fm.2014.0048 | not stated | abstract |
| `saito2016` (new) | Saito A, Okada K, Saito I, et al. (2016). Functional status of the articularis genus muscle in individuals with knee osteoarthritis. Journal of Musculoskeletal and Neuronal Interactions 16(4):348–354 | PMC5259576 | CC BY-NC-SA 3.0 (values summarised only) | full (Tables 1–3) |
| `grob2017` (new) | Grob K, Gilbey H, Manestar M, Ackland T, Kuster MS (2017). The anatomy of the articularis genus muscle and its relation to the extensor apparatus of the knee. JBJS Open Access 2(4):e0034 | 10.2106/jbjs.oa.17.00034; PMC6133144 | CC BY-NC-ND | abstract |
| `benjamin2006` (new; lead only) | Benjamin M, Toumi H, Ralphs JR, Bydder G, Best TM, Milz S (2006). Where tendons and ligaments meet bone: attachment sites ('entheses') in relation to exercise and/or mechanical load. Journal of Anatomy 208(4):471–490 | 10.1111/j.1469-7580.2006.00540.x | not checked | abstract (not used for a number) |
| `langenderfer2005isb` (new; lead only) | Langenderfer JE, Patthanacharoenphon C, Carpenter JE, Hughes RE (2005). Variability in isometric force and torque generating capacity of glenohumeral external rotator muscles. ISB XXth Congress – ASB 29th Annual Meeting abstract 399 | https://media.isbweb.org/images/conf/2005/abstracts/0399.pdf | not stated | full (one page; used only for "optimal muscle length" vs "optimal fascicle length") |
| `yamamoto2025` | registry | registry | CC BY | abstract |
| `friden2001deltoid` | registry | registry | registry | abstract |
| `langenderfer2004` | registry | registry | registry | abstract; values as quoted by `li2016tong` |
| `gray1918` | registry | registry | public domain | full (pp. 210–212, 444–445, 591, 943 read this round in the Internet Archive text) |
| `barco2017`, `wahlers2026`, `yamamoto2026`, `negrao2026`, `wegmann2022`, `kamineni2024` | registry | registry | registry | full |
| `madsen2006`, `belentani2009`, `keener2010`, `rohrle2017`, `jenkins2021` | registry | registry | registry | abstract |
| `ettema1998`, `ruggiero2016`, `murray2000`, `holzbaur2005`, `nasu2019`, `theeuwes2017`, `kato2025`, `avci-rohrle-2024`, `teran2005`, `diong2019`, `nelson2016` | registry | registry | registry | as in registry |
| `benes2024`, `tubbs2006subanc`, `kawakami1993`, `akima2020` | as proposed in R13a | R13a | R13a | as in R13a (`tubbs2006subanc` abstract re-read) |
| `winters1988`, `garner2003` | registry | registry | registry | values as quoted by `li2016tong` |
