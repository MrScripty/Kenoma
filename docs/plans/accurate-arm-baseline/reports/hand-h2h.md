# Hand round H2h: status note (stopped early)

Lane H, round H2h, 2026-11-28. Base: `feature/accurate-arm-baseline` at `b9cf45c2` (fast-forwarded). The coordinator stopped the round early because the owner needed the machine's CPU and disk. **No result of this round has been measured.** None of the five decisions is done, and none of the final checks was run.

## What is done

1. **Setup.**
   - The worktree was fast-forwarded to the working branch.
   - The Rust standards were read from the Standards Engine.
   - `hand-h2g.md`, `hand-h2f.md` and `r28a-hand-gaps.md` were read.
   - The hand tests were built once in the measure profile, before any edit. They were not run.
2. **The LP can now carry a fixed load** (`crates/biomech_arm/tests/common/lp.rs`, committed, **not compiled**).
   - New `largest_with(rows, goal, offset, upper)` gives the largest `t ≥ 0` with `rows · f + offset = t · goal`. It returns `None` when no `t` is feasible, that is when an artificial variable is still above zero.
   - `largest` now calls it with a zero offset. For a zero offset the tableau, the pivoting order and the results are the same as before, and the new feasibility check is skipped.
   - The offset is meant for the CMC's passive moment in its pose (decision 1).
3. **A literature helper was started** (one helper, in the background). It covers:
   - `kalshoven2024`'s passive range and stiffness in each direction;
   - any other measured CMC or thumb-MCP restraint;
   - the full text of `li2003thumbmotor` (legitimate open access only);
   - in-vivo measurements of thumb CMC strength;
   - a tip-pinch posture of the thumb and index measured in one study, and its licence;
   - `valerocuevas2007`'s sweep, point by point, and other measured tension sharing in the extensor mechanism.

   I could not stop it from this agent: only the lead can. Its downloads go to the main checkout's git-ignored `local/research-data/h2h-helper/`. Its report did not reach me before hand-back, so none of its findings are in this note.

## Design worked out, not yet built

