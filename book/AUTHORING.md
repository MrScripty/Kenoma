# Writing chapters and laboratories

The book teaches the mathematics of a muscle, tendon, ligament and skeleton simulator to a reader with school algebra and no background in anatomy or mechanics. `src/rigid/force.md` is the model chapter; `crates/biomech_labs/src/labs/rigid/` holds the model laboratories.

## The reader

A capable adult who is new to the subject: a programmer or technical artist. They read in order. They have not seen any term until the book defines it.

## Chapter shape

Every chapter follows the same order.

1. **The question.** One plain question the chapter answers, then two or three sentences on why a body simulator needs the answer, and one sentence saying what the reader will be able to do by the end.
2. **The idea, in small steps.** Start from something the reader has felt or seen. Introduce one thing at a time. Each formula is followed by the same statement in words.
3. **A worked example** with numbers, small enough to check by hand.
4. **Try it.** The laboratory, followed by numbered steps. The first step reproduces the worked example. Later steps ask the reader to predict a result before trying it, and say what they should see.
5. **Check against measurement**, when published data exists: say what was measured, by whom, and how the model compares.
6. **What this model leaves out.** A short list, each item pointing to the chapter that adds it.
7. **Summary.** Three to five bullets.
8. **Next.** One sentence leading to the next chapter.

## Rules for the text

- Define every technical term where it first appears, in bold, in one sentence. Add it to the part's glossary file in `src/appendix/glossary/`.
- Give every symbol its meaning and unit when it first appears.
- Use the same word for the same thing throughout the book.
- Write full sentences in plain words. Prefer a concrete example to an abstract statement.
- Show derivations step by step. Do not write "it can be shown".
- Say what something is. Do not list what it is not, except in the "leaves out" section.
- The text is about the subject only. Do not mention tests, proofs counts, build steps, branches, earlier editions, or work still to be done. Do not leave instructions to an author in the text.
- Mathematics is written with `$…$` inline and `$$…$$` on its own line.
- Cross-references are ordinary Markdown links to the other chapter's file.

## Citations

- Any fact, formula or number taken from the literature links to its source: `[Author year, section](../appendix/sources.md#source-id)`.
- Source ids are registered in `reference/sources/*.toml` (format in `reference/sources/README.md`). Register a source only after fetching it, or its bibliographic record, and confirming the details. Never cite from memory. Each entry records in `read` how much of the source was actually read (`full`, `abstract`, `registry` or `not read`); a claim in the text may go no further than what was read.
- `python3 tools/book/sources.py check` must pass.

## Laboratories

A laboratory is a small live model that makes one idea visible. It is written in Rust in `crates/biomech_labs/src/labs/<part>/`, registered in that part's `mod.rs`, and embedded with `<kenoma-lab name="…"></kenoma-lab>`. The browser viewer and the desktop application both draw it from its description, so a lab contains no drawing code.

Design rules:

- **One idea per lab.** If a chapter has two ideas, it has two labs.
- **The scene shows the idea.** Every object and every arrow in the scene has a label with its value and unit. Lengths are shown against a numbered ruler, angles with an arc. Nothing is decoration.
- **Physics comes from `crates/biomech`.** A lab sets up a model and reads results; it does not reimplement mechanics.
- **Defaults reproduce the chapter's worked example.**
- **Control ranges keep the model valid.** If the model can leave its valid range while running, the lab stops and says why in its notice.
- **Compare.** Where an exact solution or published measurement exists, plot it beside the model (`SeriesKind::Exact` or `SeriesKind::Measured`, the latter with its source id).
- **Name what is left out** in the lab's summary sentence.
- Labs start paused.
- **Rigid surfaces are sent once.** A surface that only moves, such as a bone, is listed by the lab's `assets()` as a named `MeshAsset` in its own frame, and each frame places it with `Item::Asset` (origin, axes, scale and role). Both viewers build it once and move it. `Item::Mesh`, which carries every corner in every frame, is for surfaces that change shape.
- **A scene that moves about keeps itself in view.** The description's camera suits a scene that stays in one place. A lab whose scene does not, such as a whole limb in any pose, returns from `view()` the camera that fits what it draws now, in the field of view `FIELD_OF_VIEW_DEGREES` of `view.rs`. Both viewers glide to that camera and keep whatever the reader has turned or zoomed. Most labs keep the default, `None`.

Every lab has tests in `crates/biomech_labs/tests/`: one reproducing the chapter's worked example through the lab's readouts, and one checking the model against an independent result (a closed-form answer, a conservation law, or published data). The shared tests in `tests/labs.rs` already check that each lab describes itself consistently, rejects bad input and cites registered sources.

## Build and check

```sh
./book/build.sh                         # writes target/book
node tools/labcheck/labcheck.mjs        # loads and exercises every lab in headless Chromium
cargo test -p biomech_labs
cargo clippy --workspace --all-targets
```

`build.sh` needs `mdbook`, `mdbook-katex` and the `wasm-bindgen` CLI at the version pinned in `Cargo.lock`. They can be installed into the git-ignored `.tools/cargo` with `cargo install --root .tools/cargo --locked <tool>`.
