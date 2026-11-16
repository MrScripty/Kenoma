# Survey round 2: 3D human bone datasets with per-subject age, sex, height and mass

Compiled 2026-11-16. This round adds to r10-bone-datasets.md (29 sources) and does not repeat it, apart from the follow-ups in section B.

Confidence marks follow round 1:
- **V**: read at the official record, README, metadata file or data paper.
- **P**: partly checked; the details marked "unverified" are secondary.
- **U**: secondary only.

Downloaded files (inspected only as data) are in `scratchpad/dl-r2/`:
- SVAD CSVs
- QUADRA_HC `Demographics (All).xlsx`
- TotalSegmentator v3 `meta.csv`
- Horbaly README

The QUADRA_HC and TotalSegmentator files were pulled out of their multi-GB zips with HTTP range requests, using my own reader in `scratchpad/tools/`. No code from any download was run.

## A. New sources, ranked by fit (many subjects + age/sex/height/mass + 3D bone including the arm)

| # | Dataset (institution), URL | Subjects | Bones (arm?) | Modality, resolution | Segmented / raw | Per-subject metadata | Population | Licence / access | Key citation | Conf. |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | **SVAD released indicator tables** (Univ. Nevada Reno, Stull & Corron). US table: doi:10.5281/zenodo.5193208. Country tables: zenodo 7668537 (Brazil), 7668568 (France), 7668608 (Taiwan), 7668587 (Netherlands), 7668415 (Angola), 7668554 (Colombia) | US 1,317; Brazil 499; France 576; Taiwan 657; Netherlands 214; Angola 187; Colombia 30 (ages 0–22) | **Humerus, radius, ulna** (HDL/RDL/UDL diaphyseal length, plus proximal, midshaft and distal breadths), femur, tibia, fibula; epiphyseal fusion; dental. Arm lengths are filled for ~560–585 US rows (mostly left side), ~40–80 French, and few elsewhere. | Measured on CT-derived 3D surfaces (US: NMDID full-body CT) | Measurements only. The 3D surfaces themselves are not deposited. | SEX, agey (decimal years). **US rows carry the NMDID_identifier**, so they can be joined to NMDID living height and weight (needs NMDID access). | Living and deceased children in 7 countries | CC BY 4.0, open | Stull & Corron 2022, doi:10.3390/forensicsci2010003 | V |
| 2 | **Bakeng se Afrika Digital Skeletal Repository** (Univ. Pretoria, Forensic Anthropology Research Centre; Erasmus+). https://repository.africarxiv.org/handle/1/5371 | ~3,400 micro-XCT scans from 3 collections: Pretoria Bone Collection, Human Osteological Research Collection, Kirsten Collection | **Humeri, radii, ulnae, hands**, crania, mandibles, maxillary dentition, os coxae, femora, patellae, calcanei, vertebrae, ribs (complete and partial) | Micro-XCT (Nikon XTH 225 ST); voxel size by element (not stated) | Raw and reconstructed volumes | Collection records presumably give age, sex and population group (unverified); stature not stated | 20th-century South Africans | Enquiry to forensicanthro@up.ac.za; institutional ethics approval required; tiered access with a UP data-use agreement. AfricArXiv record gives the default licence as CC BY-NC-ND. | l'Abbé, AfricArXiv 2024, HAL hal-04938222 | P (UP pages return 403) |
| 3 | **MPI-IS Humerus Plate dataset** (Max Planck IS Tübingen, Med. Univ. Graz, Inria). https://humerusplate.is.tuebingen.mpg.de | 97 humeri. Group A: 54 FARO laser scans from the Hamann-Todd collection (25 F, 29 M; 50% Black, 50% White; aged 17–45). Group B: 43 CT scans of Graz body donors. | **Whole humerus** (left humeri mirrored to right) | Laser surface scans; CT | Meshes, released "for research purposes" with plate models and code | Paper reports sex, ancestry and age for group A. Whether per-bone metadata ships with the download is unverified (download needs sign-in). | US historic cadavers (Cleveland); Austrian donors | Free registration. Licence (read): single-user, **non-commercial only, no redistribution**, MPG owns copyright. | Keller et al., MICCAI 2023, pp. 487–496 | V (paper and licence); per-file metadata unverified |
| 4 | **IT'IS Virtual Population (ViP)** (IT'IS Foundation, Zürich). https://itis.swiss/virtual-population | ~15 whole-body models (Duke 34 y, Ella 26 y, Fats 37 y / 119 kg, Glenn 84 y, children Thelonious 6 y, Billie 11 y, Athena 3.5 y, Korean Jeduk and Yoon-sun, etc.), plus a 12-hand ViP Hand Library | Whole body, including arms and hands | MRI of healthy volunteers (Athena adds CT); ~0.5–1 mm (unverified) | Tissue-segmented CAD models. Whether each bone is a separate object is unverified. | Sex, age, **height, weight, BMI** per model (e.g. Ella 1.63 m / 57.3 kg) | Swiss, Korean and other volunteers | Virtual Family V2.x free except a handling fee. V3/V4 need a Sim4Life licence or custom quote. Academic and commercial licences exist. | IT'IS ViP pages; Gosselin et al. 2014, doi:10.1088/0031-9155/59/18/5287 | P |
| 5 | **Duke XCAT / XCAT-3.0 phantom library** (Duke CVIT). https://xcat-3.github.io, https://cvit.duke.edu/resources/ | >2,500 CT-derived phantoms (XCAT-3.0); earlier libraries of 58 adults and 56 paediatric | Up to 140 structures, including bones (arm coverage unverified; many source CTs are chest–abdomen–pelvis) | Fitted to patient CT | Voxel and surface phantoms | Earlier libraries matched to height and weight (ICRP-89 percentiles for children). XCAT-3.0 demographics unverified. | Duke patients | On request from Duke CVIT; terms not stated | Segars et al., Med Phys 2013; arXiv:2405.11133 | P / U |
| 6 | **PIANO hand MRI dataset** (ShanghaiTech). https://github.com/reyuwei/PIANO_mri_data | 50 volumes released (part 1) out of 200 scans from 35 subjects in 50 poses | **All hand bones** (20-bone template); NIMBLE adds muscle masks | 3T MRI T1, 0.4×0.4×1 mm | Bone masks and 25 joint annotations; meshing script | **None released** | Chinese adults | Repository licence Apache-2.0; Google Drive downloads | Li et al., IJCAI 2021, doi:10.24963/ijcai.2021/113 | V (no demographics) |
| 7 | **csg-dataset** (National & Kapodistrian Univ. Athens, Bertsatos). https://github.com/pr0m1th3as/csg-dataset; 1-person mesh demo at doi:10.5281/zenodo.6614647 | 518 adults (Athens, Crete and Granada reference collections); 3,618 bone "digital twins" | **Humerus, ulna**, femur, tibia (left and right) | Photogrammetry, 0.02 mm (demo) | Cross-section polygons and CSG properties at 20–80% of length. Meshes not released except the 8-bone demo. | Sex, age at death; no stature | Modern Greeks and Spaniards | CC BY 4.0 | csg-toolkit; Zenodo above | V |
| 8 | **Longitudinal-CT** (Univ. Hospital Tübingen). doi:10.57754/FDAT.75kj1-64747 | 300 melanoma patients, 600 CTs (baseline and follow-up) | Whole-body staging, **arms raised above head**; arm coverage varies | CT, 3 mm | Raw (tumour masks only) | Age (19–89), sex; no height or weight | Living, Germany | CC BY (per data paper), FDAT repository | Gatidis et al., Sci Data 2026, doi:10.1038/s41597-026-07466-y | V |
| 9 | **autoPET PSMA-PET/CT** (LMU Munich). TCIA DICOM; NIfTI on fdat.uni-tuebingen.de | 597 studies, 378 men | Skull base to mid-thigh; humerus and scapula partly in view | PET/CT, diagnostic CT | Raw (lesion masks only) | TSV: age, scanner, tracer, contrast. Body weight in DICOM headers (unverified). | Living prostate-cancer patients | Public TCIA and FDAT | Jeblick et al., Sci Data 2026, doi:10.1038/s41597-026-07821-z | V (abstract); weight P |
| 10 | **INSPECT** (Stanford AIMI / Shah lab). https://som-shahlab.github.io/inspect-website | 23,248 CTPA studies, 19,402 patients | Chest: **clavicle, scapula, proximal humerus** | CTPA | Raw plus reports | Structured EHR (demographics, diagnoses, vitals). Height and weight in the vitals are unverified. | Stanford patients, 2000–2021 | DUA, non-commercial research. Partial release (images); EHR due on Redivis. | Huang et al., arXiv:2311.10798 | P |
| 11 | **Shoulder SSM/SDM** (Western Univ., Willing lab). https://simtk.org/projects/shoulder-ssdm | 75 cadaveric shoulders | **Humerus, scapula** (shape and density) | CT | Statistical models plus MATLAB code only; no individual meshes | Paper relates the PCs to sex and age (cohort mean 73 y, 172 cm); per-subject values not released | Cadavers, Canada | SimTK download, "Creative Commons ANC" use agreement | Soltanmohammadi et al., J Biomech Eng 2020;142(12) | P |
| 12 | **QUADRA_HC**: round-1 item, now verified (see B) | 48 | Head to mid-thigh; MOOSE "Peripheral-Bones" masks per scan | PET/CT | Masks | Sex, **height**, age, **weight and BMI at test and retest** | Healthy Austrians | CC BY 4.0 | doi:10.1038/s41597-025-05997-4 | V |
| 13 | **J-MID**, Japan Medical Image Database (Japan Radiological Society, Juntendo, 10 university hospitals) | 1.65 M cases, 534 M images (2024) | Any region (CT/MR) | Clinical CT and MR | Raw plus reports | Unverified | Japanese patients | Portal for project members; eligibility of non-Japanese users unknown | Juntendo Med J 2025 (PMC12257222) | P |
| 14 | **NAKO MRI** (German National Cohort). https://transfer.nako.de | ~30,000 baseline (2014–19), ~19,000 first re-exam, ~12,000 invited from 2024 | Whole-body Dixon VIBE, HASTE, hip PD-FS, spine T2. **No dedicated arm or hand sequences**; humerus only partly in view. | 3T Skyra, identical scanners | Raw (DICOM/NIfTI) | Full cohort phenotypes, including anthropometry | Living Germans aged 20–74 | TransferHub application, Use & Access Committee, contract; fees under the "Costs and fees" section of the use-access policy (amount not seen) | NAKO TFS-Info-02c v1.2 (29 Jan 2026) | V (MRI content); fees U |
| 15 | **SHIP** (Univ. Greifswald) | ~several thousand whole-body MRI (count unverified) | Whole body | 1.5T MRI | Raw | Cohort anthropometry | Pomerania, Germany | Not public (consent); FVCM application plus a separate MRI project application | FVCM Nutzungsordnung | P |
| 16 | **MIDRC** (RSNA/ACR/AAPM) | >100k imaging studies (mostly chest X-ray; CT counts not found) | Chest | CR/DX/CT | Raw | Age, sex, race, ethnicity; no height or weight seen | US COVID-era patients | Registration; non-commercial or commercial agreement | Whitney et al., JMI 2023, doi:10.1117/1.JMI.10.6.061105 | P |

