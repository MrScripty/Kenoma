# Book lane W5: an editorial pass over the whole book

Written 2026-11-28 by book lane W5, on `worktree-agent-a19f6dc2da9aa0e34`. The base was `main`, fast-forwarded to `feature/accurate-arm-baseline` (`9f78c0f4`). The branch later merged that branch again, bringing in W2's and W4's chapters.

This was low-resource mode (`local/agent-briefs/writing-common.md`): no cargo, no Rust binaries, no workspace tests, no `./book/build.sh`, no labcheck. One helper agent did the glossary audit; it edited the glossary files only.

**Not edited (other lanes):**
- `accuracy/evidence.md` and `accuracy/disagreements.md` (W1);
- `arm/fingers.md` and `arm/thumb.md` (W2);
- `interfaces/interface-laws.md`, `interfaces/tendon-volumes.md`, `solving/line-and-tissue.md`, `arm/nerves.md` and `arm/vessels.md` (W4);
- the stress section of `accuracy/stress.md` (R34a).

**Rule followed:** no number was re-measured or recomputed. Every changed number comes from a merged report, and every one is listed in `book-pass-numbers.md`, "From W5".

## 1. What changed, by chapter

| Chapter | Change |
|---|---|
| `joints/real-elbow.md` | **Known fixes.** Kahmann's rig 63.4 → 63.2 %, in the table and in "Three lessons" (`joint-round18.md` section 4). The film area 341 / 395 mm² is joint round 17's, so it carries a dated "awaiting re-measurement" note. The bullet "There is no capsule and no bony end stop" now says this is the atlas elbow (the one the lab builds). It adds that the seated elbow has the olecranon's stop and the front of its capsule, and links to `passive-elbow.md`. The summary line was reworded to match. The posterior bundle at 144.6° is now 10.0 %, not 10.1 %, to agree with the same chapter's re-measured "The end of the bend". **Plain language:** the seated elbow's forearm paragraph is now a short lead and a four-item list; "Cartilage at the wrist end, and bone at the straight elbow" is now two headed parts in five short paragraphs. |
| `muscle/whole-arm-1d.md` | Carpus round 4: ECU is held in its groove (`shoap2024`, `nemeth2015`); its levers are 5.3 mm (extension) and 20.2 mm (deviation), with a link to the forearm chapter's failing test. The held kilogram's re-pinned values were applied (0.39°, 0.06°, 8.85 / 7.99 J; 9.31 / 8.44 J). Exercise 8's ECU readings and the slack-length run's three angles carry dated notes. The stretching-tendons paragraph was split into three. Triquetrum is explained at first use. |
| `muscle/retinacula.md` | "Tendons that stay free of a cylinder": ECU is held in its groove and over the triquetrum (`omokawa2021`, abstract); 18.1 → 20.2 mm, −1.7 → −1.1 SD. |
| `arm/anatomy.md` | ECU's paragraph: groove, 4.3 → 5.3 mm; `shoap2024` is no longer marked "abstract" (see section 3). Exercises 3 and 7 carry dated notes on ECU's lab readings. |
| `joints/fitting-to-ct.md` | A new "leaves out" bullet: CT joint spaces read short (rounds 18 and 19), with **Hounsfield units** explained. This applies the item the book pass had left for it. |
| `solving/inertia.md`, `arm/whole-arm-3d.md`, `tissue/muscle-3d.md`, `arm/limits.md`, `interfaces/membranes.md`, `arm/bone-bending.md` | A dated note, in W4's wording, says the 2 kg curl's numbers predate R26b's pronator teres. The numbers are unchanged. `bone-bending.md` was added to the coordinator's list because its strains are from the same recorded curl, and from the line curl, both before R26b. |
| `arm/limits.md` | `hughes1999` is marked "read second-hand through a later review", as in the other two chapters that cite it. |
| `appendix/data.md` | The MULTIS row lists the shape models (`models/imaging/multis-invitro/shape/`, own-mesh stage 2). |
| `skeleton/first-arm.md`, `interfaces/barriers.md` | The "Next" lines now link to the next chapter. |
| `tissue/equilibrium.md` | The saddle paragraph (329 words) is now three short paragraphs and a two-item list. Conjugate gradients is explained at first use, with a forward link. |
| `arm/carpus.md` | "The ulna and the carpus seated together" is now a lead, a four-item list and a closing paragraph. |
| `interfaces/thin-bending.md` | The brachialis paragraph is now four parts, with the two trials as a list. |
| `joints/forearm-rotation.md`, `joints/passive-elbow.md`, `muscle/ligaments.md`, `interfaces/barriers.md` | First-use explanations: joint round, radiograph; goniometer, micro-CT, research lane; crimp; codimensional. |
| `appendix/glossary/*.md` | Helper: 78 terms added, plus "Codimensional (barrier)". About 25 duplicates were merged, keeping the entry in the part that introduces the term. Homonyms keep a qualifier (Pivot, Isometric, First-order, Residual, Tolerance, Tie, Tied node). `tissue.md` was re-sorted. |

**Plain-language check.** Every rewrite was diffed for lost numbers and citations, and none were lost. No chapter was restructured.

