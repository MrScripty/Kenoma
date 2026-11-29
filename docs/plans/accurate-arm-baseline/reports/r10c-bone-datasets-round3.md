# Survey round 3: original 3D human bone datasets, any language, country, subject age or dataset age

Compiled 2026-11-16. This round adds to `reports/r10-bone-datasets.md` (round 1) and `reports/r10b-bone-datasets-round2.md` (round 2). Sources already listed there are not repeated, apart from updates marked "update".

Confidence marks:
- **V**: read at the official record, README, metadata file, data paper or the data file itself.
- **P**: partly checked; details marked "unverified" are secondary or from memory of the literature.
- **U**: secondary only.

"Capture" is the period when the data were acquired.

Downloaded files (inspected as data only) are in `scratchpad/dl-r3/`:
- ANSUR II and ANSUR 1988 male CSVs: column headers checked
- AI-Hub listing and description pages
- No archives were opened and no downloaded code was run

The helper scripts I wrote (`scratchpad/tools/scidb.py`; `remote_zip.py` from round 2) only read JSON and HTML.

## A. New 3D or volumetric bone sources, ranked by fit (subjects × age/sex/height/mass × 3D arm bone)

| # | Dataset (institution), URL | Capture | Subjects | Bones (arm?) | Modality, resolution | Segmented / raw | Per-subject metadata | Population | Licence / access | Key citation | Conf. |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | **MrOS, Osteoporotic Fractures in Men** (UCSF coordinating centre; US, Sweden and Hong Kong sites). https://mrosonline.ucsf.edu; NIA Aging Research Biobank | Baseline 2000–02; Visit 3 QCT; **Visit 4 (2014–16) XCT, i.e. HR-pQCT** | 5,994 US men aged ≥65; MrOS Sweden 3,014 | **Distal radius and tibia HR-pQCT** (V4 XCT SOP); hip and spine QCT; DXA; radiographs | HR-pQCT (~61–82 µm, unverified); QCT | Raw images plus derived measures | Age, **height, weight**, falls, fractures, extensive clinical data | Older community-dwelling men | MrOS Online: free registration plus DUA for tabular data. Images through an NIA Aging Research Biobank request (biobank page notes it is "under review"). Sweden: through the Gothenburg/Malmö/Uppsala investigators. | Orwoll et al., Contemp Clin Trials 2005; MrOS V4 XCT SOP (NIA ARB) | P |
| 2 | **ICRP Publication 110 adult reference phantoms** (ICRP; built by Helmholtz Munich / GSF from the "Golem" and "Laura" CT models) | Source CTs 1990s; published 2009 | 2: a 38-y male (~176 cm, 69 kg) and a female (~167 cm, 59 kg; age 43 unverified), rescaled to 176 cm / 73 kg and 163 cm / 60 kg | **Whole skeleton**, sub-segmented. ICRP-110 bone groups include humeri (upper/lower halves), ulnae and radii, hand bones, clavicles and scapulae (unverified at file level). | Voxel phantoms (~2.1×2.1×8 mm male, ~1.8×1.8×4.8 mm female, unverified) | Segmented label volumes | Age, sex, original and reference height and mass | German adults | Supplementary data to ICRP 110, also redistributed in the Geant4 example `ICRP110_HumanPhantoms`. Research use. | ICRP 110, Ann ICRP 39(2), 2009 | P |
| 3 | **GSF / Helmholtz Munich voxel family**: Baby, Child, Golem, Donna, Helga, Irene, Frank, Visible Human, Laura, Katja, Klara | 1990s–2000s | ~12 individuals. Golem 38 y M 176 cm 68.9 kg; Irene 32 y F 163 cm 51 kg; Donna 40 y F 170 cm 79 kg; Helga 26 y F 170 cm 81 kg (to mid-thigh); Frank 48 y M (torso/head); VH 38 y M 180 cm 103 kg (to knees); Baby 8 weeks (post-mortem); Child 7 y | Whole or partial body, arms included in the whole-body models | Clinical CT (living patients, except Baby) | Segmented voxels | Age, sex, height, weight | German patients | Distributed by Helmholtz Munich on request (terms unverified) | Petoussi-Henss & Zankl et al., Phys Med Biol 2002 (unverified) | P |
| 4 | **Bologna DHOC radius micro-CT on MorphoSource** (Univ. Bologna BiGeA; H2020 MSCA "BABY PACE"). **Update**: round 1 said this collection had no upper limb. | Scanned 2020–23; people died late 19th–20th c. | **44 media**: distal radial metaphyses of non-adults (IDs like `BO_19_F_nad`); plus distal femora | **Radius** (distal metaphysis) | Micro-CT volume series | Raw volumes | Sex in the ID; documented age at death in the collection records (Belcastro 2017; Sorrentino 2025) | Italian children (documented collection) | CC BY-NC 4.0, **restricted download** (MorphoSource request) | Colombo et al., AJBA 2022, doi:10.1002/ajpa.24514 | V (record) |
| 5 | **Other MorphoSource Homo sapiens arm media** (Italian museum and archaeology labs: Museo di Archeologia Ligure, Museo Archeologico del Finale, Sapienza / Florence anthropology, Chieti; NMHM; ICREA Catalonia) | Mostly 2015–2025 scans of archaeological bones | MorphoSource API (2026-11-16): humerus 197, radius 96, ulna 99, scapula 24, clavicle 32, metacarpal 54 | Humerus, radius, ulna, scapula, clavicle, metacarpals | Mostly structured-light meshes; some micro-CT | Meshes / volumes | Usually catalogue only; age and sex estimated, not documented | Archaeological Italians and others | Per-media MorphoSource agreements; many restricted | MorphoSource API query | V (counts); metadata P |
| 6 | **AI-Hub Korea**, health and anthropometry sets (NIA Korea / MSIT). https://www.aihub.or.kr | 2020–2022 | #232: CT of **3,000 healthy Koreans** (801,176 DICOM) with muscle and fat masks. #560: **1,000 adults** with 3D body scans (OBJ/PLY) plus 36 measured dimensions including height and weight. #71541: 530 adults × 20 poses, 10,600 3D scans with BMI, sex and age band. | #232: anatomical coverage not stated (probably abdominal L3; no bone labels). #560 and #71541: body surface only. **No upper-limb bone CT found.** Also listed: foot/ankle weight-bearing CT (#71724), cervical-spine CT (#71684), lumbar X-ray BMD (#481, 25,677 images with age and sex). | CT / 3D scan | Masks (#232) / meshes | #232: sex and age statistics (per-subject fields unverified). #560: sex, age, height, weight. #71541: sex, age band, BMI. | Korean adults | AI-Hub account. Health data only through the online or offline "safe zone" (no download). Eligibility of non-residents unverified. | AI-Hub pages #232, #560, #71541 | V (pages) / P (access) |
| 7 | **SUPERB** (Sahlgrenska / Univ. Gothenburg, Lorentzon group) | 2013–2016 baseline | ~3,000 women aged 75–80 (2,307 with complete HR-pQCT) | **Non-dominant distal radius** and tibia HR-pQCT; DXA | HR-pQCT (XtremeCT II, 61 µm, unverified) | Raw plus derived | Age, height, weight, fractures | Swedish older women | Collaboration only; no public portal found | Lorentzon group papers (citation unverified) | P |
| 8 | **CaMos HR-pQCT** (Calgary; Saskatoon; McMaster coordination) | 2006–2010s | 866 adults in the Calgary normative cohort, plus a Saskatoon postmenopausal cohort | Distal radius and tibia | HR-pQCT 82 µm (XtremeCT I) | Raw plus derived | Age, sex, height, weight | Canadian adults | CaMos data-access committee; no public portal found | Burt et al., JBMR 2016, doi:10.1002/jbmr.2873 | P |
| 9 | **Shape Up! Adults / Kids** (Univ. Hawaiʻi Cancer Center, UCSF; Shepherd) | 2016–2019 | ~720 adults planned (plus a children's study) | Whole-body **DXA** (2D bone) paired with **3D optical body scans** | DXA (Hologic), 3D optical scans (Fit3D, Styku) | Raw | Age, sex, ethnicity, height, weight, body composition | US multi-ethnic | Request from the investigators (no portal found) | Ng et al., AJCN 2019 (unverified); Maskarinec et al., AJCN 2023 | P |
| 10 | **Kyoto Collection** of human embryos and fetuses (Kyoto Univ. Congenital Anomaly Research Center) | Specimens 1960s on; imaging 2000s–2020s | >44,000 specimens. Imaged subsets, e.g. 36 specimens in a shoulder-girdle study (Carnegie stage 16 to CRL 225 mm). | **Shoulder girdle, humerus**, femur, pelvis (embryonic/fetal) | Phase-contrast X-ray CT, 1.5/2.35/7 T MRI, histology | Raw plus study segmentations | Carnegie stage, CRL, sex for some | Japanese embryos and fetuses | Collaboration only; old "BIRD" database at bird.cac.med.kyoto-u.ac.jp (status unverified) | e.g. PLoS One 2019, doi:10.1371/journal.pone.0221569 | P |
| 11 | **Fetal limb micro-CT** (Imperial College London) | Scanned ~2010s–2024 | 35 fetal skeletons (~4–9 months gestation) | **Humerus** and femur trabecular bone | Micro-CT | **Images not released**; per-volume morphometrics in supplementary tables S1–S2 | Gestational age (maternal testimony) | Historical fetal collection | Article CC BY 4.0 (tables only) | Sci Rep 2024, doi:10.1038/s41598-024-67566-w | V (data statement) |
| 12 | **HR-pQCT demo images** (UCSF, Burghardt; Bonaretti) | ~2010s | 2 scans plus `subjects_data.csv` | Distal radius or tibia (unverified which) | HR-pQCT .ISQ | Raw | In the CSV (fields unverified) | — | CC BY-NC-SA 4.0, open | doi:10.5281/zenodo.4073082 | V (record) |

### Closed or proprietary 3D leads found this round

- **Stryker SOMA**: large proprietary CT bone library (hip, knee, trauma, shoulder), stratified by age, sex, BMI and ethnicity. Closed. Schmidt et al., Surg Technol Int 2018. P.
- **AO Development Institute CT bone database** (Davos): "may be accessible to research institutes on request". Messmer et al., J Digit Imaging 2007;20:17–22. U.
- **Erasmus MC paediatric radius/ulna CT** (TU Delft MSc thesis, de Vries 2024): 117 radii and 116 ulnae, ages 4–18, plus follow-ups. Not released.
- **Glenoid bone-loss CT** (Duke, arXiv:2511.14083; 81 patients, 2013–2023): the announced GitHub repository (Edenliu1/Auto-Glenoid-Measurement-DL-Pipeline) returns 404. Closed for now.
- **FEMHALS** (Bern; 94 femora from 47 donors aged 57–96, with age and sex): femur only; Zenodo restricted.
- **Japanese PMCT**: internal and ethics-approved only (Hiroshima, Tohoku–Shimane–Tsukuba projects).
- **Japanese KAKEN**: shoulder CT of 80 healthy Japanese (160 shoulders), not released.
- **Thai PMCT** (Prince of Songkla, Chiang Mai): scapula stature studies (doi:10.1186/s41935-024-00413-1; doi:10.31584/jhsmr.20241118). No data release.
- **Iran**: CT scapula (259 adults) and vertebra stature studies. No release.
- **Turkey**: clavicle MDCT thesis (İzmir). No release.
- **China**: Sichuan clavicle CT (300), sternum, proximal humerus symmetry studies. No release.
- **Brazil / Latin America**: no PMCT datasets found. Chile's COSS documented skeletal collection (1,635 individuals; age and sex documented for 1,198) has no 3D.

## B. Older, tabular and 2D sources (no 3D bone, but per-subject arm or skeletal data with demographics)

| Source | Capture | Subjects | Arm / bone content | Metadata | Access | Conf. |
|---|---|---|---|---|---|---|
| **ANSUR II** (US Army Natick). CSVs at tools.openlab.psu.edu/publicData/ | 2010–2012 | 4,082 men, 1,986 women | **acromion-radiale length, radiale-stylion length**, shoulder-elbow length, forearm-hand length, hand length and breadth, biacromial breadth, span, wrist and forearm circumferences | Gender, age, measured stature, weight (in hectograms despite the `weightkg` name), self-reported height and weight, ethnicity | Public CSV, no registration | V (headers read) |
| **ANSUR 1988** (US Army Natick), same host | 1987–88 | 1,774 men, 2,208 women | ACR-RADL_LNTH, RADIALE-STYLION_LNTH, forearm-hand length, hand length, wrist-to-thumb-tip, etc. (132 columns) | Stature, weight; sex by file. **No age column in the public CSV.** | Public CSV | V (headers read) |
| **AIST Japanese body-dimension database 1991–92** (AIST Digital Human Research Center). https://www.airc.aist.go.jp/dhrt/91-92/ | Men Jul–Aug 1991, women Jul–Aug 1992 | 521: 217 young men, 204 young women, 50 older men, 50 older women | 251–254 items, including 18 upper- and lower-limb lengths | Age, sex, stature, weight | **Individual data free** by e-mail request plus a signed consent form; summary statistics open | V |
| **AIST hand-dimension data** | ~2000s | n not stated | 91 hand items | — | Summary statistics only; no reproduction without permission | P |
| **Dempster 1955**, WADC TR 55-159 (Univ. Michigan for USAF), AD0087892; PDF (71 MB) on IIT Contrails | ~1953–55 | 8 elderly male cadavers (52–83 y, unverified) plus living subjects | Per-cadaver segment masses, volumes, CoM, **link (joint-centre) lengths of arm segments**, joint ranges | Age, stature, body mass per cadaver (unverified) | Public domain report | P |
| **Clauser et al. 1969**, AMRL-TR-69-70, AD0710622 (also NASA CR) | 1967–68 | 13 male cadavers | Per-specimen anthropometry using **bony landmarks**; segment mass, volume, CoM (14 segments) | Age, stature, weight per specimen (unverified) | Public domain (DTIC) | P |
| **Chandler et al. 1975**, AMRL-TR-74-137, DTIC ADA016485 | ~1973–74 | 6 male cadavers (unverified) | Segment inertia tensors, CoM, segment anthropometry | Per-specimen anthropometry | Public domain (DTIC) | P |
| **McConville et al. 1980** (AFAMRL-TR-80-119; 31 men) and **Young et al. 1983** (FAA; 46 women) | 1970s–80s | 31 / 46 living adults | Stereophotometric segment volumes and inertia | Anthropometry | Public domain reports; per-subject tables unverified | U |
| **Zatsiorsky–Seluyanov gamma-scan series** (Moscow) | ~1979–83 | 100 men, 15 women | Segment mass, CoM, inertia | Group regressions only; **no per-subject release** (de Leva 1996) | Russian publications | P |
| **Goldman Osteometric Data Set** (Auerbach, UTK). https://web.utk.edu/~auerbach/GOLD.htm | Measured ~2000s on Holocene skeletons | 1,538 skeletons, worldwide | **Humerus, radius**, femur, tibia, pelvis breadths and lengths | Sex; estimated stature and body mass | Free download (CSV/XLS); author asks users not to redistribute | P (site reset during this check) |
| **Hamann-Todd Osteological Collection records** (Cleveland Museum of Natural History) | Cadavers 1912–1938 | >3,000 skeletons | >70 measurements, radiographs, photographs | **Cadaver height, weight**, age, sex, race, cause of death | Research request to the collections manager | P |
| **AAOF Craniofacial Growth Legacy Collection** (Bolton-Brush, Burlington, Denver, Fels, Forsyth, Iowa, Mathews, Michigan, Oregon). aaoflegacycollection.org | 1930–1985 | Thousands of children; ~500 **hand-wrist radiographs** plus >10,000 cephalograms | Hand-wrist (2D) | Age, sex; height and weight in records (online availability unverified) | Free online for researchers | P |
| **Fels Longitudinal Study** (Wright State Univ.) | 1929–present | 1,240 children, 19,283 left hand-wrist radiographs | Hand-wrist (2D) | Serial height, weight, body composition | Collaboration | P |
| **BMDCS**, Bone Mineral Density in Childhood Study (NICHD; 5 US centres) | 2002–2010 | 2,014 children aged 5–19, annual for up to 7 years | **Forearm (1/3 radius)**, spine, hip and total-body DXA | Age, sex, ethnicity, height, weight, Tanner stage | NICHD DASH request | P |
| **SOF**, Study of Osteoporotic Fractures (UCSF) | 1986–2017 | ~9,700 older women | **Distal forearm and hand radiographs**, DXA | Age, height, weight | SOF Online / NIA ARB, no commercial use | P |
| **Indian femur DXA** (Mendeley, doi:10.17632/kys6x6wykj.1) | ~2024 | 700 (350 M, 350 F), aged 25–85 | Femoral neck (not arm) | Age, sex, height, weight, BMD | Mendeley, open | P |
| **NASA Anthropometric Source Book** (RP-1024) and **USAF 1967 survey** | 1950s–70s surveys | Many | Summary tables; per-subject USAF 1967 data not found | — | NTRS (public) | U |
| **CAESAR** (USAF / SAE / TNO) | 1998–2000 | ~4,400–5,000 civilians (US, NL, IT) | 3D body surface scans plus ~40 measures and 73+ landmarks (no bone) | Age, sex, height, weight | Sold by SAE (paid) | P |

## C. Round-2 leads followed up

- **MPI humerus plate per-bone metadata**: still unknown. The download needs sign-in, so it was not attempted.
- **Glenoid 91-patient set**: repository 404 (see section A, closed leads).
- **ICPSR 2581, Healthy-Total-Body-CTs hand coverage, NLST height/weight**: not resolvable without registration or full downloads; left as round 2 stated.
- **Digital Korean (KISTI)**: no new information. AI-Hub has no successor upper-limb skeleton set.
- **Bologna DHOC**: now has upper-limb media (radius micro-CT, section A #4), which corrects round 1.

## D. Searches with no usable result, recorded so they are not repeated

| Venue | Terms or route tried | Result |
|---|---|---|
| China Science Data Bank (API) | humerus CT, 肱骨, 骨骼 CT, 上肢, 骨龄, 全身 CT, 数字人, 骨质疏松 CT, 人体测量 | Only the ENHANCE.PET mirror; no human bone datasets. 骨龄 returned 0. |
| CNKI-indexed papers (web) | Chinese terms | Clavicle (Sichuan, 300 CT), sternum (160), proximal humerus (clinical) studies; no data. |
| Japanese J-STAGE / KAKEN / web | 死亡時画像診断, 骨 CT データベース | Institutional PMCT only; BodyParts3D (round 2) is the only open Japanese bone mesh. |
| AI-Hub Korea | Korean keyword sweep (손, 손목, 어깨, 팔, X-ray, 골절, 전신, 인체, CT, 소아, 성장, 노인, 골다공증, 3D, 뼈, 골격, 근골격, 골연령, 골밀도) | Section A #6; no arm-bone sets. |
| Russian (web) | КТ скелета, плечевая кость | Nothing. |
| Persian, Turkish, Thai, Polish, German, Spanish, Portuguese (web) | Native terms | Only papers; listed in section A closed leads. |
| IndiaAI / AIKosh (web) | CT bone | Nothing found (portal not browsed directly). |
| Zenodo API | HR-pQCT, XtremeCT, pQCT radius, fetal, neonate, children bone CT, anthropometric survey, body scan DXA | Section A #12 only; Ludwig Boltzmann radius micro-CT entries are abstracts, not data. |

Not searched this round: Arabic, Hindi, Indonesian, Czech and Italian native-language web; J-STAGE Data and NBDC portals directly; Brazilian and EU national open-data portals directly.

## E. Gaps after three rounds

1. **Large open distal-radius HR-pQCT with height and weight does not exist publicly.**
   - All cohorts (MrOS, SUPERB, CaMos, SOF/BMDCS-type) are application or collaboration only.
   - MrOS is the most accessible: free online tabular data, images by biobank request.
2. **Old work gives per-subject arm data, but as segment lengths and inertia, not bone shape.** ANSUR II (6,068), ANSUR 1988 (3,982), AIST 1991–92 (521) and the cadaver series (Dempster 8, Clauser 13, Chandler 6) give per-subject arm segment lengths from bony landmarks (acromion, radiale, stylion) with stature and weight. That suits the 1D layer and the length-vs-stature priors, but none has 3D bone shape.
3. **Single-subject segmented whole skeletons with age, height and mass** (ICRP 110, the GSF family, round 2's IT'IS models) give arm-bone templates across ages, but n is tiny.
4. **Foetal and child 3D arm bone is almost absent in open form.**
   - Open: Bologna DHOC radius micro-CT (restricted download) and SVAD tables (round 2).
   - Closed: Kyoto Collection, Imperial fetal micro-CT and the Erasmus MC paediatric radius/ulna CT.
5. **Asia and the Global South.** Native-language searches found only papers. National platforms (AI-Hub, ScienceDB, J-MID) hold no upper-limb bone 3D sets, or are restricted to domestic secure access.
6. **Industry libraries** (Stryker SOMA, AO, Medacta) hold the largest shoulder and forearm CT collections but are proprietary.

## F. Suggested next actions (owner decisions; nothing was registered for)

1. Download the open tabular sets now: ANSUR II and ANSUR 1988 CSVs, and the Goldman data set. Request the AIST 1991–92 individual data (free, consent form).
2. If HR-pQCT radius shape matters, apply to MrOS (registration plus DUA for MrOS Online; NIA ARB for images).
3. For arm-bone templates of known height and mass, get the ICRP 110 phantoms (Geant4 example data).
4. Ask Bologna for the restricted radius micro-CT downloads: an open-science request through MorphoSource.
