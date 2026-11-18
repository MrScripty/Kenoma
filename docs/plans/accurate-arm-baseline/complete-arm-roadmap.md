# Roadmap to the complete arm

**Goal (owner, 2026-11-18):** a complete, anatomically accurate simulated arm, fully backed by cited medical research.

Every tissue passes through seven stages:

1. **Research:** a cited report with subject metadata and reproducible scripts.
2. **Model:** geometry and constants in `models/arm/`, each value with a source.
3. **Simulation:** in the tissue solver, as a toggle until it is proven, then a default.
4. **Validation:** tests against measured targets. Failures are recorded as failures.
5. **Labs:** Rust/WASM laboratories in the book.
6. **Proofs:** Lean statements where a property can honestly be proved.
7. **Chapter:** a book chapter that teaches the principle and the evidence.

Status key: ✓ done · ◐ partial · ○ not started · ▶ running now.

## Status by tissue (2026-11-18)

| Tissue | Research | Model | Simulation | Labs | Proofs | Chapter |
|---|---|---|---|---|---|---|
| Rigid skeleton (thorax, humerus, ulna, radius, hand as one body) | ✓ | ✓ | ✓ | ✓ | ◐ | ✓ |
| Bone as a tissue (cortical, trabecular, marrow, periosteum, entheses) | ▶ R18f | ○ | ○ (rigid) | ○ | ○ | ○ |
| Scapula, clavicle, carpals as moving bodies | ▶ R18c, R18d | ◐ volume geometry | ○ | ○ | ○ | ○ |
| Line muscles, 45 from shoulder to wrist | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| 3-D muscle, the 9 elbow muscles | ✓ | ✓ | ✓ | ◐ | ◐ | ✓ |
| 3-D muscle, the other ~36 shoulder and forearm muscles | ✓ r14k | ◐ volume labels | ○ | ○ | ○ | ○ |
| Hand intrinsic muscles, finger joints, extensor hood | ▶ R18e | ○ | ○ | ○ | ○ | ○ |
| Tendons and aponeuroses | ✓ | ✓ | ✓ (Prony damping) | ◐ | ◐ | ✓ |
| Tendon sheaths, paratenon, retinacula, pulleys | ▶ R18g (+ R18d, R18e) | ○ | ○ | ○ | ○ | ○ |
| Elbow ligaments and capsule | ✓ | ✓ | ✓ (joint labs, seated elbow) | ✓ | ◐ | ✓ |
| Elbow cartilage | ✓ | ✓ | ✓ | ✓ | ◐ | ✓ |
| Shoulder joints: capsule, GH ligaments, labrum, cartilage, AC/SC | ▶ R18c | ○ | ○ | ○ | ○ | ○ |
| Wrist, DRUJ, TFCC, carpal ligaments, interosseous membrane | ▶ R18d | ◐ IOM label | ○ | ○ | ○ | ○ |
| Deep fascia, septa, aponeurotic sheets | ✓ r14g, r14g2 | ◐ volume label | ◐ (membrane variants; sliding sleeve queued) | ○ | ○ | ◐ |
| Intermuscular filler (loose connective tissue) | ✓ r14f, r14i | ◐ volume label | ○ | ○ | ○ | ○ |
| Bursae | ✓ r14e | ○ | ○ | ○ | ○ | ○ |
| Fat: subcutaneous, axillary, elbow fat pads | ✓ r14f | ◐ volume labels | ○ | ○ | ○ | ○ |
| Skin | ✓ r14h | ◐ volume label | ○ | ○ | ○ | ○ |
| Nerves and neurovascular bundles | ▶ R18a | ○ | ○ | ○ | ○ | ○ |
| Arteries, veins, lymphatics | ▶ R18b | ○ | ○ | ○ | ○ | ○ |

## Order of building

Each step lists what it waits for. Agents work in worktrees. The lead merges in this order to avoid clashes in shared files (`tissue_arm.rs`, `arm_volume`, `coupled.rs`).

1. **P18, the volume-surface moment discrepancy.** Running.
2. **Tissue round V1 on the volume surfaces:** the sliding fascia sleeve; the aponeurosis membrane; the triceps shared sheets; the common tendon as one label; the articularis capsule ties; the filler minimum round neurovascular bundles; fascia and skin as membranes. Waits for P18.
3. **Filler, fat and fat pads as simulated solids** (r14f, r14i). Waits for V1.
4. **Skin and subcutaneous fat**, stage S1 (r14h), with an IPC barrier for impacts and outside contact. Waits for step 3.
5. **3-D forearm muscles,** from volume labels to simulated bodies, in groups: the superficial flexors, the deep flexors, the extensors, then supinator and pronator quadratus. Waits for V1. The interosseous membrane follows R18d.
6. **Tendon sheaths, retinacula and bursae** as sliding interfaces and pulleys (r14e, R18g). Waits for step 5.
7. **Wrist and carpus:** carpal bodies, the DRUJ/TFCC and the carpal ligaments (R18d). Waits for step 5. This addresses the wrist-strength failure.
8. **Shoulder girdle:** moving scapula and clavicle, GH capsule, ligaments, labrum and cartilage, AC/SC (R18c); then 3-D shoulder muscles. Waits for steps 2 and 5. This addresses the supraspinatus failure.
9. **Hand:** first the minimum needed for grip, then the intrinsic muscles, finger joints, extensor hood and pulleys (R18e). Waits for step 7.
10. **Nerves and vessels:** first as passive tethered bodies in the filler, then pressure loads and the mass of blood (R18a, R18b). Waits for step 3.
11. **Bone as a tissue,** where R18f shows elastic bone changes results; entheses at the attachments. Independent of the other steps.

**Runs alongside:**
- the solver round on halved-move searches;
- the re-timing of the P3/P11/P16 figures;
- the stress viewer republished from the new recording;
- the elbow follow-ups (R18h, then a joint round 5).

**For each step,** a book agent writes the chapter, labs and proofs once the model's behaviour is settled. Chapters follow the existing parts: `book/src/tissue`, `joints`, `interfaces`, `arm`.

## Rules carried by every round

- Values come from research. Where research is silent, a value is derived from simulation plus known values and labelled as derived.
- Anchorage and sliding regions must match the anatomy.
- New techniques are toggles until they are proven.
- Research scripts are reproducible, in `tools/research/<round>/`.
- GPL-licensed tools may be used offline; only their outputs are committed. Prefer Apache-compatible tools.
- Licence rules for sources are in `docs/plans/accurate-arm-baseline/data-requests.md` and the memory notes.