## 2. Links and structure

- **Links and anchors:** every internal link and anchor in the rendered book resolves, 0 broken. This was checked on `target/book` with a scratch script over each page's `<main>`; `mdbook build` itself prints no link warnings.
- **`SUMMARY.md`:** every chapter file is listed. W2's `fingers.md` and `thumb.md` sit after `grasp.md`. W1's `evidence.md` and `disagreements.md`, merged at the end of this lane, close the accuracy part, and their Next lines match.
- **"Next" lines:** every one names the chapter that follows in `SUMMARY.md`. Two had no link and now have one.

## 3. Sources

- **Missing ids:** none. `sources.py check` validates every chapter link against the registry.
- **Read level raised:** `shoap2024`, from "abstract" to "full". Carpus round 3 records it as read in full ("so the registry's 'abstract' can be upgraded"), and carpus round 4 section 1.2 reads it "full". The note in `tendon-sheaths.toml` says why.
- **Chapters that cite sections of sources registered as "abstract":**
  - the ids: `sueda2008`, `margalit-rabinoff-ila`, `dourmashkin-oscillations`, `hairer-lubich-wanner-2003`, `macklin2016-xpbd`, `karabelas2022`, `zhu2010-multigrid`, `chen2024-trust-region-filter`, `teran2005-quasistatic`, `hicks-2015`, `mcadams2011-skinning`, `bhave-neilson-2011`;
  - each registry note records exactly the sections read, and the chapters cite only those;
  - this is the registry's convention for a partial read: there is no "partial" level, and "full" would overstate it. Left unchanged.
- **Cited at "registry" or "not read" level:** about 40 citations. Almost all are textbooks or method papers named as the origin of a method, and the chapter says the source is a lead or only its record was checked.
  - `featherstone-2008` (chapters 5 and 6, cited in `skeleton/chain-dynamics.md`) is registered at "registry" level, though the algorithms are taken from it. A reading of those chapters would settle it. Listed, not changed.
- **Credits:**
  - The page credits MULTIS (`multis-simtk`), `mirakhorlo2016data`, `shimawaki2019`, BodyParts3D (`bodyparts3d-licence`) and the rest. Its MULTIS line now also names the shape models.
  - Other CC BY sources the model uses are credited as researchers (`lee2015-finger`, the moment arms of Table 2, and `rahman2018msk`). They are articles, not data sets.
  - `havelkova2020data` is used only as a judgement in a test's tolerance.
  - No CC BY data set the book uses lacks a credit.

## 4. What remains

**Numbers awaiting re-measurement.** Each has a dated note in its chapter (the full list is in `book-pass-numbers.md`, "From W5"):
- the 2 kg tissue curl, in six chapters;
- Kahmann's film area;
- ECU's lab readings in three exercises;
- the slack-length run's angles;
- "about 0.45 J" in the stretching-tendons run.

**Not done here:**
- P20's reproducibility figures (no chapter quotes P19's, and they need a re-measure).
- R26b's box "Why ulnar deviation is weak".
- Own-mesh stage 1's pipeline section and its glossary terms (watershed, marching cubes, Euler characteristic, GH). No chapter uses them yet.
- Joint rounds 18 and 19's partial-volume and half-maximum terms. The text explains the blur without them.

**Jargon still undefined at first use (helper's list, not fixed):**
- `skeleton/scaling.md`: X-ray absorptiometry;
- `solving/fast-methods.md`: quasi-Newton;
- `solving/multigrid.md`: "algebraic" and "geometric" multigrid are never named where the idea is explained;
- `accuracy/higher-order.md`: Q2/P1 (spelled out in the same sentence);
- `shapes/conforming-meshes.md`: the licence names AGPL, MPL, MIT and BSD;
- `arm/shoulder-girdle.md`: trapezius, rhomboids, levator scapulae and pectoralis minor (now in the glossary);
- `arm/limits.md`: labrum (now in the glossary);
- `joints/passive-elbow.md`: electromyography (now in the glossary);
- "tether" is used only in `arm/limits.md` and `nerves.md`, and is not defined.

**Unverifiable or unresolved sources:**
- `featherstone-2008`'s read level (above);
- `orbay2021`, whose values still rest on quoted text (W3's caution stands).

## 5. Checks

- `python3 tools/book/sources.py check`: 2,307 sources ok after the final merge (2,265 before W1). `sources.py render`: ok.
- `mdbook build book`: built. The only warnings are mdbook-katex's version notice and the search index's size. Lab widgets are absent, as expected.
- Internal links: 0 broken (re-checked after the final merge).
- **Final merge:** `feature/accurate-arm-baseline` with W1's evidence pages. The glossary conflict in `accuracy.md` kept both sides. W1's "Like-for-like comparison" was folded into `muscle.md`'s "Like for like", and its "Weighted misfit" into `joints.md`'s. The documents kept both sides.
- **Not run (by the brief): the full book build (`./book/build.sh`), labcheck, and any cargo build or test.** The lead runs them later. The chapter-number tests (for example `the_strips_reproduce_the_worked_example`, and the lab tests that pin `whole-arm-1d.md` and `anatomy.md` readings) have not been re-run against these edits.
