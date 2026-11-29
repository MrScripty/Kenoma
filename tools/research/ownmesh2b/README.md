# Own-mesh stage 1b: the MULTIS hand bones

Report: `docs/plans/accurate-arm-baseline/reports/ownmesh-stage2b.md`. Inputs: the MULTIS in vitro whole-arm CT (CC BY 4.0, `multis-simtk`, `schimmoeller2020`) and stage 1's labels (`../ownmesh1/`), both in git-ignored `local/research-data/`; Andreassen 2026's three CT hands (`andreassen2026data`, in git-ignored `local/research-data/andreassen2026/`, fetched by `../r19a/r19a_fetch.py` and sha256-checked against the committed `models/ct/andreassen2026/manifest.json`) as the prior.

Rebuild (from the worktree root, about 5-10 min a donor at the 45 W limit, one donor at a time):

```
tools/research/ownmesh2b/run.sh <main checkout> [donor ...]
<main>/.tools/seg-env/bin/python -I tools/research/ownmesh2b/andreassen_spaces.py
python3 -I tools/research/ownmesh2b/tables.py --write
```

| Script | Does |
|---|---|
| `crop.py` | cuts the hand and the distal 45 mm of the forearm out of the CT and stage 1's labels (local) |
| `register.py` | places each Andreassen participant's 27 hand bones on the donor: radius, then the distal row with metacarpals 2-5 and the proximal row as bodies, each carpal, then each ray bone by bone (multi-start ICP) |
| `hand_segment.py` | seeds each bone from its best-fitting registered prior and divides stage 1's hand bone voxels among the seeds by a watershed on the CT; per-bone checks |
| `hand_spaces.py` | the 18 joint spaces of the joint fit on the CT's own edge (half-maximum level, and 250 and 400 HU), fused contacts, the wrist's posture |
| `hand_mesh.py` | meshes (local only), ISB frames, landmarks, lengths |
| `hand_checkimg.py` | check images (local only) |
| `andreassen_spaces.py` | the three CT wrists' spaces read by this stage's exact surface rule beside the joint fit's vertex rule |
| `tables.py` | which bones resolve, the spaces, and the like-for-like comparison with joint rounds 19-20 |
| `handlib.py`, `spacelib.py` | shared code |

Committed: the scripts, `out/` (per donor: `d<d>_hand.json` frames, landmarks, checks; `d<d>_spaces.json` spaces; `andreassen_spaces.json`), `out_tables.txt`, `ownmesh2b_bones.csv`, `ownmesh2b_spaces.csv`.

Local only (owner's rule of 2026-11-28: no CT images or volumes in git, and meshes only when the model's code reads them): `local/research-data/ownmesh2b/` holds the crops, registrations, labels, the meshes `meshes/d<d>_<bone>.ply` (MULTIS CC BY 4.0 credited in each header) and the check images.