### Two-dimensional or tabular sources, useful for the 1D layer and growth (not 3D bone)

| Dataset | Subjects | Bones | Metadata | Access | Conf. |
|---|---|---|---|---|---|
| **Digital Hand Atlas** (USC IPILab), https://ipilab.usc.edu/BAAweb | 1,390 left-hand radiographs, ages 0–18, Asian / Black / White / Hispanic | Hand and wrist (2D) | Race, sex, chronological age, Tanner stage, **height, weight, trunk height**, two bone-age reads | ~7 GB Google Drive download or request form; licence not stated | V (fields); count from Gilsanz/Zhang, Radiology 2009 |
| **NHANES whole-body DXA** (CDC), e.g. DXX_J 2017–18 | 4,336 scans in 2017–18 (ages 8–59); further cycles 1999–2006 and 2011–2018 | **Left and right arm** BMC, bone area, BMD, lean, fat (2D DXA regions) | Joins to demographics and body-measures files (age, sex, ethnicity, **height, weight**) | Public download | V |
| **RSNA Pediatric Bone Age 2017** | ~14,236 hand radiographs | Hand (2D) | Sex, bone age | Non-commercial with attribution | P |
| **GRAZPEDWRI-DX** (Med. Univ. Graz), figshare 14825193 | 6,091 children, 20,327 images | Wrist and distal forearm (2D) | Age, sex | Open (Nagy et al., Sci Data 2022, PMC9122976) | P |
| **ICPSR 2581 Forensic Data Bank** (Jantz & Moore-Jansen) | US forensic cases 1962–1991 | Clavicle, scapula, **humerus, radius, ulna** measurements | Sex, age, ancestry; forensic stature for some (unverified) | ICPSR | P (page 403) |
| **Copenhagen PMCT (Diaphysator)**, doi:10.5281/zenodo.2593489 | PMCT sample, size unverified | Femur and tibia cross-sections only | Body mass and composition (AJPA 2018) | CC BY 4.0 | V (record) |

