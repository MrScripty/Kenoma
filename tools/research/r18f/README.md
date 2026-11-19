# Research round R18f: bone as a tissue, reproducible "computed here" results

Every number that `docs/plans/accurate-arm-baseline/reports/r18f-bone-tissue.md` marks "computed
here" comes from `r18f_bones.py`. It prints each computed value beside the value the report printed
(`ok` or `MISMATCH`), ends with a count and exits with status 1 if anything differs. It uses
`arith.py` and `atlas_obj.py` from `tools/research/r14/` (shared, not copied) and its own
`bone_geometry.py`. Conventions are those of `tools/research/r14/README.md`.

**How to run.** From the repository root, with the system Python and the standard library only:

    python3 -I tools/research/r18f/r18f_bones.py            # about 1 s
    python3 -I tools/research/r18f/r18f_bones.py --print    # values only, no comparison

**Inputs.** All committed; nothing is downloaded.

| Input | Licence | Check |
|---|---|---|
| BodyParts3D release 4.0 `FJ3368.obj` (humerus), `FJ3391.obj` (ulna), `FJ3349.obj` (radius) | CC BY 4.0 | sha256 against `models/atlas/bodyparts3d/manifest.json` (`atlas_obj.py`) |
| `models/arm/arm.json` | repository | sha256 `ed1c0f78b694fa52966937dc4eec25a4eb245e8ea39b0fe966991760e128fef5` |
| `reference/measurements/c_holzbaur2007mom_table1_max_isometric_moments.csv` | repository | sha256 `fdb069bed26f722b6fc2bf1ec2d5ba50aade8c63844cbfba484651b1fea68338` |
| Numbers printed in papers | numbers only | written in the script beside their source id and read depth |

`arm.json` and the csv are read as they were in commit `68328eee` (2026-11-18), the commit
this script was written against, through `git show` (bone round 2, owner's item 5): the model
has changed since (separate ulna and radius masses, among others), and the report's numbers
are kept reproducible. A working-tree file is used instead only while it still has the
sha256 above (for example in an export without git history). The script needs `git` and the
repository's history for that commit otherwise.

**Expected output.** `146 of 146 values match the report`.

**What the script does.**

1. Welds the atlas meshes' duplicated seam vertices (to 1e-4 mm) and checks that each bone is a
   closed, consistently oriented surface. Only then are volume integrals exact.
2. Volume, centroid and inertia by signed tetrahedra; the long axis is the axis of least inertia.
3. Sections perpendicular to the long axis (plane–triangle intersection, loops chained by mesh
   edge): area, perimeter, second moments. A hollow section is made from the solid outline with
   a wall thickness (`T_DIAPH`, tapering to `T_END` at the ends): `I_tube = I (1 - s^4)` with
   `s = sqrt(1 - A_cortex / A)`, and Bredt's `J = 4 Am^2 t / Pm`.
4. Bone mass in 100 slabs: cortex, marrow in the shaft, trabecular bone and marrow in the ends.
   Every composition parameter marked JUDGEMENT in the script has the range the report gives;
   the script also prints the mass with all parameters at their low and high ends.
5. Bending: a load in the hand with the humerus vertical and the forearm horizontal; moment-area
   integration of `M / EI` along each bone's own stiffness profile; torsion; the lowest bending
   frequency of each bone carrying the segments beyond it.
6. Mean stress over measured enthesis footprints at the model's peak forces.

**Key lines.**

- Bone mass (central, derived): humerus 0.224 kg (0.196–0.252), ulna 0.057, radius 0.058 kg;
  12.7 %, 9.9 % and 12.3 % of the model bodies' masses.
- A 2 kg object in the hand: humerus 0.69°, forearm 1.22° end-to-end rotation; peak shaft strains
  625 and 920 microstrain; the hand moves 7.8 mm.
- Maximal elbow flexion (79.5 N·m) unsupported: 6–9° humerus, about 14° forearm, strains above
  yield in the forearm. The report explains why this case overstates.
- Strain-anchored bound: at 2000 microstrain the humerus diaphysis rotates at most 2.2°, the
  radius 3.0°.
- Torsion: humerus 0.20–0.24° per N·m over its diaphysis; radius 1.15–1.87° per N·m.
- Lowest bending frequency with the shoulder or elbow clamped: humerus 14 Hz, forearm 16 Hz.
