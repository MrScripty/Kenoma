/-
Machine-checked properties of the equations the simulator implements.

Each module restates formulas from `crates/biomech` over the real numbers and
proves the properties the software relies on. `claims.toml` lists every
registered theorem with the Rust item it is about and the Rust test that
exercises the same property on the implementation.
-/
import Kenoma.Muscle
import Kenoma.Ligament
import Kenoma.Path
import Kenoma.TimeStepping
import Kenoma.Control
import Kenoma.Tissue
import Kenoma.Rigid
import Kenoma.Shape
import Kenoma.Interfaces
import Kenoma.Sheets
import Kenoma.Convergence
import Kenoma.Stress
import Kenoma.Elements
import Kenoma.Lattice
import Kenoma.Newton
import Kenoma.Bone
import Kenoma.Attachment
import Kenoma.Grasp
import Kenoma.Strength
