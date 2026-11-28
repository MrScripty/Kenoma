# Book lane W4: tissue round 19's F0 sections, R26b's boxes, neurovascular round 2

Lane W4 (book writing), 2026-11-28. Branch `worktree-agent-a178cdde53b1f1169`, fast-forwarded to `feature/accurate-arm-baseline` at `87eb86c8`. Low-resource mode (`local/agent-briefs/writing-common.md`): no cargo, no builds of the simulator, no tests, no simulations.

**Rule followed.** Every number written into a chapter is copied from a merged report or from a committed file. None was re-measured. Where this lane computed a number itself (a sum, a ratio, a count over the interface table), it is marked *our arithmetic* in `book-pass-numbers.md`, "From W4", which lists each number with its source.

## 1. What was written

| Chapter | What changed | Source |
|---|---|---|
| `solving/line-and-tissue.md` | New: **"Where a muscle becomes a line"**: the cut at the musculotendinous junction, the tendon line's length $L = \lvert x_e - a\rvert + L_d(q)$ and energy $W(L)$, why action equals reaction exactly, the tendon counted once. New: **"The first forearm body: staged"**: ECRB on 3 mm cubes, its pair with ECRL, its wrong-signed elbow moment, its curl stopped at 1.235 s, and why it is staged. A **dated note** that the 2 kg tissue curl's numbers await re-measurement after R26b (numbers unchanged). Leaves-out and summary. | `tissue-round19-forearm-f0.md` 1.3, 2, 5 |
| `accuracy/convergence.md` | New subsection **"Cubes of a body's own"** after "Thinner than a cube": 2V/A of the forearm surfaces, the three options weighed, ECRB's body-to-line ratios on 8 to 2 mm cubes, why 3 mm. | round 19 1.1, 1.3 |
| `interfaces/interface-laws.md` | New section **"Each pair its own law"**: the 85-pair table, the six rules by which a pair's law is chosen (with sources and subjects), zones, how it is solved (paired at the first balance, re-paired each solve), the slider test, what the default arm uses (none). Leaves-out and summary. | round 19 section 3; `models/arm/tissue-interfaces.toml` |
| `interfaces/tendon-volumes.md` | New short section **"Or a line beyond the body"**, pointing to the tendon line. | round 19 |
| `muscle/whole-arm-1d.md` | New box **"Pronator teres, worked through"** (six series, 39 specimens, 6.00 cm, ×0.817); the pooling threshold labelled a judgement. New box **"How far a muscle's fibres can shorten"** after "Fibre lengths in the forearm": the check's limits from `burkholder2001`, why FCR and PL fail (the middle-of-range rule, FCR's travel of 1.24 fibre lengths), the measurements that do and do not settle it (`lieber1997fcu`, `hauraix2018`). Fixed: "with one exception" (there are two), and a palmaris longus sentence that sat under ECRL. | `r26b-pronator-fibre-range.md` 1–2; `carpus-round4.md` 5 |
| `arm/nerves.md` | The Mihata row of the check table now reads **6.30 %, fails**; "The arm's position matters" rewritten as **"Like for like with Mihata's arms"** (cut at the plexus, the bared septal stretch opened, the variants, why it fails and where the fix lies). New section **"The bed in the tissue arm (28 November 2026)"**: the ground, the first rule's offsets, `buenogracia2022`, the embedding table from `gray1918`, offsets −8.7 to +9.2 mm, what is still open. Leaves-out and summary. | `neurovascular-volume-2.md` 1; `neurovascular-volume.md` 3 |
| `arm/vessels.md` | "The veins in the tissue": new **"Why the wall's stress cannot be read"** (the arm's 196 / 323 / 230 mmHg; the Lamé tube, tied against free outer nodes); the vein reads the channel's contact pressure; the room in the carrying bone's frame; the in-arm checks (2.82 mm, +30.9 %); the contraction numbers; why `vedsted2006` is not like for like and why the bodies' own pressure is not a reading ($p \approx -t/3$); **"Staged: the push back"** rewritten as an energy term $\Phi(A)$, booked in the ledger, its size, the creep, why it is staged. Leaves-out and summary. | `neurovascular-volume-2.md` 2–3 |
| `accuracy/stress.md` | "Stress in cut cubes": "has not been measured" replaced by the closed-form finding, linked to the vessels chapter. | `neurovascular-volume-2.md` 2.2 |
| Glossary | `solving.md`: free tendon, musculotendinous junction, tendon line. `muscle.md`: operating range. `interfaces.md`: pair law, zone (of an interface). `accuracy.md`: cubes of a body's own. `arm.md`: channel (of a vein), ground (of a nerve's bed), ground offset, Lamé's solution, tied node. | |
| `book-pass-numbers.md` | "From W4" (every new number and its source); "Done by W4" lines under tissue round 19, R26b and vessels round 5 / nerves round 4. | |

