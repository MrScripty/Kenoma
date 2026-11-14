# R6 — The shoulder girdle: how the clavicle and scapula should move with the arm

Collected 2026-11-14 by a delegated literature task, for issue I21 (the fixed shoulder blade). Every number below was read in the source named, at the depth recorded for it in the registry (`reference/sources/shoulder-girdle.toml`, and the existing entries `holzbaur2005`, `saul2015`, `seth2019`, `ackland2008`, `wu-isb-upper-limb-2005`, `moromizato2016`, `cdc-normal-rom`): `full` (body text and tables, or the whole model file), `abstract` or `registry`. Values computed here from a model file say so. Nothing in the model or the code was changed.

| Table | Contents |
|---|---|
| `h_shoulder_rhythm_measured.csv` | 176 rows: girdle and glenohumeral angles measured with bone pins (Ludewig 2009) and biplane fluoroscopy (Kolz 2021), with abstract-level leads |
| `h_shoulder_rhythm_models.csv` | 43 rows: joints, centres, axes, couplings and ranges of the Stanford VA (Holzbaur 2005) and MoBL-ARMS (Saul 2015) model files and of the thoracoscapular model (Seth 2016, 2019) |
| `h_shoulder_rhythm_holzbaur_computed.csv` | 63 rows: the Stanford VA rhythm expressed in ISB angles, computed here |

## Summary

The simplest formulation that agrees with what was measured, and the one both reference models of the upper limb use, is a **shoulder rhythm**: the clavicle and the scapula become two moving bodies whose orientations are fixed functions of how far the humerus is raised from the trunk, while the humerus keeps its three present coordinates, measured against the trunk. Only the glenohumeral centre and the points of the muscles on the scapula and clavicle move with the girdle. The present whole-shoulder ranges then become correct as they stand, because the girdle now supplies its share of the motion.

**One coefficient is well supported:** the scapula turns upward by about 0.30 to 0.32 degrees for each degree the arm is raised. That is a glenohumeral-to-scapular ratio of about 2:1. Bone pins (Ludewig 2009: 2.1 to 2.4), fluoroscopy (Kolz 2021: about 2:1 incrementally, 46° of scapular upward rotation over 151° of elevation), the Holzbaur 2005 model file (0.32, computed here) and the rig behind Ackland's moment arms (2:1 beyond 30°) all agree.

**The other components are not settled by the sources read in full**, and their sizes differ by a factor of two or more:

- posterior tilt of the scapula;
- internal rotation of the scapula;
- retraction, elevation and axial rotation of the clavicle.

The only complete set of coefficients read in full is the five straight-line couplings in the Holzbaur model file. The recommendation is to use them as the first version, carried onto the atlas as rotations relative to the trunk's ISB axes, and to replace them once a per-angle bone-pin table can be read.

## 1. Measured shoulder rhythm

### Bone pins: Ludewig et al. 2009 (`ludewig2009`, full; appendix not read)

- **Subjects:** 12 people without shoulder trouble (7 men, 5 women), 22 to 41 years old.
- **Method:** transcortical pins in the clavicle, the scapula and the humerus, carrying electromagnetic sensors; a thorax sensor taped to the sternum.
- **Motions:** active raising in flexion, in scapular-plane abduction (40° in front of the coronal plane) and in coronal abduction.
- **Frames:** ISB axes. Clavicle and scapula angles are relative to the thorax, AC angles are the scapula relative to the clavicle, and GH angles are the humerus relative to the scapula.
- **Range covered:** data were analysed up to 120° of humerothoracic elevation, which every subject reached.

The per-angle values are in an online appendix that PMC serves only after a browser check, so they were **not read**. What was read:

