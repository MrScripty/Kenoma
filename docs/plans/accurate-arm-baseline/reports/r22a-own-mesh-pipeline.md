# R22a: a reproducible pipeline for the project's own arm meshes

Written on 2026-11-27 on `feature/accurate-arm-baseline` at `300a4d70`. This is a research-and-design round: nothing was committed, installed or downloaded, and no code outside `tools/research/r22a/` was touched. The goal is the owner's: *"we eventually will segment data ourselves"*. The model's meshes are to come from real imaging data, and the default anatomy is to be the mean across subjects. That replaces the BodyParts3D-derived meshes (roadmap, "Our own meshes").

**Labels.**
- **V** marks a fact read at the official source this round: the dataset record, licence pop-up or text, repository API or data paper. **U** marks a fact not checked.
- "Computed here" means this round's arithmetic, in `tools/research/r22a/`.
- **(judgement)** marks a choice that no source makes.
- **(estimate)** marks a size or time worked out from file sizes or vendor tables, not measured on this machine.

One helper agent checked the dataset licences (section 1). Its findings are marked V only where it read the source itself.

## Summary

1. **There is enough open data for every stage except the shoulder's soft tissue.** By tissue:
   - **Bones.** MULTIS in vitro (9 cadaver arms, CT and 3 T MRI, CC BY 4.0) supplies the elbow and forearm. Four mesh sets supply the rest: Wang 2026 (201 elbows, CC BY 4.0), the Brown carpal database (120 wrists, MIT), the Utah shoulder models (about 425 bone sets, CC BY 4.0) and Kolz 2021 (20 shoulders, CC BY 4.0).
   - **Muscles.** MULTIS MRI holds 9 donors. A new find, the **Gillespie 2026 nnU-Net arm-muscle weights (Apache-2.0, 31 muscles, 19 of them in the forearm)**, can segment them.
   - **Skin and fat.** MULTIS CT and MRI show them, checked against MULTIS's own ultrasound thickness at 24 sites per limb on the same donors.
   - **Missing:** an open, redistributable whole-arm MRI of *living* adults with labels. Fukuda 2024 is on request only, and Gillespie's training images are not deposited.
2. **Tools.** The first stage, bones from CT, needs **nothing new installed**:
   - a threshold segmentation in numpy, which is already in `.tools/opensim-env`;
   - the project's own multi-label surface nets in `arm_volume::surface`, which already produce gap-free, closed surfaces from a label grid.

   The later stages need four things:
   - a pinned Python environment for registration: SimpleITK and elastix, both Apache-2.0, about 0.5 GB;
   - PyTorch and nnU-Net v2 for muscles: Apache-2.0 code, NVIDIA's proprietary runtime libraries used only offline, about 7 GB;
   - ShapeWorks for the statistical shape model: MIT, 1.4 GB;
   - optionally 3D Slicer for correcting labels by hand: a BSD-style licence.

   TotalSegmentator's open tasks are Apache-2.0, but they cover only the humerus, scapula and clavicle among the arm bones. Its ulna, radius, carpal, tissue-type and shoulder-muscle tasks need a non-commercial licence whose text sits behind a JavaScript page we could not read. Keep those tasks out of anything committed.
3. **Machine.**
   - **GPU:** an RTX 5090 Laptop GPU (GB203M, 24 GB, driver 595.84, CUDA 13.2). At the time of checking, **another project's process held 20.3 GB of its memory at 100 % use**.
   - **CPU and memory:** 24 cores (Core Ultra 9 275HX) and 62 GB of RAM, 27 GB of it available.
   - **Disk:** 57 GB free on the repo disk, of which about 42 GB is usable under the 15 GB floor; 16 GB free on the system disk.
   - **Consequence:** every install, cache and weight file must point at `.tools/` on the repo disk.
4. **Prototype** (section 5; numpy only, inputs checksummed). This is the first measurement made the same way on the CT and on the atlas.
   - **Measure:** the transepicondylar width (TEW) on the MULTIS CT. The long axis is fitted to the segmented shaft, and the width is the 2-D diameter of the projection normal to it.
   - **Donors (computed here):** 66.7, 70.5 and 53.7 mm (M 65 y, M 55 y, F 55 y), **mean 63.6 ± 8.8 mm**.
   - **Atlas:** 63.7 mm measured the same way (63.8 mm between its landmarks).
   - **Measured comparison:** `murray2000` gives 62.0 ± 5.3 mm (7 cadaver arms).
   - **Reading:** the atlas sits at the donors' mean for this measure; n = 3 is too few to say more. The prototype shows the pipeline's first stage working end to end without installs.

## 1. Open arm imaging datasets

Earlier surveys hold the general bone datasets (`r10-bone-datasets.md`, `r10b-…`, `r10c-…`: NMDID, OpenSkeleton, ENHANCE.PET and others) and the muscle-image sets (`reference/measurements/f_multi_arm_muscle_image_datasets.csv`). This table covers the sets that image the **arm itself**, with their licences read this round or in the registry.

### 1.1 Already used by the project, or ready to use

