# Roadmap to the complete arm

**Goal (owner, 2026-11-18):** a complete, anatomically accurate simulated arm, fully backed by cited medical research.

Every tissue passes through seven stages:

1. **Research:** a cited report with subject metadata and reproducible scripts.
2. **Model:** geometry and constants in `models/arm/`, each value with a source.
3. **Simulation:** in the tissue solver, as a toggle until it is proven, then a default.
4. **Validation:** tests against measured targets. Failures are recorded as failures.
5. **Labs:** Rust/WASM laboratories in the book.
6. **Proofs:** Lean statements where a property can honestly be proved.
7. **Chapter:** a book chapter that teaches the principle and the evidence.

Status key: ✓ done · ◐ partial · ○ not started · ▶ running now.

## Status by tissue (2026-11-18)

| Tissue | Research | Model | Simulation | Labs | Proofs | Chapter |
|---|---|---|---|---|---|---|
| Rigid skeleton (thorax, humerus, ulna, radius, hand as one body) | ✓ | ✓ | ✓ | ✓ | ◐ | ✓ |
| Bone as a tissue (cortical, trabecular, marrow, periosteum, entheses) | ✓ r18f | ◐ ulna and radius bodies carry their own bone (line-model round wrist-hand) and their soft tissue by the anatomy (line-model round 2, wrist); atlas sections and cortical constants for beam strain (bone round 1); forearm cortical walls measured on the MULTIS CT, nine donors (bone round 2) | ◐ rigid in the dynamics; beam strain and the hand error budget post-processed (bone round 1, `biomech::bone`), in three sets beside every tissue run and in its recording (bone round 2); the forearm as a joined frame in torsion (`bone::frame`, bone round 2; not yet in the budget); elastic bone planned | ○ | ○ | ○ |
| Scapula, clavicle, carpals as moving bodies | ✓ r18c, r18d | ◐ scapula and clavicle re-posed to the measured rest (ISB-frame composite, shoulder round 2) and moved by the composite rhythm, with their own ten muscle lines (trapezius, serratus anterior, rhomboids, levator scapulae, pectoralis minor; round 2) (`Girdle::Rhythm`, not yet the default); carpals: the proximal row driven by the measured two-row coupling (carpus round 1, **default**), the atlas carpus re-seated on its radius from 4-D CT (`carpus_seating.json`; the hand's own 5 mm offset awaits a decision) | ◐ (the whole-arm task with the girdle moving closes its energy account) | ○ | ○ | ○ |
| Line muscles, 45 from shoulder to wrist | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| 3-D muscle, the 9 elbow muscles | ✓ | ✓ | ✓ | ◐ | ◐ | ✓ |
| 3-D muscle, the other ~36 shoulder and forearm muscles | ✓ r14k | ◐ volume labels | ◐ the 22 forearm and hand muscles pull on the tissue arm's bones as line muscles beside the bodies (tissue round 15, **default**; `line-muscles=omit`); no tissue contact until step 5 | ○ | ○ | ○ |
| Hand intrinsic muscles, finger joints, extensor hood | ✓ r18e | ◐ H1 lumped grasp: fingers body, knuckle pulleys, lumped interossei, handle (line-model round wrist-hand) | ◐ H1 **the default for every held weight** (grasp round 2): free and tracked in the line model, held closed on the handle in the tissue arm; `KENOMA_HAND=welded` restores the welded hand; FDP:FDS 0.98 (1.6), FPL not in the grasp, tenodesis abrupt (H2) | ○ | ○ | ○ |
| Tendons and aponeuroses | ✓ | ✓ | ✓ (Prony damping) | ◐ | ◐ | ✓ |
| Tendon sheaths, paratenon, retinacula, pulleys | ✓ r18g (+ r18d, r18e) | ◐ wrist retinacula and tunnels as held wraps (default); sheath friction coefficients on them | ◐ line model: held wraps on; capstan friction an option, static and in the dynamics (line-model round 2, wrist; the controllers do not yet reckon with it) | ○ | ○ | ○ |
| Elbow ligaments and capsule | ✓ (+ r18h) | ✓ (joint round 5: ring damper) | ✓ (joint labs, seated elbow; valgus after the anterior bundle is cut still fails, 0.64–0.88 against 0.94–1.58 N·m/° in Solitro's height-held rig with the notch as its cartilage outline (joint round 7; 0.07–0.56 before); joint round 6: the notch's bony arc matches measurement) | ✓ | ◐ | ✓ |
| Elbow cartilage | ✓ (+ r18h) | ✓ (joint round 5: trochlear ramp, notch tip cap, seated large-strain law; joint round 6: large-strain law in the atlas elbow too; joint round 7: the seated notch is its cartilage outline, 6° and 9° past the bony tips, `giannicola2015`; MULTIS MRI: 1.5 mm combined at the olecranon part, `miyamura2019`'s 1.60) | ✓ | ✓ | ◐ | ✓ |
| Shoulder joints: capsule, GH ligaments, labrum, cartilage, AC/SC | ✓ r18c | ◐ six GH capsule lines (1-D; postures against the scapula, 3 N·m at 54.7° ER as moore2010 with a calibrated 5.34× sheet factor, round 2) and a coracoacromial arch surface, with the moving girdle; labrum, cartilage and AC/SC ligaments not built (koh2005 constants recorded) | ◐ (1-D, girdle mode) | ○ | ○ | ○ |
| Wrist, DRUJ, TFCC, carpal ligaments, interosseous membrane | ✓ r18d | ◐ IOM label | ○ | ○ | ○ | ○ |
| Deep fascia, septa, aponeurotic sheets | ✓ r14g, r14g2 | ◐ volume label | ◐ (membrane variants; sliding sleeve queued) | ○ | ○ | ◐ |
| Intermuscular filler (loose connective tissue) | ✓ r14f, r14i | ◐ volume label | ○ | ○ | ○ | ○ |
| Bursae | ✓ r14e | ○ | ○ | ○ | ○ | ○ |
| Fat: subcutaneous, axillary, elbow fat pads | ✓ r14f | ◐ volume labels | ○ | ○ | ○ | ○ |
| Skin | ✓ r14h | ◐ volume label | ○ | ○ | ○ | ○ |
| Nerves and neurovascular bundles | ✓ r18a | ○ | ○ | ○ | ○ | ○ |
| Arteries, veins, lymphatics | ✓ r18b | ◐ interim geometry (15 repaired atlas vessels) | ○ | ○ | ○ | ○ |

## Order of building

Each step lists what it waits for. Agents work in worktrees. The lead merges in this order to avoid clashes in shared files (`tissue_arm.rs`, `arm_volume`, `coupled.rs`).

1. **P18, the volume-surface moment discrepancy.** Done (P18, P22): the moment is explained, but the volume curl fails at the triceps medial head's insertion (P22). The atlas stays the default.
1a. **Tissue round 13, anchorage on the default path** (2026-11-18, `reports/tissue-round13-anchorage.md`): done.
    - **Committed:** the long head of biceps is bound by its tendon of origin only, on both paths; the lateral head of triceps is bound above the radial groove; brachioradialis is bound on the base of the styloid. The 2 kg curl was re-recorded: MET, stray 1.56°, 4,942 iterations.
    - **Built as a toggle:** binding by footprint area (`TISSUE_BIND=area`). It makes the atlas and volume paths agree, and lifts P21's long head of triceps to 0.873. *Tried as the default in tissue round 14 and not adopted:* the curl with it peaked at 107.0° and ended 8.5° short, and ECRL pulled 0.15 of its line muscle (0.44–0.48 with the vertex rule).
    - **Still open:**
      - the medial head of triceps is bound above the groove; a band below it failed, its upper part overlapping the short head of biceps;
      - the biceps tendon is bound in the groove where it should slide;
      - missing attachments: the lacertus fibrosus (needs a forearm fascia), the septa, the capsule ties, and the distal brachialis and medial-head origins.
1b. **Tissue round 14, the default model corrected** (2026-11-18, `reports/tissue-round14-defaults.md`): done.
    - **Committed:** the line model's elbow muscles at their measured shares of the elbow set (`holzbaur2007vol`, young adults; biceps ×0.7426, brachialis ×1.6697, brachioradialis ×0.7102, pronator teres ×1.9734; peak forces through PCSA). Variant `vidt-men` holds `vidt2012`'s older men. P21's controller reckoning (`stretch_from_present_pose`) is the default: the atlas 2 kg curl passes (stray 0.040°). The wrist flexion-peak check is restored against `delp1996`'s 40° of flexion, failing openly.
    - **Built, not the default:** the tissue bodies scaled to the same sizes (`tissue/size.rs`; variant `sizes-tissue`). The 2 kg curl on them stalled (peak 81.5° binding by area, 102.4° with the vertex rule): the grown brachialis and pronator teres crowd the front of the elbow with no fascia or fat to make room. Binding by area: not adopted (above).
    - **Re-measured:** the 2 kg curl on the defaults, MET (110.3°, 0.20° off, stray 1.51°).
    - **Next:** the structures that let the anterior compartment make room (the sliding fascia sleeve, filler; steps 2–3), then the tissue at measured sizes again; the weight-curl lab's 9 kg limit and the biceps twitch's share (owner).
2a. **Volume round 2** (2026-11-18, `reports/volume-round2.md`): done in the volume's rules.
    - **Built:** the medial head's own deep insertion (3.68 cm², 7.5–13.8 mm from the olecranon tip); the common tendon as one label, carried by the long head, with the lateral head tied to it; the olecranon fossa's fat pad as a rigid obstacle carried by the humerus; growth by measured share (elbow set at Holzbaur's shares, the same as S1's; the forearm muscles up to their share); the box widened so that no muscle is cut.
    - **The volume curl still fails** (see the findings below). The atlas stays the default.
2. **Tissue round V1 on the volume surfaces:** the sliding fascia sleeve; the aponeurosis membrane; the triceps shared sheets; the common tendon as one label; the articularis capsule ties; the filler minimum round neurovascular bundles; fascia and skin as membranes. Waits for P18.
3. **Filler, fat and fat pads as simulated solids** (r14f, r14i). Waits for V1.
4. **Skin and subcutaneous fat**, stage S1 (r14h), with an IPC barrier for impacts and outside contact. Waits for step 3.
5. **3-D forearm muscles,** from volume labels to simulated bodies, in groups: the superficial flexors, the deep flexors, the extensors, then supinator and pronator quadratus. Waits for V1. The interosseous membrane follows R18d. Until then these muscles act as line muscles beside the bodies (tissue round 15, `reports/tissue-round15-line-muscles.md`): their pull reaches the bones (up to 1.2 N·m at the elbow, 0.3–0.4 N·m pronating in the 2 kg curl), but they exert no tissue contact. Each group leaves the line set by itself once it has bodies (`tissue_arm::forearm_line_muscles` skips any muscle with a body).
6. **Tendon sheaths, retinacula and bursae** as sliding interfaces and pulleys (r14e, R18g). Waits for step 5.
7. **Wrist and carpus:** carpal bodies, the DRUJ/TFCC and the carpal ligaments (R18d). Waits for step 5. This addresses the wrist-strength failure.
   - **Stage 1 done** (carpus round 1, 2026-11-18, `reports/carpus-round1.md`):
     - the CC BY 4.0 Andreassen 2026 data are committed (`models/ct/andreassen2026/`);
     - the atlas carpus is re-seated on its radius, with every joint space inside the CT range;
     - the proximal row is a driven body in the line model and the default; the hand keeps its measured centre, so the paths are unchanged.
   - **Decisions open:** whether to move the hand 5.2 mm to its seated place, and the series form of the joints, which needs the wrist wraps re-derived.
   - **Stage 2** (the eight bones with ligaments and cartilage contact, validated on T-C1 to T-C11) is planned in that report's section 4. It waits for the Brown database (T-C10; triquetrum, hamate and pisiform) and the `marques2021` meshes.
8. **Shoulder girdle:** moving scapula and clavicle, GH capsule, ligaments, labrum and cartilage, AC/SC (R18c); then 3-D shoulder muscles. Waits for steps 2 and 5. Round 1 (2026-11-18, `reports/shoulder-round1-girdle.md`) built the kinematic girdle, the arch and six capsule lines in the line-muscle arm, behind `Girdle::Rhythm`; with it supraspinatus stays in range (0.47 to 1.47). Round 2 (2026-11-18, `reports/shoulder-round2.md`) added the scapula's own ten muscle lines (abduction 0.54 of Holzbaur's men, 1.03 of Hughes 1999's men on average in every direction), found the rest-posture gap to be a frame definition (Ludewig and Kolz build the scapula on the AC joint or glenoid centre; the ISB frame on the acromial angle reads 15° less protraction), reconciled the capsule with Moore 2010 and Nourissat 2024, and freed the front of the deltoid (one of Ackland's three wrong signs). The default stays fixed: adduction 1.43, two Ackland signs, the capsule's sheet factor and the rest fit remain. Next: split infraspinatus and subscapularis into Ackland's parts; the adduction excess; a scapulothoracic surface; the labrum and cartilage in 3-D; then the default.
9. **Hand:** first the minimum needed for grip, then the intrinsic muscles, finger joints, extensor hood and pulleys (R18e). Waits for step 7.
10. **Nerves and vessels:** first as passive tethered bodies in the filler, then pressure loads and the mass of blood (R18a, R18b). Waits for step 3. The vessel geometry is ready: 15 repaired BodyParts3D vessels with centrelines and a junction table in `models/atlas/bodyparts3d/vessels_interim/` (`reports/vessels-geometry-interim.md`, section 6 lists what this step needs: a reader, a finer grid or centreline labelling, claim rules for vessel overlaps, the channel along the centrelines).
11. **Bone as a tissue,** where R18f shows elastic bone changes results; entheses at the attachments. Independent of the other steps. Bone round 2 (2026-11-19, `reports/bone-round2.md`) measured the forearm walls on CT (ulna 2.94, radius 2.92 mm; 2.1–3.8 across nine donors), prints the soft–central–stiff range and the hand error beside every tissue run and records it with the run, and found that the forearm joined by its pivots twists 1.5–2.3 times as much as the parallel tubes the budget assumes. Next: the frame in the budget once pronation is held by its muscles (section 4.3 there); the humerus's wall (owner); then the elastic bone.

**Runs alongside:**
- the solver round on halved-move searches;
- the re-timing of the P3/P11/P16 figures;
- the stress viewer republished from the new recording;
- the elbow follow-ups: joint rounds 5, 6 and 7 done (`reports/joint-round5-seating.md`, `reports/joint-round6.md`, `reports/joint-round7.md`). Joint round 7 measured the notch on MULTIS CT and MRI (`tools/research/jr7/`): bony area 11.0–12.4 r0² against the model's 8.9 r0², short on the lateral side (1.0–1.35 r0 against 0.67 r0); widening the notch alone moved no test into its band and was not adopted. T6 now reads the film's 162 kPa threshold and still fails 6 of 12. Next, the owner's decisions (report section 7): a lateral refit of the trochlea before the notch, a regional cartilage layer, and a source for the olecranon cap that 3 mm MRI cannot resolve.

**For each step,** a book agent writes the chapter, labs and proofs once the model's behaviour is settled. Chapters follow the existing parts: `book/src/tissue`, `joints`, `interfaces`, `arm`.

## Findings that change the build plan

From research round R18 (2026-11-18). Each is a proposal from its report; none is built.

- **R18d:** the failing wrist-strength test is traced to one-sided tendon wraps: with the wrist extended, the radial extensors bowstring and their moment arms grow 1.46–1.57 times, where measured moment arms stay nearly constant. A two-sided retinaculum wrap is proposed (the flexion checks re-baselined with it); the hand stays rigid. *Approved 2026-11-18; done in the line-model round wrist-hand: extension +0.3 SD; the test still fails on ulnar deviation (+3.8 SD), hidden before. Line-model round 2 (wrist) researched FCU and ECU: at their measured anatomy FCU and ECU give 9.4 N·m, on the measured mean; the excess is the finger muscles under the comparison's full-activation rule and the atlas's large FCU. Owner decisions: an FCU volume override, a co-activation rule.*
- **R18f:** the ulna and radius bodies share one centre of mass 1.6 mm from the pronation axis, while the bones' own centroids are 54 mm apart, so each needs its own mass properties. Rigid bones are justified for joint and muscle results; a post-processor for beam strain in each long bone (and a bending error budget on hand position) is proposed. *Separate mass properties approved and done (line-model round wrist-hand); the soft tissue divided by the anatomy (line-model round 2, wrist: radius 0.308 of the segment, centres 72.6 mm apart). The beam post-processor and the error budget are done (bone round 1, `reports/bone-round1-strain.md`): in the 2 kg curl the peaks are 530 and 1050 microstrain and the hand error is 2.4–4.4 mm. The optional elastic bone (modes on a floating frame, toggle `BONE_ELASTIC`) is planned in that report's section 7. It waits for the forearm's interosseous membrane and DRUJ. Bone round 2 (2026-11-19, `reports/bone-round2.md`): the judged 2.5 mm forearm wall replaced by the CT-measured walls (ulna 2.94, radius 2.92 mm, with their profiles); the range and the hand error printed and recorded beside every tissue run; the forearm's twist as parallel tubes is not an upper bound (the joined frame twists 1.5–2.3 times as much); R18f's script reproducible again.*
- **R18e:** stage H1, one lumped grasp joint per hand closed by FDS, FDP and FPL and opened by the extensors, with a handle contact, so that a held weight loads the finger flexors and through them the wrist and elbow. *Approved; built in the line-model round wrist-hand as a toggle; the default since grasp round 2 (`reports/grasp-round2-default.md`; the controller that tracks every coordinate now counts the handle). Known gaps for H2, after the carpus: FDP:FDS 0.98 against 1.6, FPL not in the grasp, tenodesis abrupt.*
- **R18c:** the atlas girdle pose is not the measured resting posture (about 24° more retracted than the measured resting angles), so the kinematic girdle should start from a re-posed scapula; an acromion and coracoid surface for the subacromial arch is proposed for the muscle lines. *Approved 2026-11-18; built in shoulder round 1 behind `Girdle::Rhythm`. The measured angles cannot all be met with the scapula on the atlas ribs; the adopted rest is within 1.3 SD. Default on or off is the owner's decision.*
- **R18g:** there is no synovial sheath at the elbow (distal biceps and triceps have paratenon only); sheaths need interface laws chosen per pair of surfaces, and Coulomb friction on a tied interface is the one new law, needed later. *The line model's capstan option added (off, static; line-model round wrist-hand), and wired into the model's evaluation (off; line-model round 2, wrist). A friction-aware controller is the next step before it can be on by default.*
- **R18b and R18a:** arterial vessels as rods that go slack and buckle (a calibrated GOH law with contact) and veins as compressible channels in the filler; nerves as sliding lines through tied rings, coupled one way (they read the tissue's motion and push nothing back; their force is under 3 % of the gravity moment). *Owner decision pending.*
- **P22:** the 2 kg curl on the volume's surfaces fails at 98.6°. The cause is the triceps medial head's distal end: the volume's overlap rule cut its olecranon insertion (0.47 against 6.77 cm²), and it is pressed into the humerus at the olecranon fossa. The biceps–brachialis contact is not the cause. Tissue round V1 (step 2) should therefore start with the triceps insertion fix in the volume's rules: the medial head keeps its insertion and its deep fibres into the capsule, and the common tendon becomes one label. Then one curl on the rebuilt surfaces. On both surface sets, the atlas's elbow flexors are out of measured proportion: biceps +3.9 SD and brachialis −3.3 SD as shares of the elbow set (`holzbaur2007vol`). Scaling them to measured shares needs a choice of reference subject. *Decided 2026-11-18 (young adults, `holzbaur2007vol`; older men as a variant); done in tissue round 14 for the line model; the tissue bodies stay at the atlas sizes until the curl holds with them.* `surfaces=atlas` stays the default.
- **Volume round 2** (`reports/volume-round2.md`): P22's triceps failure is gone. The medial head is no longer pressed into the humerus at the fossa, and with the elbow set as drawn the volume curl reaches 110°.
  - The curl still does not complete. With the elbow flexors at Holzbaur's shares it fails from about 70°: the biceps presses up to 7.2 mm into the brachialis, which was grown into the biceps' deep half without its aponeurosis and fibre field. With the set as drawn it fails in the hold at 110°: the triceps heads press into each other by up to 4.5 mm, and there are no shared sheets on the volume.
  - Next, on the volume: the brachialis aponeurosis on the moved interface, then `triceps_sheets`, one curl after each. Lane S1's atlas resize should be checked for the same biceps–brachialis behaviour. `surfaces=atlas` stays the default.
- **R18h:** a curvature ramp to continue the trochlea's profile beyond its crests; a 0.3 mm cap on the constructed notch incongruity beyond its sector edges (`eckstein1993`); the valgus failure retargeted from the posterior bundle to joint seating; Solitro's rig modelled as a closed chain. *Approved 2026-11-18; built in joint round 5. Cut-joint slope still fails; atlas large-strain law built in joint round 6.*

## Rules carried by every round

- Values come from research. Where research is silent, a value is derived from simulation plus known values and labelled as derived.
- Anchorage and sliding regions must match the anatomy.
- New techniques are toggles until they are proven.
- Research scripts are reproducible, in `tools/research/<round>/`.
- GPL-licensed tools may be used offline; only their outputs are committed. Prefer Apache-compatible tools.
- Licence rules for sources are in `docs/plans/accurate-arm-baseline/data-requests.md` and the memory notes.

## Owner decisions, 2026-11-18

- **Anatomy is not optional.** Every real part ends on by default once it is validated. A simplified form, such as the carpus as two rows moving by measured kinematics, is a stepping stone to the accurate simulation (the carpus with individual bones, ligaments and contact), never the end point.
- **Validation against imaging.** The whole arm is eventually to be cross-checked against measured CT, MRI, X-ray and 4-D CT data: bone and muscle shapes, volumes, lengths, cross-sections, and joint and carpal kinematics. Started with R19a (carpal 4-D CT) and P22 (muscle geometry of the atlas and volume surfaces against MRI and cadaver measurements). Bone round 2 (2026-11-19) measured the humerus, ulna and radius on the MULTIS CT: cortical walls, section areas and lengths; the atlas forearm bones are 17–22 % smaller in section than the nine donors' at mid-length, at about their mean length. The open datasets are listed in data-requests.md section 3.
- **Our own meshes.** BodyParts3D is used and committed for now (CC BY 4.0, attributed). Eventually the project segments open imaging data itself (e.g. OpenArm 2.0, MULTIS, Wang 2026) with a reproducible pipeline, and replaces the BodyParts3D-derived meshes with original ones. Until then, repaired BodyParts3D vessels serve as interim geometry (done 2026-11-18, lane G: `tools/meshes/repair_bp3d_vessels.py`; four size questions for the owner in its report, section 7).
- **Default surfaces:** the switch from the atlas to the volume surfaces is to be decided on evidence: P22 compares both against measurements and makes the curl complete on the volume surfaces. **P22 result (2026-11-18): not yet.** The volume curl fails at 98.6° at the triceps medial head's insertion, which the volume's rules cut; against measurements the two sets are about equal, and both carry the atlas's elbow-flexor proportions (`reports/p22-volume-curl-and-muscle-geometry.md`).