| Quantity | Arm at the side (Table I, mean ± SE) | Change during elevation, mean of the three planes (Results) |
|---|---|---|
| SC retraction | 19.2 ± 2° | 23 → 39° (+16) |
| SC elevation | 5.9 ± 1° | 11 → 17° (+6) |
| SC posterior axial rotation | 0.1 ± 0° | +31° |
| ST internal rotation | 41.1 ± 2° | 37 → 35° (−2) |
| ST upward rotation | 5.4 ± 1° | 11 → 50° (+39) |
| ST tilt | 13.5 ± 2° anterior | −13 → 8° (+21 posterior) |
| AC internal rotation | 60.0 ± 2° | 57 → 65° (+8) |
| AC upward rotation | 2.5 ± 1° | 5 → 16° (+11) |
| AC tilt | 8.4 ± 2° anterior | −4 → 15° (+19 posterior) |
| GH elevation | 0.8 ± 1° | +85° |
| GH external rotation | 14.1 ± 4° | +10 to +51°, depending on the plane |

- The averaged "end position" is **not tied to a stated humerothoracic angle**.
- **Ratio of GH elevation to ST upward rotation** (slope of the regression line): 2.1 in abduction, 2.4 in flexion, 2.2 in the scapular plane.
- **The plane of elevation matters most for the angles about a vertical axis:**
  - the scapula is 7° more internally rotated in flexion and 7.5° less in abduction than in the scapular plane;
  - SC retraction differs by up to 15° between flexion and abduction;
  - the GH plane of elevation differs by up to 27°.
- Raising and lowering differ by at most 2°.
- The authors report "substantial variability" between subjects. No SD is printed in the parts read.

### Biplane fluoroscopy: Kolz et al. 2021 (`kolz2021`, full)

- **Subjects:** 20 healthy people in two groups, under 35 years (26 ± 3 years) and over 45 years (58 ± 7 years), 5 men and 5 women in each; right shoulders.
- **Method:** CT bone models tracked in biplane fluoroscopy; trunk from skin markers.
- **Angle sequences:** HT and GH angles decomposed X–Z′–Y″ (elevation, plane of elevation, axial rotation); ST angles Y–X′–Z″ (ISB).
- **Spread:** Table 1 gives mean and SD.

| Under 35 years | HT | ST upward (lateral) rotation | ST protraction | ST tilt | GH elevation | GH IR/ER |
|---|---|---|---|---|---|---|
| Scapular-plane abduction, start → end | elevation 6 ± 6 → 157 ± 12 | −14 ± 8 → 32 ± 9 | 42 ± 9 → 44 ± 7 | −8 ± 3 → −3 ± 4 | 8 ± 8 → 102 ± 8 | 40 ± 9 → 53 ± 7 |
| Rotation with the arm at the side, range | 117 ± 18 | 4 ± 2 | 10 ± 5 | 3 ± 1 | 6 ± 2 | 109 ± 15 |

- **Incremental rhythm:** near 2:1 over the whole range. Measured from the start position it peaked near 6:1 early and settled near 2:1 above about 50° (Figure 7 caption).
- **Hand behind the back**, to L4–L5 and to maximum reach: the scapula is about 10° more medially (downward) rotated and 5° more anteriorly tilted than at rest (Results, Static Poses). The pose angles themselves are only plotted.
- The **open data set** (CC BY 4.0, Zenodo, doi 10.5281/zenodo.4289456) holds every subject's trajectories. It was not downloaded.

### Leads read only as abstracts