## 2. The vessels chapter's 2.42 mm, 3.3 % and 9.4 %

Re-checked against `neurovascular-volume-2.md`: **nothing moved.** That round changed no tube-law constant ("the shut lumen and the tube law are round 3's"). From the committed constants ($A_0$ 3.6092 mm², $\Delta A$ 4.5331 mm², $p_c$ 21.552 mmHg, $c_s$ 0.00677 mm²/mmHg) the width at 4.55 mmHg is 2.4156 mm, and the widths rise by 3.33 % from 60 to 140 mmHg and by 9.43 % from 30 to 180 mmHg (our arithmetic, matching the book pass's correction of `vessels-round3.md`).

**One discrepancy found, not resolved.** The chapter's worked example (tube law alone, 11.3 → 34.3 mmHg) gives +36.6 % of area with the arm hanging; the tissue arm's measured distension at site A′ is +30.9 %. Round 1's report gives a 27.6 mmHg column there, which by the law alone would give about +39 % (our arithmetic). Neither report says why the arm's figure is lower (the stations' reference pressure, the ratio law, or the station's depth). Both pass against `cappelletti2022`'s 27.2–41.8 %. The chapter quotes both and does not try to reconcile them; the lead or the vessels lane should.

## 3. The tissue curl's numbers

As instructed, no chapter quotes the 2 kg tissue curl as current. `solving/line-and-tissue.md`, the one curl-quoting chapter this lane edited, has a dated note. These chapters also quote the curl and were not edited by this lane; they want the same note (or the re-run): `solving/inertia.md`, `arm/whole-arm-3d.md`, `tissue/muscle-3d.md`, `arm/limits.md`, `interfaces/membranes.md`. ECRB's staged curl and its cube-size ratios are quoted with their date (27 November, before R26b and, for the ratios, before the share rule).

## 4. Judgements made in the writing

- **Placement.** The tendon line and the staged ECRB went into `solving/line-and-tissue.md`, beside the line muscles they replace. The per-body cubes went into `accuracy/convergence.md`, continuing "Thinner than a cube". The pair laws went into `interfaces/interface-laws.md`. `book-pass-numbers.md` places R26b's box "beside the fibre-length ranges", which is "Fibre lengths in the forearm" in Stage 3.
- **Sources without a registry id.** The interface table cites Korstanje 2012 (FDS over FDP) by a proposed, unregistered id; the chapter describes that interface without citing it. R22b and other round reports are not cited in chapters.
- **`hauraix2018`'s conversion** from belly length to a fibre ratio (about 1.14) is carpus round 4's derived reading (the belly's excess all fibre); the chapter labels it a judgement.

## 5. Proposed labs (not built: they need WebAssembly)

- **`tendon-line`**: a block on a hinge, with its tendon line to a point below the hinge; sliders for the angle and activation; readouts of the tension, the origin's pull, the net force on the skeleton (zero) and the joint moment against the energy's slope. It would let a reader check "action equals reaction" and the 30.0 mm lever.
- **`channel-wall`**: the Lamé tube of the vessels chapter in plane strain, on a chosen cube size, with the outer nodes tied or free; the recovered push on the free wall plotted against the exact nil. Cheap enough for a browser (under 8,000 nodes, linear).
- **`fibre-range`**: one forearm muscle's fibre length over its joints' grid against the 0.4–1.7 limits and Burkholder's distribution, with a slider for where the middle of the range sits.

## 6. Checks

- `python3 tools/book/sources.py check`: 2,257 sources ok before the final merge, 2,265 after it (merge `9441b879` with `feature/accurate-arm-baseline` at `5c4f6710`, which brought W2, W3, own-mesh stage 2 and P20 and touched none of this lane's chapters; the glossary, numbers and ledger conflicts were resolved keeping both sides). `sources.py render` then `mdbook build book`, after the merge: built, no KaTeX errors in the eight edited chapters; every `sources.md#…` anchor in them resolves; every relative chapter link resolves.
- **Not run (by the brief):** the full book build (`./book/build.sh`), labcheck, any cargo build or test. The chapter-number tests that read these chapters (`crates/biomech_labs/tests/arm_nerves.rs`, `arm_vessels.rs`) were not run; every quote they look for was kept in the text (the nerves table's 7.22 % now stands in the lab steps and the Mihata paragraph). The lead runs them.
- Proofs: not touched.

## 7. For the lead

1. Add the dated note on the tissue curl to the five chapters listed in section 3, or re-run the curl.
2. The hanging-distension discrepancy (section 2).
3. Pin the new numbers in the chapter-number tests when convenient; `arm_vessels.rs`'s header says the chapter quotes no tissue-run number, which is no longer true.
4. Not written (outside the brief): R26b's "Why ulnar deviation is weak in the model" (its sources are now registered), R26a's "Why a PCSA from MRI is not a cadaver PCSA", carpus round 4's ECU leverage section.
