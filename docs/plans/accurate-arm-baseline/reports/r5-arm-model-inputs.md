# R5 — Inputs for the arm model: subject, joint ranges and axes, fibre operating lengths

Collected 2026-11-13 by a delegated literature task that read sources on the web. Every number below was read in the source named, at the depth recorded for it in the registry (`reference/sources/arm-model.toml`): `full` (body text and tables), `abstract`, `registry` (bibliographic record only) or `not read` (a lead). The tables are in `reference/measurements/h_*.csv`.

| Table | Contents |
|---|---|
| `h_joint_range_of_motion.csv` | 84 rows: normal ranges of shoulder, elbow, forearm and wrist motion |
| `h_joint_axes_and_frames.csv` | 64 rows: ISB frames and signs; elbow, forearm, wrist and shoulder axes; carrying angle; humeral head radius |
| `h_sarcomere_lengths_in_situ.csv` | 39 rows: sarcomere lengths measured in a stated posture, and optimal sarcomere length |
| `h_latissimus_dorsi_seth2019.csv` | 35 rows: three latissimus dorsi bundles of the Seth 2019 shoulder model |

## What the model uses

**Subject.** The BodyParts3D paper (`bodyparts3d-2009`, full) says the atlas was built "on the framework of" the voxel model TARO, made from 2 mm MRI of a male volunteer, then re-segmented and edited by medical illustrators. NICT (`nict-voxel-models`, full) gives TARO as 65 kg and 173.2 cm on one page, 172.8 cm on another. The atlas mesh measures 1.72 m. The volunteer's age was not found. Because illustrators "supplemented" and "clarified" shapes, the atlas is an edited derivative of one person, not a scan.

**Ranges of motion (passive, goniometer).**

| Motion | Value (SD) | Group | Source, depth |
|---|---|---|---|
| Shoulder flexion | 168.8° (8.0) | 114 US men aged 20–44 | `cdc-normal-rom`, full |
| Elbow flexion | 144.6° (5.5) | same | same |
| Elbow extension past straight | 0.8° (3.8) | same | same |
| Forearm pronation | 76.9° (7.0) | same | same |
| Forearm supination | 85.0° (6.6) | same | same |
| Shoulder extension | 65.7° (5.4) | 42 Japanese men aged 20–29 | `moromizato2016`, full |
| Shoulder abduction | 179.8° (1.2) | same | same |
| Shoulder external rotation | 91.5° (10.1) | same | same |
| Shoulder internal rotation | 58.4° (10.9) | same | same |
| Wrist flexion | 87.0° (8.5) | same | same |
| Wrist extension | 79.0° (9.6) | same | same |
| Wrist radial deviation | 18.6° (2.6) | 120 Korean adults, active | `chung1986`, abstract only |
| Wrist ulnar deviation | 28.3° (5.1) | same | same |

The standard deviations and group sizes of the CDC rows were calculated from the study's public-use data file (they reproduce every printed mean and confidence interval); the file itself is not copied here because of its use restriction. Moromizato's abduction sits at 180° with an SD near 1°, which looks like a ceiling of the measuring convention, and its text does not say whether rotation was measured with the arm at the side.

**Joint axes.**

- ISB recommendation (`wu-isb-upper-limb-2005`, full): for a right arm, X forward, Y up or proximal, Z to the right; elbow flexion, pronation, wrist flexion, ulnar deviation and humeral internal rotation are positive. Neutral forearm rotation is the thumb-up position with the elbow at 90°; in the anatomical position the forearm is supinated. The ISB shoulder angles are a Y–X–Y sequence (plane of elevation, elevation, axial rotation), not clinical flexion and abduction.
- Elbow (`bottlang2000`, full, 7 cadaver elbows): the average axis passes through the inferior anterior medial epicondyle, the centre of the trochlea and the centre of the capitellum; it makes 86.1° (SD 2.5) with the humeral shaft and wanders by 2.6° to 5.7° and 1.4 to 2.0 mm over the range of motion.
- Forearm: from the centre of the radial head to the centre of the head of the ulna, or slightly dorsal to it (`hollister1994`, `nakamura1999`, `matsuki2010`, `tay2010`, all abstracts).
- Wrist: both axes lie in the head of the capitate (`youm1978`, abstract) and pass about 3.9 mm apart (`neu2001`, abstract). No source read in full gives their orientation.
- Shoulder: the centre of rotation is the centre of the sphere fitted to the joint surfaces within about 4 mm (`veeger2000`, `veeger1997`, `meskers1998`, abstracts). Humeral head radius 22.1 mm (`ward2006cuff`, full, 10 shoulders) to 24 mm (`iannotti1992`, abstract).
- Carrying angle in extension, men: 11.6° (SD 3.2) (`vanroy2005`), 10.97° (SD 4.27) (`paraskevas2004`), both abstracts.