| Source | What it reports |
|---|---|
| `mcclure2001` (8 volunteers, pins in the scapular spine) | Scapular-plane elevation: upward rotation 50 (SD 4.8)°, posterior tilt 30 (13.0)°, external rotation 24 (12.8)°; GH:ST ratio 1.7:1 |
| `braman2009` (bone pins, unconstrained reaching) | Ratio 2.3 raising, 2.7 lowering |
| `poppen-walker-1976` (radiographs, 12 subjects) | Ratio 5:4 after about 30°; GH centre within 6 mm of the centre of the humeral head |
| `degroot-brand-2001` (10 subjects, 23 supported arm positions with 20 N at the elbow) | Five linear regression equations in humerus orientation, initial posture and force direction. No coefficients in the abstract |
| `xu2014` (38 people, 118 postures) | Validation RMSE 6.6 to 11.1° |
| `grewal-dickerson-2013` | Rhythm including axial rotation; linear in every angle except clavicle elevation |
| `xu2016` | Six published regression rhythms tested on new subjects: none better than the others, RMSE above 5° for every angle |
| `lawrence2014-part1`, `lawrence2014-part2`, `teece2008`, `phadke2011` | Same bone-pin laboratory as Ludewig; their appendices probably hold the per-angle values |

`inman1944` and `freedman-munro-1966` are recorded as registry entries only.

### What the Holzbaur and Saul rhythm comes from

Holzbaur 2005 (pp. 830–831): "the movement of the shoulder girdle is determined by the regression equations described by de Groot and Brand, simplified to vary only with thoracohumeral (shoulder elevation) angle." Saul 2015 uses the same kinematics. Neither paper prints the coefficients or says which regression terms were kept. They are read in section 2 from the model files.

### Where the sources disagree

- **Posterior tilt of the scapula over the motion:** 5 ± 3° (Kolz), 21° (Ludewig), 30 ± 13° (McClure, abstract). The studies use different scapular origins (glenoid centre in Kolz, ISB angulus acromialis elsewhere), different trunk sensors and different end angles.
- **Scapular internal rotation:** falls by 2° (Ludewig) but external rotation of 24° (McClure, abstract). Braman (abstract): internal rotation up to 125° of GH elevation, then external.
- **Clavicle axial rotation:** Ludewig measured 31° posterior rotation. Seth 2016 leaves it out "since axial rotation cannot be accurately measured and the conoid ligament limits axial rotation".
- **Scapular motion during rotation with the arm at the side:** Kolz measured 10 ± 5° of protraction. Grewal and Dickerson (abstract) found that axial rotation did not influence protraction.

## 2. How the published models do it

### Stanford VA upper limb model, Holzbaur 2005

Read from the model file (`stanford-va-upper-limb-model`, full; BSD-3). Its joints are linked in this order: thorax → `sternoclavicular` → clavicle → `unrotscap` → `acromioclavicular` → scapula → `unrothum` → `shoulder0`, `shoulder1`, `shoulder2` → humerus.

- **Sternoclavicular joint:** centre (6.3, 6.9, 25.5) mm in the thorax frame (x forward, y up, z lateral). Two rotations, about a near-vertical axis and a near-posterior axis. The third, axial rotation of the clavicle, is a constant zero.
- **Acromioclavicular joint:** the scapula's origin, at (−14.3, 20.1, 135.5) mm in the clavicle frame. Three rotations.
- **Glenohumeral centre:** (−9.6, −34.0, 9.0) mm in the scapula frame.
- **The couplings:** every girdle rotation is a straight line in `shoulder_elv`, as a two-point natural cubic spline through zero. The slopes, in radians per radian, are:

  | Coordinate | Slope |
  |---|---|
  | `sternoclavicular_r2` | −0.242 |
  | `sternoclavicular_r3` | 0.1025 |
  | `acromioclavicular_r1` | 0.178 |
  | `acromioclavicular_r2` | −0.049 |
  | `acromioclavicular_r3` | 0.396 |

- **The `unrot` joints** apply the same rotations negated and in reverse order. So the humerus angles stay thoracohumeral, whatever the girdle does: `elv_angle`, then `shoulder_elv`, then `shoulder1_r2 = −elv_angle`, then `shoulder_rot`. The girdle only carries the GH centre and the muscle points.
- **Ranges:** `elv_angle` −90 to 130°, `shoulder_elv` 0 to 180°, `shoulder_rot` −90 to 20°.
- **Rotation and reaching behind:**
  - with the arm at the side, rotation moves no girdle bone;
  - reaching behind the body is elevation in a plane down to −90°, and the girdle follows `shoulder_elv` exactly as it does in front. The scapula therefore rotates upward in extension, where Kolz found it rotating downward.
