# R13c: how neighbouring tissues in the arm are joined and slide, and how the model should represent it

Research round R13, topic c. Written on 2026-11-17 by one delegated research task. During the task the owner added a scope item: evaluate a shared-surface (conforming multi-domain) model as an alternative method. It is answered in section 6.

**Why this was asked.** The tissue arm treats neighbouring muscles, and muscle against bone, as separate bodies that come into and out of contact. By the coordinator's account, about half the solver's Newton iterations go into moving surface points between touching and not touching. The owner points out that real anatomy does not work this way. Neighbouring muscles are not separate objects bumping into each other. Connective tissue joins them, and they slide.

**What was done.**
- Nothing was built. No code, book, plan, issue, ledger, specification or registry file was changed. No cargo was run.
- Arithmetic marked "computed here" was done by hand or in a few lines of Python in the session's scratch directory.
- This report builds on:
  - R12b's interface table (`r12b-membranes-tendons-contact.md`, sections 3.5 and 4);
  - R10a section 6 and R9/R9b on fascia and fat;
  - the contact code in `crates/biomech/src/tissue/` (`contact.rs`, `mesh_contact.rs`, `surface_contact.rs`, `layer_contact.rs`, `tie.rs`, `attached.rs`).
- It does not repeat what those reports hold. It adds data on the gliding layers, the lubricant, the shear of loose connective tissue and force sharing between muscles; a quantified sliding demand for the arm's own pairs; a tangential law; and the shared-surface evaluation.
- Damping inside tissues is R13b's topic. The semismooth Newton contact solver is P7's work. Both are referred to only where they meet this topic.

**Labels.** As in `r10a-connective-tissue.md`:

| Label | Meaning |
|---|---|
| `full` | The methods and the parts the numbers come from were read. |
| `partial` | The named sections were read. |
| `abstract` | Only the abstract was read. Its numbers are leads, not model inputs. |
| `record` | Only the bibliographic record, sometimes with a search summary, was checked. Nothing is taken from it except that the work or method exists. |
| "As quoted" | A number read in one paper and attributed by it to another. |
| "Computed here" | This round's arithmetic. |
| **(judgement)** | A reading of the evidence that no single source states. |

Existing registry ids are in `code font`. New sources carry a proposed id and are listed in the Sources table at the end.

## Corrections (reproducibility check, 2026-11-17)

A rerun of this report's "computed here" arithmetic (`reports/reproducibility-r13-r14.md`) gives the values below. The text that follows is kept as written; read these values in place of the printed ones.

| Where | Printed | Recomputed | Checked by |
|---|---|---|---|
| summary 4, linear-spring shear over 28 mm at 10⁶–10⁷ Pa/m | 26–260 kPa | 28–280 kPa | `tools/research/r13/r13c_sliding.py` |
| §2.2, viscosity ratio at 35 µg/ml | 1.07 | 1.06 (1.0647; rounding) | `tools/research/r13/r13c_sliding.py` |
| §2.2, specific viscosity at 0.35 mg/ml, 6 MDa | 6.3 | 6.24 (rounding; 5 mPa·s unchanged) | `tools/research/r13/r13c_sliding.py` |

## Summary

1. **Inside a healthy limb, no interface between soft tissues opens a void.** Every neighbouring pair of muscles, and every muscle against its fascia, is joined by loose areolar connective tissue. The fascia and the epimysium also carry a hyaluronan-rich gliding layer (`stecco2011ha`, `stecco2018fasciacytes`, abstracts).
   - The pairs slide tangentially and do not separate in the normal direction.
   - Interfaces that genuinely open and close are few:
     - the synovial bursae (bicipitoradial, subtendinous triceps, subcutaneous olecranon);
     - the joint cavity (cartilage on cartilage);
     - skin against the outside world, including forearm against arm in deep flexion.
   - Where a muscle meets bone in the arm, it mostly *arises from* that bone (fleshy origins on the periosteum: brachialis, the lateral and medial heads of triceps, brachioradialis, ECRL; `gray1918`). That is a bond, not a contact. Muscle-on-bone sliding is limited to short stretches near the elbow, and even there the muscle is joined to the capsule or to fat pads.
