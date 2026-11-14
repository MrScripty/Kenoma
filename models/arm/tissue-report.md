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

| muscle | nodes | cubes | lattice volume ÷ atlas volume | bound nodes (origin, insertion) | share of the origin area bound | line: peak force | line: norm. fibre length in the atlas pose | line: fibre span | line: tendon slack | body: length along fibres | body: origin tendon | body: belly | body: insertion tendon | area fraction | belly matched to fibre span | line: volume ÷ fibre span | body: mean belly area | body: smallest belly area | body: largest area | muscle volume ÷ atlas volume | mean fibre angle to the muscle's line | capacity ratio |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| biceps_long | 2263 | 1405 | 1.0033 | 22, 24 | 1.00 | 418.0 | 1.140 | 132.2 | 226.6 | 392.0 | 157.5 | 132.2 | 102.4 | 0.484 | yes | 7.22 | 6.20 | 3.45 | 6.72 | 0.859 | 4.6° | 0.859 |
| biceps_short | 1823 | 1135 | 1.0032 | 18, 0 | 1.00 | 284.8 | 1.146 | 151.2 | 182.1 | 264.3 | 92.8 | 149.5 | 21.9 | 0.250 | no | 4.89 | 4.52 | 1.63 | 6.31 | 0.913 | 2.9° | 0.923 |
| brachialis | 1996 | 1235 | 1.0025 | 206, 88 | 0.53 | 453.1 | 1.123 | 96.6 | 25.5 | 146.3 | 0.0 | 96.6 | 49.7 | 0.624 | yes | 7.94 | 6.82 | 5.16 | 8.02 | 0.859 | 22.2° | 0.859 |
| brachioradialis | 2121 | 1275 | 1.0036 | 84, 43 | 0.74 | 232.3 | 1.382 | 239.2 | 54.7 | 277.6 | 0.0 | 159.5 | 118.1 | 0.250 | no | 3.31 | 4.60 | 1.88 | 5.91 | 0.927 | 11.0° | 1.390 |
| pronator_teres | 658 | 324 | 1.0136 | 79, 24 | 1.00 | 125.9 | 1.236 | 59.9 | 78.3 | 131.1 | 11.4 | 59.9 | 59.8 | 0.723 | yes | 2.03 | 1.28 | 1.05 | 1.43 | 0.633 | 2.4° | 0.633 |
| extensor_carpi_radialis_longus | 1110 | 567 | 1.0100 | 90, 26 | 1.00 | 158.6 | 1.120 | 90.8 | 214.7 | 295.2 | 22.7 | 83.3 | 189.3 | 0.690 | yes | 2.79 | 1.85 | 2.10 | 2.10 | 0.610 | 1.8° | 0.665 |
| triceps_long | 2586 | 1736 | 1.0017 | 74, 60 | 1.00 | 505.1 | 0.781 | 100.8 | 154.0 | 250.8 | 70.3 | 100.8 | 79.6 | 0.670 | yes | 13.22 | 8.42 | 6.70 | 9.56 | 0.637 | 2.9° | 0.637 |
| triceps_lateral | 2522 | 1711 | 1.0017 | 252, 34 | 0.84 | 578.8 | 0.754 | 84.1 | 77.9 | 174.8 | 0.0 | 84.1 | 90.6 | 0.585 | yes | 15.44 | 12.66 | 7.56 | 12.66 | 0.820 | 44.1° | 0.820 |
| triceps_medial | 1605 | 982 | 1.0032 | 133, 78 | 0.39 | 285.8 | 0.755 | 84.2 | 3.8 | 135.3 | 0.0 | 85.9 | 49.3 | 0.750 | yes | 7.62 | 5.16 | 4.14 | 6.37 | 0.692 | 24.7° | 0.678 |

The body's tendons are what is left of its length along the fibres after a belly as long as the line muscle's fibre span; they are not set by the line muscle's tendon slack length, and the two differ wherever the body is longer than the line muscle's path. A line muscle whose path runs from the centre of a broad origin is shorter than its atlas muscle and can have almost no tendon (the medial head of triceps: 3.8 mm) while its body, which reaches further up the bone, is given tens of millimetres of tendon region at its thin end. That region carries the line model's tendon curve scaled to its own cross-section, so it stretches by the reference strain over its own length at the line muscle's peak force: more, in millimetres, than the line muscle's short tendon does.

The capacity ratio is the body's mean belly area over the line muscle's volume per fibre span: what the body's peak force would be, as a fraction of the line muscle's, if all its belly fibres pulled along the muscle at one length. It leaves out what the fibre angle and the uneven cross-section take away; the measured forces are in `crates/biomech_arm/tests/tissue_muscles.rs`.