- **The paper's own caveats** (p. 838): the plane of elevation also affects girdle motion in the source data, and the simplification "will influence moment arms of the muscles that cross from the torso to the humerus". The paper compares its shoulder moment arms with the scapula fixed (pp. 830–831).

### MoBL-ARMS, Saul 2015

Read from the model file (`mobl-arms-model`, full; BSD-3, non-commercial use only).

- The joints and couplings are those of the Stanford VA file; the end points agree to six digits.
- **Ranges:** `elv_angle` −95 to 130°, `shoulder_rot` −90 to 120°.
- Saul 2015 Table 2 starts its joint-restraint torques beyond 30 to 150° of elevation, −60 to 100° of elevation plane and −60 to −10° of rotation.
- Masses: clavicle 0.156 kg and scapula 0.704 kg (Table 1, already in `g_saul2015_table1_model_segment_inertia.csv`).

### What that rhythm means in ISB angles (computed here)

Method:

- The five couplings were applied with the file's axes and offsets, in the abduction plane.
- They were expressed in ISB frames built from the thorax, scapula and humerus markers of the Seth 2019 model file. That file shares the Stanford VA sternoclavicular axes, thorax offset and glenohumeral offset, so the two are assumed to share body frames. That assumption is not stated by either source.
- The full table is in `h_shoulder_rhythm_holzbaur_computed.csv`.

| `shoulder_elv` | 30° | 60° | 90° | 120° | 150° | 180° |
|---|---|---|---|---|---|---|
| Scapular upward rotation since 0° | 9.3 | 18.9 | 28.7 | 38.7 | 48.6 | 58.3 |
| Scapular posterior tilt since 0° | 8.2 | 15.4 | 21.5 | 26.2 | 28.7 | 27.6 |
| Scapular internal rotation since 0° | 3.5 | 6.8 | 10.5 | 14.8 | 20.5 | 29.4 |
| Clavicle retraction since 0° | 7.0 | 14.1 | 21.4 | 28.9 | 36.6 | 44.5 |
| Clavicle elevation since 0° | 4.0 | 7.8 | 11.5 | 15.0 | 18.3 | 21.4 |
| GH : ST ratio | 2.23 | 2.18 | 2.14 | 2.10 | 2.08 | 2.09 |
| GH centre moves (mm) | 12 | 25 | 39 | 54 | 70 | 89 |

**Against the measurements:**

- **Agrees:** upward rotation (0.32° per degree; Kolz 46° over 151°, Ludewig 2.1 to 2.4).
- **Close:** posterior tilt, between Ludewig's and McClure's.
- **Twice to three times the bone-pin changes:** clavicle retraction and elevation (Ludewig +16° and +6° over the whole motion).
- **The opposite trend:** scapular internal rotation.

What the moving glenohumeral centre should be was not found in any source read.

### Thoracoscapular model, Seth 2019 and 2016

Read from the model file and both papers (`seth2019`, `seth2016`, full; CC BY 4.0).

- **Sternoclavicular joint:** two rotations (`clav_prot`, `clav_elev`), the same axes and centre as Holzbaur's.
- **Scapulothoracic joint:** four coordinates (`scapula_abduction`, `scapula_elevation`, `scapula_upward_rot`, `scapula_winging`). The scapula's joint frame moves on a thoracic ellipsoid with radii 83.0, 200.0 and 83.0 mm.
- **Acromioclavicular joint:** a point constraint joining a clavicle point (−29.2, 20.2, 120.1) mm to a scapula point (−13.6, 0.1, −15.2) mm.
- **Glenohumeral joint:** at the Holzbaur centre. Its angles are measured in the scapula's body frame, not the ISB frame: `plane_elv` −86 to 180°, `shoulder_elv` −45 to 145° (not clamped), `axial_rot` ±90°.
- **No coupling at all.** The scapula is moved by trapezius, serratus anterior, the rhomboids, levator scapulae and pectoralis minor.
- **Rotation and reaching behind** are free scapular motion, set by muscles and by what is being tracked.
- **Validation (Seth 2016):** fitted to one subject's bone-pin markers, mean error 1.9 mm. Seth 2019 argues that coupled rhythms make the glenohumeral muscles do the scapula's work.