**Decision 1: the CMC's measured passive restraint, as deflection under load.**
- `arm.json`'s `hand.passive` already holds `kalshoven2024`'s laws for the CMC's flexion, abduction and rotation (`PassiveLaw::moment` is public; none of the three is coupled).
- **Plan:** in `hand_h2_grip.rs`, give `largest_pinch` and the IP-force LP a restraint mode:
  - **Posed:** a constant offset equal to the law's moment at the pose, through `largest_with`.
  - **Free:** one ± column per CMC coordinate, bounded by the law's moment at the range's ends, which is about 1 N·m (`kalshoven2024`'s ranges are measured at 1 N·m).
- **Then iterate:**
  1. Solve the Free LP.
  2. Invert the law by bisection to get the posture that carries the LP's moment.
  3. Set the CMC there.
  4. Re-meet the contact with the thumb's MCP and IP and the index's coordinates (`pads_to`).
  5. Repeat until the posture changes by less than 0.05°.
- **Report** the deflection from the found posture against `kalshoven2024`'s ranges and `cooney1981`'s posture SDs (13°, 10°, 9°).
- **Open point:** in the Free LP the passive moments are degenerate, so many values give the same force. The LP should therefore also minimise the deflection, as a second phase with `t` fixed. That needs a general cost vector in `lp.rs`. The column order can stay as now, so the zero-offset results stay identical.

**Decision 2: the CMC flexion limit, muscle by muscle.**
- **Plan:** in each pinch pose and in the IP-force pose, print each muscle's ceiling times its CMC flexion lever. Compare the sum with the moment the pinch needs per newton times the norm's force.
- **Lead found in the spec (not measured):** the thenar PCSAs are still cadaver values (`valerocuevas2003`):
  - adductor 4.00 cm²;
  - FPB 0.66 cm²;
  - APB 0.68 cm²;
  - OP 1.02 cm².

  H2f scaled the other intrinsics by the in-vivo-to-cadaver ratio of 1.573, but not the thenar muscles. `yi2021thenar` gives about 1.5 for the thenar group. So "the sizes" is a candidate cause. It has to be measured against the levers and the posture before anything is concluded.

**Decision 4: the extensor network.**
- The two measurements conflict for the extensor loaded alone:
  - `lee2008-extensor`: the index, the mean of nine postures, terminal share 0.63;
  - `valerocuevas2007`, 0:1 point: the middle finger in T-F2's posture, central-to-terminal ratio about 2.25.
- A node with fixed geometry gives shares that are linear in its inputs. So a load-dependent network must deform, or must take shares that depend on the input mix from data (a fixed-point iteration in the LPs).
- If it is built from `valerocuevas2007`, it cannot also be tested on `valerocuevas2007`. That conflict has to be settled first, for example by building from one finger and testing on the other, or by building from `lee2008-extensor` plus `qian2014`.

## What remains (how to resume)

1. In the main checkout, read the helper's report, or what it saved under `local/research-data/h2h-helper/`. Write `reference/sources/hand-h2h.toml` for its sources.
2. Compile, then run `--test hand_h2_grip`. With a zero offset, the pinch and IP-force numbers must not change: 0.27 / 0.47 / 0.00 kg and 0.6 / 16.8 / 4.2 / 1.4 N.
3. Build decision 1 as above, then decisions 2 to 5 in order.
4. Run the full checks from `impl-common.md`, and add the ledger, book-pass and roadmap entries.

**H1 stays the default hand. No test was changed or loosened. No measured number has changed.**

## Checks

None were run: no workspace tests, clippy, `arm_builder --check`, `sources.py check`, book build or labcheck. The coordinator told me to skip them. The `lp.rs` change has **not been compiled**. This worktree's `target/` was deleted at hand-back.

## Addendum: the helper's findings (arrived after hand-back; not re-checked by me)

The helper's report reached me after I had handed back. Its key points are recorded here so that they are not lost. Its downloads are in the main checkout's `local/research-data/h2h-helper/`.

**Decision 1: the CMC's passive restraint (`kalshoven2024`, full, except its supplement).**
- **Registry correction:** the volume is **168**, not 166. The title is "The passive biomechanics of the thumb carpometacarpal joint: an in vitro study".
- **Specimens:** 10 fresh-frozen right forearms, 5 M and 5 F, 44.9 (14.7) y.
- **How it was loaded:** to a resultant of 1 N·m only, at 1°/s, so nothing above 1 N·m was measured.
  - The stiffness is the linear slope between 0.5 and 1 N·m; no toe region is reported.
  - The 24 multidirectional tests ran with the axial rotation locked at 0°.
- **Measured values:**
  - stiffness 0.09–0.16 N·m/° over the directions;
  - flexion and extension together 63.9°, abduction and adduction 67.3°;
  - internal rotation 49.0 (18.8)° and external 34.2 (8.1)°, at 0.07 (0.03) and 0.09 (0.02) N·m/°.
- **Still unread:** the split of each range between its two directions is in the supplement (`NIHMS1993288-supplement-1.docx`), which is behind a browser check. It needs a manual download.
- **New in vivo source:** `valerio2024` (J Biomech 166:112042, CC BY; 8 adults, 4 M and 4 F, 20–43 y). It reports passive deflections of the first metacarpal at about 5–11 N:
  - flexion 0.10 rad, abduction 0.20, adduction 0.12 and extension 0.24 rad;
  - no moments are given; about a 5 cm lever is the helper's assumption.
- **Thumb MCP:**
  - McKeon 2013 (62 cadavers, mean 79 y): 20 (8.1)° of valgus under 8.8 N;
  - Cervantes 2018 (abstract): 4.7 N·mm/°.
- **No other measured CMC moment–angle data were found.**

**Decision 2: the in-vivo strength targets.**
- **`li2003thumbmotor`:** the full text is not reachable legitimately (closed; IOS Press and SAGE refuse automated access). **It stays a data request.**
- **The same lab's open protocol:** Li, Harkness and Goitz 2004 (J NeuroEng Rehabil 1:3, CC BY; 6 men):
  - the force is applied mid-proximal-phalanx, with the IP extended and the MCP at about 15°;
  - the wrist is extended 20° and the elbow flexed 90°.
- **The best like-for-like test found:** `valerocuevas2003`'s Table 3, measured thumb-tip forces in 7 adults (5 F, 2 M) at its own measured postures.
  - Postures: key pinch CMC 30 / 0, MCP 17 / 0, IP 23°; opposition CMC 24 / 19, MCP 24 / 6, IP 51°.
  - Opposition forces: dorsal 11.5 (2.7), palmar 47.8 (27.2), distal 56.0 (34.1), medial 20.7 (6.9) and lateral 36.6 (21.5) N.
  - Key-pinch forces: 11.0, 51.9, 65.0, 21.3 and 19.5 N.
- **CMC torques per direction:** the only values found are model-derived (Wang 2016, from Triandafilou 2011): CMC FE 5.59 N·m in controls. They are not measured.

**Decision 3: a single-study posture.**
- **`halilaj2014`:** key pinch only, the thumb CMC only, changes from unloaded to loaded only, and no data deposit. **Not usable for the tip pinch.**
- **Best single study of both digits:** `nataraj2015` (13 men). It is a pad-to-pad pinch across a gap, with Euler angles from its own neutral:
  - CMC 52 (7) / 15 (8) / 102 (13)°;
  - index MCP 38, deviation −20, PIP 25 and DIP 15°.
- **Nataraj and Li 2013** (6 subjects): a closed tip pinch.
- **BHaM:** its Kaggle data are CC BY 4.0. They include a tip pinch with both digits in 30 adults, so means could be computed from the data. That is the open single-study route.
- **USC MRI:** no tip pinch among its poses.

**Decision 4: the extensor network (`valerocuevas2007`, Fig. 3 digitised; one specimen shown).**
- **Setup:** EE + DI2 + DI3 = 40 N, with DI2 = DI3, in the middle finger at MCP 45, PIP 45 and DIP 10°. The fingertip is fixed, and the slips were measured with buckle transducers. Only the ratio is published.
- **The central-to-terminal ratio over the sweep:**

| Interossei : extensor | 12:1 | 9:1 | 6:1 | 2:1 | 1:1 | about 0.3:1 |
|---|---|---|---|---|---|---|
| Ratio | 1.86–2.02 | 1.75–1.99 | 1.72–1.82 (the minimum) | 1.79–2.05 | 1.90–2.00 | 2.09–2.29 |

- **`lee2008-extensor`'s Table 3**, per posture, is in the helper's report. Its terminal-to-central ratio of about 1.7 is **estimated by inverse statics, not measured**. That is the method difference behind the conflict noted above.
- **`park2020pipextension`** gives PIP-angle slopes only, not slip tensions.

**New sources to register** in `reference/sources/hand-h2h.toml` when the round resumes:
- `valerio2024`, Li 2004, Nataraj and Li 2013, McKeon 2013, Wang 2016;
- BHaM's data licence (CC BY 4.0);
- Shrivastava 2003 (abstract).