### Small or single-subject arm and hand items (low priority)

- **ULB / ISB CT data** (Van Sint Jan): humerus (3 scans), scapula, clavicle and finger CT. ISB members only; free for science; no demographics. V.
- **OpenHands** (Southampton): 10 right hands, CT, finger-bone SSM. The data deposit (doi:10.5258/SOTON/D2894) is a PCA spreadsheet only; code at github.com/abel-research/OpenHands. P.
- **Forearm models** (zenodo 3725911, 3728255): 5 cadaveric forearms; radius, ulna, interosseous membrane; no demographics. P.
- **Digital human forearm and hand**: 1 cadaver, 7T MRI plus CT, open (PMC6183001). P.
- **Modern Human Articular Landmarks** (zenodo 7838110): 200 adults; humerus, ulna, scapula landmarks from CT; **no demographics in the record**. V.
- **VERA 2.0 / Basel-Spitalfriedhof hand bones** (Karakostis): documented 19th-century collection; Zenodo holds entheseal area measurements, not meshes. V (record).
- **Hand bones** (Scan-the-World, zenodo 21244925): single CT-derived hand, CC BY-NC-SA, no metadata.

### Checked, closed or not released

- **e2h-CT** (Turkey; Güven et al., arXiv:2605.16980): 1,271 elbow-to-hand CTs. No release or demographics stated. U.
- **MEDACTA shoulder** (607 CT plus STL): company data; not public.
- **KU Leuven full-body CT** (150; Dauwe; used for the Leuven/Utrecht humerus SSM, MDPI Bioeng 2023): no release found.
- **AAPM TG-430 whole-body CT** (zenodo 20720947, 120 scans): restricted to committee members.
- **TUM CT body charts** (Radiol AI 2026, >200k CTs, 104 structures): no data release.
- **Glenoid bone-loss set** (91 patients, arXiv 2511.14083): GitHub release announced; not checked.
- **VAKHUM** (ULB, EU project): no live data portal found. The surviving ULB CT is the ISB item above.
- **Musculoskeletal Atlas Project** (Auckland): released meshes cover the lower limb only (26 subjects). The upper-torso MRI workflow (110 participants, Pan et al., CBM 2022) has no released data.
- **BodyParts3D**: built from NICT "TARO" whole-body MRI (2 mm voxels, one adult Japanese male; TARO is commonly given as 22 y, 1.73 m, 65 kg, unverified). CC BY 4.0 meshes. Single subject.
- **Muscle-volume MRI cohorts** (Holzbaur 2007, n=10; Saul 2015, n=10; Vidt 2012, n=18 older adults): no public bone data found.
- **No public 3D bone release found** for:
  - Texas State, UTK Bass, Maxwell and other donated collections
  - Chinese, Thai, Brazilian, Turkish, Iranian, Indian, Portuguese, Greek, Polish or Czech PMCT archives
  - VIRT.OS Bordeaux (exists; holdings and terms unverified, U)