`das3.osim` (already staged; licence conflict noted in its `SOURCE.txt`) was not used.

## 3. What the split means for ranges

The model's present ranges are thoracohumeral, measured with a goniometer against the trunk (r5): flexion 168.8°, extension 65.7°, abduction 179.8°, external rotation 91.5°, internal rotation 58.4°.

**Under a rhythm they keep that meaning** and need no change. What changes is what the glenohumeral joint has to supply at their ends:

- **Elevation:**
  - with 0.32° of scapular upward rotation per degree, the GH joint supplies about 114° at 168.8° of flexion and 122° at 179.8° of abduction (planar subtraction);
  - at the end of active scapular-plane elevation Kolz measured GH elevation 102 ± 8° (from 8 ± 8°) at HT 157 ± 12°, where the same rule predicts 106°;
  - Ludewig measured +85° of GH elevation over the range analysed;
  - this is the evidence that a glenohumeral joint alone cannot reach the present 180°. With the rhythm in place it does not have to.
- **Axial rotation with the arm at the side:**
  - the glenohumeral joint supplies nearly all of it: Kolz measured 109 ± 15° GH against 117 ± 18° HT, with 10 ± 5° of scapular protraction;
  - the present rotation range can stay as it is, without coupling.
  - The end of internal rotation in Kolz's motion was set by the forearm meeting the abdomen, not by the joint.
- **Extension:** no source read in full gives the glenohumeral share. Kolz shows only that the scapula rotates downward and tilts forward behind the back.
- **Not comparable across studies:** glenohumeral angles depend on the angle sequence (`phadke2011`, abstract) and on the scapular frame. Kolz uses X–Z′–Y″ about the glenoid centre, and Seth's ranges are in a non-ISB body frame. None of these GH ranges should be copied into the model as joint limits.

## 4. What the atlas offers

Read from `models/atlas/bodyparts3d/manifest.json`, `landmarks.json` and `joint_gaps.json` (release 4.0, CC BY 4.0, all files stored).

- **Bones:**
  - separate surfaces for the clavicle (FJ3362) and the scapula (FJ3384), so they can be two moving bodies;
  - manubrium (FJ3290), body of the sternum (FJ3178), xiphoid (FJ3153);
  - right ribs 1 to 12 (FJ3334, FJ3336, FJ3338, FJ3340, FJ3342, FJ3344, FJ3346, FJ3347, FJ3348, FJ3330, FJ3331, FJ3332) and costal cartilages 1 to 7;
  - vertebrae C1 to T12. A thoracic ellipsoid could be fitted to these ribs later.
- **Muscles that move the scapula:**
  - trapezius in three parts: descending FJ1521, transverse FJ1554, ascending FJ1520;
  - rhomboid major FJ1536, rhomboid minor FJ1537;
  - levator scapulae FJ1532;
  - serratus anterior FJ1459;
  - pectoralis minor FJ1456;
  - subclavius FJ1460.

  All of these are release-4.0 files stored in the repository. Their release-3.0 counterparts are listed in the manifest but not stored.
- **Joints:**
  - `joint_gaps.json` measures the sternoclavicular joint (clavicle and manubrium interpenetrate: 352 sample points inside) and the acromioclavicular joint (smallest gap 1.1 mm);
  - **there are no landmarks** for the SC or AC centres, nor for the ISB scapular points (AA, TS, AI) or the coracoid: `landmarks.json` holds only humerus, radius and ulna points;
  - the thorax landmarks IJ, PX, C7 and T8 exist (computed by the builder, `build-report.md`), so the trunk's ISB frame is available.
