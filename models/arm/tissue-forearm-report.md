# Staged forearm bodies build report

Written by `cargo run -p arm_builder` (`tissue-forearm.json`, lane T stage F0). Do not edit.

## Bodies

- **extensor_carpi_radialis_brevis** remeshed after its cuts (tissue round 23): target edge at most 1.5 mm, half its cubes', the caps' edges kept (no more than 5 % of either surface's area more than 1 mm from the other, and the volume within 5 %).

| muscle | target edge, mm (coarser ones refused: edge, area beyond 1 mm, volume change) | triangles | edge median, longest (mm) | triangles with an angle under 20° | remeshed from the atlas: median, 99th percentile (mm); area beyond 1 mm | the atlas from the remeshed: the same; greatest (mm), where | volume (cm³) |
|---|---|---|---|---|---|---|---|
| extensor_carpi_radialis_brevis | 1.50 | 1418 → 6924 | 4.1, 38.2 → 1.5, 2.5 | 88 → 2 % | 0.03, 0.22; -0.0 % | 0.01, 0.19; -0.0 %; greatest 0.42 at (88.3, 903.4, 259.2) | 18.35 → 18.20 (-0.8 %) |

- **extensor_carpi_radialis_brevis** (FJ1489): cut 114.4 mm along its line short of the insertion (blaker2026), square to the line, 1 loop(s); cap 43.5 mm² over 63 vertices; the body 18.20 cm³ of the whole surface's 19.77 cm³ (the line muscle's volume, at the size factor 0.9587, 18.96 cm³, sets its peak force). Origin on the humerus: 0.50 cm² over 48 vertices (the cap of a cut through its tendon of origin's place on the humerus, square to the line muscle's first span; not bound: the tendon runs from (66.5, 1054.5, 237.8) mm to the cap (bernholt2020)). Cubes of 3 mm: numerical choice: the atlas ECRB's belly median thickness is 6.6 mm (R14k's census; R22b section 7.1), so 3 mm cubes put two across it (tissue_thin_bodies: two across, +4.8 % against beam theory), at about a third of the cost of 2 mm.
  Pushed out of the committed bodies, which keep their shapes (tissue round 21): its deepest free point inside one 1.41 mm before, 0.00 mm after (30 rounds; clearance 0.05 mm, chosen); 3352 vertices moved, at most 1.48 mm, 0.22 mm on average by area; the volume kept. Deepest inside a bone (not pushed) 0.00 mm before, 0.00 mm after.
  On by default: part of the default tissue arm (validated, tissue round 24).
  R22b moves ECRB into stage F1 beside the superficial flexors: the thickest extensor and the bed of ECRL and brachioradialis, the bodies already built. Its origin is held by its tendon of origin from the measured footprint (origin_tendon, tissue round 20).

## Interfaces

102 pairs in `tissue-interfaces.toml`; those of a staged body with another body:

- ECRB / ECRL (body) (18.2 cm²): SlidingLoose ()
