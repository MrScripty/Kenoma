# Book lane W3: the forearm's rotation and the passive elbow

Written 2026-11-28 by book-writing lane W3, on `worktree-agent-a9698dda717b568eb`, from `main` fast-forwarded to `feature/accurate-arm-baseline` (`87eb86c8`). Low-resource mode (`local/agent-briefs/writing-common.md`): no cargo, no Rust binaries, no workspace tests, no `./book/build.sh`, no labcheck. No helper agent was used.

**Read:** `joints/real-elbow.md`, `joints/fitting-to-ct.md`; joint rounds 9 to 19; `carpus-round4.md`; `r29a-passive-muscle.md`; `book-pass-2026-11-28.md`; the relevant `book-pass-numbers.md` sections; the tests `real_elbow_round17/18/19.rs` and `carpus_round4.rs` (names and assertions only); `tools/research/jr17/out_olecranon_contact.txt`; `radial_play.rs`'s header; `elbow-spec.toml`'s capsule and play notes.

## 1. What was written

| File | What |
|---|---|
| `book/src/joints/forearm-rotation.md` (new) | "The forearm turns: the radius around the ulna". The two radio-ulnar joints and the forearm axis; a worked example (the radial head's orbit, $2e\sin 78.5°$); the evidence round by round, told as what each rig showed was missing: the axial slide and its derived spring (round 9–10), the membrane from Noda's footprints and Skahen's angle, with the "narrow atlas" explanation withdrawn on CT (rounds 10–11), the bands that run the other way and prevalence weighting, and Solitro's rig mounted unlike its specimens (round 11), counting the ring once (round 12), the pivot at the DRUJ (round 13), the lax DRUJ with `orbay2021` and `lamas2023` and their cautions (round 14), the play's fits and the flat misfit (rounds 16–17); the DRUJ's cartilage, the refitted axis, the clearance 0.95 + 1.28 = 2.23 mm (derived), and why the seat waits for CT-derived bones (rounds 17–19); ulnar variance read in unlike and like frames and the ulna's shortening (rounds 11–16); ECU's groove and the new failing test against `loren1996`, with the likely cause (carpus round 4); a check table and what the model leaves out. |
| `book/src/joints/passive-elbow.md` (new) | "Why a relaxed elbow resists: capsule, bony stop and passive muscle". Hyperextension, the moment–angle curve, rest angle, passive stiffness, the strain at $F_0$; a worked example (Chen's curve at 10°, the residuals of the model's moment and stiffness); the olecranon stop and **a table of its readings**; the anterior capsule (analogue stiffness, the upper-bound test, the pooled 1.12 mm as R29a's proposal, not built); `RelaxedMuscles::Passive` as a staged option, passing `chen1986` and the rest angle and failing the stiffness (2.66 against 0.96 ± 0.40; pooled 1.06 ± 0.34); R29a's curve search (`persad2021` predicts 0.29); the triceps' slack length as the missing measurement and why it is not calibrated. |
| `book/src/joints/fitting-to-ct.md` | "Straightening the elbow" corrected (section 2). |
| `book/src/joints/real-elbow.md` | Only its **Next** link, now to the new chapter (the part's order). |
| `book/src/SUMMARY.md` | Both chapters after `real-elbow.md`. |
| `book/src/appendix/glossary/joints.md` | 20 terms (listed in `book-pass-numbers.md`, "From W3"), kept in alphabetical order. |
| `reference/sources/book-w3.toml` (new) | `orbay2021` (read "abstract": its values rest on the quoted text joint round 14 read; the book pass had found the abstract does not print them, and the note says so) and `fu2009` (read in full by joint round 10); both checked against Crossref. |
| `docs/plans/accurate-arm-baseline/book-pass-numbers.md` | "From W3 (forearm and passive elbow)": every number with its report, section or test. |

## 2. The stop's angle, reconciled

Traced from the reports and the committed script output; nothing was guessed.

| Number | Reading | Build | Source |
|---|---|---|---|
| **4.65°** | bone meets bone, the ulna turned **rigidly on the hinge** from 12.01° (least bone space, olecranon tip to humerus) | joint round 17's `olecranon_contact.py`, on the extended olecranon; geometry unchanged since (`book-pass-numbers.md`, round 18 item) | `tools/research/jr17/out_olecranon_contact.txt`; `joint-round17.md` section 3 table |
| 1.58° | the same rigid turn, where the tip's 0.78 mm cartilage would touch | the same | the same file ("the tip's layer (0.78 mm) meets the humerus at −1.58 deg") |
| **5.2°** | the stop **first carries force** (> 0.01 N), flexion held in 0.2° steps, every other freedom free, muscles slack | joint round 17, no anterior capsule in the default | `joint-round17.md` sections 1 (summary) and 3; the book pass's re-run of the same test read 5.4° (`book-pass-numbers.md`, round 17 "Done" note) |
| **3.6°** | the same test | joint round 18 on: anterior capsule in the default, each pose started from the last balance (the two causes not separated) | `joint-round18.md` section 2; `real_elbow_round17::the_olecranon_meets_its_fossa_a_few_degrees_beyond_straight` |
| about 4.3° (5.1° as drawn) | least space by an earlier script, before the contact element | joint round 16 | `joint-round16.md` section 3 |

**`fitting-to-ct.md` was not wrong in its number but compared the wrong reading.** It gave 4.65° as "bone meets bone" and set it inside `cdc-normal-rom`'s 3.85 ± 4.85°. Joint round 17 judged that the like-for-like reading is the first force (the examiner's hard end feel), and the test compares that. The bullet now says: 4.65° on a rigid hinge (the layer at 1.58°), first force at 3.6° (5.2° before the capsule), and the force reading is the one compared. `real-elbow.md` already quoted 3.6° as the first force and needed no change. `passive-elbow.md` carries the table.

**One thing untraced:** why, with the other freedoms loose, the tip first loads beyond the angle at which its layer would touch on a rigid hinge (3.6° against 1.58°). No report breaks it down; the chapter says so rather than explaining it.

## 3. Found while writing (for the lead)

1. **`joints/real-elbow.md` quotes Kahmann's rig at 63.4 %.** `joint-round18.md` section 4 gives 63.2 % after the anterior capsule (63.4 % was joint round 17's). The book pass's done-notes for round 18 do not list the rig table as re-run. `forearm-rotation.md` quotes 63.2 % from round 18; the Stage 4 table should be re-measured.
2. **`joints/real-elbow.md`, "What this model leaves out", says "There is no capsule and no bony end stop."** That is true of the atlas elbow the labs build, and no longer of the seated elbow (stop since round 17, anterior capsule since round 18). The bullet could say which elbow it means. Not edited: it is not this lane's chapter.
3. **`orbay2021` was unregistered** while the default DRUJ uses its values. Registered here, with the caution in its note; its full text is still wanted to settle units and angles (already a data request through joint round 14).
4. **The stiffness test still uses `wiegner1986` alone** (0.96 ± 0.40). R29a's pooled 1.06 ± 0.34 is a proposal; the chapter gives both and says which the test uses.
5. **The capsule's 1.12 mm is a proposal**, not built: `elbow-spec.toml` still has 1.3 mm. The chapter says so.

## 4. Proposed laboratories (not built; they need WebAssembly)

1. **Turn the forearm** (forearm chapter). Slider: forearm rotation from 85° supination to 76.9° pronation. Readouts: the DRUJ's bone space, the ulnar head's place on the notch, the contact force. Choices: joint round 16's axis or the refitted axis; clearance 0, 1.49 or 2.23 mm. Plot: the three against rotation. Teaches why a 2.7 mm spread forced the axis refit, and what the clearance stands for. Data: `real_elbow_round17::druj_contact_through_rotation`, `tools/research/jr16/out_druj_rotation*.txt`.
2. **A head that orbits** (worked example). Sliders: offset $e$ (0–1.5 mm) and arc (100–180°). Readout: the chord, with markers for `kim2011`'s 1.17 mm and `baeyens2006`'s 1.96 ± 0.24 mm. Small enough to be pure arithmetic in the lab.
3. **Counting a restraint once** (forearm chapter). Biewener's 40 N on the radial head with three builds: ring whole and bands on (round 11), net ring (round 12), pivot and refitted ring (round 13). Readouts: the head's travel against 1.5 / 0.7 / 1.6 mm, and a bar of what the ring and each band carry. Teaches the double count and why the pivot gave each band its anatomical share.
4. **ECU through the turn** (forearm chapter). Plot: ECU's deviation lever against rotation, model against `loren1996`'s three points; toggle the held point over the styloid (before carpus round 4) or in the groove. Teaches the failing test and why halving the swing did not reverse the trend. Data: `carpus_round4.rs`.
5. **Beyond straight** (passive chapter). Plot: the moment–angle curve from 0° to 15° beyond straight, with `chen1986`'s mean and ±2 SD band; layers switched on in turn: bone only, plus the anterior capsule (analogue or `capsule_lead`), plus the relaxed muscles' passive pull. Markers at the stop's readings (4.65° rigid geometry, 3.6° first force) and `cdc-normal-rom`'s 3.85°. Data: `real_elbow_round18::passive_hyperextension_survey`, `real_elbow_round19`.
6. **Rest and stiffness** (passive chapter). Choice of passive curve (today's, `persad2021`'s, FCU fascicles, a strain-at-$F_0$ slider marked "not measured"). Readouts: the rest angle against `wiegner1986`, the stiffness against 1.06 ± 0.34, and each muscle's share. A notice when the slider is used to pass: "this is a calibration". Teaches why the project leaves the test failing. Data: R29a's `r29a_passive.py` table (hinge reading), or a full-balance run.

## 5. Checks

- `python3 tools/book/sources.py check`: 2,259 sources ok (after adding `book-w3.toml`).
- `python3 tools/book/sources.py render`, then `mdbook build book`: built, no warnings beyond mdbook-katex's version notice and the search index size. A first build found two KaTeX failures (`\text{N·m}`), fixed to `\text{N}\cdot\text{m}`. Lab widgets are absent in this build, as expected.
- **Not run (by the brief): the full book build (`./book/build.sh`), labcheck, and any cargo build or test.** The lead runs them later.

## 6. Sources

| Id | Registered here | Read |
|---|---|---|
| `orbay2021` | Orbay J et al. (2021). J Hand Surg Am 46(9):816.e1–816.e7. doi:10.1016/j.jhsa.2020.12.014 | abstract (values from quoted text, joint round 14) |
| `fu2009` | Fu E et al. (2009). J Hand Surg Am 34(7):1261–1268. doi:10.1016/j.jhsa.2009.04.025; PMC2730984 | full (joint round 10) |

Every other id cited in the two chapters was already registered.
