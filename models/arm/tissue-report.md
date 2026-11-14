# Tissue bodies build report

Written by `cargo run -p arm_builder`. Do not edit.

## Surfaces and attachments

- **biceps_long** — atlas surface FJ1478: 717 vertices, 1426 triangles, volume 95.5 cm³, area 188.4 cm²; origin: 9 vertices, 1.2 cm² on the scapula; insertion: 12 vertices, 1.4 cm² on the radius (far end of the contact area). Also bound where it lies on the humerus: 101 vertices, 17.9 cm². The atlas draws the tendon shared by both heads as part of this surface. Its long tendon of origin lies in the groove of the humerus; it is bound there while the shoulder is held (see tissue-spec.toml).
- **biceps_short** — atlas surface FJ1512: 932 vertices, 1856 triangles, volume 74.0 cm³, area 166.2 cm²; origin: 28 vertices, 0.5 cm² on the scapula; insertion: 114 vertices, 4.3 cm² on the biceps_long (far end of the contact area). Its atlas surface ends where it joins the long head, 20 mm above the elbow; the body is tied to the long head there and pulls on the radius through the long head's tendon.
- **brachialis** — atlas surface FJ1486: 877 vertices, 1746 triangles, volume 76.7 cm³, area 209.3 cm²; origin: 232 vertices, 63.9 cm² on the humerus; insertion: 68 vertices, 6.7 cm² on the ulna (whole contact area). A fleshy origin over most of the muscle's deep surface.
- **brachioradialis** — atlas surface FJ1487: 2439 vertices, 4874 triangles, volume 79.1 cm³, area 193.8 cm²; origin: 86 vertices, 6.1 cm² on the humerus; insertion: 118 vertices, 1.8 cm² on the radius (far end of the contact area).
- **pronator_teres** — atlas surface FJ1474: 909 vertices, 1846 triangles, volume 12.1 cm³, area 65.9 cm²; origin: 86 vertices, 5.0 cm² on the humerus; insertion: 73 vertices, 1.0 cm² on the radius (far end of the contact area). Humeral head only, as for the line muscle.
- **extensor_carpi_radialis_longus** — atlas surface FJ1490: 1251 vertices, 2474 triangles, volume 25.3 cm³, area 99.1 cm²; origin: 140 vertices, 4.6 cm² on the humerus; insertion: 60 vertices, 0.7 cm² on the second_metacarpal (far end of the contact area).
- **triceps_long** — atlas surface FJ1479: 798 vertices, 1588 triangles, volume 133.2 cm³, area 220.9 cm²; origin: 62 vertices, 5.6 cm² on the scapula; insertion: 84 vertices, 4.8 cm² on the ulna (whole contact area).
- **triceps_lateral** — atlas surface FJ1477: 1309 vertices, 2606 triangles, volume 129.9 cm³, area 215.8 cm²; origin: 144 vertices, 33.2 cm² on the humerus; insertion: 105 vertices, 2.3 cm² on the ulna (whole contact area). A fleshy origin along the back of the humerus.
- **triceps_medial** — atlas surface FJ1480: 420 vertices, 832 triangles, volume 64.1 cm³, area 166.2 cm²; origin: 167 vertices, 58.0 cm² on the humerus; insertion: 83 vertices, 8.2 cm² on the ulna (whole contact area). A fleshy origin over most of the muscle's deep surface.

## Obstacles

- **humerus** — atlas surface FJ3368, carried by the body `humerus`: 1894 vertices, 3784 triangles.
- **ulna** — atlas surface FJ3391, carried by the body `ulna`: 419 vertices, 834 triangles.
- **radius** — atlas surface FJ3349, carried by the body `radius`: 338 vertices, 672 triangles.

## Bodies on a 5 mm lattice beside their line muscles

Built as `biomech_arm::tissue_arm` describes. The line muscle's peak force is the specific tension (50.8 N/cm², `saul2015`) times the atlas volume over its optimal fibre length; its fibre span is its path in the atlas pose less its tendon, in balance at activation 0.02. Lengths in mm, areas in cm², forces in N.

