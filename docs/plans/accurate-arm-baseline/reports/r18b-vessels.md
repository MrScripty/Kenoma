# R18b: the arteries, veins and lymphatics of the arm

Research round R18b, 2026-11-18. It covers the arm's blood vessels and main lymphatics as part of the owner's
complete-arm goal (R18 common brief). This round does not change any model, code, book page, plan, issue or
ledger.

**What it adds to earlier rounds.**
- R10a section 9 gave vessel diameters and the mid-arm neurovascular budget.
- R14f gave the "neurovascular channel" label and the brachial Peterson modulus.
- R18b adds four things:
  - the atlas vessel meshes, checked;
  - wall laws;
  - pressure as a load;
  - blood volume and mass, and posture effects.

**Read-depth conventions** follow R10a:
- **full** means the text was read.
- **abstract** means only the abstract was read. Such numbers are leads, not model inputs.
- **conf-abs** means a conference abstract.
- **(judgement)** marks our own reasoning.
- **computed here** marks a number printed by a script in `tools/research/r18b/`.

The literature was gathered by three helper searches (anatomy and posture; wall mechanics; blood volume and
perfusion). Each read-depth label below is the one that search reported.

---

## Summary

The terms used are explained as they come up.

**1. The atlas has the arm's named vessels, under CC BY 4.0, and they are usable after repair.**
- What is there: BodyParts3D release 4.0 (the free 3-D anatomy atlas our bones and muscles come from) holds
  64 right-arm vessel meshes in FJ2262–FJ2373: 39 arteries and 25 veins.
  - This includes the axillary, brachial, deep brachial, radial, ulnar, and the common and anterior
    interosseous arteries, the collateral and recurrent branches, and the palmar arches and digital
    arteries.
  - On the vein side it includes the axillary, one brachial ("medial brachial"), basilic, cephalic, median
    cubital, median antebrachial, one radial and one ulnar vein, and the hand networks.
- What is missing:
  - the posterior interosseous artery;
  - the paired venae comitantes (the two thin veins that run beside each deep artery);
  - all perforating veins and valves;
  - all lymphatics;
  - all nerves.
- Only 14 of the 64 meshes are closed surfaces.
- The brachial, radial and ulnar arteries match measured sizes (computed here, section 2):
  - the radial and ulnar arteries' equivalent diameter of 3.1 mm matches lumen plus wall;
  - the brachial bifurcation sits 31 mm below the epicondyles, against 35 ± 9 mm in 120 cadaver limbs.
- The cephalic vein is about 1.5 times too thick.
- Licence: the licence page says CC BY 4.0; the file headers still say BY-SA. Our licence record already
  resolves this mismatch.

**2. Wall mechanics.**
- No published HGO fit (Holzapfel–Gasser–Ogden: a rubber-like matrix plus two families of stiffening
  collagen fibres) exists for any arm artery.
- The nearest are human femoral-artery fits with measured fibre dispersion (`jadidi2021`, `kamenskiy2017`).
- Inflating the young-adult femoral set at mean pressure gives a distensibility (area change per unit
  pressure) of 35 ×10⁻³/kPa (computed here).
  - That matches the young proximal brachial, 41 ×10⁻³/kPa.
  - It is about twice the distal brachial and eight times the radial (4.2 ×10⁻³/kPa).
- The radial's in-vivo stiffness therefore comes mostly from smooth-muscle tone and surrounding tissue, not
  from the passive wall.
- The only upper-limb vein ever tested is the basilic, in 5 aged donors (`petrova2025`): initial modulus
  1–2 MPa, rising to 7–9 MPa.

**3. Blood pressure as a load is small for the muscles but large for the vessels.**
- Mean pressure stretches the brachial wall to a hoop stress of 62 kPa (computed here).
- The pulse changes the young brachial's area by 22 % and the radial's by 2 % (computed here).
- The pressure force on the bent brachial artery at full flexion is only 0.3 N (computed here). Muscle
  forces are hundreds of newtons.
- Gravity adds 0.77 mmHg per cm below the heart. Hand veins empty with only 5–15 cm of elevation.
- The pressure inside a contracting muscle can reach hundreds of mmHg (up to 570 mmHg measured in the thigh),
  so active muscle closes its own veins and then its arteries.

**4. Elbow flexion folds the anterior vessels.**
- In the atlas, the straight-line distance from 5 cm above to 5 cm below the elbow axis shortens by 88 %
  along the brachial–ulnar artery and by 71 % along the cephalic vein from 0° to 145° (computed here).
- Even the highest axial prestretch measured in a young artery (1.5) can absorb only 34 mm of the 45 mm lost
  by 90° (computed here).
- The vessels must therefore go slack and buckle, which is the "kinking" of the brief.
- No healthy-adult measurement of brachial kinking, axial stretch or sliding with elbow motion was found.
  This is the largest gap.

**5. Blood volume and weight.**
- The arm holds about 210–290 ml of blood, 6–9 % of its volume (computed from `gizdulich1988` and
  `todo1986`, both abstract). That is 224–309 g.
- Raising the arm drains about 45 % of it within 5 s (`blond2002`, abstract): 2.9–4.0 % of the arm's mass.
- A hard grip adds about 3 % to the forearm's mass and 1.4 % to the elbow's gravity torque (computed here).
- Perfusion pressure clearly changes stiffness. Thigh-cuff occlusion raises the shear modulus of resting
  muscle by 34–50 % (`jarosz2023` full, `sadeghi2019` abstract), through the rise in intramuscular pressure.

**Recommendation.**
- **Arteries: tied rods.** Model the arteries as rods (lines with bending and axial stiffness) tied to the
  surrounding tissue. Use a calibrated GOH law and a contact constraint that lets them buckle.
- **Veins: compressible channels.** Keep veins as compressible channels (R14f), with a collapse law
  calibrated to the measured venous compliance.
- **Lymphatics: leave out.** Leave them out mechanically.
- **Perfusion: a state variable.** Add blood volume as a slow per-region state that sets segment mass
  (±4 %) and a fluid-volume term in the muscle's bulk response. This is optional. It matters for posture
  changes and after exercise, not for single movements.

**Open questions for the owner.**
- Should we measure kinking and sliding ourselves? An ultrasound volunteer study, or a request to an
  ultrasound group, is the only route.
- Should the atlas vessels be repaired and committed (CC BY 4.0) as the channel geometry?

---

## 1. Anatomy: courses, attachments and tethering

### 1.1 Arteries

| Vessel | Course and landmarks | Measured sizes and levels (healthy unless stated) | Source, read |
|---|---|---|---|
| **Axillary artery** | From the first rib to the lower border of teres major; three parts relative to pectoralis minor. It lies inside the axillary sheath with the brachial plexus cords | Lengths of the three parts: **not found**. Atlas: 82 mm vertical extent, equivalent diameter 6.3 mm (computed here) | textbook description only; atlas |
| **Brachial artery** | Continues the axillary artery. It runs in the medial bicipital groove along the medial intermuscular septum, crosses the median nerve from lateral to medial, then lies under the bicipital aponeurosis (lacertus fibrosus) in the cubital fossa | Lumen 3.6 ± 0.6 mm 1 cm above the bifurcation, 304 adults, 41.7 ± 11.3 y, supine (`zhang2025`, full). 50th-percentile lumen by age (`holder2021`, full, n = 1,403): F 3.22 mm at 20 y, 3.37 mm at 80 y; M 3.80 mm at 20 y, 4.84 mm at 80 y. Proximal 5.5 mm, IMT 0.40 mm, young (`bjarnegard2010`, abstract). Cadaver mid-arm 3.96 mm (`kiray2013`, full, 8 men, 46–68 y) | as cited |
| **Bifurcation** | Usually in the cubital fossa, about at the radial neck | Radial origin 35.2 ± 9.4 mm (19.8–52.9) below the intercondylar line, 120 formalin limbs; M 39.1 ± 8.4, F 31.3 ± 8.9 mm (`haladaj2018`, full). Atlas: **31.3 mm** below the epicondyle midpoint, 8.8 mm below the radial head centre (computed here). This is within half a standard deviation of the mean | `haladaj2018`; atlas |
| **High origin of the radial artery** | Arises from the axillary or brachial artery and runs superficially | 9.2 % of 120 limbs; origin 178 ± 44 mm above the intercondylar line (`haladaj2018`, full). Pooled 11.1 % (9.2–13.1) of 23,267 limbs (`avadanei2026`, abstract). All brachial variants about 10 % (`abdu2025`, abstract) | — |
| **Deep brachial (profunda) artery** | Runs with the radial nerve in the spiral groove, then splits into the middle and radial collateral arteries | Origin 2.86 mm (1.74–4.22), length median 57.6 mm (`przybycien2025`, abstract, 25 cadavers). Pooled diameter 2.05 mm (`przybycien2022`, abstract). 2.3 ± 0.5 mm (`vandepol2016`, R10a). Atlas: d_eq 3.2 mm, L_eq 81 mm (computed here) | — |
| **Superior and inferior ulnar collateral arteries; ulnar recurrent arteries** | Form a constant loop around the medial epicondyle. The superior ulnar collateral runs with the ulnar nerve | The superior ulnar collateral arises from the brachial artery in 93 % and joins the posterior ulnar recurrent in 30/30 limbs (`li2015`, full; its sizes are in an image table that was not read) | — |
| **Radial artery** | Under brachioradialis, then superficial at the wrist | Lumen 2.8 ± 0.6 mm 2 cm above the wrist (`zhang2025`, full). 2.53 ± 0.32 mm, IMT 0.28 ± 0.05 mm (`laurent1994`, abstract, 22 normotensives). Cadaver 2.95 ± 0.43 mm (`haladaj2018`). Depth 2.7 mm at the wrist (`kim2015radial`, R10a) | — |
| **Ulnar artery** | Deep to pronator teres and flexor digitorum superficialis, then with the ulnar nerve | Lumen 2.7 ± 0.5 mm (`zhang2025`, full). Distal 3.0 ± 0.8 mm by angiography, 700 patients (`kong2022`, abstract). Cadaver 2.69 ± 0.31 mm (`haladaj2018`) | fills R10a's gap |
| **Common interosseous artery** | From the ulnar artery just below the radial tuberosity. It splits at once | Length about 1 cm: textbook only, **no measurement**. Atlas: 8 mm long, d_eq 2.4 mm | — |
| **Anterior interosseous artery** | On the front of the interosseous membrane. It pierces the membrane near the upper border of pronator quadratus (piercing level **not measured**) | 1.59 ± 0.05 mm proximally, 1.30 ± 0.07 mm distally, by CT angiography (`kodaira2026`, abstract). Atlas: d_eq 1.6 mm, z range 143 mm | — |
| **Posterior interosseous artery** | Passes above the membrane at the lower border of supinator into the posterior compartment | Origin 1.4 ± 0.2 mm. It emerges 6.6 ± 1.0 cm (4–9) below the lateral epicondyle (`ai2025`, full, 30 forearms). **Not in the atlas** | — |
| **Persistent median artery** | With the median nerve | Forearm pattern 34 %, palmar pattern 8.6 % (`solewski2021`, abstract) | — |

