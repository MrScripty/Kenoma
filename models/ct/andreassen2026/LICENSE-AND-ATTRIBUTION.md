# Andreassen 2026 wrist data: licence and attribution

This file records the licence evidence for the files listed in `manifest.json`. It is a provenance record, not legal advice. The owner approved committing this subset on 2026-11-18 (carpus round 1, item 1), and the digit-bone meshes were added on the same terms on 2026-11-27 (hand stage H2). On 2026-11-28 the owner ruled that third-party data the model's code does not read directly stay out of the repository: the files were removed and are now kept in the git-ignored `local/research-data/andreassen2026/` (see `README.md`). The licence would allow redistribution; the rule is the project's own.

## Verdict

| Material | Licence relied on | May it be redistributed in this Apache-2.0 repository with attribution? |
|---|---|---|
| `extracted/Data/...` (local, not committed): 41 transform CSVs (4-D CT, three participants) and 87 smoothed static-CT meshes (the eight carpal bones, radius and ulna, and the 19 metacarpals and phalanges of each participant), byte for byte as in the archive | **CC BY 4.0**, stated in the "Licensing" section of the record's README (`sources/README.txt`) and in the Zenodo record's metadata (`cc-by-4.0`) | **Yes**, as third-party data that stays under CC BY 4.0 and carries the attribution below (not redistributed since 2026-11-28, by the project's rule). The derived `digit_joints_h2.json` is an adaptation under the same attribution. |
| The sister records, *Rapid Personalized Computational Modeling of the Wrist – Models* (Zenodo 18354296) and *– Software* (Zenodo 18166629) | CC BY-NC 4.0 (metadata) | **No.** Not fetched, not used. |

## The terms

From `sources/README.txt` (the record's README, kept unmodified, sha256 `239111f705337e3eb5145837467a4567729215705beebd1a876251fc24a24e95`):

> Licensing
> This work is provided under a Creative Commons Attribution 4.0 International. You are free to use the work for your own purposes; however, we ask that you cite the work that made it possible:
>
> Thor E. Andreassen, Taylor P. Trentadue, Andrew R. Thoreson, Kai-Nan An, Sanjeev Kakar, Kristin D. Zhao, "Rapid Development of Efficient Participant-Specific Computational Models of the Wrist", arXiv, 25 May 2025, DOI: 10.48550/arXiv.2505.19282
>
> and
>
> Thor E. Andreassen, Taylor P. Trentadue, Andrew R. Thoreson, Kai-Nan An, Sanjeev Kakar, Kristin D. Zhao, "Rapid Personalized Computational Modeling of the Wrist - Data", Zenodo, 14 January 2026, DOI: 10.5281/zenodo.18166549

The CC BY 4.0 legal code is in `sources/cc-by-4.0-legalcode.txt` (the same file as `models/atlas/bodyparts3d/sources/`).

## Attribution to carry

> Andreassen TE, Trentadue TP, Thoreson AR, An KN, Kakar S, Zhao KD. *Rapid Personalized Computational Modeling of the Wrist – Data.* Zenodo, 2026. DOI 10.5281/zenodo.18166549 (record 18353473). Licensed under CC BY 4.0. Unmodified subset.

Also cite the paper: Andreassen TE et al., *Rapid Development of Efficient Participant-Specific Computational Models of the Wrist*, arXiv 2505.19282 (2025), published in Med Eng Phys 147 (2026). Registry ids `andreassen2026data` (the data) and `andreassen2026` (the paper), in `reference/sources/wrist-forearm-joints.toml`.

## Changes

None to the files. The archive (`Data.zip`, 37,753,485 bytes, sha256 `12fdde0c87ffad05193695a2c93ca15115ce5dd9377a18ae68a49d1522e56dbd`) was downloaded and checked by `tools/research/r19a/r19a_fetch.py`; the files are read from its extraction, and each one's sha256 is recorded twice, in `manifest.json` and `tools/research/r19a/r19a_inputs.py` (`tools/research/carpus1/andreassen_manifest.py` checks both). One known error in the data is left as published: participant 3's files named Trapezium and Trapezoid carry each other's names; the readers correct it (`r19a_lib.FILE_NAME`).

No personal data: the three participants are de-identified in the source (participant numbers, sex and age only), shared by the authors under IRB approval 25-012254.
