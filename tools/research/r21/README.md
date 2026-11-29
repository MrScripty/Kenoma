# Research round R21: reproducible "computed here" results

Every number that the R21 reports (`docs/plans/accurate-arm-baseline/reports/r21*.md`) mark
"computed here" comes from one of the scripts below. Each prints its computed values beside the
values the report printed (`ok` or `MISMATCH`), ends with a count and exits with status 1 if
anything differs. They use `arith.py` from `tools/research/r14/`, shared rather than copied.
Conventions as in `tools/research/r14/README.md`.

**How to run.** From the repository root, with the system Python and the standard library only.
Each script runs in under a second.

## R21a: the serratus anterior's fibres (`reports/r21a-serratus-fibres.md`)

    python3 -I tools/research/r21/r21a_serratus_fibres.py   # a few seconds; 76 of 76 values match

- **Inputs.**
  - `models/arm/arm.json`, sha256 `f07719f7d05dba9fc0adfad0f2e09defa787d092f5c624d5a64e33b68dcc2be6`.
  - `local/research-data/delft-shoulder-4tu/Leiden.zip` (sha256
    `7fe845849ba58b35dbcd947b0a4c087d7d5126c2855deacdb32813346f3bc292`) and `VU.zip` (sha256
    `1aa082899316c78e353b3c8bb867f648196e567d054db997fa81d6ad66d31810`). Both are from
    4TU.ResearchData doi:10.4121/61a954ad-43ff-4736-996f-b2dc23683d8f.v1 (CC0 on the record; see
    R21a section 5). They are fetched from
    `https://data.4tu.nl/file/61a954ad-43ff-4736-996f-b2dc23683d8f/<uuid>` (Leiden
    db451a53-f62f-4f7c-93b4-13964e3ac8ab, VU 4b580b88-a0f7-4cb7-8fe7-a03240c5d2aa) and read in
    memory.
  - Klein Breteler (1996) Table C2 (serratus rows) and Table 2 (humerus rotation), typed in from the
    scanned report in Leiden.zip.
  - Optional: a local staging copy of das3.osim (sha256
    `65371c112f5a2f77aeac51cea1042f33a6ceb11b81255fb8347e5041429e1a17`). Section 5 is skipped if
    it is absent.
- **What it computes.**
  - The model's path-length cap on the serratus fibres, and its fibre lengths over the path ranges,
    with the rigid-tendon geometry of `biomech::muscle::unit`.
  - Table C2 against the Delft parameter file's fibre lengths, and the grouped lower, middle and
    upper values.
  - The lower parts' straight lengths, and their lengths wrapped round the parameter file's thorax
    ellipsoid (by a relaxed taut string).
  - The VU cadavers' element lengths, anthropometry and serratus masses.
  - DAS3 against the parameter file.
  - The proposed fibres' operating ranges, and the path the lower part needs.

## R21b: the rotator cuff footprints (`reports/r21b-cuff-meshes.md`)

    python3 -I tools/research/r21/r21b_cuff_footprints.py   # a few seconds; 53 of 53 values match

- **Inputs.**
  - `local/research-data/vanbeesel2025/MeshFiles.zip` (sha256
    `1a48a1aa181694b2c42f85549c0e3323da867d3793fee3273a63215551cfc8b7`) and `DataAndCode.zip`
    (sha256 `4456495073a8a19485e8e09857b04f1553a34d78725a17c3067afda887467d32`). They are from Zenodo
    record 14063538 (CC BY 4.0), URL `https://zenodo.org/api/records/14063538/files/<name>/content`,
    and are read in memory, never extracted.
  - `models/arm/arm.json` (sha256 as above).
- **What it computes.**
  - The human's (specimen 36) scapular origin areas against `Muscle_data.xlsx`.
  - Each humeral patch's topology, area, principal length and width, extent along the humerus's
    long axis, and distance to its humerus copy.
  - z-scores against `dugas2002` and `gabardo2024`.
  - The spacing of equal-area band centres for infraspinatus (2 bands) and subscapularis (3 bands),
    against the model's part insertions.

## R21c: the grip's floor and slip reflex (`reports/r21c-grip-details.md`)

    python3 -I tools/research/r21/r21c_grip_details.py   # 25 of 25 values match the report

- **Inputs.** Model values are typed in from `crates/biomech_arm/src/grasp/grip.rs`
  (`GripLaw::default`: S 1.67, floor 0.5, latency 0.070 s, rise 0.050 s; handle friction 0.45,
  wrap 1.22) and from `reports/grasp-round3-grip-control.md` (least wanted squeeze 17.2 N; V7's
  margin 0.76 and step ×2.00). Published numbers are typed in beside their source id and read depth:
  `hiramatsu2015` (full, CC BY 4.0, Results), `willemet2025` (full, CC BY 4.0), `johansson1987`,
  `johansson1992b`, `cole1988`, `macefield2003` (abstracts), `white2015` (gain 0.85, heaviest mass
  0.733 kg, as in grasp round 3). Nothing is downloaded.
- **What it computes.** The floor against the slip need; Hiramatsu's ratios, relative margins and
  the zero-mass extrapolation of the absolute margin (a straight line through 6 and 200 g, our
  choice); the reflex's latency against the sources; the minimum-jerk fraction of the rise at
  which V7's margin regains 1 under a constant load (bisection) and the recovery time for rises of
  50–200 ms; White's extrapolation factors.

## R21d: the elbow's radial share (`reports/r21d-radial-share.md`)

    python3 -I tools/research/r21/r21d_radial_share.py   # 46 of 46 values match the report

- **Inputs.** Committed model files, checked by sha256 (the script stops if either differs):

  | File | sha256 |
  |---|---|
  | `models/arm/elbow-seated.json` | `4f9048b8dd339424770a5b79d65e549b2b9dcdcecb46074678cc912b18187cfd` |
  | `models/arm/arm.json` | `f07719f7d05dba9fc0adfad0f2e09defa787d092f5c624d5a64e33b68dcc2be6` |

  Both are builder outputs: if `arm_builder` is rerun, the offsets move with them. Published
  numbers (shares, SEs, Asik's Table 1 native-head forces) are typed in beside their source id and
  read depth; `asik2022` is CC BY-NC, so only numbers are taken.
- **What it computes.** T4's load line (`real_elbow_round3.rs::axial_loads`: through
  `humeroulnar.axis_point`, along `joints[5].axis`) and the lateral offsets from it, in the plane
  square to the load, of the capitellum centre, the dish centre, the notch's ends
  (`notch_along`, `notch_along_fitted` on the trochlear axis), the seated forearm axis and the
  seated wrist centre (`arm.json`'s hand joint centre moved by `seating.ulna` and
  `seating.radius_slide`, as `elbow_seating.rs::seat_forearm` does); the lever-rule share
  (x − u)/(r − u) for a forearm free in varus–valgus with no ligament moment; the ulnar
  resultant positions implied by the joint rounds' printed means; the SD from Smithson's SE; z
  scores; proximal-radius shares from the wrist-loaded abstracts; Asik's means over rotation.
