# Book lane B2: the one-dimensional muscle chapters brought up to date with R29a, R29b, R35a, P20 and tissue round 20

Writing lane, 2026-11-28, low-resource mode. Branch `worktree-agent-a00c0e612fc062557`, fast-forwarded to `feature/accurate-arm-baseline` at `d20fc846` and merged again before hand-back (already up to date). The lane built nothing, ran no tests and changed no model, spec, code, lab or proof file. **No number was re-measured**: every number in the new text is quoted from a merged report, or from tissue round 20's report on its unmerged branch, and is listed in `book-pass-numbers.md` under "From B2".

## What was written

Each update is a separate section titled "Research update: …". Each one opens with a note naming its reports, and is split into what the model does now, what research says and what is **planned**. None of the research has changed the model yet, so every new value is described as planned.

| Chapter | Section | Reports | Content |
|---|---|---|---|
| `muscle/force-length.md` | "Research update: which passive curve?" | R29a §§1.1–1.3, 5 | The assumed strain at F0 of 0.6. What a like-for-like measurement must give. `persad2021`'s gracilis (n 11; derived strain 0.50 on the sarcomere axis; 6.49 against 6.67 on the muscle-strain axis), why the two readings differ, and that the transfer to the arm is judged. Why fibre and fascicle curves are not like for like (`debruin2014`, `bindermarkey2021` 7.17 and 2.10). The biceps-onset conflict. A pointer to `joints/passive-elbow.md` for the elbow predictions. A bridging sentence was added after the existing "Check against measurement" passive paragraph, which reads Persad's strain as the fibres'. |
| `muscle/tendon.md` | "Research update: the model's tendon slack lengths" | R29b §§1–5, 7 | How the model defines tss (formula, `zajac1989`, `operating_length`). A table showing why cadaver tendon lengths cannot be carried over, because the paths run between attachment centroids. Why only the operating length at a known pose transfers. R29b's values: triceps 0.789 (derived, 6 cadavers), biceps 1.307 (in vivo, n 8), brachioradialis 1.42, brachialis calibrated. The correction that 2.1 µm is measured. The fragile predicted pass (0.05–0.17 SD) and its sensitivities. The fascicle-share point. The planned run. The worked example now points to this section. |
| `muscle/load-sharing.md` | "Research update: how living flexors share a held load" | R35a §§0–5, P20 summary | Σa² gives one unique split. The curl's BA/BL 2.15 and BR/BL 1.47. A plain-words explanation of EMG, MVC, % MVC and fine-wire EMG. `naito1998` (0.85, 0.27; windows 0.30–1.20 and 0.04–0.58), stated as direction only because the postures differ. The disagreement with elastography (`grinspan2023`). That no published rule is validated (`buchanan1996`, `vanwijk2011`, `gastaldi2021`). A derivation in the chapter's own steps that no unweighted Σaᵖ brings BR/BL below 1 (1.47, 1.21, 1.14, 1.04). P20's 22–40 N spread of the long head, judged numerical. The 72 % loss under a press against `siebert2018`'s 4.8 ± 7.0 % and the rat data's ≤ 15 %. The five planned tests T1–T5. |
| `muscle/moment-arms.md` | "Research update: where a muscle is held decides which way it turns" | tissue round 20 §§2.1–2.4 (unmerged) | `ettema1998`'s three arms. The staged ECRB body extended (−10.7 mm) because the atlas bound it over ECRL's measured footprint (`bernholt2020`), acting as a clamp. On the branch, a tendon of origin from Bernholt's point gives +4.2 / +4.9 / +4.7 mm, and the new test passes there. Described throughout as not yet in the model; ECRB stays staged. |

**Corrections elsewhere** (R29b §7). Three passages now say that `murray2000` measured the triceps' 2.13 µm in cadavers and assumed only the 10°:
- `joints/passive-elbow.md`: the stiffness-share table's "set by" column, the triceps paragraph, and the "nobody has measured" sentence, which now gives R29b's 0.789 and its narrow margin, as planned;
- `accuracy/disagreements.md`: the stiffness item's cause;
- `muscle/whole-arm-1d.md`: the "assumed value" bullet, which also notes that the settings file still labels the value assumed.

**Glossary** (`glossary/muscle.md`): 11 terms. They are fine-wire EMG, hinge reading, intraclass correlation, laser diffraction, maximal voluntary contraction (MVC), normalised EMG (% MVC), operating length, power-law cost, shear-wave elastography, tendon of origin and transverse loading. Electromyography, elastography, staged and strain at F0 already existed in other glossary files.

## Judgements made in writing

- The ECRB update went into `muscle/moment-arms.md`, as the brief preferred. No muscle chapter discusses the ECRB body's elbow moment. `arm/limits.md` and `tissue/muscle-3d.md` say only that the body is staged, which stays true, so they were not changed.
- The slack-length section went into `tendon.md`, not `fibre-tendon-balance.md`. Its worked example is the one place in the book that equates a cadaver tendon length with a slack length.
- The existing passive "Check against measurement" paragraph in `force-length.md` (its 8 to 47 times) was kept. A sentence after it says that it reads the muscle's lengthening as the fibres', and the new section then gives the like-for-like reading. Rewriting its arithmetic would have needed new numbers.
- "From the run of tissue round 19" is how the chapter attributes the curl's end activations. R35a labels them tissue round 20's, but that report tabulates round 19's default curl.

## Items for the lead

- **Tissue round 20 is unmerged.** The `moment-arms.md` section and its pass-numbers entry should be checked against the merged report when it lands, and its "Planned" line updated.
- **`models/arm/spec.toml [operating.triceps]`** still labels the 2.1 µm "assumed". The book now says it was measured, and that the settings file labels it otherwise. Changing the label is an implementation-round task (R29b §7).
- **Labs proposed** (not built; they need WebAssembly):
  1. `force-length`: overlay the model's passive curve and the gracilis fit on both axes, with a toggle between the sarcomere axis and the muscle-strain axis.
  2. `load-sharing`: a "power p" slider on the existing sharing lab. It would show that the larger-capacity muscle always leads, with Naito's windows drawn as bands.
  3. `tendon`: a slider for the operating length n at a pose, showing the path, the fibres and the resulting tss, with Murray's cadaver tendon drawn beside it.

## Checks

- `python3 tools/book/sources.py check`: 2,332 sources ok. `sources.py render` was run so that `mdbook` could find `appendix/sources.md`, which is git-ignored.
- `mdbook build book`: built. The four new section anchors and the `which-passive-curve` anchor that the sections link to are present in the HTML. Lab widgets are absent, as expected.
- **Not run:** the full book build (`./book/build.sh`), labcheck, any cargo build, and the workspace tests. The lead runs them later.
