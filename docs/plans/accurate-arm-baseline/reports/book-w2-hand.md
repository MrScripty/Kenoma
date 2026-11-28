# Book lane W2: the staged hand's chapters (the fingers, the thumb), 2026-11-28

Writing lane W2, on branch `worktree-agent-a1f692ea14b3bf162`, fast-forwarded to `feature/accurate-arm-baseline` before writing (`87eb86c8`). Low-resource mode (`local/agent-briefs/writing-common.md`): no cargo, no builds of Rust or WebAssembly, no tests or simulations. No helper agent was used. No model, spec, Rust, lab or proof file was changed.

## Summary

| Item | Outcome |
|---|---|
| `book/src/arm/fingers.md`, "The fingers: joints, tendons and the extensor sheet" | **Written.** The MCP, PIP and DIP from three CT hands, with `bk2024`'s ranges; held pulleys and Franko's cams; FDS and FDP at their measured volume shares (`holzbaur2007vol`) and the slips; the fingertip press as statics (Kursa); the interossei and lumbricals, the riding origin, `nishikawa2024`'s living FDI and the derived 1.573 scaling with its check against the forearm set and the thenar group; the extensor hood's fixed shares, why `valerocuevas2007` says they change with load, and its conflict with `lee2008-extensor`; the grip posture (`shimawaki2019`) and finger shares (`kong2005grip`); tests and verdicts (T-M1, T-F1, T-F2, index abduction, T-G1, the share steering, the curl). |
| `book/src/arm/thumb.md`, "The thumb" | **Written.** The CMC saddle; Crisco's skewed axes; the ISB frame and zero, Kalshoven's neutral; the quarter-turn frame error H2e fixed and why the lever test could not see it; conjunct rotation and the third, axial freedom; ranges; the thenar muscles' lines from `mirakhorlo2016data` (CC BY 4.0, n = 1, derived) and why their twist matters, with the earlier wrong signs; FPL; the pinch norms and the gauge's flat jaws; why the pinches still fail (0.27 / 0.47 / 0.00 kg against 5.80 / 7.50 / 8.45 kg) against `li2003thumbmotor`; what is next (Kalshoven's restraint as deflection under load; the thenar sizes still cadaver). |
| Staged status | Stated at the top of both chapters, in the check tables and in both summaries: H1 is the default because H2 fails T-F2 (three directions), the three pinches and the curl's start. |
| Cross-links | Both chapters link `grasp.md`, `carpus.md` (thumb), `muscle/moment-arms.md` (fingers; the thumb links back through `fingers.md`), `muscle/load-sharing.md`, `muscle/whole-arm-1d.md`, `arm/anatomy.md`. `grasp.md` now points on to `fingers.md` (its **Next** line and two "leaves out" items); `thumb.md` points on to `shoulder-girdle.md`, so the reading order is unchanged after the two new chapters. |
| `SUMMARY.md` | Both chapters after `arm/grasp.md`. |
| Glossary | 34 terms in `book/src/appendix/glossary/arm.md`, kept in alphabetical order (none duplicated an existing term in any glossary file). |
| `book-pass-numbers.md` | Section "From W2 (hand chapters)": every quoted number with its report, section and test name. |
| Credit for `mirakhorlo2016data` | The entry had `credit_to` and `credit_for` but no `credit` line. Added a CC BY 4.0 attribution line (title, authors, DOI, licence, and that the coordinates were mapped and scaled: CC BY asks that changes be indicated), and a fuller `credit_for`. `sources.py render` puts both on the generated credits page (`book/src/appendix/credits.md`, git-ignored, rebuilt by `render`); checked after rendering. The chapter names the licence and the change where the data are used. |
| `arm/limits.md` | The Hand row links the two chapters, says "staged", lists H2's failing tests, and quotes FDP:FDS 2.3 to 1 (was 2.1 to 1; `grasp.md` already quotes R26a's 2.3). |

## Sources of every number

Every number is copied from a merged report; the full list, with sections and test names, is in `book-pass-numbers.md`, "From W2". The reports read: `hand-h2-build.md`, `hand-h2b.md` to `hand-h2g.md`, `r22c-hand-h2.md`, `r28a-hand-gaps.md`, `line-model-forearm-shares.md` and `r26a-forearm-fibre-lengths.md` (FDS and FDP).

