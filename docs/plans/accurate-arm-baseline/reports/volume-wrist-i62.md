# The tissue volume at the wrist (issue I62)

2026-12-25. Rules: `models/arm/volume/volume-rules.toml`. Checks: `tools/research/i62/`.

## What was wrong

The labelled volume fills the space the atlas leaves between the muscles by growing the muscles into it until 6.2 % of a section is loose tissue, the share measured in the middle of the upper arm (`gallagher2014`). The rule ran on to the knuckles. But below pronator quadratus the forearm's muscles are tendons, and the volume's own rule is that muscle does not form round a tendon. So the space went to whichever fleshy muscle was in reach:

- abductor pollicis brevis, 1.8 cm³ in the atlas, held 7.0 cm³, and 57 % of it lay more than 10 mm outside the muscle, up to 28.7 mm away behind the lunate;
- extensor digitorum had a sheet of 397 mm² at one level of the wrist, where its tendons fill 48 mm².

The same space was also counted in the forearm muscles' targets, which are shares of "their voxels and the space they may grow into". That made the forearm's muscles 461 cm³ in all.

## What changed

The growth, and the space counted in the targets, now end at level 1.934 (z 822 mm), the lower end of pronator quadratus as the atlas draws it. Below that, the space no body claims has its own label, `wrist_and_hand_loose_tissue`.

## Against measurement

Volumes of 23 muscles in ten living arms (`holzbaur2007vol`), each model volume scaled to the measured arm (`volume_shares.py`):

| Volume | Mean error | Root mean square, SD |
|---|---|---|
| The atlas's muscles, no growth | 30.3 % | 0.87 |
| Growth to the nearest muscle, ending at the last belly | 29.9 % | 0.90 |
| Growth by measured share, as before | 18.7 % | 0.62 |
| **Growth by measured share, ending at the last belly** | **13.6 %** | **0.58** |

These volumes also set the targets, so this checks that the targets are reached; it is not independent evidence. The total is partly independent: the targets' forearm muscles now add up to 413 cm³. The elbow muscles' size and the measured ratio of the two groups (445.3 to 763.0 cm³) give 380 to 391 cm³, depending on how the muscle displaced by vessels is counted. Before, the total was 461.

## What it reaches

- **Not the default simulation**, which is built on the atlas's surfaces. No recorded run is affected.
- The optional tissue on the volume's surfaces (`surfaces=volume`): `tissue-volume.json` is rebuilt.
- The dissection view's nerve branches, whose courses are found through the volume: rebuilt.
- `elbow-fat-voxels.json` and `probe-sections.json` are rebuilt. They had not been rebuilt since the elbow veins moved on 23 December (elbow fat 19.9 against 20.9 cm³).

## What is left

- **Flexor carpi radialis reaches across the elbow end of the forearm.** 12 % of its label (3.8 cm³, z 987 to 1027) lies more than 10 mm outside its surface, up to 29 mm away; for extensor carpi radialis longus it is 3 %. The muscles nearer that space have their measured volume already, and flexor digitorum profundus, which fills it in the body, may not grow there because the atlas starts its belly lower. Giving that space to the nearest muscle instead mends the shape and loses the volumes (table above).
- **The hand's muscles** now hold what the atlas draws, which may be too little: abductor pollicis brevis 1.8 cm³ against 2.3 cm³ in one 87-year-old hand (`mirakhorlo2016`).
- **The share of loose tissue** in a section of the wrist or hand is not measured by any source here.
