# I59: why the triceps straightens too strongly near the straight arm

24 December 2026. Follows I55. **Nothing in the model was changed.** The numbers marked *sweep* came from temporary variants of `arm.json` that are not kept; the survey test and the donor script are.

## Result

The fault is where the triceps's fibres sit on their force–length curve, and one study measured that in two ways which the model cannot satisfy together. `murray2000` read 2.13 µm in five arms frozen straight and 2.40 µm in three frozen at about 90° that could not be straightened (pooled over the long and lateral heads). The model takes the first (0.789 of optimal at 10°). It then has the same fibres at 1.05 (long) and 1.14 (lateral) of optimal at 90°, 2.8 to 3.1 µm, against the 2.40 read there.

A judgement: the straight-arm reading may be only a bound. A triceps is short when the elbow is straight, so its tendon can hang slack, and the path less the fibres is then less than the tendon's length. In the bent arms the muscle is stretched.

## What was ruled out

- **The lever at the elbow.** It lies within `murray2002`'s ten arms (elbow round E4).
- **Tendon stretch.** The strength tests already balance fibres against stretching tendons.
- **The long head's reach at the shoulder.** Its origin lies 48.5 mm from the joint's centre; in seven donors of `veeger2024-4tu` (5 M, 2 F) 44.6 mm, SD 5.1, the sexes weighted equally. Raised 60° at that joint it stretches 45.7 mm; the donors' 41.4, SD 4.9, by one constructed rule (`tools/research/i59/long_head_reach.py`).
- **The long head alone.** Without it the straightening curve still fails, +2.93 SD at 20° (*sweep*).
- **How hard the long head is driven with the arm raised.** `kholinne2018triceps` recorded each head's EMG at five elevations, but in a paced movement, not a maximal effort; it prints no amplitudes or normalisation, and its forces are a model's. No value was taken.

## Both readings, and between them

Each row sets the three heads' tendon lengths a share of the way from the straight-arm reading to the bent-arm one (0.889 at 90°), the long head's second length for the moving girdle included. Limits: 2 SD.

| Share | Straightening shape, worst (`pinter2010`) | Straightening at 15° (`freylaw2012`) | Rest (`wiegner1986`, 73 ± 10°) | Stiffness (1.06 ± 0.34 N·m/rad) |
|---|---|---|---|---|
| 0 % (the model) | **+3.94** | +0.42 | **50.0° (−2.3)** | 0.819 (−0.7) |
| 20 % | **+3.44** | −0.02 | 54.0° (−1.9) | 0.620 (−1.3) |
| 40 % | **+2.77** | −0.65 | 57.8° (−1.5) | 0.483 (−1.7) |
| 50 % | **+2.34** | −1.02 | 59.6° (−1.3) | 0.431 (−1.8) |
| 60 % | +1.87 | −1.39 | 61.3° (−1.2) | 0.382 (−1.99) |
| 70 % | +1.39 | −1.72 | 63.0° (−1.0) | **0.350 (−2.1)** |
| 80 % | +0.94 | **−2.01** | 64.7° (−0.8) | **0.312 (−2.2)** |
| 100 % (the bent arms) | −1.40 | **−2.42** | 67.7° (−0.5) | **0.250 (−2.4)** |

The bent-arm reading mends two checks and breaks two. Of the shares tried only 60 % passes all four, the stiffness by 0.01 SD. No measurement gives it, so it was not adopted: choosing it would spend all four checks as a fit. The 100 % row was also run on a full rebuild of the model, with the same four values.

The strength against `holzbaur2007mom`'s men falls from 0.70 to 0.68 (60 %) and 0.60 (100 %).

## A second fault: the long head's fibre length

The long head's optimal fibre length, 134 mm, is `holzbaur2005`'s and is labelled measured. The study it cites, `murray2000`, measured 127 mm at 2.8 µm: 122.5 mm at the model's 2.7. The lateral head was corrected for this on 16 November; the long head was not (R14a2 noted it). Alone, the correction makes the rest 42.6° (−3.0 SD), the stiffness 1.40 (+1.0) and the straightening shape +4.09 SD (*sweep*). It depends on the same operating length, so the two are to be settled together.

## Corrected on the way

`passive_balance_fragility_survey` missed the long head's second tendon length and read the rest and stiffness in the posture I55 withdrew. Both are mended, and the bent-arm row is added. Its earlier table in the book is for the older model.

## What would settle it

One of: a living triceps's sarcomere length at two elbow angles; `murray2000`'s readings by specimen, with each arm's angle; `akima2020`'s and `nelson2016`'s printed fibre lengths by angle. The last three are on the data request list or are paywalled.
