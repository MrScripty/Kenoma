# Laboratory assets

## `bones/`: arm bones from the BodyParts3D atlas

Three bone surfaces drawn by the skeleton laboratories. They are compiled into
the laboratories with `include_str!`.

| File | Atlas element | Bone | Triangles | How it was made |
|---|---|---|---|---|
| `bones/humerus.obj` | FJ3368 (FMA23130) | right humerus | 2,000 | welded and reduced from 3,784 triangles |
| `bones/radius.obj` | FJ3349 (FMA23464) | right radius | 672 | byte-for-byte copy |
| `bones/ulna.obj` | FJ3391 (FMA23467) | right ulna | 834 | byte-for-byte copy |

**Attribution.** BodyParts3D, © The Database Center for Life Science licensed
under CC Attribution 4.0 International.
Licence: <https://creativecommons.org/licenses/by/4.0/>.
Licence grant: <https://dbarchive.biosciencedbc.jp/en/bodyparts3d/lic.html>.
Release: BodyParts3D 4.0, IS-A archive with 99 % polygon reduction.
Publication: Mitsuhashi N, Fujieda K, Tamura T, Kawamoto S, Takagi T, Okubo K.
BodyParts3D: 3D structure database for anatomical concepts. *Nucleic Acids
Research* 37 (2009), D782–D785. DOI 10.1093/nar/gkn613 (source id
`bodyparts3d-2009`).

The two copied files still carry the atlas's original header comment, which
names the earlier CC BY-SA 2.1 Japan licence. The archive's current licence is
CC BY 4.0; `models/atlas/bodyparts3d/LICENSE-AND-ATTRIBUTION.md` records both
facts and is the provenance record for the source files.

**Changes made.** Only the humerus was changed: vertices at the same position
were merged, and the surface was reduced to 2,000 triangles by quadric-error
edge collapse. Its enclosed volume changed from 154.5 cm³ to 155.2 cm³.

**Source files** (`models/atlas/bodyparts3d/original/release4.0_isa_obj99/`), SHA-256:

| Source | SHA-256 |
|---|---|
| `FJ3368.obj` | `85f5445a11ecb029b027db0b9b34933982836d442b19ff531d1ca35a3bc3a237` |
| `FJ3349.obj` | `0f824e639b13ea02959734a0d9bd8d7ca67d0b51f531a138d769e1d3b22e0c98` |
| `FJ3391.obj` | `0aad73148e036c980ab24dfa675fcc1f109e5c60d82c12f3696420cf93cb4a98` |

**Files here**, SHA-256:

| File | SHA-256 |
|---|---|
| `bones/humerus.obj` | `f1c59ece0cc0a4fb6ff659bfc3f915cd93abc2fbb34851e62526cde6378d6e6d` |
| `bones/radius.obj` | `0f824e639b13ea02959734a0d9bd8d7ca67d0b51f531a138d769e1d3b22e0c98` |
| `bones/ulna.obj` | `0aad73148e036c980ab24dfa675fcc1f109e5c60d82c12f3696420cf93cb4a98` |

**Units and axes.** The files keep the atlas's own: millimetres, with x toward
the body's left, y toward its back and z up. The laboratories convert to metres
with x forward, y up and z toward the body's right when they load the files
(`src/labs/skeleton/bones.rs`), so that the arm hangs along −y.

**Regenerating.**

```sh
python3 tools/meshes/decimate_bones.py          # rewrites bones/*.obj
python3 tools/meshes/decimate_bones.py --check  # fails if they are out of date
python3 tools/meshes/bone_landmarks.py          # prints the joint landmarks
```

Both scripts use only the Python standard library and give the same result on
every run.

**Joint landmarks.** The laboratories place ideal joints on these bones: the
shoulder at the centre of a sphere fitted to the head of the humerus, the
elbow's axis through the centres of the trochlea and the capitulum, the wrist
midway between the two styloid tips, and the forearm's turning axis through the
centres of the radial head and the head of the ulna. `bone_landmarks.py` makes
these fits; they are estimates for drawing, and the atlas is one constructed
adult male, so they are not measurements of any person. For display each bone
is scaled so that the distance between its joint centres equals the segment
length of the person being modelled, and the forearm is drawn in line with the
upper arm at zero elbow angle, which leaves out the elbow's carrying angle.
