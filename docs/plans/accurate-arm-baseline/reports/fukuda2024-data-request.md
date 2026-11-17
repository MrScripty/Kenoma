# Data request: Fukuda et al. 2024 (NICT upper-limb MRI segmentations)

Note for the owner, 2026-11-17. Nobody has been contacted. The paper is registered as
`fukuda2024`. Its summary values are in
`reference/measurements/f_multi_arm_muscle_image_datasets.csv`.

## Why ask

This is the largest arm-muscle segmentation found: 88 healthy young men, left arm from neck to
wrist, 3 T MRI at 1.0 × 1.0 × 1.5 mm. Per R12d section 8, it is the only route found to
statistics of upper-limb muscle shape, which would be needed to personalise cross-section shape.
The paper's data statement reads: "The data that support the findings of this study are available
from the corresponding author on reasonable request." The article is CC BY 4.0. No licence is
stated for the data.

## Whom to write to

- **Masaya Hirashima** (corresponding author; "Correspondence and requests for materials should
  be addressed to M.H.").
- Center for Information and Neural Networks (CiNet), National Institute of Information and
  Communications Technology (NICT), 1-4 Yamadaoka, Suita, Osaka 565-0871, Japan.
- E-mail as printed in the paper: hira@nict.go.jp.
- Co-authors: Norio Fukuda (first author, NICT CiNet), Shoji Konda (Osaka University), Jun
  Umehara (Kansai Medical University).
- Ethics approval: NICT Ethics Committee B160051702 (2018-01-18). The request may need to cite
  it, and the data may need a data-use agreement.

## What to ask for, in order of value

1. **Expert-20 labels.** The expert-refined label volumes of the 20 participants: 1 mm grid, 22
   elements, with the three pectoralis major parts merged. Also the matching opposed-phase MR
   images, or at least the image geometry (origin, spacing, orientation) so that the labels can be
   placed.
2. **Tool-87 labels.** The tool-assisted labels for the 87 participants, which are coarser
   (Dice about 78 % against the expert labels).
3. **The two templates.** The upper-arm and shoulder template models (24 elements, from one
   expert-segmented participant), with that participant's age, height and mass.
4. **Per-participant metadata.** Age, height, mass, arm posture in the scanner, arm dominance and
   training status. The paper gives only cohort means.
5. **Per-element accuracy.** The numbers behind Figure 6 (Dice and volume error for each element
   and classifier), in particular for biceps brachii and brachialis.
6. **Terms.**
   - Whether derived values (volumes, cross-section profiles, shape-model modes, computed by us)
     may be published in an Apache-2.0 repository with a citation.
   - Whether the label volumes themselves may be redistributed.
   - If they may not, say that they would be kept only on the owner's machine, git-ignored under
     `local/`, as is done for the share-alike sources (reference/sources/README.md, "Sources kept
     only locally").

## What the project would compute from it

- Cross-section profiles every 1 % of length, and volumes, for the biceps and brachialis (R12d
  §7.2), to set beside `kobayashi2026` (21 adults, figures only) and the OpenArm 2.0 ultrasound
  (`openarm_simtk`).
- The spread of shape between subjects, the "data variant" input of R12d step 2.
- Subject metadata for later personalisation (owner's data policy). Personalisation itself is not
  built yet.

The data have no brachioradialis and no forearm muscles. The templates stop at the elbow muscles.
