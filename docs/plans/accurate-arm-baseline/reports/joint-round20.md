# Joint round 20: status note (stopped early, incomplete)

Written on 2026-11-28 by lane J, on branch `worktree-agent-a5c526ca405db50b5`. The branch was fast-forwarded to `feature/accurate-arm-baseline` at `b9cf45c2`, which includes carpus round 4.

**The round was stopped early** at the coordinator's request, because the owner needed the machine. None of the lead's four decisions is finished. No model file, test or default was changed. **The final checks were not run**: workspace tests, clippy, `arm_builder --check`, `sources.py check`, the book build, labcheck.

## Done

1. **The bias-corrected joint-space windows** (decision 1, derived): `tools/research/jr20/windows.py`, output `out_windows.json`. It ran, and the output is committed.
   - **The raw window** is the three CT wrists' range of the least closest-surface space (`../jr15/ct_relations.json`, `andreassen2026data`).
   - **The shift** is joint round 19's bias b, with its standard uncertainty u (`../jr19/out_ct_bias.json`).
   - **The corrected window** is the raw window moved by b, with its half-width h widened in quadrature: h' = √(h² + u²) (constructed). This is the same quadrature rule that `joint_fit.py --ct-bias` applies to each target's SD. Nothing else widens the window.
   - **How much the windows widened:** each side by 0.01–0.22 mm. The most widened are the joints that take the intercarpal mean bias (u 0.30), by 0.17–0.22 mm.
   - Examples:
     - triquetrum–hamate: 1.35–1.54 mm (raw 0.40–0.44);
     - trapezium–trapezoid: 1.34–1.59 (raw 0.12–0.20);
     - lunate–radius: 1.16–2.08 (raw 0.78–1.55);
     - DRUJ: 1.10–1.43 (raw 0.12–0.28).
   - With FIT files as arguments, `windows.py` also counts each fit's spaces against both windows. That part has not been run yet.
2. **`tools/research/jr15/write_seating.py`** now takes `--fit FILE`, `--out FILE` and `--windows FILE`, so it can write the staged seat. With none of these options, its output is meant to be unchanged.
   - **Not run.** Run `--check` on the default first to confirm that the built model's file still matches.
3. **The staged option's builder support** is drafted but not compiled: `tools/research/jr20/variant_carpus_seating.diff`. It is kept as a diff and is not applied, so the branch still builds.
   - `main.rs`: the atlas preparation is moved into `prepared_atlas(root, spec)`.
   - `variants.rs`: a variant field `carpus_seating`, which re-seats the atlas from another seating file.

## Remaining, and how to resume

1. **Apply the diff and build.** Run `git apply tools/research/jr20/variant_carpus_seating.diff`, then build (measure profile).
2. **Write the staged seat:**
   ```
   python3 -I tools/research/jr15/write_seating.py \
     --fit tools/research/jr19/out_joint_fit_bias_carpus.json \
     --windows tools/research/jr20/out_windows.json \
     --out models/atlas/bodyparts3d/carpus_seating_jr20.json
   ```
   Then add the variant `carpus-ct-bias` (`carpus_seating = "models/atlas/bodyparts3d/carpus_seating_jr20.json"`) to `models/arm/variants.toml`, and build it with `KENOMA_VARIANTS=carpus-ct-bias cargo run -p arm_builder -- --variants`.
3. **Add the measured test** `crates/biomech_arm/tests/joint_round20.rs`. It should cover the 17 carpal spaces and, separately, the DRUJ.
   - Read the placements from the arm definition's `carpus.seated` through `common::variant`. They are in the world frame: atlas R = Wᵀ R_w W and t = 1000 Wᵀ t_w.
   - Use the atlas carpal OBJ files, the atlas radius and `models/arm/bones/ulna.obj` (atlas mm).
   - Reproduce `carpus_reseat.gap`: vertex-to-surface distances both ways, a winding number above 0.5 for penetration, and the 6 mm bounding-box filter.
   - For the DRUJ, clip both bones to their last 45 mm along the RCS distal axis.
   - Compute the windows from the same two JSON files. Expect the built model to fail (joint round 19 counted about 3 of 18 inside the shifted, unwidened windows). Report that as a failure.
4. **Switch the wrist tests to read through `common::variant::arm_definition()`.** These are `carpus*.rs`, `atlas_forearm.rs`, `grasp.rs` and `hand_h2_grip.rs`. Then run them, and the DRUJ tests (`real_elbow_round17`/`18`), on the base and with `KENOMA_VARIANT=carpus-ct-bias`. Garland's ECU/FCU moment arms and `carpus_round4`'s rotation test are among them (decision 4).
   - Adopt the seat only if no measured test regresses and the space count improves.
5. **Check the centroids (decision 2).** Compare the re-seat's centroid residuals with the three wrists' own values in `ct_relations.json`. The residuals are hamate x +2.0 SD, capitate z +1.7, hamate z +1.5 and triquetrum x +1.5. Each SD comes from n = 3, with a 0.5 mm floor.
   - Judge each bone's move against the in-vivo kinematics in the registry: `andreassen2026data` via R19a, `wolfe2000`, `crisco2005`, `rainbow2013`.
6. **The ulna-free variant (decision 3).** From `../jr19/out_joint_fit_bias.json`, report the ulna − radius difference, the DRUJ clearance and the olecranon, without adopting it. That fit has c 4.71, dr 1.58, dv 0.68 and o 3.71.
7. **Finish the round's records.** Write the full report, then the ledger and book-pass entries, and run the final checks.
