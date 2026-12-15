# Dataset card: Kenoma arm model data

Status: first draft, written against the tree at commit 83421cd9. It states only what
was checked in the tree; anything else is listed under "Not verified in this draft".

## Summary

Kenoma holds a model of the human arm built from cited research. This card describes
the data files in the repository as a candidate dataset. Nothing here is packaged or
released as a dataset yet.

## What is in the tree

- `models/arm/`: the arm model. It contains `spec.toml` and further spec files
  (`elbow-spec.toml`, `ligament-spec.toml`, `cartilage-spec.toml`,
  `tissue-forearm-spec.toml`, `tissue-interfaces.toml`), built outputs as JSON
  (`arm.json`, `elbow.json`, `ligaments.json`, `cartilage.json`, `tissue.json` and
  others), build reports as Markdown (`build-report.md`, `elbow-report.md`,
  `ligament-build-report.md`, `tissue-report.md` and others), and the directories
  `bones/`, `footprints/`, `nerves/`, `recordings/` and `register/`.
- `models/atlas/`: the anatomical atlas, including `bodyparts3d/`.
- `models/anthropometry/`, `models/ct/`, `models/imaging/`: present; contents not
  described in this draft.

## Formats

TOML for specifications, JSON for built model data, Markdown for reports. The
BodyParts3D meshes are stored under `models/atlas/bodyparts3d/original/release4.0_isa_obj99/`.

## Licences

- Code: Apache License 2.0 (`LICENSE`).
- BodyParts3D: release 4.0 only, under CC BY 4.0. The repository stores 138 release 4.0
  meshes and 18 adapted vessel meshes. Release 3.0 is not distributed. Source:
  `models/atlas/bodyparts3d/LICENSE-AND-ATTRIBUTION.md`, lines 5 to 15. Read that file
  for the required attribution before reusing the meshes.

## Known limitations

- Open issues are tracked in `docs/plans/accurate-arm-baseline/issues.md`. Read it
  before relying on any value.
- The model is under active development on a feature branch; files change between
  commits and there is no stable version.

## Not yet available

A downstream machine-learning user would still need:

- a versioned release with a fixed identifier and checksums;
- an export of simulation trajectories;
- schema documentation for the JSON and TOML files;
- a single licence manifest covering every file.

## Not verified in this draft

These points were asked for but not checked against the tree before the deadline, so
they are not asserted above:

- the number of sources in the source register (said to be about 694) and its layout;
- that non-commercial sources are cited but not redistributed;
- that the model represents one subject and the right arm;
- the contents and format of `models/arm/register/` and `models/arm/recordings/`.