- **Rotterdam, Framingham, MESA, Hamburg City Health, Lifelines, China Kadoorie**: imaging is cardiac, brain, hip or DXA. No 3D arm bone found. Framingham CT is on BioLINCC/dbGaP (free, IRB plus DUA) but is cardiac and abdominal.

## B. Round-1 P/U items resolved or updated

| Round-1 item | Finding | New conf. |
|---|---|---|
| **SVAD bone coverage** | The official page still says only "3D reconstructions of long bones and pelves". The released Zenodo tables include **humerus, radius and ulna** diaphyseal lengths and breadths, with no stature or weight. US rows carry NMDID IDs (see A1). | V (tables) |
| **Digital Korean** | digitalman.kisti.re.kr returned 502 or timed out (2026-11-16). KISTI's 2010 paper: ~100 cadavers, individual bones segmented into 3D models, data supplied since 2001 to ~70 domestic and ~20 overseas institutions. No current terms found. | P (status unknown, likely dormant) |
| **BOSS release** | Not released. The paper says the model is "not commercially available". Trained on VISCERAL (42 whole-body + 58 partial) and QIN-HeadNeck (206). Height and weight existed only for QIN-HeadNeck. | V (arXiv full text) |
| **MorphoSource terms** | Duke wiki read. Every download needs a click-through use agreement, either "permissive" (≈CC BY) or "standard" (extra reuse limits). Owners may add an "Additional Usage Agreement". Restricted media need an access request plus a use-intent survey. Citation must give the catalogue number and the MorphoSource DOI or ARK. Human-remains terms are set per contributor. | V (framework) |
| **Bakeng se Afrika** | The PI's AfricArXiv record lists humeri, radii, ulnae and hands among ~3,400 micro-XCT scans. Access is by enquiry, ethics approval and a tiered DUA; default licence CC BY-NC-ND. | U → P |
| **TotalSegmentator v3 meta.csv** | Read from the zip. Columns: image_id, age, institute, study_type, split, manufacturer, scanner_model, kvp, convolution_kernel, slice_thickness, pathology, pathology_location, gender. 1,939 rows; 286 under 18; sex m 1,100 / f 823 / blank 16. **No height or weight.** Arm labels are humerus, scapula and clavicula only (no radius, ulna or hand). | P → V |
| **QUADRA_HC height/weight** | `Demographics (All).xlsx`: Subject, Sex, Height [m] (given to 0.1 m), Age, Weight and BMI at test and retest. Each scan has a MOOSE "Peripheral-Bones" mask. | P → V |
| **Healthy-Total-Body-CTs** | TCIA page: clinical XLSX with age, sex, weight, height and BMI (v2 fixed height units). 37 MOOSE labels, including 20 bones. CT under NIH controlled access; segmentations and clinical data CC BY 4.0. Hand coverage still not stated. | P → V |
| **VSD arm coverage** | The Fischer 2023 Table 1 note for subject z066 ("metacarpals are cut off and phalanges are missing") shows hands are at least partly in the field of view for some subjects. Per-subject age, sex, height and weight are tabulated only for the 30 screened subjects. | partly resolved |
| **Korean forensic humerus CT** (600) | Data statement: CT images of the corpses are not shared; other data on reasonable request. | V, closed |
| **Utah scapula/humerus** | Newer version **v1.11**, doi:10.5281/zenodo.19077748: 275 paired shoulders, 125 complete humeri, 25 complete scapulae, plus glenoid, shaft and head radii. **v1.11 fixes body weight in the paired-humeri sheet (it was in lb but labelled kg).** Re-download if v1.1 was used. | V |

