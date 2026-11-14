# Real elbow build report

Written by `cargo run -p arm_builder`. Do not edit.

## Joint surfaces and attachments

- Axis of the humeral joint surfaces: 2.67° from the hinge axis of the arm definition and 0.45 mm from it at the elbow centre; direction (-0.1092, 0.1653, 0.9802).
- Trochlea (bone): solid of revolution with a profile of degree 6, fitted to 142 surface points, root-mean-square misfit 0.26 mm. Radius 12.8 mm at the crest of the medial flange, 7.8 mm at the bottom of the groove, 9.6 mm at the crest of the lateral ridge; the joint surface is 19.4 mm wide between the crests.
- Capitellum (bone): ball of radius 10.34 mm centred on the axis, fitted to 85 surface points, root-mean-square misfit 0.41 mm; its centre is 0.84 mm from the atlas's landmark centre.
- Trochlear notch: 59 surface points of the atlas ulna face the trochlea, over 180° about the axis. In the atlas pose they lie 3.96 mm (mean; 1.09 to 6.49 mm) outside the trochlea's bone surface, against 1.87 mm of published cartilage. Moving the ulna rigidly by 2.5 mm and 6.2° would leave them a uniform 3.54 mm outside it with a root-mean-square misfit of 0.48 mm: the atlas ulna is not seated on the atlas humerus.
- Radial head: radius 10.32 mm about the forearm's axis. The 28 surface points of its proximal face lie 7.95 mm (mean; 5.17 to 10.57 mm) from the capitellum's bone surface in the atlas pose, against 1.85 mm of published cartilage.
- Joint surfaces used: the trochlea's and capitellum's bone surfaces moved outward by their cartilage (0.96 and 1.08 mm); the notch and the dish of the radial head are those surfaces again, 0.26 and 0.41 mm further out, over the part of each that the atlas ulna and radius cover, fixed to the ulna and radius in the atlas pose. Chosen. The atlas does not show cartilage, and the space it leaves between the bones (reported in elbow-report.md) is wider than published cartilage and uneven, so it cannot supply the fit of the joint. The surfaces of the ulna and of the radial head are therefore built as mates of the humeral surfaces in the atlas pose, set off from them by the misfit with which each humeral surface is known. No measurement of the play of the unloaded joint was read. Exact mates (no gap) were tried first and made the joint about three times stiffer against a valgus moment than measured; the present value was chosen after seeing that, so the agreement of the intact valgus laxity with measurement is not an independent test. tests/real_elbow.rs prints the laxity for gaps from 0 to 0.5 mm.
- Cartilage: Young's modulus 0.7 MPa, Poisson's ratio 0.495, combined thickness 1.87 mm (humero-ulnar) and 1.85 mm (humero-radial): 12.6 and 12.8 N/mm³ of pressure per depth.
- Anterior bundle origin: -3.1 mm anterior, 1.5 mm proximal, -32.8 mm lateral of the elbow centre; 11.2 mm from the medial epicondyle landmark, 9.9 mm distal and 4.2 mm lateral of it (a second study, source `labott2018`, gives 8.5 and 7.8 mm); its distances to the sublime tubercle differ from the measured ones by 0.17 mm (root mean square).
- Sublime tubercle (most medial point of the upper ulna): -1.6 mm anterior, -16.6 mm proximal, -22.9 mm lateral of the elbow centre.
- Posterior bundle: origin -4.1 mm anterior, -1.1 mm proximal, -28.4 mm lateral of the elbow centre, 5.2 mm from the anterior bundle's; insertion -13.6 mm anterior, 1.3 mm proximal, -15.8 mm lateral of the elbow centre, 11.8 mm from the olecranon tip landmark; the distances between them differ from the measured ones by 0.13 mm (root mean square).
- Lateral origin (where the axis leaves the humerus): 0.1 mm anterior, -0.7 mm proximal, 22.3 mm lateral of the elbow centre; 8.9 mm from the lateral epicondyle landmark.
- Annular ligament point: 4.1 mm anterior, -20.0 mm proximal, 20.0 mm lateral of the elbow centre. Supinator crest: -7.8 mm anterior, -24.7 mm proximal, 2.7 mm lateral of the elbow centre; lateral ulnar insertion -7.1 mm anterior, -27.8 mm proximal, 1.9 mm lateral of the elbow centre.

## Ligament bundles

- **mcl_anterior_bundle_anterior_band** — 20.6 mm in the atlas pose, zero-load length 20.4 mm; strain with the forearm turning about the fitted axis: 0° +0.0%; 20° +2.0%; 40° +3.8%; 60° +5.2%; 80° +6.0%; 100° +6.3%; 120° +5.8%; 140° +4.7%
- **mcl_anterior_bundle_posterior_band** — 20.5 mm in the atlas pose, zero-load length 23.5 mm; strain with the forearm turning about the fitted axis: 0° -15.2%; 20° -11.1%; 40° -7.0%; 60° -3.4%; 80° -0.5%; 100° +1.2%; 120° +1.7%; 140° +0.9%
- **mcl_posterior_bundle** — 16.0 mm in the atlas pose, zero-load length 16.5 mm; strain with the forearm turning about the fitted axis: 0° +0.0%; 20° -4.7%; 40° -7.5%; 60° -7.9%; 80° -5.7%; 100° -1.5%; 120° +4.1%; 140° +10.3%
- **lcl_radial** — 19.9 mm in the atlas pose, zero-load length 19.9 mm; strain with the forearm turning about the fitted axis: 0° +0.0%; 20° -0.0%; 40° -0.0%; 60° -0.0%; 80° -0.0%; 100° -0.0%; 120° -0.0%; 140° -0.0%
- **lcl_lateral_ulnar** — 35.0 mm in the atlas pose, zero-load length 35.0 mm; strain with the forearm turning about the fitted axis: 0° +0.0%; 20° +0.0%; 40° -0.0%; 60° +0.0%; 80° -0.0%; 100° -0.0%; 120° -0.0%; 140° -0.0%