2. **The sliding is large and differs between pairs** (computed here from `murray2000`'s average moment arms over 20–120° of flexion).
   - Biceps over brachialis: about 28 mm of relative excursion at their distal ends.
   - Brachioradialis beside brachialis: about 58 mm.
   - Triceps heads among themselves: little, because they share one tendon.
   - The 28 mm and 58 mm are 3.5 to 7 of the lattice's 8 mm cells. A permanent interface must therefore allow large slip. Small-slip interface elements and node-to-node springs cannot do it.
3. **What resists the sliding is the loose connective tissue's fibre network, not the lubricant.**
   - Fascia holds 6–35 µg of hyaluronan per gram (`fede2018`). By Cowman et al.'s viscosity relations (`cowman2015`, partial), that is a fluid of about 0.7–5 mPa·s.
   - Its viscous shear is then 0.4–15 Pa at physiological sliding speeds over a 20–100 µm film (computed here). That is negligible against muscle stresses.
   - Loose connective tissue itself is linear and viscoelastic in tension: equilibrium modulus 2.75 kPa, instantaneous 4.77 kPa, time constants about 2–4 s and 30–110 s (rat subcutis, `iatridis2003`, abstract).
   - The rat intermuscular pathway's lumped stiffness falls with displacement: 240, 172, then 144 mN/mm over 0–3 mm (`bernabei2016`, Table 1 read now).
4. **A linear tangential spring cannot be right over the sliding the arm needs** (computed here).
   - Spread over plausible areas and thicknesses, both data sets give an interface stiffness of about 10⁶–10⁷ Pa/m.
   - Over 28 mm that would mean 26–260 kPa of interface shear. That is comparable to the biceps' peak fibre stress, and it contradicts the small force passed between healthy human muscles under passive conditions: at most 0.1 % of MVC between FPL and FDP (`diong2019`); 1–6 % estimated for the triceps surae (`finni2023`, full review, as quoted from Tian et al. 2012 and Hoang et al. 2005).
   - Recommended tangential law: a **saturating elastic shear**, τ = τ_max tanh(k_t δ / τ_max). It is stiff for the first millimetre or so and bounded beyond.
   - k_t is about 10⁶ Pa/m and τ_max about 10²–10³ Pa **(judgement, bounded by the data above; no human measurement exists)**. Frictionless and bonded runs bracket the uncertainty.
5. **Permanent interfaces remove the on/off switching but not the re-pairing.**
   - A non-separating (tied-normal) law is an equality constraint. It has no active set, it pulls as well as pushes, and its energy has a continuous Hessian through g = 0.
   - Because slip is tens of millimetres, the point opposite each quadrature point must still be re-found as the surfaces slide (closest-point projection, as `mesh_contact.rs` does today). The matrix pattern still changes, but only as points cross triangles, not as they touch and part.
   - For P7: an equality needs no semismooth Newton (its complementarity function is just g). P7's machinery can be kept for the few genuine unilateral contacts.
   - For P5: if the projection is evaluated inside the energy rather than frozen between solves, the interface is a true potential, and the trapezoidal rule's failure mode goes away **(judgement; to be measured)**.
6. **Shared-surface (conforming multi-domain) models (section 6).**
   - Recommended: the *interface* should be one shared surface. That gives one set of triangles and quadrature points, built from a gap-free, overlap-free labelled volume in which the space between muscles is filled with a loose-tissue or fat material.
   - Not recommended now: replacing the embedded hex lattice by a conforming tetrahedral mesh.
     - Conforming meshes give exact shared nodes for bonded interfaces and direct tractions.
     - But sliding interfaces still need duplicated nodes and large-slip mortar pairing.
     - The arm's mesh would need several times the elements: Saito et al. found conforming to every muscle "prohibitive" and settled on 375,187 tetrahedra conforming only to skin and a muscle envelope (`saito2015`, partial).
     - The project would also lose its hex lattice, mean dilatation and multigrid.
   - The embedded route keeps all of that and gives the same interface. Each body's lattice carries its side of the shared surface: a tie for bonded, a tied-normal, saturating-tangential law for sliding.
   - Meshing tools usable in an Apache-2.0 project:
     - **without copyleft concern:** Cleaver (MIT), fTetWild (MPL-2.0, file-level copyleft), `fast-surface-nets` (MIT/Apache-2.0);
     - **only as external offline tools whose output files are data:** CGAL Mesh_3 (GPL-3+), TetGen (AGPL-3), Gmsh (GPL-2+ with linking exceptions), the original TetWild (GPL-3);
     - **with care:** Netgen (LGPL-2.1), especially for WASM.
7. **Recommendation (section 7): an interface table of five laws.**
   - bonded;
   - sliding non-separating, with a tangential law (none, saturating spring, or the spring plus a viscous term);
   - sliding with bounded separation (bursa);
   - unilateral contact;
   - none.
   Every arm pair is assigned one. Sources, parameters and validation tests are given for each.
   - Arm-specific sliding between muscles has **never been measured** (none found). The validation therefore leans on measured skin, fascia and nerve sliding in the arm (`choi2023`, `kulesh2015`, `dilley2003`), calf aponeurosis shear (`bojsenmoller2004`) and thoracolumbar shear (`langevin2011`).
   - A short ultrasound study of biceps–brachialis sliding is the most valuable missing measurement.

## 0. Starting point (read in the code and earlier reports)

**Bodies.** Ten muscle bodies are embedded in 8 mm hex lattices: biceps long and short, brachialis, brachioradialis, pronator teres, ECRL and three triceps heads (`models/arm/tissue-spec.toml`). There are also bones, cartilage and the ligament sheets.

**Interface types in the code:**

| Interface | Module | Law |
|---|---|---|
| Bone | `contact.rs` | penalty with augmented-Lagrangian updates against a signed-distance grid; unilateral |
| Muscle against muscle | `mesh_contact.rs` | closest point on the other body's deformed triangles, side from the winding number, held against frozen planes between solves; unilateral; pressures and planes updated up to 10 times a step |
| Cartilage | `layer_contact.rs` | node-to-segment against a bilinear master grid; unilateral |
| Short head to long head | `tie.rs` | ½kA\|x_a − x_b\|² between material points that coincided in the reference shape; bonded |
| Bound nodes | `attached.rs` | Dirichlet to bone links over attachment footprints |

**Measured costs:**
- P1: contact changes the matrix pattern; 197 of 215 symbolic analyses were redone; 8 extra searches in 12 steps (`p1-solver-performance.md`, via R12b).
- P5: the in-place pressure and plane updates changed the stored energy by 0.3–2.2 J a curl, against at most 0.045 J of tissue kinetic energy. That is why the trapezoidal rule failed (`p5-tissue-dynamics.md`, section 4.2).
- R12b's interface table (section 4) is the base of section 7 here. This round adds data, sliding magnitudes, a tangential law, the bursa law and the shared-surface method.

## 1. Anatomy and histology of the interfaces (question 1)

### 1.1 The layers, outward from a muscle fibre

| Layer | What it is | Thickness | Mechanical role at an interface | Source (depth) |
|---|---|---|---|---|
| Endomysium, perimysium | intramuscular collagen networks | 0.2–1 µm; perimysium 31.6 µm (human FCU) | shear transmission inside the muscle; not an interface | `purslow2020` (full); `debruin2014` via R10a |
| Epimysium | dense collagen sheath of the whole muscle, continuous with the perimysium | about 30–35 µm (rat TA); "epimysial fascia" 0.35 mm by ultrasound (human TA) | the muscle's own surface; carries tendinous expansions where present | `gao2008` (full); `pirri2021crural` (full) |
| Loose areolar (interfascial) connective tissue | sparse collagen and elastin fibres, fibroblasts and fasciacytes in a hydrated matrix; carries vessels, nerves, lymphatics | variable, tens of µm to mm; in the hand a "microvacuolar" network of fibrils 20–100 µm long that reorganise during sliding | **the sliding layer between neighbours**; links them elastically; transmits small forces | `guimberteau2010` (abstract), `guimberteau2025` (full, qualitative), `iatridis2003` (abstract) |
| Hyaluronan-rich gliding layer | a layer of HA between deep fascia and muscle, and within the loose tissue that separates the fibrous sublayers of the deep fascia; produced by "fasciacytes" | films "on the order of tens of microns" (`cowman2015`, partial) | lubricant; its viscosity is low at tissue concentrations (section 2.2) | `stecco2011ha`, `stecco2018fasciacytes` (abstracts); `fede2018` (abstract) |
| Deep (brachial, antebrachial) fascia | 2–3 sublayers of parallel collagen bundles at angles, separated by loose tissue | 0.60–0.81 mm (arm), 0.70–0.72 mm (forearm) in vivo | an envelope that slides over the epimysium; fixed at bone lines; gives origin to the septa and to proximal forearm muscles | `pirri2021` (full), `stecco2008hist` (abstract), `pirri2026` (full) |
| Intermuscular septa | sheets from the deep fascia to the supracondylar ridges | lateral about 1.0 mm | **bonded** to bone and to the fibres that arise from them | `tubbs2009` (abstract), `wegiel2023`, `ferremartinez2023` (full) |
| Paratenon | loose areolar sheath of tendons without a synovial sheath (distal biceps tendon, triceps tendon) | — | tendon gliding of the microvacuolar kind | `guimberteau2010` (abstract); `gray1918` |
| Synovial tendon sheath | two-layer synovial sleeve with fluid; in the arm only round the long head of biceps in the intertubercular groove, continuous with the shoulder joint | — | low-friction sliding | `gray1918` |
| Bursa | a closed synovial sac with a film of fluid | bicipitoradial bursa holds 4 ml when distended, 1.8 × 2.5 cm | sliding **with separation possible**: its walls can part as fluid redistributes | `skaf1999`, `seiler1995` (abstracts) |
| Periosteum, fleshy attachment | outer fibrous and inner cellular layers; fleshy origins of muscle fibres attach through collagen continuous with the periosteum and bone (fibrous entheses) | — | **bonded** | `benjamin2006` (abstract, classification of entheses), `gray1918` |

### 1.2 The arm's neighbouring pairs

Anatomy is from `gray1918` (read in full for the origins and insertions already used in `tissue-spec.toml`) and R10a. The sliding column is computed in section 2.4.

| Pair | Joined by | Behaviour **(judgement unless sourced)** | Can a gap open? |
|---|---|---|---|
| Biceps long and short heads | distal bellies fused; proximally separated by loose tissue | bonded distally (`tie.rs` today); sliding with small slip proximally, more with shoulder motion | no |
| Biceps (deep surface) over brachialis | loose areolar tissue; the musculocutaneous nerve runs in this plane | **sliding, large slip** (about 28 mm in a 100° curl) | no |
| Brachialis on the anterior humerus | fleshy origin, distal half of the anterior humerus and both septa | **bonded** over the footprint | no |
| Brachialis deep fibres over the anterior capsule | some fibres insert into the capsule | bonded or sliding, short | no |
| Brachialis beside brachioradialis and ECRL | loose tissue; the radial nerve runs between them | sliding, large slip (about 58 mm) | no |
| Brachioradialis, ECRL on the supracondylar ridge and lateral septum | fleshy origin | bonded | no |
| Triceps lateral and medial heads on the posterior humerus | fleshy origins above and below the spiral groove; the radial nerve between them | bonded over the footprints | no |
| Triceps heads among themselves | loose tissue; common tendon | sliding, small slip, or bonded **(to be decided by measurement)** | no |
| Triceps medial head over the olecranon fossa | posterior fat pad between, which moves into the fossa in extension and proximally beyond it (`kato2025`, full) | sliding against a deformable fat body | no void; the fat fills it |
| Triceps tendon over the olecranon | subtendinous bursa proximal to the insertion | sliding with separation possible | yes (bursa) |
| Biceps tendon over the radius | bicipitoradial bursa; in full pronation the tendon fills 85 % of the radioulnar space (`seiler1995`, abstract) | sliding with separation possible (bursa) | yes (bursa) |
| Every muscle against the deep fascia | epimysium, HA layer, loose tissue | sliding non-separating, except where expansions insert (bicipital aponeurosis, triceps expansions) or forearm muscles arise (bonded) | no |
| Deep fascia against bone | epicondyles, olecranon, ulnar border, styloids | bonded | no |
| Deep fat against deep fascia | loose gliding plane with sparse oblique deep retinacula (R9b section 2.1) | sliding with a weak elastic tether | no |
| Skin against superficial fat | dense vertical superficial retinacula | bonded | no |
| Skin over the olecranon | thin, filmy retinacula over the subcutaneous olecranon bursa (`francalancia2026`, via R9b) | sliding with large slip; bursa | yes (bursa) |
| Skin against the outside world, and forearm skin against arm skin in deep flexion | nothing | unilateral contact | yes |
| Cartilage against cartilage | synovial fluid | unilateral contact (R8) | yes |

**How many arm interfaces can genuinely separate?**
- Of the roughly 20 interface types above, five can: three bursae, the joint and skin.
- No muscle–muscle pair and no muscle–fascia pair can.
- The tissue arm's "empty space round the bodies" (issue I43) is therefore an absent tissue, not a gap that exists in the arm **(judgement)**.

## 2. Measured properties (question 2)

### 2.1 Shear stiffness, strength and rate dependence of loose connective tissue

| Quantity | Value | Method, subjects | Depth | Source |
|---|---|---|---|---|
| Tensile modulus, equilibrium | 2.75 kPa | ex vivo rat subcutaneous loose tissue, incremental stress relaxation in uniaxial tension; response linear | abstract | `iatridis2003` |
| Tensile modulus, instantaneous | 4.77 kPa | same | abstract | `iatridis2003` |
| Relaxation | two-term Maxwell: τ₁ 3.83 ± 0.15 s, τ₂ 30.15 ± 3.16 s; continuous spectrum 1.86 s to 110.4 s, C 0.25 | same | abstract | `iatridis2003` |
| Shear modulus implied | about 0.92 kPa equilibrium and 1.59 kPa instantaneous, if the tissue is incompressible (G = E/3) | computed here | — | — |
| Lumped stiffness of the intermuscular pathway, soleus to LG + plantaris | 239.8, 171.7, 143.9 mN/mm in the 0–1, 1–2 and 2–3 mm bands (n 7, maximally active); after an implanted mesh induced tissue integration, 550–843 mN/mm | rat in situ, relative position changed ±3 mm; piecewise-linear fit; interface area **not reported** | full (Table 1 read this round) | `bernabei2016` |
| Lumped stiffness of the neurovascular tracts | 0.4–56.6 mN/mm | same | full | `bernabei2016` |
| Largest share of force transmitted | 7.7 % of the LG + PL tendon force (0.51 N at 3 mm); 17.7 % (2.12 N) after tissue integration | same | full | `bernabei2016` |
| Stiffness of epimuscular pathways against in-series muscle | 10–100 times lower | review, rat | partial | `finni2023` (as quoted from Bernabei 2016 and Olesen 2014) |
| Superficial and deep retinacula (fat to fascia) | 0.18 and 0.05–0.13 N/mm per strip of unknown width | human back, 12 cadavers | via R9b | `si2023` |
| Strength of the dermis-to-superficial-fascia septa | 38.5 N (men), 23.3 N (women); specimen size unknown | buttock | abstract, via R9b | `rudolph2019` |
| Strength of loose areolar tissue between muscles | **not found** | — | — | — |

**Reading (judgement).**
- Loose connective tissue is about five times softer in shear than relaxed muscle (`eby2015`'s 5.23 kPa in the spec).
- It relaxes to about 58 % of its instantaneous stress, with time constants of seconds to tens of seconds. So its resistance to a quick curl is up to 1.7 times its resistance to a slow one.
- The rat stiffness falls with displacement. This is the opposite of collagen's usual toe-region stiffening, and fits a network whose links progressively slacken, reorganise or let go **(judgement; the authors attribute the nonlinearity to collagen fibres recruited at different extensions)**.

### 2.2 Lubrication: hyaluronan concentration and viscosity, and why it barely matters for force

| Quantity | Value | Source (depth) |
|---|---|---|
| HA in fascia | fascia lata 35 µg/g, rectus sheath 29, fascia adherent to trapezius and deltoid 6, ankle retinacula 90 | `fede2018` (abstract) |
| HA location | a layer between deep fascia and muscle, and in the loose tissue between the fascial sublayers | `stecco2011ha` (abstract) |
| HA in synovial fluid, for comparison | 2000–3000 µg/ml, average molecular weight close to 6 MDa | `cowman2015` (partial) |
| Intrinsic viscosity | [η] = 0.029 M^0.80 cm³/g. Table 1: 1800 cm³/g at 1 MDa, 7700 at 6 MDa | `cowman2015` |
| Low-shear specific viscosity (Berriaud fit, as quoted) | η_sp = c[η] + 0.42 (c[η])² + 7.77 × 10⁻³ (c[η])^4.18 | `cowman2015` |
| Temperature | specific viscosity of semidilute HA changes 2–3-fold between 25 and 65 °C | `cowman2015` |
| Friction coefficient, rabbit fascia stand-in on PDMS with HA lubricant at 10–20 mg/ml (viscosity 27–1191 mPa·s) | 0.029–0.056; a higher viscosity *raised* the coefficient | `stredanska2024` (full) |

**Computed here.**

1. **Viscosity at tissue concentration.**
   - Take 6–35 µg/g as µg/ml. At 1 MDa, c[η] = 0.035 × 1.8 = 0.063, so η ≈ 1.07 η_water ≈ 0.74 mPa·s at 37 °C.
   - If all the HA sat in a gliding layer making up a tenth of the fascia's mass (an assumption), the local concentration would be 0.35 mg/ml. At 6 MDa, c[η] = 2.7, so η_sp ≈ 2.7 + 3.1 + 0.5 = 6.3 and η ≈ 5 mPa·s.
   - Range: about 0.7–5 mPa·s. That is water to a light oil, two to three orders of magnitude below `stredanska2024`'s test lubricants.
2. **Viscous shear stress.** In a Couette film, τ = η v / h.
   - v: about 28 mm of biceps–brachialis slip in a 0.5 s curl gives 0.06 m/s.
   - h: 20–100 µm.
   - Result: τ ≈ 0.4–15 Pa.
   - Over a biceps–brachialis interface of about 40 cm² (assumed: 10 × 4 cm), that is at most 0.06 N, against a biceps peak force of about 260 N (5.1 cm² PCSA, `murray2000`, × 50.8 N/cm², `saul2015`).
3. **Conclusion.** The lubricant's viscous shear is negligible for the arm's mechanics, by three to four orders of magnitude. The HA's role is to let the fibrous network and the fascial sublayers glide without adhering. The force that crosses a healthy interface is carried by the loose tissue's fibres (section 2.1), not by viscous drag **(judgement)**. R13b's damping inside tissues is the larger term.

### 2.3 Force transmitted between muscles (myofascial, epimuscular)

| Finding | Number | Subjects, method | Depth | Source |
|---|---|---|---|---|
| Passive human, thumb to index | 0.005–0.034 N, at most 0.1 % MVC | 15 adults | full | `diong2019` |
| Passive human, triceps surae | change in soleus force under 5 N; 1–6 % estimated | 15 adults (Tian); review | abstract; partial | `tian2012`; `finni2023` |
| Passive human, quadriceps | "negligible" (Freitas 2019, Héroux 2021, Yanase 2021) | review | partial (as quoted) | `finni2023` |
| Active rat, mono-articular muscle force when a bi-articular neighbour is lengthened | about 10 % of optimal force with all muscles maximally excited; under 1 % passive | review | partial (as quoted: Bernabei 2015, Tijs 2016) | `finni2023` |
| Rat EDL, proximal against distal tendon force | up to 46 % difference; TA + EHL distal force fell about 17 % as EDL lengthened | experiment and FE model with inter- and extramuscular links | abstract | `yucesoy2003` |
| Rat EDL under co-lengthening as in real motion | about 5 % | review | full | `maas2010` |
| Human calf aponeuroses, differential displacement at maximal isometric force | knee extended: MG 12.6 ± 1.7 mm against soleus 8.9 ± 1.5 mm (3.7 mm shear); knee flexed 125°: soleus 9.6 ± 1.0 against MG 7.9 ± 1.2 mm (1.7 mm, reversed) | 8 men, ultrasound | abstract | `bojsenmoller2004` |
| Human, selective MG stimulation moves soleus too | qualitative | 7 subjects, ultrasound | abstract | `bojsenmoller2010` |
| Human, activation reduces soleus–LG relative displacement | significantly smaller relative displacement with LG stimulated; plantar-flexion force 22 % greater | 11 subjects, ultrasound | abstract | `finni2017` |
| Human soleus at constant length | local strains 8.5–9.4 %, peaks 23–34 % | MRI | full; abstract | `huijing2011`; `yaman2013` |
| CP surgery, FCU freed from its fascia | another 18 % of maximal wrist torque lost | patients | abstract | `debruin2011` via R10a |

**Reading.**
- In healthy people at rest, the force crossing an interface between muscles is a few per cent at most, and often unmeasurably small.
- Activation stiffens the coupling: `finni2017`; `finni2023` reports it as condition-dependent and "limited" in normal movement.
- Disease, scar and surgery raise it greatly: `bernabei2016`'s mesh tripled the stiffness.
- So the interface law should allow near-free sliding with a small, bounded resistance, and a parameter that can be raised to represent adhesion **(judgement)**.

### 2.4 Sliding distances

**Measured** (none between muscles in the human arm):

| Interface | Sliding | Motion | Subjects, method | Depth | Source |
|---|---|---|---|---|---|
| Median nerve in its bed, upper arm and forearm | up to 10.4 mm | 90° elbow extension | healthy adults, ultrasound cross-correlation | abstract | `dilley2003` |
| Skin over the elbow axis | 19, 34, 51 and 79 mm for a quarter, half, three-quarter and full flexion | flexion | 40 adults, radiographic markers | full (R9b) | `choi2023` |
| Skin, fascia and muscle against radius and ulna | proximal dorsal skin 31, 62 and 81 mm at 10, 30 and 70° pronation; always skin > fascia > muscle | pronation | 34 cadaver limb pairs | full (R9b) | `kulesh2015` |
| Superficial fascia against semimembranosus | 0.72 against 5.70 mm (13 %) | passive dorsiflexion | 11 adults | full | `wilke2020` |
| Thoracolumbar fascia, shear strain across the first loose plane | 70.2 ± 3.6 % (healthy), 56.4 ± 3.1 % (back pain) | 15° passive trunk flexion | 121 subjects, RF ultrasound | full | `langevin2011` |
| Pectoralis major over minor | shear strain 1.09 ± 0.18 (unaffected side) | passive rotation | one case | full | `zhao2024` |
| Calf aponeuroses | 1.7–3.7 mm differential | maximal isometric | 8 men | abstract | `bojsenmoller2004` |
| FDS tendon against its SSCT in the carpal tunnel | shear index (difference over tendon excursion) largest at ±60° wrist | 12 cadavers, fluoroscopy | abstract | `yoshii2009` |
| Posterior elbow fat pad | moves into the fossa, then proximally between triceps and humerus | extension | 40 adults, ultrasound | full (R10a) | `kato2025` |

**Biceps over brachialis, triceps heads, brachioradialis over brachialis:** no measurement was found in three searches (standard and extended). This is the largest gap for validation.

**Demanded by the kinematics** (computed here; crude). Assumptions:
- tendons inextensible;
- uniform fibre shortening along each belly (`pappas2002` shows it is not uniform; abstract);
- `murray2000`'s *average* moment arms over 20–120° of flexion (Table 2, 10 cadaver arms).

Each muscle–tendon unit shortens by r̄ Δθ, with Δθ = 1.745 rad for the flexors and 1.571 rad for triceps over 30–120°.

| Muscle | Average moment arm | Excursion over the range |
|---|---|---|
| Biceps | 3.7 cm | 64.6 mm |
| Brachialis | 2.1 cm | 36.6 mm |
| Brachioradialis | 5.4 cm | 94.2 mm |
| ECRL | 2.1 cm | 36.6 mm |
| Pronator teres | 1.2 cm | 20.9 mm |
| Triceps | 2.0 cm | 31.4 mm |

What that means for the interfaces:
- **Biceps over brachialis.**
  - At their distal ends the excursions differ by about 28 mm.
  - At brachialis's proximal edge (mid-humerus) the brachialis surface is nearly still, while the overlying biceps belly (about half way along) moves about 32 mm.
  - So the interface slips by roughly 25–35 mm everywhere along it.
- **Brachioradialis beside brachialis:** about 58 mm near the elbow.
- **Triceps heads:** they share a tendon and cross the elbow with the same moment arm. Between them only differences in fibre length and pennation make slip, a few millimetres **(judgement)**. Shoulder motion moves the long head against the others; that was not computed.
- **Muscle against fascia sleeve:** the fascia is anchored at the epicondyles and moves little (`wilke2020`'s 13 %, `kulesh2015`'s ordering). So the slip is close to the muscle surface's own displacement: tens of millimetres for biceps.

Size against the lattice: 25–58 mm of slip is 3–7 cells of 8 mm, and many triangles of a 2–4 mm surface mesh.

### 2.5 Rate dependence and viscous losses at interfaces

- **Loose tissue:** relaxation times 1.9–110 s, instantaneous-to-equilibrium ratio 1.73 (`iatridis2003`, abstract).
  - For a 0.5–2 s curl, the interface acts mostly at its instantaneous stiffness. Over a held posture of a minute it relaxes towards equilibrium.
  - A standard linear solid on the interface's tangential law captures this. Its dissipation is real but small, because the stresses are small (section 2.1).
- **Fascia itself:** stress relaxes 40 % in 120 s (crural, `stecco2014`, abstract) and to 42–57 % in 60–300 s (fascia lata, `bonaldi2023`, full). Those are in-plane sheet properties, and belong to R13b.
- **Fluid film:** negligible (section 2.2).
- **Activation:** stiffens the coupling (`finni2017`). A law with τ_max rising with the neighbours' activation is a possible later refinement; no data exist to fit it **(judgement)**.

## 3. What is known and unknown, plainly

| Known well enough to use | Known only as a bound or analogue | Unknown |
|---|---|---|
| Which arm interfaces are bonded, which slide and which can open (anatomy, section 1) | loose-tissue shear modulus (rat subcutis, about 1 kPa); lumped intermuscular stiffness (rat, 0.14–0.24 N/mm, no area) | any human shear stiffness, strength or friction between muscle and muscle, or muscle and fascia |
| HA concentration in fascia; HA viscosity relations | friction coefficient (a fascia stand-in, 0.03–0.06) | sliding between any two muscles in the human arm |
| That passive force transmission in healthy humans is small (≤ 0.1 % to a few %) | how activation changes the coupling | how much the interface's tangential law changes moment arms or fibre strains in the arm |
| Sliding demanded by the kinematics (computed) | sliding of skin, fascia and nerve in the arm | the arm's loose-tissue layer thicknesses |

## 4. Modelling options (question 3)

### 4.1 The candidate representations

| Representation | Normal | Tangential | Large slip | Fits the embedded lattice | Precedent |
|---|---|---|---|---|---|
| **On/off contact (today)** | inequality, active set | none (frictionless) | yes | yes (today) | `mesh_contact.rs`; `rohrle2017`, `avci-rohrle-2024` (mortar) |
| **Tied (bonded)** | equality | equality | n/a | yes (`tie.rs`) | `rehorn-blemker-2010` (tied coinciding nodes); FEBio tied (`febio-tied`) |
| **Tied-normal sliding (non-separating)** | equality, bilateral | free, or a law | yes, with re-pairing | yes: the same points and projection as `mesh_contact.rs`, with a bilateral gap | `fan2014` (close contact, "prevents muscles from separating"); FEBio `tension` flag (`febio-sliding-elastic`); `teran2005` section VII (links from embedded surface nodes to the closest point on the neighbour; "without it forearm muscles separate from bone") |
| **Spring-dashpot layer** (per-area k_t, c_t on relative tangential displacement) | either | elastic and viscous | only if springs re-attach | yes, as an energy on the slip | `yucesoy2002`, `yucesoy2003` (inter- and extramuscular links; stiffness fitted, record) |
| **Cohesive zone** (traction against separation, with damage) | traction law to failure | traction law | small slip | yes, as an energy with history | `xu-needleman-1994`; arterial dissection, `gasser-holzapfel-2006` (record) |
| **Thin solid layer of loose tissue** | elastic | elastic | **no**: shear strain δ/h = 28 mm / 0.5 mm = 56 inverts any element | possible as cells of a soft material | Saito et al. fill the space between muscle envelope and skin with a fat material (`saito2015`) |
| **Mortar tied-sliding** | equality integrated over the facet overlap | free or law | yes | yes (Gauss points on embedded facets) | `puso2004-mortar-tie`, `popp2009` (R12b, record) |
| **One continuous volume** (all tissue one mesh, interfaces only as material changes) | shared | shared, so no sliding | none | yes (one lattice) | EMU, `modi2021-emu` (single volumetric mesh, heterogeneous materials; abstract); `lee2009-upperbody` (record) |

### 4.2 Which interfaces should be which (judgement from sections 1–2)

| Class | Interfaces in the arm |
|---|---|
| **Bonded** (shared material) | fleshy origins over their footprints; insertions; septa to the fibres that arise from them; fascia at its bony lines; expansions into fascia; short head fused into long head; skin to superficial fat; tendon to aponeurosis and internal tendon |
| **Tied-normal sliding with a saturating tangential law** | muscle–muscle (biceps–brachialis, brachialis–brachioradialis, triceps heads); muscle–fascia; muscle–septum away from the fibres arising from it; fat–deep fascia; muscle against capsule or fat pad |
| **Sliding with bounded separation** | bursae: the biceps tendon's bicipitoradial bursa, the triceps subtendinous bursa, the subcutaneous olecranon bursa. Normal law: no penetration, no tension, and a soft cap on the gap equal to the bursa's fluid thickness, so the walls cannot drift apart without limit. Tangential: frictionless |
| **Unilateral contact** | skin against the outside world; forearm skin against arm skin in deep flexion; cartilage against cartilage; tendon wrapping bone where no bursa lies |
| **None** | far-apart surfaces |

### 4.3 How permanent interfaces remove the switching, and what they leave

**What goes:**
1. **The active set.** A bilateral gap energy ½kA g² (g signed, both directions) is C² wherever g is. The unilateral ½kA max(0, −g)² has a Hessian that jumps at g = 0 (provable; section 10). Points no longer turn on and off, so neither the augmented-Lagrangian updates driven by activity nor the matrix-pattern changes from touching and parting remain.
2. **The gaps between points** (I43), because an equality pulls.
3. **The P5 energy jumps,** provided the closest-point projection is evaluated within the energy at each iterate rather than frozen between solves. The gap g(x) is then a function of the positions, so the interface is a potential. The creases that drove `mesh_contact.rs` to frozen planes (the force turning where the closest feature changes) arise where a point is pushed *into* B. With a tied normal the force is small at equilibrium (g = p/k), so the crease's jump scales with the interface pressure, not with the penalty **(judgement; to be measured)**. A smoothed surface (`surface_contact.rs`) or mortar integration removes the crease outright.

**What stays:**
1. **Re-pairing as surfaces slide.** With 25–58 mm of slip, the point opposite each quadrature point moves across triangles and cells, so the sparsity pattern still changes. Two remedies:
   - P1's idea of reserving each point's neighbourhood;
   - re-pairing only between solves, with the convected tangential slip as the energy's variable.
2. **The tangential law's history.** The saturating spring needs a reference pairing: the slip δ is measured on B's reference surface as the difference between the current projection's reference coordinates and the reference point that faced A in the rest shape. That is computable from the barycentric coordinates the projection already returns.

**Cost (estimates).**
- Same number of points as unilateral contact.
- Each point adds a 3 × 3 tangential block to the existing normal block.
- No augmentation loop for activity. Penalty or augmentation for accuracy remains, but converges without set changes.
- R12b estimated Gauss-point integration at 3–6 times today's contact-term time (4 % of the total). The saving is in solves: P1's 8 extra searches in 12 steps and 197 of 215 re-analyses were active-set and plane updates.

**Fit with P7 (semismooth Newton).**
- An equality constraint's complementarity function is the gap itself, so the active-set machinery is not needed for most pairs. With multipliers, the system is an ordinary saddle point.
- P7's method stays useful for the five unilateral classes (bursae, joint, skin).
- If P7 uses dual mortar multipliers (`popp2009`), the tied-normal pairs condense out the same way.

### 4.4 The tangential law

**Energy per unit area of reference interface, with δ the convected slip (a 2-vector):**

```text
ψ(δ) = (τ_max² / k_t) · ln cosh(k_t |δ| / τ_max)
traction τ(δ) = τ_max · tanh(k_t |δ| / τ_max) · δ/|δ|
```

**Properties (provable; section 10):**
- even and smooth, because ln cosh is an even analytic function and so a smooth function of |δ|²;
- convex;
- stiffness k_t at δ = 0;
- traction bounded by τ_max.

So it fits Newton without lagging, unlike Coulomb friction.

**Parameters (judgement, bounded by section 2):**

| Parameter | Value | Basis |
|---|---|---|
| k_t | 10⁶ Pa/m, range 3 × 10⁵ – 10⁷ | from `iatridis2003`'s G ≈ 0.9 kPa over a layer 0.1–1 mm thick (G/h = 0.9 × 10⁶ – 9 × 10⁶), and from `bernabei2016`'s 0.24 N/mm over an assumed rat interface of 50–150 mm² (1.6 × 10⁶ – 4.8 × 10⁶). The two independent estimates overlap (computed here, crude) |
| τ_max | 300 Pa, range 30–1000 | from `tian2012`'s < 5 N over an assumed soleus–gastrocnemius interface of 50–150 cm² (≤ 0.3–1 kPa), and from `diong2019`'s ≤ 0.034 N over an assumed FPL–FDP interface of 10–30 cm² (≤ 11–34 Pa) |
| Viscous part (optional) | a parallel Maxwell branch with τ_v ≈ 2–4 s and instantaneous/equilibrium 1.7 | `iatridis2003` |
| Adhesion or scar | raise k_t and τ_max by 3–10× | `bernabei2016`'s mesh tripled the stiffness |

**Check (computed here).** The biceps–brachialis interface (about 40 cm², assumed) at τ_max 100–1000 Pa carries 0.4–4 N, which is 0.15–1.5 % of the biceps' 260 N peak. That is consistent with the 1–6 % human estimates.

**Report every result three times:** frictionless, saturating spring, bonded. That is R12b's bracketing extended by the middle case.

### 4.5 Precedents in FE muscle models (what they did with interfaces)

| Model | Interfaces | What it found or assumed | Depth |
|---|---|---|---|
| `teran2005` (30 upper-limb muscles, embedded in a BCC lattice) | origins and insertions rigidly attached; a "fascia" model of frictionless muscle–muscle sliding by links from embedded surface nodes to the closest point on the neighbour | without the links, forearm muscles separated from bone | full |
| `fan2014` (upper arm, Eulerian-on-Lagrangian) | close contact v_rel · g = 0 on anatomically tagged pairs; a hollow soft-tissue filler | "a linear system"; muscles do not separate | partial |
| `rohrle2017`, `avci-rohrle-2024` (upper limb, separate tetrahedral meshes) | mortar contact muscle–muscle and muscle–bone; "tight contact" at attachments; two non-anatomical shell bands stand in for fascia | muscle–bone contact forces up to 71 % of muscle force; bands needed so biceps and brachioradialis did not "bend unnaturally" | abstract; full |
| `blemker-delp-2005`, `rehorn-blemker-2010`, `knaus2022` | single muscles; aponeuroses as tied stiffer layers; no neighbours | — | full |
| `yucesoy2002`, `yucesoy2003` (rat anterior crural) | linked fibre-matrix meshes; inter- and extramuscular links with fitted stiffness | sarcomere-length distributions changed substantially by myofascial loads | record; abstract |
| `pavan2017` (crural compartment with three-layer fascia) | muscle–fascia frictionless, by a search summary | only fascia-in-compartment FE found | abstract |
| `saito2015` (whole body, growth) | tetrahedra conforming to skin and to a muscle envelope; muscles blended within cells; everything bonded | conforming to every muscle "prohibitive"; 375,187 tetrahedra | partial |
| `modi2021-emu` (whole body) | one volumetric mesh, heterogeneous materials, no internal sliding | — | abstract |

**No model was found that gives the interfaces between muscles a measured tangential law and validates it against measured sliding.** This is a gap in the field, not only here.

## 5. Interface parameters already in the code, against the data

| Code term | Today | Data | Gap |
|---|---|---|---|
| `tie.rs` stiffness k | penalty | bonded is right where used | none |
| `mesh_contact.rs` | unilateral, frictionless, frozen planes | most pairs never separate (section 1.2) | change law to tied-normal and add the tangential law |
| `contact.rs` against bone | unilateral, frictionless | most muscle–bone interfaces are fleshy origins (bonded); short sliding stretches over capsule or fat | bind full footprints (R7, R13a); keep unilateral only where a bursa lies |
| Empty space round bodies (I43) | void | loose tissue or fat fills it | a filler material (section 6.4) |

## 6. A shared-surface (conforming multi-domain) model (owner's added scope)

**The idea.** The arm is one volume with a material label per element. Each interface between two tissues is a single shared surface: one set of faces, not two closed surfaces pressed together.

### 6.1 Bonded, sliding and separating interfaces on a shared surface

**Bonded: shared nodes.**
- In a conforming mesh the interface faces belong to both sides. Displacement continuity is exact, with no penalty, no tie stiffness and no overlap.
- This is the cleanest possible bond, and is how `rehorn-blemker-2010` held aponeurosis to muscle (tied coinciding nodes, which are equivalent).

**Sliding: duplicated nodes.**
- The interface nodes are split into two copies, one per side. The copies are tied in the normal direction and carry a tangential law between them. Options:
  - zero-thickness interface (Goodman-type or cohesive) elements pairing node to node (`goodman1968`, `xu-needleman-1994`, record). They are exact for small slip. They **fail for the arm**, because node-to-node pairing assumes slip much smaller than an element, and the arm has 25–58 mm of slip against 2–4 mm elements.
  - mortar tied-sliding between the two copies (`puso2004-mortar-tie`, `popp2009`). Pairs are re-found as the copies slide: the same re-pairing as section 4.3, but the two surfaces start exactly coincident, so no gap or overlap exists to resolve.
  - remeshing or ALE across the interface. This is done in engineering for sliding interfaces, but in 3-D with large slip it is expensive and delicate **(judgement)**. Not recommended.
  - a thin layer of loose-tissue elements: valid only for small slip, such as fat on fascia and skin over the upper arm (about 5 mm, `wilke2020`). Shear strains of 50 and more invert any element (section 4.1).

**Separation.**
- Bursae: duplicated nodes with the bounded-separation law of section 4.2.
- Skin against the outside: the skin's outer surface is an ordinary boundary with unilateral contact, or IPC as R12b proposes.
- The joint cavity: two cartilage surfaces with contact, as now.

### 6.2 Interface tractions (for stress display)

- **On a sliding or separating interface:** the traction is the interface law's own output.
  - normal pressure p = k g (penalty) or the multiplier λ;
  - shear τ from section 4.4.
  - It is equal and opposite on the two sides by construction, and is available at every quadrature point. It needs no recovery and is the most accurate stress the model would have on the surface **(judgement)**.
- **On a bonded shared-node interface:** no interface variable exists.
  - The traction must be recovered as σ·n from either side. That is discontinuous and inaccurate at element level.
  - The variationally consistent alternative is the reaction force of one subdomain's nodes on the interface, divided by the nodal area (the "continuous Galerkin is locally conservative" result, `hughes2000-conservative`, record).
  - In the embedded lattice a tie gives its traction directly as k(x_a − x_b), which is a practical advantage of keeping ties.
- **For P6's stress display:** interface traction, both components, as its own field on the shared surface, coloured by p and |τ|, with slip |δ| as a second field. Slip is directly comparable with ultrasound sliding.

### 6.3 Fit with the embedded hex lattice

| Route | What changes | Keeps | Costs | Verdict **(judgement)** |
|---|---|---|---|---|
| **A. Per-body lattices (today), shared interface surface** | each body's embedded surface is cut from one shared, gap-free and overlap-free surface set. Quadrature points on each shared triangle are mapped into both bodies' lattices. Bonded pairs use `tie.rs` on them; sliding pairs use tied-normal plus the tangential law with projection | hex cells, mean dilatation, multigrid (P4), all existing code | the surface build (6.4); a filler body for the spaces | **recommended first** |
| **B. One lattice, per-material cell duplication** | one grid over the whole arm. A cell cut by k materials is duplicated k times, each copy integrating only its material's part (virtual node algorithm, `molino2004`, record). Copies are coupled at the embedded shared surface by ties or Nitsche terms (`hansbo2002`, record), because the interface lies inside cells and cannot share nodes | hex cells, one grid; the filler is just another material, so no voids by construction | an ill-conditioning risk from small cut fractions, which needs stabilisation (ghost penalty, as in CutFEM); bookkeeping | a later step if A's per-body grids prove awkward |
| **C. Conforming tetrahedral (or hex) mesh** | shared nodes for bonded; duplicated nodes and mortar for sliding | nothing of the hex machinery | near-incompressibility on linear tetrahedra needs F-bar, averaged nodal pressure (`bonet-burton-1998`, record) or quadratic elements. Element count is several times higher: `saito2015` found conforming to all muscles prohibitive. Conforming hex meshing of the atlas's shapes is not practical with open tools | not recommended now; revisit if traction accuracy on bonded interfaces becomes the limiting question |

**What A gives of the shared-surface idea:**
- one surface per interface;
- no gap or overlap at rest;
- exact reference pairing for bonded pairs;
- tractions on the surface;
- filled space.

It differs from C only in that bonded continuity is a stiff penalty (or a multiplier, with P7) rather than shared nodes.

### 6.4 Building gap-free, overlap-free surfaces and filling the spaces

BodyParts3D surfaces overlap in places and leave gaps elsewhere (I43; the mesh-contact module notes overlaps of millimetres). A practical pipeline **(judgement; not tried)**:

1. **Voxelise** every body at 0.5–1 mm inside the skin envelope into one label volume.
   - Resolve overlaps by a priority (bone > tendon > muscle) and, between muscles, by the nearer surface: a Voronoi split of the overlap.
   - Label every unclaimed voxel as *loose connective tissue* (G ≈ 1 kPa, `iatridis2003`), or as *fat* where R9b's subcutaneous layer applies.
2. **Extract** the multi-material interfaces as shared polygon surfaces, by multi-label surface nets or dual contouring, with smoothing that keeps junction lines common. Every interface is then one surface, and junctions where three materials meet are shared curves.
3. **Tag** each shared surface by its pair, and look up its law in the interface table (section 7).
4. **For route A,** embed each body's part of the surfaces in its lattice, and give the filler its own lattice body. For route C, mesh the labelled volume conformingly.

**Tools and licences** (licence files read this round; this is not legal advice, and the owner should confirm):

| Tool | What it does | Licence | Use in an Apache-2.0 project |
|---|---|---|---|
| Cleaver (SCI Utah) | multi-material tetrahedral meshing from labelled volumes or indicator functions, with quality guarantees (lattice cleaving, `bronson2014`) | MIT (LICENSE file, © 2014 J. Bronson, SCI) | compatible; can be linked or ported |
| fTetWild (`hu2020`) | robust tetrahedral meshing of imperfect surfaces within an envelope | MPL-2.0 (GitHub) | compatible: file-level copyleft, so modified MPL files stay MPL; its dependencies were not checked |
| wildmeshing-toolkit | successor framework | MIT | compatible |
| TetWild, original (`hu2018`) | as fTetWild, slower | GPL-3.0 (GitHub) | external offline tool only |
| CGAL Mesh_3 | labelled-image and multi-domain meshing with conforming interfaces (the most capable for this task) | GPL-3.0-or-later (package licence file); commercial licence from GeometryFactory | external offline tool only, or buy a licence |
| TetGen (`si2015`) | constrained Delaunay tetrahedralisation with region attributes; Saito et al. used it | AGPL-3.0 or commercial (WIAS) | external offline tool only; never linked, never in WASM |
| Gmsh (`geuzaine-remacle-2009`) | multi-volume conforming meshing from boundary representations | GPL-2.0-or-later with exceptions for linking Netgen, METIS, OpenCASCADE and ParaView | external offline tool only |
| Netgen | tetrahedral meshing | LGPL-2.1 | dynamic linking acceptable; static linking or WASM needs care |
| `tritet` (Rust) | wraps Triangle and TetGen | MIT OR AGPL-3.0 (crates.io); the TetGen part brings AGPL | avoid its TetGen feature |
| `fast-surface-nets` (Rust) | surface nets on regular grids, single iso-surface | MIT OR Apache-2.0 (crates.io) | compatible; needs extending to multiple labels |
| `spade` (Rust) | 2-D Delaunay | MIT OR Apache-2.0 | for 2-D labs only |
| `neco-mesh` (Rust) | a search summary listed tetrahedral meshing in 0.1; 0.3.0 describes itself as "validated surface mesh types" | MIT | not evaluated |

**On "external offline tool only".** The usual reading of the GPL is that a program's output is not covered by its licence unless it copies parts of the program. A mesh file written by a GPL mesher used as a separate program does not bind the project's code. Distributing or linking the mesher would. The AGPL adds the network-use clause, which matters only if the mesher itself is served **(judgement; owner to confirm)**.

**Recommended path (judgement):**
- Write the voxelise-and-label step and a multi-label surface-nets extraction in Rust. It is small and owned, and `fast-surface-nets` shows the single-label method.
- Use Cleaver (MIT) or fTetWild (MPL) only if route C is ever taken.

### 6.5 Published models built this way, and what they found

- **`saito2015`** (partial). Full conformity to bones, muscles and skin "results in a prohibitive number of degrees of freedom, even with a relatively coarse tessellation". Their compromise was tetrahedra conforming to the skin and to a constructed "muscle envelope", with material blending inside cells. Without the envelope, aliasing artifacts remained even at 1,013,564 tetrahedra. They tried letting the envelope slide during its construction and rejected it.
- **`modi2021-emu`** (abstract). One volumetric mesh with heterogeneous materials and no internal sliding, chosen for speed and robustness.
- **`lee2009-upperbody`** (record). A flesh mesh with embedded muscles; listed by Saito et al. as a precedent for multi-material cells.
- **Upper-arm electrical models with skin, fat, muscle and bone layers in COMSOL** (search summary only, not cited). Layered conforming meshes are routine where nothing slides.
- **MULTIS lumped-flesh models** (`neumann2018` data). They lump skin, fat and muscle into one material: the extreme of "no interfaces".
- **None of these validates sliding.** The conforming models are those that do not need it (growth, electrical, indentation). The models that need sliding (`teran2005`, `fan2014`, `rohrle2017`) use separate meshes with sliding constraints. This supports route A **(judgement)**.

### 6.6 A first prototype to compare against today's contact

Each step has an exact or measurable answer.

1. **Two blocks, one shared face** (unit test scale, a few hundred nodes).
   - (a) Bonded by tie on the shared face against one block of the combined size: the displacement field must match to the penalty's p/k.
   - (b) Tied-normal and frictionless: drag the top block. The tangential force must be zero, and pulling apart must be resisted.
   - (c) The saturating law: tangential force against slip must follow τ_max tanh(k_t δ/τ_max) × area.
   - (d) Today's unilateral contact under (b): count active-set changes, Newton iterations and symbolic re-analyses.
2. **Sleeve and core** (R12b's test 3). A core shortens by its fibres inside a sleeve:
   - Laplace's T = p r for the sleeve;
   - no gap anywhere;
   - iteration counts against unilateral contact.
3. **Biceps over brachialis** from the atlas, through the 6.4 pipeline (only these two bodies plus a filler), over a 20–120° curl:
   - the slip field along the interface against the kinematic estimate of 25–35 mm (section 2.4);
   - the interface traction against the frictionless case;
   - the moment-arm change against `murray2000`;
   - Newton iterations and re-analyses per step against `mesh_contact.rs` on the same geometry;
   - the P5 energy jitter with the trapezoidal rule.
4. **Pass marks to set before running:**
   - fewer than half today's iterations per solve on (3);
   - zero voids;
   - overlap under 0.4 mm (today's tolerance);
   - the frictionless and spring runs bracketing the bonded one.

## 7. Recommended interface table for the arm (question 4)

Laws, as section 4.2:
- **B**: bonded.
- **S**: tied-normal sliding with tangential law T:
  - T0 frictionless;
  - T1 the saturating spring of section 4.4 (k_t 10⁶ Pa/m, τ_max 300 Pa);
  - T1v T1 with the Maxwell branch.
- **SB**: sliding with bounded separation (bursa).
- **C**: unilateral contact.

| # | Pair | Law | Parameters | Sources | Validation test |
|---|---|---|---|---|---|
| 1 | Biceps short head into long head, fused part | B | tie | `tie.rs`; R10b | none needed |
| 2 | Biceps heads, unfused part | S, T1 | as 4.4 | anatomy; `bernabei2016`, `iatridis2003` | slip under 5 mm in elbow-only motion (computed expectation) |
| 3 | Biceps over brachialis | S, T1 (bracket T0 and B) | as 4.4 | `diong2019`, `finni2023`, `bernabei2016`, `iatridis2003` | slip 25–35 mm over 20–120° (section 2.4); **needs the ultrasound measurement** (section 8) |
| 4 | Brachialis beside brachioradialis and ECRL | S, T1 | as 4.4 | same | slip of about 58 mm near the elbow (computed) |
| 5 | Brachialis, triceps lateral and medial heads, brachioradialis and ECRL on the humerus over their origins | B | footprints | `gray1918`; R7, R13a | lever arms against `murray2002` |
| 6 | Brachialis deep surface over the anterior capsule | S, T0 (or B for the capsular fibres) | — | `gray1918` | none |
| 7 | Triceps heads among themselves | S, T1 (bracket B) | as 4.4 | anatomy | small slip expected; `huijing2011`-style local strain as an indirect check |
| 8 | Triceps medial head over the posterior fat pad and fossa | S, T0, against a fat body | R9 fat constants | `kato2025` | fat-pad motion direction and phase (`kato2025`) |
| 9 | Triceps tendon over the olecranon (subtendinous bursa) | SB | gap cap about 1 mm **(assumed)** | `gray1918` | no tension across; contact pressure in flexion |
| 10 | Biceps tendon over the radius (bicipitoradial bursa) | SB | gap cap about 2 mm **(assumed; the bursa holds 4 ml distended)** | `skaf1999`, `seiler1995` | tendon fills 85 % of the radioulnar space in pronation (`seiler1995`) |
| 11 | Every muscle against the deep fascia sleeve | S, T1 (T0 as the base case) | as 4.4; HA lubricant negligible | `stecco2011ha`, `fede2018`, `stredanska2024` | fascia moves about 13 % of the muscle (`wilke2020`); skin > fascia > muscle (`kulesh2015`) |
| 12 | Muscle against septum where fibres arise | B | — | R10a | lever arms |
| 13 | Muscle against septum elsewhere | S, T1 | — | R10a | — |
| 14 | Deep fascia to bone at epicondyles, olecranon, ulnar border | B | — | `pirri2026` | — |
| 15 | Bicipital aponeurosis into forearm fascia; triceps expansions | B | — | `snoeck2021`, `barco2017` | lever arms with and without (`snoeck2021`) |
| 16 | Deep fat against deep fascia | S, T1 with k_t from the deep retinacula **(unknown per area)** | — | R9b | skin motion over the elbow (`choi2023`) |
| 17 | Skin against superficial fat | B | — | R9b | — |
| 18 | Skin over the olecranon (subcutaneous bursa) | SB | — | `francalancia2026` (R9b) | skin slip over the olecranon in flexion (`choi2023`) |
| 19 | Skin against the outside; forearm skin against arm skin in deep flexion | C (IPC option) | — | R12b | none for the curl |
| 20 | Cartilage against cartilage | C, as now | — | R8 | as now |
| 21 | Filler (loose tissue) against everything it meets | B, the filler being the compliant layer itself, **only where slip is small**; S, T1 where slip is large | filler G ≈ 1 kPa | `iatridis2003` | no voids; the filler must not invert (check J > 0) |
| 22 | Median, radial and musculocutaneous nerves in their beds (later, if nerves are added) | S, T0 | — | — | median-nerve excursion up to 10.4 mm in elbow extension (`dilley2003`) |

## 8. The measurement that would most change this

An ultrasound speckle-tracking study of the biceps–brachialis interface: displacement on both sides of the plane at two or three levels, through passive and active elbow flexion, in 10–15 adults.
- The methods exist: `dilley2003`, `langevin2011`, `bojsenmoller2004`, `finni2017`; the scoping review `soares2021` (record) found cross-correlation reliable for several fasciae.
- It would give the slip field the model must reproduce, and whether activation stiffens the coupling in the arm.
- No such data were found, so it is a candidate data request like `fukuda2024-data-request.md`.

## 9. Proposed book sections

| Title | Principle taught | Prerequisites already in the book |
|---|---|---|
| **Joined, gliding or free to part** | The limb has no voids. Neighbours are joined by loose connective tissue, so interfaces are bonded, sliding-but-joined, or (rarely: bursae, joints, skin) able to open. The anatomy table of section 1.2 | `tissue/attachment.md`, `tissue/contact.md` |
| **How far muscles slide** | Sliding follows from moment arms: excursion r̄Δθ, differences between neighbours, and why 28 mm of slip outruns any small-slip element | `tissue/muscle-3d.md`; the 1-D layer's moment arms |
| **The lubricant that does not carry load** | Couette shear τ = ηv/h; HA viscosity against concentration and molecular weight; why the gliding layer's force is negligible and the fibre network's is not | `tissue/stored-energy.md` |
| **Equalities against inequalities** | A bilateral gap energy has no active set and a continuous Hessian; a unilateral one does not; what this means for Newton | `tissue/contact.md`, `tissue/equilibrium.md`, `solving/stiff-steps.md` |
| **A bounded shear law** | ψ = (τ²/k) ln cosh(k\|δ\|/τ): convex, smooth, stiff then bounded; convected slip; bracketing an unknown parameter with frictionless and bonded runs | `tissue/stored-energy.md`, `tissue/fibres.md` |
| **One surface for two tissues** | Shared surfaces from a labelled volume; shared nodes, duplicated nodes and embedded ties; interface tractions as primary fields | `tissue/bodies-from-surfaces.md`, `tissue/elements.md` |

## 10. Proposed labs (WASM-sized)

| Lab | What the reader does | What it shows | Size |
|---|---|---|---|
| **glue-slide-open** | Two 2-D blocks on a shared face; choose bonded, tied-normal frictionless, tied-normal saturating, or unilateral contact; drag and pull the top block | Traction against slip and gap for each law; for unilateral contact, the active-set changes and Newton iterations counted live | about 400 unknowns |
| **how-far-they-slide** | Drag the elbow angle; pick two muscles | Interface slip along the pair from moment arms (`murray2000`), against the cell size; why bonded is wrong and node-to-node springs fail | 1-D, trivial |
| **lubricant-or-network** | Sliders for HA concentration, molecular weight, film thickness and speed; and for loose-tissue G and thickness | The viscous shear (pascals) against the network's elastic shear (kilopascals), on one log axis | trivial |
| **labels-to-shared-surfaces** | Paint or load a 2-D label image with overlapping "muscles"; resolve overlaps; fill gaps with filler; extract shared curves | Every interface becomes one curve, with junction points shared; voids vanish | 256² grid |
| **bounded-shear** | Drag k_t and τ_max; watch the tanh law against a linear spring as the slip grows to 30 mm | Why a linear spring gives impossible stresses over arm-scale slip | trivial |

## 11. Proposed Lean statements

**What can honestly be proved:**
1. **Bilateral against unilateral penalty.** For g: ℝⁿ → ℝ in C², E₂ = ½k g² is C², while E₁ = ½k max(0, −g)² is C¹ but not C² where g = 0 and ∇g ≠ 0 (its second derivative jumps by k∇g∇gᵀ).
2. **The saturating law.** For φ(s) = (τ²/k) ln cosh(ks/τ) with k, τ > 0:
   - φ is even, convex and C^∞;
   - φ′(s) = τ tanh(ks/τ), so |φ′| < τ;
   - φ″(0) = k.
   Hence ψ(δ) = φ(|δ|) on ℝ² is convex (φ is convex and nondecreasing on [0, ∞), composed with a norm) and smooth (φ is an analytic function of s²).
3. **Couette film.** For a Newtonian film of viscosity η and thickness h between plates moving at relative speed v, the shear stress is ηv/h. Under the model η_sp = Σ aᵢ(c[η])^{pᵢ} with positive coefficients, η is increasing in c.
4. **Penalty tie converges to the shared-node bond.** For a quadratic (linear-elastic) energy plus ½k|Bu|², the minimiser converges to the constrained minimiser at rate O(1/k) as k → ∞.
5. **Action and reaction on a shared surface.** A quadrature point's interface force, distributed to both sides' nodes by weights that each sum to one, gives zero net force and zero net moment (extending R12b's statement to two lattices).
6. **Kinematic slip.** For two muscle–tendon units with inextensible tendons and moment arms r₁(θ), r₂(θ), the difference in their distal excursions over [θ₀, θ₁] is ∫(r₁ − r₂)dθ. Bounding it by the average moment arms is exact for averages defined over the same interval.

**What must be tested, not proved:**
- Newton's iteration counts with tied-normal against unilateral laws (prototype 6.6);
- whether re-pairing during large slip keeps the energy a potential in practice (the P5 jitter);
- all parameter values (k_t, τ_max) and their effect on lever arms and fibre strains;
- the surface pipeline's geometry (no voids, no overlaps, element quality);
- every comparison with measured sliding.

## Sources

Proposed registry ids for sources new this round. Ids already in the registry and used above are listed after the table.

| Proposed id | Citation | DOI / URL | Licence (if known) | Read depth |
|---|---|---|---|---|
| `iatridis2003` | Iatridis JC, Wu J, Yandow JA, Langevin HM (2003). Subcutaneous tissue mechanical behavior is linear and viscoelastic under uniaxial tension. Connective Tissue Research 44(5):208–217 | 10.1080/03008200390244069 | closed | abstract (Europe PMC) |
| `cowman2015` | Cowman MK, Schmidt TA, Raghavan P, Stecco A (2015). Viscoelastic properties of hyaluronan in physiological conditions. F1000Research 4:622 | 10.12688/f1000research.6885.1; PMC4648226 | CC BY 4.0 | partial (equations 1–2, Table 1, concentrations, temperature; read through a page fetch) |
| `stecco2011ha` | Stecco C, Stern R, Porzionato A, Macchi V, Masiero S, Stecco A, De Caro R (2011). Hyaluronan within fascia in the etiology of myofascial pain. Surgical and Radiologic Anatomy 33(10):891–896 | 10.1007/s00276-011-0876-9 | closed | abstract |
| `stecco2018fasciacytes` | Stecco C, Fede C, Macchi V, Porzionato A, Petrelli L, Biz C, Stern R, De Caro R (2018). The fasciacytes: a new cell devoted to fascial gliding regulation. Clinical Anatomy 31(5):667–676 | 10.1002/ca.23072 | closed | abstract |
| `finni2023` | Finni T, de Brito Fontana H, Maas H (2023). Force transmission and interactions between synergistic muscles. Journal of Biomechanics 152:111575 | 10.1016/j.jbiomech.2023.111575; https://jyx.jyu.fi (self-archived published version) | CC BY 4.0 | partial (sections on pathways, force–length effects, human evidence) |
| `bojsenmoller2004` | Bojsen-Møller J, Hansen P, Aagaard P, Svantesson U, Kjaer M, Magnusson SP (2004). Differential displacement of the human soleus and medial gastrocnemius aponeuroses during isometric plantar flexor contractions in vivo. Journal of Applied Physiology 97(5):1908–1914 | 10.1152/japplphysiol.00084.2004 | closed | abstract |
| `bojsenmoller2010` | Bojsen-Møller J, Schwartz S, Kalliokoski KK, Finni T, Magnusson SP (2010). Intermuscular force transmission between human plantarflexor muscles in vivo. Journal of Applied Physiology 109(6):1608–1618 | 10.1152/japplphysiol.01381.2009 | closed | abstract |
| `finni2017` | Finni T, Cronin NJ, Mayfield D, Lichtwark GA, Cresswell AG (2017). Effects of muscle activation on shear between human soleus and gastrocnemius muscles. Scandinavian Journal of Medicine & Science in Sports 27(1):26–34 | 10.1111/sms.12615 | closed | abstract |
| `huijing2009` | Huijing PA (2009). Epimuscular myofascial force transmission: a historical review and implications for new research. Journal of Biomechanics 42(1):9–21 | 10.1016/j.jbiomech.2008.09.027 | closed | abstract |
| `maas-finni-2018` | Maas H, Finni T (2018). Mechanical coupling between muscle-tendon units reduces peak stresses. Exercise and Sport Sciences Reviews 46(1):26–33 | 10.1249/JES.0000000000000132 | accepted manuscript at jyx.jyu.fi | abstract |
| `yucesoy2003` | Yucesoy CA, Koopman BHFJM, Baan GC, Grootenboer HJ, Huijing PA (2003). Effects of inter- and extramuscular myofascial force transmission on adjacent synergistic muscles: assessment by experiments and finite-element modeling. Journal of Biomechanics 36(12):1797–1811 | 10.1016/S0021-9290(03)00230-6 | closed | abstract |
| `dilley2003` | Dilley A, Lynn B, Greening J, DeLeon N (2003). Quantitative in vivo studies of median nerve sliding in response to wrist, elbow, shoulder and neck movements. Clinical Biomechanics 18(10):899–907 | 10.1016/S0268-0033(03)00176-1 | closed | abstract |
| `yoshii2009` | Yoshii Y, Zhao C, Henderson J, Zhao KD, An KN, Amadio PC (2009). Shear strain and motion of the subsynovial connective tissue and median nerve during single-digit motion. Journal of Hand Surgery (Am) 34(1):65–73 | 10.1016/j.jhsa.2008.09.021; PMC2819388 | NIH author manuscript | abstract |
| `guimberteau2010` | Guimberteau JC, Delage JP, McGrouther DA, Wong JKF (2010). The microvacuolar system: how connective tissue sliding works. Journal of Hand Surgery (European) 35(8):614–622 | 10.1177/1753193410374412 | closed | abstract |
| `benjamin2006` | Benjamin M, Toumi H, Ralphs JR, Bydder G, Best TM, Milz S (2006). Where tendons and ligaments meet bone: attachment sites ('entheses') in relation to exercise and/or mechanical load. Journal of Anatomy 208(4):471–490 | 10.1111/j.1469-7580.2006.00540.x | — | abstract |
| `saito2015` | Saito S, Zhou Z-Y, Kavan L (2015). Computational bodybuilding: anatomically-based modeling of human bodies. ACM Transactions on Graphics 34(4):41 | 10.1145/2766957; https://users.cs.utah.edu/~ladislav/saito15computational/saito15computational.pdf | author copy | partial (sections 1, 3.1–3.2; Fig. 9) |
| `hansbo2002` | Hansbo A, Hansbo P (2002). An unfitted finite element method, based on Nitsche's method, for elliptic interface problems. Computer Methods in Applied Mechanics and Engineering 191(47–48):5537–5552 | 10.1016/S0045-7825(02)00524-8 | closed | record |
| `hughes2000-conservative` | Hughes TJR, Engel G, Mazzei L, Larson MG (2000). The continuous Galerkin method is locally conservative. Journal of Computational Physics 163(2):467–488 | 10.1006/jcph.2000.6577 | closed | record |
| `goodman1968` | Goodman RE, Taylor RL, Brekke TL (1968). A model for the mechanics of jointed rock. Journal of the Soil Mechanics and Foundations Division (ASCE) 94(SM3):637–659 | — | closed | record |
| `xu-needleman-1994` | Xu X-P, Needleman A (1994). Numerical simulations of fast crack growth in brittle solids. Journal of the Mechanics and Physics of Solids 42(9):1397–1434 | 10.1016/0022-5096(94)90003-5 | closed | record |
| `gasser-holzapfel-2006` | Gasser TC, Holzapfel GA (2006). Modeling the propagation of arterial dissection. European Journal of Mechanics A/Solids 25(4):617–633 | 10.1016/j.euromechsol.2006.05.004 | closed | record |
| `soares2021` | Soares et al. (2021). Diagnostic ultrasound assessment of deep fascia sliding mobility in vivo: a scoping review, parts 1 and 2. Journal of Bodywork and Movement Therapies (full author list and pages not checked) | PubMed 34391319 (part 2); https://recipp.ipp.pt | repository copy | record (search summary) |
| `bronson2014` | Bronson J, Levine JA, Whitaker R (2014). Lattice cleaving: a multimaterial tetrahedral meshing algorithm with guarantees. IEEE Transactions on Visualization and Computer Graphics 20(2):223–237 | 10.1109/TVCG.2013.115; https://www.sci.utah.edu/publications/Bro2014a/Bronson_TVCG2014.pdf | author copy; software MIT | record |
| `geuzaine-remacle-2009` | Geuzaine C, Remacle J-F (2009). Gmsh: a 3-D finite element mesh generator with built-in pre- and post-processing facilities. International Journal for Numerical Methods in Engineering 79(11):1309–1331 | 10.1002/nme.2579 | software GPL-2.0-or-later with linking exceptions (LICENSE.txt read) | record |
| `cgal-mesh3-licence` | The CGAL Project. CGAL licence (Installation/LICENSE) and Mesh_3 package licence | https://github.com/CGAL/cgal; https://www.cgal.org/license.html | GPL-3.0-or-later or commercial (GeometryFactory) | record (licence files read) |
| `cleaver-software` | SCI Institute. Cleaver: multi-material tetrahedral meshing | https://github.com/SCIInstitute/Cleaver | MIT (LICENSE read) | record |
| `netgen-software` | Schöberl J. Netgen/NGSolve | https://github.com/NGSolve/netgen | LGPL-2.1 | record (licence by GitHub API) |
| `fast-surface-nets-crate` | fast-surface-nets 0.2.1 (Rust crate) | https://crates.io/crates/fast-surface-nets | MIT OR Apache-2.0 | record |

**Registry ids used as registered** (no new reading unless stated):
- `bernabei2016`: Table 1, K1–K3 by band and the ±3 mm protocol, read this round from PMC5106516.
- Used without new reading: `diong2019`, `tian2012`, `maas2010`, `maas2019`, `huijing2011`, `yaman2013`, `yucesoy2002`, `langevin2011`, `wilke2020`, `zhao2024`, `stredanska2024`, `fede2018`, `purslow2020`, `gao2008`, `guimberteau2025`, `pirri2021`, `pirri2021crural`, `pirri2026`, `stecco2008hist`, `stecco2014`, `bonaldi2023`, `tubbs2009`, `wegiel2023`, `ferremartinez2023`, `skaf1999`, `seiler1995`, `kato2025`, `kulesh2015`, `choi2023`, `si2023`, `rudolph2019`, `francalancia2026`, `gray1918`, `murray2000`, `murray2002`, `saul2015`, `eby2015`, `teran2005`, `fan2014`, `rohrle2017`, `avci-rohrle-2024`, `blemker-delp-2005`, `rehorn-blemker-2010`, `knaus2022`, `pavan2017`, `febio-sliding-elastic`, `febio-tied`, `popp2009`, `li2020-ipc`, `snoeck2021`, `barco2017`, `neumann2018`, `pappas2002`, `puso2004-mortar-tie`, `debruin2014`, `debruin2011`, and from `simulation-methods.toml`: `modi2021-emu`, `lee2009-upperbody`, `molino2004`, `bonet-burton-1998`, `hu2020` (fTetWild, MPL-2.0), `hu2018` (TetWild; its code licence GPL-3.0 was read this round from GitHub and should be added to the entry), `si2015` and `tetgen` (AGPL-3.0), `tritet-3.4` (MIT, or AGPL-3.0 with TetGen), `ftetwild`, `geogram`.