### 1.2 Veins

| Vessel | Course | Measured sizes and levels | Source, read |
|---|---|---|---|
| **Cephalic vein** | In the subcutaneous fat on the lateral forearm and arm, then in the deltopectoral groove. It pierces the clavipectoral fascia (level **not measured**) | CSA 5.5 mm² supine, i.e. 2.6 mm (computed here) (`cappelletti2022`, full, 30 adults). Upper-arm CSA 7.6 ± 1.2 mm², i.e. 3.1 mm; elbow 17.8 mm² (`araujo2009`, conf-abs, 12 adults). Cadaver lumen 1.8 mm in the arm (`kiray2013`). Depth 2.1 mm at the elbow (`mukai2020`, R10a). Absent in 10 % (`ibis2026`, abstract) | — |
| **Basilic vein** | Medial forearm and arm in the fat. It pierces the deep fascia at mid-arm (level **not measured**: "middle to lower thirds" is a secondary statement), then becomes the brachial or axillary vein | CSA 16.9 mm², i.e. 4.6 mm (`cappelletti2022`); upper arm 19.6 ± 2.1 mm², i.e. 5.0 mm (`araujo2009`); 5.1 ± 1.3 mm 2–4 cm above the elbow (`mahler2011`, R10a) | — |
| **Median cubital vein** | Joins the cephalic and basilic veins across the cubital fossa, over the bicipital aponeurosis. In one case it ran under the aponeurosis and was compressed in extension (`newton2022`, full, n = 1) | 4.4 mm, 3.0 mm deep (`mukai2020`). Cubital patterns: "N" 44–60 %, "M" 20–25 % (`yammine2017`, abstract, 9,924 arms) | — |
| **Brachial venae comitantes** | Paired, on either side of the brachial artery. 75 % end independently in the axillary vein (`ibis2026`) | Diameters and counts: **not found** (R14f lead: median 2.8 mm, preprint). Atlas: a single "medial brachial vein", d_eq 5.3 mm | — |
| **Radial and ulnar venae comitantes** | Paired, beside each artery | **Not found**. Atlas: one each, d_eq 2.7 mm and 3.0 mm | — |
| **Axillary vein** | From the basilic and brachial veins at the lower border of teres major (textbook) | Proximal 10.4 ± 2.1 mm, cadaver (`ibis2026`, abstract) | — |
| **Valves and perforators** | Perforators connect the superficial and deep veins | Per region of eight (deltopectoral groove to wrist): cephalic 0.5–1.5 valves and 1.4–1.9 perforators; basilic 1.5–1.9 valves and 1.6–2.3 perforators, most at the distal arm and proximal forearm (`kiray2013`, full) | — |

### 1.3 Lymphatics

**Superficial channels (`granoff2022`, full, ICG lymphography of 102 arms without lymphoedema, 98 % women,
55 ± 12 y).** ICG lymphography images a dye injected under the skin.
- There are three forearm channels.
  - The **median channel** runs on the volar forearm in 99 % of arms and joins the medial upper-arm
    (basilic) channel in all of them.
  - The **radial channel** runs on the dorsal forearm in 92 %. It joins the medial channel only in 60 %,
    the lateral channel only in 9 %, and both in 31 %.
  - The **ulnar channel** runs on the volar forearm in 66 %. It joins the medial channel only in 67 %,
    the lateral only in 4 %, and both in 27 %.
- The lateral (cephalic) upper-arm channel reaches the forearm in 59 % (`granoff2023`, abstract).

**Collectors (`hayashi2019`, full, 13 limbs, 70 MHz ultrasound).**
- Diameter 0.34 mm.
- Count per scanning site: 2.85 volar, 2.15 dorsal.
- They lie about 4.6 mm deep.

**Deep collectors** run with the radial, ulnar, interosseous, brachial and deep brachial bundles, with nodes
near the cubital fossa (`ma2019`, abstract, 6 limbs). Superficial collectors run beside the main superficial
veins (`suami2007`, abstract).

**Flow and pumping.** Hand-to-axilla transit takes 9.6 ± 7.2 min, with a pump pressure of 39 ± 14 mmHg
(`modi2007`, abstract). The vessels contract 0.9 ± 0.4 times a minute, propel at 1.1 ± 0.3 cm/s, and reach
pump pressures up to 59 ± 12 mmHg (`kelly2020`, abstract, 10 men). Volume flow in the arm: **not found**.

**Mechanics: none are needed (judgement).**
- The collectors are 0.3 mm tubes, so their mechanical effect is nil.
- The one human tube law found is for pelvic collectors (`athanasiou2017`, full): P = P₀[exp(S_P(D/D₀−1)) −
  0.001(D/D₀)⁻³ + 0.05], with P₀ 23.8 cmH₂O, S_P 21.2 and D₀ 1.68 mm at axial stretch 1.17.
- Lymph matters for a long-term fluid budget, not for mechanics.

### 1.4 Which surfaces slide and which are bound

| Interface | State | Evidence |
|---|---|---|
| Axillary artery, vein and plexus cords inside the axillary sheath | Loose areolar tissue inside a fibrous sheath. Its septa are disputed: one compartment per nerve (`thompson1983`), incomplete (`partridge1987`), or none (`franco2008`). The sheath joins the medial intermuscular septum distally | all abstract |
| Brachial artery, venae comitantes and median nerve in the medial bicipital groove | Bundle in loose tissue along the medial septum. No measured excursion | R14f; **no sliding data** |
| Brachial artery under the bicipital aponeurosis | The aponeurosis spans the artery and the median nerve in all of 100 young adults (`konschake2017`, R10a). It can compress a vein in extension (`newton2022`) | — |
| Branch tethers near the elbow | The ulnar collateral–recurrent loop around the medial epicondyle (`li2015`); the radial recurrent and the radial and middle collateral arteries laterally; the posterior interosseous artery fixed where it crosses the membrane, 6.6 cm below the lateral epicondyle (`ai2025`) | these fix the arterial tree to bone and septa every few centimetres **(judgement)** |
| Superficial veins in the subcutaneous fat | Bound to the fat. Tethered to the deep veins by perforators at about 2 per region (`kiray2013`) | — |
| Perivascular tissue | The surrounding tissue carries part of the pressure: ultrasound strain of the brachial wall is 5 % (top) and 2 % (sides) in situ, but 26 % and 18 % with the outside pressure equalised (`park2010arterial`, R14f, 1 subject) | — |

**Sliding.**
- No study measures how far an arm artery or vein slides along its length with joint motion. Searches for
  "excursion", "longitudinal displacement" and "sliding" found nothing.
- Nerve excursion of up to 10 mm (`dilley2003`, R14f) is the nearest analogue. The methods used for nerves
  (speckle tracking) would work on vessels.

---

## 2. Geometry sources

### 2.1 BodyParts3D 4.0 arm vessels (FJ2262–FJ2373): what they contain

**How the files were read.**
- The members FJ2240–FJ2399 were fetched by HTTP range requests into `local/research-data/bp3d-vessels/`
  (git-ignored). This is 137 files and 17.18 MB.
- Before reading, the archive was checked against the committed manifest: its length and its
  central-directory sha256. Each member's CRC-32 was also checked, and the file listing was hashed
  (`r18b_bp3d_vessel_fetch.py`).
- They were parsed as text only, by `r18b_bp3d_vessels.py`.

**What is in the range.**
- It holds the left arm (FJ2209–FJ2260 and others, mirror images with the same volumes) and the right arm.
- The right side, excluding two liver arteries, is 83 files.
  - 19 of them are trunk or girdle branches: cervical, scapular, thoraco-acromial and thoracodorsal.
  - 64 belong to the arm.

**Release note.** Release 4.0 says that "arteries and veins for systemic circulation" were added in 4.0, and
that "the data may still contain many ERRORS". The vessels were hand-modelled on the TARO volunteer framework
(22 y, 172.8 cm, 65 kg; `bodyparts3d-2009`, `nagaoka2002`), not segmented vessel by vessel.

**Licence.**
- Each header says CC BY-SA 2.1 Japan.
- The archive's licence page (updated 2025-02-27) grants CC BY 4.0 for the database. Our record,
  `models/atlas/bodyparts3d/LICENSE-AND-ATTRIBUTION.md`, already relies on that page for the committed
  release-4.0 meshes, which carry the same header.
- **The vessel meshes can be committed under CC BY 4.0 with the standard attribution.** They were not
  committed this round.

**Table, computed here.** The equivalent diameter d = 4V/A and length L = A²/(4πV) are exact for a capped
tube. Closed means no boundary edge and no non-manifold edge.

