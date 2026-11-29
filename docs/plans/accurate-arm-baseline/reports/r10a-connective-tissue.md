# R10a: the connective tissues of the arm, shoulder to wrist

Collected on 2026-11-16 by four delegated literature tasks and merged by the lead. The owner wrote: "we will need to do additional research and source more papers as there are more kinds of tissue and deails about the shape and attachment areas of these tissues than i was originaly aware of." Issues I43 (empty space around the muscle bodies), I44 (muscles folding near their origins) and I45 (the biceps' missing aponeurosis) prompted the round.

This round inventories the connective tissues the arm has and the model lacks. It leaves out three things covered elsewhere:

- the elbow's ligaments, capsule and cartilage (R8);
- fat (R9);
- muscles and tendons themselves (R10b, running in parallel).

For each tissue it records five things:

1. what the tissue does;
2. its shape and attachments;
3. its material;
4. whether the atlas holds it;
5. how it varies between people.

It then ranks the tissues by their expected effect on muscle shape, line of pull and joint loads, and proposes how to add the important ones to the tissue arm. It builds nothing. No code, spec, register, chapter, plan, issue or ledger file was changed. No cargo was run.

**How to read the labels.** Every number below was read in this round, in the source named by its id. The source's read depth is in the registry, `reference/sources/arm-connective-tissue.toml`, and in each table row's `read_depth`:

- `full`: the methods and the parts the numbers come from were read.
- `abstract`: only the abstract was read. Its numbers are leads, not model inputs (`reference/sources/README.md`; issue I41).

The other conventions:

- "As quoted": a number read in one paper and attributed by it to another.
- "Computed here": this project's arithmetic.
- **(judgement)**: a reading of the evidence that no single source states.

## What was added

| Table (`reference/measurements/`) | Rows | Contents |
|---|---|---|
| `k_multi_deep_fascia_septa_r10a.csv` | 51 | Brachial and antebrachial fascia: attachments, layers and thickness beyond `pirri2021`. The arm's intermuscular septa and the nerves that pierce them, and the forearm septum between FCU and FDS. Compartment pressure and loading. Fascia tensile and biaxial mechanics (fascia lata, crural fascia, sheep and goat as analogues) |
| `k_multi_muscle_sliding_r10a.csv` | 27 | Endomysium, perimysium and epimysium: structure and stiffness. Force passed between muscles (human and animal), local strain in muscles held at constant length, and sliding measured by ultrasound |
| `k_multi_aponeuroses_origins_r10a.csv` | 60 | Bicipital aponeurosis: size, thickness, its effect on biceps lever arms, repair strength and median-nerve pressure. Triceps aponeurosis layers and lateral expansion. Common extensor and flexor origins: thickness, stiffness, strain. Aponeurosis material (human calf, porcine triceps, turkey) |
| `k_multi_interosseous_membrane_r10a.csv` | 30 | Interosseous membrane (IOM) items not already in `reference/joints/ligaments.csv`: load transfer, tension and strain with rotation, anisotropy, transverse restraint, and finite-element models |
| `k_multi_bursae_fat_pads_retinacula_r10a.csv` | 47 | Bicipitoradial and olecranon bursae. Motion of the posterior fat pad. Transverse carpal ligament: geometry, fibres, stiffness. Subsynovial connective tissue. Extensor retinaculum |
| `k_multi_neurovascular_r10a.csv` | 37 | Nerve cross-sectional areas, the radial nerve's course, artery and vein diameters and depths, and spacings at the elbow |
| `k_multi_skin_r10a.csv` | 30 | Dermis and epidermis thickness at four arm sites by sex and age, and skin moduli by method (new rows only; R9's are not repeated) |

- **Format.** The long format of R9: `quantity, group, value, unit, spread, spread_type, n, condition, locator, read_depth, note, source_id`. There is one physical line per row and 12 columns throughout.
- **Sources.** 160 new entries in the new file `reference/sources/arm-connective-tissue.toml`: 71 full, 85 abstract, 1 registry, 3 not read. 30 of them are 3D datasets and their terms. Many full texts are paywalled, so more than half the entries are abstracts. They are leads, and the tables say so row by row.
- **Read more deeply since registration.** Three sources registered as abstracts were read in full this round, and their entries and subject records were updated:
  - `joshi2014`: publisher PDF; adds the SDs.
  - `snoeck2021`: open copy in the ULB repository; adds the lever arms.
  - `ono2024`: J-STAGE PDF; adds the subjects and the IOM angle in neutral.
- **Subject records.** 131 new records in `reference/measurements/subjects/connective-tissue.toml`. Three existing records also name the new tables: `debruin2014-controls`, `barco2017`, `ono2024`. `joshi2014`'s record was rewritten from the full text.
- **Check.** `python3 tools/book/sources.py check` passes (971 sources) at every commit.
- **Prefix.** `k_` ("soft-tissue layers") was introduced by R9. The prefix table of `book/src/appendix/data.md` still lacks `i_`, `j_` and `k_` rows (I40). That file was not edited.

## Summary

1. **The atlas has almost none of these tissues.** BodyParts3D release 4.0 has:
   - the interosseous membrane (`FJ1476`, in the repository);
   - the flexor retinaculum (`FJ1471`, in the repository; it is also the only mesh behind the FMA names "investing fascia of right upper limb, forearm, wrist");
   - one whole-body skin surface (`FJ2810`, not downloaded);
   - the arm's named arteries and veins (in the archive, not downloaded).

   It has no deep fascia sheet, intermuscular septum, aponeurosis, bursa, fat pad, extensor retinaculum or arm nerve. Every tissue ranked high below must be built from published descriptions and measurements, or traced from open images (section 10).
2. **No open dataset segments the arm's fascia, septa or aponeuroses** (section 10).
   - The best open raw material is MULTIS: CT and MRI of nine cadaver arms with each donor's age, sex, height and mass, CC BY 4.0.
   - The Visible Human cryosections are also usable. BodyParts3D was drawn from them.
3. **What ranks highest (judgement):**
   - The deep fascia and the intermuscular septa: they are origin surfaces and an envelope for the muscles.
   - The bicipital aponeurosis: a second insertion of biceps. Releasing it changes the biceps' lever arms by about a quarter in flexion and by half in supination (`snoeck2021`, full, 7 cadavers).
   - The shared tendinous origins at the epicondyles.

   These change muscle shape and line of pull, which is where the tissue arm fails A7 and where I38 and I44 sit.
   - The IOM matters for joint loads, not muscle shape. It is not the cause of the low radial-head share (I16; section 5).
   - Vessels, nerves, fat pads, bursae, retinacula and skin are low priority for the elbow motions now simulated.
4. **The deep fascia is far stiffer in its plane than muscle** (computed here, with an analogue).
   - Human fascia lata along its fibres: 56–192 MPa (`bonaldi2023`, full).
   - The brachial fascia's thickness: 0.6–0.8 mm (`pirri2021`).
   - Together these give a membrane stiffness of about 40–150 N/mm along its fibres and 3–9 N/mm across them.
   - A 30 mm thick body of relaxed muscle with the model's shear modulus (5.2 kPa, `eby2015`) offers about 0.5 N/mm.

   A sleeve of fascia would therefore decide how far a belly can bulge sideways. The tissue arm has no such limit today **(judgement)**.
5. **Healthy muscles pass little force to their neighbours through the tissue between them**, but their shapes are coupled.
   - From FPL to the index FDP, passively: at most 0.1 % of MVC (`diong2019`, full).
   - Local strains of 8–26 % appear in muscles held at constant length (`huijing2011`, full; `yaman2013`, abstract).

   A near-frictionless sliding contact plus a very soft filler is a fair first model of the tissue between muscles **(judgement)**.
6. **Proposal (section 12).** Six stages, cheapest and most decisive first:
   - (1) bind the muscles that arise from septa to septum sheets fixed to the humerus;
   - (2) the bicipital aponeurosis as a tension-only sheet;
   - (3) the deep fascia as an anisotropic sleeve, with
   - (4) a soft filler;
   - (5) the IOM after I16;
   - (6) the rest when they are needed.

## 1. Inventory

Ranked by expected effect on muscle shape, line of pull and joint loads in the tissue arm **(judgement)**.

**Data quality:**
- **A**: measured in full texts in the arm.
- **B**: arm measurements from abstracts only, or full texts at another site.
- **C**: qualitative or analogue only.
- **D**: none.

**Atlas:** whether BodyParts3D release 4.0 has a mesh. **Priority:** H, M or L.

| Rank | Tissue | Function | Attachments (measured where marked) | Data quality: shape / material | Atlas | Priority |
|---|---|---|---|---|---|---|
| 1 | Medial and lateral intermuscular septa of the arm | Origin surface for brachialis, triceps (medial head along the whole medial septum), brachioradialis, ECRL and part of ECRB; divide the arm into flexor and extensor compartments | Lateral: crest of greater tubercle to lateral epicondyle along the supracondylar ridge, ending in the annular ligament and capsule (`wegiel2023`, full). Medial: from the coracobrachialis insertion to the medial epicondyle (`ferremartinez2023`, full). Lateral septum 1.0 mm thick (`tubbs2009`, abstract) | B / D | none | **H** |
| 2 | Brachial and antebrachial deep fascia | Sleeve around the compartments, stiff in its plane; adheres at the epicondyles, olecranon and styloids; receives the expansions of pectoralis major, latissimus, deltoid, triceps and biceps; proximal forearm muscles arise from its deep surface | Thickness 0.60–0.81 mm in the arm, 0.70–0.72 mm in the forearm (`pirri2021`, full, n 50 arms); 2–3 layers of crossed collagen bundles (`stecco2008hist`, abstract) | A (thickness) / C (fascia lata analogue) | none (the FMA "investing fascia" maps only to the flexor retinaculum mesh) | **H** |
| 3 | Bicipital aponeurosis (lacertus fibrosus) | Second insertion of biceps into the forearm fascia and ulna; raises the supination lever arm from 8 to 17 mm and the flexion lever arm by a factor of 1/0.72 (`snoeck2021`, full); limits supination | From the short head (always) and the long head's fascial sling (`joshi2014`, full; `caetano2018`, full). 4.5–6.2 cm long, 0.5–2.6 cm wide (`caetano2018`); 15.7–17.6 mm wide at its start, 21° to the tendon (`joshi2014`); 0.85 mm thick (`blasi2019`, abstract) | A / C (only tensile test closed: `ocran2025`) | none | **H** |
| 4 | Common flexor and common extensor origins, and the forearm septa | Shared tendinous origins and the septa that leave them, from which the superficial forearm muscles' fibres arise | Common extensor tendon 4.4–4.9 mm thick by ultrasound (`krogh2017`, full, 264 adults). Septum between FCU and FDS 17.5 cm long, 2.5 cm wide, 0.35 mm thick (`choi2018`, full). No footprint area found | B / C | none | **H** (once the forearm muscles are bodies, R10b) |
| 5 | Triceps aponeurosis and lateral expansion (posterior elbow retinaculum) | Superficial tendinous layer of the long and lateral heads; the lateral expansion carries extension force to the ulna through the forearm fascia even with the olecranon fractured (`gedailovich2023`, abstract) | Superficial part reaches 15.3 cm proximally from the olecranon; lateral expansion 25 mm wide and 80 mm long, blending with the anconeus fascia (`barco2017`, full, 10 limbs) | A / C (porcine: `grega2020`) | fused into the muscle surfaces | **M** |
| 6 | Tissue between muscles (epimysium, perimysium, loose areolar tissue) | Lets muscles slide; passes little force when healthy (at most 0.1 % of MVC, `diong2019`); couples their shapes | Epimysium about 35 µm thick (rat, `gao2008`, full); ultrasound "epimysial fascia" 0.35 mm (`pirri2021crural`, full) | B / C (no human shear stiffness or friction) | none | **M** |
| 7 | Interosseous membrane of the forearm | Transfers load from radius to ulna: with it intact the proximal radius carries 75 % of the hand load, with it cut 92 % (`pfaeffle2005`, abstract); stabilises the radius | Central band, accessory bands, DOAC, DOB: attachments, widths and stiffness already in `reference/joints/ligaments.csv` (`carrillo2020`, `jang2021`, full) | A (geometry, stiffness) / B (anisotropy, `stabile2004`, abstract) | **FJ1476** (in the repository) | **M** for joint loads; L for muscle shape |
| 8 | Neurovascular bundles | Space filling only | Median nerve 6.4–8.3 mm², ulnar 4.1–6.6 mm², radial 5.1 mm² (`fisse2021`, full, 74 studies); brachial artery 4.10 mm (`maruhashi2017`, full; mostly hypertensive cohort); basilic vein 5.1 mm above the elbow (`mahler2011`, full) | A (nerves) / B (vessels) | arteries and veins in the archive (FJ2268–FJ2373), not downloaded; **no arm nerves** | L |
| 9 | Elbow fat pads | Deformable space filler in the olecranon, coronoid and radial fossae; the posterior pad glides into the fossa and then proximally during extension (`kato2025`, full) | No adult volume or thickness found | C / D (fat constants from R9) | none | L |
| 10 | Bicipitoradial and olecranon bursae | Gliding interfaces: under the biceps tendon as it winds round the radius in pronation; between skin and olecranon | Bicipitoradial bursa takes 4 ml, 1.8 × 2.5 cm distended (`skaf1999`, abstract); in pronation the tendon fills 85 % of the radioulnar space (`seiler1995`, abstract) | B / D | none | L (the bicipitoradial is M once the biceps tendon is a separate body) |
| 11 | Flexor and extensor retinacula, tendon sheaths | Bound the wrist tendons (stop bowstringing); subsynovial tissue couples tendons in shear | Transverse carpal ligament 1.5–3.2 mm thick by method (`shen2012`, `prantil2012`, full), 15–20 mm across (`prantil2012`); subsynovial tissue shear modulus 2.7 kPa (`osamura2007`, abstract) | A (TCL) / B (extensor retinaculum, abstracts only) | flexor retinaculum **FJ1471** (in the repository); no extensor retinaculum | L (wrist held) |
| 12 | Skin | Outer boundary; carries pre-stress | Dermis 0.9–1.3 mm by site, dorsal and posterior thicker (`wang2023skin`, full, 189 adults) | A (thickness) / B (moduli range 8 kPa–4 MPa by method) | whole-body FJ2810, not downloaded | L (R9 stage b) |

## 2. Deep fascia of the arm and forearm

**What it does.**
- The brachial and antebrachial fascia is a sleeve. It glides over the muscles but is fixed at bone: at the humeral epicondyles, the olecranon, the subcutaneous border of the ulna and both styloids (`pirri2026`, full, as quoted from Stecco).
- The arm's two septa arise from it.
- Several proximal forearm muscles arise from its deep surface and from the septa between the forearm's layers. Separate sheaths wrap ECU, EDM, anconeus, FCR and FCU (`ortizmiguel2021`, abstract).
- Tendinous expansions insert into it in every specimen (`stecco2008exp`, abstract, 30 of 30; `stecco2007ins`, abstract): pectoralis major (into the brachial fascia and medial septum), latissimus (into the triceps fascia), deltoid (onto the posterior brachial fascia), triceps (into the antebrachial fascia), and biceps (the lacertus, section 4). The authors propose that these hold the fascia at a resting tension. The measured resistance is in a closed full text.
- **Effect size.** No study measures the fascia's effect on muscle shape or moment. The force-carrying evidence is indirect:
  - In cerebral palsy patients, the FCU's contribution to wrist torque fell by 18 % of maximal wrist torque when its tendon was cut, and by another 18 % when its belly was freed from its fascia (`debruin2011`, abstract).
  - After tenotomy the FCU shortened 8 mm, then 17 mm more once freed (`kreulen2003`, abstract).
  - With the olecranon fractured, triceps still extended the elbow through the forearm fascia in all 8 specimens (`gedailovich2023`, abstract).

**Shape and thickness.**
- **In vivo ultrasound** (`pirri2021`, R9's table; 25 adults, both sides): the brachial fascia is 0.60 and 0.61 mm thick in front and 0.80 and 0.81 mm behind (posterior thicker, p < 0.0001). The antebrachial fascia is 0.70–0.72 mm at all four sites.
- **A second sample** (`pirri2024`, full): healthy women of about 57, 0.65–0.81 mm. Its minima and maxima equal `pirri2021`'s, so it is probably not an independent sample.
- **Histology:** about 1 mm, in 2–3 layers of parallel collagen bundles in different directions, separated by loose tissue (`stecco2008hist`, abstract, 72 specimens).
- **Crural fascia, as an analogue:** 924 µm in total, made of three layers of 278 µm (`stecco2009`, abstract).
- **Palmaris longus** pierces the antebrachial fascia 4.7 ± 1.7 cm above the line between the styloids (`stecco2009pl`, abstract).

**Material.** No tensile test of the brachial or antebrachial fascia was found. The analogues:

- **Human fascia lata** (`bonaldi2023`, full; 4 fresh-frozen donors aged 54–89):
  - Two layers lie at 60–86° to each other, one always stiffer.
  - The stiffer layer's linear-region modulus is 55.7–191.9 MPa along its fibres (mean of the four donors 102.2 MPa, computed here) and 4.5–12.5 MPa across them.
  - Strain at break 8.4–23.2 % (mean 16.4 %).
  - Stress relaxes to 55–57 % of peak at 60 s and 42–44 % at 300 s.
  - Per-donor Holzapfel–Gasser–Ogden constants, two fibre families, W = C1(Ī1 − 3) + fibre terms: C1 0.107–0.681 MPa. That is a matrix shear modulus μ = 2C1 of 0.21–1.36 MPa (computed here).
- **Older donors** (`otsuka2018`, abstract): 71.6–275.9 MPa along and 3.2–41.9 MPa across. Women have more transverse fibres at the medial site.
- **Crural fascia** (`stecco2014`, abstract): stress falls 40 % in 120 s. The anterior compartment's fascia is stiffer than the posterior.
- **Sheep fascia lata** (`aparicigil2025`, full): the along/across ratio is 6.1 in one-axis tests, 3.2 in planar tension and 2.1 in equal two-axis tests. Stretching one direction stiffens the other, so a coupled anisotropic law is needed.
- **Sliding:**
  - Fascia attached to muscle holds the least hyaluronan (`fede2018`, R9).
  - A rabbit-fascia stand-in on silicone has a friction coefficient of 0.029–0.056 (`stredanska2024`, R9).
  - In the thigh the superficial fascia moves 13 % as far as the muscle beneath (`wilke2020`, R9).

**A finding for the register (not acted on).** `tissue-spec.toml` uses 50 kPa as the shear modulus of aponeurosis and fascia (`constants.tendon_shear_modulus`, `blemker2005`, stated there as assumed). Two measured matrix values are 4–27 times larger:
- fascia lata, μ = 2C1 = 0.21–1.36 MPa (`bonaldi2023`);
- porcine triceps aponeurosis, c1 = 0.185 MPa (`grega2020`, section 4).

This is for the parameter register and a later modelling round.

**Variation.**
- Women had more transverse fibres and were stiffer across at the inner thigh (`otsuka2018`, donors 75–92).
- Women with lymphoedema have thinner arm fascia than healthy women (`pirri2024`).
- Nothing on age or body size for arm fascia.

**Missing:**
- any mechanical test of arm fascia;
- in vivo stiffness of arm fascia;
- the size and force share of each expansion;
- the friction or shear stiffness between fascia and epimysium in humans.

## 3. Intermuscular septa of the arm, forearm septa and compartments

**Lateral intermuscular septum.**
- Runs from the crest of the greater tubercle down the lateral supracondylar ridge. Distally it attaches strongly to the lateral epicondyle and merges with the annular ligament and capsule. The deep posterior deltoid tendon merges with its upper end (`wegiel2023`, full, review).
- Mean thickness 1.0 mm (`tubbs2009`, abstract, 50 sides).
- Brachialis, triceps, brachioradialis, ECRL and part of ECRB arise from it (`tubbs2009`).
- The radial nerve passes through a hole about 1 cm across (`tubbs2009`). Its entry into the anterior compartment is:
  - within 5 mm of the point one-third of the way from epicondyle to acromion (`fleming2004`, abstract, 20 limbs);
  - about 10 cm above the elbow (`pirri2026`, as quoted).
- In living people the radial nerve crosses the lateral humerus 6.7 ± 0.8 cm above the epicondyle, 21 % of humeral length (`dasilva2025rn`, full, 76 arms). That point is not the septal entry; the paper quotes 10.9 cm for the entry.
- In embalmed arms the nerve turns from posterior to lateral 14.2 ± 1.9 cm above the medial epicondyle and from lateral to anterior 6.6 ± 2.0 cm above it (`theeuwes2017`, full, 20 arms).
- The posterior antebrachial cutaneous nerve pierces the septum 5 cm above the epicondyle (`tubbs2009`).

**Medial intermuscular septum.**
- Merges with the lower coracobrachialis tendon at mid-shaft and inserts on the medial epicondyle. The medial head of triceps arises from its whole length (`ferremartinez2023`, full).
- The ulnar nerve pierces it in the middle third of the arm, in three patterns (`won2011`, abstract; distances in the closed full text).
- The arcade of Struthers, a band from the septum to the medial head of triceps (`patra2026`, full, 46 limbs): present in 80 %, 5.2 ± 1.1 cm long, 4.8 ± 1.3 cm from the medial epicondyle; 62 % muscular and 30 % fibrous.

**Forearm.**
- Three compartments (anterior, lateral or mobile wad, posterior), with septa between the superficial and deep layers (`pirri2026`).
- The septum between FCU and FDS is 17.5 cm long (16–25), 2.5 cm wide (2–3.8) and 0.35 mm thick (0.3–0.45). It thins at the junction of the upper two-thirds and lower third (`choi2018`, full, 24 fresh-frozen forearms, mean age 84.5).
- The common flexor origin gives an anterior common tendon (from the fascia of PT, FCR, PL and FDS) and a posterior one (the septum between FDS and FCU) (`otoshi2024`, full, as quoted from Otoshi 2014; consistent with `hoshika2019` and `nimura2024`).
- Resting pressure in uninjured children's forearms (`tharakan2016`, abstract): about 10–13 mmHg.
- In cadavers with tourniquets, 175.5 ml of egg white raised the deep anterior compartment to 108 mmHg and the posterior to 73 mmHg (`drees2025`, full). The last 38 ml gave about 2.0–2.3 ml per mmHg (computed here, crude). Fasciotomy dropped the pressure to 4–5 mmHg.
- No compartment volumes were found.

**Material:** none measured for any septum.

**Variation:** the radial nerve's position did not vary with sex, BMI or arm girth (`dasilva2025rn`). Otherwise none.

**Missing:**
- septum length, width and outline on the humerus (`tubbs2009`'s full text is closed);
- the share of brachialis, triceps and brachioradialis fibres arising from septum rather than bone;
- any stiffness;
- adult compartment pressure and volume.

**How this bears on the model (judgement).**
- Brachioradialis's origin is bound only from 45.2 mm above the epicondyle (`bernholt2020`; I36), and Gray adds the lateral septum. ECRL's origin is bone and septum too.
- The septum lies along the ridge and is about 1 mm thick. In its plane it is roughly as stiff as fascia, so it acts as an extension of the bone into the space between the compartments.
- Binding the fibres that arise from it to a constructed sheet fixed to the humerus is the most direct test of whether I38 and I44 come from the origins being held only at bone.

## 4. Aponeuroses and shared tendinous origins

### 4.1 Bicipital aponeurosis

**Origin.** Its proximal part comes from the short head's musculotendinous fibres. Its distal part comes from a fascial sling off the long head's tendon, which passes superficial to that tendon. Both heads contributed in all 30 limbs (`joshi2014`, full). In 55 of 60 limbs it took fibres from both heads, always mainly from the short head (`caetano2018`, full).

**Insertion.** It joins the antebrachial fascia over the flexor–pronator mass and reaches the proximal third or the posterior border of the ulna (`caetano2018`, `joshi2014`). On ultrasound it bridges the brachial artery and median nerve in all 100 young adults, best seen during contraction (`konschake2017`, full).

**Size.**

| Quantity | Value | Source |
|---|---|---|
| Length | 4.5–6.2 cm | `caetano2018` |
| Width | 0.5–2.6 cm | `caetano2018` |
| Width at its start | 15.74 ± 5.50 mm right (n 16), 17.57 ± 5.16 mm left (n 14) | `joshi2014` |
| Angle to the tendon | 21.2 ± 7.0° and 21.8 ± 6.6° | `joshi2014` |
| Thickness | 0.85 ± 0.28 mm (width 11.2 ± 5.8 mm) | `blasi2019`, abstract, 50 elbows |
| Internal biceps aponeurosis | 39.6 ± 10.0 mm wide, 0.75 ± 0.24 mm thick | `blasi2019` |

**Effect** (`snoeck2021`, full; 7 fresh specimens, biceps loaded 40 N, stereophotogrammetry with CT). Releasing the superficial and then the deep lacertus:
- lowers the biceps' flexion lever arm to 72 % of intact on average, and to 54 % at 40–50 % of the arc. Intact, it is 15 mm at 9° and 42 mm at 59°;
- lowers the maximum supination lever arm from 17 to 8 mm;
- raises supination range by 12 ± 2°.

`miller2025` (abstract) disagrees in direction: the lacertus reduces the flexion moment arm beyond 80°.

**Other measured roles:**
- Repairing it raises distal biceps repair strength from 158 to 250 N (`landa2009`, abstract).
- Under biceps pull it presses the median nerve with up to 669 mmHg, and 77 mmHg after release (`archambault2023`, abstract).

**Load share and material.** No study measures the share of biceps force it carries. Its only tensile test (`ocran2025`, biaxial, 8 donors) finds the longitudinal modulus greater than the transverse; the numbers are in the closed full text.

**Comparison with the tendon (computed here).**
- At 0.85 mm thick and 11–17 mm wide, the lacertus's cross-section is about 9–15 mm².
- The distal tendon is 23 mm² in young men (`smart2021`).
- So the sheet is not negligible beside the tendon. Its share of the force depends on its stiffness and slack, which are not measured.

**Variation.** No side difference (`joshi2014`). Visibility on ultrasound is independent of sex and BMI (`konschake2017`).

### 4.2 Triceps aponeurosis and its distal layers

**Layers** (`barco2017`, full, 10 fresh-frozen limbs; widths computed here from its Table I):
- The superficial tendinous part comes from the long and lateral heads. It inserts W-shaped and extends 15.25 ± 1.4 cm proximally from the olecranon.
- The deep part, from the medial head, is muscular with a millimetre-thick tendon. A cleavage plane separates the two in all specimens.
- Tendon width is 25.9 ± 5.5 mm at the insertion, 34.2 ± 4.0 mm 3 cm proximal and 39.3 ± 4.0 mm 6 cm proximal.

**Lateral expansion (retinaculum)** (`barco2017`):
- 25.4 ± 7.4 mm wide and 79.6 ± 7.9 mm long to its most distal fibres;
- blends with the anconeus fascia and inserts into the ulna;
- a 42.0 ± 5.1 mm "proximal expansion".

**Micro-CT** (`yamamoto2025`, abstract, 6 elbows):
- a thick intramuscular tendon, 2.2 ± 0.4 mm, between the long and medial heads;
- a thin superficial aponeurosis, 0.9 ± 0.2 mm, merging with the anconeus aponeurosis.

**Material** (porcine triceps aponeurosis, `grega2020`, full preprint):
- 0.51–0.63 mm thick;
- equibiaxial stress ratio about 10 (along to across);
- transversely isotropic Ogden fit: c1 0.185 MPa, m1 41.0, fibre modulus 44.0 MPa, λ* 1.023;
- two-fibre-family fit: transverse fibre modulus 2.35 MPa;
- quasi-linear viscoelastic: Prony 0.42/0.13/0.10 at 0.55/8.9/100 s.

This is the most directly usable constitutive set for an arm aponeurosis sheet **(judgement)**.

**Relevance.** The tissue arm's relaxed lateral head of triceps is too strong (A7). Its superficial tendinous sheet, 15 cm long, is part of the architecture that sets how its fibres shorten. That architecture is R10b's subject, and this round only records the sheet.

### 4.3 Common flexor and extensor origins

**Lateral epicondyle.**
- ECRB, EDC and EDM share an origin on the superior lateral epicondyle, and ECU arises posteroinferiorly (`zoner2010`, abstract).
- ECRB and EDC cannot be separated grossly or histologically (`greenbaum1999`, abstract).
- ECRB arises as pure tendon over a capsule attachment 3.3 mm wide (`nimura2014`, abstract).

**Medial epicondyle.** Extents measured from the posterior ridge (`dragisic2025`, abstract, 6 elbows): FCU 4.2 mm, FCR 4.2 mm, PT 4.6 mm, with anterior extents of 4.8, 7.4 and 5.7 mm.

**Ultrasound** (`krogh2017`, full, 264 adults aged 20–96):
- The common extensor tendon is 4.87 ± 0.78 mm thick (dominant) and 4.72 ± 0.76 mm (non-dominant) at its plateau, and 4.41 mm 1 cm from the epicondyle. This includes the LCL complex beneath.
- Men are 0.18–0.39 mm thicker. Thickness rises with weight but not with age.
- Bony spurs rise from 23 % in the 20s to 74 % over 70.

**Stiffness and strain.**
- Shear-wave stiffness 45 kPa (`sendur2019`, abstract), an index, not a tensile modulus.
- The ECRB origin strains up to 5.3 ± 1.7 % under stretching with varus (`shirato2017`, abstract).

**Missing:**
- the footprint area and outline of either common origin;
- septum thickness;
- how load divides among the muscles that share an origin.

### 4.4 Aponeurosis material in general

**Human, embalmed calf** (`shan2019`, full; 13 donors aged 82):

| Quantity | Value |
|---|---|
| Modulus along | 164–323 MPa |
| Modulus across | 0.4–2.3 MPa |
| Hysteresis | 26–54 % |
| Thickness | 0.33–0.59 mm |

**Human, living** (`raiteri2016`, full): at 50 % MVIC the tibialis anterior central aponeurosis widens by 6.2 ± 3.3 mm and lengthens by 6.0 ± 1.5 mm. As quoted by `hulm2024` (full), transverse strains reach 8.5–13.9 %, against 1.6 % longitudinal.

**Animal.** In the turkey the transverse strain is about four times the longitudinal in active contraction (`azizi2009biax`, full). Cutting the aponeurosis lowers the muscle's gear ratio by 19 % (`eng2018`, full).

**Reading (judgement).** An aponeurosis is 100–500 times stiffer along than across, with a longer toe region across. It lets a belly widen while staying stiff along the pull. An isotropic sheet would wrongly resist bulging, so any aponeurosis or fascia body must be anisotropic.

## 5. Interosseous membrane

What was already recorded is in `reference/joints/ligaments.csv` (R3; 39 rows) and `i_elbow_joint_space_and_load_share.csv` (R8):

- central band attachments at 51.7–65.1 % of radius length and 32.9–46.4 % of ulna length from the distal end;
- width 34–36 mm and thickness 3.4–3.5 mm;
- stiffness 43.5 N/mm, failure 188 N at 4.4 % strain (`carrillo2020`, full);
- footprint lengths 27.6 and 32.8 mm, width 18.5 mm (`jang2021`, full);
- tissue modulus 608 MPa (`pfaeffle1996`, abstract);
- the accessory bands, the DOAC and the DOB.

New in this round (`k_multi_interosseous_membrane_r10a.csv`):

**Load transfer.**
- With the IOM intact, the distal radius carries 94 ± 3 % of a hand load and the proximal radius 75 ± 2 %. Cut, 92 % reaches the proximal radius (`pfaeffle2005`, abstract). So about 19 % of the hand load crosses to the ulna (computed here).
- The share carried by the IOM is 24.4 ± 14.8 % in varus and 10.1 ± 7.9 % in valgus, with no effect of elbow flexion (`yamazaki2026`, abstract).
- After radial head excision, transverse force through the radial stump rises 400 % (`pfaeffle2006`, abstract), the radius migrates up to 7 mm (`rabinowitz1994`, abstract), and IOM tension almost doubles (`lanting2013`, abstract).

**Anisotropy.** 515 ± 277 MPa along the fibres, 1.82 ± 2.93 MPa across; strength 54.1 against 0.18 MPa (`stabile2004`, abstract).

**Transverse restraint in situ.** At 5 mm of radioulnar separation the PRUJ resists 78 ± 14 N intact and 36 ± 8 N after resecting the proximal bundle; 107 ± 19 N and 49 ± 12 N for the central bundle (`zhang2021`, full).

**Strain with rotation** (abstracts; they disagree in detail):
- Under axial load, strain is highest in neutral (`manson2000`), and the membrane is lax in pronation (`malone2015`).
- Passively, it is largest in supination (`gabriel2004`) or in pronation (`binabdrazak2020`).
- The central band is nearly isometric in vivo (`luo2024`, `kholinne2020`).

**Shape in vivo.** Almost flat in neutral, −159.6° at mid-forearm by MRI (`ono2024`, full, 17 adults).

**Models.** The IOM modulus differs about 70-fold between published finite-element models: 13.4 MPa (`liang2025`, full) and 950 MPa (`shang2026`, full), against 515–608 MPa measured. `yin2024` (full) uses springs; `pfaeffle2006model` (abstract) a fibre network. None is validated on how load divides between radius and ulna.

**For I16 and I39 (judgement).**
- The measured radial-head share of 55–57 % (`kahmann2023`, `asik2022`) was obtained with the IOM intact.
- With a load through the hand, an intact IOM moves load off the radius (`pfaeffle2005`).
- Adding an IOM to the model would therefore not raise its radial share of 0–34 %. That share is set by the constructed clearances (I16).

The IOM belongs in the model once the forearm bones are seated and the wrist carries load. It is a check of load sharing, not a fix for it.

**Atlas.** `FJ1476` is in the repository. The CC BY 4.0 Hamze forearm models give the IOM as separate bands with insertion lines (`hamze2020forearm`, `hamze2020iom`; section 10).

**Missing:**
- the IOM's load share by forearm rotation as numbers (Markolf 1998 and Birkbeck 1997 are closed);
- in vivo strain;
- any variation with age or sex.

## 6. Tissue between muscles: epimysium, perimysium, loose areolar tissue and sliding

**Structure.**
- **Endomysium.** A network 0.2–1.0 µm thick of wavy, roughly random fibres in its plane. It passes force between fibres by shear (`purslow2020`, full, as quoted).
- **Perimysium.** Crossed plies at ±55° to the fibres at rest length (`purslow2020`). Its thickest level is 31.6 ± 7.1 µm (SEM) in normal human FCU and three times that in spastic cerebral palsy (`debruin2014`, full).
- **Epimysium.** 30–35 µm thick in rat tibialis anterior, in three layers (`gao2008`, full). In human tibialis anterior, ultrasound gives an "epimysial fascia" of 0.35 ± 0.08 mm, which probably includes more than the epimysium (`pirri2021crural`, full).
- **Loose sliding tissue.** Endoscopy shows a microvacuolar network of fibrils 20–100 µm long; no mechanics (`guimberteau2025`, full).

**Stiffness.**
- Human upper-limb fibre bundles are about 16 times stiffer than single fibres, 462.5 against 28.2 kPa (`gillies2011`, full, as quoted from `lieber2003`; the abstract of `lieber2003` prints MPa, the review kPa).
- The extracellular matrix is about 5 % of a bundle's cross-section.
- It is strongly nonlinear in mouse muscle (`meyer2011`, full).
- No shear modulus of endomysium or perimysium has been measured (`purslow2020`).

**Force between neighbours.**
- **Human, healthy, passive:** from FPL to the index FDP, 0.005–0.034 N, at most 0.1 % of MVC (`diong2019`, full). In soleus, less than 5 N (`tian2012`, abstract).
- **Rat:** the connective tissue between soleus and its neighbours gives a lumped stiffness of 0.14–0.24 N/mm, and the neurovascular tracts 0.02–0.06 N/mm. At most 7.7 % of tendon force passes this way, 17.7 % after induced adhesion (`bernabei2016`, full).
- **Animal reviews:** up to 30 % difference between a muscle's two tendons in isolated rat EDL, but about 5 % when neighbours move together as in real motion (`maas2010`, full).

**Shape coupling.** Soleus held at constant length shows mean local strains of 8.5–9.4 % when the knee moves (`huijing2011`, full, 5 men), with peaks of 23–34 % (`yaman2013`, abstract).

**Sliding in the upper limb.** One case report: pectoralis major over minor, shear strain 1.09 ± 0.18 on the healthy side (`zhao2024`, full). That is about 2 mm of sliding, if the two measuring windows are adjacent (computed here).

**Elsewhere** (R9's table):
- thoracolumbar fascia about 1.4 mm per 15° cycle (`langevin2011`);
- muscle against superficial fascia in the thigh, about 5 mm (`wilke2020`).

**Variation.** Ageing stiffens rat epimysium by 98 % (`gao2008`). Spasticity thickens human perimysium (`debruin2014`). FCU mechanics are unrelated to age or sex (`debruin2014`).

**Missing:**
- any human measurement of shear stiffness or friction between muscle and muscle, or muscle and fascia;
- any healthy in vivo sliding between biceps and brachialis, or FDS and FDP.

**Reading (judgement).** In healthy arms the tissue between muscles is best modelled as near-frictionless contact. Where muscles share a fascial wall or septum it is a bond. The space must also be filled (stage 4) so that the sleeve presses on the bellies.

## 7. Bursae and fat pads at the elbow

**Bicipitoradial bursa.**
- It envelops the biceps tendon over the radial tuberosity. It holds 4 ml before leaking, measures 1.8 × 2.5 cm distended, is septated in 2 of 8 elbows and does not communicate with the joint (`skaf1999`, abstract, 8 cadavers).
- A range of 2.4–3.9 cm is given (`draghi2012`, abstract).
- It extends 3–5 cm proximally along the tendon. The tendon's dorsoradial surface lies inside it (`bhatia2021`, abstract, 20 limbs).
- In full pronation the tendon fills 85 % of the proximal radioulnar space, and the space at the tuberosity halves from supination (`seiler1995`, abstract).
- The tendon compresses the bursa in pronation (`tamborrini2020`, full).
- **Function:** a gliding layer for the tendon's wrap round the radius in rotation. It matters once the distal biceps tendon is a separate body and the forearm rotates.

**Olecranon bursa.** Subcutaneous, and not visible on ultrasound when normal (`ivanoski2019`, full). It is absent under 7 years and larger with age and on the dominant side (`chen1987`, abstract; volumes not in the abstract).

**Interosseous (cubital) bursa.** Mentioned only; no dimensions.

**Fat pads.**
- Fat and fibroadipose folds lie opposite the olecranon, coronoid and radial fossae in all 28 joints examined (`mercer2007`, abstract).
- **The posterior pad moves with extension** (`kato2025`, full; 40 young adults, ultrasound with particle image velocimetry). Through the first half of the arc it moves into the olecranon fossa, and through most of the second half it moves proximally between triceps and humerus, at roughly 0.4–0.7 cm/s (summarised; the CC BY-NC-SA tables are kept locally). The paper ascribes this to the deep fibres of the medial head (articularis cubiti).
- No adult volume or thickness was found by MRI, ultrasound or dissection. The supinator fat pad appears only as a radiographic fracture sign.

**Material.** No measurement of any arm bursa's friction, fluid volume at rest or wall thickness. Fat pads take R9's fat constants.

**Atlas.** None.

## 8. Retinacula and tendon sheaths at the wrist

**Flexor retinaculum.**
- It is the antebrachial fascia proximally, the transverse carpal ligament (TCL) in the middle and the thenar–hypothenar aponeurosis distally. It attaches to the scaphoid, trapezium, pisiform and hamate (`prantil2012`, `mhanna2016`, full).

| Quantity | Value | Source |
|---|---|---|
| Transverse length | 15.3 ± 4.9 mm distally, 20.0 ± 4.3 mm proximally | `prantil2012` |
| Thickness, ultrasound | 1.54 ± 0.33 mm | `shen2012`, full |
| Thickness, silicone cast | 2.1 ± 0.8 mm | `pacek2010`, abstract |
| Thickness, calipers on frozen tissue | 3.2 ± 0.8 mm | `prantil2012` |
| Fibres | over 60 % transverse | `prantil2012` |
| Biaxial moduli | 0.76–3.38 MPa | `mathers2016`, abstract |
| Shear-wave speed in vivo | 5.21 ± 1.08 m/s | `shen2013`, full |

- The area under the TCL is 42–69 % as large in women as in men (`lakshminarayanan2019`, full).
- **Subsynovial connective tissue** around the flexor tendons: shear modulus 2.7 ± 1.8 kPa when normal, 22.8 kPa in carpal tunnel syndrome (`osamura2007`, abstract). It is damaged in shear from 60 % of normal excursion at 60 mm/s (`filius2014`, full).
- The atlas has the flexor retinaculum, `FJ1471`.

**Extensor retinaculum** (abstracts only).
- A supratendinous layer with six compartments and septa to the radius, and an infratendinous layer under the three ulnar compartments (`taleisnik1984`).
- It prevents bowstringing (`palmer1985`).
- Three histological layers, the inner one secreting hyaluronan (`klein1999`).
- The septum between compartments 1 and 2 fails at 51 ± 15 N (`iwamoto2006`).
- No dimensions. Not in the atlas.

**Priority.** Low while the wrist is held. Needed when the wrist moves and the wrist tendons are bodies.

## 9. Neurovascular bundles and skin

Neurovascular bundles matter for space filling only, with diameters and positions.

**Nerves** (`fisse2021`, full; meta-analysis of 74 studies, 4,186 healthy adults). Cross-sectional area:

| Nerve | Site | Area (mm²) |
|---|---|---|
| Median | wrist | 8.3 |
| Median | forearm | 6.4 |
| Median | upper arm | 8.3 |
| Ulnar | Guyon's canal | 4.1 |
| Ulnar | forearm | 5.2 |
| Ulnar | elbow | 5.9 |
| Ulnar | upper arm | 6.6 (the printed confidence interval excludes the mean; recorded as printed, not to be used) |
| Radial | spiral groove | 5.1 |

- As round diameters, about 2.3–3.3 mm (computed here).
- The radial nerve is 5.1 mm² 4 cm above the lateral epicondyle and at mid-humerus. Men's is slightly larger (`chen2014radial`, full, 200 adults).
- Its course is given in section 3.

**Arteries.**
- Brachial artery 4.10 ± 0.65 mm in 1,033 Japanese adults, 70 % of them hypertensive (`maruhashi2017`, full). No healthy reference by sex and age was read; the large cohort papers are closed.
- Deep brachial 2.3 ± 0.5 mm (`vandepol2016`, full).
- Radial artery at the wrist 2.4–2.55 mm, at 2.7 mm depth, and 4.2–4.6 mm deep 5 cm proximally (`kim2015radial`, full).
- Nothing for the ulnar artery.

**Veins.**
- At the elbow (`mukai2020`, full, 20 adults):

  | Vein | Depth (mm) | Diameter (mm) |
  |---|---|---|
  | Basilic | 3.1 | 2.5 |
  | Median cubital | 3.0 | 4.4 |
  | Cephalic | 2.1 | 2.7 |

- The median cubital vein lies a median 3.6 mm from the brachial artery and 7.6 mm from the median nerve. The median nerve is at the artery's depth in 16 of 20 arms.
- The basilic vein is 5.1 ± 1.3 mm 2–4 cm above the elbow and swells 17 % under a cuff (`mahler2011`, full). Veins are compliant space.

**Budget (computed here).**
- At mid-arm the brachial artery (13 mm²), the basilic vein (20 mm²), the median and ulnar nerves (8 and 7 mm²) and two brachial veins (no measurement; taken as the basilic's size, 20 mm² each, an assumption) together occupy about 0.9 cm². A circle of 28 cm circumference has about 62 cm².
- They run in the groove along the medial septum. A single excluded channel there fills the space correctly.
- **Atlas:** the arteries and veins are in the BodyParts3D archive (e.g. right brachial artery `FJ2271`, basilic vein `FJ2270`, cephalic vein `FJ2272`, radial artery `FJ2294`, ulnar artery `FJ2310`), not downloaded. There are no arm nerves in release 4.0.

**Skin** (new rows only).
- **Dermis thickness** (`wang2023skin`, full, 189 adults; the paper's table says mm, the values are µm):

  | Site | Dermis (µm) |
  |---|---|
  | Volar forearm | 999 |
  | Dorsal forearm | 1,209 |
  | Anterior upper arm | 915 |
  | Posterior upper arm | 1,342 |

  Men are thicker, and people over 40 are 17–33 % thinner. Epidermis about 135 µm.
- **Moduli in vivo span 8 kPa to 4 MPa** with the method:

  | Method | Result | Source |
  |---|---|---|
  | Indentation | 8.3 kPa | `zahouani2009`, abstract |
  | Suction with ultrasound | 129 kPa, with 13.5 kPa pre-stress | `diridollou2000`, abstract |
  | Suction device (an index) | 1.6–3.9 MPa | `peperkamp2019`, full |
  | Excised back skin in tension | linear modulus 83 MPa, failure strain 54 % | `niannaidh2012`, abstract |

- R9 already recommends a two-layer, pre-stressed skin only when the arm meets external contact.
- **Atlas:** a whole-body skin layer, `FJ2810`, not downloaded. Its header gives a volume of 3,443 cm³. Over a body surface of about 1.8 m² (assumed) that is about 1.9 mm of mean thickness (computed here). So it is a layer with two surfaces, not a closed outer shell.

## 10. Atlas coverage and open 3D datasets

**BodyParts3D release 4.0.** Checked in its own part lists (`models/atlas/bodyparts3d/sources/isa_element_parts.txt`, `partof_element_parts.txt`) and archive listing (`audit/isa_archive_entries.json`), not guessed.

| Tissue | In release 4.0 | In this repository |
|---|---|---|
| Interosseous membrane of the right forearm | `FJ1476` (FMA23707) | yes |
| Flexor retinaculum of the right wrist | `FJ1471` (FMA40120); also the only mesh behind "investing fascia of right upper limb / forearm / wrist" (FMA58401, 58575, 58448) and "deep fascial system"; bounds 37 × 14 × 27 mm, at the wrist | yes |
| Brachial or antebrachial fascia as a sheet | no | — |
| Intermuscular septa, aponeuroses, common origins | no (tendons and aponeuroses are fused into the muscle surfaces, R4) | — |
| Bursae, fat pads, extensor retinaculum, tendon sheaths | no | — |
| Arteries and veins (axillary, brachial, deep brachial, radial, ulnar and their branches; axillary, brachial, basilic, cephalic, median cubital, median antebrachial, radial, ulnar veins) | yes, one or more files each (e.g. `FJ2271` brachial artery, 192 kB) | no (not downloaded) |
| Nerves of the arm (median, ulnar, radial, musculocutaneous, plexus) | **no**: release 4.0's nerves are cranial nerves only | — |
| Skin | one whole-body layer `FJ2810` (14 MB) | no |

**Open 3D datasets.** Agent D read each dataset's terms at the source. None segments the arm's deep fascia, septa, aponeuroses, retinacula, bursae or fat pads. The table ranks them by use for these tissues' shapes.

| Dataset (id) | What it holds for the arm | Subjects | Licence as stated | Commit? |
|---|---|---|---|---|
| MULTIS in vitro (`schimmoeller2020`, `multis-simtk`) | Whole-arm CT 0.6 mm and 3T MRI (T1, fat-suppressed) of cadaver arms. No tissue labels: the MRI label file opened holds marker-sized blobs | 9 donors, 39–65 y, per-donor age, sex, height, mass | CC BY 4.0 | yes |
| NLM Visible Human (`nlm-vhp-terms`) | Cryosections (male 1 mm, female 0.33 mm) of the body BodyParts3D was drawn from; fascia traceable in colour | 1 M, 1 F | NLM terms (no fee, credit required); not Creative Commons | owner to decide |
| SIO, Visible Human Male (`hohne2025sio`) | 1 mm labels: arm skin, lumped arm muscle, "unclassified tissue of the arm" (fat, fascia and vessels together), with aligned colour and CT | VHM | CC BY 4.0 | yes |
| Hamze forearm and IOM models (`hamze2020forearm`, `hamze2020iom`) | IOM as separate bands (CB, AB, DOAC, DOB, POC) with insertion landmarks, from insertion sites (not segmented) | 1 forearm; 5 cadaver forearms | CC BY 4.0 | yes |
| Carrillo IOM micro-CT (`carrillo2020data`) | Whole IOM STL with radius and ulna | 5 cadaver forearms | conflicting: CC BY 4.0 field, but "redistribution prohibited" in the text | no, until clarified |
| HRA skin reference organs (`browne2024hraskin`) | Whole-body skin surface; HRA vasculature stops at the subclavian (`browne2024hravasc`); no nerves | VHM, VHF | CC BY 4.0 | yes |
| Peshin carpal tunnel CAD (`peshin2023data`) | Median nerve, subsynovial connective tissue, 9 flexor tendons | 1 | CC BY 4.0 | yes |
| IT'IS Virtual Population (`itis-vip`) | Named arm arteries, veins and nerves (median, ulnar, radial, axillary, plexus), fat, skin, muscles; no fascia, septa, IOM or bursae | Yoon-sun F 26 y, Jeduk M 33 y | proprietary; no redistribution of data or derived works | no |
| VOXEL-MAN Upper Limb (`hohne2008voxelman`) | About 320 objects including arteries, nerves, tendons, ligaments (program only; labels not released) | VHM | CC BY-NC-ND 4.0 | no |
| ICRP 145 mesh phantoms (`icrp2020`) | Skin, residual soft tissue, muscle as one object; large arteries and veins as single merged objects reaching the hands | 2 reference adults | none stated | no |
| Z-Anatomy (`zanatomy-github`) | Hand-modelled display meshes; its public files name no arm fascia, septa, aponeurosis, bursae, nerves or vessels | — | CC BY-SA 4.0, some parts NC | no; visual cross-check only |
| Open3DModel, AnatomyTool (`open3dmodel-anatomytool`) | Reported (search snippet only) to include the arm septa, bicipital aponeurosis and bursae, hand-modelled on BodyParts3D | — | CC BY-SA (unverified) | no |
| Visible Korean (`visible-korean-ajou`) | Cryosections; 59 annotated upper-limb structures (abstract) | 1 M | no licence on the download page | no |
| MULTIS in vivo (`neumann2018`) | Not 3D: skin, fat and muscle thickness at 24 arm sites with indentation | 100 (50 M, 50 F) with demographics | CC BY 4.0 | yes |
| Reaching ultrasound (`pallareslopez2026`) | Not 3D: tracked points at the triceps–brachialis interface during reaching | 36 adults | CC BY 4.0 | yes |

The others recorded in the registry are of little use here:

- VHP-Female "Nelly" (`noetscher2021`): commercial.
- AustinMan (`austinman-voxels`): CC BY-NC-ND.
- TotalSegmentator (`wasserthal2023`): its open task gives skin and limbs only; its fat and muscle models are non-commercial.
- Chinese Digital Arm (`zhang2023cda`): no data released.
- Ultrasound sets of nerves and vessels: restricted or not read.
- LHDL: skeleton only.

**Reading (judgement).** For the shapes of the septa and fascia, the best route is to trace them on the Visible Human Male's colour sections, which are registered to BodyParts3D's subject, through SIO's labels. MULTIS's MRI then checks across nine donors with known size. Both need the owner's word on the NLM terms. Until then the sheets are built from the published descriptions (sections 2–4) and stated as constructed.

## 11. Variation for personalisation

What the sources give by age, sex and body size:

- **Fascia thickness.** `pirri2021` pools both sexes; posterior brachial fascia is thicker than anterior, and the forearm shows no regional difference. Thinner in lymphoedema (`pirri2024`). No age, sex or size effect on arm fascia was read.
- **Fascia lata.** Women have more transverse fibres (`otsuka2018`).
- **Bicipital aponeurosis.** No side or size effect (`joshi2014`; `snoeck2014`, abstract). Visibility is independent of sex and BMI (`konschake2017`).
- **Common extensor tendon** (`krogh2017`). Men are 0.18–0.39 mm thicker and the dominant arm 0.13–0.17 mm thicker. Thickness rises with weight, not age. Spurs rise from 23 % to 74 % with age.
- **Carpal arch.** Women's area under the TCL is 42–69 % of men's (`lakshminarayanan2019`). The TCL is stiffer with heavy hand use (`mhanna2016`).
- **Nerves.** Weak effects of age, height and weight (`fisse2021`). Radial nerve area correlates about 0.37 with height or weight, and men's is slightly larger (`chen2014radial`).
- **Radial artery depth.** Scales with arm circumference (`kim2015radial`).
- **Skin.** Men are thicker; over-40s are 17–33 % thinner (`wang2023skin`). The modulus doubles with age (`agache1980`, abstract).
- **Connective tissue in muscle.** Ageing stiffens rat epimysium by 98 % (`gao2008`). Not related to age or sex in human FCU (`debruin2014`).
- **Radial nerve position.** No effect of sex, BMI or arm girth (`dasilva2025rn`).

Every row's subjects are in `subjects/connective-tissue.toml`. Most septum and fascia sources are elderly cadavers: `choi2018` 84.5 y, `bonaldi2023` 54–89, `shan2019` 82.

## 12. Staged proposal for the tissue arm

Each stage is advice to the owner and a later modelling round. Nothing is changed by this report. Stages 1 and 2 are cheap and test the main hypothesis of I43 and I44: the bodies fold and pull behind the axis because they are held only at bone. Stages 3 and 4 are the expensive envelope. Costs are judged from the present tissue arm (5 and 8 mm lattices, contact between muscles 8–10 times slower than without), not measured, since nothing was run.

**Stage 1. Septa as extensions of the humerus.**

- **What.**
  - Construct the lateral and medial intermuscular septa as thin rigid sheets carried by the humerus. The sheets follow the supracondylar ridges from the epicondyles: the lateral one up to the deltoid insertion region and the crest of the greater tubercle (`wegiel2023`), the medial one up to the coracobrachialis insertion (`ferremartinez2023`). Each reaches outward to the boundary between the flexor and extensor bodies in the atlas pose. Thickness 1 mm (`tubbs2009`, abstract).
  - Extend the origin binding of brachialis, the medial and lateral heads of triceps, brachioradialis and ECRL to where their surfaces meet the sheet (Gray 1918; `tubbs2009`).
  - The sheet is rigid because the septum is about 1 mm of tissue as stiff as fascia, held along its whole length to bone **(judgement)**.
- **Check against measurement.**
  - I44: count the surface folds near the origins against the atlas pose.
  - I38: the sign of the moment of the ECRL and brachioradialis bodies.
  - A7: fixed-end forces against the line muscles.
  - Brachialis leverage (target 20–32 mm).
  - The septa's extents against the radial-nerve levels (`dasilva2025rn`, `theeuwes2017`) as landmarks.
- **Cost.** Low: builder geometry and binding only, no new material or solver; one rebuild and the existing tissue tests.
- **Data still wanted.** Septum width and outline (`tubbs2009`'s full text). Optionally, a trace on the Visible Human sections.

**Stage 2. The bicipital aponeurosis (with I45).**

- **What.** A tension-only anisotropic sheet from the distal short head and the long head's sling to the forearm fascia over pronator teres and FCR, ending on the proximal ulna. Until stage 3 exists, it ends on a constructed band bound to the ulna.
  - **Dimensions:** 4.5–6.2 cm long (`caetano2018`), 15.7–17.6 mm wide at its start, 21° to the tendon (`joshi2014`), 0.85 mm thick (`blasi2019`, abstract).
  - **Material:** the capsule's tension-only fabric from ligament round 3, with an aponeurosis fibre modulus. The candidates are porcine triceps aponeurosis, 44 MPa fibre modulus with toe to λ* 1.023 (`grega2020`), and the human calf, 164–323 MPa along (`shan2019`). Transverse stiffness should be 1/100–1/500 of the longitudinal. The value is analogue only until `ocran2025` is read.
- **Check against measurement.**
  - `snoeck2021` (7 cadavers, 40 N on biceps): the biceps' flexion lever arm with the sheet cut is 0.72 of intact (0.54 at mid-arc), and the supination lever arm 17 mm intact against 8 mm cut. Run the same cut in the model with the same load.
  - The direction of the effect beyond 80° against `miller2025` once it is read.
  - The 1D model can take the aponeurosis first as a second insertion path, to test the lever-arm claim cheaply before the body is built.
- **Cost.** Moderate: one new body using the existing fabric law and tie constraints; adds contact with pronator teres.

**Stage 3. The deep fascia as a sleeve.**

- **What.** An anisotropic membrane (two crossed fibre families, HGO-type) around the arm's two compartments and the forearm's three.
  - **Bound to bone:** at the epicondyles, the olecranon, the subcutaneous border of the ulna and the styloids (`pirri2026`), and to the septa of stage 1. It also receives the lacertus of stage 2 and the triceps' lateral expansion (`barco2017`).
  - **Thickness by site:** 0.60/0.61 mm anterior and 0.80/0.81 mm posterior in the arm, and 0.70–0.72 mm in the forearm (`pirri2021`).
  - **Constants:** fascia lata per-donor HGO constants (`bonaldi2023`, analogue).
  - **Sliding:** muscles slide inside it frictionlessly (friction 0.03–0.06 is the only proxy, `stredanska2024`), except where muscles arise from its deep surface in the proximal forearm.
- **Check against measurement.**
  - A8's thickness trend (`pappas2002`, `rudroff2008`).
  - Cross-sectional shapes of the arm against MULTIS MRI at matched sections.
  - A7 forces.
  - With the sleeve, fixed-end force must stay within 5 % of the line muscle. If the sleeve is too tight it will cost force, which `debruin2011`'s fascial share bounds only for spastic FCU.
- **Cost.** High:
  - A membrane element type, or thin solid layers on a fine lattice.
  - Contact of every muscle surface with the sleeve.
  - The sleeve must be laid on a skin-side surface the atlas lacks: either inset the arm's skin surface (FJ2810, to download) by the measured skin and fat thickness, or wrap the muscle bodies.
  - It needs stage 4 or the missing muscles (R10b), or it will hang slack over empty space.

**Stage 4. A filler between muscles.**

- **What.** Fill the remaining space inside the sleeve with a very soft, nearly incompressible solid. R9's fat value applies, μ about 0.5 kPa (sensitivity 0.1–3 kPa). Bond it to the sleeve and let it slide on the muscle bodies.
  - Where the vessels and nerves run (the medial bicipital groove along the medial septum) leave a channel. Its size is the summed cross-sections of section 9, about 1 cm² at mid-arm.
  - Fat pads in the olecranon, coronoid and radial fossae are part of this filler.
  - The missing elbow and forearm muscles (R10b), which are not filler, replace it where they are built.
- **Check against measurement.**
  - No empty space larger than one cube inside the sleeve.
  - A7 forces unchanged within 5 %.
  - The posterior fat pad's displacement into the olecranon fossa in extension (`kato2025`) as a qualitative check.
  - Relative sliding of mm order between neighbouring bodies (`zhao2024`, `langevin2011`).
- **Cost.** High: a large, very soft body with many contact surfaces. Its value is mostly in keeping free surfaces in place, which stages 1–3 may already do. Build it only if they leave I43's gaps.

**Stage 5. The interosseous membrane.**

- **What.** After I16 seats the forearm bones and the radius is free on the ulna (`ElbowOptions::radius_free`), add the IOM as tension-only bands with their measured attachments: central band, accessory band, DOAC and DOB (`carrillo2020`, `jang2021`, `noda2009`; the CC BY Hamze bands as a layout check).
  - Stiffness from `carrillo2020`: central band 43.5 N/mm, failure 188 N at 4.4 %.
  - Anisotropy from `stabile2004` (515 MPa along against 1.8 MPa across).
  - The atlas sheet `FJ1476` can serve as its surface.
- **Check against measurement.**
  - Hand load reaching the proximal radius: 75 % intact and 92 % cut (`pfaeffle2005`).
  - IOM share in varus against valgus (`yamazaki2026`, `markolf2000`, `shepard2001jbjs`).
  - The radial head's share at the elbow (`kahmann2023`, `asik2022`) with the IOM present.
  - The model also needs a path for load through the wrist.
- **Cost.** Moderate: line or fabric bands like the ligaments of round 1. It is not a fix for the radial share (section 5).

**Stage 6. When needed.**

| Item | When to build | Where to start |
|---|---|---|
| Common flexor and extensor origins and the forearm septa | with the forearm muscles (R10b) | stage 1's method, with `choi2018` and `otoshi2024` |
| Triceps aponeurosis as a sheet | if the relaxed lateral head stays too strong after R10b's architecture | `barco2017`, `grega2020` |
| Bicipitoradial bursa | as a frictionless interface, when the distal biceps tendon is its own body and the forearm rotates | `seiler1995` |
| Flexor and extensor retinacula, tendon sheaths | when the wrist moves | `FJ1471` exists; subsynovial tissue at 2.7 kPa shear |
| Skin | with R9's stage (b) | thickness by site from `wang2023skin` |
| Neurovascular bodies | as exclusion volumes only | section 9; the atlas's vessel meshes can be downloaded under CC BY 4.0 |

## 13. Gaps that would most change the proposal

1. **Septum outline, width and the share of fibres arising from it.** Tubbs 2009 and Won 2011 have them in closed full texts (10.3171/2009.3.JNS09140, 10.3171/2011.1.JNS10210). A trace on the Visible Human sections would also serve.
2. **The lacertus's material and force share.** Ocran 2025 is closed (10.1016/j.jmbbm.2024.106876). No in situ force measurement exists.
3. **Arm fascia mechanics in any form,** and human shear and friction between muscle and fascia.
4. **Footprint area of the common flexor and extensor origins.** Otoshi 2014 is closed (10.1007/s00276-013-1168-3).
5. **The IOM's load share by forearm rotation as numbers.** Markolf 1998 and Birkbeck 1997 are closed.
6. **Adult elbow fat-pad volumes; a healthy brachial artery diameter by sex and age.** Heiss 2023 and Holder 2021 were not read.

Open-access texts blocked from this host that should be retried:

- `miller2025` (10.1016/j.jbiomech.2025.112760)
- `yamamoto2025` (10.1016/j.jse.2024.11.023)
- `yamazaki2026` (10.1016/j.clinbiomech.2025.106742)
- `otsuka2018` (10.1016/j.jbiomech.2018.06.018)
- Raiteri 2018 (PMC5889624)
- Eng 2014 (Harvard repository copy)

## Commits

| Commit | Content |
|---|---|
| `0524e6c` | Deep fascia, septa, compartments and the tissue between muscles |
| `0fb2c7c` | Aponeuroses, epicondylar origins and the interosseous membrane; `joshi2014`, `snoeck2021`, `ono2024` read in full |
| `536e9e3` | Open 3D datasets and their terms |
| `fcad4b8` | Bursae, fat pads, retinacula, neurovascular bundles and skin |
| (this report) | The report |
