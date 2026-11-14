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

## `muscles/`: muscle surfaces of the arm

Four muscle surfaces that the laboratory of the chapter "What a muscle is"
cuts with a plane (`src/labs/muscle/anatomy.rs`). They are compiled into the
laboratories with `include_str!`. The deformable-tissue laboratories
`lattice-from-surface` and `fibre-field` lay the long head of biceps over a
lattice of bricks (`src/labs/tissue/surfaces.rs`); for now they read
`tissue/FJ1478.obj`, a byte-for-byte copy of the atlas file (SHA-256
`2442d2b5ac30c5da42e72eeff83d143df51c7617001cbc6552096a504f29bc07`), because
the curves they carry were recorded on that copy. In the atlas each surface includes the
muscle's tendon; nothing here separates the two.

| File | Atlas element | Muscle | Triangles | Enclosed volume | How it was made |
|---|---|---|---|---|---|
| `muscles/FJ1478.obj` | FJ1478 (FMA37686) | long head of right biceps brachii | 1,416 | 95.4563 cm³, as in the atlas | welded, 2 specks dropped, normals not kept; shape unchanged |
| `muscles/FJ1486.obj` | FJ1486 (FMA37668) | right brachialis | 500 | 76.708 cm³ (atlas 76.711) | welded, 4 specks dropped, normals not kept, reduced from 1,738 triangles, moved outward 0.024 mm |
| `muscles/FJ1487.obj` | FJ1487 (FMA38486) | right brachioradialis | 500 | 79.094 cm³ (atlas 79.095) | welded, normals not kept, reduced from 4,874 triangles, moved outward 0.072 mm |
| `muscles/FJ1479.obj` | FJ1479 (FMA37699) | long head of right triceps brachii | 500 | 133.242 cm³ (atlas 133.245) | welded, 1 speck dropped, normals not kept, reduced from 1,586 triangles, moved outward 0.016 mm |

**Attribution.** As for `bones/`: BodyParts3D, © The Database Center for Life
Science licensed under CC Attribution 4.0 International
(<https://creativecommons.org/licenses/by/4.0/>), release 4.0, IS-A archive
with 99 % polygon reduction, source id `bodyparts3d-2009`. Each file's header
comment carries the attribution, the changes made and the SHA-256 of the
atlas file it was made from.

**Changes made.** None of these files is a byte-for-byte copy.

- *Vertex normals are not kept.* An atlas muscle file gives every vertex a
  normal, and repeats a vertex wherever two normals meet; that is about two
  thirds of the file, and the laboratories read none of it.
- *Vertices at the same position are merged*, which leaves the surface as it
  was and makes it one closed sheet as far as its vertex numbers can tell.
- *Specks are dropped.* The atlas's own polygon reduction left a few stray
  pieces on these surfaces: pairs of triangles back to back, or slivers of
  four to eight triangles, each enclosing no volume.
- *Three surfaces are reduced* to 500 triangles by quadric-error edge
  collapse. A surface of at most 1,500 triangles is not reduced.
- *The reduced surfaces are brought back to the atlas volume.* Edge collapse
  wears a rounded surface down a little: at 500 triangles these three lost
  0.3 to 1.6 % of their volume. Every vertex is therefore moved outward along
  its normal (the mean of the normals of the triangles round it, weighted by
  their areas) by the one distance at which the surface again encloses the
  volume of the atlas surface. The distances are in the table; the largest is
  0.072 mm. Positions are then written to a hundredth of a millimetre.

The first three changes move no point of the surface: the long head of biceps
encloses 95.4563 cm³ before and after, and its vertex positions are written
exactly as the atlas writes them. The reduction does change the shape of the
other three, which now have flat faces 5 to 10 mm across where the atlas has
faces of 3 mm; their volumes agree with the atlas to 0.004 cm³.

`muscles/manifest.csv`, written by the script, has one row per file: atlas
file id, FMA concept id and English name, triangle counts and enclosed volumes
before and after, the change made, and the SHA-256 of the source and of the
file here. It has three further rows, without a file, for the short head of
biceps (FJ1512, 74.0 cm³) and the lateral and medial heads of triceps (FJ1477,
129.9 cm³; FJ1480, 64.1 cm³). The laboratory adds those volumes to the long
heads' when it sets the atlas beside measurements of whole muscles; the
laboratory's tests measure all seven volumes again on the atlas files.

Together the four files are 79 kB.

## `joints/`: points the elbow's joint surfaces were fitted to

`joints/humeral_surface_points.csv` lists the 142 points of the trochlea and
the 85 points of the capitellum on the atlas humerus (BodyParts3D 4.0, element
`FJ3368`, CC BY 4.0, attribution in the file's header) that the real elbow's
joint surfaces were fitted to, as position along the fitted axis and distance
from it. It is written by `tools/meshes/joint_surface_points.py`, which fails
unless the point counts and the fit errors equal those recorded in
`models/arm/elbow.json`; `--check` confirms the stored file is current. The
laboratories of the part on real joints draw the fitted profile against these
points.

## Regenerating

```sh
python3 tools/meshes/decimate_bones.py          # rewrites bones/*.obj, arm/*.obj, muscles/*.obj and the two manifests
python3 tools/meshes/decimate_bones.py --check  # fails if any of them is out of date
python3 tools/meshes/bone_landmarks.py          # prints the joint landmarks
```

Both scripts use only the Python standard library and give the same result on
every run. A bone surface with at most 3,000 triangles is copied; a larger one
is welded and reduced to 2,000. Muscle surfaces are prepared as described
above.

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