Notes for the lead:
- **`hand-h2h.md` is not on the working branch.** It is in commit `6a76f5a7`, on `worktree-agent-aca543b510ed8a9bb` only, and was read there. It measured nothing, so the chapters quote no number from it; `thumb.md` says only that a round on the CMC's restraint "was stopped early, before any result was measured".
- **Two thenar sizes come from the spec, not a report.** Abductor pollicis brevis 0.68 cm² and opponens pollicis 1.02 cm² (`valerocuevas2003`) are in `models/arm/spec.toml` and in the unmerged H2h note; the merged reports give only the adductor's and FPB's (`hand-h2g.md` §1.1) and the group total implied by R22c's 323 N at 50.8 N/cm². Flagged in the book-pass section.
- **Arithmetic in worked examples.** 0.358 × 45° = 16.1°, 11.10 × 47.5 / 44.5 = 11.85 mm, and "about seven times" (7.4 mm against 1.093 and 0.948 mm) are the chapters' own arithmetic on reported values. Flagged as such.
- **Read levels.** Link texts say "abstract" or "record" where the registry's read level is below full (`smutz1998`, `kursa2005`, `an1983`, `li2003thumbmotor`, `dionysian2005`, `eladoumikdachi2002a`, `werner2003`; `halilaj2013` and `yi2021thenar` as "record"). `jacobson1992` is "not read" in the registry and is cited "through Wang et al. 2014", as the spec takes it.
- **A model limit stated, not taught as anatomy.** The lumbrical's net −4.7 mm at the knuckle (it extends the MCP) is described as what the riding origin gives, unchecked.

## Proposed laboratories

None is built: they need WebAssembly. Each would read the staged hand through `ArmDefinition::with_hand`, and each readout below is a number the chapters already quote, so a chapter-number test can pin lab and text together.

1. **Thumb-lever explorer** (`thumb.md`). Sliders for the CMC's flexion, abduction and axial rotation about Crisco's skewed axes, drawn on the trapezium and the first metacarpal.
   - Readouts: the conjunct pronation per degree (0.363 and 0.425; with the sin α of each axis's tilt beside it), the metacarpal head's motion per radian (+29.8 palmar, −14.6 radial for flexion; +22.3 palmar for abduction).
   - Each thenar head and FPL drawn as its line, with its lever about each of the three axes. A switch between "chosen origins" (the H2f levers, OP −7.21 … FPL −7.00 mm) and "measured lines" (`mirakhorlo2016data`: +5.95 … +3.21 mm), so the reader sees the sign flip.
   - A switch "frame turned 90°" that reproduces the H2e error: flexion then moves the head palmarly and radially.
   - Steps: check the worked example (45° of flexion, about 16° of pronation); predict the sign of opponens's lever before switching to the measured lines.
2. **Press with one finger** (`fingers.md`; R22c's proposal). The index at Kursa's posture (MCP 34°, PIP 54°, DIP 20°), a press at the tip.
   - Readouts: FDP and FDS tension per newton (1.98, 1.57); the DIP's moment arm (6.4 mm on Franko's curve).
   - A switch for constant moment arms (FDP 1.64 N per N), and a DIP angle slider to show FDP's tension going as one over its DIP lever.
3. **Fingertip force in five directions** (`fingers.md`). T-F2's posture; the linear programme's greatest force in each direction, drawn as arrows against the measured means and SD bands; the muscles at their ceiling listed; a wrist-extension slider (79° in the test). Teaches why medial and dorsal run out at the long extensors.
4. **The hood's sharing** (`fingers.md`). A plot of central-to-terminal tension ratio against the interossei-to-extensor input ratio (12:1 to 0:1): the model's fixed shares (2.59 → 0.60) against `valerocuevas2007`'s cadaver points (about 2.05 → 1.85 → 2.25), and `lee2008-extensor`'s 0.63 terminal share as a marker. Pure arithmetic on the shares; no simulation needed.
5. **Pinch gauge** (`thumb.md`). The three pinches posed from measured postures, the pads as balls, the gauge's force along the centres' line.
   - Readouts: pinch force in kg against the norm with its SD band (0.27 / 0.47 / 0.00 against 5.80 / 7.50 / 8.45); FPL's force against its ceiling; the pinch's pronating moment per newton.
   - "Hold this coordinate" buttons (CMC rotation, CMC flexion, thumb MCP, IP) that reproduce the reported bounds (tip 17.1 N with the rotation held; IP-force table with one coordinate held), so the reader finds the binding joint.
6. **How a hand shares a grip** (`fingers.md`). A cylinder-diameter slider between Kong's 45 and 50 mm, the finger shares interpolated (26.3 / 36.8 / 23.8 / 13.1 % at 48 mm), beside the model's greatest-grip shares (27 / 44 / 24 / 5 %).

A chapter-number test for both chapters is proposed in the book-pass section (for example `crates/biomech_labs/tests/arm_hand.rs`).

## Checks

- `python3 tools/book/sources.py check`: 2,257 sources ok before the final merge with `feature/accurate-arm-baseline` (`9f78c0f4`, book lane W3 and own-mesh stage 2; append-only conflicts in the ledger and book-pass file, both sides kept), 2,265 after.
- `python3 tools/book/sources.py render`: ok; the credits page carries the Mirakhorlo attribution.
- `mdbook build book` (the workspace's `.tools/cargo/bin`): built; the two chapters render with their mathematics, and every relative link in them resolves. Lab widgets are absent, as expected without the compiled labs (neither chapter embeds a lab).
- **The full book build (`./book/build.sh`) and labcheck were not run**, nor any cargo build or test; the lead runs them later. No chapter-number test reads the edited lines of `grasp.md` or `limits.md` (searched in `crates/biomech_labs/tests/`).
