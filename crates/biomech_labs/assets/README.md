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

## `arm/`: the other bones of the arm model

The whole-arm laboratories draw every surface that the arm model lists for its
bodies (`models/arm/arm.json`, `bodies[].meshes`). The humerus, radius and ulna
are the three files of `bones/` above. The other 29 are here, one file per
atlas element, named by its atlas file id: the right clavicle and scapula
(drawn with the fixed thorax) and the 27 bones of the right hand (8 carpals,
5 metacarpals and 14 phalanges). They are compiled into the laboratories with
`include_str!` (`src/labs/arm/bones.rs`), which also converts them to metres in
the model's world axes, `world = (−y, z, −x) / 1000`.

The script reads the list from the model file, so this set follows the model:
a surface the model no longer lists is removed, and `--check` fails if a
listed one is missing or out of date.

`arm/manifest.csv`, written by the script, has one row per file: atlas file
id, FMA concept id and English name (both from the atlas file's own header),
the model body it is drawn with, triangle counts and enclosed volumes before
and after, the change made, and the SHA-256 of the source and of the file
here.

**Attribution.** As for `bones/`: BodyParts3D, © The Database Center for Life
Science licensed under CC Attribution 4.0 International
(<https://creativecommons.org/licenses/by/4.0/>), release 4.0, IS-A archive
with 99 % polygon reduction, source id `bodyparts3d-2009`. The 28 copied files
still carry the atlas's original header comment naming the earlier CC BY-SA
2.1 Japan licence; see the note under `bones/` and
`models/atlas/bodyparts3d/LICENSE-AND-ATTRIBUTION.md`.

**Changes made.** One surface was changed, because it alone is large:

| File | Atlas element | Bone | Triangles | How it was made |
|---|---|---|---|---|
| `arm/FJ3384.obj` | FJ3384 (FMA13395) | right scapula | 2,000 | welded and reduced from 26,172 triangles |

Vertices at the same position were merged, the surface was reduced to 2,000
triangles by quadric-error edge collapse, and the atlas's vertex normals were
not kept (the viewers compute their own). Its enclosed volume, computed from
the triangles, changed from 73.1 cm³ to 72.6 cm³. The file's header comment
states the change, the attribution and the source file's SHA-256.

The other 28 files are byte-for-byte copies; the largest is the right clavicle
at 1,146 triangles. Together the 29 files hold 12,868 triangles in 773 kB, of
which about 370 kB is vertex normals that the laboratories do not read.

## `muscles/`: a muscle surface for the deformable-tissue laboratories

One muscle surface, laid over a lattice of bricks by the laboratories
`lattice-from-surface` and `fibre-field`. It is compiled into them with
`include_str!` (`src/labs/tissue/surfaces.rs`).

| File | Atlas element | Muscle | Triangles | How it was made |
|---|---|---|---|---|
| `muscles/FJ1478.obj` | FJ1478 (FMA37686) | long head of the right biceps brachii | 1,426 | byte-for-byte copy |

`muscles/manifest.csv`, written by the script, records the same facts with the
enclosed volume (95.5 cm³) and the SHA-256 of the source and of the file here
(the two are equal: `2442d2b5ac30c5da42e72eeff83d143df51c7617001cbc6552096a504f29bc07`).

**Attribution.** As for `bones/`: BodyParts3D, © The Database Center for Life
Science licensed under CC Attribution 4.0 International
(<https://creativecommons.org/licenses/by/4.0/>), release 4.0, IS-A archive
with 99 % polygon reduction, source id `bodyparts3d-2009`. The file still
carries the atlas's original header comment naming the earlier CC BY-SA 2.1
Japan licence; see the note under `bones/` and
`models/atlas/bodyparts3d/LICENSE-AND-ATTRIBUTION.md`.

**Changes made.** None to the file. When the laboratories load it they merge
vertices at the same position (the file repeats a vertex wherever its normal
differs), convert millimetres to metres, and turn the surface so that the line
from the middle of its uppermost 5 mm to the middle of its lowest 5 mm lies
along the laboratories' x axis, with the front of the body toward the viewer.
The atlas drew this muscle and its two tendons as one closed surface, which is
what those laboratories need.

## Regenerating

```sh
python3 tools/meshes/decimate_bones.py          # rewrites bones/*.obj, arm/*.obj and arm/manifest.csv
python3 tools/meshes/decimate_bones.py --check  # fails if any of them is out of date
python3 tools/meshes/lab_muscles.py             # rewrites muscles/*.obj and muscles/manifest.csv
python3 tools/meshes/lab_muscles.py --check     # fails if any of them is out of date
python3 tools/meshes/bone_landmarks.py          # prints the joint landmarks
```

The scripts use only the Python standard library and give the same result on
every run. A surface with at most 3,000 triangles is copied; a larger one is
welded and reduced to 2,000.

## Joint landmarks of the skeleton laboratories

The whole-arm laboratories take their joint centres and axes from the arm
model. The skeleton laboratories, which use only the three bones of `bones/`,
place ideal joints on them: the
shoulder at the centre of a sphere fitted to the head of the humerus, the
elbow's axis through the centres of the trochlea and the capitulum, the wrist
midway between the two styloid tips, and the forearm's turning axis through the
centres of the radial head and the head of the ulna. `bone_landmarks.py` makes
these fits; they are estimates for drawing, and the atlas is one constructed
adult male, so they are not measurements of any person. For display each bone
is scaled so that the distance between its joint centres equals the segment
length of the person being modelled, and the forearm is drawn in line with the
upper arm at zero elbow angle, which leaves out the elbow's carrying angle.