## C. Gaps

1. **The best open pairing of measured stature and mass with segmented arm bones is still small.**
   - QUADRA_HC: 48 subjects.
   - Healthy-Total-Body-CTs: 30, with CT controlled.
   - ViP: ~15 models, licensed.
   - Utah: about 400 shoulders, but proximal arm only.

   For hundreds to thousands of subjects, the routes are unchanged: NMDID (DUA), ENHANCE.PET and NLST.
2. **Forearm and hand in 3D with demographics** remain the weakest area.
   - New: Bakeng se Afrika micro-XCT (radii, ulnae, hands; access-controlled) and PIANO (50 hand MRIs, no demographics).
   - Large open sets with stature: none found.
   - Hand-scale cohorts with height and weight exist only in 2D: Digital Hand Atlas (1,390 children) and NHANES arm DXA.
3. **Growth.** SVAD gives open arm-length tables for ~600 children. The US subset links to NMDID stature and weight, so one NMDID approval unlocks a paediatric arm-length vs stature dataset. Pediatric XCAT and ViP children are tiny and licensed.
4. **Population cohorts** (NAKO, SHIP, UK Biobank) have thousands of MRIs plus anthropometry but no dedicated arm or hand imaging. NAKO and SHIP also need a formal application and contract.
5. **Forensic PMCT outside the USA and Switzerland is closed.** The nearest open non-US collections are digitised documented skeletons:
   - Bakeng se Afrika (South Africa)
   - Bologna (Italy)
   - Athens, Crete and Granada (csg-dataset, measurements only)
6. **Licence chain.** Several useful sets are non-commercial or ban redistribution: MPI humerus, NMDID, the AutoPET part, RSNA, INSPECT, and Bakeng (ND). Keep derived parametric models separate from the raw meshes.

## D. Suggested next actions (owner decisions)

1. Download now, all open:
   - SVAD tables
   - QUADRA_HC
   - Healthy-Total-Body-CTs segmentations and clinical XLSX
   - Utah v1.11
   - PIANO MRI
   - csg-dataset
   - NHANES DXA arm tables plus body measures
   - Digital Hand Atlas metadata
2. If an NMDID application goes ahead, list the SVAD US NMDID identifiers in it (paediatric arm lengths × stature).
3. Writing to custodians or registering is the owner's decision, not done here:
   - Bakeng se Afrika (FARC): which elements are scanned, and whether collection records include stature or weight.
   - MPI humerus plate: whether the download includes per-bone metadata.
   - KISTI: whether Digital Korean is still distributed.
