# Tissue bodies build report

Written by `cargo run -p arm_builder`. Do not edit.

## Surfaces and attachments

- **biceps_long** — atlas surface FJ1478: 708 vertices, 1416 triangles, volume 95.5 cm³, area 188.4 cm²; origin: 9 vertices, 1.2 cm² on the scapula; insertion: 12 vertices, 1.4 cm² on the radius (far end of the contact area). Also bound where it lies on the humerus: 101 vertices, 17.9 cm². The atlas draws the tendon shared by both heads as part of this surface. Its long tendon of origin lies in the groove of the humerus; it is bound there while the shoulder is held (see tissue-spec.toml).
- **biceps_short** — atlas surface FJ1512: 911 vertices, 1842 triangles, volume 74.0 cm³, area 166.2 cm²; origin: 26 vertices, 0.5 cm² on the scapula; insertion: 113 vertices, 3.9 cm² on the biceps_long (far end of the contact area). Its atlas surface ends where it joins the long head, 20 mm above the elbow; the body is tied to the long head there and pulls on the radius through the long head's tendon.
- **brachialis** — atlas surface FJ1486: 865 vertices, 1738 triangles, volume 76.7 cm³, area 209.3 cm²; origin: 229 vertices, 63.9 cm² on the humerus; insertion: 68 vertices, 6.7 cm² on the ulna (whole contact area). A fleshy origin over most of the muscle's deep surface.
- **brachioradialis** — atlas surface FJ1487: 2439 vertices, 4874 triangles, volume 79.1 cm³, area 193.8 cm²; origin: 86 vertices, 6.1 cm² on the humerus; insertion: 118 vertices, 1.8 cm² on the radius (far end of the contact area).
- **pronator_teres** — atlas surface FJ1474: 909 vertices, 1846 triangles, volume 12.1 cm³, area 65.9 cm²; origin: 86 vertices, 5.0 cm² on the humerus; insertion: 73 vertices, 1.0 cm² on the radius (far end of the contact area). Humeral head only, as for the line muscle.
- **extensor_carpi_radialis_longus** — atlas surface FJ1490: 1231 vertices, 2458 triangles, volume 25.3 cm³, area 99.1 cm²; origin: 134 vertices, 4.6 cm² on the humerus; insertion: 60 vertices, 0.7 cm² on the second_metacarpal (far end of the contact area).
- **triceps_long** — atlas surface FJ1479: 795 vertices, 1586 triangles, volume 133.2 cm³, area 220.9 cm²; origin: 62 vertices, 5.6 cm² on the scapula; insertion: 84 vertices, 4.8 cm² on the ulna (whole contact area).
- **triceps_lateral** — atlas surface FJ1477: 1303 vertices, 2602 triangles, volume 129.9 cm³, area 215.8 cm²; origin: 144 vertices, 33.2 cm² on the humerus; insertion: 105 vertices, 2.3 cm² on the ulna (whole contact area). A fleshy origin along the back of the humerus.
- **triceps_medial** — atlas surface FJ1480: 417 vertices, 830 triangles, volume 64.1 cm³, area 166.2 cm²; origin: 164 vertices, 58.0 cm² on the humerus; insertion: 83 vertices, 8.2 cm² on the ulna (whole contact area). A fleshy origin over most of the muscle's deep surface.

## Obstacles

- **humerus** — atlas surface FJ3368, carried by the body `humerus`: 1894 vertices, 3784 triangles.
- **ulna** — atlas surface FJ3391, carried by the body `ulna`: 419 vertices, 834 triangles.
- **radius** — atlas surface FJ3349, carried by the body `radius`: 338 vertices, 672 triangles.

## Bodies on a 5 mm lattice beside their line muscles

Built as `biomech_arm::tissue_arm` describes. The line muscle's peak force is the specific tension (50.8 N/cm², `saul2015`) times the atlas volume over its optimal fibre length; its fibre span is its path in the atlas pose less its tendon, in balance at activation 0.02. Lengths in mm, areas in cm², forces in N.