| File | Vessel | Pieces | Closed | V (cm³) | d_eq (mm) | L_eq (mm) | Measured lumen (mm) |
|---|---|---|---|---|---|---|---|
| FJ2268 | axillary artery | 1 | yes | 3.80 | 6.3 | 122 | — |
| FJ2271 | brachial artery | 1 | yes | 6.36 | 5.6 | 262 | 3.6–4.8 (+0.8 wall gives 4.4–5.6) |
| FJ2277 | deep brachial artery | 1 | yes | 0.65 | 3.2 | 81 | 2.05–2.86 |
| FJ2294 | radial artery | 1 | yes | 1.99 | 3.1 | 261 | 2.5–2.8 (+0.5 wall gives 3.0) |
| FJ2310 | ulnar artery | 1 | yes | 1.86 | 3.1 | 242 | 2.7 |
| FJ2275 | common interosseous artery | 1 | no | 0.08 | 2.4 | 18 | — |
| FJ2266 | anterior interosseous artery | 3 | no | 0.27 | 1.6 | 138 | 1.3–1.6 |
| FJ2269 | axillary vein | 2 | no | 4.49 | 6.2 | 149 | 10.4 (cadaver) |
| FJ2341 | "medial brachial vein" (one of the pair) | 7 | no | 4.97 | 5.3 | 227 | about 2.8 each (lead) |
| FJ2270 | basilic vein | 2 | no (6 edges) | 7.13 | 4.5 | 449 | 4.6–5.1 |
| FJ2272 | cephalic vein | 10 | no | 7.98 | 4.1 | 618 | 2.6–3.1 |
| FJ2287 | median cubital vein | 1 | yes | 0.70 | 3.4 | 77 | 4.4 |
| FJ2296 | radial vein (one) | 14 | no | 1.17 | 2.7 | 211 | — |
| FJ2312 | ulnar vein (one) | 1 | no | 1.59 | 3.0 | 219 | — |
| FJ2286 | median antebrachial vein | 3 | no | 1.09 | 2.4 | 244 | — |

Also present (64 in all):
- the collateral and recurrent arteries: radial collateral, middle collateral, superior and inferior ulnar
  collateral, anterior and posterior ulnar recurrent, radial recurrent and recurrent interosseous;
- the anterior circumflex humeral artery and vein, and two posterior circumflex humeral pieces;
- the dorsal carpal branches, the superficial and deep palmar arterial and venous arches, the palmar
  metacarpal and digital arteries and veins, and the dorsal venous network of the hand.

**Findings, computed here.**

- **Volume.** The arm's 64 meshes enclose 21.6 cm³ of arteries and 32.4 cm³ of veins.
  - By region (each file shared out by its vertices): hand 7.0, forearm 16.7, upper arm 16.6, axilla
    13.7 cm³.
  - Upper arm plus forearm is 33.3 cm³, 0.97 % of the model arm's 3,443 cm³.
  - That is 11–16 % of the arm's estimated blood volume (section 4.4). The rest is in the microcirculation
    of muscle, skin and fat.
- **Mesh quality.**
  - Only 14 of 64 meshes are closed. All the main arteries are.
  - The cephalic vein comes in 10 pieces and the radial vein in 14. The digital vessels are open.
  - The header volumes agree with the enclosed volume to 0.15 %, so the open meshes have only small gaps.
- **Sizes against measurement.** The arteries are drawn at outer diameter.
  - Radial and ulnar: d_eq 3.1 mm, matching a measured lumen of 2.5–2.8 mm plus two walls of 0.24–0.28 mm.
  - Brachial: tapers from 6.5 mm proximally to 4.2 mm distally (diameter by 20 mm slab, interior slabs). The
    young measurement is 5.5 mm proximally, and 3.6–4.8 mm lumen just above the bifurcation.
  - Basilic: 4.5 mm, matching ultrasound.
  - Cephalic: 4.1 mm against 2.6–3.1 mm measured, about 1.4 times too thick. It flares to 18 mm at its
    deltopectoral end, which is a modelling artefact.
- **Bifurcation level.** The brachial artery ends 31.3 mm below the epicondyle midpoint, against 35.2 ± 9.4 mm
  in cadavers (`haladaj2018`). The radial artery begins 3.9 mm above that point; the meshes overlap there
  rather than joining.
- **Missing structures:**
  - the posterior interosseous artery;
  - the second vena comitans of each pair (the brachial, radial and ulnar veins are single);
  - perforators, valves, lymphatics and nerves;
  - the profunda brachii veins.
- **Pose.** The atlas arm hangs in near-full extension. The vessels are drawn as smooth, almost straight
  tubes crossing the elbow 17.5 mm in front of the flexion axis (brachial artery 20 mm above the axis; 28.2 mm
  from the axis itself, computed here).

### 2.2 Other geometry sources