| Dataset (registry id) | Licence, exact | Subjects | Modality and resolution | Tissues visible / supplied | Size, access |
|---|---|---|---|---|---|
| **MULTIS in vitro** (`multis-simtk`, `schimmoeller2020`), archive.simtk.org/multisgamma, doi 10.18735/JHE9-JH38 | CC BY 4.0. The SimTK "CC BY 4.0 Use Agreement" pop-up only restates CC BY 4.0, "Copyright (c) [2019], [Cleveland Clinic Foundation]", with no extra condition (V, helper). This settles R14k's "use agreement" note. | 9 fresh-frozen right arms: 4 F, 5 M, 39–65 y, heights and masses in `Configuration/*.xml` (V, bone2). Cadavers. | Whole-arm CT: 0.31–0.56 mm pixels, 0.6 mm slices. 3 T MRI, T1 and fat-saturated: 0.47 mm in-plane, 2 mm slices with a 1 mm gap (3 mm pitch). Arm straight in a neutral fixture; **humerus potted proximally** (bone2). | CT: bone, cortex, marrow, muscle, fat, skin. MRI: muscle groups, fat, septa, cartilage (`jr7`). Only registration markers are segmented. | About 600 MB CT and 3 × 77 MB MRI per donor, open HTTP with range requests (V). |
| **MULTIS in vivo**, archive.simtk.org/multis, doi 10.18735/S5R97F | CC BY 4.0 (V, helper) | 100 living adults, 50 M / 50 F. Ages are in the per-subject files (U). | **Ultrasound only** (Acuson S3000) with indentation; upper arm and forearm at 3 levels × 4 directions (V, helper) | Skin, fat and muscle thickness; full thickness data for 30 subjects (V, helper) | Open HTTP |
| **OpenArm 2.0** (`openarm_simtk`) | CC BY 4.0 (readme.txt, read again this round) | 11 living: 6 M / 5 F, 19–85 y, mostly 19–26 (`demographics.csv`, V) | Freehand 3-D ultrasound at 0.5 mm, 4 elbow angles × loads | Humerus and biceps (network labels; hand-cleaned for Sub1–6) | 19 GB local for Sub3–11. **Sub1 and Sub2 are still missing** (data-requests §3). |
| **OpenArm 1.0** | CC BY 4.0, © 2018 HART Lab (V, helper) | 3 (U) | 3-D ultrasound | Sub1 annotated: humerus, biceps, parts of ulna, radius, deltoid, brachialis, brachioradialis (V, helper) | External link |
| **Andreassen 2026** (`andreassen2026data`) | CC BY 4.0 (registry) | 3 living wrists | 4-D CT | Wrist bone surfaces | 56 MB local |
| **Kolz 2021** (`kolz2021data`) | CC BY 4.0 (registry, V) | 20 healthy: 10 aged 26 ± 3 and 10 aged 58 ± 7, each 5 M / 5 F (V, helper) | CT, 1.0 mm slices (Siemens Definition AS); biplane fluoroscopy kinematics | **Scapula and humerus STL only, no thorax** (V, helper) | 151 MB, open |
| **Brown carpal database** (`akhbari2019`) | MIT, "Copyright (c) 2019, Brown University." (V, registry and helper) | 90 healthy (43 M, 47 F), 120 wrists; 65 under 45 and 25 aged 45 or over | CT, 0.2–0.4 mm in-plane, 0.625–1 mm slices (V, helper); 1,215 postures | Cortical surfaces of the distal radius, ulna and carpals (the metacarpals are disputed: check the files) | 632 MB, SimTK login (owner) |
| **Wang 2026 elbow CT** | CC BY 4.0 (V, Zenodo API, helper) | 201 people aged 16–86, no elbow pathology, Chinese. Sex split in `Features.rar`, not opened (U). | CT. **Voxel size not stated** (U). | Raw CT plus surgeons' masks and STL of the **distal humerus and proximal ulna (no radius)** | 15.5 GB at Zenodo 20305534, or the same data on figshare 10.6084/m9.figshare.28245599 (15.1 GB, 201 per-patient zips). **Deferred by the owner (2026-11-18).** |
| **Utah scapula and humerus models** (r10 #4) | CC BY 4.0 (r10, V) | About 425 bone sets, healthy and pathologic, with sex, age, height and mass | CT-derived STL plus landmarks | Scapula, humerus | About 1 GB, open |
| **TotalSegmentator CT and MRI datasets** (`totalsegmentator-v3`) | CC BY 4.0 (registry) | 1,939 CT and 1,296 MRI; clinical scans | Mixed | Labels released for the `total` structures only: humerus, scapula, clavicle, no forearm | 37 GB (CT) |

### 1.2 New this round

| Dataset | Licence, exact | Subjects | Modality and resolution | Tissues | Size, access | Use |
|---|---|---|---|---|---|---|
| **Gillespie et al. 2026 arm-muscle nnU-Net** (github.com/TheARMSLab/nnUNet_MRI_arm_muscles; paper doi 10.1016/j.jbiomech.2026.113557) | **Apache-2.0**, code and weights (V: repository licence and README) | Trained on Holzbaur 2007 (10: 5 M / 5 F, 28.6 y), Saul 2015 (10: 5 / 5, 53.2 y) and Vidt 2012 (19: 11 / 8, 75.1 y) (V, README) | 1.5 T 3-D GRE T1 | 31 muscles in three models: 19 forearm, 12 shoulder and upper arm. Mean Dice 0.806 ± 0.098, from deltoid 0.920 down to extensor pollicis brevis 0.461; accuracy follows muscle volume (V, abstract) | Weights 1.6 + 1.6 + 1.1 GB (V, release v1). **The training images are not deposited.** | A starting labeller for MULTIS MRI. **Caution:** it was trained on the subjects of `holzbaur2007vol` and `vidt2012`, so muscle volumes it produces are not independent of those validation targets. |
| **KU Leuven cadaveric wrists**, RDR doi 10.48804/DWF4RG | **CC BY-SA 4.0** (V, helper) | 8 cadavers; sex and age not stated | Photon-counting CT of the full forearm, HR-pQCT, 20 µm micro-CT of each carpal bone | Bone; soft tissue on the PCCT | 186.7 GB via Globus | Share-alike: local only, values derived from it may feed the model (owner's rule) |
| **Cabibihan arm CT**, Harvard Dataverse doi 10.7910/DVN/TJTSCM | **CC0 1.0** (V, helper) | 1 living woman | CT of the intact right arm (413 MB) and the amputated left forearm | Bone, muscle, fat, skin | Open | One living whole-arm CT with soft tissue, freely usable |
| **USC Hand MRI** (Wang & Barbič) | CC BY 4.0 (V, helper) | 4 healthy: M 28, F 48, M 45, F 26 | 3 T PD-CUBE, 0.5 mm isotropic, 12 poses each | Hand; **no labels** | Open | Hand stage |
| **PIANO / NIMBLE hand MRI** | Repository Apache-2.0; the data on Google Drive carry **no licence of their own** (V/U, helper) | 35 subjects, 50 volumes released | Hand MRI | Bone and muscle masks | Google Drive | Treat as unlicensed: local only |
| **Dynamic wrist MRI**, Mendeley doi 10.17632/9kx5xp7h6d | CC BY 4.0 (V, DataCite) | 35 asymptomatic, 20 symptomatic | Static and 4-D MRI | Labels U | Open | Wrist motion, later |
| **Marzola 2021 muscle ultrasound**, Mendeley doi 10.17632/3jykz7wz8d.1 | CC BY 4.0; results "MUST cite" the article (V, DataCite) | 1,283, mean 50 ± 21 y, 729 M; **clinic patients mixed with controls** | Transverse B-mode | Biceps cross-section masks (3,917 images over 3 muscles) | Open | Biceps cross-section distribution, controls only |
| **Pallarès-López 2026** (`pallareslopez2026`) | CC BY 4.0 (registry) | 36 healthy | Transverse ultrasound video | Triceps and brachialis boundaries | 2 GB | Already listed (data-requests §3) |
| **Bimbraw 2025, 2026** (Zenodo 17386583, 21825018) | CC BY 4.0. The 2026 record also carries a "© … All rights reserved" line (V, helper). | 6 each | Forearm B-mode, gestures | Labels for gestures, not tissue | Open | Low |
| **TCIA Soft-tissue-Sarcoma** | CC BY 3.0 (V, helper) | 51 (24 M / 27 F, 16–83 y); **only 3 upper-limb cases** | PET/CT, MRI T1 / T2FS | Tumour contours | 9.9 GB | Low (pathology) |
| **TCIA Healthy-Total-Body-CTs** | CT images under the "NIH Controlled Data Access Policy"; MOOSE masks and clinical data CC BY 4.0 (V, helper) | 30 healthy (14 M / 16 F, about 26–78 y) | uEXPLORER CT, 0.98 × 0.98 × 2.34 mm | MOOSE bone, fat and muscle masks | Images controlled; masks 109 MB open | Images not obtainable openly |
| **QUADRA_HC**, Zenodo 16686025 | CC BY 4.0 (V, web page, helper) | 48 healthy | Total-body PET/CT with MOOSE masks | Bones, fat, muscle | 20.2 GB | Arms in the field of view: U |
| **NLM Visible Human** (`vhp-nlm-terms`) | NLM Terms and Conditions: credit "Courtesy of the U.S. National Library of Medicine", no implied endorsement, redistributors keep the data current or say it is not current. **Derived works are not mentioned** (V, helper). | 2 cadavers | CT 1 mm; MRI 4 mm; cryosection 0.33 mm in-plane | Everything, in colour, on the cryosections | Open, no registration | Vessels and nerves stage (section 4.5); the licence reading is the helper's, not legal advice |

**Not usable or local only:**
- **No redistribution:** NMDID, whose DUA §7 bars redistribution and derivatives (V, helper), and the Radboud 4-D CT wrists (DUA).
- **Non-commercial:** the autoPET part of ENHANCE.PET (CC BY-NC).
- **No licence stated:** Visible Korean.
- **Images unavailable:** TCIA A091105.

## 2. Segmentation tools and their licences

Each licence was read through the GitHub API (`license.spdx_id`, or the licence file where the API says NOASSERTION) or on PyPI on 2026-11-27. Sizes are PyPI wheel sizes for Python 3.12 on x86-64 (V); installed sizes are estimates.

| Tool | Licence | Tissues it can segment | Accuracy | Hardware |
|---|---|---|---|---|
| **Own threshold and labelling** (numpy now; Rust later in `arm_volume`) | ours | CT: bone (cortex and marrow), and by HU windows fat (−190 to −30 HU, the rule TotalSegmentator itself uses), muscle and skin/air | On cortical walls, the bone2 self-test recovers 3–4 mm walls within 0.03 mm. TEW reads 0.4–0.7 mm narrower at 400 HU than at 250 HU (section 5). | CPU; under 1 GB of RAM per slab |
| **`arm_volume::surface`** (in the repo) | ours | Label grid → shared surfaces (multi-label surface nets, Frisken 2022) | Closed and gap-free by construction; already used for the arm volume | CPU |
| **TotalSegmentator** 2.18.0 (`wasserth/TotalSegmentator`) | Code Apache-2.0. Open tasks (`total`, `body` with skin, `total_mr`) Apache-2.0. **`appendicular_bones` (ulna, radius, carpals), `tissue_types` (subcutaneous fat, muscle) and `thigh_shoulder_muscles` (deltoid, cuff, triceps and others) need a licence, free for non-commercial use.** Its text is behind a JavaScript page we could not read. | Open: humerus, scapula, clavicle, body and skin outline, chest-wall muscles. Licensed: forearm bones, tissue types, shoulder muscles. | Dice 0.943 over 104 structures (CT, Wasserthal 2023, abstract); MRI 0.839 over 80 structures (RSNA 2025 press release). The distal humerus is often cut off in clinical scans (Slicer forum). Not tested on isolated cadaver limbs. | GPU 6–11 GB, RAM 8–12 GB, 1–4 min per CT on an RTX 3090 (README table, V); CPU possible with `--fast`. Weights: the five `total` parts are 1.77 GB zipped (V, release v3.0.0-weights). |
| **nnU-Net v2** 2.8.1 (`MIC-DKFZ/nnUNet`) | Apache-2.0 | Whatever it is trained on | Depends on its labels (Gillespie 2026: Dice 0.81 for arm muscles) | GPU with at least 10 GB for 3d_fullres training (judgement from common practice; U). Inference fits in 24 GB. |
| **Gillespie 2026 arm-muscle weights** | Apache-2.0 | 31 arm and shoulder muscles on T1 MRI | Dice 0.806 ± 0.098 | Through nnU-Net; 4.4 GB of weights |
| **nnInteractive** (`MIC-DKFZ/nnInteractive`) | Code Apache-2.0; **checkpoint CC BY-NC-SA 4.0** (V, README) | Any structure, from clicks and scribbles | — | GPU |
| **MONAI** 1.6.2 | Apache-2.0 | Framework (and the model zoo, licences per model) | — | GPU |
| **MedSAM, SAM 2** | Apache-2.0 (code); weight licences per release (U) | Prompted 2-D/3-D | — | GPU |
| **MOOSE** (`ENHANCE-PET/MOOSE`) | Apache-2.0 (V); weight licences U | 130 structures including peripheral bones (r10) | Forearm Dice about 0.66–0.68 (r10, ENHANCE.PET) | GPU |
| **3D Slicer** 5.x | "3D Slicer Contribution and Software License Agreement", a **BSD-style** licence (V, `License.txt`); extensions carry their own | Manual and semi-automatic editing (Segment Editor: threshold, grow-from-seeds, watershed) | Operator-dependent. Fukuda 2024: about 20 h of expert time per participant to refine 22 elements (registry) | CPU; about 0.4 GB download, about 1.5 GB installed (estimate) |
| **ITK-SNAP** | **GPL-3.0** (V) | Manual and active contour | — | CPU. Allowed offline; outputs only committed. |
| **ITK, SimpleITK** 2.5.8 | Apache-2.0 | Filters, I/O, registration | — | CPU; SimpleITK 53 MB |
| **elastix** (`itk-elastix` 0.25.4) | Apache-2.0 | Deformable registration (atlas label transfer, cross-subject) | — | CPU; 22 MB |
| **ANTs / ANTsPy** 0.6.3 | Apache-2.0 | SyN registration, joint label fusion | — | CPU; 22 MB |
| **ShapeWorks** 6.8.1 (`SCIInstitute/ShapeWorks`) | **MIT** (V) | — (statistical shape modelling: particle correspondence, mean, PCA) | Used widely in orthopaedic SSM | CPU (GPU optional); Linux tarball 1.45 GB (V) |
| **Scalismo** | Apache-2.0 | — (Gaussian-process shape models) | — | JVM |
| **VTK** 9.7.2, **PyVista** | BSD-3 (VTK `Copyright.txt`); MIT (PyVista) | Meshing, marching cubes, decimation | — | 140 MB wheel |
| **fTetWild** | MPL-2.0 | Tetrahedral meshing | — | CPU |
| **MeshLab / PyMeshLab** | GPL-3.0 | Remeshing, repair | — | Offline only |
| **scikit-image** 0.26, **SciPy** 1.18 | BSD-3 | Marching cubes, morphology, watershed, distance maps | — | Small |
| **nibabel** 5.5, **pydicom** 3.0, **dicom2nifti** | MIT | I/O | — | Small |
| **Rust:** `nifti` (nifti-rs), `dicom` (dicom-rs), `ndarray`, `nalgebra` (already a dependency), `kiddo` (k-d tree), `ort` (ONNX Runtime) or `candle` / `burn` for inference | Apache-2.0 and/or MIT (V for nifti-rs, dicom-rs, burn, candle, ort) | I/O, labelling, surfaces, Procrustes and PCA, nearest-point searches. Network inference only after exporting the weights to ONNX, which nnU-Net does not do natively. | — | CPU; GPU through ort with CUDA |

**PyTorch** 2.15.0 is the runtime that nnU-Net, TotalSegmentator and MONAI need. Its own licence is BSD-style plus Apache-2.0; it pulls in NVIDIA's CUDA runtime libraries under the NVIDIA proprietary licence, which allows use but not redistribution, so it stays in `.tools/` and is never committed. Download sizes (V, PyPI):

| Package | Download |
|---|---|
| torch wheel | 539 MB |
| cuDNN | 717 MB |
| cuBLAS | 581 MB |
| cuSPARSE, cuSOLVER, NCCL, NVSHMEM | about 1.3 GB together |
| triton | 286 MB |
| others | about 0.6 GB |

That is about **4 GB to download and about 7 GB installed** (estimate). Torch 2.15 now pulls the `-cu13` builds; the RTX 5090 (Blackwell) needs CUDA 12.8 or later, and the driver offers CUDA 13.2.

**What the machine has** (checked 2026-11-27):
- **GPU:** NVIDIA GeForce RTX 5090 Laptop GPU (GB203M), 24,463 MiB, driver 595.84, CUDA 13.2. At the check, 21.5 GB was in use and the GPU was at 100 %: 20.3 GB was held by `Pumas-Library/basalt-versions/v0.5.6/bin/basalt`, another of the owner's projects. **GPU stages must be scheduled around it.**
- **Integrated GPU:** Intel Arrow Lake-S.
- **CPU:** Core Ultra 9 275HX, 24 cores.
- **RAM:** 62 GB, 27 GB available.
- **Disks:** the repo disk `/media/jeremy/OrangeCream` has **57 GB free** (3.1 TB, 99 % used); the system disk has **16 GB free**. pip, uv, torch and TotalSegmentator all cache in `~` by default. `UV_CACHE_DIR`, `PIP_CACHE_DIR`, `TORCH_HOME`, `TOTALSEG_HOME_DIR` and `nnUNet_raw`, `nnUNet_preprocessed` and `nnUNet_results` must all point under `.tools/` or `local/`.
- **Already installed:** `.tools/` holds micromamba (26 MB), mamba-root (887 MB), opensim-env (287 MB, with numpy 2.4.6), cargo, Lean and `uv` in `~/.local/bin`. The system Python has no numpy, scipy, nibabel, pydicom, SimpleITK or torch.

**Recommendation** (judgement):
- **Bones from CT:** our own threshold and labelling, then `arm_volume`'s surface nets. Bone on CT does not need a network. Every stage that is ours and runs on the CPU can reproduce byte for byte, as bone2 does.
- **Muscles from MRI:** nnU-Net with the Gillespie weights as the first pass, corrected by hand in 3D Slicer, then fine-tuned on our corrected labels.
- **Registration:** elastix or ANTs.
- **Shape statistics:** ShapeWorks, or our own Procrustes and PCA in Rust once correspondence exists.
- **Avoid in committed outputs:** TotalSegmentator's licensed tasks and nnInteractive's non-commercial checkpoint. Whether a network's output inherits its weights' licence is a legal question the project need not raise.

## 3. A reproducible pipeline design

### 3.1 Layout

1. **Manifest of inputs**, proposed path `models/imaging/manifest.toml` (committed). One entry per input file or byte range, holding:
   - the URL, and the byte range or slice list;
   - the **sha256**, the licence, and the credit, with the registry id;
   - the subject's metadata: id, sex, age, height, mass, side, living or cadaver, posture or fixture, scanner, field strength or kVp, voxel size;
   - the role: training, measurement or validation.

   The fetcher refuses any file whose sha256 differs. Inputs are untrusted data, by the project's rules: each archive goes in its own new directory under `local/research-data/`, NIfTI and DICOM are parsed only as numbers, and scripts run with `python3 -I`. `tools/meshes/repair_bp3d_vessels.py` (pinned sha256 per member) and `tools/research/bone2/fetch_donor.py` (range requests) already work this way.
2. **Pinned environment** in `.tools/seg-env`. Choose `uv` with a `uv.lock` and `--require-hashes`, or a micromamba explicit lock file (judgement: `uv`, which is already present).
   - Record the Python version and each wheel's hash.
   - Network weights are pinned by sha256 of their zip and recorded beside the outputs: TotalSegmentator `--report` already writes a run manifest with its software and model versions.
   - The Rust stages are pinned by `Cargo.lock`, as now.
3. **Stage outputs and what is committed.**
   - **Stays local:** raw images, preprocessed volumes and nnU-Net folders (`local/`).
   - **Committed:**
     - the final **label maps**, compressed or run-length coded, a few MB per donor, as the measured record of each subject;
     - the **corrections**: seed points, painted-region masks or edit scripts, like `jr7`'s `mri_seeds.csv`;
     - the surfaces, correspondences, mean shape and modes;
     - every value compared with a measurement.

   CC BY and MIT sources allow the label maps to be committed with credit. Share-alike, non-commercial and unlicensed sources keep theirs in `local/`.
4. **Reproducibility checks.**
   - **CPU stages** (threshold, labels, surfaces, registration with fixed seeds and one thread, Procrustes and PCA) must reproduce **byte for byte**, checked with `--check` as in `repair_bp3d_vessels.py`.
   - **GPU network inference** is not bitwise deterministic. Its check is a **tolerance** against the committed labels, Dice ≥ 0.99 per label (judgement). The committed labels, not the network, feed every later stage.

### 3.2 Stages per subject

1. **Fetch and verify** (sha256). Convert to a common frame: millimetres, right arm, the axes of `models/atlas/bodyparts3d/landmarks.json`; left arms are mirrored, and the mirroring is recorded.
2. **Segment.**
   - **CT bone:** threshold, 6-connected components, and the joints cut by erosion and regrown inside the mask (`jr6/segment_elbow.py`). Then marrow filled slice by slice, cortex and marrow labelled separately (bone2's FWHM rule), and the bones named by position.
   - **CT soft tissue:** HU windows (fat −190 to −30, muscle, air), skin as the outer body surface with its measured thickness (R14h).
   - **MRI muscles:** the Gillespie network, then per-muscle correction in 3D Slicer. Each correction is stored as a mask diff with the editor's name and time, so the same labels can be rebuilt.
3. **Check each label:**
   - one piece per bone or muscle;
   - closed, edge-manifold surfaces (`arm_volume::surface::closed_and_oriented`);
   - no two labels overlapping;
   - volumes and lengths against the subject's own other images, for example MULTIS's ultrasound thickness at the same sites.
4. **Surfaces** by `arm_volume::surface::extract`: shared interfaces with no gaps, smoothing kept within each voxel.

### 3.3 Across subjects: registration, correspondence and the mean shape

1. **Rigid alignment per bone** to its anatomical frame: ISB frames from landmarks found on the surface, such as the epicondyles, styloids and humeral head centre. The size is kept (a similarity scale is fitted only for the shape-only statistics) and recorded against height and sex.
2. **Correspondence.** ShapeWorks's particle optimisation for each bone (MIT), or a template fitted to each subject by non-rigid ICP or coherent point drift (our own code, in Rust with nalgebra and kiddo). Muscles take their correspondence from the bones they attach to, plus their own surface (judgement).
3. **Mean and variation.**
   - **The mean:** generalised Procrustes analysis gives the mean shape, which becomes the default.
   - **Its variation:** principal component analysis gives the modes, each reported with its share of the variance.
   - **Weighting:** sexes equally, or by n. That is the owner's policy choice, recorded per release.
   - **Model quality:** compactness, generalisation (leave one out) and specificity (Davies 2002's measures, judgement), so that the number of modes kept is justified.
4. **Personalisation later.** Each subject's metadata stays with its mode scores, so a regression of shape on height, sex and age can be added later without new data, as the data policy asks. It is not built now.

### 3.4 Validation against the values we already hold

| Target already in the repo | Source and n | Check on the mean shape (and on each subject) |
|---|---|---|
| Transepicondylar width | `murray2000` (7 cadaver arms), MULTIS (prototype, 3) | Same projection rule as section 5 |
| Humerus, ulna and radius lengths | `murray2000` (7), Martin maximum lengths (`jr13/forearm_lengths.py`), MULTIS ends picked by eye (bone2, 9) | Mean length within 1 SD of the measured mean |
| Cortical wall profiles | bone2: ulna 2.94, radius 2.92 mm (20–80 %), humerus 3.86 mm; 9 donors | The mean mesh's cortex reproduces the profile; same `t_eq` rule |
| Trochlear notch arc, width, cartilage | `jr6` (180 ± 15°, 3 donors), `jr7` (1.5 mm cartilage band) | Arc and width on the mean ulna |
| Ulnar variance | Andreassen 2026 (3 wrists), `jr11` / `jr13` | Sign and size against the CT mean (atlas +2.69 mm against −0.58 to −0.87 mm) |
| 17 carpal joint spaces | Carpus round 2 window | All inside |
| Muscle volumes and shares | `holzbaur2007vol` (10), `vidt2012`, Saul 2015 | **Not independent if the Gillespie network labelled them**: compare after manual correction, and report the uncorrected network result separately |
| Brachialis thickness at the joint line | Muscle refit round (donor 005, 7.8 mm) | Same rays |
| Fat and skin thickness | MULTIS in vitro ultrasound at 24 sites per limb (`g_multi_arm_fat_thickness_open_data_r9b.csv`) | Same donors, same sites: a direct check of the CT/MRI segmentation |
| Biceps cross-section profile | OpenArm 2.0 (`f_openarm2_biceps_*`; peak at 46 % of length) | Profile of the mean biceps |
| Volume rules | `arm_volume` checks (gap-free, closed, one piece) | Unchanged |

The project's existing rules apply: a test that compares with a measurement is never loosened. Where the mean shape disagrees with a measured value, the measurement wins and the evidence is recorded (owner's rule).

## 4. Staged plan

Disk figures are on the repo disk, which has about 42 GB usable. Each stage deletes its raw downloads once its labels are committed and re-checked.

| Stage | Data | Compute | Disk (peak, local) | Replaces in the model | Main risks |
|---|---|---|---|---|---|
| **0. Prototype** (done) | jr6 slabs already local | CPU, 5 s | 0 new | — | — |
| **1. Bones from CT: elbow and forearm** | MULTIS CT, 9 donors (whole CT 9 × 600 MB, or the arm's bone region by range requests); Andreassen 2026 (local) | CPU: numpy now, ported to Rust in `arm_volume` or a new `arm_imaging` crate. Minutes per donor; about 3 GB RAM per whole CT. **No install.** | 6 GB raw + 1 GB derived | Distal humerus, ulna, radius (BodyParts3D FJ3368 and the forearm bones) by the 9-donor mean, with cortex and marrow labels feeding `biomech::bone` | **n = 9 cadavers aged 39–65**; the **humerus is potted proximally**, so there is no head; joints in contact need separating; partial volume at thin cortex (the prototype's 0.4–0.7 mm); fixture posture |
| **1b. Bone shape statistics** | Stage 1 plus mesh sets: Brown carpal (120 wrists, 632 MB), Utah shoulder (about 1 GB), Kolz (151 MB), later Wang 2026 (15.5 GB; deferred by the owner) | CPU; ShapeWorks (1.45 GB install) or our own code | 3–18 GB | Carpals, humeral head and scapula by measured means; the variation modes | Mixing CT protocols and populations; correspondence errors at ridges; licence chain (OpenSkeleton excluded as in r10) |
| **2. Muscles from MRI** | MULTIS MRI, 9 donors (about 2 GB); OpenArm and Pallarès-López for checks | **GPU** inference: minutes per volume, 4.4 GB of weights. Manual correction: about 10–20 h per donor (Fukuda 2024's 20 h for 22 elements; judgement). Fine-tuning: GPU hours to a day per fold (estimate). | 7 GB environment + 4.4 GB weights + 2 GB data + 5–10 GB nnU-Net preprocessed (estimate) | The 9 elbow muscles' 3-D bodies and the ~36 other muscles' volume labels (`arm_volume` sources) | MRI **3 mm along the arm** (thin muscles such as supinator and pronator quadratus are poorly resolved); domain shift (3 T cadaver T1 against 1.5 T living GRE); Dice 0.46–0.92 by muscle; the network was trained on our validation subjects; the GPU is shared with another project |
| **3. Fat, skin, fascia** | MULTIS CT and MRI (same donors); MULTIS in vivo ultrasound (100 people) for the living distribution; Cabibihan CC0 arm CT (1 living person) | CPU (HU and intensity windows); SimpleITK | under 2 GB | The rule-based fat and skin layers in `volume-rules.toml`, by measured layers in 3-D | Cadaver fat and skin differ from living (freezing, no blood); septa thinner than a voxel; the in vivo set is thickness only |
| **4. Shoulder girdle** | Utah and Kolz meshes; the TotalSegmentator CT dataset's humerus, scapula and clavicle labels (CC BY 4.0, no need to run the model); Gillespie model 3 for cuff and deltoid on MRI | CPU; GPU for muscles | 1–5 GB (TotalSegmentator dataset 37 GB in full: fetch only the scans with arms in view, by its `meta.csv`) | Scapula, clavicle, humeral head; shoulder muscles | Clinical CTs with the arms raised or cut off; no thorax meshes in Kolz |
| **5. Vessels and nerves** | Visible Human cryosections (NLM terms); MULTIS MRI where visible | CPU, manual | 5–15 GB | The repaired BodyParts3D vessels (interim) | CT without contrast does not show vessels; one or two subjects only; NLM terms say nothing on derived works |
| **6. Swap the defaults** | — | The full test suite | — | Each part goes default-on once validated (owner's rule); BodyParts3D kept only for parts not yet replaced | Every measured test must still pass; regression windows re-pinned with comments |

## 5. Prototype: the transepicondylar width without installs

`tools/research/r22a/tew_prototype.py` (numpy from `.tools/opensim-env`, `python3 -I`, about 5 s; output `out_tew.txt`, byte-identical on a rerun). The steps (computed here):

1. **Inputs.** Joint round 6's elbow slabs (200 axial slices at 0.6 mm) and labels for donors 005–007, already in `local/research-data/multis-ct/`. Their sha256 hashes are printed first, as the manifest would hold them.
2. **Bone.** jr6's labels (400–450 HU, joints cut by erosion). A second reading grows the humerus by up to 3 voxels inside a 250 HU mask, never into another bone, because the epicondyles' cortex is thin.
3. **Axis.** The centroids of the humerus's slices where the ulna is absent (84–91 slices, the shaft and supracondylar ridges), fitted by a line. It is tilted 5.8–10.8° from the slices.
4. **Width.** The humerus's boundary voxels are projected on the plane normal to the axis. The width is the largest distance in that projection, plus one pixel for the voxels' extent. Its two ends lie 15–27 mm above the humerus's distal end, at the epicondyles.
5. **Atlas.** The BodyParts3D 4.0 humerus (FJ3368) is measured the same way. Its axis comes from mesh sections cut every 2 mm, 50–110 mm above the epicondyles.

| | TEW, mm |
|---|---|
| MULTIS 005, M 65 y, 162.6 cm | 66.7 (66.3 at 400 HU) |
| MULTIS 006, M 55 y, 177.8 cm | 70.5 (69.8) |
| MULTIS 007, F 55 y, 157.5 cm | 53.7 (53.0) |
| **MULTIS mean, n 3** | **63.6 ± 8.8** (63.0 at 400 HU) |
| Atlas, same rule | 63.7 (landmark to landmark 63.8) |
| `murray2000`, 7 cadaver arms (3 M, 4 F), calipers | 62.0 ± 5.3 (55–68) |

**Reading:**
- The atlas humerus's width equals the three donors' mean (ratio 1.002) and lies within `murray2000`'s range.
- The threshold moves the width by 0.4–0.7 mm, about 1 %: a partial-volume error that the pipeline must state for every bone measure.
- Three donors are not a population. The other six MULTIS donors need the full-resolution elbow region (about 70 MB each by range requests) to reach n = 9.
- Nothing in the model changes from this.

## 6. For the owner: installs and downloads to decide

Nothing has been installed or downloaded. Each item is independent.

1. **Stage 1 downloads (no install).** The rest of the MULTIS in vitro CT: the elbow-to-wrist bone region of all 9 donors by range requests, about 3–5 GB, or the whole CTs, 5.4 GB, under `local/research-data/`. CC BY 4.0.
2. **A small registration environment**, `.tools/seg-env` (uv, hash-locked): SimpleITK 2.5.8, itk-elastix 0.25.4, scipy 1.18, scikit-image 0.26 and nibabel 5.5. About 0.15 GB to download and about 0.5 GB installed (estimate). All Apache-2.0, BSD or MIT.
3. **The GPU environment** for muscles. PyTorch 2.15 with its CUDA 13 libraries (about 4 GB to download, about 7 GB installed; NVIDIA runtime proprietary, used offline only) and nnunetv2 2.8.1 (Apache-2.0), plus the **Gillespie arm-muscle weights**: 4.4 GB, Apache-2.0. About 12 GB in all. The GPU is currently held by `basalt` (20 GB): **may the stage use the GPU, and when?**
4. **ShapeWorks 6.8.1** (MIT, Linux tarball 1.45 GB), or our own correspondence code in Rust (no install, more work).
5. **3D Slicer** (BSD-style, about 0.4 GB download) for the manual muscle corrections. Who corrects, and is 10–20 h per donor acceptable?
6. **Mesh sets for the bone statistics:** the Brown carpal database (632 MB; SimTK login, owner), the Utah shoulder models (about 1 GB) and the Kolz meshes (151 MB). The Wang 2026 elbows (15.5 GB) stay deferred unless the owner releases them.
7. **TotalSegmentator.** Not recommended now. Its open `total` task gives only humerus, scapula and clavicle. Its forearm and muscle tasks need a non-commercial licence whose terms we could not read.

## New sources (not yet registered)

| Proposed id | Citation | Licence | Read |
|---|---|---|---|
| `gillespie2026` | Gillespie, Geithner, Firouzabadi, Carvajal, et al. (2026). Arm and shoulder muscle segmentation in axial MRI with UNet deep learning model. J Biomech 207:113557. doi 10.1016/j.jbiomech.2026.113557. Weights: github.com/TheARMSLab/nnUNet_MRI_arm_muscles (release v1). | Paper: not stated; weights and code Apache-2.0 | Abstract (Europe PMC), repository README and licence |
| `wasserthal2023` | Wasserthal J, et al. (2023). TotalSegmentator: robust segmentation of 104 anatomic structures in CT images. Radiol Artif Intell. PMC10546353. | Article: not stated in what was read | Abstract (Europe PMC) |
| `multis-invivo` | Neumann EE, et al. (2018). Sci Data (PMC6154283); MULTIS in vivo data, doi 10.18735/S5R97F | CC BY 4.0 | Helper: archive index, readme, paper |
| `kuleuven-wrist-pcct` | KU Leuven RDR, cadaveric wrists, doi 10.48804/DWF4RG | CC BY-SA 4.0 | Helper: DataCite and RDR |
| `cabibihan-armct` | Cabibihan, Harvard Dataverse, doi 10.7910/DVN/TJTSCM | CC0 1.0 | Helper: Dataverse API |
| `usc-handmri` | Wang B, Barbič J. USC Hand MRI dataset (viterbi-web.usc.edu/~jbarbic/hand-mri-dataset/) | CC BY 4.0 | Helper |
| `marzola2021data` | Marzola F, et al. (2021). Muscle ultrasound dataset, Mendeley doi 10.17632/3jykz7wz8d.1 | CC BY 4.0 (must cite the CBM article) | Helper: DataCite |
| `wang2026elbow` | Wang (2026), elbow CT, Zenodo 20305534; figshare 10.6084/m9.figshare.28245599 | CC BY 4.0 | Helper: Zenodo API, figshare API |
| `shapeworks` | ShapeWorks 6.8.1, SCI Institute, Univ. Utah | MIT | `LICENSE.txt` |
