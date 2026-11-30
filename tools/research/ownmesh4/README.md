# Own-mesh stage 4a: the joint fits re-run on the mean bones

Scripts and outputs behind `docs/plans/accurate-arm-baseline/reports/ownmesh-stage4a.md`. The variant `mean-bones`
(own-mesh stage 3) carried every fit made on the atlas through the map of the atlas bones onto the mean bones. Here
each fit is run again on the mean bones by its own committed rule: the same script, the same data, the same method.

## How the fits read the mean bones

- The variant's build (`KENOMA_VARIANTS=mean-bones cargo run --profile measure -p arm_builder -- --variants`) writes
  `models/arm/variants/mean-bones/fit-inputs/{world,hand}/`: the mean radius (`FJ3349.obj`), ulna (`FJ3391.obj`) and
  humerus (`FJ3368.obj`) in the atlas's axes and millimetres, and the carried landmarks (`landmarks.json`).
  - `world`: as placed in the arm, unseated.
  - `hand`: pulled back by the hand's rigid move onto the mean radius (`atlas_map.json`, `hand`), the frame in which
    the builder seats the atlas carpus.
- `variant_bones.py`: with `KENOMA_BONES` naming one of those directories, the shared readers
  (`../r14/atlas_obj.py`, `../jr9/forearm_paths.py`, `../jr17/geometry.py`) read the variant's bones and landmarks,
  and `arm_path` sends every read and `--write` of a model file (`elbow-seated.json`, `arm.json`,
  `bones/ulna.obj`, `elbow-druj.json`, ...) to `models/arm/variants/mean-bones/`. Unset, nothing changes.
- `collect_fits.py [--check]`: copies the re-fitted contact and membrane files from the variant's build into
  `models/imaging/multis-invitro/shape/stage3/fits/`, stamped with the seat they were fitted on. The builder uses
  them in place of the carried ones and stops if the seat has changed.
- `models/imaging/multis-invitro/shape/stage3/fits/elbow-spec.toml`: the elbow-specification values fitted again
  (the forearm axis's distal point, the radial play's head); the builder sets them in the variant's copy.

## Order (each step on the previous step's build)

1. The shoulder seat: `cargo run --profile measure -p bone_shape --bin atlas_map -- .` (the measured
   glenohumeral space; `crates/bone_shape/src/bin/atlas_map.rs`). Then build the variant.
2. The carpal seat (`hand` frame, `H=models/arm/variants/mean-bones/fit-inputs/hand`):
   - `KENOMA_BONES=$H python3 -I tools/research/jr15/ct_relations.py --cache out/registrations_mean.json --out
     out/ct_relations_mean.json` (`out_ct_relations_mean.txt`);
   - `KENOMA_BONES=$H .tools/opensim-env/bin/python3 -I tools/research/jr15/joint_fit.py --relations
     out/ct_relations_mean.json --only 0,...,13 --write --out out/joint_fit_mean.json` (`out_joint_fit_mean.txt`;
     about 45 minutes on 8 workers at 45 W, beside other lanes);
   - the same with `--only 1` (`out/joint_fit_mean_carpus.json`): the best candidate the builder can build;
   - the sensitivity `--without head_coronoid` (`out_joint_fit_mean_without_doornberg.txt`);
   - `KENOMA_BONES=$H python3 -I tools/research/jr15/write_seating.py --fit out/joint_fit_mean_carpus.json --out
     /tmp/carpus_seating_mean_jr15.json` (`out_write_seating_mean.txt`);
   - `KENOMA_BONES=$H .tools/seg-env/bin/python3 -I tools/research/cr7/carpal_relations.py --seat-in
     /tmp/carpus_seating_mean_jr15.json --seat-out /tmp/carpus_seating_mean_cr7.json --out
     out/carpal_relations_mean.json --write` (the pisiform);
   - `KENOMA_BONES=$H .tools/seg-env/bin/python3 -I tools/research/h2k/thumb_seat.py --variant-seat
     /tmp/carpus_seating_mean_cr7.json models/imaging/multis-invitro/shape/stage3/fits/carpus_seating.json --write`
     (the thumb ray); `variants.toml`'s `mean-bones` reads that file. Build the variant again.
3. The distal radio-ulnar joint and the olecranon (`world` frame, `W=.../fit-inputs/world`), as joint round 17:
   `druj_contact.py --write`, `druj_axis.py --fit`, the axis set in `fits/elbow-spec.toml`, a new build, then
   `druj_contact.py --write` and `olecranon_contact.py --write` again.
4. The membrane levels: `KENOMA_BONES=$W tools/research/jr10/forearm_paths.py . --write`, then
   `tools/research/jr11/forearm_restraints.py . --write`; then `collect_fits.py`, and build the variant again.
5. Joint round 8's flank: `KENOMA_BONES=$W tools/research/jr8/model_flank.py .` (`out_jr8_model_flank_mean.txt`).
6. The rig fit: `rig_fits.sh` (joint round 16's `rig_fit.py grid` on test binaries built with the variant's files).
7. The tests: `../ownmesh3/variant_tests.sh`, compared by `../ownmesh3/compare_tests.py`.
