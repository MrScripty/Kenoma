# Arm model build report

Written by `cargo run -p arm_builder`. Do not edit.

## Skeleton

- Centre of the ulnar head: mean of 36 surface points 5–15 mm short of the styloid tip.
- Knuckle: mean of 82 surface points within 8 mm of the far end of the third metacarpal.
- Wrist centre: mean of 78 surface points in the proximal third of the capitate.
- Reference pose, elbow_flexion: 11.90°
- Reference pose, forearm_pronation: -77.39°
- Reference pose, shoulder_abduction: 10.99°
- Reference pose, shoulder_flexion: -1.31°
- Reference pose, shoulder_rotation: -7.60°
- Reference pose, wrist_deviation: 1.92°
- Reference pose, wrist_flexion: 0.22°
- Segment lengths: shoulder–elbow 274.8 mm, elbow–wrist 252.6 mm, wrist–knuckle 78.0 mm.
- Segment masses: upper arm 1.761 kg, forearm 1.053 kg (ulna 0.579, radius 0.474), hand 0.397 kg.
- Angle between the elbow axis and the humerus long axis: 89.1°; between the elbow axis and the forearm axis: 79.2°.
- Joint centres: shoulder (75.5, 1314.7, 164.4) mm, elbow (69.3, 1045.0, 216.8) mm, wrist (120.4, 800.7, 255.7) mm; knuckle (136.1, 725.0, 265.1) mm.
- Elbow axis (-0.1276, 0.2069, 0.9700); forearm axis (-0.2029, 0.9783, -0.0417) from the head of the ulna (115.9, 814.7, 239.7) mm to the head of the radius (71.3, 1029.4, 230.6) mm.
- Wrist flexion axis (0.1089, 0.1449, 0.9834), deviation axis (0.9733, 0.1858, -0.1351).
- Subject: stature 1.72 m, body mass 65 kg (source `nict-voxel-models`).
- Upper arm centre of mass: Constructed, in place of the source's 57.72 per cent. Measured by dual-energy X-ray absorptiometry in 41 living men of 65 to 86 years, the upper arm's centre of mass lies nearer the shoulder than de Leva's coefficients predict for the same men by 13.25 per cent of de Leva's value (the mean of four groups weighted by number, (13.99 x 7 + 12.89 x 10 + 13.07 x 14 + 13.33 x 10)/41; registry id chambers2011, our arithmetic), the one within-subject comparison with de Leva: 57.72 x (1 - 0.1325) = 50.1 per cent of the shoulder-to-elbow joint-centre length. Every other method read places it on the same side of de Leva, with other segment ends: 43.6 (Dempster, via Winter), 51.3 (clauser1969), 52.9 (ae1992, 215 young men) and 54.9 per cent (okada1996). Register finding upper-arm-centre-of-mass-dxa.
- Forearm centre of mass: Pooled, in place of the source's 45.74 per cent. The young men measured between the same joint centres, weighted by number: 41.5 per cent (SD 2.0) in 215 Japanese university athletes of 19.9 years by the geometric method (registry id ae1992) and de Leva's 45.74 per cent in 100 men of 24 years (deleva1996): (41.5 x 215 + 45.74 x 100)/315 = 42.9 per cent of the elbow-to-wrist joint-centre length from the elbow (our arithmetic). The older series (okada1996, 42.7 per cent; chambers2010, 44.1 to 44.7) would give 43.0 and are kept for fitting the model to older people. Register finding forearm-centre-of-mass. The masses and radii of gyration are de Leva's.
- Forearm mass: Constructed. The source gives the forearm as one segment; its mass is split between the part that turns in pronation (carried by the radius) and the rest (carried by the ulna) as the two bones' volumes divide: the radius is 0.45 of the pair in 44 matched dry pairs by water displacement (registry id malone2016) and 0.46 by CT in 132 Korean donors (hong2021); weighted by number 0.46, rounded down to malone2016's mass-matched 0.45 (our arithmetic). This assumes that the forearm's soft tissue divides between the two bodies as the bone does, which no registered source measures. It replaces the ratio of the two bones' masses in the model of Saul et al. 2015 (0.1745; saul2015), a modelling convention. Register finding radius-share-bone-volume.
- Grip: Chosen. The centre of a held object is taken midway between the wrist centre and the knuckle of the middle finger, 30 mm in front of the palm.
- Range of forearm_pronation: Zero is the thumb-up position; supination is negative.
- Range of shoulder_abduction: The lower limit, the arm at the side, is chosen.
- Range of shoulder_flexion: Flexion from the CDC study (114 men aged 20 to 44); extension from Moromizato et al. 2016 (42 men, registry id moromizato2016).
- Range of shoulder_rotation: Internal rotation is positive.
- Range of wrist_deviation: Ulnar deviation is positive. Pooled over the three series of living adults measured with a goniometer, weighted by number: ulnar 45 degrees (kitsoulis2010, 300 Greek students of 21.7 years, forearm pronated), 39 (almaskari2026, 162 Omani adults) and 28.3 (chung1986, 120 Korean adults; abstract only): (45 x 300 + 39 x 162 + 28.3 x 120)/582 = 39.9, taken as 40; radial 28.5, 19 and 18.6: 23.8, taken as 24 (our arithmetic). These series are active ranges; the range is stated as passive, the poses the wrist can be put in, and the passive cadaver range at 2 N m (crisco2011: ulnar 42.3, SD 7.2; radial 20.5, SD 9.0) agrees with it. Radial deviation is about 8 degrees larger with the forearm pronated than supinated (fan2019, abstract), which one range cannot follow. Register findings wrist-ulnar-deviation-low and wrist-and-shoulder-ranges-active-vs-passive.
- Range of wrist_flexion: Extension is negative.
- Activation: time constants 0.015 s and 0.085 s (source `arney2025`). The activation time (15 ms) and the form of the dynamics are the muscle model's (degroote2016); the electromechanical delay of 11.1 (SD 1.7) ms (lacourpaille2013) is consistent with it. The deactivation time is calibrated: with it, an evoked twitch of the model's biceps, held at 90 degrees of elbow flexion with the forearm supinated and the tendons stretching, whose excitation pulse is set so that its peak is 0.228 of the elbow flexors' maximal torque (arney2025's young men: doublet 15.1 N m against 66.1 N m for the men's maximal voluntary torque), relaxes from its peak to half in 76.9 ms, the half-relaxation of the young adults' evoked twitches pooled by number (arney2025: elbow flexors, young men 66.1 ms, n 14, young women 105.5 ms, n 14; zoughaib2026: triceps, 63 ms, n 18; our arithmetic). The fit (crates/biomech_arm/tests/muscle_dynamics.rs) gives 0.085 s, against 0.060 s in the muscle model (degroote2016), with which the same twitch relaxes to half in 57 ms. It lies just below the 0.09 to 0.11 s the register's proposal expected, because the model's twitch relaxes more slowly than its activation alone (the fibres are stretched as the tendon recoils), which the proposal's first-order reckoning left out. Women and older adults relax more slowly (arney2025); the value is for the composite young adult.
- Force–velocity curve (source `jones2006`): constants [-0.2429146223, -20.0826789806, -0.4612120138, 0.8915987161]. The muscle model's form fitted to Hill's hyperbola with a/F0 = 0.22 over the shortening side, with the published curve's 1.794 at the maximum lengthening velocity. Measured: a/F0 = 0.22 (SE 0.02) for the stimulated adductor pollicis of living adults at 37 degrees C (registry id jones2006; earlier human values of 0.14 to 0.23 are quoted there), the one human value at body temperature registered; Hill's frog sartorius gives 0.25 (hill1938-paper), the upper end of the range; human skinned fibres at 15 degrees C are more curved (degens2025) and are left out for temperature. The muscle model's published curve (degroote2016) behaves like a/F0 of 0.42 to 0.48 and gives 0.41 of the isometric force at 0.3 of the maximum shortening velocity, against about 0.30 on this one. The lengthening side keeps the published curve's 1.79 at the maximum lengthening velocity, which no registered human measurement contradicts. The published curve itself is kept for the comparisons with OpenSim (crates/biomech/tests/opensim_arm.rs). No elbow-flexor curvature has been read.

## Muscles

