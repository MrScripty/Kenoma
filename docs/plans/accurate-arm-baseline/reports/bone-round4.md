# Bone round 4 (lane B): the joined forearm frame in the bone strains, three grip sources registered, the bone-bending chapter

Written on 2026-11-27 on branch `worktree-agent-ad3dc8ee9441abe5f`, base `feature/accurate-arm-baseline` at `300a4d70` (joint round 14 merged). It follows `round-bone3-grasp4-labs.md` (bone round 3), `bone-round2.md` and `r18f-bone-tissue.md`. Tissue round 18 and joint round 15 ran at the same time in other files.

**Labels.** *Computed here* is this round's arithmetic, in the Rust tests named. **(judgement)** marks a choice no source makes.

## Summary

| Item | Outcome |
|---|---|
| 1. The joined frame's bending in the bone strains | **Built, the default** wherever the frame is (`ForearmTorsion::Frame`). Each forearm bone's strain takes what the frame puts in it: its own torsion, and the bending, stretch and shear with which the pivots and the membrane make the two bones share the torque. These replace the parallel tubes' torque shares. The shared bending, the section loads, the humerus and the hand error are unchanged. A closed-form test checks it: two tubes joined at both ends bend as guided cantilevers. **On the committed recording the peak axial strains move by at most 0.6 µε** (ulna −856.2 → −856.3, radius −793.9 → −793.6 µε, central). **The torsional shear moves from the ulna to the radius** (ulna 459 → 75, radius 491 → 809 µε, central). |
| 2. `cole1988`, `johansson1992a`, `johansson1992b` | **Registered** in `reference/sources/grip-control.toml`, checked against Crossref. Each is `read = "abstract"`: the PubMed abstracts were read again whole on 2026-11-27, and the two Johansson abstracts are cut off at 400 words. `arm/grasp.md` now links `cole1988`. |
| 3. The bone-bending chapter | **The "upper bound" wording was already gone.** The cleanup pass (38e1a956) had replaced it. The frame bullet still opened "The ulna and radius are two tubes twisting side by side", which no longer describes the model. It is rewritten for this round, with the frame's ratios re-measured on the model's ulna (1.5–2.2 times central, 0.70 rigid). **The lab's quotes were re-measured and changed with their test:** forearm **772 µε** (767 in the chapter; 771.6 as tubes, 771.7 with the frame), hand 8.6 mm, forearm turn 1.42°, soft 1083 µε, stiff 613 µε, the arm's own weight 11.8 mm. The curls' paragraph was re-measured too (section 4). |

## 1. What changed in the code

| File | Change |
|---|---|
| `crates/biomech/src/bone/beam.rs` | `joined_station_strain`: the strains at a station with each member's own load from a frame in place of its torque share. The member's axial strain gains `N/(E A)`, its strain gradient gains its own bending over its own second moments, its torsion is its own, and its shear force is its share plus its own. The tubes' `station_strain` uses the same code and does the same arithmetic as before. The test helper `cylinder` is shared with `frame`'s tests. |
| `crates/biomech/src/bone/frame.rs` | `ForearmFrame::respond` gives `FrameResponse { turns, loads }`: every node's turn, and what each bone carries at each node. The loads are the elements' end forces `K u`, which are exact for beam elements loaded only at their nodes, given in the segment's frame and about the node, in `SectionLoad`'s sign convention. `turns` calls `respond`. The frame keeps its nodes and the segment's axes. New test `two_tubes_joined_at_both_ends_bend_as_guided_beams`. |
| `crates/biomech/src/bone/loads.rs` | `BoneSegment::strain_as_joined`: recomputes a state's strains with the members' own loads. |
| `crates/biomech/src/bone/mod.rs` | Module notes. |
| `crates/biomech_arm/src/bone_strain.rs` | `ArmBones::frame_response` (was the private `frame_twist`) returns `FrameAnswer { twist, own }`; `analyse` puts `own` into the forearm's strains and then re-deflects with `twist`. Also the docs of `ForearmTorsion` and `BoneAssumptions::forearm_torsion`, the report's heading ("bone rounds 1-4") and the recorded method text. |
| `crates/biomech_arm/tests/bone_strain.rs` | `the_hand_turns_with_the_radius…` now checks that only the members' strains differ from the tubes'. The section loads, the shared bending and twist rate, and the humerus are equal. New test `the_joined_frame_bends_the_forearm_bones`; the line curl's states are factored into `line_curl_states`. |
| `crates/biomech_labs/src/labs/arm/bone_bending.rs` | The summary says the frame also sets how the two forearm bones share the twist. |
| `crates/biomech_labs/tests/arm_catchup.rs` | `bone_bending_reproduces_the_worked_example` re-quoted, with the old values in its comment. |

