# Composed-design review — accurate arm baseline

Answers to the eight artifact probes for the design admitted on 2026-11-13.

**1. Independent concerns.**
- *Physics* (`crates/biomech`): what forces and motions follow from a model and its inputs. Changes when a law, solver or validation finding changes.
- *Model data* (`models/`): which arm is being simulated — geometry, attachment sites, parameters, each with a source. Changes when anatomy or literature values change.
- *Reference measurements* (`reference/`): what reality reports. Changes only when a source is added or corrected. Never read by the simulator at run time.
- *Presentation*: the desktop app (`crates/kenoma_desktop`) and the book labs (`crates/biomech_wasm` plus `book/`). Change when the interface or the teaching changes.
- *Proofs* (`proofs/`): properties of the laws. Change when a law changes.

**2. Interleavings.** Required: a law, its parameters and its accuracy test must agree on units and definitions; this is carried by typed model structures and the source ids. Accidental interleavings to avoid: presentation state inside the physics crate, measured data used as model input, and browser or window types in the core.

**3. What callers must know.** A front end needs: how to load a model, how to set excitations or a task, how to step time, and how to read state (poses, forces, meshes). It does not need to know which integrator, solver or contact method is in use.

**4. Representative changes.**
- Replace the muscle force law: `biomech` muscle module, its tests, its chapter, its Lean statements. No front-end change.
- Add a muscle or correct an attachment: `models/` only, plus any affected reference comparison.
- Change the lab layout: `book/` only.
- Add a new joint type: `biomech` skeleton module and tests.

**5. Dependencies.** Front ends depend on `biomech`'s public interface, never the reverse. `biomech` depends on a linear-algebra crate through plain value types. Model files are data with a stated format; they do not expose solver internals.

**6. Independent evolution and failure.** The 1D layer runs and is tested without the 3D layer. The 3D layer is checked against the 1D layer. Either front end can be deleted without affecting the other or the tests.

**7. Deletion results.**
- Delete `biomech_wasm`: the book loses live labs; the desktop app and tests are unaffected.
- Delete `kenoma_desktop`: the book and tests are unaffected.
- Delete `reference/`: the simulator still runs, but no accuracy claim can be checked. This is the mechanism that was missing before, so it is retained.
- Delete the OpenSim oracle tooling: stored fixtures still test the code; only regeneration is lost.

**8. Inherent complexity and where it sits.** Nonlinear tissue mechanics, contact between many deforming bodies and stiff coupled time stepping are inherent. They are contained in `biomech`. The cumulative machinery outside it is two front ends, two data directories and one proofs directory.