| Source | Vessels | Licence | Usable? |
|---|---|---|---|
| BodyParts3D 4.0 (above) | named arm vessels, both sides | CC BY 4.0 | **yes, after repair** (close, merge pieces, rescale the cephalic) |
| HRA blood vasculature reference organ (`browne2024hravasc`) | stops at the brachiocephalic and subclavian vessels | CC BY 4.0 | no (R10a) |
| ICRP 145 mesh phantoms (`icrp2020`) | large arteries and veins as two whole-body merged objects; "lymphatic nodes, arms" | no licence stated | cross-check only |
| IT'IS ViP (`itis-vip`) | named axillary, brachial, radial, ulnar arteries; basilic, cephalic, median cubital, brachial, radial, ulnar veins | proprietary | no |
| VOXEL-MAN upper limb (`hohne2008voxelman`) | arteries of the Visible Human Male | CC BY-NC-ND | visual check only |
| NLM Visible Human cryosections (`nlm-vhp-terms`) | vessels visible; one would have to trace them | NLM terms | tracing in-house (owner's decision) |
| VHP-Female CAD "Nelly" (`noetscher2021`) | "various arteries and veins" in the forearm | commercial | no |
| MULTIS CT and MRI arms (R9b) | vessels visible in 9 cadaver arms | CC BY 4.0 | a future segmentation source for measured courses (judgement) |

---

## 3. Mechanics

### 3.1 Arterial wall: constitutive law and parameters

**No arm artery has been fitted.**
- No biaxial or inflation test with a constitutive fit exists for the human brachial, radial, ulnar or
  axillary artery.
- `chamiotclerc1998` (abstract) inflated radial segments without fitting a model.

The nearest human muscular arteries are the femoropopliteal ones.

**GOH form with measured dispersion (`jadidi2021`, full).** "GOH" is HGO with fibre dispersion (fibres
spread about a mean direction).
- Ψ = c/2 (I₁ − 3) + Σᵢ₌₁,₂ k₁/(2k₂)[exp(k₂Eᵢ²) − 1], with Eᵢ = A(I₁ − 3) + B(I₄ᵢ − 1) + (1 − 3A − B)(λ_r² − 1),
  A = 2κ_op κ_ip and B = 2κ_op(1 − 2κ_ip).
- The fibres lie at ±α from the circumferential direction.
- α and the two dispersions κ_ip and κ_op were measured by SHG microscopy (a collagen-imaging method).
- Planar biaxial tests at 0.01/s; 14 donors aged 12–70 years, 43 % male.

| Donor | α (°) | κ_ip | κ_op | c (kPa) | k₁ (kPa) | k₂ |
|---|---|---|---|---|---|---|
| 25 y F, healthy | 49 | 0.12 | 0.39 | 15.28 | 11.59 | 3.54 |
| 26 y M, mild intimal thickening | 51 | 0.15 | 0.37 | 26.71 | 13.19 | 4.17 |
| 38 y F | 46 | 0.17 | 0.42 | 4.13 | 11.98 | 2.27 |
| 63 y F | 48 | 0.18 | 0.43 | 10.62 | 9.85 | 21.84 |
| 69 y M | 42 | 0.14 | 0.39 | 5.81 | 19.94 | 12.21 |

- κ_op rises with age: 0.37 + 0.0011 × age.
- The two-fibre fit has R² of 0.81–0.86. A four-fibre fit reaches 0.98.

**Four-fibre age groups (`kamenskiy2017`, full; femoropopliteal, 351 donors, 80 % male).**
- Form: C_gr/2 (I₁ − 3) plus an elastin family (axial), a smooth-muscle family (circumferential) and
  collagen at ±γ from axial. Each family is C₁/(4C₂)[exp(C₂(I₄ − 1)²) − 1].
- **The HGO-equivalent k₁ is C₁/2.**
- By age group:
  - 21–30 y: C_gr 16.8 kPa; collagen C₁ 3.80 kPa, C₂ 3.28, γ 50°.
  - 61–70 y: C_gr 7.8 kPa; collagen C₁ 5.24 kPa, C₂ 21.8, γ 47°.
- The other groups and the elastin and smooth-muscle terms are in the paper's Table 1. `jadidi2020` (full)
  gives the same for the superficial femoral and popliteal arteries separately.

**Layers and other arteries.**
- None of the muscular-artery fits separate intima, media and adventitia.
- Coronary layer ratios: adventitia 0.40, media 0.36, intima 0.27 (`holzapfel2005`, abstract).

**Pressure–diameter check against the arm (computed here, `r18b_arithmetic.py` section 4).**
- Method: a thin-walled tube of the 25-year-old set is inflated at axial stretch 1.2.
  - The wall-to-radius ratio is chosen so that mean pressure (12.4 kPa) gives the brachial's Laplace hoop
    stress, 62 kPa.
  - The distensibility is then d ln A/dP at that state.
- Result: 35 ×10⁻³/kPa at axial stretch 1.2, and 36 at 1.5. The circumferential stretch at mean pressure is
  1.49 at axial stretch 1.2.
- Against measurement:

  | Site | Measured distensibility (×10⁻³/kPa) | Source | Agreement |
  |---|---|---|---|
  | Young proximal brachial | 40.7 ± 2.2 | `bjarnegard2010`, abstract | matches |
  | Distal brachial | roughly 10–20, "hardly changed" with age | `bjarnegard2010`, abstract | 2–3 times too soft |
  | Radial (from `laurent1994`'s compliance at 100 mmHg over its lumen area) | 4.2 | `laurent1994` | 8 times too soft |

- Matching the distal brachial (15 ×10⁻³/kPa) with k₁ kept needs **k₂ ≈ 17.7**, which lies within the
  55–70 y femoral range.
- Matching the radial needs k₂ ≈ 340, far outside any fitted value.
- Why: at a fixed stress the exponential's tangent stiffness is set by k₂, while k₁ only moves the stretch.
- **Interpretation (judgement).** The radial artery's in-vivo stiffness (incremental modulus 3.3 ± 1.6 MPa,
  `weber1996`; computed here from 2.5 × 10⁴ mmHg) comes from smooth-muscle tone and from tethering by the
  surrounding tissue, not from the passive wall.
  - Bank 1996 (abstract) found the brachial's incremental modulus spans 0.38 MPa relaxed to 5.78 MPa
    contracted (computed here from dyn/cm²).
  - So a passive femoral law should be calibrated on the relaxed (nitroglycerin) state. Tone should be added
    as an active circumferential stress if vessel calibre is an output.

**Residual stress, prestretch and activity.**

| Quantity | Value | Source |
|---|---|---|
| Axial in-situ prestretch (femoropopliteal) | 1.53 at 11–20 y → 1.10 at 71–80 y; λ_z = 1.592 − 0.00675 × age | `kamenskiy2017`, full |
| Same, superficial femoral | 1.56 ± 0.04 → 1.14 ± 0.07 | `jadidi2020`, full |
| Subclavian (inversion stretch) | median 1.05 (14 donors, 63 ± 19 y) | `sommer2018`, abstract |
| Coronary; external iliac | 1.044 ± 0.06; 1.07 ± 0.09 | `holzapfel2005`, `schulzebauer2003`, abstract |
| Circumferential opening angle (muscular) | 96–193° | `kamenskiy2017`, `jadidi2020` |
| Smooth-muscle relaxation (nitroglycerin) | brachial +6 % (4.46 → 4.73 mm, n = 16) | `tomiyama2015`, abstract |
| Flow-mediated dilation, 50th percentile | F 8.33 % at 20 y → 4.55 % at 80 y; M 6.83 % → 4.66 % | `holder2021`, full |

**Arm-artery prestretch: no data.**
- Arteries that cross a flexing joint (popliteal) carry high axial prestretch when young.
- The brachial artery crosses the elbow, so a value near the popliteal's is the best-informed guess
  **(judgement)**. It is unmeasured.

**Failure.**
- Femoropopliteal damage onset: circumferential stretch 1.49 ± 0.11 at 239 ± 79 kPa (age ≤ 50) and
  1.26 ± 0.09 at 104 ± 59 kPa (age > 50), equibiaxial (`anttila2019`, full, n = 104). This is not rupture.
- Coronary adventitia ultimate stress: about 1.4 MPa (`holzapfel2005`, abstract).
- Arm arteries: none.

**Viscoelasticity.**
- Femoropopliteal fractional-derivative orders 0.02–0.08 (`zhang2024`, full).
- In-vivo carotid Kelvin relaxation time 0.124 ± 0.080 s (`valdezjasso2011`, full). This is an elastic
  artery, so it is a lead only.
- The loss tangent of a human muscular artery: not found.

### 3.2 Venous wall

**Basilic vein (`petrova2025`, full, CC BY 4.0).**
- The only constitutive study of an arm vein: 5 autopsy donors, 74.2 ± 12 y, 2 F / 3 M. Uniaxial strips.
- Law: neo-Hookean plus four exponential families (circumferential, axial, ±β).
- The individual fits are poorly identified: many terms sit at the 1 kPa bound, and k₂ is in the hundreds.
- Moduli:

  | | Axial | Circumferential |
  |---|---|---|
  | Initial | 1.63 ± 2.19 MPa | 2.13 ± 3.10 MPa |
  | At about 100 kPa | 7.50 ± 4.60 MPa | 9.27 ± 5.35 MPa |

- It is not different from the great saphenous vein.

**Saphenous-vein proxies.**
- Very compliant up to about 2.5 kPa, then stiff; axial stretch about 1.0; opening angle about 40°
  (`vesely2015`, abstract).
- Strength: circumferential 2.61 ± 0.67 MPa at stretch 1.55; axial 5.38 ± 0.6 MPa at 1.32 (`hamedani2012`,
  full, n = 5).

**In vivo, arm.**

| Measure | Value | Source |
|---|---|---|
| Diameter increase, 30 → 180 mmHg | cephalic 29 %; brachial vein 23 % | `kolegard2011`, abstract, n = 8 |
| Compliance and distensibility from supine to standing (+23 mmHg) | cephalic 5.6 ×10⁻⁴ cm²/mmHg and 57.5 %/100 mmHg; basilic 17.4 ×10⁻⁴ cm²/mmHg and 54.0 %/100 mmHg | `cappelletti2022`, full |
| Forearm venous compliance (plethysmography, 20 mmHg) | 0.083–0.111 ml/dl/mmHg in men; 0.076 in women | `kawano2010` abstract; `oue2019` full |
| Venous capacity | 4.54 ± 1.23 ml/100 ml | `todo1986`, abstract |

**Collapse.**
- Hand veins empty with 5–15 cm of elevation (`shykoff2001`, abstract).
- Collapse height tracks central venous pressure (`vogel2020`, abstract).
- No human arm-vein tube law (the curve of cross-section against transmural pressure through collapse) was
  found.
- **Vein wall thickness of the cephalic and basilic veins: not found.**

### 3.3 Blood pressure as a load (computed here unless cited)

**Pressures.**

| Quantity | Value | Source |
|---|---|---|
| Brachial pressure | 120/80 nominal; mean 12.4 kPa, pulse 5.3 kPa | judgement; spread in `guala2019`, `mceniery2008` (abstract) |
| Brachial systolic above aortic, over 80 y | 11 ± 4 mmHg (M), 8 ± 3 mmHg (F) | `mceniery2008`, abstract |
| Hydrostatic gradient | 0.77 mmHg per cm (blood 1.0506 g/ml, `trudnowski1974`) | — |
| A hand 50 cm below the heart | +39 mmHg on both arteries and veins | — |
| Arm hanging instead of supported horizontal (seated) | cuff pressure +8/+7 mmHg | `mourad2003`, abstract |
| Antecubital venous pressure, arm at heart level | 11.3 ± 1.9 mmHg supine; 4.6 ± 1.3 mmHg in head-up tilt | `shoemaker1999`, abstract |
| Capillary pressure (nail fold, heart level) | 16.1 ± 2.3 mmHg (`mahy1995`); mean 32 mmHg (`levick1978`) | both abstract |
| Skin interstitial pressure | −3.1 mmHg (micropuncture); 0.0 mmHg (wick) | `wiig1983`, abstract |
| Intramuscular pressure | rises linearly with force; up to 570 mmHg (vastus medialis, `sejersted1984`); biceps intermittent static 29.5 mmHg at 10 % MVC and 42 mmHg at 20 %; dynamic 2.3 and 10.9 mmHg (`vedsted2006`); flow stops at 50–64 % MVC (`sadamoto1983`) | all abstract |

**Wall stress.** Laplace hoop stress σ = P·r/h at mean pressure:
- brachial (lumen 4.0 mm, wall 0.40 mm): 62 kPa;
- radial (2.5 mm, 0.24 mm): 65 kPa.

**Pulsatile strain.** For a 40 mmHg pulse:

| Vessel | Area strain | Diameter strain |
|---|---|---|
| Young proximal brachial | 22 % | 10 % |
| Elderly proximal brachial | 5.4 % | 2.7 % |
| Radial | 2.2 % | 1.1 % |

**Load on the surroundings.**
- **Straight tube.** It puts no net force on its surroundings: the wall carries the pressure.
- **Bent tube.** It pushes on the inside of the bend with 2PA sin(φ/2):
  - brachial lumen 12.6 mm²: P·A = 0.16 N;
  - a 90° bend: 0.22 N;
  - a 145° bend: 0.30 N.
- **Momentum flux.** The momentum flux of the flow, about 0.13 mN, is negligible.
- **Pulsatile part.** About 0.09 N at 1–2 Hz.
- **Comparison.** These are 10⁻³ of the elbow muscles' forces and about a fifth of the femoropopliteal
  artery's own axial force (0.7–1.5 N, `kamenskiy2017`).

**Interpretation (judgement).**
- Blood pressure need not be applied as a load on the muscles or bones.
- It must be included in the vessel's own law (as a follower pressure on the lumen) if vessel calibre,
  kinking or wall stress is an output.
- The arterial pulse is a 1–2 Hz displacement of 0.04–0.4 mm at the wall. It is a source of tissue
  microvibration (`gallasch1997`, abstract: the ballistic recoil of the whole body drives the forearm's 7–13 Hz
  microvibration). It is far below the simulation's tissue strains.

---

## 4. Does it matter mechanically?

### 4.1 Arteries and veins in arm movements

- **Joint moments: no (judgement).**
  - At mid-arm the whole neurovascular bundle is about 1 % of the cross-section (R10a, R14f).
  - The arteries' bending stiffness and tension are tiny next to muscle and tendon forces.
  - At bends, pressure produces under 0.3 N.
- **Elbow flexion: yes, for the vessels themselves.**
  - The atlas chord from 50 mm above to 50 mm below the elbow axis (computed here, `r18b_bp3d_vessels.py`):

    | Path | 0° | 90° | 145° | Change 0 → 145° | dL/dθ at full extension |
    |---|---|---|---|---|---|
    | Brachial → ulnar artery | 102.0 mm | 56.6 mm | 11.9 mm | −88 % | −11.1 mm/rad |
    | Brachial → radial artery | 110.4 mm | 53.2 mm | 24.6 mm | −78 % | −19.7 mm/rad |
    | Medial brachial vein → ulnar vein | — | — | — | −89 % | — |
    | Cephalic vein | — | — | — | −71 % | −28.4 mm/rad |
    | Basilic vein (medial, near the axis) | — | — | — | −55 % | +2.5 mm/rad |

  - The rigid rotation ignores soft-tissue contact, so the 145° values are lower bounds on the real path.
  - An axially prestretched tube can give up L(1 − 1/λ_z) before its tension vanishes: 9 mm at λ_z 1.1,
    17 mm at 1.2 and 34 mm at 1.5. By 90° the chord has already shortened by 45 mm.
  - So from mid-flexion on, the anterior vessels must go slack and fold or loop in the cubital fossa
    **(computed here; the folding is the judgement)**. This is what "brachial artery kinking at full
    flexion" means mechanically.
- **Kinking: no healthy-adult measurement.**
  - Cadaver fluoroscopy shows the brachial and ulnar arteries move away from the coronoid as the elbow flexes
    (`enad2015`, abstract, 10 elbows).
  - The radial pulse is lost at lower flexion in children after supracondylar fracture (`mapes1998`,
    abstract).
  - Tortuosity, flow loss or kinking of the brachial artery at full flexion in healthy adults: **not found**.
  - The femoropopliteal analogue is `desyatova2017` (partial read). It models the artery's compression and
    bending under knee flexion with the age-specific law above and could serve as a method template.
- **Shoulder elevation: yes, for flow.**
  - In healthy people, arm hyperabduction narrows or occludes the axillary or subclavian artery often:
    - positive vascular response 57 % of 200 arms (`rayan1995`);
    - arterial obstruction 60 % of 130 normals (`gergoudis1980`);
    - axillary diameter reduced by more than 50 % in 13 % of 31 subjects at extreme abduction, linked to
      forward glide of the humeral head (`stapleton2008pts`, `stapleton2008ajsm`).
  - All abstract.
  - This is a contact problem between the vessel, the clavicle, the first rib, pectoralis minor and the
    humeral head. It does not affect the arm's mechanics.
- **Muscle contraction: yes, for veins and flow.**
  - Intramuscular pressure exceeds venous pressure (about 10 mmHg) at a few percent of MVC, and diastolic
    pressure (80 mmHg) at about 50–64 % MVC.
  - So contraction empties the intramuscular veins first and stops arterial inflow later (`sadamoto1983`).
  - The volume that leaves is the muscle's blood volume, about 3.5 ml/100 g (`laine1998`, thigh, abstract).
  - That is a 3 % volume change of the muscle. It is the reason R14f made the neurovascular channel
    compressible.

### 4.2 Diameter changes with posture, flexion and contraction

| Change | Effect | Source |
|---|---|---|
| Arm raised above the heart | hand veins empty at 5–15 cm; 44–46 % of limb blood leaves within 5–60 s | `shykoff2001`, `blond2002` (abstract) |
| Arm hanging versus horizontal | arm volume +2.5–3.4 % | `peleg2017`, abstract |
| Standing versus supine (+23 mmHg hydrostatic) | cephalic area 5.5 → 7.8 mm²; basilic 16.9 → 21.5 mm² | `cappelletti2022`, full |
| Proximal tourniquet | basilic area +44 %, cephalic +37 % (with electrical stimulation) | `vanloon2021`, abstract |
| Arm at heart level versus 45° dependent | no significant change in basilic area | `obrien2023`, abstract |
| Elbow flexion | anterior chord −45 % by 90° (atlas, computed here); slack and folding; the bicipital aponeurosis can compress a vein in extension (`newton2022`) | — |
| Shoulder hyperabduction | axillary artery narrowed by more than 50 % in 13 % of people | `stapleton2008pts` |
| Sustained grip at 60 % MVC | forearm volume +3.03 ± 0.65 ml/100 ml, half of it outside the vessels | `schnizer1979`, abstract |
| External chamber pressure up to 180 mmHg | brachial artery unchanged until about 200 mmHg distending pressure, then +32 %; veins dilate, most at the valves | `eiken2001`, abstract |
| Arterial pulse | brachial diameter +2.7–10 %; radial +1.1 % | computed here |

### 4.3 Which tissues can be simpler

| Tissue | Representation | Justification |
|---|---|---|
| Lymphatics | **omit** (fold into the subcutaneous fat and the filler) | 0.3 mm collectors; no mechanical role |
| Hand and digital vessels; small branches (under 2 mm) | **omit** | under 7 cm³ in all; part of the hand body |
| Superficial veins (cephalic, basilic, median cubital, median antebrachial) | **part of the subcutaneous fat**, optionally a compressible inclusion | they are bound to the fat; tied to the deep veins every few centimetres; no load path |
| Deep venae comitantes | inside the **compressible neurovascular channel** (R14f row 9) | they empty at about 1 kPa outside pressure; their volume is the channel's compressibility |
| Brachial, radial and ulnar arteries | **rod or tube with contact**, only if vessel loads, calibre or kinking are outputs; otherwise inside the channel | pressurised (stiff against squeezing, E_p about 50 kPa brachial, 479 kPa radial, computed here from 2/DC) but slack in length beyond mid-flexion |

### 4.4 Perfusion: weight and mechanics

**Blood volume** (computed here from cited fractions).
- Forearm blood is 6.2 ml/100 ml (`gizdulich1988`, 9 men) to 8.54 ± 2.04 ml/100 ml (`todo1986`, 22
  subjects), both abstract.
- On the model arm's 3,443 cm³ (shoulder level to wrist, no hand; `models/arm/volume`), that is **213–294 ml**,
  or **224–309 g** at 1.0506 g/ml.
- Applying a forearm fraction to the whole arm is an assumption.
- Skeletal muscle alone holds 3.5 ± 0.2 ml/100 g (`laine1998`, thigh, PET, abstract). A split by tissue (skin,
  fat, bone) in the arm: **not found**.

**Weight shifts.**

| Event | Mass moved | Share |
|---|---|---|
| Raising the arm (45 % drained, `blond2000`, `blond2002`) | 101–139 g | 2.9–4.0 % of a 3.46 kg arm (70 kg man, `deleva1996` via a secondary table) |
| Grip at 60 % MVC (`schnizer1979`) | +34 g in the forearm | 3.0 % of the forearm's mass; elbow gravity torque +0.037 N·m on 2.63 N·m, i.e. 1.4 % |
| Exercise | muscle cross-section +5–10 % (thigh, `ploutzsnyder1995`, abstract); finger-flexor T2 +19 % (`saab2000`, abstract) | — |
| Posture alone (24 h of head-down tilt) | neck muscle area +19 %, calf −14 % | `conley1996`, abstract |

- **Timing:**
  - drainage on raising the arm: under 5 s;
  - refilling on lowering it: tens of seconds to minutes;
  - recovery from exercise swelling: 15–45 min.
- **Interpretation (judgement).** Mass changes of 2–4 % are below the spread of segment-mass estimates between
  subjects (de Leva against Dempster differ by more). They matter only when posture is held for seconds or
  longer, or after exercise.

**Mechanics.**
- Raising intramuscular pressure with a thigh cuff raises the resting shear modulus:
  - tibialis anterior from 15.8 to 21.9 kPa, +38 % at a cuff pressure of 120 mmHg (`sadeghi2019`, abstract,
    19 people; correlation with intramuscular pressure ρ = 0.99);
  - MyotonPRO stiffness of rectus femoris +47–50 % at 80 % of occlusion pressure, back to baseline 30 s after
    release (`jarosz2023`, full, 14 men).
- In isolated frog muscle, passive tension rises with fluid volume: a 5 % volume rise gives more than 10 %
  more force (`sleboda2019`, abstract).
- In a pig compartment model, stiffness tracked compartment pressure, not perfusion pressure (`kang2021`,
  full).
- Biceps shear modulus is +53 ± 48 % straight after curls, but the cause is unproven (`pournot2016`, full).
- **Interpretation (judgement).** Perfusion changes stiffness through fluid volume and pressure inside the
  fascia, not through the vessels as solids.
  - The physical route in our framework is the compartment's fluid content: R14g2's compartment pressure plus
    a slow volume state.
  - It changes resting stiffness by tens of percent only under venous congestion or after exercise. Neither
    occurs in a single simulated curl.

---

## 5. Validation targets

| Target | Value | Source |
|---|---|---|
| Brachial bifurcation level | 35.2 ± 9.4 mm below the intercondylar line | `haladaj2018`, full |
| Posterior interosseous artery emergence | 6.6 ± 1.0 cm below the lateral epicondyle | `ai2025`, full |
| Artery diameters (lumen) | brachial 3.6 ± 0.6, radial 2.8 ± 0.6, ulnar 2.7 ± 0.5 mm | `zhang2025`, full |
| Brachial pressure–area | distensibility 40.7 → 10.1 ×10⁻³/kPa (young → old, proximal); area 8.1 → 10.2 mm² over a pulse | `bjarnegard2010` abstract; `cappelletti2022` full |
| Radial pressure–diameter | incremental modulus 3.3 ± 1.6 MPa at 100 mmHg; compliance 2.10 ± 1.55 ×10⁻⁸ m²/kPa | `weber1996`, `laurent1994` (abstract) |
| Vein distension | cephalic +29 %, brachial vein +23 % from 30 to 180 mmHg | `kolegard2011`, abstract |
| Venous compliance of the forearm | 0.076–0.111 ml/dl/mmHg | `oue2019`, full |
| Elbow flexion | arteries move away from the coronoid with flexion (values in the full text) | `enad2015`, abstract |
| Arm elevation | 44–46 % blood volume drained in 5–60 s | `blond2002`, abstract |
| Axillary artery in abduction | more than 50 % narrowing in 13 % of subjects at extreme abduction | `stapleton2008pts`, abstract |
| Grip hyperaemia | forearm +3.03 ml/100 ml | `schnizer1979`, abstract |
| Muscle stiffness against pressure inside the muscle | +34–38 % shear modulus at a cuff pressure of 120 mmHg | `sadeghi2019`, abstract |

---

## 6. Proposed representation and build steps

1. **Geometry (now; no simulation needed).**
   - Commit the repaired BodyParts3D vessels for the brachial, radial, ulnar, deep brachial, axillary
     artery and vein, basilic, cephalic, median cubital and the medial brachial vein (CC BY 4.0, attributed).
   - Repair them:
     - close the holes;
     - merge the cephalic's 10 pieces and the radial vein's 14;
     - trim the overlaps at the brachial bifurcation;
     - rescale the cephalic to 2.6–3.1 mm and the brachial lumen to `holder2021` by sex and age;
     - add a mirrored second vena comitans at the measured spacing (unknown: a judgement until measured).
   - Use them to place R14f's neurovascular channels in `models/arm/volume`, instead of a channel built from
     area budgets.
2. **Channel law (now).**
   - Keep R14f row 9: a compressible soft solid.
   - Calibrate its bulk response so that the venous share of its area (about 50–70 %) empties between 0 and
     1–2 kPa of outside pressure. Check it against the forearm's venous compliance of about 0.1 ml/dl/mmHg
     **(derived)**.
3. **Arteries as rods (when vessel outputs are wanted).**
   - A Cosserat or beam rod along the atlas centreline, with:
     - a calibrated GOH wall: the `jadidi2021` young set with k₂ raised toward 17.7 distally;
     - an axial prestretch of 1.2–1.5 **(judgement; unmeasured)**;
     - a follower lumen pressure from section 3.3;
     - ties to bone and septa at the branch points (the collateral and recurrent arteries, the posterior
       interosseous crossing);
     - frictionless sliding in between, within the channel;
     - self-contact and contact with the channel walls, so that it can buckle in flexion.
   - Output: the bend radius at the elbow, axial force and calibre at 0–145°.
4. **Tone (optional).** An active circumferential stress, from relaxed (nitroglycerin, +6 % diameter) to
   contracted (incremental modulus 0.4 → 5.8 MPa), set per state.
5. **Perfusion state (optional, slow).**
   - A per-region blood-volume variable: the upper arm, the forearm and each muscle.
   - Driven by height relative to the heart (0.77 mmHg/cm, tube-law emptying) and by intramuscular pressure
     (emptying with force).
   - It sets segment mass (±4 %) and adds a fluid-volume pressure inside the fascia (R14g2).
   - **Leave it off in single movements (judgement).**

---

## 7. Proposed book sections, labs and Lean statements

### 7.1 Book sections

| Title | Principle taught | Prerequisites already in the book |
|---|---|---|
| **Tubes under pressure** | The Laplace law σ = Pr/h; why a straight pressurised tube pushes nothing but a bent one does (2PA sin(φ/2)); the pulse as a strain | stress and the near-incompressibility chapter |
| **Fibres that stiffen: arteries** | The HGO and GOH energies; dispersion; why at a fixed stress k₂, not k₁, sets the tangent stiffness; tone as an active stress | fibre-reinforced hyperelasticity (muscle chapter) |
| **Slack across a hinge** | A prestretched tube crossing a joint gives up L(1 − 1/λ) before buckling; the anterior vessels fold in flexion | moment arms; contact |
| **Veins and collapse** | Tube laws; why veins break the near-incompressibility assumption; the hydrostatic column, 0.77 mmHg/cm | R14f's "Soft, stiff and compressible inclusions" |
| **Blood as moving mass** | How much the arm's mass changes with posture and exercise, and why a curl can ignore it | segment inertia |

### 7.2 Labs

| Lab | What the reader does | What it shows | Size (WASM) |
|---|---|---|---|
| **inflate-an-artery** | Inflates a thin-walled GOH tube; changes k₁, k₂, α and the axial stretch | The distensibility at mean pressure; why the femoral set fits the young proximal brachial but not the radial; tone shifting the curve | 1-D root find, instant |
| **fold-at-the-elbow** | Flexes the elbow with the atlas centreline of the brachial–ulnar artery as a prestretched rod | Tension vanishes before 90° (the slack bound against the atlas chord), then the rod buckles; prestretch moves the onset | rod of about 200 nodes, implicit; seconds |
| **raise-the-hand** | Moves a hand above and below the heart | Venous pressure, vein emptying and arm mass change (±4 %) | algebraic, instant |
| **squeeze-a-vein** (R14f) | Already proposed | — | — |

### 7.3 Lean statements

- **Can be proved.**
  - The Laplace law for a thin cylinder from force balance.
  - The bend resultant 2PA sin(φ/2) from integrating pressure over a toroidal segment, in the straight-pipe
    limit.
  - The slack bound L(1 − 1/λ).
  - For the GOH energy with Eᵢ ≤ 0 excluded: Ψ ≥ 0, and Ψ is convex in I₄ for k₂ > 0.
  - The hydrostatic relation ΔP = ρgh.
- **Must be tested instead.**
  - The distensibility values.
  - The atlas chords.
  - The rod-buckling angle.
  - Everything that depends on the data or the solver.

---

## 8. Proposed measurement rows (`reference/measurements/` format)

```csv
quantity,group,value,unit,spread,spread_type,n,condition,locator,read_depth,note,source_id
"radial artery origin below intercondylar line","cadaver limbs",35.2,mm,9.4,SD,120,"formalin; 65 M 55 F; ages not given","Results",full,"M 39.1 +/- 8.4; F 31.3 +/- 8.9; range 19.8-52.9",haladaj2018
"high origin of radial artery, prevalence","cadaver limbs",9.2,%,,,120,"formalin","Results",full,"axillary 1.67 %, brachial 7.5 %",haladaj2018
"brachial artery lumen 1 cm above bifurcation","healthy adults",3.6,mm,0.6,SD,304,"146 M 158 F; 41.7 +/- 11.3 y; supine B-mode","Table",full,"flow 74.9 +/- 22.5 mL/min",zhang2025
"radial artery lumen 2 cm above wrist","healthy adults",2.8,mm,0.6,SD,304,"as above","Table",full,"flow 36.8 +/- 13.5 mL/min",zhang2025
"ulnar artery lumen 2 cm above wrist","healthy adults",2.7,mm,0.5,SD,304,"as above","Table",full,"flow 35.7 +/- 12.6 mL/min",zhang2025
"brachial lumen 50th percentile, male 20 y","healthy adults",3.80,mm,,,1403,"FMD reference cohort","equation",full,"male 80 y 4.84; female 20 y 3.22, 80 y 3.37",holder2021
"posterior interosseous artery emergence below lateral epicondyle","cadaver forearms",6.6,cm,1.0,SD,30,"15 fresh Vietnamese cadavers","Results",full,"origin diameter 1.4 +/- 0.2 mm",ai2025
"cephalic vein CSA, supine","healthy adults",5.5,mm2,,median?,30,"13 M 17 F; 39 +/- 9 y; B-mode","Results",full,"standing 7.8 mm2; distensibility 57.5 %/100 mmHg",cappelletti2022
"basilic vein CSA, supine","healthy adults",16.9,mm2,,median?,30,"as above","Results",full,"standing 21.5; distensibility 54.0 %/100 mmHg",cappelletti2022
"basilic vein initial modulus, circumferential","autopsy veins",2.13,MPa,3.10,SD,5,"74.2 +/- 12 y; 2 F 3 M; uniaxial","Table",full,"E at about 100 kPa 9.27 +/- 5.35 MPa",petrova2025
"SFA GOH k2, 25 y F","femoral artery",3.54,1,,,1,"planar biaxial 0.01/s; SHG dispersion","Table 2",full,"c 15.28 kPa, k1 11.59 kPa, alpha 49 deg from circ, kip 0.12, kop 0.39",jadidi2021
"FPA axial in situ prestretch vs age","femoropopliteal",1.592,1,,,322,"regression lambda_z = -0.006749 age + 1.592","Results",full,"1.53 at 11-20 y to 1.10 at 71-80 y",kamenskiy2017
"forearm blood volume","forearm",8.54,ml/100 ml,2.04,SD,22,"99mTc red cells","Abstract",abstract,"venous capacity 4.54 +/- 1.23",todo1986
"limb blood volume drained by 5 s elevation","upper limb",44,%,,median,10,"healthy young men; labelled red cells","Abstract",abstract,"30 s 46 %; Esmarch 69 %",blond2002
"forearm volume increase after 30 s grip at 60 % MVC","forearm",3.03,ml/100 ml,0.65,SD?,,"","Abstract",abstract,"about half extravascular at 2 min",schnizer1979
"rectus femoris dynamic stiffness at 80 % AOP cuff, 4 min","thigh muscle",418.6,N/m,63.9,SD,14,"trained men 18-40 y; MyotonPRO; rest 278.3 +/- 15.7","Table",full,"back to 280.1 at 30 s after release",jarosz2023
"atlas brachial artery end below epicondyle midpoint","BodyParts3D 4.0",31.3,mm,,,1,"FJ2271 vs landmarks.json; computed here","r18b_bp3d_vessels.py",full,"TARO-based hand-modelled atlas",bodyparts3d-2009
```

---

## Sources

Existing registry ids: `bodyparts3d-2009`, `bodyparts3d-licence`, `nagaoka2002`, `maruhashi2017`,
`mukai2020`, `mahler2011`, `vandepol2016`, `kim2015radial`, `konschake2017`, `fisse2021`, `pain2002`,
`browne2024hravasc`, `itis-vip`, `icrp2020`, `hohne2008voxelman`, `nlm-vhp-terms`, `noetscher2021`.
R14f proposed (not yet registered): `bjarnegard2010`, `bjarnegard2003`, `bank1999`, `park2010arterial`,
`dilley2003`, `granoff2022`.

| Proposed id | Citation | DOI / URL | Licence | Read |
|---|---|---|---|---|
| haladaj2018 | Haładaj R, Wysiadecki G, Dudkiewicz Z, Polguj M, Topol M (2018). The high origin of the radial artery (brachioradial artery): its anatomical variations, clinical significance, and contribution to the blood supply of the hand. BioMed Res Int 2018:1520929 | PMC6016218 | CC BY | full |
| rodrigueznieden2001 | Rodríguez-Niedenführ M et al. (2001). Variations of the arterial pattern in the upper limb revisited. J Anat 199:547–566 | 10.1046/j.1469-7580.2001.19950547.x | publisher | abstract |
| abdu2025 | Abdu SM, Muhaba ES, Assefa EM (2025). Anatomical variations of the brachial artery: systematic review and meta-analysis. FASEB J 39:e71268 | 10.1096/fj.202502920 | — | abstract |
| avadanei2026 | Avadanei AN et al. (2026). Prevalence of limb arterial variations (meta-analysis). Diagnostics 16:2163 | 10.3390/diagnostics16142163 | CC BY | abstract |
| solewski2021 | Solewski B et al. (2021). The persistent median artery: meta-analysis of 10,394 subjects. Clin Anat 34:1173 | 10.1002/ca.23770 | — | abstract |
| przybycien2022 | Przybycień W et al. (2022). The deep brachial artery: a meta-analysis. Clin Anat 35:838 | 10.1002/ca.23853 | — | abstract |
| przybycien2025 | Przybycień W et al. (2026). A cadaveric morphometric analysis of the deep brachial artery. Folia Morphol 85 | 10.5603/fm.105743 | — | abstract |
| li2015 | Li MX et al. (2015). Applied anatomical study of the vascularized ulnar nerve. Neural Regen Res 10:141 | 10.4103/1673-5374.150723 | CC BY-NC-SA 3.0 | full (table image not read) |
| zhang2025 | Zhang R et al. (2025). Clinical study on basal blood perfusion in the major arteries of the limbs. Front Med 12:1597404 | 10.3389/fmed.2025.1597404 | CC BY | full |
| kiray2013 | Kiray A et al. (2013). Anatomical evaluation of the superficial veins of the upper extremity as graft donor source. Acta Orthop Traumatol Turc 47:405 | 10.3944/AOTT.2013.3194 | journal OA | full |
| kong2022 | Kong N et al. (2022). The transulnar approach: anatomy of the ulnar artery using angiography. J Invasive Cardiol 34:E164 | 10.25270/jic/21.00177 | — | abstract |
| kodaira2026 | Kodaira S et al. (2026). Anterior interosseous artery as a recipient vessel. Microsurgery 46:e70221 | 10.1002/micr.70221 | — | abstract |
| ai2025 | Ai VH et al. (2025). Anatomy of the posterior interosseous artery flap in adult Vietnamese cadavers. Med Arch 79:262 | 10.5455/medarh.2025.79.262-266 | CC BY-NC 4.0 | full |
| yammine2017 | Yammine K, Erić M (2017). Patterns of the superficial veins of the cubital fossa: a meta-analysis. Phlebology 32:403 | 10.1177/0268355516655670 | — | abstract |
| ibis2026 | İbiş EC et al. (2026). The axillary vein and its tributaries. Surg Radiol Anat 48:262 | 10.1007/s00276-026-04026-2 | — | abstract |
| newton2022 | Newton E, Iwanaga J, Dumont AS, Tubbs RS (2022). Median cubital vein traveling deep to the bicipital aponeurosis. Cureus 14:e25105 | 10.7759/cureus.25105 | CC BY | full |
| araujo2009 | Araujo L, Van Canneyt K, Bode A, Planken RN, Segers P, Verdonck P (2009). Ultrasound mapping of the superficial veins in healthy subjects. Artery Res 3:168 (P9.07) | 10.1016/j.artres.2009.10.127 | — | conf-abs |
| vanloon2021 | van Loon FH et al. (2021). Dilatory effect of three strategies on peripheral veins. Minerva Anestesiol 87:864 | 10.23736/S0375-9393.21.15291-5 | — | abstract |
| obrien2023 | O'Brien K et al. (2023). Augmentation of peripheral venous diameter. Am J Emerg Med 73:75 | 10.1016/j.ajem.2023.08.027 | — | abstract |
| granoff2023 | Granoff MD et al. (2023). Variable anatomy of the lateral upper arm lymphatic channel. Plast Reconstr Surg 152:422 | 10.1097/PRS.0000000000010245 | — | abstract |
| suami2007 | Suami H, Taylor GI, Pan WR (2007). The lymphatic territories of the upper limb. Plast Reconstr Surg 119:1813 | 10.1097/01.prs.0000246516.64780.61 | — | abstract |
| ma2019 | Ma CX et al. (2019). Deep lymphatic anatomy of the upper limb. Ann Anat 223:32 | 10.1016/j.aanat.2019.01.005 | — | abstract |
| hayashi2019 | Hayashi A et al. (2019). Ultra high-frequency 70 MHz ultrasonography of lymphatic vessels. PRS Global Open 7:e2086 | 10.1097/GOX.0000000000002086 | CC BY-NC-ND | full |
| modi2007 | Modi S et al. (2007). Human lymphatic pumping measured in healthy and lymphoedematous arms. J Physiol 583:271 | 10.1113/jphysiol.2007.130401 | — | abstract |
| kelly2020 | Kelly B et al. (2020). Function of upper extremity human lymphatics assessed by NIRF imaging. Lymphat Res Biol 18:226 | 10.1089/lrb.2019.0041 | — | abstract |
| athanasiou2017 | Athanasiou D et al. (2017). The passive biomechanics of human pelvic collecting lymphatic vessels. PLoS One 12:e0183222 | 10.1371/journal.pone.0183222 | CC BY 4.0 | full |
| thompson1983 | Thompson GE, Rorie DK (1983). Functional anatomy of the brachial plexus sheaths. Anesthesiology 59:117 | 10.1097/00000542-198308000-00009 | — | abstract |
| partridge1987 | Partridge BL, Katz J, Benirschke K (1987). Functional anatomy of the brachial plexus sheath. Anesthesiology 66:743 | 10.1097/00000542-198706000-00006 | — | abstract |
| franco2008 | Franco CD et al. (2008). Gross anatomy of the brachial plexus sheath in human cadavers. Reg Anesth Pain Med 33:64 | 10.1016/j.rapm.2007.09.003 | — | abstract |
| sommer2018 | Sommer G et al. (2018). Mechanical response of human subclavian and iliac arteries to extension, inflation and torsion. Acta Biomater 75:235 | 10.1016/j.actbio.2018.05.043 | — | abstract |
| enad2015 | Enad JG, Douglas TJ, Ruland RT (2015). Proximity of arteries to the anterior ulna with changing flexion. Orthopedics 38:e253 | 10.3928/01477447-20150402-51 | — | abstract |
| mapes1998 | Mapes RC, Hennrikus WL (1998). The effect of elbow position on the radial pulse measured by Doppler. J Pediatr Orthop 18:441 | 10.1097/00004694-199807000-00006 | — | abstract |
| gergoudis1980 | Gergoudis R, Barnes RW (1980). Thoracic outlet arterial compression: prevalence in normal persons. Angiology 31:538 | 10.1177/000331978003100805 | — | abstract |
| rayan1995 | Rayan GM, Jensen C (1995). Thoracic outlet syndrome: provocative examination maneuvers in a typical population. J Shoulder Elbow Surg 4:113 | 10.1016/s1058-2746(05)80064-3 | — | abstract |
| stapleton2008pts | Stapleton C, Herrington L, George K (2008). Sonographic evaluation of the axillary artery during simulated overhead throwing positions. Phys Ther Sport 9:126 | 10.1016/j.ptsp.2008.06.009 | — | abstract |
| stapleton2008ajsm | Stapleton CH, Herrington L, George K (2008). Anterior translation at the glenohumeral joint: a cause of axillary artery compression? Am J Sports Med 36:539 | 10.1177/0363546507309314 | — | abstract |
| eiken2001 | Eiken O, Kölegård R (2001). Arm pain and distension of arteries and veins. Aviat Space Environ Med 72:427 | PMID 11346007 | — | abstract |
| shoemaker1999 | Shoemaker JK, McQuillan PM, Sinoway LI (1999). Upright posture reduces forearm blood flow early in exercise. Am J Physiol 276:R1434 | 10.1152/ajpregu.1999.276.5.R1434 | — | abstract |
| jadidi2021 | Jadidi M, Sherifova S, Sommer G, Kamenskiy A, Holzapfel GA (2021). Constitutive modeling using structural information on collagen fiber direction and dispersion in human superficial femoral artery specimens of different ages. Acta Biomater | PMC8464405 | author manuscript | full |
| jadidi2020 | Jadidi M et al. (2021). Comparison of morphometric, structural, mechanical and physiologic characteristics of human superficial femoral and popliteal arteries. Acta Biomater 121 | 10.1016/j.actbio.2020.11.025 | author manuscript | full |
| kamenskiy2017 | Kamenskiy A et al. (2017). Constitutive description of human femoropopliteal artery aging. Biomech Model Mechanobiol 16:681 | 10.1007/s10237-016-0845-7 | author manuscript | full |
| desyatova2017 | Desyatova A et al. (2018). Effect of aging on stresses, deformations and hemodynamics in the femoropopliteal artery due to limb flexion. Biomech Model Mechanobiol 17:181 | 10.1007/s10237-017-0953-z | author manuscript | partial |
| anttila2019 | Anttila E et al. (2019). Mechanical damage characterization in human femoropopliteal arteries of different ages. Acta Biomater | 10.1016/j.actbio.2019.03.053 | author manuscript | full |
| zhang2024 | Zhang W et al. (2024). A viscoelastic constitutive framework for aging muscular and elastic arteries. Acta Biomater | 10.1016/j.actbio.2024.09.021 | author manuscript | full |
| holzapfel2005 | Holzapfel GA, Sommer G, Gasser TC, Regitnig P (2005). Layer-specific mechanical properties of human coronary arteries. Am J Physiol Heart 289:H2048 | 10.1152/ajpheart.00934.2004 | — | abstract |
| schulzebauer2003 | Schulze-Bauer CA, Mörth C, Holzapfel GA (2003). Passive biaxial mechanical response of aged human iliac arteries. J Biomech Eng 125:395 | 10.1115/1.1574331 | — | abstract |
| chamiotclerc1998 | Chamiot-Clerc P et al. (1998). Comparative reactivity and mechanical properties of human isolated internal mammary and radial arteries. Cardiovasc Res 37:811 | 10.1016/s0008-6363(97)00267-8 | — | abstract |
| bank1996 | Bank AJ et al. (1996). Contribution of collagen, elastin and smooth muscle to in vivo human brachial artery wall stress and elastic modulus. Circulation 94:3263 | 10.1161/01.cir.94.12.3263 | — | abstract |
| holder2021 | Holder SM et al. (2021). Reference intervals for brachial artery flow-mediated dilation. Hypertension 77:1469 | 10.1161/HYPERTENSIONAHA.120.15754 | author manuscript | full |
| tomiyama2015 | Tomiyama Y et al. (2015). Hypertens Res | 10.1038/hr.2015.6 | — | abstract |
| laurent1994 | Laurent S et al. (1994). Elastic modulus of the radial artery wall material is not increased in essential hypertension. Arterioscler Thromb 14:1223 | 10.1161/01.atv.14.7.1223 | — | abstract |
| weber1996 | Weber R, Stergiopulos N, Brunner HR, Hayoz D (1996). Contributions of vascular tone and structure to elastic properties of a medium-sized artery. Hypertension 27:816 | 10.1161/01.hyp.27.3.816 | — | abstract |
| cappelletti2022 | Cappelletti S et al. (2022). Non-invasive estimation of vascular compliance and distensibility in the arm vessels. Quant Imaging Med Surg 12:3515 | 10.21037/qims-21-987 | CC BY-NC-ND 4.0 (numbers only) | full |
| kolegard2011 | Kölegård R, Eiken O (2011). Distensibility in human veins after 5 weeks of repeated elevations of transmural pressure. Eur J Appl Physiol | 10.1007/s00421-011-1939-7 | — | abstract |
| petrova2025 | Petrová N, Sobotka Z, Horný L, Filip K, Urban J (2025). Nonlinear anisotropic constitutive description of the human basilic vein. Biomech Model Mechanobiol 24:2251 | 10.1007/s10237-025-02014-w | CC BY 4.0 | full |
| vesely2015 | Veselý J et al. (2015). Constitutive modeling of human saphenous veins at overloading pressures. J Mech Behav Biomed Mater | 10.1016/j.jmbbm.2015.01.023 | — | abstract |
| hamedani2012 | Hamedani BA, Navidbakhsh M, Tafti HA (2012). Mechanical properties of human saphenous and umbilical veins. BioMed Eng OnLine 11:59 | 10.1186/1475-925x-11-59 | CC BY 2.0 | full |
| kawano2010 | Kawano H et al. (2010). Greater forearm venous compliance in resistance-trained men. Eur J Appl Physiol | 10.1007/s00421-010-1557-9 | — | abstract |
| oue2019 | Oue A, Saito M, Iimura Y (2019). Physiol Rep | 10.14814/phy2.14211 | CC BY | full |
| valdezjasso2011 | Valdez-Jasso D et al. (2011). Linear and nonlinear viscoelastic modeling of aorta and carotid pressure–area dynamics. Ann Biomed Eng | 10.1007/s10439-010-0236-7 | author manuscript | full |
| guala2019 | Guala A et al. (2019). Hypertens Res 42:690 | 10.1038/s41440-018-0159-5 | — | abstract |
| mceniery2008 | McEniery CM et al. (2008). Central pressure: variability and impact of cardiovascular risk factors (ACCT II). Hypertension 51:1476 | 10.1161/HYPERTENSIONAHA.107.105445 | — | abstract |
| mourad2003 | Mourad A et al. (2003). Arm position and blood pressure. J Hum Hypertens 17:389 | 10.1038/sj.jhh.1001563 | — | abstract |
| shykoff2001 | Shykoff BE et al. (2001). Diameter, pressure and compliance of dorsal hand veins. Vasc Med 6:97 | PMID 11530971 | — | abstract |
| vogel2020 | Vogel F et al. (2020). Bedside hand vein inspection for central venous pressure. Am J Emerg Med 38:247 | 10.1016/j.ajem.2019.04.044 | — | abstract |
| levick1978 | Levick JR, Michel CC (1978). Effects of position and skin temperature on capillary pressures. J Physiol 274:97 | 10.1113/jphysiol.1978.sp012136 | PMC free | abstract |
| mahy1995 | Mahy IR et al. (1995). Capillary pressure during venous pressure elevation. J Physiol 485:213 | 10.1113/jphysiol.1995.sp020725 | PMC free | abstract |
| wiig1983 | Wiig H, Noddeland H (1983). Interstitial fluid pressure in human skin. Scand J Clin Lab Invest 43:255 | PMID 6622971 | — | abstract |
| sejersted1984 | Sejersted OM et al. (1984). Intramuscular fluid pressure during isometric contraction. J Appl Physiol 56:287 | 10.1152/jappl.1984.56.2.287 | — | abstract |
| sadamoto1983 | Sadamoto T et al. (1983). Muscle tension, blood flow, pressure and EMG. Eur J Appl Physiol 51:395 | 10.1007/BF00429076 | — | abstract |
| vedsted2006 | Vedsted P et al. (2006). Muscle oxygenation and pressure, dynamic against static. Eur J Appl Physiol 96:165 | 10.1007/s00421-004-1216-0 | — | abstract |
| todo1986 | Todo Y et al. (1986). Radionuclide forearm blood volume and flow. J Nucl Med 27:192 | PMID 3712036 | — | abstract |
| gizdulich1988 | Gizdulich P, Wesseling KH (1988). Forearm arterial pressure–volume relationships. Clin Phys Physiol Meas 9:123 | 10.1088/0143-0815/9/2/004 | — | abstract |
| laine1998 | Laine H et al. (1998). Blood flow, dispersion and volume in skeletal muscle in hypertension. Circulation 97:2146 | 10.1161/01.cir.97.21.2146 | — | abstract |
| trudnowski1974 | Trudnowski RJ, Rico RC (1974). Specific gravity of blood and plasma at 4 and 37 °C. Clin Chem 20:615 | PMID 4826961 | — | secondary quote |
| deleva1996 | de Leva P (1996). Adjustments to Zatsiorsky–Seluyanov's segment inertia parameters. J Biomech 29:1223 | 10.1016/0021-9290(95)00178-6 | — | secondary table (Duarte BMC notebook) |
| blond2000 | Blond L, Madsen JL (2000). Scintigraphic method for local blood volume reductions. Scand J Clin Lab Invest 60:333 | 10.1080/003655100750019233 | — | abstract |
| blond2002 | Blond L, Madsen JL (2002). Exsanguination of the upper limb in healthy young volunteers. J Bone Joint Surg Br 84:489 | 10.1302/0301-620x.84b4.12758 | — | abstract |
| peleg2017 | Peleg R, Katz-Leurer M (2017). Arm position and circumference measurement. Rehabil Oncol 35:72 | 10.1097/01.REO.0000000000000054 | — | abstract |
| schnizer1979 | Schnizer W et al. (1979). Intra- and extravascular volume changes after static hand grip. Eur J Appl Physiol 41:131 | 10.1007/BF00421660 | — | abstract |
| ploutzsnyder1995 | Ploutz-Snyder LL et al. (1995). Resistance-exercise fluid shifts. Am J Physiol 269:R536 | 10.1152/ajpregu.1995.269.3.R536 | — | abstract |
| saab2000 | Saab G et al. (2000). Exercise and muscle T2. J Appl Physiol 88:226 | 10.1152/jappl.2000.88.1.226 | — | abstract |
| conley1996 | Conley MS et al. (1996). Head-down tilt and muscle cross-section and T2. J Appl Physiol 81:1572 | 10.1152/jappl.1996.81.4.1572 | — | abstract |
| gallasch1997 | Gallasch E, Kenner T (1997). Arm microvibration. Eur J Appl Physiol 75:226 | 10.1007/s004210050152 | — | abstract |
| jarosz2023 | Jarosz J et al. (2023). Blood flow restriction and rectus femoris mechanical properties at rest. Front Physiol 14:1244376 | 10.3389/fphys.2023.1244376 | CC BY | full |
| sadeghi2019 | Sadeghi S et al. (2019). Shear modulus of lower-leg muscles correlates with intramuscular pressure. J Biomech 83:190 | 10.1016/j.jbiomech.2018.11.045 | — | abstract |
| kang2021 | Kang JW et al. (2021). Porcine acute compartment syndrome and shear-wave elastography. Sci Rep 11:21889 | 10.1038/s41598-021-01405-0 | CC BY 4.0 | full |
| sleboda2019 | Sleboda DA et al. (2019). Passive tension increases with intramuscular fluid volume. J Exp Biol 222:jeb209668 | 10.1242/jeb.209668 | PMC free | abstract |
| pournot2016 | Pournot H et al. (2016). Local vibration and exercise-induced muscle stiffness. J Sports Sci Med 15:142 | jssm.org | CC BY-NC-ND 4.0 (numbers only) | full |

---

## Access needed

| Citation | DOI / URL | What it would give | Who to ask |
|---|---|---|---|
| Bank AJ et al. 1999, Circulation 100:41; Bank 1996 | 10.1161/01.cir.100.1.41; 10.1161/01.cir.94.12.3263 | The brachial area, compliance and incremental modulus against transmural pressure, relaxed and contracted: the best calibration of an arm-artery law | library |
| Bjarnegård & Länne 2010, J Appl Physiol 108:34 | 10.1152/japplphysiol.00479.2009 | Distal and mid brachial distensibility by age and sex | library (APS blocks tools) |
| Laurent 1994; Weber 1996; Bortolotto 1999 | listed above | Radial pressure–diameter curves | library |
| Eiken & Kölegård 2004; Kölegård & Eiken 2011 | 10.1111/j.1365-201x.2004.01291.x; 10.1007/s00421-011-1939-7 | Arm artery and vein pressure–diameter curves up to 180 mmHg | library or authors (Stockholm) |
| Rodríguez-Niedenführ 2001, J Anat | 10.1046/j.1469-7580.2001.19950547.x (PMC1468366 PDF) | Variant prevalence tables | a person can download the PMC PDF |
| Li 2015, Table 1 (PMC4357098 PDF) | 10.4103/1673-5374.150723 | Ulnar collateral artery diameters and distances from the epicondyle | a person can read the PDF |
| Enad 2015, Orthopedics | 10.3928/01477447-20150402-51 | Artery-to-coronoid distances at 0–120° flexion | library |
| Stapleton 2008, Phys Ther Sport | 10.1016/j.ptsp.2008.06.009 | Axillary diameter by arm position | library |
| Holzapfel 2005, Am J Physiol Heart | 10.1152/ajpheart.00934.2004 | Layer-specific HGO parameters and ultimate stretches | library |
| Halliwill 1999; Schnizer 1979; Blond & Madsen 2000 | listed above | Forearm venous pressure–volume coefficients; volume time courses; absolute limb blood volume | library |
| Sadeghi 2019, J Biomech | 10.1016/j.jbiomech.2018.11.045 | Measured intramuscular pressure against shear modulus | library |
| Artery Research 2024 (104 volunteers, diameters from the brachial to the fingertip) | 10.1007/s44200-024-00047-7 | A full arterial diameter map | probably open; Springer blocked the tool |
| Humphreys & Lind 1963; Barcroft & Millen 1939 (PMC scans) | PMC1359365; PMC1393980 | Forearm flow arrest against grip force | a person can read the scans |
| An ultrasound group working on nerve excursion | — | **New measurement**: brachial artery longitudinal sliding, bend radius and calibre across 0–145° flexion | owner's decision |