## 2. The frame's bending in the strains (item 1)

### 2.1 What is computed

- **The torque path.** As in bone round 3, at each station the torque about the forearm's axis is split by what carries the loads beyond the cut: loads on the ulna, loads on the radius, and loads on the links beyond (the hand, carried by the radius). Each increment is a moment on its bone's node. The frame then answers with every node's turn, which gives the hand's twist as before, and with each bone's internal loads at each node.
- **Each bone's strain.** At a station the section load is split as before, except its torque. Its bending, axial force and shear force are shared by the bones' stiffness, so the two bones bend with one curvature. In place of the torque's share by torsion constant (`T J_i / Σ J`), each bone takes the frame's load in it:
  - its torsion;
  - a bending moment about its own centre, with its own second moments;
  - an axial force over its own cortical area;
  - a transverse force added to its share of the shear force.
- **Why this is consistent.** The frame's loads across a cut add up to the torque alone, with no net force or bending, wherever no spring crosses the cut. So the shared bending, and the hand error integrated from it, stay as they were. Where a membrane rod crosses a cut, the membrane carries part of the load and the two bones' loads do not add up to the torque. That is the membrane acting as a load path.
- **Where the cut lies.** At a node the cut lies just beyond it, so that the node's own loads count on the proximal side, as the section loads count a station's own loads. At a bone's last node the cut lies just before it.

### 2.2 Closed-form check (`two_tubes_joined_at_both_ends_bend_as_guided_beams`)

The test builds two round tubes from meshes, 24 mm apart (r 6 mm, wall 2 mm, length 250 mm, 41 stations), clamps them at their first station and joins them rigidly at their last (`Joining::RigidEnds`), and puts 2 N·m on one end. The whole public path runs: `SegmentGeometry::new`, `ForearmFrame::new`, `respond`, `joined_station_strain`. The closed form is the guided cantilever:

- the ends turn by φ = T / (2 GJ/L + 24 EI a²/L³);
- each tube carries GJ φ / L in torsion and 12 EI a φ / L³ in shear;
- each tube's bending moment runs straight from 6 EI a φ / L² at the root to minus that at the end, through zero half-way;
- the root strain is 6 a φ r / L²;
- the shear strain is the torsion's plus the shear force's 2 V / (G A_c).

Everything agrees within 2 × 10⁻⁴, the turn included; the stray components and the mid-span moment are under 10⁻⁶ of the scale. The same section as parallel tubes has no bending strain and half the torque in each tube.

### 2.3 On the model's forearm (`the_joined_frame_bends_the_forearm_bones`; computed here)

**The frame carries the torque and nothing else.** In the 2 kg hold at 30°, 90° and 130° (the weight alone), with the membrane slack, the two bones' loads at every shaft station (25–75 %) add up to the section's torque within 6 × 10⁻¹⁰ of it. The ulna carries less than 10⁻¹⁰ N·m in torsion. The radius carries all of it: 0.237, 0.375 and 0.333 N·m at its largest. The frame's bending is under 10⁻⁹ N·m in both bones, against the section's 2.9–4.3 N·m.

**Why there is no bending.** The model holds pronation at its joint, at the radial head. Held there, the radius turns about the line from the radial head to the ulnar head, which is the anatomical pronation axis. The pivots then need no sideways force to share the torque: the radius carries it alone, in torsion, down to the hold. Only the membrane's two rods, which the radius's turn stretches, pull sideways and bend the bones a little.

**The committed recording and the line curl.** Each bone's peak shaft strain, signed, with the tubes and with the frame:

| Run, set | Ulna, tubes (µε) | Ulna, frame | Radius, tubes | Radius, frame | Shear, ulna, tubes / frame (µε) | Shear, radius, tubes / frame |
|---|---|---|---|---|---|---|
| tissue curl, soft | −1214.8 (0.35 s) | −1214.6 | −1116.1 (0.35 s) | −1115.7 | 492 / 94 | 542 / 889 |
| tissue curl, central | −856.2 (0.35 s) | **−856.3** | −793.9 (0.35 s) | **−793.6** | 459 / **75** | 491 / **809** |
| tissue curl, stiff | −677.3 (0.35 s) | −677.3 | −629.5 (0.35 s) | −629.4 | 280 / 36 | 360 / 555 |
| line curl, soft | −1109.4 (0.62 s) | −1109.2 | −1036.5 (0.60 s) | −1035.9 | 388 / 88 | 422 / 655 |
| line curl, central | −783.3 (0.62 s) | −783.5 | −736.8 (0.60 s) | −736.4 | 357 / 70 | 379 / 602 |
| line curl, stiff | −620.1 (0.62 s) | −620.2 | −583.9 (0.60 s) | −583.8 | 214 / 34 | 269 / 416 |

- **Axial strain.** It moves by 0.0–0.6 µε at the peaks, under 0.06 %. The forearm's peak stays in the ulna at the same time. The test pins the change under 1 µε (a regression window on the model's own values).
- **Shear.** The ulna's peak shear falls to 15–21 % of the tubes' and the radius's rises 1.5–1.7 times, because the radius now carries the torque alone. The radius's peak shear (809 µε, central) is now about the size of its peak axial strain; the principal strain, which combines them, was not tabulated. No chapter quotes shear.
- **The hand error** is unchanged by this round (the shared bending is the tubes'; the twist was already the frame's). The curls' numbers differ from bone round 3's because joint round 14 changed the ulna. The ulna is now the model's corrected bone (tissue curl, central, as tubes: −856 µε, where bone round 3 had −866).

**Reading.** The tubes overstated the ulna's torsional shear about sixfold and understated the radius's. Where pronation is held decides the answer (bone round 2 §4.3). Two other holds would load the bones differently:

- a distal hold (pronator quadratus) would hand the torque to the ulna at the wrist;
- the pronators as line muscles, pulling along the radius, would spread it along the bone.

Either could bend the bones where the radial-head hold does not. Not built: pronation is held in every run (section 5).

### 2.4 The bone-bending lab

