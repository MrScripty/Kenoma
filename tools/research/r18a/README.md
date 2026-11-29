# Research round R18a: reproducible "computed here" results

Every number that `docs/plans/accurate-arm-baseline/reports/r18a-nerves.md` marks "computed here"
comes from one of the scripts below. Each prints its computed values beside the values the report
printed (`ok` or `MISMATCH`), ends with a count and exits with status 1 if anything differs. They use
`arith.py` and `atlas_obj.py` from `tools/research/r14/`, shared rather than copied. The conventions
are those of `tools/research/r14/README.md`.

**How to run.** From the repository root, with the system Python and the standard library only:

    python3 -I tools/research/r18a/r18a_human_nerves_fetch.py local/research-data/human-nerves
    python3 -I tools/research/r18a/r18a_human_nerves_atlas.py local/research-data/human-nerves \
        local/research-data/bp3d-vessels
    python3 -I tools/research/r18a/r18a_arithmetic.py

Each runs in under a second (the fetch depends on the network).

## Inputs

**Open data set, not committed** (download to `local/research-data/human-nerves/`, git-ignored):

- AnatomicMaps `human-nerves` (University of Auckland, NIH SPARC MAP-Core),
  <https://github.com/AnatomicMaps/human-nerves>, commit
  `4e64bd1baeec806f9a3bd532c88dabacfab27f5a` (2024-11-27), licence **Apache-2.0**.
- The fetch script reads four files at that commit and checks each one's sha256:

| File | Bytes | sha256 |
|---|---|---|
| `LICENSE` | 11,357 | `c71d239df91726fc519c6eb72d318ec65820627232b2f796219e87dcf35d0ab4` |
| `README.md` | 727 | `007ff2698fffea952c2ba2e6e22cb44abf72a4b5c417d4d394ef3cbfe049a428` |
| `M2.6_3D_whole-body.csv` | 395,824 | `a22f94e80e405918051e9043c85495d8b6ce1bb94d4b78887e208b346241fa19` |
| `nerve_point_annotations.json` | 3,350,016 | `3664fcc55d7988d06d47285d9509c50065805822b212ca4d1cc33b776b9300e0` |

Apache-2.0 would allow the files to be committed. They are fetched anyway, like the other open data
sets, to keep the repository small.

**Optional: R18b's vessel meshes.** `local/research-data/bp3d-vessels/` holds BodyParts3D release
4.0, CC BY 4.0, fetched by `tools/research/r18b/r18b_bp3d_vessel_fetch.py`, whose README gives the
checksums. Only `FJ2271.obj`, the right brachial artery, is read. Without that directory the
artery line is skipped.

**Committed files:**

- The BodyParts3D bones `FJ3368` (humerus), `FJ3391` (ulna) and `FJ3349` (radius). Their sha256 is
  checked against `models/atlas/bodyparts3d/manifest.json`.
- `models/atlas/bodyparts3d/landmarks.json`.
- `models/arm/arm.json`, sha256 `ed1c0f78b694fa52966937dc4eec25a4eb245e8ea39b0fe966991760e128fef5`,
  checked by `r18a_arithmetic.py`. It is a builder output; if it changes, the gravity-moment lines
  move with it.

`r18a_arithmetic.py` otherwise takes only numbers printed in papers. Each is written next to its
source id and read depth.

## Expected output

- `r18a_human_nerves_fetch.py`: four `ok` lines.
- `r18a_human_nerves_atlas.py`: `24 of 24 values match the report` with the vessel directory, or
  `23 of 23` without it.
- `r18a_arithmetic.py`: `70 of 70 values match the report`.

## Key lines

**The annotations sit in the atlas's frame.**

- Their points lie a median 6.0 mm from the nearest atlas bone surface.
- The radial-groove and axillary points are within 0.5 mm of the humerus.
- The median nerve's "brachial artery" point is 1.5 mm from the artery mesh `FJ2271`.
- 3 of 39 points lie up to 0.3 mm inside a bone.

**The annotations are coarse.**

- The median palmar branch starts 0.5 mm distal to the mid-styloid point, where Gray's gives about
  3 cm proximal to the wrist crease.
- The dorsal ulnar branch starts 26.8 mm proximal to the mid-styloid point, where Gray's gives about
  6 cm.
- The ulnar nerve has 5 points in all.

**Elbow lever arms from the annotations.**

- Median nerve: 15.3 mm from the flexion axis, 12.2 mm of it anterior.
- Ulnar nerve: 13.3 mm from the axis, 7.1 mm of it posterior.
- A nerve pinned at both ends and wrapped at those radii would move 24.1 mm (median) and 20.9 mm
  (ulnar) over 90° of flexion.
- Measured excursions are 0.51 (median) and 0.27 (ulnar) of these.

**Force.**

- With the composite E_lin of 15 MPa and an 8 mm² median nerve, the force at the end of the toe
  region is 3.8 N.
- On a 15.3 mm lever that is 0.058 N·m, 2.5 % of the 2.34 N·m gravity moment of the forearm and
  hand.
- Manvell's 12.62 N end-range ulnar tension would give 7.2 % of that moment.