- **Absent from the atlas:** latissimus dorsi in release 4.0, and every ligament of the shoulder girdle (sternoclavicular, costoclavicular, acromioclavicular, coracoclavicular, coracoacromial; r4).
- r4 also records that the release-4.0 clavicle and scapula were re-posed against release 3.0, by 5.8° and 4.5°.

## 5. Recommendation

### Bodies and joints

- **Bodies:** thorax (fixed); clavicle; scapula; humerus.
- **Joints:**
  - the clavicle turns about a sternoclavicular centre;
  - the scapula turns about an acromioclavicular centre carried by the clavicle;
  - the humerus keeps its ball joint, but its centre (the head centre as now) is carried by the scapula.
- **Centres:** the SC and AC centres must be located on the atlas surfaces. They are a geometry task and are not provided.

### Which coordinates stay free

- **Free:** the three present coordinates, `shoulder_flexion`, `shoulder_abduction` and `shoulder_rotation`, with their present axes, measured against the thorax, and their present r5 ranges.
- **Dependent:** the clavicle and scapula orientations, functions of the thoracohumeral elevation.
- **The elevation:** e = arccos(cos f · cos a), with f the flexion and a the abduction. This follows from the builder's flexion-then-abduction definition (`crates/arm_builder/src/skeleton.rs`).
- **The humerus orientation does not depend on the girdle**, as in the Holzbaur file's `unrot` construction.

### The functions

- **The rotation:** the girdle rotations of the Stanford VA file, as rotations relative to the thorax:
  - R_clavicle(e) · R_clavicle(e₀)ᵀ about the SC centre;
  - R_scapula(e) · R_scapula(e₀)ᵀ about the AC centre;
  - each expressed in the trunk's ISB axes and applied to the atlas bones in their atlas pose.
- **Coefficients:** the five straight lines of `h_shoulder_rhythm_models.csv` (source `stanford-va-upper-limb-model`). Their ISB meaning is in `h_shoulder_rhythm_holzbaur_computed.csv`.
- **Frame-independent:** this needs only the trunk's ISB frame (available) and the two centres. It does not need the scapular frames, because relative rotations about thorax-fixed axes do not depend on them.
- **e₀:** the atlas pose has f = −1.31° and a = 10.99°, so e₀ = 11.1°. Making the atlas pose the rhythm's value at e₀ is **chosen**. It keeps the rotator cuff sarcomere lengths set at the atlas pose (Ward 2006) unchanged.

### Extension and reaching behind

- **The evidence does not decide this.** Kolz reports only static changes (about 10° of downward rotation and 5° of anterior tilt behind the back). Holzbaur's rhythm moves the scapula the wrong way.
- **The simplest chosen rule:** compute e with the flexion clipped at zero, so the girdle stays at its atlas pose in pure extension, as now. It must be labelled as chosen.

### Smoothness at the arm's side

- arccos(cos f · cos a) is not smooth at e = 0, so a rhythm linear in e has a kink there, where the arm hangs.
- Kolz's start-referenced ratio (up to 6:1 early, about 2:1 above 50°) suggests that a rhythm flat at the side would fit better. No coefficients for such a shape were read, so it **must be fitted to data**, not guessed.

### What stays wrong afterwards