The lab holds 2 kg at 90° with the weight alone. Its forearm strain is **771.7 µε** with the frame and 771.6 µε as tubes (joint round 14's figure), so the quote becomes 772 µε. The other changes from the chapter's numbers come from joint round 14's ulna, not from this round:

- the hand moves 8.553 mm (quoted 8.5, now 8.6);
- the forearm turns 1.419° (1.41, now 1.42);
- the soft set's forearm strain is 1083.3 µε (1077) and the stiff set's 612.7 µε (609);
- with the arm's own weight the hand moves 11.753 mm (11.7, now 11.8).

The humerus's 694, 1092 and 530 µε and 0.86° are unchanged.

## 3. Sources registered (item 2)

All three were checked against Crossref on 2026-11-27: title, authors, journal, volume, issue and pages match. For the two Johansson parts Crossref has the main title only, and the part titles ("I. Changes in load force amplitude", "II. Changes in load force rate") are PubMed's. Each PubMed abstract (3193168, 1601096, 1601097) was read in full on 2026-11-27, and the entries' notes say what each gives. `read = "abstract"` for all three: no full text was read, and PubMed truncates the Johansson abstracts at 400 words. All three are publisher's copyright (`licence_class = "closed"`). The ids were already cited in `grip.rs` and `tools/research/`; `arm/grasp.md` now links `cole1988` where it gives the 150 ms rise.

## 4. The bone-bending chapter (item 3)

- **The "upper bound".** Bone round 2 asked for line 85's "so the forearm's twist here is an upper bound" to go. The cleanup pass (38e1a956) replaced it with "two tubes side by side would make the forearm's twist too small"; no "upper bound" is left in the book. The bullet still opened with "The ulna and radius are two tubes twisting side by side". It now opens: "Two tubes twisting side by side, each taking a share of the torque, do not give the most the forearm can twist; they give too little."
- **Re-measured ratios.** `the_forearm_twists_as_a_joined_frame` on the model's ulna gives, central:
  - held proximally 1.54× and distally 2.24× the tubes' twist (were 1.54 and 2.33);
  - rigid ends 0.70× (was 0.71);
  - 1.47–2.50 over the three sets.

  The chapter now says 1.5 to 2.2 times (1.5 to 2.5 over the range) and 0.70; the task's 1.5–2.3 was bone round 2's figure on the atlas ulna. Held at the joint the frame is still 1.61× the tubes (central). The bullet now also says that the strains come from the frame, that the radius carries the torque alone so the axial strains change by under 1 µε while the shear moves to the radius, and that where the turn is really held is not modelled.
- **The lab's numbers.** Section 2.4, with `bone_bending_reproduces_the_worked_example` re-quoted.
- **The 2 kg curls** (not tested by a lab; `the_recorded_tissue_curl`, `the_line_model_curl`):
  - tissue curl: humerus 558 → **576 µε**, forearm 866 → **856 µε** (in the ulna), hand at most 4.1 → **4.0 mm**, range 2.8–6.4 → **2.7–6.2 mm**;
  - line curl: 640 → **662** and 809 → **784 µε**, hand 5.1 mm (5.149) unchanged.

  These changes came with joint round 14's ulna and the recording as committed, not with this round. If tissue round 18 re-records the curl, they move again.
- **The summary's** 8.5 mm is now 8.6 mm.

## 5. For the owner

1. **Where pronation is held.** With the hold at the radial head the frame's bending is nil and only the shear moves. A distal hold, or the pronators as line muscles once pronation is free, would make the frame bend the bones. That is the one remaining step of bone round 2's §4.3 plan before the elastic bone.
2. **The hand's displacement by the frame's own deformation.** The hand follows the frame's twist about the segment's reference line. It does not yet follow the radius's sideways translation in the frame. With the radial-head hold that translation is the rigid turn about the pronation axis, which the twist already describes to first order. Worth checking if the hold moves.
3. **The committed recording's header** carries the budget written when it was recorded (tissue round 16), with the old method text. The next tissue curl re-recording will write this round's.

## 6. Checks

- **Workspace** (measure profile, `--no-fail-fast`): 1,312 passed, 21 failed. These are joint round 14's 22 less `bone_bending_reproduces_the_worked_example`, which now passes. None is in a file this round changed:
  - the wrist-strength tests (3);
  - `fibre_lengths_stay_within_reach…`, `shoulder_fibre_lengths…`, `a_muscle_held_at_both_ends…` and `every_path_is_in_the_chapter_tables…`;
  - `no_stature_puts…`;
  - the labs `held_tendons`, `grasp`, `beside_the_bodies`, `joint_levers` (4) and `fit_to_person` (3);
  - `the_laboratory_reproduces_the_chapter` (`interfaces_remesh`);
  - the real elbow (2).
- **`bone_strain.rs`:** 12 of 12 pass. The bone unit tests (`biomech`, `bone::`): 13 of 13.
- **Clippy** (`biomech`, `biomech_arm`, `biomech_labs`, all targets): clean.
- **`arm_builder --check`:** passed. `--volume` was not run; nothing it builds changed.
- **`python3 tools/book/sources.py check`:** 2042 sources ok.
- **`./book/build.sh`:** built, with only the existing `<id>` warnings in `appendix/sources.md`.
- **`node tools/labcheck/labcheck.mjs`:** 109 laboratories, 0 failed.
- **Proofs:** not touched.

## New sources

| Id | Citation | DOI | Licence | Read | Used for |
|---|---|---|---|---|---|
| `cole1988` | Cole KJ, Abbs JH (1988). Grip force adjustments evoked by load force perturbations of a grasped object. J Neurophysiol 60(4):1513–1522 | 10.1152/jn.1988.60.4.1513 | closed (APS) | abstract (PubMed, whole) | the slip reflex's 150 ms rise (`grip::REFLEX_RISE`) |
| `johansson1992a` | Johansson RS, Riso R, Häger C, Bäckström L (1992). Somatosensory control of precision grip during unpredictable pulling loads. I. Changes in load force amplitude. Exp Brain Res 89(1):181–191 | 10.1007/BF00229015 | closed (Springer) | abstract (PubMed, truncated at 400 words) | the reflex's step: the catch-up matches the load |
| `johansson1992b` | Johansson RS, Häger C, Riso R (1992). Somatosensory control of precision grip during unpredictable pulling loads. II. Changes in load force rate. Exp Brain Res 89(1):192–203 | 10.1007/BF00229016 | closed (Springer) | abstract (PubMed, truncated at 400 words) | the ramp-latency fit (recorded, not built) |

Registered ids used: `lamas2023`, `carrillo2020`, `shiode2024`, `multis-simtk`.