| muscle | nodes | cubes | lattice volume ÷ atlas volume | bound nodes (origin, insertion) | share of the origin area bound | line: peak force | line: norm. fibre length in the atlas pose | line: fibre span | line: tendon slack | body: length along fibres | body: origin tendon | body: belly | body: insertion tendon | area fraction | belly matched to fibre span | line: volume ÷ fibre span | body: mean belly area | body: smallest belly area | body: largest area | muscle volume ÷ atlas volume | mean fibre angle to the muscle's line | capacity ratio |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| biceps_long | 2263 | 1405 | 1.0033 | 22, 24 | 1.00 | 418.0 | 1.162 | 134.7 | 203.7 | 392.0 | 156.8 | 134.7 | 100.5 | 0.472 | yes | 7.08 | 6.10 | 3.45 | 6.72 | 0.861 | 4.6° | 0.861 |
| biceps_short | 1821 | 1132 | 1.0030 | 18, 0 | 1.00 | 284.8 | 1.165 | 153.8 | 179.5 | 266.2 | 93.5 | 149.0 | 23.7 | 0.250 | no | 4.81 | 4.51 | 1.62 | 6.36 | 0.908 | 2.9° | 0.938 |
| brachialis | 1996 | 1235 | 1.0025 | 206, 88 | 0.53 | 453.1 | 1.143 | 98.3 | 23.8 | 146.2 | 0.0 | 98.3 | 47.9 | 0.593 | yes | 7.80 | 6.83 | 4.82 | 8.02 | 0.876 | 22.0° | 0.876 |
| brachioradialis | 2121 | 1275 | 1.0036 | 84, 43 | 0.74 | 232.3 | 1.382 | 239.2 | 54.7 | 277.6 | 0.0 | 159.5 | 118.1 | 0.250 | no | 3.31 | 4.60 | 1.88 | 5.91 | 0.927 | 11.0° | 1.390 |
| pronator_teres | 658 | 324 | 1.0136 | 79, 24 | 1.00 | 125.9 | 1.229 | 59.6 | 77.3 | 131.1 | 11.8 | 59.6 | 59.8 | 0.724 | yes | 2.04 | 1.29 | 1.05 | 1.43 | 0.633 | 2.4° | 0.633 |
| extensor_carpi_radialis_longus | 1110 | 567 | 1.0100 | 90, 26 | 1.00 | 158.6 | 1.138 | 92.2 | 212.9 | 295.3 | 22.7 | 83.3 | 189.3 | 0.690 | yes | 2.74 | 1.85 | 2.10 | 2.10 | 0.610 | 1.8° | 0.675 |
| triceps_long | 2586 | 1736 | 1.0017 | 74, 60 | 1.00 | 505.1 | 0.781 | 100.8 | 154.0 | 250.8 | 70.3 | 100.8 | 79.6 | 0.670 | yes | 13.22 | 8.42 | 6.70 | 9.56 | 0.637 | 2.9° | 0.637 |
| triceps_lateral | 2522 | 1711 | 1.0017 | 252, 34 | 0.84 | 578.8 | 0.754 | 84.1 | 77.9 | 174.7 | 0.0 | 84.1 | 90.6 | 0.584 | yes | 15.44 | 12.66 | 7.56 | 12.66 | 0.820 | 44.1° | 0.820 |
| triceps_medial | 1605 | 982 | 1.0032 | 138, 78 | 0.39 | 285.8 | 0.755 | 84.2 | 3.8 | 135.3 | 0.0 | 85.9 | 49.3 | 0.750 | yes | 7.62 | 5.16 | 4.14 | 6.37 | 0.692 | 24.7° | 0.678 |

The capacity ratio is the body's mean belly area over the line muscle's volume per fibre span: what the body's peak force would be, as a fraction of the line muscle's, if all its belly fibres pulled along the muscle at one length. It leaves out what the fibre angle and the uneven cross-section take away; the measured forces are in `crates/biomech_arm/tests/tissue_muscles.rs`.