- Level `flexor_retinaculum`: 7.9 mm beyond the wrist centre along the limb.
- Level `humeral_neck`: 22.9 mm beyond the shoulder centre along the limb.
- Level `knuckle`: 78.0 mm beyond the wrist centre along the limb.
- Level `pronator_quadratus`: -74.7 mm beyond the wrist centre along the limb.
- Level `ulnar_head`: -16.9 mm beyond the wrist centre along the limb.
- Borrowed from `seth2019`: The thoracoscapular shoulder model of Seth et al. 2019 (CC BY 4.0). Its three latissimus dorsi bundles are used because the atlas release in use has no latissimus dorsi. Each bundle's path points are those of the model file with the arm at the side; the two points of each bundle that the model moves with shoulder elevation are taken where it puts them at no elevation, and the ellipsoid the model wraps the bundles round on the rib cage is not used.
- Thorax landmarks on the atlas: jugular notch (138.7, 1322.4, 2.8) mm, xiphoid process (205.9, 1164.0, 1.3) mm, spine of the seventh cervical vertebra (21.3, 1368.4, 3.5) mm, spine of the eighth thoracic vertebra (0.9, 1162.8, 0.3) mm.
- The model of `seth2019` laid on the atlas: thorax scaled by 1.034 (the atlas's segment from the midpoint of PX and T8 to the midpoint of IJ and C7 is 183.5 mm long, the model's 177.4 mm), humerus by 0.940 (head centre to the midpoint of the epicondyles 266.9 mm against 284.0 mm). With the jugular notches together, the model's other thorax landmarks land this far from the atlas's: C7 27.2 mm, T8 21.4 mm, PX 12.7 mm. The atlas chest is deeper from front to back than the model's, so points the model puts on the spine land in front of the atlas's.
- **biceps_long** — origin: 1.2 cm² of surface on the scapula; insertion: 1.4 cm² of surface on the radius (far end of the contact area); shaft of the radius under the insertion: the bone's surface is 7.8 mm from its middle on average, the attachment area 8.2 mm, its centre 8.1 mm; the attachment is put 0.1 mm out and the cylinder has radius 8.0 mm; held on the humerus at the level `humeral_neck` (the groove between the tubercles, where a ligament bridges it); shoulder wrapping radius 22.9 mm (the head of the humerus 22.9 mm; the centreline passes its centre at 21.0 mm); elbow wrapping radius 15.5 mm (a negative turn of 154° in the atlas pose and 21° to 166° over the range of elbow flexion, counted from -86°); winds round the shaft, radius 8.0 mm (a positive turn of 3° in the atlas pose and -5° to 162° over the range of forearm rotation, counted from -101°); path 360.6 mm in the atlas pose (centreline 428.0 mm); tendon slack length 215.0 mm.
- **biceps_short** — origin: 0.5 cm² of surface on the scapula; shoulder wrapping radius 24.1 mm (the head of the humerus 22.9 mm; the centreline passes its centre at 24.6 mm); elbow wrapping radius 15.5 mm (a negative turn of 153° in the atlas pose and 20° to 166° over the range of elbow flexion, counted from -87°); winds round the shaft, radius 8.0 mm (a positive turn of -8° in the atlas pose and -16° to 149° over the range of forearm rotation, counted from -113°); path 334.8 mm in the atlas pose (centreline 361.3 mm); tendon slack length 168.9 mm.
- **brachialis** — origin: 63.9 cm² of surface on the humerus; insertion: 6.7 cm² of surface on the ulna (whole contact area); elbow wrapping radius 11.5 mm (a negative turn of 169° in the atlas pose and 37° to 182° over the range of elbow flexion, counted from -71°); path 122.3 mm in the atlas pose (centreline 221.5 mm); tendon slack length 17.7 mm.
- **brachioradialis** — origin: 6.1 cm² of surface on the humerus; insertion: 1.8 cm² of surface on the radius (far end of the contact area); elbow wrapping radius 13.2 mm (a negative turn of 172° in the atlas pose and 40° to 185° over the range of elbow flexion, counted from -68°); path 295.1 mm in the atlas pose (centreline 348.2 mm); tendon slack length 53.5 mm.
- **pronator_teres** — origin: 5.0 cm² of surface on the humerus; insertion: 1.0 cm² of surface on the radius (far end of the contact area); shaft of the radius under the insertion: the bone's surface is 6.2 mm from its middle on average, the attachment area 7.9 mm, its centre 7.8 mm; the attachment is put 0.1 mm out and the cylinder has radius 7.7 mm; elbow wrapping radius 10.5 mm (a negative turn of 140° in the atlas pose and 7° to 153° over the range of elbow flexion, counted from -100°); winds round the shaft, radius 7.7 mm (a negative turn of 170° in the atlas pose and 36° to 176° over the range of forearm rotation, counted from -74°); path 139.1 mm in the atlas pose (centreline 161.2 mm); tendon slack length 73.4 mm.
- **pronator_teres_ulnar** — origin: 0.8 cm² of surface on the ulna; insertion: 1.5 cm² of surface on the radius (far end of the contact area); shaft of the radius under the insertion: the bone's surface is 6.3 mm from its middle on average, the attachment area 8.3 mm, its centre 8.0 mm; the attachment is put 0.2 mm out and the cylinder has radius 8.1 mm; winds round the shaft, radius 8.1 mm (a negative turn of 164° in the atlas pose and 47° to 169° over the range of forearm rotation, counted from -72°); path 98.0 mm in the atlas pose (centreline 101.1 mm); tendon slack length 44.2 mm.
- **pronator_quadratus** — origin: 6.7 cm² of surface on the ulna; insertion: 12.2 cm² of surface on the radius (whole contact area); shaft of the ulna under the origin: the bone's surface is 5.3 mm from its middle on average, the attachment area 6.2 mm, its centre 5.5 mm; the attachment is put 0.7 mm out and the cylinder has radius 6.1 mm; winds round the shaft, radius 6.1 mm (a negative turn of 80° in the atlas pose and -52° to 85° over the range of forearm rotation, counted from -163°); path too short for its fibres at mid-range: tendon set to 1 mm, fibres at 0.85 of optimal length there; path 29.7 mm in the atlas pose (centreline 61.7 mm); tendon slack length 1.0 mm.
- **supinator** — origin: 5.7 cm² of surface on the ulna; insertion: 25.4 cm² of surface on the radius (whole contact area); shaft of the radius under the insertion: the bone's surface is 7.4 mm from its middle on average, the attachment area 9.7 mm, its centre 6.3 mm; the attachment is put 3.4 mm out and the cylinder has radius 9.5 mm; winds round the shaft, radius 9.5 mm (a positive turn of 89° in the atlas pose and 83° to 210° over the range of forearm rotation, counted from -34°); path too short for its fibres at mid-range: tendon set to 1 mm, fibres at 0.92 of optimal length there; path 24.2 mm in the atlas pose (centreline 77.8 mm); tendon slack length 1.0 mm.
- **anconeus** — origin: 1.1 cm² of surface on the humerus; insertion: 10.3 cm² of surface on the ulna (whole contact area); elbow wrapping radius 10.8 mm (a positive turn of 97° in the atlas pose and 84° to 230° over the range of elbow flexion, counted from -23°); path 57.6 mm in the atlas pose (centreline 59.4 mm); tendon slack length 30.5 mm.
- **extensor_carpi_radialis_longus** — origin: 4.6 cm² of surface on the humerus; insertion: 0.7 cm² of surface on the second_metacarpal (far end of the contact area); held on the radius at the level `ulnar_head` (second compartment under the extensor retinaculum); elbow wrapping radius 4.9 mm (a negative turn of 189° in the atlas pose and 56° to 201° over the range of elbow flexion, counted from -51°); wrist wrapping radius 9.8 mm on the back of the flexion axis (a positive turn of 128° in the atlas pose and 34° to 220° over the range of wrist flexion and deviation, counted from -53°); path 307.0 mm in the atlas pose (centreline 331.5 mm); tendon slack length 206.6 mm.
- **extensor_carpi_radialis_brevis** — origin: 3.0 cm² of surface on the humerus; insertion: 0.9 cm² of surface on the third_metacarpal (far end of the contact area); held on the radius at the level `ulnar_head` (second compartment under the extensor retinaculum); wrist wrapping radius 10.6 mm on the back of the flexion axis (a positive turn of 115° in the atlas pose and 30° to 203° over the range of wrist flexion and deviation, counted from -63°); path 293.2 mm in the atlas pose (centreline 308.7 mm); tendon slack length 219.1 mm.
- **extensor_carpi_ulnaris** — origin: 1.5 cm² of surface on the humerus; insertion: 1.9 cm² of surface on the fifth_metacarpal (far end of the contact area); held on the ulna at the level `ulnar_head` (sixth compartment, a sheath fixed to the head of the ulna); wrist wrapping radius 11.7 mm on the ulnar side of the deviation axis (a negative turn of 79° in the atlas pose and 30° to 119° over the range of wrist flexion, wrist deviation and forearm rotation, counted from -105°); path 285.0 mm in the atlas pose (centreline 293.6 mm); tendon slack length 240.9 mm.
- **extensor_carpi_ulnaris_ulnar** — origin: 15.7 cm² of surface on the ulna; insertion: 0.7 cm² of surface on the fifth_metacarpal (far end of the contact area); held on the ulna at the level `ulnar_head` (sixth compartment, a sheath fixed to the head of the ulna); wrist wrapping radius 13.2 mm on the ulnar side of the deviation axis (a negative turn of 76° in the atlas pose and 33° to 114° over the range of wrist flexion, wrist deviation and forearm rotation, counted from -107°); path 119.2 mm in the atlas pose (centreline 187.1 mm); tendon slack length 74.2 mm.
- **flexor_carpi_radialis** — origin: 1.1 cm² of surface on the humerus; insertion: 0.9 cm² of surface on the second_metacarpal (far end of the contact area); held on the radius at the level `pronator_quadratus` (bound among the flexor bellies above the pronator quadratus; free below it); wrist wrapping radius 13.1 mm on the front of the flexion axis (a negative turn of 149° in the atlas pose and 55° to 230° over the range of wrist flexion and deviation, counted from -37°); path 287.1 mm in the atlas pose (centreline 298.3 mm); tendon slack length 207.1 mm.
- **flexor_carpi_ulnaris** — origin: 2.1 cm² of surface on the humerus; insertion: 2.4 cm² of surface on the pisiform (whole contact area); held on the ulna at the level `pronator_quadratus` (bound to the ulna by its ulnar head above the pronator quadratus; free below it); wrist wrapping radius 13.9 mm on the front of the flexion axis (a negative turn of 100° in the atlas pose and -43° to 207° over the range of wrist flexion, wrist deviation and forearm rotation, counted from -98°); path 261.5 mm in the atlas pose (centreline 268.5 mm); tendon slack length 213.1 mm.
- **flexor_carpi_ulnaris_ulnar** — origin: 24.5 cm² of surface on the ulna; held where `flexor_carpi_ulnaris` is held; wrist wrapping radius 12.5 mm on the front of the flexion axis (a negative turn of 100° in the atlas pose and -43° to 207° over the range of wrist flexion, wrist deviation and forearm rotation, counted from -98°); path 186.4 mm in the atlas pose (centreline 279.0 mm); tendon slack length 139.4 mm.
- **palmaris_longus** — origin: 0.9 cm² of surface on the humerus; insertion: 4.1 cm² of surface on the flexor_retinaculum (whole contact area); held on the radius at the level `pronator_quadratus` (bound among the flexor bellies above the pronator quadratus; free below it); wrist wrapping radius 17.5 mm on the front of the flexion axis (a negative turn of 105° in the atlas pose and 12° to 185° over the range of wrist flexion and deviation, counted from -82°); path 274.0 mm in the atlas pose (centreline 277.8 mm); tendon slack length 198.1 mm.
- **flexor_digitorum_superficialis** — origin: 3.5 cm² of surface on the humerus; insertion: 2.6 cm² of surface on the middle_phalanges (far end of the contact area); held on the radius at the level `pronator_quadratus` (bound among the flexor bellies above the pronator quadratus; free below it); held on the flexor_retinaculum at the level `flexor_retinaculum` (in the carpal tunnel); wrist wrapping radius 12.2 mm on the front of the flexion axis (a negative turn of 114° in the atlas pose and 13° to 195° over the range of wrist flexion and deviation, counted from -76°); path 382.9 mm in the atlas pose (centreline 405.3 mm); tendon slack length 304.2 mm.
- **flexor_digitorum_superficialis_radial** — origin: 8.6 cm² of surface on the radius; held where `flexor_digitorum_superficialis` is held; wrist wrapping radius 12.2 mm on the front of the flexion axis (a negative turn of 114° in the atlas pose and 13° to 195° over the range of wrist flexion and deviation, counted from -76°); path 300.1 mm in the atlas pose (centreline 329.3 mm); tendon slack length 224.3 mm.
- **flexor_digitorum_profundus** — origin: 27.6 cm² of surface on the ulna; insertion: 1.4 cm² of surface on the distal_phalanges (far end of the contact area); held on the radius at the level `pronator_quadratus` (bound among the flexor bellies above the pronator quadratus; free below it; the carpal tunnel it runs on to turns with the radius); held on the flexor_retinaculum at the level `flexor_retinaculum` (in the carpal tunnel); wrist wrapping radius 9.1 mm on the front of the flexion axis (a negative turn of 129° in the atlas pose and 24° to 211° over the range of wrist flexion and deviation, counted from -63°); path 292.0 mm in the atlas pose (centreline 391.8 mm); tendon slack length 211.9 mm.
- **flexor_pollicis_longus** — origin: 22.4 cm² of surface on the radius; insertion: 1.1 cm² of surface on the thumb_distal_phalanx (far end of the contact area); held on the radius at the level `pronator_quadratus` (bound among the flexor bellies above the pronator quadratus; free below it); held on the flexor_retinaculum at the level `flexor_retinaculum` (in the carpal tunnel); wrist wrapping radius 8.3 mm on the front of the flexion axis (a negative turn of 135° in the atlas pose and 21° to 229° over the range of wrist flexion and deviation, counted from -55°); path 194.6 mm in the atlas pose (centreline 258.8 mm); tendon slack length 140.0 mm.
- **extensor_digitorum** — origin: 1.1 cm² of surface on the humerus; insertion: 2.6 cm² of surface on the middle_phalanges (far end of the contact area); held on the radius at the level `ulnar_head` (fourth compartment under the extensor retinaculum); held on the third_metacarpal at the level `knuckle` (the hoods of the knuckles); wrist wrapping radius 12.1 mm on the back of the flexion axis (a positive turn of 138° in the atlas pose and 58° to 225° over the range of wrist flexion and deviation, counted from -38°); path 394.2 mm in the atlas pose (centreline 413.6 mm); tendon slack length 322.6 mm.
- **extensor_digiti_minimi** — origin: 0.7 cm² of surface on the humerus; insertion: 0.8 cm² of surface on the little_proximal_phalanx (far end of the contact area); held on the radius at the level `ulnar_head` (fifth compartment under the extensor retinaculum); wrist wrapping radius 8.2 mm on the back of the flexion axis (a positive turn of 155° in the atlas pose and 75° to 249° over the range of wrist flexion and deviation, counted from -18°); path 332.3 mm in the atlas pose (centreline 336.7 mm); tendon slack length 265.9 mm.
- **extensor_indicis** — origin: 5.6 cm² of surface on the ulna; insertion: 0.5 cm² of surface on the distal_phalanges (far end of the contact area); held on the radius at the level `ulnar_head` (fourth compartment under the extensor retinaculum); held on the third_metacarpal at the level `knuckle` (the hood of the knuckle); wrist wrapping radius 11.9 mm on the back of the flexion axis (a positive turn of 142° in the atlas pose and 61° to 229° over the range of wrist flexion and deviation, counted from -35°); path 205.9 mm in the atlas pose (centreline 227.2 mm); tendon slack length 145.7 mm.
- **extensor_pollicis_longus** — origin: 10.6 cm² of surface on the ulna; insertion: 0.9 cm² of surface on the thumb_distal_phalanx (far end of the contact area); held on the radius at the level `ulnar_head` (third compartment under the extensor retinaculum, beside the tubercle of the radius); wrist wrapping radius 10.6 mm on the back of the flexion axis (a positive turn of 150° in the atlas pose and 69° to 246° over the range of wrist flexion and deviation, counted from -23°); path 200.8 mm in the atlas pose (centreline 241.1 mm); tendon slack length 148.3 mm.
- **extensor_pollicis_brevis** — origin: 6.0 cm² of surface on the radius; insertion: 0.6 cm² of surface on the thumb_proximal_phalanx (far end of the contact area); held on the radius at the level `ulnar_head` (first compartment under the extensor retinaculum, on the styloid process of the radius); wrist wrapping radius 10.0 mm on the radial side of the deviation axis (a positive turn of 89° in the atlas pose and 12° to 127° over the range of wrist flexion and deviation, counted from -111°); path 119.8 mm in the atlas pose (centreline 152.3 mm); tendon slack length 80.3 mm.
- **abductor_pollicis_longus** — origin: 15.9 cm² of surface on the radius; insertion: 0.8 cm² of surface on the first_metacarpal (far end of the contact area); held on the radius at the level `ulnar_head` (first compartment under the extensor retinaculum, on the styloid process of the radius); wrist wrapping radius 15.0 mm on the radial side of the deviation axis (a positive turn of 63° in the atlas pose and 35° to 101° over the range of wrist flexion and deviation, counted from -112°); path 116.0 mm in the atlas pose (centreline 186.4 mm); tendon slack length 79.6 mm.
- **deltoid_clavicular** — origin: 11.6 cm² of surface on the clavicle; insertion: 0.9 cm² of surface on the humerus (far end of the contact area); held on the humerus at the level `humeral_neck` (the muscle closes round the bone below the head and keeps to its side of it); shoulder wrapping radius 28.0 mm (the head of the humerus 22.9 mm; the centreline passes its centre at 28.6 mm); path 173.4 mm in the atlas pose (centreline 209.8 mm); tendon slack length 62.8 mm.
- **deltoid_acromial** — origin: 8.3 cm² of surface on the scapula; insertion: 4.6 cm² of surface on the humerus (far end of the contact area); held on the humerus at the level `humeral_neck` (the muscle closes round the bone below the head and keeps to its side of it); shoulder wrapping radius 26.4 mm (the head of the humerus 22.9 mm; the centreline passes its centre at 27.0 mm); path 154.0 mm in the atlas pose (centreline 195.8 mm); tendon slack length 37.2 mm.
- **deltoid_spinal** — origin: 18.0 cm² of surface on the scapula; insertion: 1.3 cm² of surface on the humerus (far end of the contact area); held on the humerus at the level `humeral_neck` (the muscle closes round the bone below the head and keeps to its side of it); shoulder wrapping radius 52.3 mm (the head of the humerus 22.9 mm; the centreline passes its centre at 53.4 mm); path 168.4 mm in the atlas pose (centreline 279.5 mm); tendon slack length 72.9 mm.
- **supraspinatus** — origin: 36.6 cm² of surface on the scapula; insertion: 4.8 cm² of surface on the humerus (far end of the contact area); shoulder wrapping radius 22.9 mm (the head of the humerus 22.9 mm; the centreline passes its centre at 22.7 mm); path 93.8 mm in the atlas pose (centreline 161.3 mm); tendon slack length 33.9 mm.
- **infraspinatus** — origin: 73.5 cm² of surface on the scapula; insertion: 4.7 cm² of surface on the humerus (far end of the contact area); shoulder wrapping radius 21.3 mm (the head of the humerus 22.9 mm; the centreline passes its centre at 21.8 mm); path 112.6 mm in the atlas pose (centreline 223.1 mm); tendon slack length 27.6 mm.
- **teres_minor** — origin: 17.2 cm² of surface on the scapula; insertion: 2.9 cm² of surface on the humerus (far end of the contact area); shoulder wrapping radius 22.9 mm (the head of the humerus 22.9 mm; the centreline passes its centre at 22.9 mm); path 92.3 mm in the atlas pose (centreline 152.9 mm); tendon slack length 18.8 mm.
- **subscapularis** — origin: 25.0 cm² of surface on the scapula; insertion: 5.4 cm² of surface on the humerus (far end of the contact area); shoulder wrapping radius 21.4 mm (the head of the humerus 22.9 mm; the centreline passes its centre at 21.5 mm); path 102.7 mm in the atlas pose (centreline 221.2 mm); tendon slack length 48.0 mm.
- **teres_major** — origin: 15.1 cm² of surface on the scapula; insertion: 4.8 cm² of surface on the humerus (far end of the contact area); shaft of the humerus under the insertion: the bone's surface is 11.9 mm from its middle on average, the attachment area 13.1 mm, its centre 12.7 mm; the attachment is put 0.4 mm out and the cylinder has radius 12.9 mm; winds round the shaft, radius 12.9 mm (a negative turn of 30° in the atlas pose and -32° to 111° over the range of shoulder rotation, counted from -140°); path 111.0 mm in the atlas pose (centreline 143.8 mm); tendon slack length 36.5 mm.
- **pectoralis_major_clavicular** — origin: 14.9 cm² of surface on the clavicle; insertion: 2.3 cm² of surface on the humerus (far end of the contact area); shaft of the humerus under the insertion: the bone's surface is 11.1 mm from its middle on average, the attachment area 9.9 mm, its centre 9.6 mm; the attachment is put 0.3 mm out and the cylinder has radius 9.7 mm; shoulder wrapping radius 47.1 mm (the head of the humerus 22.9 mm; the centreline passes its centre at 48.1 mm); winds round the shaft, radius 9.7 mm (a negative turn of 81° in the atlas pose and 16° to 159° over the range of shoulder rotation, counted from -92°); path 166.0 mm in the atlas pose (centreline 208.4 mm); tendon slack length 21.8 mm.
- **pectoralis_major_sternocostal** — origin: 30.9 cm² of surface on the sternum; insertion: 3.6 cm² of surface on the humerus (far end of the contact area); shaft of the humerus under the insertion: the bone's surface is 11.2 mm from its middle on average, the attachment area 9.0 mm, its centre 8.7 mm; the attachment is put 0.3 mm out and the cylinder has radius 8.8 mm; shoulder wrapping radius 51.7 mm (the head of the humerus 22.9 mm; the centreline passes its centre at 52.8 mm); winds round the shaft, radius 8.8 mm (a negative turn of 52° in the atlas pose and -14° to 133° over the range of shoulder rotation, counted from -121°); path 195.1 mm in the atlas pose (centreline 276.9 mm); tendon slack length 95.4 mm.
- **pectoralis_major_abdominal** — origin: 8.9 cm² of surface on the front_of_chest; insertion: 3.8 cm² of surface on the humerus (far end of the contact area); shaft of the humerus under the insertion: the bone's surface is 11.8 mm from its middle on average, the attachment area 8.8 mm, its centre 8.4 mm; the attachment is put 0.4 mm out and the cylinder has radius 8.6 mm; shoulder wrapping radius 46.8 mm (the head of the humerus 22.9 mm; the centreline passes its centre at 47.7 mm); winds round the shaft, radius 8.6 mm (a negative turn of 17° in the atlas pose and -49° to 98° over the range of shoulder rotation, counted from -155°); path 225.5 mm in the atlas pose (centreline 250.6 mm); tendon slack length 146.8 mm.
- **coracobrachialis** — origin: 2.7 cm² of surface on the scapula; insertion: 7.5 cm² of surface on the humerus (whole contact area); shoulder wrapping radius 34.2 mm (the head of the humerus 22.9 mm; the centreline passes its centre at 34.9 mm); path 142.1 mm in the atlas pose (centreline 155.8 mm); tendon slack length 59.9 mm.
- **latissimus_dorsi_superior** — path of 5 points taken from the model `seth2019`; shaft of the humerus under the insertion: the bone's surface is 16.6 mm from its middle on average, the attachment area 16.6 mm, its centre 6.0 mm; the attachment is put 10.5 mm out and the cylinder has radius 16.2 mm; winds round the shaft, radius 16.2 mm (a negative turn of 86° in the atlas pose and 22° to 167° over the range of shoulder rotation, counted from -85°); path 235.9 mm in the atlas pose (centreline 235.9 mm); tendon slack length 37.1 mm.
- **latissimus_dorsi_middle** — path of 5 points taken from the model `seth2019`; shaft of the humerus under the insertion: the bone's surface is 12.2 mm from its middle on average, the attachment area 12.2 mm, its centre 6.6 mm; the attachment is put 5.7 mm out and the cylinder has radius 12.0 mm; winds round the shaft, radius 12.0 mm (a negative turn of 42° in the atlas pose and -16° to 117° over the range of shoulder rotation, counted from -129°); path 274.5 mm in the atlas pose (centreline 274.5 mm); tendon slack length 44.3 mm.
- **latissimus_dorsi_inferior** — path of 4 points taken from the model `seth2019`; its first point moved 84.0 mm back along its first segment; shaft of the humerus under the insertion: the bone's surface is 11.7 mm from its middle on average, the attachment area 11.7 mm, its centre 5.9 mm; the attachment is put 5.8 mm out and the cylinder has radius 11.5 mm; winds round the shaft, radius 11.5 mm (a negative turn of -22° in the atlas pose and -85° to 50° over the range of shoulder rotation, counted from -197°); path 323.9 mm in the atlas pose (centreline 323.9 mm); tendon slack length 63.2 mm.
- **triceps_long** — origin: 5.6 cm² of surface on the scapula; insertion: 4.8 cm² of surface on the ulna (whole contact area); shoulder wrapping radius 28.2 mm (the head of the humerus 22.9 mm; the centreline passes its centre at 28.8 mm); elbow wrapping radius 21.8 mm (a positive turn of 90° in the atlas pose and 77° to 223° over the range of elbow flexion, counted from -30°); path 255.2 mm in the atlas pose (centreline 305.1 mm); tendon slack length 154.0 mm.
- **triceps_lateral** — origin: 33.2 cm² of surface on the humerus; insertion: 2.3 cm² of surface on the ulna (whole contact area); elbow wrapping radius 21.3 mm (a positive turn of 95° in the atlas pose and 82° to 227° over the range of elbow flexion, counted from -25°); path 162.2 mm in the atlas pose (centreline 275.8 mm); tendon slack length 95.5 mm.
- **triceps_medial** — origin: 58.0 cm² of surface on the humerus; insertion: 8.2 cm² of surface on the ulna (whole contact area); elbow wrapping radius 18.1 mm (a positive turn of 92° in the atlas pose and 79° to 225° over the range of elbow flexion, counted from -28°); path 88.0 mm in the atlas pose (centreline 274.4 mm); tendon slack length 3.8 mm.

## How the model compares with measurements

Written in the specification; each statement is held by a test in `crates/biomech_arm/tests`.

