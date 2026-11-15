# Cartilage layers build report

Written by `cargo run -p arm_builder`. Do not edit. See `ligament-solid-report.md` (round 3) for what the layers do.

## Layers

- **cartilage_trochlea** (humerus) — on the fitted trochlea (0.96 mm inside the elbow's cartilage surface), 19.4 mm along the axis and 325° round it: the notch's 180° and its sweep over 0 to 135° of flexion, 5° more each way; 43 × 16 × 2 bricks, articular face 1247 mm², thickness 0.79 to 1.08 mm (mean over the face's nodes 0.90 mm), volume 1071 mm³.
- **cartilage_notch** (ulna) — over the trochlear notch's 180° in the atlas pose, its articular face 0.257 mm off the trochlea's; 24 × 16 × 2 bricks, articular face 710 mm², thickness 0.78 to 1.04 mm (mean over the face's nodes 0.91 mm), volume 672 mm³.
- **cartilage_capitellum** (humerus) — on the fitted capitellum (1.08 mm inside the elbow's cartilage ball), 273° of longitude about the trochlea's axis and -60 to 53° of latitude: the dish's sweep over the arc, 5° more each way; 44 × 18 × 2 bricks, articular face 1023 mm², thickness 0.67 to 1.23 mm (mean over the face's nodes 1.03 mm), volume 961 mm³.
- **cartilage_dish** (radius) — over the dish of the radial head, 60.8° about its pole, its articular face 0.409 mm off the capitellum's in the atlas pose; 20 × 20 × 2 bricks, articular face 453 mm², thickness 0.75 to 1.15 mm (mean over the face's nodes 0.96 mm), volume 440 mm³.
- In all 4528 bricks and 7407 nodes, 4938 of them free (the deep faces are bonded to the bones); articular faces 2270 mm² on the humerus and 1163 mm² on the forearm, volume 3144 mm³.
- Material: neo-Hookean, shear modulus 2.143 MPa and bulk modulus 10.00 MPa, the small-strain moduli of E 6 MPa and ν 0.4 (confined modulus 12.86 MPa, our arithmetic).
- Contacts: the notch's articular face on the trochlea's, the dish's on the capitellum's; penalty 1.0e12 Pa/m, points within 2 mm paired.
