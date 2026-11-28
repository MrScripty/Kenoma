# Book lane B1: "Bones from CT scans: one bone, many people"

Written 2026-11-28 by book lane B1, on `worktree-agent-a422b692c6fb8a4a0`. The base was `main`, fast-forwarded to `feature/accurate-arm-baseline`.

This was low-resource mode (`local/agent-briefs/writing-common.md`): no cargo, no Rust binaries, no workspace tests, no `./book/build.sh`, no labcheck, no segmentation. No helper agent was used.

**Rule followed:** no number was re-measured or recomputed. Every number in the chapter is copied from a merged report: `ownmesh-stage1.md`, `ownmesh-stage2.md`, `r24b-multis-elbow-wrist.md`, or the joint fit's figure already in `joints/fitting-to-ct.md`. The worked examples are the exception. They use invented numbers, labelled as invented in the text, and only their arithmetic is new. Every number is listed with its source in `book-pass-numbers.md`, under "From B1".

## 1. What changed

| File | Change |
|---|---|
| `book/src/arm/bone-shapes.md` | **New chapter**, placed after `arm/shape-variation.md` and before `arm/bone-bending.md`. Contents are in section 2. |
| `book/src/SUMMARY.md` | The chapter is added under "The arm". |
| `book/src/arm/shape-variation.md` | Its Next line now points to the new chapter. |
| `book/src/arm/limits.md` | "Checking against imaging": three comparisons become four. A new bullet says the mean bones are built, the atlas is 4.4–4.7 % shorter, and the swap is staged, not made. "Not yet compared" no longer lists the bones' shapes. |
| `book/src/appendix/glossary/arm.md` | 28 new terms, listed in section 3. "Mean shape" and "Shape mode" now cover bones as well as muscles. |
| `book/src/appendix/glossary/joints.md` | "Hounsfield unit (HU)", which `joints/fitting-to-ct.md` explained but the glossary lacked. |
| `docs/plans/accurate-arm-baseline/book-pass-numbers.md` | "From B1": every number, with its report and section. |

**Credit.** The chapter has a credit box for MULTIS, in the registry's `credit` and `credit_for` wording, with the changes named: segmented, meshed, template-fitted and averaged. It also carries the US Army MRMC award W81XWH-15-1-0232 disclaimer that `acknowledgements.txt` asks for. The box links to the credits page.

`sources.py render` was run. The generated `appendix/credits.md` already credits MULTIS for the bone meshes and the shape models (`multis-simtk.credit_for`), so the registry needed no change. No BodyParts3D surface is shown. The atlas is cited (`bodyparts3d-2009`) wherever it is compared.

## 2. The chapter

The structure follows `arm/shape-variation.md` and `joints/fitting-to-ct.md`: the question, what the reader will be able to do, the steps, a check against measurement, "Try it by hand", what the model leaves out, a summary and Next. The sections are:

1. **Why replace the atlas bones?** The atlas is one man. Against the nine donors it is ordinary in its lengths, head and width (−0.4 to −0.6 SD) and unusual at the elbow (olecranon −4.0 SD, coronoid +3.7 SD). A table describes MULTIS (9 donors, 4 F, 5 M, 39–65 y, statures 145–198 cm, CT resolution, CC BY 4.0, Cleveland Clinic Foundation), followed by the credit box.
2. **Step 1: segmentation.** HU and the threshold, explained. Why one threshold fails on osteopenic ends, then the seeded watershed in five plain steps, the checks, and the sensitivity to the 200 HU floor. The hand is not resolved. Meshing covers the volume-keeping blur, the 1.3 mm grid and marching cubes. **The handle problem** explains genus and the Euler characteristic (with a cube as the example), the four meshes with handles, and why handles block correspondence.
3. **Step 2: the template fit.** What correspondence is, and the genus-0 template in two passes (the medoid donor, then the pass-1 mean). Placement by ISB frames and landmarks; the four terms of the fit in words; the falling smoothness weight; why the fit removes the handles. A table of surface distances against the 0.65 mm criterion. Folded triangles: where they are, what was tried, and the reading.
4. **Step 3: generalised Procrustes,** introduced as "line the shapes up, then average". **Worked example 1** averages two 300 mm toy bones turned 90°: unaligned they give 212.1 mm, aligned 300 mm. Form against shape uses toy bones of 280 and 320 mm, and centroid size is defined.
5. **Step 4: PCA,** introduced as "the main directions in which the shapes differ". **Worked example 2** takes three toy bones (L, W) through their variances and covariance to the closed-form 2 × 2 eigenvalues: λ 101.03 and 2.97 mm², θ 5.9°, 97.1 %. A table follows with the real form-mode shares, mode 1 as size (|r| 1.00 with centroid size, 0.91 with stature), mode 2 small, and the size-free shares.
6. **Step 5: how many modes.** Compactness, leave-one-out and specificity in plain words; the leave-one-out table; the 5 % rule (at most 3), giving 2 form modes per bone and 3 / 1 / 0 shape modes. The rule is said to be a choice (humerus mode 4, 21.5 %). The kept metadata is mentioned, and the chapter says personalisation is not built.
7. **What the mean bone gets right:** a 12-row like-for-like table (donors, mean bone, atlas).
8. **What averaging blunts:** the ulnar styloid (the worked example's effect, with the moral "a rule's reading on a mean shape is not the mean of the readings"), the notch arc reading about 6° low on surfaces, and the radial styloid (fragile, not yet explained). It says only the mean, 004's mesh and the fits of 004 and 008 were measured.
9. **The atlas against the mean bone:** 4.4–4.7 % shorter; areas 10 / 27 / 15 % smaller; 1.1–2.0 mm apart once scaled and aligned. Shorter is not wrong (−0.4 SD), and the donors are about 4 % longer than `hong2021`'s stature proportions predict.
10. **What stage 3 will do:** nothing is swapped, followed by the five planned steps from `ownmesh-stage2.md` section 6. Sex weighting and size are named only as choices pending the owner's decision, with no options or arguments given.
11. **Try it by hand** (five exercises), **What this model leaves out**, **Summary**, and Next to `bone-bending.md`.

There is no `<kenoma-lab>` tag: building a lab needs WebAssembly. Proposed labs are in section 4.

## 3. Glossary terms added

`glossary/arm.md`: centroid size; compactness (of a shape model); correlation coefficient; correspondence; covariance; Euler characteristic; folded triangle; form (of a bone); generalised Procrustes analysis; genus; handle (of a surface); landmark; leave-one-out error; marching cubes; medoid; mesh (of a surface); mode score; osteopenic; Procrustes alignment; seed (in segmentation); segmentation; shape (size removed); specificity (of a shape model); surface distance; template (of a shape model); threshold (in a scan); variance (in statistics); watershed. Widened: mean shape, shape mode.

`glossary/joints.md`: Hounsfield unit (HU).

This covers `book-pass-numbers.md`'s glossary items from own-mesh stages 1 and 2: watershed, marching cubes, Euler characteristic, correspondence, Procrustes alignment, principal component (mode), and leave-one-out. GH (the glenohumeral rotation centre) is not used in the chapter, so it was not added; it is still missing from the glossary.

## 4. Proposed labs (not built; they need WebAssembly)

Listed in order of value to the reader.

1. **`bone-shape-modes`: a shape-mode slider.**
   - **What it shows:** the mean humerus, ulna or radius (`models/imaging/multis-invitro/shape/<bone>_mean.ply`) with sliders for form modes 1 and 2 in SD units (−3 to +3). The modes are the committed +1 SD displacement columns `m1x`–`m2z`. The nine donors' scores appear as ticks on each slider (`shape_model.json`, scores), with sex, age and stature on hover.
   - **Readouts:** the extent along the bone's long axis (M1, or H1 for the humerus), the RMS movement from the mean, and the share of variance of each mode.
   - **Toggle:** the atlas bone, aligned as in `compare_atlas.py`, with BodyParts3D attribution on the canvas and a MULTIS credit line.
   - **Exercises:** move mode 1 and watch everything grow together; find the donor whose score is nearest zero; note that mode 2 at ±1 SD moves the surface by about 1 mm.
   - **Size:** the mean files are 0.3–0.9 MB each, so loading one bone at a time is enough.
   - **Test it would need:** the slider at 0 reproduces the mean's M1 (323.9 / 266.2 / 248.6 mm) within the lab's sampling error, and at +1 SD the RMS movement equals 11.7 / 7.9 / 8.3 mm.
2. **`procrustes-average`: why alignment matters.** Two or three toy two-point bones of adjustable length, with an angle slider between them.
   - **Shows:** the unaligned mean and the aligned mean side by side.
   - **Readouts:** the unaligned mean's length, 212.1 mm at 90° and 259.8 mm at 60° for 300 mm bones (worked example 1 and exercise 2), and form against shape (a size toggle).
   - **Ties in the styloid:** a variant with nine tip points scattered round a head, using the donors' US landmarks in their ulna frames from `tools/research/ownmesh1/out/d<donor>_measure.json`. It shows their mean falling inside the rule's 3 mm dome core.
   - **Test:** pure arithmetic.
3. **`pca-two-numbers`: modes from a cloud.** Draggable points in the (L, W) plane, with the covariance ellipse, both mode directions, and λ1, λ2, θ and the shares as readouts.
   - **Opens on** worked example 2: 101.03 / 2.97 mm², 5.9°, 97.1 %.
   - **Exercise 4:** move B to (320, 64) and read 99.0 %.
   - **Test:** the closed-form values.
4. **`shape-model-modes-kept`: the leave-one-out rule.** Leave-one-out error against the number of modes for each bone, form and shape (`shape_model.json`).
   - **Controls:** the rule's threshold (default 5 %) and its cap (default 3). The modes kept update live, so the reader sees that 2 / 2 / 2 is a consequence of the rule, and that the humerus's mode 4 would be kept by a different rule.
   - **Test:** the defaults reproduce 2 / 2 / 2 and 3 / 1 / 0.
5. **`euler-handles`: counting handles.** A small mesh, a cube and then a cube with a tunnel, with live V, E, F and χ. A second panel shows one donor's mesh with a handle (humerus 007 or 009) beside its fitted template (χ = 2).
   - **Data:** the donor meshes are committed (0.6–1.4 MB each).
   - **Test:** χ = 2, 0, 2 on the three.

## 5. What is left for later passes

- **A chapter-number test.** Read the chapter's numbers from `shape_model.json` and the two `out_tables.txt` files. The model's tests cannot pin them, because the bones are not swapped.
- **When stage 2's remaining measurements run** (`ownmesh-stage2.md` section 8: the other donors' fits and meshes), update "What averaging blunts" and the "Only the mean bone…" sentence. Do the same if `--check` confirms or changes the committed files.
- **When stage 3 lands,** rewrite "What stage 3 will do" as what was done. Update `joints/fitting-to-ct.md` (its corrections apply to the atlas bones), `arm/limits.md`, and the statement that the model uses the atlas bones.
- **When the owner answers the two pending questions,** the chapter can say which weighting and size the default bone takes. Until then it names them only as pending.

## 6. Checks

- `python3 tools/book/sources.py check`: 2,332 sources ok (before the final merge; rerun after it, section 7).
- `python3 tools/book/sources.py render`: ok. The generated credits page credits MULTIS for the shape models.
- `mdbook build book`: built. The new chapter and the glossary have no KaTeX errors, and every link in the new chapter resolves to a page that was built.
- **Not run:** the full book build (`./book/build.sh`) and labcheck. The lead runs them later. No workspace tests and no cargo.

## 7. Final merge

`feature/accurate-arm-baseline` was merged again before hand-back. It brought in book lane B2. The only conflicts were in `execution-ledger.md` and `book-pass-numbers.md`, both from appended sections, and both sides were kept. B2 left no glossary term that duplicates one of B1's. After the merge, `sources.py check` reported 2,332 sources ok, and `mdbook build book` built with no KaTeX errors in the new chapter.