- Strength. Peak forces come from the volumes of the atlas subject's own muscles (see Muscle strength), so the model is as strong as a man of 1.72 m and 65 kg with these muscles; latissimus dorsi, which the atlas does not draw, takes the volume measured in ten living young adults by the same rule. To compare it with strength measured in other people it is first scaled in proportion to their stature and body mass (lengths with stature, peak forces with body mass over stature, so that joint torque scales with body mass). Modelling round M-A (2026-11-16) refitted the specific tension by the method of saul2015 to Holzbaur et al. 2007's five men: 51.0 (SE 3.8) N/cm², indistinguishable from the 50.8 kept (`muscle_dynamics.rs`).
- Elbow strength (`atlas_arm.rs`). Scaled to the 30 men of Frey-Law et al. 2012 (1.801 m, 81.5 kg; registry id freylaw2012), the model holds 29.2, 47.7, 65.2, 64.7 and 54.0 N·m in flexion at 15, 40, 65, 90 and 110 degrees, against 56.4 (SD 13.5), 62.9 (14.8), 63.0 (12.9), 60.3 (12.6) and 56.4 (14.0) measured; and 35.6, 35.1, 35.4, 38.3 and 39.4 N·m in extension, against 40.2 (11.3), 50.5 (14.7), 52.8 (13.6), 50.7 (11.6) and 45.4 (10.8). Since modelling round M-A flexion at 15 degrees is 2.02 standard deviations below the mean, outside the two the test holds (1.90 before), and no operating length of the elbow flexors from 1.00 to 1.30 brings it inside (`muscle_dynamics.rs`); every other point is within two. Scaled to each of the five men of Holzbaur et al. 2007 (registry id holzbaur2007mom) in turn, it holds on average 0.89 of his elbow flexion moment (0.76 to 1.06) and 0.63 of his extension moment (0.48 to 0.81): the atlas triceps is small for extension as strong as theirs.
- Wrist strength (`atlas_forearm.rs`). Unscaled, against ten men of unrecorded size (Delp et al. 1996; registry id delp1996): extension 11.5 N·m at its greatest against 7.1 (SD 2.1) measured, 2.1 SD above the mean and outside the one SD the test holds (8.2 N·m, 0.5 SD, before modelling round M-A shortened the fibres of extensor carpi ulnaris, abductor pollicis longus and extensor pollicis brevis to those measured in living adults); radial deviation 11.9 against 11.0 (2.0); ulnar deviation 17.9 against 9.5 (2.2), above the strongest man measured; flexion 17.6 N·m at 40 degrees of flexion, where the measured moment peaked at 12.2 (3.7), and 19.2 N·m at 50 degrees of extension, where the measured moment fell. The model's extension moment no longer stays within 30 per cent of its peak from 30 degrees of flexion to 60 degrees of extension (6.7 N·m at 20 degrees of flexion). Scaled to each of the five men of Holzbaur et al. 2007, the model holds on average 0.98 of his wrist flexion moment and 0.67 of his wrist extension moment.
- Wrist moment arms (`atlas_forearm.rs`). Of the twelve measured in ten wrists by Garland et al. 2018 (six tendons, about flexion and about deviation; registry id garland2018), ten are within two standard deviations in the model. The two that are not are flexion moment arms of tendons that lie beside the wrist: extensor carpi ulnaris (model 2.7 mm flexing, measured 4.0 mm (SD 0.9) extending), whose tendon the model holds on the head of the ulna as its sheath does, so that it lies behind the flexion axis in supination, where the atlas draws it, and in front of it in neutral rotation, where it was measured; and abductor pollicis longus (model 2.5 mm extending, measured 6.8 mm (1.9) flexing), whose tendon the atlas draws 3 mm behind the flexion axis. Extensor pollicis brevis, in the same compartment, likewise extends in the model (7 mm) where a published figure shows it flexing (4 mm).
- The wrist's surfaces. Each tendon turns round one cylinder at the wrist: about the flexion axis, on the side (front or back) on which the atlas draws the tendon, or, for the four tendons beside the wrist, about the deviation axis. A tendon therefore cannot cross the axis its cylinder lies on, but nothing stops it crossing the other. The flexion moment arms of extensor carpi ulnaris, extensor pollicis brevis and abductor pollicis longus change sign within the wrist's range of flexion for that reason; about deviation only the tendons that lie on the deviation axis change sign within the range (extensor digitorum, extensor indicis, palmaris longus), and flexor carpi radialis at the very end of ulnar deviation.
- The forearm extensors at the elbow (`atlas_forearm.rs`). Gray 1918 (p. 323; registry id gray1918) has the extensors of the forearm assisting extension of the elbow. In the model extensor carpi radialis brevis, extensor carpi ulnaris and extensor digitorum straighten the elbow only near full extension and bend it at a right angle, with 15.8, 3.9 and 6.7 mm of leverage in neutral forearm rotation: each runs as one straight line from the lateral epicondyle, beside the elbow's axis, with no surface at the elbow to keep it behind that axis as the elbow bends. The same straight lines cross the forearm's axis of rotation, through the capitellum and the head and neck of the radius, in some postures (see Paths and bones); their origin on the lateral epicondyle lies close to that axis in many postures of the elbow, so a cylinder round the axis cannot carry them, and their paths are as before.
- Forearm rotation (`atlas_forearm.rs`). The moment arms of biceps, pronator teres, pronator quadratus, supinator and brachioradialis are within 3 mm of the range of three measured arms at three forearm positions (Ettema et al. 1998; registry id ettema1998), and the biceps' largest supination moment arm, 11.2 mm with the elbow flexed 85 degrees, is beside the 11.3 and 13.6 mm measured by Murray et al. 1995 (registry id murray1995). Flexor carpi radialis is the exception: it pronates with 0.1 mm in neutral rotation where 5.1 to 6.6 mm was measured, because its path runs straight from the medial epicondyle to the middle of the forearm, close to the forearm's axis.
- Fibre lengths (`atlas_forearm.rs`). On a grid over the full ranges of the joints each muscle crosses, with the tendon at slack length, every forearm, wrist and hand muscle's fibres stay between 0.4 and 1.7 of optimal length except two that shorten further with the elbow fully flexed: extensor carpi radialis longus (to 0.30) with the wrist fully extended and turned towards the thumb, and flexor carpi radialis (just under 0.40) with the wrist fully flexed. The long radial extensor's elbow moment arm, which agrees with those measured, takes three quarters of its optimal fibre length over the elbow's range by itself. With the elbow at a right angle both stay in range. Before modelling round M-A extensor carpi radialis brevis (0.27) and palmaris longus (0.34) did not either.
- Anconeus (`atlas_forearm.rs`). With its fibres at the length measured in living men at 90 degrees of elbow flexion (44 mm; Stevens et al. 2014, registry id stevens2014), the model's fascicles are within one standard deviation of those measured from 45 to 135 degrees. At full extension they are 26 mm where 38 mm (SD 7) was measured in the relaxed muscle: the atlas puts the origin 19 mm behind the elbow's axis, which gives the muscle up to 17 mm of leverage near extension.
- The shoulder is a ball joint at the centre of the head of the humerus with three coordinates; the shoulder blade and collar bone are fixed to the trunk, and the muscles that move them (trapezius, serratus anterior, the rhomboids, levator scapulae, pectoralis minor) are not in the model. In a living shoulder the shoulder blade supplies about a third of the arm's elevation. So an angle of the model's humerus against the trunk is not the same posture of the joint as that angle of a real arm; moment arms and strength measured on shoulders whose blades moved can only be compared loosely, and less well the higher the arm; and the model's ranges of shoulder motion, taken from whole-arm ranges, reach postures a glenohumeral joint alone cannot (180 degrees of abduction), where its fibre lengths mean little.
- Shoulder moment arms (`atlas_shoulder.rs`). Every shoulder muscle acts the way anatomy says in the postures tested. Against the largest moment arms measured in eight shoulders by Ackland et al. 2008 (registry id ackland2008), for fifteen muscle parts in abduction and in flexion and at the angle each was measured: three of the thirty have the other sign (the front of the deltoid in flexion at 120 degrees, where the model's has lost its leverage; the upper infraspinatus in abduction at 28 degrees and subscapularis at the start of flexion, where the model's single line passes 2 mm the other side of the joint centre); nine differ by more than 20 mm (supraspinatus and subscapularis in flexion, measured at 24 to 44 mm where the model gives 12 and -2 mm; the front of the deltoid in flexion at 120 degrees; the upper pectoralis major in both; the lower pectoralis major and the two lower latissimus dorsi bundles in flexion, 35 to 44 mm of extension leverage where 8 to 11 mm was measured).
- The deltoid's rotation leverage. Each part of the deltoid is held on the humerus where its centreline passes the lower edge of the head, which keeps the three parts to their sides of the joint. The atlas's rear deltoid is thick there (its centreline passes 53 mm from the centre of the head), and so the rear part turns the arm outward with 43 mm of leverage at the side and the front part inward with 20 mm. No measurement of the deltoid's rotation leverage is in the registry; these are probably several times too large. Without the held points the middle part is free to slide round the head of the humerus, to the front or the back of the joint.
- Shoulder strength (`atlas_shoulder.rs`). Scaled to each of the five men of Holzbaur et al. 2007 with the arm abducted 60 degrees, the model holds on average 0.40 of his abduction moment and 1.25 of his adduction moment (1.32 before modelling round M-A). The atlas deltoid is smaller than the average measured in living adults and its front part has 7 mm of abduction leverage at that height where 20 to 30 mm was measured; the atlas pectoralis major is larger than the average measured (469 against 290 cm³). The fixed shoulder blade leaves the abductors shorter and the adductors longer at 60 degrees than they would be.
- Rotator cuff fibre lengths (`atlas_shoulder.rs`). With the arm at the side the four cuff muscles' sarcomere lengths are those measured by Ward et al. 2006 (3.23, 3.18, 2.80 and 2.52 micrometres; registry id ward2006cuff), from which their tendon lengths are set. Over 75 degrees of abduction and of rotation either way they range over 1.44 to 3.23, 2.35 to 3.85, 2.13 to 3.71 and 1.66 to 3.62 micrometres, within or beside the ranges that study modelled. Since modelling round M-A every operating length is a sarcomere length divided by 2.70 micrometres, the length the fibre-length tables are normalised to, except the triceps', which is Murray et al. 2000's assumed 2.1 micrometres over their 2.8.
- Latissimus dorsi is not from the atlas. Its three bundles are those of the shoulder model of Seth et al. 2019, laid on the atlas by the bony landmarks of the trunk and humerus (see the notes under Muscles); their peak forces come from the whole muscle's volume measured in ten living adults (262.3 cm³, holzbaur2007vol), shared among them as that model's forces times fibre lengths are (502 N in all, against the model's 786.8 N). The lowest bundle's first point is moved 84 mm back along its first segment on the trunk, which gives it the free tendon measured at the humerus (63 mm; kwon2026, lin2025) and changes no moment arm. The atlas chest is deeper than that model's, so the bundles' points on the spine land 21 to 27 mm in front of the atlas spine. The lowest bundle flexes the shoulder with 10 mm at the start of flexion (it extends it beyond 10 degrees), and the uppermost abducts with 6 mm at the side.
- Fibre lengths of the shoulder muscles (`atlas_shoulder.rs`). On a grid over the shoulder's three full ranges every muscle that crosses only the shoulder stays between 0.49 and 1.52 of optimal length except supraspinatus, whose fibres, 5.5 cm since modelling round M-A (6.8 cm before), shorten to 0.38 of optimal length, outside the 0.4 the test holds. The two heads of biceps do not: with the arm abducted 180 degrees and the elbow fully flexed the short head's fibres are at 0.16 of optimal length and the long head's path is shorter than its tendon, where the muscle model has no state and a simulation stops. Pronator quadratus and supinator have fibres as long as their whole paths and take the shortest tendon (1 mm); teres major and the lowest latissimus dorsi bundle did before modelling round M-A.
- Paths and bones. Over the full ranges, the forearm and hand muscles' paths pass at most 7.1 mm inside a bone and the shoulder muscles' (the two heads of biceps and the long head of triceps among them) at most 11.4 mm, except the latissimus dorsi bundles (16 to 18 mm, in the humerus, at the ends of the shoulder's ranges); see the last table, which also gives the cause of each depth above 4 mm. The latissimus dorsi bundles' greatest depths are in poses a shoulder blade fixed to the trunk cannot stand for; over the poses it can, they are 9 to 16 mm, where their cylinder on the humerus is there but not lain on.
- The whole arm in motion (`atlas_shoulder.rs`). With all seven joints free and a kilogram held in the hand, the arm is driven by its muscles' excitations alone from hanging at the side to the shoulder flexed 50, abducted 20 and turned inward 20 degrees, the elbow bent 80, the forearm pronated 30 and the wrist extended 15 and deviated 5 degrees, in 1.5 s along a minimum-jerk motion, and held there for 0.5 s. The controller plans for the end of its activation horizon (`track_ahead`). With rigid tendons the muscles are never short of the joint forces asked for, every joint ends within 0.01 degrees of the target and at rest, and on the way the three shoulder coordinates stray at most 0.04, 0.03 and 0.19 degrees from the target motion, the elbow 0.15, forearm rotation 0.29, wrist flexion 0.14 and wrist deviation 0.30; the test holds every joint to 3 degrees. The fibres do 9.85 J of work and the joints' damping takes 0.87 J; the arm gains 8.98 J (11.07 J of height, less 2.10 J given up by passively stretched fibres), and the account closes to 1.5e-5 J, outside the 1e-5 J the test holds since modelling round M-A. The hardest-working muscles are infraspinatus (0.80 of full activation at most), the middle and front parts of the deltoid (0.68 and 0.56), supraspinatus (0.46) and the upper pectoralis major (0.44). With stretching tendons (the controller reckoning each muscle's force with its tendon as stretched as it is, `with_tendons_as_stretched`) the muscles are never short of the joint forces asked for, and the joints stray at most 0.12, 0.10 and 0.49 degrees at the shoulder, 0.49 at the elbow, 1.76 at forearm rotation, 2.18 at wrist flexion and 1.78 at wrist deviation, and end within 0.28 degrees of the target; but since modelling round M-A the wrist is still swinging, about a degree either way, at the end of the half second's hold, which the test does not allow (before: strays of at most 1.06 degrees, at rest within 0.16). The swing comes with the force-velocity curve refitted to the measured curvature (with the published curve the wrist settles and strays at most 1.11 degrees); the fibres do 10.52 J and the damping takes 0.87 J; the arm gains 9.65 J (11.07 J of height, 0.47 J more stored in the tendons, less 1.89 J from passively stretched fibres), and the account closes to 5e-6 J. With the tendons reckoned at slack length, as the controller does unless asked, the run now stops at 1.31 s, its time step too small, which the shortened fibres of extensor carpi ulnaris cause (with the published 6.2 cm the run ends with wrist flexion 2.1 degrees from the target; before modelling round M-A it ended 8.2 degrees from it). Earlier measurements of the controller's own lag (asked for the activations wanted at the present instant, `track`, forearm rotation fell 5.8 degrees behind; every stray grew in proportion to the activation horizon) were made before modelling round M-A. The whole-arm run needed a change to the load-sharing solver (`share_load`), which scales each joint's forces by that joint's strongest muscle.

## Muscle strength

Peak force is the specific tension, 50.8 N/cm² (source `saul2015`), times the muscle's cross-section: the volume enclosed by its atlas surface divided by its optimal fibre length. Calibrated by the source's method. Saul et al. 2015 fitted one specific tension, 50.8 N/cm², for all 50 muscle-tendon units of their model to the muscle volumes and joint moments of the same five living young men (holzbaur2007vol, holzbaur2007mom), with cross-section defined as volume over optimal fibre length. Refitted the same way to this model in modelling round M-A (2026-11-16), after its fibre lengths, pennation, operating lengths and tendon strains were derived from the measurements: the one value that brings the model's shoulder abduction and adduction, elbow flexion and extension and wrist flexion and extension moments, scaled to each of the five men, closest in N·m to the 30 moments they produced (least squares; crates/biomech_arm/tests/muscle_dynamics.rs) is 1.0045 times 50.8, 51.0 N/cm², with a standard error of 0.075 (3.8 N/cm²) and a root-mean-square residual of 24.3 N·m against a mean moment of 57.9 N·m. The refit does not differ from 50.8 by more than a sixteenth of its own standard error, so 50.8 is kept (and with it the same constant of the tissue specification). The residual is set by the joints, not by this constant: the model holds 0.40 of the men's shoulder abduction and 1.25 of their adduction, 0.89 and 0.63 of elbow flexion and extension, 0.98 and 0.67 of wrist flexion and extension. Weighting each moment by its own size instead (least squares on the ratios) gives 55.6 N/cm². Measured whole-muscle values are lower (persad2024's quality-weighted median 26.8, IQR 20 to 43; corrected voluntary contractions 27 to 36), which with this model's cross-sections would halve its strength against these men (register finding specific-tension-by-method); the fibre-length corrections did not move the refit toward them. The atlas surface of a muscle includes whatever tendon the atlas draws as part of it, so the volume of a muscle with a long tendon, and with it its force, is somewhat too large.

| muscle | atlas surface | volume (cm³) | optimal fibre length (cm) | cross-section (cm²) | peak force (N) |
|---|---|---|---|---|---|
| biceps_long | FJ1478 | 95.5 | 11.6 | 8.23 | 418.0 |
| biceps_short | FJ1512 | 74.0 | 13.2 | 5.61 | 284.8 |
| brachialis | FJ1486 | 76.7 | 8.6 | 8.92 | 453.1 |
| brachioradialis | FJ1487 | 79.1 | 17.3 | 4.57 | 232.3 |
| pronator_teres | FJ1474 | 12.1 | 4.9 | 2.48 | 125.9 |
| pronator_teres_ulnar | FJ1516 | 4.9 | 4.9 | 1.01 | 51.2 |
| pronator_quadratus | FJ1503 | 6.6 | 2.8 | 2.34 | 118.9 |
| supinator | FJ1505 | 11.3 | 3.3 | 3.42 | 173.9 |
| anconeus | FJ1485 | 7.5 | 4.4 | 1.70 | 86.2 |
| extensor_carpi_radialis_longus | FJ1490 | 25.3 | 8.1 | 3.12 | 158.6 |
| extensor_carpi_radialis_brevis | FJ1489 | 19.8 | 5.9 | 3.35 | 170.2 |
| extensor_carpi_ulnaris | FJ1472 | 10.3 | 4.1 | 2.51 | 127.4 |
| extensor_carpi_ulnaris_ulnar | FJ1517 | 6.3 | 4.1 | 1.54 | 78.4 |
| flexor_carpi_radialis | FJ1496 | 22.0 | 6.3 | 3.49 | 177.1 |
| flexor_carpi_ulnaris | FJ1473 | 26.1 | 5.1 | 5.11 | 259.5 |
| flexor_carpi_ulnaris_ulnar | FJ1518 | 20.3 | 5.1 | 3.98 | 202.4 |
| palmaris_longus | FJ1502 | 15.7 | 6.4 | 2.46 | 125.0 |
| flexor_digitorum_superficialis | FJ1475 | 47.7 | 7.5 | 6.31 | 320.7 |
| flexor_digitorum_superficialis_radial | FJ1499 | 16.8 | 7.5 | 2.22 | 112.8 |
| flexor_digitorum_profundus | FJ1497 | 54.0 | 7.9 | 6.87 | 348.8 |
| flexor_pollicis_longus | FJ1498 | 5.4 | 5.5 | 0.99 | 50.3 |
| extensor_digitorum | FJ1492 | 29.1 | 6.8 | 4.30 | 218.5 |
| extensor_digiti_minimi | FJ1491 | 6.7 | 6.8 | 0.99 | 50.1 |
| extensor_indicis | FJ1493 | 3.0 | 5.9 | 0.51 | 26.0 |
| extensor_pollicis_longus | FJ1495 | 5.0 | 5.4 | 0.92 | 47.0 |
| extensor_pollicis_brevis | FJ1494 | 3.7 | 3.7 | 0.99 | 50.4 |
| abductor_pollicis_longus | FJ1484 | 15.9 | 3.8 | 4.19 | 213.0 |
| deltoid_clavicular | FJ1468 | 55.0 | 9.8 | 5.61 | 285.1 |
| deltoid_acromial | FJ1467 | 93.2 | 10.8 | 8.63 | 438.2 |
| deltoid_spinal | FJ1513 | 170.3 | 13.7 | 12.43 | 631.3 |
| supraspinatus | FJ1506 | 33.6 | 5.5 | 6.12 | 310.8 |
| infraspinatus | FJ1500 | 106.3 | 7.6 | 13.98 | 710.4 |
| teres_minor | FJ1508 | 32.8 | 7.4 | 4.43 | 225.0 |
| subscapularis | FJ1504 | 46.5 | 6.2 | 7.50 | 380.9 |
| teres_major | FJ1507 | 37.4 | 10.9 | 3.43 | 174.5 |
| pectoralis_major_clavicular | FJ1447 | 47.2 | 14.4 | 3.28 | 166.6 |
| pectoralis_major_sternocostal | FJ1464 | 397.1 | 13.8 | 28.78 | 1461.8 |
| pectoralis_major_abdominal | FJ1446 | 25.1 | 13.8 | 1.82 | 92.4 |
| coracobrachialis | FJ1488 | 21.1 | 9.3 | 2.26 | 115.0 |
| latissimus_dorsi_superior | none | 53.4 (stated) | 21.1 | 2.53 | 128.6 |
| latissimus_dorsi_middle | none | 105.1 (stated) | 26.6 | 3.96 | 201.0 |
| latissimus_dorsi_inferior | none | 103.9 (stated) | 30.6 | 3.39 | 172.4 |
| triceps_long | FJ1479 | 133.2 | 13.4 | 9.94 | 505.1 |
| triceps_lateral | FJ1477 | 129.9 | 9.0 | 14.43 | 733.2 |
| triceps_medial | FJ1480 | 64.1 | 11.4 | 5.63 | 285.8 |

The same, summed over the atlas surfaces that make up one muscle of the published tables. Measured volumes are the mean and standard deviation of ten young adults, five of them women, from magnetic resonance images (source `holzbaur2007vol`, Table 2); the published model's peak forces are those of a 50th-percentile man with a specific tension of 140 N/cm² at the shoulder and elbow and 45 N/cm² in the forearm and hand (source `holzbaur2005`, Table 1).

| muscle | atlas surfaces | atlas volume (cm³) | measured volume (cm³) | model peak force (N) | published model's peak force (N) |
|---|---|---|---|---|---|
| BIC | biceps_long, biceps_short | 169.5 | 143.7 (68.7) | 702.8 | 1059.9 (BIClong + BICshort) |
| BRA | brachialis | 76.7 | 143.7 (63.7) | 453.1 | 987.3 (BRA) |
| BRD | brachioradialis | 79.1 | 65.1 (36.0) | 232.3 | 261.3 (BRD) |
| PT | pronator_teres, pronator_teres_ulnar | 17.1 | 38.4 (17.2) | 177.1 | 566.2 (PT) |
| PQ | pronator_quadratus | 6.6 | 11.2 (5.8) | 118.9 | 75.5 (PQ) |
| SUP | supinator | 11.3 | 19.7 (8.4) | 173.9 | 476.0 (SUP) |
| ANC | anconeus | 7.5 | 10.8 (5.2) | 86.2 | 350.0 (ANC) |
| ECRL | extensor_carpi_radialis_longus | 25.3 | 37.5 (19.0) | 158.6 | 304.9 (ECRL) |
| ECRB | extensor_carpi_radialis_brevis | 19.8 | 21.6 (9.1) | 170.2 | 100.5 (ECRB) |
| ECU | extensor_carpi_ulnaris, extensor_carpi_ulnaris_ulnar | 16.6 | 17.0 (7.4) | 205.9 | 93.2 (ECU) |
| FCR | flexor_carpi_radialis | 22.0 | 34.8 (17.1) | 177.1 | 74.0 (FCR) |
| FCU | flexor_carpi_ulnaris, flexor_carpi_ulnaris_ulnar | 46.4 | 37.1 (13.6) | 461.9 | 128.9 (FCU) |
| PL | palmaris_longus | 15.7 | 10.0 (3.9) | 125.0 | 26.7 (PL) |
| FDS | flexor_digitorum_superficialis, flexor_digitorum_superficialis_radial | 64.4 | 74.2 (27.4) | 433.5 | 226.6 (FDSI + FDSL + FDSM + FDSR) |
| FDP | flexor_digitorum_profundus | 54.0 | 91.6 (39.3) | 348.8 | 293.8 (FDPI + FDPL + FDPM + FDPR) |
| FPL | flexor_pollicis_longus | 5.4 | 17.1 (6.3) | 50.3 | 77.2 (FPL) |
| EDC | extensor_digitorum | 29.1 | 28.6 (12.7) | 218.5 | 100.7 (EDCI + EDCL + EDCM + EDCR) |
| EDM | extensor_digiti_minimi | 6.7 | 7.0 (3.4) | 50.1 | 25.3 (EDM) |
| EIP | extensor_indicis | 3.0 | 4.2 (1.6) | 26.0 | 21.7 (EIP) |
| EPL | extensor_pollicis_longus | 5.0 | 6.6 (3.4) | 47.0 | 39.5 (EPL) |
| EPB | extensor_pollicis_brevis | 3.7 | 4.4 (2.2) | 50.4 | 14.2 (EPB) |
| APL | abductor_pollicis_longus | 15.9 | 11.9 (5.7) | 213.0 | 59.5 (APL) |
| DELT | deltoid_clavicular, deltoid_acromial, deltoid_spinal | 318.4 | 380.5 (157.7) | 1354.7 | 2545.1 (DELT1 + DELT2 + DELT3) |
| SUPRA | supraspinatus | 33.6 | 50.0 (20.4) | 310.8 | 487.8 (SUPRA) |
| INFRA | infraspinatus | 106.3 | 118.6 (46.7) | 710.4 | 1210.8 (INFRA) |
| TMIN | teres_minor | 32.8 | 28.0 (13.9) | 225.0 | 354.3 (TMIN) |
| SUBSCAP | subscapularis | 46.5 | 164.5 (63.9) | 380.9 | 1377.8 (SUBSCAP) |
| TMAJ | teres_major | 37.4 | 32.7 (16.3) | 174.5 | 425.4 (TMAJ) |
| PEC | pectoralis_major_clavicular, pectoralis_major_sternocostal, pectoralis_major_abdominal | 469.4 | 290.0 (169.0) | 1720.8 | 1270.3 (PMAJ1 + PMAJ2 + PMAJ3) |
| CORACO | coracobrachialis | 21.1 | 25.2 (16.6) | 115.0 | 242.5 (CORB) |
| LAT | latissimus_dorsi_superior, latissimus_dorsi_middle, latissimus_dorsi_inferior | — | 262.3 (147.2) | 502.0 | 1059.9 (LAT1 + LAT2 + LAT3) |
| TRI | triceps_long, triceps_lateral, triceps_medial | 327.3 | 372.1 (177.3) | 1524.2 | 2047.1 (TRIlat + TRIlong + TRImed) |

## Elbow flexion moment arms (mm), forearm pronation 0°

Other joints at zero. Positive flexes the elbow.

| muscle | 0° | 10° | 20° | 30° | 40° | 50° | 60° | 70° | 80° | 90° | 100° | 110° | 120° | 130° | peak (20–120°) | at |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| biceps_long | 15.4 | 15.4 | 15.4 | 21.0 | 26.9 | 32.3 | 36.9 | 40.8 | 43.7 | 45.5 | 45.9 | 45.0 | 42.5 | 38.3 | 45.9 | 98° |
| biceps_short | 15.4 | 15.4 | 15.8 | 22.2 | 28.2 | 33.5 | 38.0 | 41.7 | 44.4 | 45.8 | 46.0 | 44.7 | 41.8 | 37.4 | 46.1 | 96° |
| brachialis | 11.4 | 11.4 | 11.4 | 11.4 | 14.1 | 17.4 | 20.3 | 23.0 | 25.2 | 26.8 | 27.9 | 28.2 | 27.7 | 26.1 | 28.2 | 109° |
| brachioradialis | 13.0 | 13.0 | 17.3 | 24.2 | 30.8 | 36.7 | 41.9 | 46.2 | 49.4 | 51.4 | 52.0 | 51.0 | 48.2 | 43.6 | 52.0 | 99° |
| pronator_teres | 10.3 | 10.3 | 10.3 | 10.3 | 10.3 | 10.5 | 10.5 | 10.2 | 9.5 | 8.5 | 7.2 | 5.6 | 3.9 | 1.9 | 10.5 | 55° |
| anconeus | -16.7 | -15.8 | -14.6 | -13.2 | -11.5 | -10.2 | -10.3 | -10.3 | -10.3 | -10.3 | -10.4 | -10.4 | -10.4 | -10.4 | -14.6 | 20° |
| extensor_carpi_radialis_longus | 4.9 | 4.9 | 4.9 | 8.6 | 13.1 | 17.3 | 21.1 | 24.5 | 27.2 | 29.3 | 30.5 | 30.9 | 30.4 | 28.8 | 30.9 | 109° |
| extensor_carpi_radialis_brevis | -9.0 | -6.2 | -3.2 | -0.1 | 3.0 | 6.0 | 8.8 | 11.5 | 13.8 | 15.8 | 17.4 | 18.5 | 19.0 | 19.0 | 19.0 | 120° |
| extensor_carpi_ulnaris | -15.0 | -13.9 | -12.5 | -10.7 | -8.6 | -6.3 | -3.8 | -1.3 | 1.3 | 3.9 | 6.3 | 8.6 | 10.7 | 12.5 | -12.5 | 20° |
| flexor_carpi_radialis | 1.7 | 3.8 | 5.7 | 7.5 | 9.1 | 10.4 | 11.5 | 12.2 | 12.6 | 12.7 | 12.3 | 11.5 | 10.4 | 8.9 | 12.7 | 86° |
| flexor_carpi_ulnaris | -8.5 | -7.3 | -5.9 | -4.3 | -2.6 | -0.9 | 0.9 | 2.6 | 4.3 | 5.8 | 7.2 | 8.4 | 9.4 | 10.1 | 9.4 | 120° |
| palmaris_longus | -0.8 | 1.2 | 3.1 | 4.9 | 6.6 | 8.2 | 9.5 | 10.6 | 11.3 | 11.8 | 11.9 | 11.6 | 11.0 | 10.0 | 11.9 | 98° |
| flexor_digitorum_superficialis | -1.6 | -1.0 | -0.3 | 0.4 | 1.0 | 1.6 | 2.2 | 2.7 | 3.2 | 3.5 | 3.7 | 3.9 | 3.9 | 3.8 | 3.9 | 116° |
| extensor_digitorum | -12.9 | -11.4 | -9.6 | -7.6 | -5.3 | -3.0 | -0.5 | 2.0 | 4.4 | 6.7 | 8.8 | 10.7 | 12.3 | 13.6 | 12.3 | 120° |
| extensor_digiti_minimi | -11.5 | -11.4 | -11.0 | -10.3 | -9.3 | -8.1 | -6.6 | -4.9 | -3.1 | -1.3 | 0.6 | 2.5 | 4.4 | 6.1 | -11.0 | 20° |
| triceps_long | -22.1 | -22.2 | -21.8 | -21.8 | -21.8 | -21.8 | -21.8 | -21.8 | -21.8 | -21.8 | -21.8 | -21.8 | -21.8 | -21.8 | -21.8 | 120° |
| triceps_lateral | -21.6 | -21.3 | -21.2 | -21.2 | -21.2 | -21.2 | -21.2 | -21.2 | -21.2 | -21.2 | -21.2 | -21.2 | -21.2 | -21.2 | -21.2 | 120° |
| triceps_medial | -18.4 | -18.0 | -18.0 | -18.1 | -18.1 | -18.1 | -18.1 | -18.1 | -18.1 | -18.1 | -18.1 | -18.1 | -18.1 | -18.1 | -18.1 | 120° |

## Elbow flexion moment arms (mm), forearm pronation -75°

Other joints at zero. Positive flexes the elbow.

| muscle | 0° | 10° | 20° | 30° | 40° | 50° | 60° | 70° | 80° | 90° | 100° | 110° | 120° | 130° | peak (20–120°) | at |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| biceps_long | 15.5 | 16.8 | 23.3 | 29.3 | 34.8 | 39.5 | 43.4 | 46.2 | 47.8 | 48.0 | 46.8 | 43.9 | 39.3 | 33.0 | 48.1 | 87° |
| biceps_short | 15.4 | 18.0 | 24.5 | 30.5 | 35.9 | 40.5 | 44.1 | 46.6 | 47.9 | 47.7 | 46.0 | 42.7 | 37.8 | 31.3 | 48.0 | 84° |
| brachialis | 11.4 | 11.4 | 11.4 | 11.4 | 14.1 | 17.4 | 20.3 | 23.0 | 25.2 | 26.8 | 27.9 | 28.2 | 27.7 | 26.1 | 28.2 | 109° |
| brachioradialis | 13.1 | 13.1 | 13.1 | 19.5 | 26.5 | 32.9 | 38.8 | 43.8 | 48.0 | 51.0 | 52.7 | 52.9 | 51.4 | 48.1 | 53.0 | 106° |
| pronator_teres | 10.1 | 10.1 | 10.1 | 10.1 | 10.1 | 10.1 | 10.2 | 10.2 | 9.8 | 9.1 | 8.1 | 6.8 | 5.2 | 3.4 | 10.2 | 63° |
| anconeus | -16.7 | -15.8 | -14.6 | -13.2 | -11.5 | -10.2 | -10.3 | -10.3 | -10.3 | -10.3 | -10.4 | -10.4 | -10.4 | -10.4 | -14.6 | 20° |
| extensor_carpi_radialis_longus | 4.9 | 4.9 | 4.9 | 4.9 | 9.5 | 14.0 | 18.2 | 22.0 | 25.3 | 27.9 | 29.9 | 31.0 | 31.3 | 30.6 | 31.3 | 118° |
| extensor_carpi_radialis_brevis | -11.3 | -8.6 | -5.7 | -2.7 | 0.5 | 3.6 | 6.6 | 9.4 | 12.0 | 14.4 | 16.3 | 17.8 | 18.8 | 19.3 | 18.8 | 120° |
| extensor_carpi_ulnaris | -15.0 | -13.9 | -12.5 | -10.7 | -8.6 | -6.3 | -3.8 | -1.3 | 1.3 | 3.9 | 6.3 | 8.6 | 10.7 | 12.5 | -12.5 | 20° |
| flexor_carpi_radialis | 2.6 | 4.6 | 6.5 | 8.2 | 9.7 | 10.9 | 11.9 | 12.5 | 12.7 | 12.6 | 12.0 | 11.1 | 9.8 | 8.1 | 12.7 | 81° |
| flexor_carpi_ulnaris | -8.5 | -7.3 | -5.9 | -4.3 | -2.6 | -0.9 | 0.9 | 2.6 | 4.3 | 5.8 | 7.2 | 8.4 | 9.4 | 10.1 | 9.4 | 120° |
| palmaris_longus | 0.6 | 2.6 | 4.4 | 6.2 | 7.8 | 9.2 | 10.3 | 11.2 | 11.7 | 11.9 | 11.8 | 11.2 | 10.3 | 9.1 | 11.9 | 91° |
| flexor_digitorum_superficialis | -1.3 | -0.6 | 0.0 | 0.7 | 1.3 | 1.9 | 2.5 | 3.0 | 3.3 | 3.6 | 3.8 | 3.9 | 3.8 | 3.7 | 3.9 | 111° |
| extensor_digitorum | -13.6 | -12.3 | -10.6 | -8.7 | -6.5 | -4.2 | -1.8 | 0.7 | 3.1 | 5.5 | 7.7 | 9.8 | 11.5 | 13.0 | 11.5 | 120° |
| extensor_digiti_minimi | -11.4 | -11.4 | -11.1 | -10.5 | -9.6 | -8.4 | -7.0 | -5.3 | -3.6 | -1.7 | 0.2 | 2.1 | 3.9 | 5.6 | -11.1 | 20° |
| triceps_long | -22.1 | -22.2 | -21.8 | -21.8 | -21.8 | -21.8 | -21.8 | -21.8 | -21.8 | -21.8 | -21.8 | -21.8 | -21.8 | -21.8 | -21.8 | 120° |
| triceps_lateral | -21.6 | -21.3 | -21.2 | -21.2 | -21.2 | -21.2 | -21.2 | -21.2 | -21.2 | -21.2 | -21.2 | -21.2 | -21.2 | -21.2 | -21.2 | 120° |
| triceps_medial | -18.4 | -18.0 | -18.0 | -18.1 | -18.1 | -18.1 | -18.1 | -18.1 | -18.1 | -18.1 | -18.1 | -18.1 | -18.1 | -18.1 | -18.1 | 120° |

## Elbow flexion moment arms (mm), forearm pronation 60°

Other joints at zero. Positive flexes the elbow.

| muscle | 0° | 10° | 20° | 30° | 40° | 50° | 60° | 70° | 80° | 90° | 100° | 110° | 120° | 130° | peak (20–120°) | at |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| biceps_long | 15.4 | 15.4 | 15.4 | 15.4 | 19.1 | 25.3 | 31.1 | 36.2 | 40.5 | 43.9 | 46.2 | 47.3 | 46.8 | 44.8 | 47.3 | 112° |
| biceps_short | 15.4 | 15.4 | 15.4 | 15.4 | 20.7 | 26.9 | 32.6 | 37.6 | 41.8 | 45.0 | 47.0 | 47.7 | 47.0 | 44.7 | 47.7 | 110° |
| brachialis | 11.4 | 11.4 | 11.4 | 11.4 | 14.1 | 17.4 | 20.3 | 23.0 | 25.2 | 26.8 | 27.9 | 28.2 | 27.7 | 26.1 | 28.2 | 109° |
| brachioradialis | 12.7 | 12.7 | 13.9 | 20.7 | 27.2 | 33.2 | 38.5 | 43.0 | 46.5 | 48.9 | 49.9 | 49.5 | 47.5 | 43.7 | 50.0 | 102° |
| pronator_teres | 10.5 | 10.5 | 10.5 | 10.5 | 10.5 | 10.6 | 10.7 | 10.4 | 9.7 | 8.8 | 7.5 | 5.9 | 4.2 | 2.2 | 10.7 | 56° |
| anconeus | -16.7 | -15.8 | -14.6 | -13.2 | -11.5 | -10.2 | -10.3 | -10.3 | -10.3 | -10.3 | -10.4 | -10.4 | -10.4 | -10.4 | -14.6 | 20° |
| extensor_carpi_radialis_longus | 4.7 | 4.7 | 4.7 | 7.6 | 12.0 | 16.1 | 19.9 | 23.2 | 25.9 | 28.0 | 29.3 | 29.8 | 29.4 | 28.0 | 29.8 | 111° |
| extensor_carpi_radialis_brevis | -9.0 | -6.2 | -3.3 | -0.4 | 2.6 | 5.5 | 8.3 | 10.9 | 13.2 | 15.2 | 16.7 | 17.8 | 18.4 | 18.4 | 18.4 | 120° |
| extensor_carpi_ulnaris | -15.0 | -13.9 | -12.5 | -10.7 | -8.6 | -6.3 | -3.8 | -1.3 | 1.3 | 3.9 | 6.3 | 8.6 | 10.7 | 12.5 | -12.5 | 20° |
| flexor_carpi_radialis | 0.4 | 2.5 | 4.5 | 6.3 | 8.1 | 9.6 | 10.8 | 11.8 | 12.4 | 12.7 | 12.6 | 12.1 | 11.2 | 9.9 | 12.7 | 92° |
| flexor_carpi_ulnaris | -8.5 | -7.3 | -5.9 | -4.3 | -2.6 | -0.9 | 0.9 | 2.6 | 4.3 | 5.8 | 7.2 | 8.4 | 9.4 | 10.1 | 9.4 | 120° |
| palmaris_longus | -1.7 | 0.2 | 2.2 | 4.1 | 5.8 | 7.5 | 8.9 | 10.1 | 11.0 | 11.6 | 11.9 | 11.8 | 11.4 | 10.5 | 11.9 | 103° |
| flexor_digitorum_superficialis | -1.8 | -1.2 | -0.5 | 0.1 | 0.8 | 1.4 | 2.0 | 2.6 | 3.0 | 3.4 | 3.7 | 3.8 | 3.9 | 3.8 | 3.9 | 119° |
| extensor_digitorum | -12.5 | -11.0 | -9.2 | -7.1 | -4.9 | -2.5 | -0.1 | 2.4 | 4.8 | 7.0 | 9.1 | 10.9 | 12.5 | 13.7 | 12.5 | 120° |
| extensor_digiti_minimi | -11.4 | -11.3 | -10.9 | -10.1 | -9.0 | -7.7 | -6.2 | -4.5 | -2.7 | -0.8 | 1.1 | 3.0 | 4.8 | 6.4 | -10.9 | 20° |
| triceps_long | -22.1 | -22.2 | -21.8 | -21.8 | -21.8 | -21.8 | -21.8 | -21.8 | -21.8 | -21.8 | -21.8 | -21.8 | -21.8 | -21.8 | -21.8 | 120° |
| triceps_lateral | -21.6 | -21.3 | -21.2 | -21.2 | -21.2 | -21.2 | -21.2 | -21.2 | -21.2 | -21.2 | -21.2 | -21.2 | -21.2 | -21.2 | -21.2 | 120° |
| triceps_medial | -18.4 | -18.0 | -18.0 | -18.1 | -18.1 | -18.1 | -18.1 | -18.1 | -18.1 | -18.1 | -18.1 | -18.1 | -18.1 | -18.1 | -18.1 | 120° |

## Shoulder flexion moment arms (mm)

Other joints at zero. Positive raises the arm forward. The shoulder blade does not move in this model, so the angle is of the humerus against the trunk.

| muscle | -40° | -20° | 0° | 20° | 40° | 60° | 80° | 100° | 120° | mean |
|---|---|---|---|---|---|---|---|---|---|---|
| biceps_long | -5.5 | -0.7 | 4.2 | 8.0 | 10.2 | 11.1 | 10.8 | 9.6 | 7.4 | 6.1 |
| biceps_short | 13.4 | 19.9 | 24.4 | 26.3 | 25.0 | 20.4 | 12.8 | 3.3 | -6.7 | 15.4 |
| deltoid_clavicular | 10.1 | 14.0 | 15.7 | 17.1 | 17.6 | 15.7 | 11.1 | 4.1 | -3.9 | 11.3 |
| deltoid_acromial | -11.5 | -7.5 | -1.8 | 4.5 | 9.5 | 12.6 | 14.0 | 14.1 | 13.3 | 5.3 |
| deltoid_spinal | 6.4 | -11.9 | -25.9 | -34.3 | -38.7 | -40.6 | -40.6 | -38.0 | -30.1 | -28.2 |
| supraspinatus | 10.4 | 12.2 | 12.0 | 11.1 | 9.8 | 8.1 | 5.8 | 3.3 | 0.4 | 8.1 |
| infraspinatus | 5.2 | 4.3 | 3.1 | 1.7 | 0.1 | -1.5 | -3.0 | -4.2 | -5.1 | 0.1 |
| teres_minor | -0.1 | -2.0 | -3.7 | -5.0 | -5.8 | -6.1 | -5.6 | -4.4 | -2.4 | -3.9 |
| subscapularis | -8.7 | -5.9 | -2.5 | 1.4 | 5.0 | 8.0 | 10.2 | 11.5 | 11.6 | 3.4 |
| teres_major | 8.1 | -10.7 | -26.4 | -35.9 | -39.1 | -37.4 | -32.1 | -24.4 | -14.9 | -23.6 |
| pectoralis_major_clavicular | 18.7 | 24.9 | 28.9 | 29.9 | 27.0 | 19.9 | 9.0 | -3.9 | -16.1 | 15.4 |
| pectoralis_major_sternocostal | 37.6 | 37.7 | 32.8 | 22.6 | 8.0 | -8.3 | -22.8 | -33.0 | -37.9 | 4.1 |
| pectoralis_major_abdominal | 41.2 | 32.8 | 18.9 | 1.3 | -16.5 | -31.2 | -40.6 | -43.8 | -43.0 | -9.0 |
| coracobrachialis | 14.4 | 18.7 | 22.6 | 24.6 | 23.7 | 19.5 | 11.8 | 1.8 | -8.6 | 14.3 |
| latissimus_dorsi_superior | -7.3 | -15.1 | -19.8 | -21.3 | -20.1 | -17.1 | -12.6 | -7.2 | -1.4 | -13.5 |
| latissimus_dorsi_middle | 21.7 | 2.8 | -17.3 | -31.4 | -37.9 | -38.5 | -34.9 | -28.6 | -20.5 | -20.5 |
| latissimus_dorsi_inferior | 44.0 | 32.1 | 9.7 | -17.1 | -36.7 | -45.6 | -46.7 | -42.8 | -35.7 | -15.4 |
| triceps_long | 4.6 | -8.1 | -19.5 | -27.8 | -32.0 | -32.1 | -28.5 | -22.0 | -16.5 | -20.2 |

## Shoulder abduction moment arms (mm)

Other joints at zero. Positive raises the arm sideways.

| muscle | 0° | 15° | 30° | 45° | 60° | 75° | 90° | 105° | 120° | mean |
|---|---|---|---|---|---|---|---|---|---|---|
| biceps_long | -17.9 | -15.6 | -10.2 | -0.1 | 10.2 | 15.6 | 17.9 | 18.8 | 19.1 | 4.2 |
| biceps_short | -25.4 | -22.0 | -17.3 | -11.6 | -5.3 | 1.4 | 7.9 | 14.0 | 19.4 | -4.3 |
| deltoid_clavicular | -10.9 | -7.1 | -2.5 | 2.5 | 7.1 | 10.9 | 14.1 | 17.4 | 20.0 | 5.7 |
| deltoid_acromial | 24.1 | 24.3 | 24.2 | 23.8 | 25.2 | 25.3 | 23.3 | 17.9 | 7.7 | 21.8 |
| deltoid_spinal | -15.3 | -11.8 | -7.9 | -3.7 | 0.6 | 4.9 | 9.1 | 12.8 | 16.2 | 0.6 |
| supraspinatus | 19.5 | 19.4 | 19.0 | 18.4 | 17.5 | 16.5 | 15.0 | 12.1 | 7.8 | 16.1 |
| infraspinatus | -10.7 | -6.4 | -0.8 | 4.9 | 9.6 | 12.9 | 15.0 | 16.3 | 17.4 | 6.5 |
| teres_minor | -19.3 | -18.6 | -16.9 | -13.4 | -6.5 | 3.4 | 11.6 | 16.0 | 18.1 | -2.8 |
| subscapularis | 7.3 | 5.7 | 3.8 | 1.6 | -0.7 | -2.9 | -5.0 | -6.7 | -8.2 | -0.6 |
| teres_major | -18.7 | -28.5 | -34.8 | -37.8 | -37.8 | -35.5 | -31.4 | -25.8 | -19.3 | -30.0 |
| pectoralis_major_clavicular | -52.4 | -43.6 | -35.1 | -28.8 | -17.6 | -0.8 | 16.3 | 28.1 | 34.7 | -11.0 |
| pectoralis_major_sternocostal | -52.9 | -51.5 | -47.1 | -40.5 | -34.8 | -27.9 | -17.0 | -2.2 | 13.2 | -29.0 |
| pectoralis_major_abdominal | -22.6 | -31.6 | -37.6 | -40.6 | -40.6 | -38.6 | -36.4 | -32.6 | -26.3 | -34.1 |
| coracobrachialis | -29.6 | -26.4 | -24.7 | -21.2 | -15.0 | -5.0 | 6.8 | 16.2 | 21.9 | -8.5 |
| latissimus_dorsi_superior | 6.4 | 0.5 | -5.5 | -10.7 | -14.8 | -17.4 | -18.5 | -18.3 | -17.0 | -10.6 |
| latissimus_dorsi_middle | -1.2 | -15.6 | -27.1 | -34.3 | -37.7 | -38.0 | -35.9 | -32.1 | -26.9 | -27.6 |
| latissimus_dorsi_inferior | 0.4 | -19.1 | -33.9 | -42.7 | -46.3 | -46.2 | -43.4 | -38.7 | -32.5 | -33.6 |
| triceps_long | -21.3 | -27.4 | -31.2 | -32.6 | -31.8 | -29.0 | -24.5 | -19.3 | -14.4 | -25.7 |

## Shoulder rotation moment arms (mm), arm at the side, elbow flexed 90°

Other joints at zero. Positive turns the arm inward.

| muscle | -80° | -60° | -40° | -20° | 0° | 20° | 40° | 55° | mean |
|---|---|---|---|---|---|---|---|---|---|
| biceps_long | -9.5 | -1.7 | 7.4 | 12.1 | 13.7 | 13.7 | 12.8 | 11.6 | 7.5 |
| biceps_short | 5.0 | 5.6 | 5.7 | 5.0 | 3.7 | 1.9 | -0.1 | -1.6 | 3.1 |
| deltoid_clavicular | 22.1 | 22.9 | 22.5 | 21.8 | 20.5 | 20.5 | 19.0 | 15.7 | 20.6 |
| deltoid_acromial | -5.8 | -8.2 | -9.9 | -10.8 | -10.6 | -9.1 | -5.7 | -2.0 | -7.8 |
| deltoid_spinal | 35.5 | 15.2 | -16.2 | -35.9 | -42.8 | -45.9 | -47.1 | -47.3 | -23.1 |
| supraspinatus | -20.1 | -19.2 | -17.0 | -11.7 | -0.9 | 10.5 | 16.4 | 18.5 | -2.9 |
| infraspinatus | -15.8 | -18.8 | -19.2 | -18.9 | -18.2 | -16.1 | -9.6 | 0.6 | -14.5 |
| teres_minor | -15.7 | -17.1 | -16.3 | -14.4 | -11.8 | -7.5 | -1.6 | 3.2 | -10.1 |
| subscapularis | 20.5 | 20.5 | 20.4 | 20.2 | 19.9 | 19.7 | 18.2 | 15.2 | 19.3 |
| teres_major | 5.1 | 5.0 | 5.2 | 4.8 | 3.8 | 2.2 | 0.4 | -1.0 | 3.2 |
| pectoralis_major_clavicular | 3.5 | 5.6 | 7.8 | 10.1 | 12.0 | 12.5 | 11.4 | 9.7 | 9.1 |
| pectoralis_major_sternocostal | 5.4 | 8.0 | 10.8 | 12.5 | 12.8 | 11.5 | 8.7 | 5.7 | 9.4 |
| pectoralis_major_abdominal | 5.9 | 7.0 | 7.3 | 6.7 | 5.2 | 3.1 | 0.6 | -1.4 | 4.3 |
| coracobrachialis | 0.2 | -0.1 | -0.4 | -0.6 | -0.8 | -0.9 | -0.8 | -0.7 | -0.5 |
| latissimus_dorsi_superior | -0.3 | 2.4 | 4.9 | 6.9 | 8.2 | 8.7 | 8.0 | 6.9 | 5.7 |
| latissimus_dorsi_middle | 2.6 | 2.3 | 2.3 | 2.6 | 2.7 | 2.6 | 2.1 | 1.5 | 2.3 |
| latissimus_dorsi_inferior | 1.4 | 0.9 | 0.2 | -0.5 | -1.1 | -1.6 | -1.8 | -1.9 | -0.5 |
| triceps_long | 1.8 | 1.2 | 0.5 | -0.3 | -1.1 | -1.8 | -2.4 | -2.6 | -0.6 |

## Forearm rotation moment arms (mm), elbow flexed 90°

Other joints at zero. Positive pronates the forearm; zero is the thumb-up position.

| muscle | -80° | -60° | -40° | -20° | 0° | 20° | 40° | 60° | 75° | mean |
|---|---|---|---|---|---|---|---|---|---|---|
| biceps_long | -3.1 | -6.1 | -8.3 | -9.5 | -10.4 | -11.1 | -11.3 | -11.2 | -10.8 | -9.1 |
| biceps_short | -2.1 | -5.3 | -7.8 | -9.3 | -10.2 | -11.0 | -11.4 | -11.4 | -11.1 | -8.8 |
| brachioradialis | 7.9 | 7.1 | 5.3 | 2.9 | 0.0 | -2.8 | -5.3 | -7.0 | -7.8 | 0.0 |
| pronator_teres | 2.2 | 3.7 | 5.1 | 6.0 | 6.5 | 6.3 | 5.6 | 4.2 | 2.7 | 4.7 |
| pronator_teres_ulnar | 1.2 | 2.5 | 3.7 | 4.6 | 5.2 | 5.4 | 5.0 | 4.1 | 3.0 | 3.9 |
| pronator_quadratus | 2.5 | 3.9 | 5.0 | 5.8 | 5.9 | 5.2 | 3.7 | 1.3 | -0.7 | 3.6 |
| supinator | -8.2 | -7.6 | -6.9 | -6.1 | -5.3 | -4.8 | -4.5 | -4.7 | -5.3 | -5.9 |
| extensor_carpi_radialis_longus | 4.1 | 3.8 | 3.0 | 1.8 | 0.4 | -1.1 | -2.4 | -3.4 | -3.9 | 0.3 |
| extensor_carpi_radialis_brevis | 2.1 | 1.9 | 1.4 | 0.7 | -0.0 | -0.8 | -1.4 | -1.9 | -2.1 | -0.0 |
| extensor_carpi_ulnaris | 1.5 | 1.1 | 0.7 | 0.1 | -0.5 | -1.0 | -1.4 | -1.6 | -1.6 | -0.3 |
| extensor_carpi_ulnaris_ulnar | 1.3 | 0.9 | 0.4 | -0.1 | -0.7 | -1.1 | -1.5 | -1.6 | -1.5 | -0.4 |
| flexor_carpi_radialis | 4.8 | 4.3 | 3.2 | 1.8 | 0.1 | -1.6 | -3.1 | -4.2 | -4.7 | 0.1 |
| flexor_carpi_ulnaris | 2.6 | 1.9 | 1.0 | 0.0 | -1.0 | -1.9 | -2.5 | -2.9 | -3.0 | -0.6 |
| flexor_carpi_ulnaris_ulnar | 2.5 | 1.9 | 1.0 | 0.0 | -1.0 | -1.9 | -2.5 | -2.8 | -2.9 | -0.6 |
| palmaris_longus | 4.4 | 3.0 | 1.2 | -0.7 | -2.6 | -4.1 | -5.1 | -5.4 | -5.2 | -1.6 |
| flexor_digitorum_superficialis | 3.1 | 2.3 | 1.3 | 0.0 | -1.2 | -2.3 | -3.0 | -3.4 | -3.5 | -0.7 |
| flexor_digitorum_profundus | 1.0 | 1.1 | 1.1 | 0.9 | 0.7 | 0.3 | -0.1 | -0.4 | -0.7 | 0.4 |
| extensor_digitorum | 0.4 | 0.5 | 0.5 | 0.4 | 0.3 | 0.2 | 0.0 | -0.2 | -0.3 | 0.2 |
| extensor_digiti_minimi | -0.1 | -0.1 | -0.1 | -0.1 | -0.1 | -0.0 | -0.0 | 0.0 | 0.0 | -0.0 |
| extensor_indicis | -2.5 | -2.6 | -2.3 | -1.8 | -1.2 | -0.4 | 0.5 | 1.3 | 1.8 | -0.8 |
| extensor_pollicis_longus | -3.3 | -3.0 | -2.5 | -1.6 | -0.6 | 0.5 | 1.5 | 2.4 | 2.9 | -0.4 |

## Wrist flexion moment arms (mm), elbow flexed 90°, forearm in neutral rotation

Other joints at zero. Positive flexes the wrist.

| muscle | -70° | -50° | -30° | -10° | 0° | 10° | 30° | 50° | 70° | mean |
|---|---|---|---|---|---|---|---|---|---|---|
| extensor_carpi_radialis_longus | -17.7 | -15.8 | -13.4 | -10.5 | -9.8 | -9.8 | -9.8 | -9.8 | -9.8 | -11.8 |
| extensor_carpi_radialis_brevis | -16.8 | -16.5 | -14.9 | -12.5 | -11.1 | -10.2 | -10.3 | -10.3 | -10.3 | -12.6 |
| extensor_carpi_ulnaris | -8.2 | -5.1 | -1.8 | 1.5 | 3.1 | 4.8 | 7.9 | 10.8 | 13.3 | 2.9 |
| extensor_carpi_ulnaris_ulnar | -8.2 | -5.3 | -2.3 | 0.8 | 2.3 | 3.8 | 6.7 | 9.5 | 11.9 | 2.1 |
| flexor_carpi_radialis | 13.0 | 13.0 | 13.0 | 13.0 | 13.0 | 12.9 | 15.6 | 18.9 | 20.5 | 14.7 |
| flexor_carpi_ulnaris | 13.8 | 13.8 | 13.8 | 13.7 | 14.1 | 14.5 | 14.0 | 11.5 | 7.0 | 12.9 |
| flexor_carpi_ulnaris_ulnar | 12.4 | 12.4 | 12.4 | 13.3 | 14.1 | 14.5 | 14.0 | 11.5 | 7.0 | 12.4 |
| palmaris_longus | 17.4 | 17.4 | 17.3 | 17.3 | 17.6 | 18.9 | 20.0 | 18.8 | 14.5 | 17.7 |
| flexor_digitorum_superficialis | 12.2 | 12.1 | 12.1 | 12.1 | 12.1 | 12.9 | 14.0 | 13.6 | 11.2 | 12.5 |
| flexor_digitorum_superficialis_radial | 12.2 | 12.1 | 12.1 | 12.1 | 12.1 | 12.9 | 14.0 | 13.6 | 11.2 | 12.5 |
| flexor_digitorum_profundus | 9.1 | 9.1 | 9.0 | 9.0 | 9.0 | 9.4 | 11.1 | 11.6 | 10.8 | 9.8 |
| flexor_pollicis_longus | 8.3 | 8.3 | 8.3 | 8.3 | 8.3 | 8.6 | 10.5 | 11.3 | 10.8 | 9.2 |
| extensor_digitorum | -21.8 | -21.3 | -18.6 | -14.5 | -12.1 | -12.1 | -12.1 | -12.1 | -12.1 | -15.2 |
| extensor_digiti_minimi | -18.8 | -16.9 | -13.5 | -9.1 | -8.0 | -8.0 | -8.0 | -8.0 | -8.0 | -10.9 |
| extensor_indicis | -18.7 | -18.1 | -15.7 | -11.9 | -11.6 | -11.6 | -11.6 | -11.7 | -11.7 | -13.6 |
| extensor_pollicis_longus | -19.2 | -17.9 | -14.9 | -10.6 | -9.4 | -9.4 | -9.5 | -9.5 | -9.6 | -12.2 |
| extensor_pollicis_brevis | -18.4 | -16.7 | -13.6 | -9.5 | -7.2 | -4.8 | 0.1 | 5.0 | 9.6 | -6.2 |
| abductor_pollicis_longus | -10.3 | -8.5 | -6.4 | -4.0 | -2.7 | -1.4 | 1.3 | 3.9 | 6.3 | -2.4 |

## Wrist deviation moment arms (mm), elbow flexed 90°, forearm in neutral rotation

Other joints at zero. Positive turns the hand towards the little finger (ulnar deviation).

| muscle | -18° | -10° | 0° | 10° | 20° | 28° | mean |
|---|---|---|---|---|---|---|---|
| extensor_carpi_radialis_longus | -20.2 | -19.2 | -17.8 | -16.2 | -14.4 | -12.9 | -16.8 |
| extensor_carpi_radialis_brevis | -12.9 | -11.7 | -10.1 | -8.4 | -6.7 | -5.3 | -9.2 |
| extensor_carpi_ulnaris | 20.8 | 22.3 | 24.0 | 25.6 | 26.9 | 27.8 | 24.6 |
| extensor_carpi_ulnaris_ulnar | 20.0 | 21.4 | 23.0 | 24.4 | 25.6 | 26.3 | 23.4 |
| flexor_carpi_radialis | -10.9 | -9.6 | -7.4 | -4.7 | -1.9 | 0.3 | -5.7 |
| flexor_carpi_ulnaris | 16.0 | 17.3 | 18.6 | 19.5 | 19.8 | 19.6 | 18.5 |
| flexor_carpi_ulnaris_ulnar | 16.0 | 17.3 | 18.6 | 19.5 | 19.8 | 19.6 | 18.5 |
| palmaris_longus | -0.8 | 0.5 | 2.1 | 3.6 | 5.0 | 6.1 | 2.7 |
| flexor_digitorum_superficialis | 1.7 | 2.8 | 4.0 | 5.1 | 6.2 | 6.9 | 4.4 |
| flexor_digitorum_superficialis_radial | 1.7 | 2.8 | 4.0 | 5.1 | 6.2 | 6.9 | 4.4 |
| flexor_digitorum_profundus | 1.5 | 2.6 | 3.8 | 5.0 | 6.1 | 6.8 | 4.3 |
| flexor_pollicis_longus | -12.9 | -12.2 | -11.1 | -9.8 | -8.2 | -6.8 | -10.2 |
| extensor_digitorum | -0.4 | 1.5 | 3.9 | 6.3 | 8.5 | 10.1 | 5.0 |
| extensor_digiti_minimi | 12.8 | 14.7 | 16.7 | 18.3 | 19.5 | 20.0 | 17.0 |
| extensor_indicis | -5.8 | -3.9 | -1.4 | 1.0 | 3.5 | 5.4 | -0.2 |
| extensor_pollicis_longus | -14.2 | -13.9 | -12.7 | -11.1 | -9.0 | -7.2 | -11.4 |
| extensor_pollicis_brevis | -23.5 | -23.5 | -22.8 | -21.5 | -19.9 | -18.3 | -21.6 |
| abductor_pollicis_longus | -25.2 | -25.2 | -24.7 | -23.7 | -22.4 | -21.1 | -23.7 |

## Fibre lengths over the ranges of motion

Fibre length divided by optimal fibre length with the tendon at its slack length, at its least and greatest over a grid of 7 values of each joint the muscle crosses (other joints at zero). A length marked * is outside 0.4 to 1.7.

| muscle | shortest | at | longest | at |
|---|---|---|---|---|
| biceps_long | 0.05* | shoulder_flexion 12°, shoulder_abduction 180°, shoulder_rotation -67°, elbow_flexion 145°, forearm_pronation -85° | 1.48 | shoulder_flexion 52°, shoulder_abduction 30°, shoulder_rotation -92°, elbow_flexion -1°, forearm_pronation 77° |
| biceps_short | 0.27* | shoulder_flexion -66°, shoulder_abduction 180°, shoulder_rotation -92°, elbow_flexion 145°, forearm_pronation -85° | 1.55 | shoulder_flexion -66°, shoulder_abduction 30°, shoulder_rotation -92°, elbow_flexion -1°, forearm_pronation 77° |
| brachialis | 0.66 | elbow_flexion 145° | 1.25 | elbow_flexion -1° |
| brachioradialis | 0.85 | elbow_flexion 145°, forearm_pronation -4° | 1.41 | elbow_flexion -1°, forearm_pronation -85° |
| pronator_teres | 0.71 | elbow_flexion 145°, forearm_pronation 77° | 1.40 | elbow_flexion -1°, forearm_pronation -85° |
| pronator_teres_ulnar | 0.89 | forearm_pronation 77° | 1.11 | forearm_pronation -85° |
| pronator_quadratus | 0.65 | forearm_pronation 77° | 1.05 | forearm_pronation -85° |
| supinator | 0.67 | forearm_pronation -85° | 1.18 | forearm_pronation 77° |
| anconeus | 0.58 | elbow_flexion -1° | 1.22 | elbow_flexion 145° |
| extensor_carpi_radialis_longus | 0.30* | elbow_flexion 145°, forearm_pronation -4°, wrist_flexion -79°, wrist_deviation -24° | 1.54 | elbow_flexion -1°, forearm_pronation 77°, wrist_flexion 87°, wrist_deviation 40° |
| extensor_carpi_radialis_brevis | 0.42 | elbow_flexion 145°, forearm_pronation -4°, wrist_flexion -79°, wrist_deviation -24° | 1.62 | elbow_flexion 23°, forearm_pronation 77°, wrist_flexion 87°, wrist_deviation 40° |
| extensor_carpi_ulnaris | 0.47 | elbow_flexion -1°, forearm_pronation -4°, wrist_flexion 87°, wrist_deviation 40° | 1.53 | elbow_flexion 72°, forearm_pronation 50°, wrist_flexion -51°, wrist_deviation -24° |
| extensor_carpi_ulnaris_ulnar | 0.66 | forearm_pronation -31°, wrist_flexion 32°, wrist_deviation 40° | 1.34 | forearm_pronation 50°, wrist_flexion -24°, wrist_deviation -24° |
| flexor_carpi_radialis | 0.40* | elbow_flexion 145°, forearm_pronation -4°, wrist_flexion 87°, wrist_deviation 40° | 1.61 | elbow_flexion -1°, forearm_pronation -85°, wrist_flexion -79°, wrist_deviation 29° |
| flexor_carpi_ulnaris | 0.45 | elbow_flexion 145°, forearm_pronation -85°, wrist_flexion 59°, wrist_deviation 40° | 1.56 | elbow_flexion 48°, forearm_pronation -85°, wrist_flexion -79°, wrist_deviation -24° |
| flexor_carpi_ulnaris_ulnar | 0.56 | forearm_pronation -85°, wrist_flexion 59°, wrist_deviation 40° | 1.45 | forearm_pronation -85°, wrist_flexion -79°, wrist_deviation -24° |
| palmaris_longus | 0.40* | elbow_flexion 145°, forearm_pronation -31°, wrist_flexion 87°, wrist_deviation 40° | 1.60 | elbow_flexion -1°, forearm_pronation 77°, wrist_flexion -79°, wrist_deviation -13° |
| flexor_digitorum_superficialis | 0.70 | elbow_flexion 145°, forearm_pronation -31°, wrist_flexion 87°, wrist_deviation 29° | 1.31 | elbow_flexion 23°, forearm_pronation 77°, wrist_flexion -79°, wrist_deviation -24° |
| flexor_digitorum_superficialis_radial | 0.76 | wrist_flexion 87°, wrist_deviation 29° | 1.24 | wrist_flexion -79°, wrist_deviation -24° |
| flexor_digitorum_profundus | 0.80 | forearm_pronation 50°, wrist_flexion 87°, wrist_deviation 40° | 1.20 | forearm_pronation -85°, wrist_flexion -79°, wrist_deviation -24° |
| flexor_pollicis_longus | 0.70 | wrist_flexion 87°, wrist_deviation -24° | 1.30 | wrist_flexion -79°, wrist_deviation 40° |
| extensor_digitorum | 0.57 | elbow_flexion 145°, forearm_pronation 50°, wrist_flexion -79°, wrist_deviation 19° | 1.43 | elbow_flexion 72°, forearm_pronation -85°, wrist_flexion 87°, wrist_deviation -13° |
| extensor_digiti_minimi | 0.59 | elbow_flexion -1°, forearm_pronation -85°, wrist_flexion -79°, wrist_deviation 40° | 1.41 | elbow_flexion 96°, forearm_pronation -4°, wrist_flexion 87°, wrist_deviation -24° |
| extensor_indicis | 0.62 | forearm_pronation -85°, wrist_flexion -79°, wrist_deviation 40° | 1.38 | forearm_pronation 23°, wrist_flexion 87°, wrist_deviation 8° |
| extensor_pollicis_longus | 0.56 | forearm_pronation -85°, wrist_flexion -79°, wrist_deviation 8° | 1.44 | forearm_pronation 23°, wrist_flexion 87°, wrist_deviation 40° |
| extensor_pollicis_brevis | 0.51 | wrist_flexion -79°, wrist_deviation -13° | 1.50 | wrist_flexion 32°, wrist_deviation 40° |
| abductor_pollicis_longus | 0.62 | wrist_flexion 87°, wrist_deviation -24° | 1.38 | wrist_flexion 32°, wrist_deviation 40° |
| deltoid_clavicular | 0.58 | shoulder_flexion -27°, shoulder_abduction 180°, shoulder_rotation -92° | 1.47 | shoulder_flexion -27°, shoulder_abduction 0°, shoulder_rotation -67° |
| deltoid_acromial | 0.64 | shoulder_flexion -27°, shoulder_abduction 150°, shoulder_rotation -67° | 1.34 | shoulder_flexion 91°, shoulder_abduction 0°, shoulder_rotation -92° |
| deltoid_spinal | 0.51 | shoulder_flexion 12°, shoulder_abduction 180°, shoulder_rotation 33° | 1.52 | shoulder_flexion 130°, shoulder_abduction 0°, shoulder_rotation 33° |
| supraspinatus | 0.37* | shoulder_flexion 169°, shoulder_abduction 150°, shoulder_rotation 8° | 1.39 | shoulder_flexion -66°, shoulder_abduction 0°, shoulder_rotation -17° |
| infraspinatus | 0.74 | shoulder_flexion 91°, shoulder_abduction 150°, shoulder_rotation -17° | 1.43 | shoulder_flexion 12°, shoulder_abduction 30°, shoulder_rotation 58° |
| teres_minor | 0.63 | shoulder_flexion 91°, shoulder_abduction 150°, shoulder_rotation -42° | 1.39 | shoulder_flexion 52°, shoulder_abduction 30°, shoulder_rotation 58° |
| subscapularis | 0.55 | shoulder_flexion 169°, shoulder_abduction 0°, shoulder_rotation 33° | 1.35 | shoulder_flexion 52°, shoulder_abduction 180°, shoulder_rotation 33° |
| teres_major | 0.64 | shoulder_flexion -27°, shoulder_abduction 0°, shoulder_rotation 8° | 1.37 | shoulder_flexion -27°, shoulder_abduction 150°, shoulder_rotation -92° |
| pectoralis_major_clavicular | 0.59 | shoulder_flexion -66°, shoulder_abduction 180°, shoulder_rotation -42° | 1.45 | shoulder_flexion 130°, shoulder_abduction 120°, shoulder_rotation 8° |
| pectoralis_major_sternocostal | 0.60 | shoulder_flexion 52°, shoulder_abduction 0°, shoulder_rotation 58° | 1.45 | shoulder_flexion 52°, shoulder_abduction 120°, shoulder_rotation -92° |
| pectoralis_major_abdominal | 0.64 | shoulder_flexion 12°, shoulder_abduction 0°, shoulder_rotation 58° | 1.40 | shoulder_flexion 52°, shoulder_abduction 150°, shoulder_rotation -17° |
| coracobrachialis | 0.66 | shoulder_flexion 91°, shoulder_abduction 0°, shoulder_rotation -42° | 1.37 | shoulder_flexion -66°, shoulder_abduction 60°, shoulder_rotation 8° |
| latissimus_dorsi_superior | 0.89 | shoulder_flexion -27°, shoulder_abduction 30°, shoulder_rotation 33° | 1.11 | shoulder_flexion 12°, shoulder_abduction 180°, shoulder_rotation -17° |
| latissimus_dorsi_middle | 0.85 | shoulder_flexion -27°, shoulder_abduction 0°, shoulder_rotation -17° | 1.15 | shoulder_flexion 169°, shoulder_abduction 0°, shoulder_rotation -92° |
| latissimus_dorsi_inferior | 0.84 | shoulder_flexion 12°, shoulder_abduction 0°, shoulder_rotation 58° | 1.15 | shoulder_flexion 12°, shoulder_abduction 180°, shoulder_rotation 8° |
| triceps_long | 0.67 | shoulder_flexion -27°, shoulder_abduction 0°, shoulder_rotation -67°, elbow_flexion -1° | 1.66 | shoulder_flexion -27°, shoulder_abduction 150°, shoulder_rotation -92°, elbow_flexion 145° |
| triceps_lateral | 0.71 | elbow_flexion -1° | 1.30 | elbow_flexion 145° |
| triceps_medial | 0.72 | elbow_flexion -1° | 1.12 | elbow_flexion 145° |

## Paths and bones

The deepest any point of each path lies inside a bone, over a grid of 4 values of each joint the muscle crosses (other joints at zero). Points within 12 mm of one of the path's own points on that bone's body are left out, because a path ends on the bone it attaches to. Bones are named by atlas file.

The grid combines the shoulder's three coordinates freely over ranges measured for the whole shoulder, but the model's shoulder is the joint between the humerus and a shoulder blade fixed to the trunk. The second counting keeps only the poses such a shoulder can take: the humerus raised no more than 130° from where it hangs with every coordinate at zero (in a living shoulder the blade turns with the arm, 1° for every 2° of the joint beyond 30° of abduction (registry id ackland2008), which leaves the joint 130° of the 180° of whole-arm abduction measured (registry id moromizato2016)), and its surface no more than 2 mm inside the shoulder blade or collar bone. Of the 6012 poses tested over all muscles, 5451 are kept.

The cause is one of: 1, a pose a fixed shoulder blade cannot stand for; 2, a wrapping surface smaller than the bone where the path passes it (the bone stands beyond the surface); 3, no wrapping surface on that bone on that stretch of the path, a surface counting as there when the point is closer to its centre or axis than 2 times its radius; 4, a surface there that the path does not lie on in that pose. It is given for paths deeper than 4 mm and explained in the list after the table.

| muscle | deepest (mm) | bone | at | cause | deepest where a fixed blade can stand (mm) | bone | at | cause |
|---|---|---|---|---|---|---|---|---|
| biceps_long | 11.4 | FJ3368 | shoulder_flexion 169°, shoulder_abduction 60°, shoulder_rotation -92°, elbow_flexion -1°, forearm_pronation -85° | 2 | 11.4 | FJ3368 | shoulder_flexion 169°, shoulder_abduction 60°, shoulder_rotation -92°, elbow_flexion -1°, forearm_pronation -85° | 2 |
| biceps_short | 10.3 | FJ3368 | shoulder_flexion 169°, shoulder_abduction 180°, shoulder_rotation 8°, elbow_flexion 145°, forearm_pronation 77° | 1 | 10.2 | FJ3368 | shoulder_flexion 169°, shoulder_abduction 120°, shoulder_rotation -42°, elbow_flexion 145°, forearm_pronation 23° | 3 |
| brachialis | 0.9 | FJ3391 | elbow_flexion -1° |  | same |  |  |  |
| brachioradialis | 0.0 |  |  |  | same |  |  |  |
| pronator_teres | 2.5 | FJ3349 | elbow_flexion 145°, forearm_pronation -85° |  | same |  |  |  |
| pronator_teres_ulnar | 2.8 | FJ3349 | forearm_pronation -85° |  | same |  |  |  |
| pronator_quadratus | 0.0 |  |  |  | same |  |  |  |
| supinator | 0.0 |  |  |  | same |  |  |  |
| anconeus | 2.4 | FJ3391 | elbow_flexion 145° |  | same |  |  |  |
| extensor_carpi_radialis_longus | 4.7 | FJ3368 | elbow_flexion -1°, forearm_pronation 23°, wrist_flexion -79°, wrist_deviation -24° | 2 | same |  |  |  |
| extensor_carpi_radialis_brevis | 5.0 | FJ3368 | elbow_flexion 48°, forearm_pronation 77°, wrist_flexion -79°, wrist_deviation -24° | 3 | same |  |  |  |
| extensor_carpi_ulnaris | 6.0 | FJ3349 | elbow_flexion 96°, forearm_pronation 23°, wrist_flexion -79°, wrist_deviation -24° | 3 | same |  |  |  |
| extensor_carpi_ulnaris_ulnar | 3.7 | FJ3374 | forearm_pronation 77°, wrist_flexion -24°, wrist_deviation -24° |  | same |  |  |  |
| flexor_carpi_radialis | 2.6 | FJ3374 | elbow_flexion -1°, forearm_pronation -31°, wrist_flexion -79°, wrist_deviation 40° |  | same |  |  |  |
| flexor_carpi_ulnaris | 4.7 | FJ3391 | elbow_flexion -1°, forearm_pronation 23°, wrist_flexion 87°, wrist_deviation 19° | 3 | same |  |  |  |
| flexor_carpi_ulnaris_ulnar | 4.7 | FJ3391 | forearm_pronation 23°, wrist_flexion 87°, wrist_deviation 19° | 3 | same |  |  |  |
| palmaris_longus | 0.9 | FJ3391 | elbow_flexion 96°, forearm_pronation 77°, wrist_flexion -79°, wrist_deviation -24° |  | same |  |  |  |
| flexor_digitorum_superficialis | 3.4 | FJ3391 | elbow_flexion 145°, forearm_pronation 77°, wrist_flexion -79°, wrist_deviation -24° |  | same |  |  |  |
| flexor_digitorum_superficialis_radial | 1.5 | FJ3374 | wrist_flexion -79°, wrist_deviation 40° |  | same |  |  |  |
| flexor_digitorum_profundus | 4.0 | FJ3391 | forearm_pronation 77°, wrist_flexion 87°, wrist_deviation 40° | 3 | same |  |  |  |
| flexor_pollicis_longus | 3.0 | FJ3349 | wrist_flexion 87°, wrist_deviation -24° |  | same |  |  |  |
| extensor_digitorum | 7.1 | FJ3349 | elbow_flexion 48°, forearm_pronation 77°, wrist_flexion -79°, wrist_deviation -24° | 3 | same |  |  |  |
| extensor_digiti_minimi | 6.9 | FJ3349 | elbow_flexion 96°, forearm_pronation -31°, wrist_flexion -79°, wrist_deviation -24° | 3 | same |  |  |  |
| extensor_indicis | 3.1 | FJ3322 | forearm_pronation -85°, wrist_flexion -79°, wrist_deviation 19° |  | same |  |  |  |
| extensor_pollicis_longus | 3.3 | FJ3391 | forearm_pronation 77°, wrist_flexion -79°, wrist_deviation -24° |  | same |  |  |  |
| extensor_pollicis_brevis | 3.9 | FJ3349 | wrist_flexion 87°, wrist_deviation 40° |  | same |  |  |  |
| abductor_pollicis_longus | 3.7 | FJ3349 | wrist_flexion -79°, wrist_deviation -24° |  | same |  |  |  |
| deltoid_clavicular | 10.4 | FJ3368 | shoulder_flexion 169°, shoulder_abduction 0°, shoulder_rotation -92° | 1 | 9.7 | FJ3368 | shoulder_flexion -66°, shoulder_abduction 180°, shoulder_rotation 58° | 2 |
| deltoid_acromial | 9.9 | FJ3368 | shoulder_flexion 169°, shoulder_abduction 60°, shoulder_rotation -42° | 2 | 9.9 | FJ3368 | shoulder_flexion 169°, shoulder_abduction 60°, shoulder_rotation -42° | 2 |
| deltoid_spinal | 8.1 | FJ3368 | shoulder_flexion 91°, shoulder_abduction 120°, shoulder_rotation -92° | 2 | 8.1 | FJ3368 | shoulder_flexion 91°, shoulder_abduction 120°, shoulder_rotation -92° | 2 |
| supraspinatus | 7.8 | FJ3384 | shoulder_flexion -66°, shoulder_abduction 120°, shoulder_rotation -42° | 3 | 7.8 | FJ3384 | shoulder_flexion -66°, shoulder_abduction 120°, shoulder_rotation -42° | 3 |
| infraspinatus | 11.0 | FJ3368 | shoulder_flexion -66°, shoulder_abduction 0°, shoulder_rotation 8° | 2 | 11.0 | FJ3368 | shoulder_flexion -66°, shoulder_abduction 0°, shoulder_rotation 8° | 2 |
| teres_minor | 11.4 | FJ3368 | shoulder_flexion 12°, shoulder_abduction 0°, shoulder_rotation 58° | 2 | 11.4 | FJ3368 | shoulder_flexion 12°, shoulder_abduction 0°, shoulder_rotation 58° | 2 |
| subscapularis | 8.7 | FJ3384 | shoulder_flexion 91°, shoulder_abduction 180°, shoulder_rotation -42° | 1 | 8.5 | FJ3384 | shoulder_flexion 169°, shoulder_abduction 60°, shoulder_rotation 58° | 3 |
| teres_major | 10.1 | FJ3368 | shoulder_flexion 91°, shoulder_abduction 60°, shoulder_rotation -92° | 4 | 10.1 | FJ3368 | shoulder_flexion 91°, shoulder_abduction 60°, shoulder_rotation -92° | 4 |
| pectoralis_major_clavicular | 5.2 | FJ3384 | shoulder_flexion 91°, shoulder_abduction 120°, shoulder_rotation -92° | 3 | 5.2 | FJ3384 | shoulder_flexion 91°, shoulder_abduction 120°, shoulder_rotation -92° | 3 |
| pectoralis_major_sternocostal | 4.3 | FJ3384 | shoulder_flexion 91°, shoulder_abduction 180°, shoulder_rotation 8° | 3 | 4.3 | FJ3384 | shoulder_flexion 91°, shoulder_abduction 180°, shoulder_rotation 8° | 3 |
| pectoralis_major_abdominal | 7.0 | FJ3368 | shoulder_flexion 91°, shoulder_abduction 120°, shoulder_rotation -42° | 4 | 7.0 | FJ3368 | shoulder_flexion 91°, shoulder_abduction 120°, shoulder_rotation -42° | 4 |
| coracobrachialis | 9.7 | FJ3368 | shoulder_flexion 169°, shoulder_abduction 180°, shoulder_rotation -42° | 1 | 9.7 | FJ3368 | shoulder_flexion 169°, shoulder_abduction 120°, shoulder_rotation -92° | 3 |
| latissimus_dorsi_superior | 16.3 | FJ3368 | shoulder_flexion 12°, shoulder_abduction 180°, shoulder_rotation 8° | 1 | 16.1 | FJ3368 | shoulder_flexion 169°, shoulder_abduction 60°, shoulder_rotation 58° | 4 |
| latissimus_dorsi_middle | 18.2 | FJ3368 | shoulder_flexion 169°, shoulder_abduction 0°, shoulder_rotation -92° | 1 | 11.0 | FJ3368 | shoulder_flexion 169°, shoulder_abduction 60°, shoulder_rotation 8° | 4 |
| latissimus_dorsi_inferior | 18.2 | FJ3368 | shoulder_flexion 12°, shoulder_abduction 180°, shoulder_rotation 8° | 1 | 8.9 | FJ3368 | shoulder_flexion 91°, shoulder_abduction 180°, shoulder_rotation -92° | 4 |
| triceps_long | 8.7 | FJ3368 | shoulder_flexion 12°, shoulder_abduction 180°, shoulder_rotation -92°, elbow_flexion -1° | 1 | 7.6 | FJ3368 | shoulder_flexion 91°, shoulder_abduction 120°, shoulder_rotation -92°, elbow_flexion -1° | 3 |
| triceps_lateral | 1.5 | FJ3368 | elbow_flexion 48° |  | same |  |  |  |
| triceps_medial | 2.2 | FJ3368 | elbow_flexion 145° |  | same |  |  |  |

Where the deepest points lie, for paths deeper than 4 mm:

- **biceps_long**, deepest over the whole grid and where a fixed shoulder blade can stand, at shoulder_flexion 169°, shoulder_abduction 60°, shoulder_rotation -92°, elbow_flexion -1°, forearm_pronation -85°: 11.4 mm in the humerus (FJ3368), 56 mm along the path from the origin and 314 mm from the insertion (path 370 mm), on the stretch after path point 0; the humerus raised 119° from the side, reaching 0.0 mm into the shoulder blade or collar bone. Surfaces: sphere on the humerus (radius 22.9 mm, engaged; the point 23.2 mm from its centre); cylinder on the humerus (radius 15.5 mm, engaged; the point 252.3 mm from its axis); cylinder on the radius (radius 8.0 mm, not engaged; the point 53.7 mm from its axis). Cause 2: the bone stands 11.6 mm beyond the sphere where the path passes.
- **biceps_short**, deepest over the whole grid, at shoulder_flexion 169°, shoulder_abduction 180°, shoulder_rotation 8°, elbow_flexion 145°, forearm_pronation 77°: 10.3 mm in the humerus (FJ3368), 111 mm along the path from the origin and 160 mm from the insertion (path 271 mm), on the stretch after path point 0; the humerus raised 11° from the side, reaching 4.4 mm into the shoulder blade or collar bone. Surfaces: sphere on the humerus (radius 24.1 mm, not engaged; the point 93.4 mm from its centre); cylinder on the humerus (radius 15.5 mm, not engaged; the point 181.7 mm from its axis); cylinder on the radius (radius 8.0 mm, engaged; the point 110.3 mm from its axis). Cause 1: a pose a fixed shoulder blade cannot stand for (the humerus reaches 4.4 mm into the shoulder blade or collar bone).
- **biceps_short**, deepest where a fixed shoulder blade can stand, at shoulder_flexion 169°, shoulder_abduction 120°, shoulder_rotation -42°, elbow_flexion 145°, forearm_pronation 23°: 10.2 mm in the humerus (FJ3368), 117 mm along the path from the origin and 159 mm from the insertion (path 277 mm), on the stretch after path point 0; the humerus raised 61° from the side, reaching 0.0 mm into the shoulder blade or collar bone. Surfaces: sphere on the humerus (radius 24.1 mm, engaged; the point 86.3 mm from its centre); cylinder on the humerus (radius 15.5 mm, not engaged; the point 188.8 mm from its axis); cylinder on the radius (radius 8.0 mm, engaged; the point 111.5 mm from its axis). Cause 3: no surface near this point of the humerus on this stretch of the path.
- **extensor_carpi_radialis_longus**, deepest over the whole grid and where a fixed shoulder blade can stand, at elbow_flexion -1°, forearm_pronation 23°, wrist_flexion -79°, wrist_deviation -24°: 4.7 mm in the humerus (FJ3368), 32 mm along the path from the origin and 252 mm from the insertion (path 284 mm), on the stretch after path point 0. Surfaces: cylinder on the humerus (radius 4.9 mm, engaged; the point 4.9 mm from its axis); cylinder on the radius (radius 9.8 mm, not engaged; the point 256.4 mm from its axis). Cause 2: the bone stands 4.7 mm beyond the cylinder where the path passes.
- **extensor_carpi_radialis_brevis**, deepest over the whole grid and where a fixed shoulder blade can stand, at elbow_flexion 48°, forearm_pronation 77°, wrist_flexion -79°, wrist_deviation -24°: 5.0 mm in the humerus (FJ3368), 20 mm along the path from the origin and 249 mm from the insertion (path 269 mm), on the stretch after path point 0. Surfaces: cylinder on the radius (radius 10.6 mm, not engaged; the point 254.9 mm from its axis). Cause 3: no surface near this point of the humerus on this stretch of the path.
- **extensor_carpi_ulnaris**, deepest over the whole grid and where a fixed shoulder blade can stand, at elbow_flexion 96°, forearm_pronation 23°, wrist_flexion -79°, wrist_deviation -24°: 6.0 mm in the radius (FJ3349), 67 mm along the path from the origin and 231 mm from the insertion (path 299 mm), on the stretch after path point 0. Surfaces: cylinder on the radius (radius 11.7 mm, not engaged; the point 201.0 mm from its axis). Cause 3: no surface near this point of the radius on this stretch of the path.
- **flexor_carpi_ulnaris**, deepest over the whole grid and where a fixed shoulder blade can stand, at elbow_flexion -1°, forearm_pronation 23°, wrist_flexion 87°, wrist_deviation 19°: 4.7 mm in the ulna (FJ3391), 225 mm along the path from the origin and 20 mm from the insertion (path 244 mm), on the stretch after path point 1. Surfaces: cylinder on the radius (radius 13.9 mm, not engaged; the point 32.5 mm from its axis). Cause 3: no surface near this point of the ulna on this stretch of the path.
- **flexor_carpi_ulnaris_ulnar**, deepest over the whole grid and where a fixed shoulder blade can stand, at forearm_pronation 23°, wrist_flexion 87°, wrist_deviation 19°: 4.7 mm in the ulna (FJ3391), 151 mm along the path from the origin and 20 mm from the insertion (path 171 mm), on the stretch after path point 1. Surfaces: cylinder on the radius (radius 12.5 mm, not engaged; the point 32.5 mm from its axis). Cause 3: no surface near this point of the ulna on this stretch of the path.
- **flexor_digitorum_profundus**, deepest over the whole grid and where a fixed shoulder blade can stand, at forearm_pronation 77°, wrist_flexion 87°, wrist_deviation 40°: 4.0 mm in the ulna (FJ3391), 109 mm along the path from the origin and 166 mm from the insertion (path 274 mm), on the stretch after path point 1. Surfaces: cylinder on the radius (radius 9.1 mm, not engaged; the point 39.7 mm from its axis). Cause 3: no surface near this point of the ulna on this stretch of the path.
- **extensor_digitorum**, deepest over the whole grid and where a fixed shoulder blade can stand, at elbow_flexion 48°, forearm_pronation 77°, wrist_flexion -79°, wrist_deviation -24°: 7.1 mm in the radius (FJ3349), 40 mm along the path from the origin and 337 mm from the insertion (path 376 mm), on the stretch after path point 0. Surfaces: cylinder on the radius (radius 12.1 mm, not engaged; the point 229.7 mm from its axis). Cause 3: no surface near this point of the radius on this stretch of the path.
- **extensor_digiti_minimi**, deepest over the whole grid and where a fixed shoulder blade can stand, at elbow_flexion 96°, forearm_pronation -31°, wrist_flexion -79°, wrist_deviation -24°: 6.9 mm in the radius (FJ3349), 36 mm along the path from the origin and 293 mm from the insertion (path 329 mm), on the stretch after path point 0. Surfaces: cylinder on the radius (radius 8.2 mm, not engaged; the point 229.9 mm from its axis). Cause 3: no surface near this point of the radius on this stretch of the path.
- **deltoid_clavicular**, deepest over the whole grid, at shoulder_flexion 169°, shoulder_abduction 0°, shoulder_rotation -92°: 10.4 mm in the humerus (FJ3368), 51 mm along the path from the origin and 116 mm from the insertion (path 168 mm), on the stretch after path point 0; the humerus raised 169° from the side, reaching 0.0 mm into the shoulder blade or collar bone. Surfaces: sphere on the humerus (radius 28.0 mm, engaged; the point 28.0 mm from its centre). Cause 1: a pose a fixed shoulder blade cannot stand for (the humerus is raised 169° from the side).
- **deltoid_clavicular**, deepest where a fixed shoulder blade can stand, at shoulder_flexion -66°, shoulder_abduction 180°, shoulder_rotation 58°: 9.7 mm in the humerus (FJ3368), 58 mm along the path from the origin and 116 mm from the insertion (path 174 mm), on the stretch after path point 0; the humerus raised 114° from the side, reaching 0.0 mm into the shoulder blade or collar bone. Surfaces: sphere on the humerus (radius 28.0 mm, engaged; the point 28.0 mm from its centre). Cause 2: the bone stands 9.7 mm beyond the sphere where the path passes.
- **deltoid_acromial**, deepest over the whole grid and where a fixed shoulder blade can stand, at shoulder_flexion 169°, shoulder_abduction 60°, shoulder_rotation -42°: 9.9 mm in the humerus (FJ3368), 41 mm along the path from the origin and 120 mm from the insertion (path 161 mm), on the stretch after path point 0; the humerus raised 119° from the side, reaching 0.0 mm into the shoulder blade or collar bone. Surfaces: sphere on the humerus (radius 26.4 mm, engaged; the point 26.7 mm from its centre). Cause 2: the bone stands 10.2 mm beyond the sphere where the path passes.
- **deltoid_spinal**, deepest over the whole grid and where a fixed shoulder blade can stand, at shoulder_flexion 91°, shoulder_abduction 120°, shoulder_rotation -92°: 8.1 mm in the humerus (FJ3368), 95 mm along the path from the origin and 173 mm from the insertion (path 268 mm), on the stretch after path point 0; the humerus raised 90° from the side, reaching 0.0 mm into the shoulder blade or collar bone. Surfaces: sphere on the humerus (radius 52.3 mm, engaged; the point 52.3 mm from its centre). Cause 2: the bone stands 8.1 mm beyond the sphere where the path passes.
- **supraspinatus**, deepest over the whole grid and where a fixed shoulder blade can stand, at shoulder_flexion -66°, shoulder_abduction 120°, shoulder_rotation -42°: 7.8 mm in the scapula (FJ3384), 39 mm along the path from the origin and 23 mm from the insertion (path 62 mm), on the stretch after path point 0; the humerus raised 102° from the side, reaching 0.0 mm into the shoulder blade or collar bone. Surfaces: sphere on the humerus (radius 22.9 mm, not engaged; the point 37.0 mm from its centre). Cause 3: no surface near this point of the scapula on this stretch of the path.
- **infraspinatus**, deepest over the whole grid and where a fixed shoulder blade can stand, at shoulder_flexion -66°, shoulder_abduction 0°, shoulder_rotation 8°: 11.0 mm in the humerus (FJ3368), 89 mm along the path from the origin and 30 mm from the insertion (path 119 mm), on the stretch after path point 0; the humerus raised 66° from the side, reaching 0.0 mm into the shoulder blade or collar bone. Surfaces: sphere on the humerus (radius 21.3 mm, engaged; the point 22.7 mm from its centre). Cause 2: the bone stands 12.4 mm beyond the sphere where the path passes.
- **teres_minor**, deepest over the whole grid and where a fixed shoulder blade can stand, at shoulder_flexion 12°, shoulder_abduction 0°, shoulder_rotation 58°: 11.4 mm in the humerus (FJ3368), 76 mm along the path from the origin and 23 mm from the insertion (path 99 mm), on the stretch after path point 0; the humerus raised 12° from the side, reaching 0.0 mm into the shoulder blade or collar bone. Surfaces: sphere on the humerus (radius 22.9 mm, engaged; the point 22.9 mm from its centre). Cause 2: the bone stands 11.4 mm beyond the sphere where the path passes.
- **subscapularis**, deepest over the whole grid, at shoulder_flexion 91°, shoulder_abduction 180°, shoulder_rotation -42°: 8.7 mm in the scapula (FJ3384), 66 mm along the path from the origin and 34 mm from the insertion (path 100 mm), on the stretch after path point 0; the humerus raised 89° from the side, reaching 3.0 mm into the shoulder blade or collar bone. Surfaces: sphere on the humerus (radius 21.4 mm, engaged; the point 34.4 mm from its centre). Cause 1: a pose a fixed shoulder blade cannot stand for (the humerus reaches 3.0 mm into the shoulder blade or collar bone).
- **subscapularis**, deepest where a fixed shoulder blade can stand, at shoulder_flexion 169°, shoulder_abduction 60°, shoulder_rotation 58°: 8.5 mm in the scapula (FJ3384), 65 mm along the path from the origin and 23 mm from the insertion (path 88 mm), on the stretch after path point 0; the humerus raised 119° from the side, reaching 0.0 mm into the shoulder blade or collar bone. Surfaces: sphere on the humerus (radius 21.4 mm, not engaged; the point 34.7 mm from its centre). Cause 3: no surface near this point of the scapula on this stretch of the path.
- **teres_major**, deepest over the whole grid and where a fixed shoulder blade can stand, at shoulder_flexion 91°, shoulder_abduction 60°, shoulder_rotation -92°: 10.1 mm in the humerus (FJ3368), 158 mm along the path from the origin and 16 mm from the insertion (path 174 mm), on the stretch after path point 0; the humerus raised 90° from the side, reaching 0.0 mm into the shoulder blade or collar bone. Surfaces: cylinder on the humerus (radius 12.9 mm, not engaged; the point 2.7 mm from its axis). Cause 4: the path passes through the cylinder without lying on it (its rule for the turn leaves the path straight in this pose).
- **pectoralis_major_clavicular**, deepest over the whole grid and where a fixed shoulder blade can stand, at shoulder_flexion 91°, shoulder_abduction 120°, shoulder_rotation -92°: 5.2 mm in the scapula (FJ3384), 109 mm along the path from the origin and 106 mm from the insertion (path 215 mm), on the stretch after path point 0; the humerus raised 90° from the side, reaching 0.0 mm into the shoulder blade or collar bone. Surfaces: sphere on the humerus (radius 47.1 mm, engaged; the point 47.3 mm from its centre); cylinder on the humerus (radius 9.7 mm, not engaged; the point 40.4 mm from its axis). Cause 3: no surface near this point of the scapula on this stretch of the path.
- **pectoralis_major_sternocostal**, deepest over the whole grid and where a fixed shoulder blade can stand, at shoulder_flexion 91°, shoulder_abduction 180°, shoulder_rotation 8°: 4.3 mm in the scapula (FJ3384), 187 mm along the path from the origin and 49 mm from the insertion (path 237 mm), on the stretch after path point 0; the humerus raised 89° from the side, reaching 0.0 mm into the shoulder blade or collar bone. Surfaces: sphere on the humerus (radius 51.7 mm, engaged; the point 51.7 mm from its centre); cylinder on the humerus (radius 8.8 mm, not engaged; the point 33.7 mm from its axis). Cause 3: no surface near this point of the scapula on this stretch of the path.
- **pectoralis_major_abdominal**, deepest over the whole grid and where a fixed shoulder blade can stand, at shoulder_flexion 91°, shoulder_abduction 120°, shoulder_rotation -42°: 7.0 mm in the humerus (FJ3368), 287 mm along the path from the origin and 13 mm from the insertion (path 300 mm), on the stretch after path point 0; the humerus raised 90° from the side, reaching 1.0 mm into the shoulder blade or collar bone. Surfaces: sphere on the humerus (radius 46.8 mm, engaged; the point 46.7 mm from its centre); cylinder on the humerus (radius 8.6 mm, not engaged; the point 4.0 mm from its axis). Cause 4: the cylinder ends before the point, so the path is left straight.
- **coracobrachialis**, deepest over the whole grid, at shoulder_flexion 169°, shoulder_abduction 180°, shoulder_rotation -42°: 9.7 mm in the humerus (FJ3368), 106 mm along the path from the origin and 35 mm from the insertion (path 142 mm), on the stretch after path point 0; the humerus raised 11° from the side, reaching 2.1 mm into the shoulder blade or collar bone. Surfaces: sphere on the humerus (radius 34.2 mm, not engaged; the point 91.3 mm from its centre). Cause 1: a pose a fixed shoulder blade cannot stand for (the humerus reaches 2.1 mm into the shoulder blade or collar bone).
- **coracobrachialis**, deepest where a fixed shoulder blade can stand, at shoulder_flexion 169°, shoulder_abduction 120°, shoulder_rotation -92°: 9.7 mm in the humerus (FJ3368), 126 mm along the path from the origin and 39 mm from the insertion (path 165 mm), on the stretch after path point 0; the humerus raised 61° from the side, reaching 0.0 mm into the shoulder blade or collar bone. Surfaces: sphere on the humerus (radius 34.2 mm, engaged; the point 88.2 mm from its centre). Cause 3: no surface near this point of the humerus on this stretch of the path.
- **latissimus_dorsi_superior**, deepest over the whole grid, at shoulder_flexion 12°, shoulder_abduction 180°, shoulder_rotation 8°: 16.3 mm in the humerus (FJ3368), 248 mm along the path from the origin and 23 mm from the insertion (path 271 mm), on the stretch after path point 3; the humerus raised 168° from the side, reaching 4.1 mm into the shoulder blade or collar bone. Surfaces: cylinder on the humerus (radius 16.2 mm, not engaged; the point 8.3 mm from its axis). Cause 1: a pose a fixed shoulder blade cannot stand for (the humerus is raised 168° from the side and the humerus reaches 4.1 mm into the shoulder blade or collar bone).
- **latissimus_dorsi_superior**, deepest where a fixed shoulder blade can stand, at shoulder_flexion 169°, shoulder_abduction 60°, shoulder_rotation 58°: 16.1 mm in the humerus (FJ3368), 249 mm along the path from the origin and 23 mm from the insertion (path 272 mm), on the stretch after path point 3; the humerus raised 119° from the side, reaching 0.0 mm into the shoulder blade or collar bone. Surfaces: cylinder on the humerus (radius 16.2 mm, not engaged; the point 1.5 mm from its axis). Cause 4: the cylinder ends before the point, so the path is left straight.
- **latissimus_dorsi_middle**, deepest over the whole grid, at shoulder_flexion 169°, shoulder_abduction 0°, shoulder_rotation -92°: 18.2 mm in the humerus (FJ3368), 306 mm along the path from the origin and 43 mm from the insertion (path 349 mm), on the stretch after path point 3; the humerus raised 169° from the side, reaching 0.0 mm into the shoulder blade or collar bone. Surfaces: cylinder on the humerus (radius 12.0 mm, not engaged; the point 9.5 mm from its axis). Cause 1: a pose a fixed shoulder blade cannot stand for (the humerus is raised 169° from the side).
- **latissimus_dorsi_middle**, deepest where a fixed shoulder blade can stand, at shoulder_flexion 169°, shoulder_abduction 60°, shoulder_rotation 8°: 11.0 mm in the humerus (FJ3368), 322 mm along the path from the origin and 20 mm from the insertion (path 342 mm), on the stretch after path point 3; the humerus raised 119° from the side, reaching 0.0 mm into the shoulder blade or collar bone. Surfaces: cylinder on the humerus (radius 12.0 mm, not engaged; the point 0.6 mm from its axis). Cause 4: the path passes through the cylinder without lying on it (its rule for the turn leaves the path straight in this pose).
- **latissimus_dorsi_inferior**, deepest over the whole grid, at shoulder_flexion 12°, shoulder_abduction 180°, shoulder_rotation 8°: 18.2 mm in the humerus (FJ3368), 366 mm along the path from the origin and 51 mm from the insertion (path 417 mm), on the stretch after path point 2; the humerus raised 168° from the side, reaching 4.1 mm into the shoulder blade or collar bone. Surfaces: cylinder on the humerus (radius 11.5 mm, not engaged; the point 7.5 mm from its axis). Cause 1: a pose a fixed shoulder blade cannot stand for (the humerus is raised 168° from the side and the humerus reaches 4.1 mm into the shoulder blade or collar bone).
- **latissimus_dorsi_inferior**, deepest where a fixed shoulder blade can stand, at shoulder_flexion 91°, shoulder_abduction 180°, shoulder_rotation -92°: 8.9 mm in the humerus (FJ3368), 374 mm along the path from the origin and 16 mm from the insertion (path 389 mm), on the stretch after path point 2; the humerus raised 89° from the side, reaching 0.2 mm into the shoulder blade or collar bone. Surfaces: cylinder on the humerus (radius 11.5 mm, not engaged; the point 2.2 mm from its axis). Cause 4: the path passes through the cylinder without lying on it (its rule for the turn leaves the path straight in this pose).
- **triceps_long**, deepest over the whole grid, at shoulder_flexion 12°, shoulder_abduction 180°, shoulder_rotation -92°, elbow_flexion -1°: 8.7 mm in the humerus (FJ3368), 146 mm along the path from the origin and 152 mm from the insertion (path 298 mm), on the stretch after path point 0; the humerus raised 168° from the side, reaching 3.7 mm into the shoulder blade or collar bone. Surfaces: sphere on the humerus (radius 28.2 mm, engaged; the point 123.0 mm from its centre); cylinder on the humerus (radius 21.8 mm, not engaged; the point 152.0 mm from its axis). Cause 1: a pose a fixed shoulder blade cannot stand for (the humerus is raised 168° from the side and the humerus reaches 3.7 mm into the shoulder blade or collar bone).
- **triceps_long**, deepest where a fixed shoulder blade can stand, at shoulder_flexion 91°, shoulder_abduction 120°, shoulder_rotation -92°, elbow_flexion -1°: 7.6 mm in the humerus (FJ3368), 206 mm along the path from the origin and 79 mm from the insertion (path 285 mm), on the stretch after path point 0; the humerus raised 90° from the side, reaching 0.0 mm into the shoulder blade or collar bone. Surfaces: sphere on the humerus (radius 28.2 mm, not engaged; the point 194.5 mm from its centre); cylinder on the humerus (radius 21.8 mm, not engaged; the point 80.9 mm from its axis). Cause 3: no surface near this point of the humerus on this stretch of the path.

Attachments more than 1 mm inside their bone, and the origin of infraspinatus, which lies on the thin blade of the shoulder blade:

- brachialis origin: 1.4 mm inside the surface of the humerus; on the line from back to front through it the bone runs from -17.9 to 1.4 mm (negative behind the point).
- anconeus insertion: 1.3 mm inside the surface of the ulna; on the line from back to front through it the bone runs from -1.3 to 17.9 mm (negative behind the point).
- extensor_carpi_ulnaris insertion: 1.1 mm inside the surface of the fifth_metacarpal; on the line from back to front through it the bone runs from -1.2 to 5.5 mm (negative behind the point).
- flexor_carpi_ulnaris origin: 1.1 mm inside the surface of the humerus; on the line from back to front through it the bone runs from -1.2 to 4.9 mm (negative behind the point).
- flexor_carpi_ulnaris insertion: 2.1 mm inside the surface of the pisiform; on the line from back to front through it the bone runs from -5.0 to 3.7 mm (negative behind the point).
- flexor_carpi_ulnaris_ulnar insertion: 2.1 mm inside the surface of the pisiform; on the line from back to front through it the bone runs from -5.0 to 3.7 mm (negative behind the point).
- abductor_pollicis_longus origin: 1.4 mm inside the surface of the radius; on the line from back to front through it the bone runs from -1.6 to 7.1 mm (negative behind the point).
- deltoid_acromial origin: 2.3 mm inside the surface of the scapula; on the line from back to front through it the bone runs from -18.1 to 8.3 mm (negative behind the point).
- deltoid_acromial insertion: 1.9 mm inside the surface of the humerus; on the line from back to front through it the bone runs from -13.8 to 3.0 mm (negative behind the point).
- supraspinatus insertion: 1.5 mm inside the surface of the humerus; on the line from back to front through it the bone runs from -14.5 to 2.9 mm (negative behind the point).
- infraspinatus origin: 1.1 mm inside the surface of the scapula; on the line from back to front through it the bone runs from -1.9 to 1.2 mm (negative behind the point).
- infraspinatus insertion: 1.9 mm inside the surface of the humerus; on the line from back to front through it the bone runs from -3.3 to 20.9 mm (negative behind the point).
- teres_minor origin: 1.6 mm inside the surface of the scapula; on the line from back to front through it the bone runs from -1.9 to 5.1 mm (negative behind the point).
- teres_major origin: 2.8 mm inside the surface of the scapula; on the line from back to front through it the bone runs from -3.4 to 3.2 mm (negative behind the point).
- pectoralis_major_clavicular origin: 4.7 mm inside the surface of the clavicle; on the line from back to front through it the bone runs from -7.1 to 7.0 mm (negative behind the point).
- pectoralis_major_clavicular insertion: 2.1 mm inside the surface of the humerus; on the line from back to front through it the bone runs from -20.4 to 2.1 mm (negative behind the point).
- pectoralis_major_sternocostal insertion: 1.4 mm inside the surface of the humerus; on the line from back to front through it the bone runs from -20.2 to 1.4 mm (negative behind the point).
- pectoralis_major_abdominal origin: 1.8 mm inside the surface of the front_of_chest; on the line from back to front through it the bone runs from -7.7 to 1.8 mm (negative behind the point).
- pectoralis_major_abdominal insertion: 2.1 mm inside the surface of the humerus; on the line from back to front through it the bone runs from -18.3 to 2.1 mm (negative behind the point).
- triceps_long insertion: 1.7 mm inside the surface of the ulna; on the line from back to front through it the bone runs from -1.9 to 11.3 mm (negative behind the point).
- triceps_lateral origin: 1.4 mm inside the surface of the humerus; on the line from back to front through it the bone runs from -1.4 to 20.7 mm (negative behind the point).
- triceps_medial origin: 2.4 mm inside the surface of the humerus; on the line from back to front through it the bone runs from -2.8 to 12.7 mm (negative behind the point).
- triceps_medial insertion: 6.1 mm inside the surface of the ulna; on the line from back to front through it the bone runs from -6.9 to 7.3 mm (negative behind the point).