**Fibre operating lengths.**

| Muscle | Posture | Sarcomere length | n | Source, depth |
|---|---|---|---|---|
| Brachioradialis | elbow fully extended, forearm neutral | 3.90 µm (SD 0.27) | 8 | `lieber2005br`, abstract |
| ECRB | wrist fully extended → fully flexed | 2.6 → 3.4 µm | 5 | `lieber1994`, abstract |
| FCU | wrist flexed → extended, elbow 20° flexed | 2.84 → 4.16 µm | 5 | `lieber1997fcu`, abstract |
| Supraspinatus | arm at side, fixed cadaver | 3.23 µm (SE 0.05) | 10 | `ward2006cuff`, full |
| Infraspinatus | same | 3.18 µm (SE 0.06) | 10 | same |
| Teres minor | same | 2.80 µm (SE 0.07) | 10 | same |
| Subscapularis | same | 2.52 µm (SE 0.09) | 10 | same |

The in-vivo values are intra-operative laser diffraction on passive muscle. Optimal sarcomere length of human muscle is 2.80 µm from measured filament lengths (`lieber1994`, abstract); later papers of the same laboratory use 2.7 µm. Fibre lengths taken from a data set must be paired with the optimal length that data set used. The brachioradialis measurement conflicts with the 2.9 µm that Murray et al. (2000) assumed for the elbow flexors at 10° of flexion. No measured sarcomere length was found for biceps, brachialis, triceps, deltoid or pectoralis major; `chang1999` (abstract; a model fitted to torque in seven subjects) puts biceps, brachialis and brachioradialis at optimum length at 110°, 100° and 50° of elbow flexion.

**Latissimus dorsi.** The atlas release in use has no latissimus dorsi. The Seth 2019 thoracoscapular model (`seth2019`, paper and model file read in full; CC BY 4.0) has three bundles with path points in thorax and humerus frames and a wrapping ellipsoid on the rib cage. The coordinates belong to that model's generic skeleton and need mapping onto the atlas by landmarks.

**Control and target motion.** Thelen, Anderson and Delp 2003 (`thelen-cmc-2003`, full): desired accelerations from tracking error with gains k_p = 400, k_v = 40 (critically damped); static optimisation minimising the sum of squared activations; excitations u = a* + k_u (a* − a) with k_u = 10; then forward integration of the full model, which the paper counts as a fourth stage. Flash and Hogan 1985 (`flash-hogan-1985`, full): the minimum-jerk path of the hand between two points at rest is x₀ + (x_f − x₀)(10τ³ − 15τ⁴ + 6τ⁵), written in the paper's equation 2 in an equivalent form; measured peak speed was 1.805 (SD 0.153) times amplitude over duration against a predicted 1.875. The model is stated for the hand in external coordinates, not for joint angles.

## Gaps

- The age of the TARO volunteer, and which of the two statures its paper reports.
- Radial and ulnar deviation of the wrist: no normative study read in full.
- Boone and Azen 1979, the one study covering every motion, has no numbers in its abstract and no open copy was found.
- In-vivo sarcomere lengths for the wrist muscles and brachioradialis were read as abstracts only; Langenderfer et al. 2004 (*Clinical Biomechanics* 19(7):664–670) holds a table for shoulder and elbow muscles but is closed.
- Orientation of the wrist's two axes and which is more distal.
- The measured latissimus coordinates behind the Delft and Seth models (Klein Breteler 1999) are closed.

## Corrections to earlier records

- Langenderfer 2004 is in *Clinical Biomechanics*, not the *Journal of Biomechanics*.
- The registry id `ward2006` is the digital flexor tendon paper; the rotator cuff paper is `ward2006cuff`.