| muscle | nodes | cubes | lattice volume ÷ atlas volume | bound nodes (origin, insertion) | share of the origin area bound | line: peak force | line: norm. fibre length in the atlas pose | line: fibre span | line: tendon slack | body: length along fibres | body: origin tendon | body: belly | body: insertion tendon | area fraction | κ: belly ÷ optimal fibre length | body: tendon strain at peak force | line: volume ÷ optimal fibre length | body: mean belly area | body: smallest belly area | body: largest area | muscle volume ÷ atlas volume | mean fibre angle to the muscle's line |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| biceps_long | 2263 | 1405 | 1.0033 | 22, 24 | 1.00 | 418.0 | 1.140 | 132.2 | 226.6 | 392.0 | 135.5 | 180.4 | 76.1 | 0.250 | 1.555 | 0.0529 | 8.23 | 4.89 | 2.31 | 6.72 | 0.924 | 4.7° |
| biceps_short | 1823 | 1135 | 1.0032 | 18, 0 | 1.00 | 284.8 | 1.146 | 151.2 | 182.1 | 264.3 | 92.8 | 149.5 | 21.9 | 0.250 | 1.133 | 0.0784 | 5.61 | 4.52 | 1.63 | 6.31 | 0.913 | 2.9° |
| brachialis | 1996 | 1235 | 1.0025 | 206, 88 | 0.53 | 453.1 | 1.123 | 96.6 | 25.5 | 146.3 | 0.0 | 114.1 | 32.2 | 0.250 | 1.327 | 0.0391 | 8.92 | 6.34 | 2.11 | 8.02 | 0.943 | 21.6° |
| brachioradialis | 2121 | 1275 | 1.0036 | 84, 43 | 0.74 | 232.3 | 1.382 | 239.2 | 54.7 | 277.6 | 0.0 | 159.5 | 118.1 | 0.250 | 0.922 | 0.0232 | 4.57 | 4.60 | 1.88 | 5.91 | 0.927 | 11.0° |
| pronator_teres | 658 | 324 | 1.0136 | 79, 24 | 1.00 | 125.9 | 1.236 | 59.9 | 78.3 | 131.1 | 0.0 | 108.0 | 23.1 | 0.250 | 2.204 | 0.1677 | 2.48 | 1.10 | 0.37 | 1.43 | 0.978 | 8.1° |
| extensor_carpi_radialis_longus | 1110 | 567 | 1.0100 | 90, 26 | 1.00 | 158.6 | 1.120 | 90.8 | 214.7 | 295.2 | 0.0 | 146.0 | 149.2 | 0.250 | 1.803 | 0.0710 | 3.12 | 1.58 | 0.79 | 2.10 | 0.914 | 10.8° |
| triceps_long | 2586 | 1736 | 1.0017 | 74, 60 | 1.00 | 505.1 | 0.781 | 100.8 | 154.0 | 250.8 | 0.0 | 215.3 | 35.5 | 0.250 | 1.606 | 0.2129 | 9.94 | 5.91 | 1.94 | 9.56 | 0.954 | 3.8° |
| triceps_lateral | 2522 | 1711 | 1.0017 | 252, 34 | 0.84 | 578.8 | 0.754 | 84.1 | 77.9 | 174.8 | 0.0 | 118.3 | 56.4 | 0.250 | 1.038 | 0.0678 | 11.39 | 10.38 | 3.36 | 12.66 | 0.946 | 39.8° |
| triceps_medial | 1605 | 982 | 1.0032 | 133, 78 | 0.39 | 285.8 | 0.755 | 84.2 | 3.8 | 135.3 | 0.0 | 135.3 | 0.0 | 0.250 | 1.186 | 0.0490 | 5.63 | 4.76 | 2.61 | 6.37 | 1.003 | 19.9° |

The belly is where the body is at least a quarter as thick as at its thickest; its fibres carry the line muscle's peak force over each station's cross-section, so every station is as strong as the line muscle, and their normalised length changes by κ per unit of stretch, so that the belly's change of length is the line muscle's fibres' (`biomech::tissue::belly`). The tendons are the rest of the body's length; their strain at the peak force is the line model's 0.049 times the line muscle's tendon length in the atlas pose over the body's tendon length, so that together they lengthen under any force as the line muscle's tendon does. A line muscle whose path runs from the centre of a broad origin can have almost no tendon (the medial head of triceps: 3.8 mm) while its body has a thin end of tendon region: that region is then nearly inextensible, as the line muscle's tendon is. The measured forces are in `crates/biomech_arm/tests/tissue_muscles.rs`.