- **One rhythm for every plane of elevation**, where Ludewig measured differences between planes of up to 15° (clavicle retraction) and 7 to 7.5° (scapular internal rotation).
- **Clavicle retraction and elevation** two to three times Ludewig's changes, and scapular internal rotation rising where Ludewig measured a fall. These move the glenohumeral centre: 39 mm at 90° and 89 mm at 180°. No source read gives its true path.
- **No clavicle axial rotation** (31° measured).
- **No independent scapular motion:** no shrugging, no dependence on load. De Groot and Brand used 20 N; Holzbaur notes the rhythm was not tested at high speed or load.
- **The glenohumeral muscles do the girdle's work**, and the thoracoscapular muscles are still absent (Seth 2019).
- **Variation between people:** any regression rhythm misses individual scapular angles by more than 5° (`xu2016`, abstract).
- **Mass:** the girdle's mass would need a source. Saul's 0.156 and 0.704 kg are model values for a generic man.

### What must be checked after the change

- **Ackland 2008's moment arms.**
  - The cadaver rig pivoted the scapula to give 2:1 beyond 30°. That matches this rhythm (2.1 to 2.2) better than the fixed blade does.
  - Before comparing, re-read Ackland's Methods to establish whether its angles are humerothoracic or glenohumeral, and what its rhythm was below 30°. The registry note records only the 2:1 sentence.
  - Then compare moment arms about thoracohumeral elevation with the rhythm active. Holzbaur compared with the scapula fixed.
- **Strength:** Holzbaur 2007 abduction and adduction strength at 60°.
- **Paths through bone:** the deep paths with the arm overhead, especially the latissimus bundles and the humerus against the acromion (I22).
- **Fibre lengths** over the full ranges: biceps at 180° of abduction.
- **The atlas girdle at rest:** its ISB angles against Ludewig's Table I (scapular internal rotation 41.1°, upward rotation 5.4°, anterior tilt 13.5°).
- **The whole-arm motion test:** its energy account, once the girdle moves.

### Alternatives considered and rejected

1. **Keep the fixed blade and cut the ranges to glenohumeral ones.** The arm could not be raised overhead, and Ackland's 2:1 rig would still not match.
2. **A free scapula moved by its muscles (Seth 2019).** This is the end state that I21 asks for, and the atlas has the muscle surfaces. But it needs a thoracic surface, two to four more coordinates per girdle bone, control of muscles with no data yet, and stiff dynamics. It is the later step.
3. **A plane-dependent regression rhythm:** de Groot and Brand in full, Grewal and Dickerson, or Xu 2014. None could be read in full, so their coefficients are unknown here. They would be the first upgrade.
4. **Upward rotation alone**, the best-agreed coefficient. It would leave out the posterior tilt and clavicle motion that every study measures. Their size is uncertain, but they are not absent.
5. **The MoBL-ARMS file as the source.** Its numbers are identical to the Stanford VA file's, and its licence is non-commercial.

## Gaps

- Ludewig 2009's appendix (per-angle values for three planes, raising and lowering) and the Lawrence 2014 appendices could not be read: PMC served a browser check. These would give plane-dependent, per-angle bone-pin rhythms in ISB terms.
- de Groot and Brand 2001, Xu 2014, Grewal and Dickerson 2013, McClure 2001, Inman 1944, Poppen and Walker 1976: closed or blocked. Read as abstracts or records only.
- How the Holzbaur coefficients were derived from de Groot and Brand (which terms, which plane): stated nowhere read.
- The path of the glenohumeral centre during elevation, and the glenohumeral share of extension: not found in any source read in full.
- Ackland 2008: the definition of its angles (humerothoracic or glenohumeral) needs re-reading. Its PMC page could not be fetched this time.
- The Kolz 2021 data set (CC BY 4.0) is the open route to a fitted, per-degree scapular rhythm in the scapular plane. It was not downloaded. It has no clavicle.

## Corrections to earlier records

- The `saul2015`, `holzbaur2005` and `seth2019` entries do not yet name `h_shoulder_rhythm_models.csv`, which now holds values from them. This task was not allowed to edit them.
- The build report's statement that "the shoulder blade supplies about a third of the arm's elevation" is consistent with the sources read here: 0.30 to 0.32 of humerothoracic elevation as scapular upward rotation. It cites no source.
