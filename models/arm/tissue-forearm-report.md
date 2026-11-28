# Staged forearm bodies build report

Written by `cargo run -p arm_builder` (`tissue-forearm.json`, lane T stage F0). Do not edit.

## Bodies

- **extensor_carpi_radialis_brevis** (FJ1489): cut 114.4 mm along its line short of the insertion (blaker2026), square to the line, 1 loop(s); cap 79.3 mm² over 51 vertices; the body 18.83 cm³ of the whole surface's 19.77 cm³ (the line muscle's volume, at the size factor 1, 19.77 cm³, sets its peak force). Origin on the humerus: 3.03 cm² over 98 vertices (the surface within 2 mm of the bone). Cubes of 3 mm: numerical choice: the atlas ECRB's belly median thickness is 6.6 mm (R14k's census; R22b section 7.1), so 3 mm cubes put two across it (tissue_thin_bodies: two across, +4.8 % against beam theory), at about a third of the cost of 2 mm.
  R22b moves ECRB into stage F1 beside the superficial flexors: the thickest extensor and the bed of ECRL and brachioradialis, the bodies already built. Its origin is the atlas's contact with the humerus (3.0 cm2), larger than bernholt2020's measured tendinous footprint (237 mm2), which is not applied here.

## Interfaces

85 pairs in `tissue-interfaces.toml`; those of a staged body with another body:

- ECRB / ECRL (body) (18.2 cm²): SlidingLoose (R10b, R14k (judgement))
