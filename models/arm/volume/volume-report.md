# Labelled volume of the arm: build report

Written by `cargo run --release -p arm_volume` from `models/arm/volume/volume-rules.toml`. Do not edit.

Choices: filler `anatomy`, build `atlas`. Voxels 1 mm (352 × 274 × 706 = 68092288 voxels, origin (-332.0, -244.0, 660.0) mm in the atlas frame); surfaces on 2 mm cells.

**Licence.** The bone and muscle surfaces are remeshed from BodyParts3D, © The Database Center for Life Science licensed under CC Attribution 4.0 International (release 4.0; models/atlas/bodyparts3d/LICENSE-AND-ATTRIBUTION.md), and stay under CC BY 4.0. Changes: voxelised, overlaps resolved, gaps filled by the rules of models/arm/volume/volume-rules.toml, and re-surfaced by crates/arm_volume. The layers and fillers are placed from published measurements (each label's source).

Arm levels (atlas z): shoulder 1314.7 mm (level 0), elbow 1051.8 mm (level 1), wrist 805.7 mm (level 2).

## Labels

Each voxel carries one label. Volumes in cm³: the atlas surface's own; the voxels the body claims; after the overlaps are resolved; after keeping its largest piece (and the composite scaling, when chosen); at the end (after growing into the gaps); and enclosed by its final shared surface.

| # | label | kind | tissue | placed by | source | atlas | claimed | after overlaps | after pieces | final | surface | closed |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | scapula | bone | scapula | atlas surface FJ3384 | `bodyparts3d-licence` | 73.15 | 73.21 | 71.89 | 71.89 | 71.89 | 83.27 | yes |
| 2 | clavicle | bone | clavicle | atlas surface FJ3362 | `bodyparts3d-licence` | 27.25 | 27.23 | 26.98 | 26.98 | 26.98 | 29.53 | yes |
| 3 | humerus | bone | humerus | atlas surface FJ3368 | `bodyparts3d-licence` | 155.62 | 155.66 | 153.49 | 153.48 | 153.49 | 158.19 | yes |
| 4 | ulna | bone | ulna | atlas surface FJ3391 | `bodyparts3d-licence` | 38.25 | 38.26 | 37.41 | 37.41 | 37.42 | 39.54 | yes |
| 5 | radius | bone | radius | atlas surface FJ3349 | `bodyparts3d-licence` | 39.39 | 39.39 | 38.93 | 38.93 | 38.98 | 40.27 | yes |
| 6 | scaphoid | bone | scaphoid | atlas surface FJ3383 | `bodyparts3d-licence` | 1.65 | 1.64 | 1.63 | 1.63 | 1.64 | 1.77 | yes |
| 7 | lunate | bone | lunate | atlas surface FJ3374 | `bodyparts3d-licence` | 1.24 | 1.25 | 1.25 | 1.25 | 1.25 | 1.52 | yes |
| 8 | triquetral | bone | triquetral | atlas surface FJ3390 | `bodyparts3d-licence` | 0.97 | 0.97 | 0.96 | 0.96 | 0.97 | 1.11 | yes |
| 9 | pisiform | bone | pisiform | atlas surface FJ3382 | `bodyparts3d-licence` | 0.46 | 0.46 | 0.45 | 0.45 | 0.45 | 0.55 | yes |
| 10 | trapezium | bone | trapezium | atlas surface FJ3388 | `bodyparts3d-licence` | 1.52 | 1.53 | 1.52 | 1.52 | 1.54 | 1.68 | yes |
| 11 | trapezoid | bone | trapezoid | atlas surface FJ3389 | `bodyparts3d-licence` | 0.79 | 0.79 | 0.79 | 0.79 | 0.79 | 0.83 | yes |
| 12 | capitate | bone | capitate | atlas surface FJ3361 | `bodyparts3d-licence` | 2.38 | 2.38 | 2.37 | 2.37 | 2.37 | 2.62 | yes |
| 13 | hamate | bone | hamate | atlas surface FJ3367 | `bodyparts3d-licence` | 1.86 | 1.86 | 1.83 | 1.83 | 1.84 | 2.11 | yes |
| 14 | first_metacarpal | bone | first metacarpal | atlas surface FJ3350 | `bodyparts3d-licence` | 4.17 | 4.18 | 4.16 | 4.16 | 4.16 | 4.71 | yes |
| 15 | second_metacarpal | bone | second metacarpal | atlas surface FJ3352 | `bodyparts3d-licence` | 5.94 | 5.96 | 5.91 | 5.91 | 5.93 | 6.51 | yes |
| 16 | third_metacarpal | bone | third metacarpal | atlas surface FJ3354 | `bodyparts3d-licence` | 5.62 | 5.63 | 5.61 | 5.61 | 5.61 | 6.24 | yes |
| 17 | fourth_metacarpal | bone | fourth metacarpal | atlas surface FJ3356 | `bodyparts3d-licence` | 3.58 | 3.58 | 3.58 | 3.58 | 3.58 | 3.95 | yes |
| 18 | fifth_metacarpal | bone | fifth metacarpal | atlas surface FJ3358 | `bodyparts3d-licence` | 3.41 | 3.40 | 3.30 | 3.30 | 3.30 | 4.01 | yes |
| 19 | cartilage_trochlea | cartilage | articular cartilage of the trochlea | the hexahedra of `cartilage_trochlea` in models/arm/cartilage.json | `built (models/arm/cartilage-build-report.md)` | — | 1.07 | 0.83 | 0.83 | 0.83 | 0.92 | yes |
| 20 | cartilage_capitellum | cartilage | articular cartilage of the capitellum | the hexahedra of `cartilage_capitellum` in models/arm/cartilage.json | `built (models/arm/cartilage-build-report.md)` | — | 0.96 | 0.71 | 0.71 | 0.71 | 1.27 | yes |
| 21 | cartilage_notch | cartilage | articular cartilage of the trochlear notch | the hexahedra of `cartilage_notch` in models/arm/cartilage.json | `built (models/arm/cartilage-build-report.md)` | — | 0.68 | 0.60 | 0.60 | 0.60 | 0.35 | yes |
| 22 | cartilage_dish | cartilage | articular cartilage of the radial head's dish | the hexahedra of `cartilage_dish` in models/arm/cartilage.json | `built (models/arm/cartilage-build-report.md)` | — | 0.44 | 0.36 | 0.36 | 0.36 | 0.33 | yes |
| 23 | annular | ligament | annular ligament | the hexahedra of `annular` in models/arm/ligaments.json | `built (models/arm/ligament-build-report.md)` | — | 0.51 | 0.37 | 0.37 | 0.37 | 0.21 | yes |
| 24 | mcl_anterior_bundle | ligament | medial collateral ligament, anterior bundle | the hexahedra of `mcl_anterior_bundle` in models/arm/ligaments.json | `built (models/arm/ligament-build-report.md)` | — | 0.41 | 0.40 | 0.40 | 0.40 | 0.43 | yes |
| 25 | mcl_posterior_bundle | ligament | medial collateral ligament, posterior bundle | the hexahedra of `mcl_posterior_bundle` in models/arm/ligaments.json | `built (models/arm/ligament-build-report.md)` | — | 0.09 | 0.07 | 0.07 | 0.07 | 0.04 | yes |
| 26 | lcl_radial | ligament | radial collateral ligament | the hexahedra of `lcl_radial` in models/arm/ligaments.json | `built (models/arm/ligament-build-report.md)` | — | 0.20 | 0.17 | 0.17 | 0.17 | 0.11 | yes |
| 27 | lcl_lateral_ulnar | ligament | lateral ulnar collateral ligament | the hexahedra of `lcl_lateral_ulnar` in models/arm/ligaments.json | `built (models/arm/ligament-build-report.md)` | — | 0.38 | 0.24 | 0.24 | 0.24 | 0.20 | yes |
| 28 | capsule_anterior | ligament | elbow joint capsule, anterior | the hexahedra of `capsule_anterior` in models/arm/ligaments.json | `built (models/arm/ligament-build-report.md)` | — | 1.92 | 1.50 | 1.50 | 1.50 | 1.94 | yes |
| 29 | capsule_posterior | ligament | elbow joint capsule, posterior | the hexahedra of `capsule_posterior` in models/arm/ligaments.json | `built (models/arm/ligament-build-report.md)` | — | 4.54 | 2.85 | 2.85 | 2.85 | 3.63 | yes |
| 30 | interosseous_membrane | ligament | interosseous membrane of the forearm | atlas surface FJ1476 | `bodyparts3d-licence` | 4.02 | 4.03 | 3.94 | 3.94 | 3.95 | 4.11 | yes |
| 31 | biceps_long | muscle | biceps brachii, long head | atlas surface FJ1478 | `bodyparts3d-licence` | 95.46 | 95.45 | 94.18 | 94.18 | 65.34 | 67.46 | yes |
| 32 | biceps_short | muscle | biceps brachii, short head | atlas surface FJ1512 | `bodyparts3d-licence` | 74.01 | 74.02 | 73.41 | 73.40 | 60.29 | 62.66 | yes |
| 33 | brachialis | muscle | brachialis | atlas surface FJ1486 | `bodyparts3d-licence` | 76.71 | 76.76 | 74.30 | 74.29 | 127.07 | 131.72 | yes |
| 34 | brachioradialis | muscle | brachioradialis | atlas surface FJ1487 | `bodyparts3d-licence` | 79.10 | 79.17 | 79.03 | 79.03 | 57.87 | 60.41 | yes |
| 35 | pronator_teres | muscle | pronator teres, humeral head | atlas surface FJ1474 | `bodyparts3d-licence` | 12.14 | 12.10 | 11.92 | 11.91 | 25.84 | 27.33 | yes |
| 36 | extensor_carpi_radialis_longus | muscle | extensor carpi radialis longus | atlas surface FJ1490 | `bodyparts3d-licence` | 25.28 | 25.32 | 25.31 | 25.30 | 31.65 | 33.33 | yes |
| 37 | triceps_long | muscle | triceps brachii, long head | atlas surface FJ1479 | `bodyparts3d-licence` | 133.25 | 133.27 | 130.86 | 128.50 | 128.50 | 133.33 | yes |
| 38 | triceps_lateral | muscle | triceps brachii, lateral head | atlas surface FJ1477 | `bodyparts3d-licence` | 129.89 | 129.84 | 125.38 | 124.98 | 124.98 | 129.34 | yes |
| 39 | triceps_medial | muscle | triceps brachii, medial head | atlas surface FJ1480 | `bodyparts3d-licence` | 64.15 | 64.10 | 62.97 | 62.97 | 62.45 | 65.28 | yes |
| 40 | deltoid_acromial | muscle | deltoid, acromial part | atlas surface FJ1467 | `bodyparts3d-licence` | 93.17 | 93.11 | 92.58 | 92.54 | 92.99 | 98.72 | yes |
| 41 | deltoid_clavicular | muscle | deltoid, clavicular part | atlas surface FJ1468 | `bodyparts3d-licence` | 54.99 | 55.02 | 54.19 | 54.17 | 54.59 | 57.90 | yes |
| 42 | deltoid_spinal | muscle | deltoid, spinal part | atlas surface FJ1513 | `bodyparts3d-licence` | 170.27 | 170.32 | 167.53 | 167.52 | 167.75 | 174.41 | yes |
| 43 | coracobrachialis | muscle | coracobrachialis | atlas surface FJ1488 | `bodyparts3d-licence` | 21.05 | 21.07 | 20.88 | 20.88 | 20.62 | 21.71 | yes |
| 44 | anconeus | muscle | anconeus | atlas surface FJ1485 | `bodyparts3d-licence` | 7.46 | 7.48 | 7.46 | 7.45 | 11.00 | 11.76 | yes |
| 45 | pronator_teres_ulnar | muscle | pronator teres, ulnar head | atlas surface FJ1516 | `bodyparts3d-licence` | 4.94 | 4.96 | 4.84 | 4.84 | 7.58 | 7.85 | yes |
| 46 | supinator | muscle | supinator | atlas surface FJ1505 | `bodyparts3d-licence` | 11.30 | 11.30 | 11.27 | 11.26 | 20.42 | 21.15 | yes |
| 47 | extensor_carpi_radialis_brevis | muscle | extensor carpi radialis brevis | atlas surface FJ1489 | `bodyparts3d-licence` | 19.77 | 19.80 | 19.75 | 19.73 | 22.46 | 22.84 | yes |
| 48 | extensor_digitorum | muscle | extensor digitorum | atlas surface FJ1492 | `bodyparts3d-licence` | 29.12 | 29.10 | 29.07 | 29.05 | 31.03 | 32.42 | yes |
| 49 | extensor_digiti_minimi | muscle | extensor digiti minimi | atlas surface FJ1491 | `bodyparts3d-licence` | 6.71 | 6.73 | 6.73 | 6.73 | 7.81 | 8.46 | yes |
| 50 | extensor_carpi_ulnaris_humeral | muscle | extensor carpi ulnaris, humeral head | atlas surface FJ1472 | `bodyparts3d-licence` | 10.28 | 10.25 | 10.21 | 10.20 | 10.67 | 11.75 | yes |
| 51 | extensor_carpi_ulnaris_ulnar | muscle | extensor carpi ulnaris, ulnar head | atlas surface FJ1517 | `bodyparts3d-licence` | 6.33 | 6.36 | 6.22 | 6.21 | 7.00 | 6.98 | yes |
| 52 | abductor_pollicis_longus | muscle | abductor pollicis longus | atlas surface FJ1484 | `bodyparts3d-licence` | 15.94 | 15.96 | 15.71 | 15.71 | 15.79 | 16.22 | yes |
| 53 | extensor_pollicis_longus | muscle | extensor pollicis longus | atlas surface FJ1495 | `bodyparts3d-licence` | 4.99 | 5.00 | 4.86 | 4.39 | 6.84 | 6.90 | yes |
| 54 | extensor_pollicis_brevis | muscle | extensor pollicis brevis | atlas surface FJ1494 | `bodyparts3d-licence` | 3.67 | 3.65 | 3.63 | 3.63 | 4.59 | 4.87 | yes |
| 55 | extensor_indicis | muscle | extensor indicis | atlas surface FJ1493 | `bodyparts3d-licence` | 3.02 | 3.02 | 2.92 | 2.81 | 4.54 | 4.53 | yes |
| 56 | flexor_carpi_radialis | muscle | flexor carpi radialis | atlas surface FJ1496 | `bodyparts3d-licence` | 21.96 | 21.93 | 21.91 | 21.88 | 26.92 | 27.85 | yes |
| 57 | palmaris_longus | muscle | palmaris longus | atlas surface FJ1502 | `bodyparts3d-licence` | 15.74 | 15.70 | 15.51 | 15.46 | 15.67 | 17.32 | yes |
| 58 | flexor_carpi_ulnaris_humeral | muscle | flexor carpi ulnaris, humeral head | atlas surface FJ1473 | `bodyparts3d-licence` | 26.05 | 26.09 | 26.02 | 25.83 | 26.79 | 29.41 | yes |
| 59 | flexor_carpi_ulnaris_ulnar | muscle | flexor carpi ulnaris, ulnar head | atlas surface FJ1518 | `bodyparts3d-licence` | 20.32 | 20.30 | 18.94 | 18.93 | 19.47 | 21.22 | yes |
| 60 | flexor_digitorum_superficialis_humeroulnar | muscle | flexor digitorum superficialis, humero-ulnar head | atlas surface FJ1475 | `bodyparts3d-licence` | 47.67 | 47.68 | 47.31 | 47.10 | 57.65 | 59.60 | yes |
| 61 | flexor_digitorum_superficialis_radial | muscle | flexor digitorum superficialis, radial head | atlas surface FJ1499 | `bodyparts3d-licence` | 16.77 | 16.75 | 15.86 | 15.85 | 19.26 | 19.93 | yes |
| 62 | flexor_digitorum_profundus | muscle | flexor digitorum profundus | atlas surface FJ1497 | `bodyparts3d-licence` | 53.97 | 53.98 | 52.31 | 51.43 | 63.62 | 65.13 | yes |
| 63 | flexor_pollicis_longus | muscle | flexor pollicis longus | atlas surface FJ1498 | `bodyparts3d-licence` | 5.45 | 5.45 | 5.44 | 5.38 | 9.70 | 10.29 | yes |
| 64 | pronator_quadratus | muscle | pronator quadratus | atlas surface FJ1503 | `bodyparts3d-licence` | 6.55 | 6.56 | 6.50 | 6.49 | 9.69 | 9.64 | yes |
| 65 | subscapularis | muscle | subscapularis | atlas surface FJ1504 | `bodyparts3d-licence` | 46.49 | 46.51 | 46.48 | 46.44 | 46.51 | 51.77 | yes |
| 66 | supraspinatus | muscle | supraspinatus | atlas surface FJ1506 | `bodyparts3d-licence` | 33.65 | 33.66 | 32.17 | 32.17 | 32.17 | 33.36 | yes |
| 67 | infraspinatus | muscle | infraspinatus | atlas surface FJ1500 | `bodyparts3d-licence` | 106.28 | 106.31 | 96.12 | 93.89 | 93.91 | 95.94 | yes |
| 68 | teres_minor | muscle | teres minor | atlas surface FJ1508 | `bodyparts3d-licence` | 32.78 | 32.78 | 31.15 | 31.15 | 31.18 | 32.23 | yes |
| 69 | teres_major | muscle | teres major | atlas surface FJ1507 | `bodyparts3d-licence` | 37.44 | 37.41 | 35.09 | 35.09 | 35.29 | 38.75 | yes |
| 70 | pectoralis_major_clavicular | muscle | pectoralis major, clavicular part | atlas surface FJ1447 | `bodyparts3d-licence` | 47.23 | 47.23 | 45.73 | 45.65 | 45.90 | 50.07 | yes |
| 71 | pectoralis_major_sternocostal | muscle | pectoralis major, sternocostal part | atlas surface FJ1464 | `bodyparts3d-licence` | 397.11 | 397.00 | 396.57 | 396.57 | 398.79 | 420.63 | yes |
| 72 | pectoralis_major_abdominal | muscle | pectoralis major, abdominal part | atlas surface FJ1446 | `bodyparts3d-licence` | 25.10 | 25.07 | 24.41 | 24.41 | 24.80 | 27.31 | yes |
| 73 | abductor_pollicis_brevis | muscle | abductor pollicis brevis | atlas surface FJ1483 | `bodyparts3d-licence` | 1.82 | 1.83 | 1.78 | 1.78 | 6.96 | 4.15 | yes |
| 74 | flexor_pollicis_brevis_superficial | muscle | flexor pollicis brevis, superficial head | atlas surface FJ1514 | `bodyparts3d-licence` | 0.96 | 0.96 | 0.95 | 0.94 | 1.17 | 1.27 | yes |
| 75 | flexor_pollicis_brevis_deep | muscle | flexor pollicis brevis, deep head | atlas surface FJ1469 | `bodyparts3d-licence` | 0.85 | 0.84 | 0.79 | 0.79 | 1.68 | 1.64 | yes |
| 76 | opponens_pollicis | muscle | opponens pollicis | atlas surface FJ1501 | `bodyparts3d-licence` | 2.02 | 2.02 | 1.79 | 1.79 | 3.00 | 2.93 | yes |
| 77 | adductor_pollicis_oblique | muscle | adductor pollicis, oblique head | atlas surface FJ1481 | `bodyparts3d-licence` | 1.19 | 1.19 | 1.17 | 1.17 | 3.07 | 2.88 | yes |
| 78 | adductor_pollicis_transverse | muscle | adductor pollicis, transverse head | atlas surface FJ1515 | `bodyparts3d-licence` | 3.04 | 3.05 | 3.04 | 3.04 | 9.21 | 9.56 | yes |
| 79 | abductor_digiti_minimi | muscle | abductor digiti minimi | atlas surface FJ1466 | `bodyparts3d-licence` | 1.78 | 1.79 | 1.78 | 1.78 | 3.19 | 3.69 | yes |
| 80 | flexor_digiti_minimi_brevis | muscle | flexor digiti minimi brevis | atlas surface FJ1470 | `bodyparts3d-licence` | 0.65 | 0.64 | 0.62 | 0.61 | 1.35 | 1.42 | yes |
| 81 | opponens_digiti_minimi | muscle | opponens digiti minimi | atlas surface FJ1482 | `bodyparts3d-licence` | 0.98 | 0.98 | 0.94 | 0.94 | 3.95 | 3.92 | yes |
| 82 | lumbricals | muscle | lumbricals | atlas surface FJ1510 | `bodyparts3d-licence` | 2.31 | 2.33 | 2.22 | 0.69 | 6.18 | 6.66 | yes |
| 83 | dorsal_interossei | muscle | dorsal interossei | atlas surface FJ1509 | `bodyparts3d-licence` | 4.07 | 4.05 | 4.01 | 2.13 | 3.72 | 3.99 | yes |
| 84 | palmar_interossei | muscle | palmar interossei | atlas surface FJ1511 | `bodyparts3d-licence` | 0.85 | 0.84 | 0.72 | 0.27 | 1.64 | 1.68 | yes |
| 85 | flexor_retinaculum | ligament | flexor retinaculum of the wrist | atlas surface FJ1471 | `bodyparts3d-licence` | 1.13 | 1.12 | 1.02 | 1.02 | 1.27 | 1.63 | yes |
| 86 | triceps_tendon | muscle | common tendon of triceps brachii (long and lateral heads, with the medial head's superficial fibres) | the tendon voxels of triceps_long, triceps_lateral, triceps_medial at or below level 0.89, as one | `gray1918` | — | — | — | — | 1.24 | 1.08 | yes |
| 87 | axillary_fat | fat | axillary fat with its lymph nodes and the axillary vessels and cords (outside the model's arm; R14f 3.2) | Fill in levels [[-1.0, 0.2]] | `gray1918` | — | — | — | — | 130.53 | 119.56 | yes |
| 88 | elbow_fat_pads | fat | the fat pads of the olecranon, coronoid and radial fossae (fibro-adipose folds) | NearBone in levels [[0.92, 1.12]] | `mercer2007` | — | — | — | — | 3.46 | 2.30 | yes |
| 89 | elbow_fat | fat | the fat and loose tissue of the cubital fossa round the biceps tendon, brachial artery and median nerve, and the fat round the olecranon | Fill in levels [[0.92, 1.12]] | `konschake2017` | — | — | — | — | 20.87 | 18.24 | yes |
| 90 | neurovascular_bundles | filler | the neurovascular bundles inside the deep fascia (arteries, the basilic vein above its hiatus and the nerve lines) with a sheath of loose tissue round each | AroundBundles in levels [[0.2, 0.92], [1.12, 2.5]] | `fisse2021` | — | — | — | — | 17.28 | 15.13 | yes |
| 91 | vein_channel | filler | the channels of the deep veins inside the deep fascia (the brachial, radial and ulnar venae comitantes) with the sheath of loose tissue round each; each vein's lumen follows its tube law (biomech::vessel::tube_law) inside it | AroundBundles in levels [[0.2, 0.92], [1.12, 2.5]] | `shima1992` | — | — | — | — | 7.85 | 6.31 | yes |
| 92 | intermuscular_filler | filler | loose areolar tissue and intermuscular fat, with the septa and neurovascular bundles not yet separated (R14f 3.2 rows 5, 8 and 9) | GrowToBudget in levels [[0.2, 0.92], [1.12, 2.5]] | `gallagher2014` | — | — | — | — | 90.33 | 72.07 | yes |
| 93 | deep_fascia | fascia | deep (brachial and antebrachial) fascia | a layer outside the deep fascia's envelope, by measured thickness | `pirri2021` | — | — | — | — | 230.69 | 82.02 | yes |
| 94 | subcutaneous_fat | fat | subcutaneous fat, superficial and deep layers, with the superficial fascia, superficial veins and lymphatics | a layer outside the deep fascia's envelope, by measured thickness | `neumann2018` | — | — | — | — | 1399.37 | 1474.06 | yes |
| 95 | skin | skin | skin (epidermis and dermis) | a layer outside the deep fascia's envelope, by measured thickness | `neumann2018` | — | — | — | — | 414.74 | 599.12 | yes |

## Overlaps

49609 voxels (49.61 cm³) were claimed by more than one body. The largest pairs (voxels, cm³), each voxel given to the body of higher kind, or between two muscles to the one it lies deeper in:

| pair | cm³ |
|---|---|
| scapula / infraspinatus | 10.12 |
| triceps_lateral / deltoid_spinal | 4.01 |
| scapula / teres_major | 2.25 |
| triceps_long / triceps_lateral | 2.00 |
| clavicle / pectoralis_major_clavicular | 1.65 |
| scapula / teres_minor | 1.58 |
| ulna / triceps_medial | 1.45 |
| ulna / flexor_carpi_ulnaris_ulnar | 1.41 |
| humerus / brachialis | 1.31 |
| scapula / supraspinatus | 1.07 |
| capsule_posterior / triceps_medial | 1.00 |
| capsule_anterior / brachialis | 0.96 |
| interosseous_membrane / flexor_digitorum_profundus | 0.92 |
| biceps_long / brachialis | 0.82 |
| scapula / deltoid_spinal | 0.79 |
| flexor_digitorum_superficialis_humeroulnar / flexor_digitorum_superficialis_radial | 0.78 |
| humerus / triceps_medial | 0.65 |
| biceps_short / pectoralis_major_abdominal | 0.64 |
| scapula / deltoid_clavicular | 0.61 |
| capsule_posterior / triceps_long | 0.61 |

## Round V2: insertions and common tendons

- **triceps_medial** keeps its own insertion: the atlas draws it 1.17 cm³ into its bone, 4.26 cm² of it on the bone's surface (voxel faces); over that footprint it takes the layer its rule gives (1.32 cm³).
- triceps_medial kept 1.10 cm³ that the atlas also draws in capsule_posterior.
- triceps_medial kept 0.15 cm³ that the atlas also draws in triceps_long.
- **triceps_tendon** is one label of 1.24 cm³ (the tendon voxels of triceps_long, triceps_lateral, triceps_medial from level 0.89); the builder's body `triceps_long` carries it and triceps_lateral end on it.

## Round V2: soft tissues given to the solver as rigid obstacles

- **olecranon_fossa_fat_pad** (the posterior fat pad of the elbow in the olecranon fossa, under the posterior capsule, as a rigid surface carried by the humerus), carried by `humerus` (`mercer2007`): 0.79 cm³ of voxels, by the label they carry in the volume (cm³): ulna 0.35, cartilage_notch 0.14, capsule_posterior 0.01, elbow_fat_pads 0.28. Surface: 170 vertices, 336 triangles, 0.56 cm³ enclosed, closed and oriented: yes.

## Round V2: what the muscles rest on that the solver does not see

For each of the builder's muscles, the area of its voxel faces on a label that is no solver body (bones, the nine muscles, the common tendon) and lies within 10 mm of the humerus, ulna or radius (its deep side), by how far that neighbouring voxel lies from the nearest solver body or obstacle: within 2 mm (the solver meets something there), 2-5 mm, beyond 5 mm (empty space to the solver). cm².

| muscle | neighbour | within 2 mm | 2-5 mm | beyond 5 mm |
|---|---|---|---|---|
| biceps_long | capsule_anterior | 0.94 | 0.00 | 0.00 |
| biceps_long | deltoid_clavicular | 0.31 | 0.72 | 0.71 |
| biceps_long | pronator_teres_ulnar | 1.51 | 2.62 | 0.29 |
| biceps_long | pectoralis_major_clavicular | 0.43 | 1.69 | 0.74 |
| biceps_long | pectoralis_major_sternocostal | 1.11 | 2.79 | 0.98 |
| biceps_long | pectoralis_major_abdominal | 0.36 | 0.22 | 0.00 |
| biceps_long | axillary_fat | 6.43 | 9.59 | 4.20 |
| biceps_long | elbow_fat_pads | 1.50 | 0.39 | 0.00 |
| biceps_long | elbow_fat | 2.86 | 1.02 | 0.00 |
| biceps_long | neurovascular_bundles | 0.61 | 0.32 | 0.00 |
| biceps_long | intermuscular_filler | 3.06 | 0.78 | 0.99 |
| biceps_short | pectoralis_major_sternocostal | 0.00 | 0.18 | 0.46 |
| biceps_short | pectoralis_major_abdominal | 0.28 | 1.15 | 1.76 |
| biceps_short | axillary_fat | 1.99 | 4.74 | 8.79 |
| biceps_short | intermuscular_filler | 2.57 | 2.22 | 2.04 |
| biceps_short | deep_fascia | 0.00 | 0.24 | 0.57 |
| brachialis | cartilage_trochlea | 2.51 | 0.00 | 0.00 |
| brachialis | cartilage_capitellum | 2.26 | 0.04 | 0.00 |
| brachialis | lcl_lateral_ulnar | 1.31 | 0.60 | 0.00 |
| brachialis | capsule_anterior | 4.62 | 11.26 | 2.85 |
| brachialis | deltoid_clavicular | 0.34 | 0.58 | 0.00 |
| brachialis | pronator_teres_ulnar | 1.06 | 1.91 | 0.50 |
| brachialis | supinator | 0.50 | 1.09 | 0.54 |
| brachialis | flexor_digitorum_superficialis_humeroulnar | 0.06 | 0.37 | 0.26 |
| brachialis | flexor_digitorum_profundus | 1.29 | 1.07 | 0.17 |
| brachialis | elbow_fat_pads | 3.71 | 2.16 | 1.36 |
| brachialis | elbow_fat | 7.18 | 11.32 | 5.97 |
| brachialis | neurovascular_bundles | 1.11 | 1.18 | 3.53 |
| brachialis | vein_channel | 0.00 | 0.91 | 3.91 |
| brachialis | intermuscular_filler | 25.20 | 35.70 | 16.15 |
| brachialis | deep_fascia | 0.21 | 2.32 | 4.88 |
| brachioradialis | cartilage_capitellum | 0.59 | 0.00 | 0.00 |
| brachioradialis | supinator | 1.14 | 1.38 | 0.00 |
| brachioradialis | flexor_pollicis_longus | 1.14 | 1.85 | 0.87 |
| brachioradialis | pronator_quadratus | 0.52 | 0.04 | 0.00 |
| brachioradialis | elbow_fat | 2.77 | 4.79 | 0.03 |
| brachioradialis | neurovascular_bundles | 0.45 | 0.59 | 0.61 |
| brachioradialis | vein_channel | 0.18 | 0.63 | 0.05 |
| brachioradialis | intermuscular_filler | 9.60 | 7.23 | 2.70 |
| brachioradialis | deep_fascia | 2.73 | 7.83 | 3.50 |
| pronator_teres | cartilage_trochlea | 0.73 | 0.00 | 0.00 |
| pronator_teres | capsule_anterior | 1.75 | 2.25 | 0.00 |
| pronator_teres | pronator_teres_ulnar | 1.15 | 3.38 | 9.20 |
| pronator_teres | supinator | 2.38 | 5.50 | 0.16 |
| pronator_teres | extensor_carpi_radialis_brevis | 0.61 | 0.77 | 0.00 |
| pronator_teres | flexor_carpi_radialis | 0.09 | 0.59 | 0.47 |
| pronator_teres | flexor_digitorum_superficialis_radial | 0.09 | 0.60 | 2.21 |
| pronator_teres | flexor_pollicis_longus | 0.41 | 0.15 | 0.00 |
| pronator_teres | elbow_fat_pads | 1.18 | 1.19 | 0.60 |
| pronator_teres | elbow_fat | 3.02 | 3.06 | 0.97 |
| pronator_teres | neurovascular_bundles | 1.87 | 5.34 | 2.79 |
| pronator_teres | vein_channel | 0.47 | 1.93 | 3.08 |
| pronator_teres | intermuscular_filler | 2.44 | 2.09 | 0.00 |
| pronator_teres | deep_fascia | 0.13 | 1.80 | 1.67 |
| extensor_carpi_radialis_longus | supinator | 0.64 | 2.54 | 3.68 |
| extensor_carpi_radialis_longus | extensor_carpi_radialis_brevis | 2.71 | 5.39 | 8.76 |
| extensor_carpi_radialis_longus | abductor_pollicis_longus | 0.53 | 1.77 | 0.00 |
| extensor_carpi_radialis_longus | extensor_pollicis_brevis | 0.00 | 1.27 | 0.08 |
| extensor_carpi_radialis_longus | flexor_pollicis_longus | 0.54 | 1.67 | 0.00 |
| extensor_carpi_radialis_longus | abductor_pollicis_brevis | 0.22 | 0.62 | 0.84 |
| extensor_carpi_radialis_longus | elbow_fat | 3.28 | 3.57 | 2.84 |
| extensor_carpi_radialis_longus | neurovascular_bundles | 1.59 | 0.49 | 0.00 |
| extensor_carpi_radialis_longus | vein_channel | 0.45 | 1.75 | 0.02 |
| extensor_carpi_radialis_longus | intermuscular_filler | 4.37 | 1.94 | 0.02 |
| extensor_carpi_radialis_longus | deep_fascia | 3.42 | 8.17 | 6.74 |
| triceps_long | scapula | 0.00 | 0.21 | 0.73 |
| triceps_long | axillary_fat | 0.00 | 0.29 | 1.04 |
| triceps_long | intermuscular_filler | 3.55 | 3.29 | 0.00 |
| triceps_lateral | deltoid_spinal | 0.15 | 0.89 | 3.27 |
| triceps_lateral | axillary_fat | 1.64 | 1.33 | 1.87 |
| triceps_lateral | neurovascular_bundles | 0.96 | 0.00 | 0.00 |
| triceps_lateral | intermuscular_filler | 24.99 | 16.03 | 2.97 |
| triceps_lateral | deep_fascia | 0.38 | 3.47 | 6.54 |
| triceps_medial | cartilage_notch | 0.55 | 0.23 | 0.00 |
| triceps_medial | mcl_posterior_bundle | 0.16 | 0.41 | 0.00 |
| triceps_medial | capsule_posterior | 1.53 | 0.85 | 0.00 |
| triceps_medial | coracobrachialis | 0.01 | 1.10 | 1.33 |
| triceps_medial | anconeus | 0.60 | 0.88 | 0.00 |
| triceps_medial | elbow_fat_pads | 3.45 | 1.83 | 0.48 |
| triceps_medial | elbow_fat | 3.49 | 4.09 | 0.43 |
| triceps_medial | neurovascular_bundles | 1.08 | 4.26 | 3.14 |
| triceps_medial | intermuscular_filler | 26.23 | 21.59 | 3.90 |
| triceps_medial | deep_fascia | 0.61 | 3.72 | 4.54 |

## Round V2: growth by measured share

Each group's members grow toward (or, in an `atlas` group, give up to) their measured share of the group (volume-rules.toml `[[share]]`). Volumes in cm³: the atlas surface's, the voxels before the growth, the target, the final, and what the member took from the gap, took from other members and gave.

| group | member | measured share | atlas | before | target | final | final ÷ target | from the gap | from members | given |
|---|---|---|---|---|---|---|---|---|---|---|
| elbow | biceps_long + biceps_short | 18.8 % | 169.5 | 165.1 | 124.7 | 125.8 | 1.01 | 0.1 | 0.0 | 39.4 |
| elbow | brachialis | 19.1 % | 76.7 | 72.7 | 126.9 | 126.9 | 1.00 | 3.5 | 50.7 | 0.0 |
| elbow | brachioradialis | 8.4 % | 79.1 | 78.8 | 55.7 | 57.9 | 1.04 | 0.1 | 0.0 | 21.0 |
| elbow | pronator_teres + pronator_teres_ulnar | 5.0 % | 17.1 | 15.3 | 33.4 | 33.4 | 1.00 | 8.4 | 9.7 | 0.0 |
| elbow | triceps_long + triceps_lateral + triceps_medial + triceps_tendon | 48.7 % | 327.3 | 317.2 | kept as drawn | 317.2 | — | 0.0 | 0.0 | 0.0 |
| forearm | extensor_carpi_radialis_longus | 8.4 % | 25.3 | 25.3 | 38.9 | 31.7 | 0.82 | 6.4 | 0.0 | 0.0 |
| forearm | extensor_carpi_radialis_brevis | 4.9 % | 19.8 | 19.6 | 22.4 | 22.5 | 1.00 | 2.8 | 0.0 | 0.0 |
| forearm | anconeus | 2.4 % | 7.5 | 7.5 | 11.2 | 11.0 | 0.98 | 3.6 | 0.0 | 0.0 |
| forearm | supinator | 4.4 % | 11.3 | 11.3 | 20.4 | 20.4 | 1.00 | 9.2 | 0.0 | 0.0 |
| forearm | pronator_quadratus | 2.5 % | 6.6 | 6.5 | 11.6 | 9.8 | 0.84 | 3.3 | 0.0 | 0.0 |
| forearm | extensor_carpi_ulnaris_humeral + extensor_carpi_ulnaris_ulnar | 3.8 % | 16.6 | 16.4 | 17.6 | 17.7 | 1.00 | 1.2 | 0.0 | 0.0 |
| forearm | flexor_carpi_radialis | 7.8 % | 22.0 | 21.9 | 36.1 | 26.9 | 0.75 | 5.0 | 0.0 | 0.0 |
| forearm | flexor_carpi_ulnaris_humeral + flexor_carpi_ulnaris_ulnar | 8.3 % | 46.4 | 44.8 | 44.8 | 46.3 | 1.03 | 1.5 | 0.0 | 0.0 |
| forearm | palmaris_longus | 2.2 % | 15.7 | 15.5 | 15.5 | 15.7 | 1.01 | 0.2 | 0.0 | 0.0 |
| forearm | extensor_digitorum | 6.4 % | 29.1 | 29.0 | 29.6 | 31.0 | 1.05 | 2.0 | 0.0 | 0.0 |
| forearm | extensor_digiti_minimi | 1.6 % | 6.7 | 6.7 | 7.3 | 7.8 | 1.08 | 1.1 | 0.0 | 0.0 |
| forearm | extensor_indicis | 0.9 % | 3.0 | 2.8 | 4.4 | 4.5 | 1.04 | 1.7 | 0.0 | 0.0 |
| forearm | extensor_pollicis_longus | 1.5 % | 5.0 | 4.4 | 6.8 | 6.8 | 1.00 | 2.5 | 0.0 | 0.0 |
| forearm | extensor_pollicis_brevis | 1.0 % | 3.7 | 3.6 | 4.6 | 4.6 | 1.01 | 1.0 | 0.0 | 0.0 |
| forearm | flexor_digitorum_superficialis_humeroulnar + flexor_digitorum_superficialis_radial | 16.7 % | 64.4 | 61.8 | 76.9 | 76.9 | 1.00 | 15.1 | 0.0 | 0.0 |
| forearm | flexor_digitorum_profundus | 20.6 % | 54.0 | 48.2 | 94.9 | 63.7 | 0.67 | 15.5 | 0.0 | 0.0 |
| forearm | flexor_pollicis_longus | 3.8 % | 5.4 | 5.4 | 17.7 | 9.7 | 0.55 | 4.3 | 0.0 | 0.0 |
| forearm | abductor_pollicis_longus | 2.7 % | 15.9 | 15.7 | 15.7 | 15.8 | 1.00 | 0.1 | 0.0 | 0.0 |

Gap taken by the nearest muscle because no muscle below its share could reach it: 4.2 cm³. A member gives voxels only from its belly (the layers where its section is at least a quarter of its largest), in each layer its surplus in proportion to the section there (so that it shrinks evenly along its length), and never its tendon. Moved afterwards to keep each muscle in one piece (cm³): biceps_long 0.01, biceps_short 0.14, brachialis 0.01, brachioradialis 0.04, pronator_teres 0.01, extensor_carpi_radialis_longus 0.06, coracobrachialis 0.00, anconeus 0.01, pronator_teres_ulnar 0.01, supinator 0.00, extensor_digitorum 0.00, extensor_carpi_ulnaris_ulnar 0.01, abductor_pollicis_longus 0.00, extensor_pollicis_longus 0.01, extensor_indicis 0.01, flexor_carpi_radialis 0.01, palmaris_longus 0.00, flexor_digitorum_superficialis_humeroulnar 0.01, flexor_digitorum_superficialis_radial 0.00, flexor_digitorum_profundus 0.04, flexor_pollicis_longus 0.01, pronator_quadratus 0.10, abductor_pollicis_brevis 0.03, flexor_pollicis_brevis_superficial 0.00, flexor_pollicis_brevis_deep 0.03, opponens_pollicis 0.26, adductor_pollicis_oblique 0.01, adductor_pollicis_transverse 0.02, abductor_digiti_minimi 0.03, opponens_digiti_minimi 0.01, lumbricals 0.02, dorsal_interossei 0.01, palmar_interossei 0.01.

## Tissue round 18: the bundles displace the muscles the atlas draws over them

The bundles named by an around-bundles rule's `displace` take the muscle voxels within their tube (radius and sheath), where the bundle's centreline runs inside the deep fascia, in the rule's levels: 11.35 cm³ in all, besides the 7.26 cm³ they keep of the space no body claims. Tendon voxels left as tendon: 2.13 cm³. The members of the share groups grow their volume back elsewhere (above). By bundle and muscle (cm³):

| bundle | muscle | displaced | tendon left |
|---|---|---|---|
| anterior_interosseous_artery | flexor_digitorum_profundus | 0.62 | 0.00 |
| anterior_interosseous_artery | pronator_quadratus | 0.01 | 0.02 |
| brachial_artery | biceps_long | 0.00 | 0.01 |
| brachial_artery | biceps_short | 1.42 | 0.00 |
| brachial_artery | brachialis | 1.10 | 0.00 |
| brachial_artery | pronator_teres | 0.01 | 0.00 |
| brachial_artery | coracobrachialis | 0.17 | 0.00 |
| brachial_vein_lateral | biceps_short | 0.50 | 0.01 |
| brachial_vein_lateral | brachialis | 0.39 | 0.00 |
| brachial_vein_lateral | pronator_teres | 0.01 | 0.00 |
| brachial_vein_lateral | coracobrachialis | 0.49 | 0.00 |
| common_interosseous_artery | brachialis | 0.00 | 0.01 |
| common_interosseous_artery | flexor_digitorum_profundus | 0.04 | 0.00 |
| deep_brachial_artery | triceps_medial | 0.53 | 0.00 |
| medial_brachial_vein | biceps_short | 0.52 | 0.00 |
| medial_brachial_vein | brachialis | 0.04 | 0.00 |
| medial_brachial_vein | pronator_teres | 0.01 | 0.00 |
| radial_artery | biceps_long | 0.02 | 0.02 |
| radial_artery | brachioradialis | 0.14 | 0.28 |
| radial_artery | pronator_teres | 0.57 | 0.42 |
| radial_artery | pronator_teres_ulnar | 0.07 | 0.07 |
| radial_artery | extensor_carpi_radialis_brevis | 0.06 | 0.07 |
| radial_artery | flexor_pollicis_longus | 0.00 | 0.01 |
| radial_vein | brachioradialis | 0.00 | 0.04 |
| radial_vein | pronator_teres | 0.20 | 0.01 |
| radial_vein | pronator_teres_ulnar | 0.48 | 0.24 |
| radial_vein | flexor_pollicis_longus | 0.00 | 0.05 |
| radial_vein_lateral | brachioradialis | 0.09 | 0.06 |
| radial_vein_lateral | pronator_teres | 0.08 | 0.04 |
| radial_vein_lateral | extensor_carpi_radialis_longus | 0.00 | 0.03 |
| radial_vein_lateral | extensor_carpi_radialis_brevis | 0.03 | 0.07 |
| ulnar_artery | brachialis | 0.03 | 0.00 |
| ulnar_artery | pronator_teres_ulnar | 0.00 | 0.11 |
| ulnar_artery | flexor_digitorum_superficialis_humeroulnar | 0.83 | 0.10 |
| ulnar_artery | flexor_digitorum_profundus | 1.07 | 0.07 |
| ulnar_vein | pronator_teres | 0.01 | 0.00 |
| ulnar_vein | pronator_teres_ulnar | 0.01 | 0.11 |
| ulnar_vein | flexor_digitorum_superficialis_humeroulnar | 0.14 | 0.09 |
| ulnar_vein | flexor_digitorum_profundus | 1.47 | 0.20 |
| ulnar_vein_medial | flexor_digitorum_superficialis_humeroulnar | 0.18 | 0.00 |
| ulnar_vein_medial | flexor_digitorum_profundus | 0.02 | 0.00 |

## The space between the muscles

The envelope of the deep fascia holds 2791.7 cm³. In the levels of the grow-to-budget rule, section by section: the space inside the envelope, the space no body claims (the atlas's gap), the filler left, its share of the inside, and how far the muscles grew into the gap (the geodesic distance from the nearest muscle up to which the gap became muscle, smoothed over ±5 mm along the arm; 0 where the gap was already within the budget), the neurovascular bundles' filler, which counts toward the budget, and the share of both. Every 10th layer, and the R14f levels:

Drawn round the 11 vessels known to run under it as well, after the muscles have grown, the envelope gains 27.6 cm³ of loose tissue and vessel channel; no muscle changes (`gray1918`).

| z (mm) | level | inside (cm²) | gap (cm²) | filler left (cm²) | share | grown up to (mm) | bundles (cm²) | filler + bundles share |
|---|---|---|---|---|---|---|---|---|
| 683.5 | 2.50 | 0.2 | 0.04 | 0.01 | 4.2 % | 1.0 | 0.00 | 4.2 % |
| 693.5 | 2.46 | 0.7 | 0.28 | 0.06 | 8.5 % | 2.8 | 0.00 | 8.5 % |
| 703.5 | 2.42 | 0.8 | 0.16 | 0.05 | 6.2 % | 1.0 | 0.00 | 6.2 % |
| 713.5 | 2.37 | 0.8 | 0.08 | 0.05 | 6.0 % | 1.0 | 0.00 | 6.0 % |
| 723.5 | 2.33 | 4.1 | 1.31 | 0.26 | 6.3 % | 12.0 | 0.00 | 6.3 % |
| 733.5 | 2.29 | 8.8 | 3.47 | 0.54 | 6.1 % | 17.9 | 0.01 | 6.2 % |
| 743.5 | 2.25 | 11.6 | 5.77 | 0.67 | 5.8 % | 8.5 | 0.05 | 6.2 % |
| 753.5 | 2.21 | 12.5 | 6.33 | 0.75 | 6.0 % | 8.4 | 0.02 | 6.2 % |
| 763.5 | 2.17 | 13.0 | 5.94 | 0.73 | 5.6 % | 9.5 | 0.08 | 6.2 % |
| 773.5 | 2.13 | 16.5 | 7.64 | 0.91 | 5.5 % | 12.6 | 0.11 | 6.2 % |
| 783.5 | 2.09 | 17.4 | 6.74 | 0.96 | 5.5 % | 11.7 | 0.12 | 6.2 % |
| 793.5 | 2.05 | 16.2 | 5.94 | 0.77 | 4.7 % | 28.2 | 0.24 | 6.2 % |
| 803.5 | 2.01 | 13.1 | 5.68 | 0.52 | 4.0 % | 33.6 | 0.29 | 6.2 % |
| 813.5 | 1.97 | 12.0 | 4.10 | 1.66 | 13.9 % | 3.0 | 0.16 | 15.2 % |
| 823.5 | 1.93 | 12.0 | 2.80 | 0.50 | 4.2 % | 18.4 | 0.24 | 6.2 % |
| 833.5 | 1.89 | 11.7 | 2.59 | 0.58 | 5.0 % | 9.0 | 0.14 | 6.2 % |
| 843.5 | 1.85 | 12.2 | 2.94 | 0.66 | 5.4 % | 4.1 | 0.09 | 6.2 % |
| 853.5 | 1.81 | 13.1 | 2.31 | 0.68 | 5.2 % | 1.7 | 0.13 | 6.2 % |
| 863.5 | 1.77 | 14.5 | 2.15 | 0.55 | 3.8 % | 5.9 | 0.35 | 6.2 % |
| 873.5 | 1.72 | 16.1 | 2.53 | 0.58 | 3.6 % | 12.1 | 0.42 | 6.2 % |
| 883.5 | 1.68 | 17.9 | 2.17 | 0.57 | 3.2 % | 6.5 | 0.54 | 6.2 % |
| 893.5 | 1.64 | 20.1 | 2.50 | 0.72 | 3.6 % | 4.1 | 0.53 | 6.2 % |
| 903.5 | 1.60 | 22.5 | 2.77 | 0.95 | 4.2 % | 4.4 | 0.45 | 6.2 % |
| 913.5 | 1.56 | 25.2 | 3.23 | 1.12 | 4.5 % | 4.5 | 0.44 | 6.2 % |
| 923.5 | 1.52 | 27.5 | 3.88 | 1.21 | 4.4 % | 5.8 | 0.50 | 6.2 % |
| 933.5 | 1.48 | 29.8 | 4.01 | 1.34 | 4.5 % | 6.9 | 0.51 | 6.2 % |
| 943.5 | 1.44 | 32.1 | 4.06 | 1.38 | 4.3 % | 7.5 | 0.61 | 6.2 % |
| 953.5 | 1.40 | 34.2 | 4.73 | 1.57 | 4.6 % | 2.8 | 0.55 | 6.2 % |
| 963.5 | 1.36 | 35.7 | 4.99 | 1.47 | 4.1 % | 2.4 | 0.74 | 6.2 % |
| 973.5 | 1.32 | 37.4 | 5.96 | 1.53 | 4.1 % | 3.5 | 0.79 | 6.2 % |
| 983.5 | 1.28 | 39.1 | 8.04 | 1.63 | 4.2 % | 4.5 | 0.79 | 6.2 % |
| 993.5 | 1.24 | 39.8 | 8.90 | 1.46 | 3.7 % | 15.6 | 1.01 | 6.2 % |
| 1003.5 | 1.20 | 39.6 | 9.16 | 1.45 | 3.7 % | 13.7 | 1.01 | 6.2 % |
| 1013.5 | 1.16 | 38.1 | 8.20 | 1.55 | 4.1 % | 13.2 | 0.81 | 6.2 % |
| 1074.5 | 0.91 | 25.2 | 2.74 | 1.46 | 5.8 % | 5.0 | 0.10 | 6.2 % |
| 1084.5 | 0.88 | 26.8 | 2.25 | 1.35 | 5.0 % | 3.0 | 0.31 | 6.2 % |
| 1094.5 | 0.84 | 28.9 | 2.02 | 1.38 | 4.8 % | 2.0 | 0.41 | 6.2 % |
| 1104.5 | 0.80 | 31.8 | 1.88 | 1.48 | 4.7 % | 1.0 | 0.49 | 6.2 % |
| 1114.5 | 0.76 | 36.0 | 1.59 | 1.59 | 4.4 % | 0.0 | 0.57 | 6.0 % |
| 1124.5 | 0.72 | 39.7 | 1.33 | 1.33 | 3.4 % | 0.0 | 0.62 | 4.9 % |
| 1134.5 | 0.69 | 42.8 | 1.78 | 1.78 | 4.2 % | 0.0 | 0.63 | 5.6 % |
| 1144.5 | 0.65 | 45.9 | 2.64 | 2.11 | 4.6 % | 1.0 | 0.74 | 6.2 % |
| 1154.5 | 0.61 | 50.2 | 2.57 | 2.42 | 4.8 % | 1.0 | 0.69 | 6.2 % |
| 1164.5 | 0.57 | 55.1 | 2.06 | 2.06 | 3.7 % | 0.0 | 0.55 | 4.7 % |
| 1174.5 | 0.53 | 59.0 | 2.03 | 2.03 | 3.4 % | 0.0 | 0.47 | 4.2 % |
| 1184.5 | 0.50 | 62.0 | 1.90 | 1.90 | 3.1 % | 0.0 | 0.16 | 3.3 % |
| 1194.5 | 0.46 | 67.9 | 2.05 | 2.05 | 3.0 % | 0.0 | 0.16 | 3.3 % |
| 1204.5 | 0.42 | 73.8 | 3.01 | 3.01 | 4.1 % | 0.0 | 0.17 | 4.3 % |
| 1214.5 | 0.38 | 79.3 | 3.54 | 3.54 | 4.5 % | 0.0 | 0.12 | 4.6 % |
| 1224.5 | 0.34 | 84.7 | 4.33 | 4.33 | 5.1 % | 0.0 | 0.18 | 5.3 % |
| 1234.5 | 0.31 | 91.5 | 6.42 | 5.67 | 6.2 % | 1.0 | 0.00 | 6.2 % |
| 1244.5 | 0.27 | 96.7 | 6.16 | 5.97 | 6.2 % | 1.0 | 0.02 | 6.2 % |
| 1254.5 | 0.23 | 106.3 | 8.85 | 6.49 | 6.1 % | 1.0 | 0.10 | 6.2 % |

## Sections against the atlas (R14f section 1.2)

The atlas columns repeat R14f's measurement (its slicing script, now `arm_volume::section`, on the same 35 files at 0.25 mm): the convex hull of the muscle and bone sections, the sum of the muscles' areas, the bones', the area claimed twice and the hull less the union. The volume columns are the voxel layer nearest each level: the envelope of the deep fascia (the volume's counterpart of the hull), the muscles, the bones, the filler, the fat inside the envelope (axilla and elbow), and the whole arm with its fat and skin. Areas in cm².

| z | atlas hull | atlas muscle | atlas bone | atlas overlap | atlas void | void share | envelope | muscle | bone | filler | fat inside | filler + fat share | whole section | subcutaneous fat | skin |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1280 | 76.9 | 40.3 | 4.9 | 0.03 | 31.7 | 41 % | 119.6 | 99.2 | 8.0 | 0.00 | 12.42 | 10.4 % | 206.1 | 65.0 | 12.4 |
| 1249 | 51.6 | 33.4 | 4.0 | 0.26 | 14.5 | 28 % | 101.3 | 87.9 | 6.0 | 7.30 | 0.00 | 7.2 % | 193.0 | 68.6 | 14.5 |
| 1220 | 41.4 | 30.8 | 3.9 | 0.62 | 7.4 | 18 % | 83.7 | 72.9 | 5.8 | 5.02 | 0.00 | 6.0 % | 161.9 | 56.6 | 14.4 |
| 1183 | 48.3 | 38.1 | 3.2 | 0.27 | 7.2 | 15 % | 62.4 | 56.2 | 3.2 | 2.97 | 0.00 | 4.8 % | 114.5 | 36.5 | 10.6 |
| 1150 | 47.3 | 39.0 | 2.9 | 0.25 | 5.7 | 12 % | 47.8 | 42.0 | 2.8 | 2.96 | 0.00 | 6.2 % | 82.8 | 23.9 | 7.4 |
| 1117 | 37.6 | 31.6 | 2.9 | 0.54 | 3.7 | 10 % | 37.2 | 32.3 | 2.8 | 2.04 | 0.00 | 5.5 % | 62.5 | 17.2 | 5.2 |
| 1100 | 32.2 | 25.8 | 3.0 | 0.46 | 3.9 | 12 % | 30.7 | 25.8 | 2.9 | 2.00 | 0.00 | 6.5 % | 48.6 | 12.1 | 3.9 |
| 1078 | 27.6 | 19.6 | 3.9 | 0.35 | 4.4 | 16 % | 26.1 | 20.4 | 3.8 | 1.91 | 0.00 | 7.3 % | 41.8 | 10.6 | 3.3 |
| 1065 | 26.3 | 17.2 | 5.5 | 0.52 | 4.2 | 16 % | 24.1 | 14.6 | 6.5 | 0.00 | 3.04 | 12.6 % | 40.4 | 10.7 | 3.3 |
| 1052 | 28.5 | 14.9 | 9.5 | 0.59 | 4.7 | 16 % | 28.1 | 13.9 | 10.5 | 0.00 | 3.69 | 13.1 % | 43.6 | 9.8 | 3.4 |
| 1035 | 34.0 | 16.1 | 4.3 | 0.66 | 14.4 | 42 % | 31.1 | 15.4 | 6.2 | 0.00 | 9.39 | 30.2 % | 46.0 | 9.1 | 3.4 |
| 1020 | 39.1 | 22.4 | 6.1 | 0.47 | 11.1 | 28 % | 36.1 | 27.4 | 6.5 | 2.24 | 0.00 | 6.2 % | 49.7 | 7.7 | 3.4 |
| 1000 | 42.7 | 26.2 | 4.2 | 0.38 | 12.8 | 30 % | 39.8 | 33.1 | 4.2 | 2.47 | 0.00 | 6.2 % | 53.4 | 7.5 | 3.7 |
| 966 | 40.2 | 28.1 | 3.0 | 0.14 | 9.2 | 23 % | 36.2 | 30.8 | 3.2 | 2.25 | 0.00 | 6.2 % | 50.3 | 7.8 | 3.8 |

## The fat's share of the section against MULTIS

| segment | level (z) | subcutaneous fat share here | MULTIS young lean men |
|---|---|---|---|
| upper arm | 1165 | 0.294 | 0.216 (`neumann2018`) |
| forearm | 916 | 0.167 | 0.141 (`neumann2018`) |

## Largest sections against Kobayashi et al. 2026

The largest anatomical cross-section of each muscle group along the atlas z, and its place as a share of the group's length from its upper end; the atlas columns from the atlas surfaces (sections every 2 mm), the volume's from its voxels.

| muscles | atlas (cm²) | atlas place | volume (cm²) | volume place | measured (cm²) | measured place | source |
|---|---|---|---|---|---|---|---|
| biceps_long + biceps_short | 14.55 | 0.50 | 10.48 | 0.50 | 7.2 | 0.48 | `kobayashi2026` |
| brachialis | 7.09 | 0.58 | 9.14 | 0.58 | 8.3 | 0.56 | `kobayashi2026` |
| brachioradialis | 6.57 | 0.40 | 5.52 | 0.40 | 5.6 | 0.57 | `kobayashi2026` |

## Shared surfaces

The surfaces are drawn on 2 mm cells, each labelled by the most common of its voxels. 312 cells joined a bone or muscle to reconnect pieces that coarsening broke it into (a path of cells that hold some of its voxels), and 711 cells in stray pieces of a bone or muscle joined their neighbours. To make every label edge-manifold 39668 cells were changed (0 problems left). The result: 909 interfaces, 933888 triangles, 398936 vertices (293703 free, 92306 on junction lines, 12927 fixed where junction lines meet).

**Checks.**

- Every voxel carries exactly one label: yes.
- Every label's surface is closed and consistently oriented (each edge used by exactly two of its triangles, in opposite directions): yes.
- The volumes enclosed by the labels' surfaces add up to the volume inside the outer surface: 5067.027 cm³ against 5067.027 cm³ (difference 1.7e-14), so the surfaces leave no gap and no overlap.
- Each triangle belongs to one interface, seen from its two sides (by construction).

### Triangle quality of the builder's bodies

For each body: the shared surface built here, the atlas's own surface, and the surface the solver uses today (`models/arm/tissue.json`, after its overlap relaxation). Edge lengths in mm; angles in degrees; the radius ratio R/2r is 1 for an equilateral triangle and 1.21 for a right isosceles one; the last column is the coefficient of variation of the triangle areas.

| body | surface | triangles | mean edge | edge CV | edge range | smallest angle | 5th pct smallest angle | mean smallest angle | under 20° | under 5° | radius ratio, 95th pct | area CV |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| biceps_long | shared (this build) | 12188 | 1.97 | 0.26 | 0.31–4.16 | 7.1 | 27.2 | 41.4 | 1.4 % | 0.00 % | 1.63 | 0.36 |
| biceps_long | atlas FJ1478 | 1426 | 8.10 | 0.96 | 0.00–48.91 | 0.3 | 2.2 | 13.6 | 77.8 % | 22.30 % | 67.75 | 1.67 |
| biceps_long | tissue.json | 2634 | 3.84 | 0.17 | 0.37–6.64 | 1.3 | 35.0 | 47.7 | 1.4 % | 0.19 % | 1.27 | 0.23 |
| biceps_short | shared (this build) | 10704 | 1.96 | 0.27 | 0.31–4.04 | 7.1 | 25.4 | 41.4 | 2.0 % | 0.00 % | 1.67 | 0.38 |
| biceps_short | atlas FJ1512 | 1856 | 6.23 | 1.14 | 0.02–57.57 | 0.4 | 2.3 | 13.9 | 78.0 % | 21.34 % | 67.42 | 2.01 |
| biceps_short | tissue.json | 2404 | 3.74 | 0.21 | 0.11–7.82 | 0.2 | 23.3 | 46.2 | 4.3 % | 0.79 % | 1.97 | 0.31 |
| brachialis | shared (this build) | 23404 | 1.96 | 0.25 | 0.31–4.44 | 5.3 | 27.1 | 41.3 | 1.4 % | 0.00 % | 1.61 | 0.35 |
| brachialis | atlas FJ1486 | 1746 | 7.13 | 1.11 | 0.03–105.84 | 0.2 | 2.7 | 15.0 | 73.9 % | 17.24 % | 51.74 | 1.93 |
| brachialis | tissue.json | 3060 | 4.51 | 0.25 | 0.22–11.10 | 0.9 | 26.8 | 46.2 | 2.8 % | 0.33 % | 1.58 | 0.37 |
| brachioradialis | shared (this build) | 13244 | 1.95 | 0.27 | 0.31–4.15 | 5.8 | 26.2 | 41.7 | 1.7 % | 0.00 % | 1.68 | 0.39 |
| brachioradialis | atlas FJ1487 | 4874 | 5.18 | 0.89 | 0.00–34.06 | 0.4 | 2.3 | 12.6 | 80.8 % | 23.64 % | 76.16 | 1.33 |
| brachioradialis | tissue.json | 2714 | 3.75 | 0.19 | 0.03–6.63 | 1.1 | 31.3 | 46.1 | 2.5 % | 0.26 % | 1.45 | 0.26 |
| pronator_teres | shared (this build) | 7276 | 1.94 | 0.26 | 0.31–4.03 | 5.8 | 27.0 | 41.7 | 1.7 % | 0.00 % | 1.67 | 0.38 |
| pronator_teres | atlas FJ1474 | 1846 | 3.85 | 1.08 | 0.00–34.35 | 0.0 | 2.7 | 15.4 | 73.1 % | 16.41 % | 49.31 | 1.74 |
| pronator_teres | tissue.json | 1712 | 3.48 | 0.28 | 0.13–7.12 | 1.1 | 15.1 | 42.5 | 6.9 % | 0.82 % | 3.41 | 0.40 |
| extensor_carpi_radialis_longus | shared (this build) | 8808 | 1.99 | 0.26 | 0.43–4.09 | 8.7 | 26.9 | 41.4 | 1.4 % | 0.00 % | 1.64 | 0.37 |
| extensor_carpi_radialis_longus | atlas FJ1490 | 2474 | 5.00 | 0.96 | 0.01–32.76 | 0.4 | 2.5 | 12.9 | 80.7 % | 23.48 % | 74.97 | 1.40 |
| extensor_carpi_radialis_longus | tissue.json | 2500 | 3.16 | 0.19 | 0.24–4.96 | 3.2 | 29.8 | 49.2 | 2.7 % | 0.28 % | 1.49 | 0.29 |
| triceps_long | shared (this build) | 15008 | 1.96 | 0.27 | 0.31–4.02 | 5.4 | 24.9 | 41.5 | 2.1 % | 0.00 % | 1.68 | 0.39 |
| triceps_long | atlas FJ1479 | 1588 | 8.39 | 1.05 | 0.02–66.16 | 0.5 | 2.4 | 14.0 | 76.2 % | 23.68 % | 64.70 | 1.57 |
| triceps_long | tissue.json | 3120 | 4.04 | 0.14 | 0.41–7.73 | 2.2 | 40.1 | 51.0 | 1.2 % | 0.10 % | 1.17 | 0.21 |
| triceps_lateral | shared (this build) | 14724 | 1.95 | 0.26 | 0.31–4.04 | 5.6 | 27.1 | 41.6 | 1.4 % | 0.00 % | 1.61 | 0.37 |
| triceps_lateral | atlas FJ1477 | 2606 | 5.94 | 0.97 | 0.03–59.06 | 0.8 | 3.2 | 16.6 | 69.1 % | 13.66 % | 46.07 | 1.91 |
| triceps_lateral | tissue.json | 3046 | 4.01 | 0.16 | 0.35–7.44 | 0.0 | 34.8 | 49.9 | 1.8 % | 0.30 % | 1.31 | 0.24 |
| triceps_medial | shared (this build) | 11520 | 2.01 | 0.26 | 0.31–4.12 | 5.4 | 26.7 | 41.2 | 1.8 % | 0.00 % | 1.64 | 0.35 |
| triceps_medial | atlas FJ1480 | 832 | 8.08 | 1.21 | 0.05–92.62 | 0.9 | 3.2 | 17.8 | 65.6 % | 11.18 % | 39.75 | 2.01 |
| triceps_medial | tissue.json | 2378 | 4.00 | 0.15 | 0.30–7.11 | 3.5 | 34.1 | 50.1 | 1.3 % | 0.08 % | 1.35 | 0.23 |
| humerus | shared (this build) | 21000 | 1.95 | 0.25 | 0.31–4.47 | 5.7 | 27.5 | 41.6 | 1.5 % | 0.00 % | 1.62 | 0.35 |
| humerus | atlas FJ3368 | 3784 | 4.18 | 1.21 | 0.22–64.21 | 1.4 | 9.1 | 32.0 | 20.8 % | 1.16 % | 6.58 | 1.91 |
| humerus | tissue.json | 3784 | 4.33 | 1.19 | 0.22–64.21 | 1.4 | 9.1 | 32.0 | 20.8 % | 1.16 % | 6.58 | 1.91 |
| ulna | shared (this build) | 9136 | 1.96 | 0.26 | 0.31–4.06 | 5.9 | 27.1 | 41.5 | 1.3 % | 0.00 % | 1.66 | 0.37 |
| ulna | atlas FJ3391 | 834 | 6.88 | 1.18 | 0.61–70.40 | 0.8 | 5.9 | 26.7 | 37.1 % | 3.24 % | 11.62 | 1.57 |
| ulna | tissue.json | 834 | 6.79 | 1.16 | 0.61–68.59 | 0.9 | 6.1 | 26.7 | 37.5 % | 3.12 % | 11.28 | 1.54 |
| radius | shared (this build) | 8796 | 1.96 | 0.25 | 0.31–4.09 | 5.7 | 27.4 | 41.7 | 1.6 % | 0.00 % | 1.69 | 0.36 |
| radius | atlas FJ3349 | 672 | 7.83 | 1.24 | 0.66–73.95 | 1.4 | 5.2 | 27.2 | 33.3 % | 4.46 % | 14.82 | 1.78 |
| radius | tissue.json | 672 | 7.61 | 1.24 | 0.66–73.95 | 1.4 | 5.2 | 27.2 | 33.3 % | 4.46 % | 14.82 | 1.78 |

### Interfaces of the builder's bodies

Each interface is one set of triangles (area in cm²).

| body | neighbours (area) |
|---|---|
| biceps_long | brachialis 58.6; subcutaneous_fat 33.5; deep_fascia 28.2; biceps_short 24.4; axillary_fat 12.7; humerus 7.5; intermuscular_filler 5.4; elbow_fat 3.0; pectoralis_major_sternocostal 2.8; pectoralis_major_clavicular 2.3; pronator_teres_ulnar 2.3; deltoid_clavicular 2.1; pronator_teres 1.5; elbow_fat_pads 1.1; radius 1.1; neurovascular_bundles 1.0; capsule_anterior 0.9; pectoralis_major_abdominal 0.3; supraspinatus 0.1; scapula 0.1; deltoid_acromial 0.0 |
| biceps_short | subcutaneous_fat 42.3; deep_fascia 28.9; biceps_long 24.4; brachialis 23.4; intermuscular_filler 15.6; axillary_fat 12.5; neurovascular_bundles 3.8; coracobrachialis 3.1; vein_channel 3.0; pectoralis_major_abdominal 2.6; deltoid_clavicular 1.7; humerus 1.3; pectoralis_major_sternocostal 1.2; subscapularis 0.6; scapula 0.1; elbow_fat 0.0; pectoralis_major_clavicular 0.0 |
| brachialis | biceps_long 58.6; humerus 52.6; intermuscular_filler 45.8; subcutaneous_fat 36.2; deep_fascia 26.4; brachioradialis 25.1; biceps_short 23.4; elbow_fat 17.7; neurovascular_bundles 14.6; vein_channel 12.4; capsule_anterior 11.6; triceps_medial 6.1; ulna 4.5; pronator_teres 3.5; triceps_lateral 3.1; elbow_fat_pads 2.8; pronator_teres_ulnar 2.1; cartilage_capitellum 2.1; supinator 1.6; radius 1.3; flexor_digitorum_profundus 1.3; cartilage_trochlea 1.0; deltoid_clavicular 0.9; lcl_lateral_ulnar 0.7; annular 0.6; cartilage_dish 0.6; flexor_digitorum_superficialis_humeroulnar 0.4; coracobrachialis 0.3; deltoid_spinal 0.2; extensor_carpi_radialis_longus 0.1; lcl_radial 0.0 |
| brachioradialis | subcutaneous_fat 59.3; deep_fascia 41.2; brachialis 25.1; pronator_teres 21.1; extensor_carpi_radialis_longus 18.7; intermuscular_filler 11.3; elbow_fat 5.5; radius 4.3; flexor_pollicis_longus 4.1; triceps_lateral 2.7; humerus 2.3; supinator 2.1; neurovascular_bundles 0.9; cartilage_capitellum 0.7; flexor_digitorum_superficialis_radial 0.7; vein_channel 0.4; pronator_quadratus 0.3; outside 0.1; skin 0.0; cartilage_dish 0.0; lcl_radial 0.0; annular 0.0 |
| pronator_teres | brachioradialis 21.1; pronator_teres_ulnar 13.2; subcutaneous_fat 12.9; deep_fascia 9.6; neurovascular_bundles 8.0; flexor_carpi_radialis 6.0; supinator 5.7; elbow_fat 5.0; vein_channel 3.7; brachialis 3.5; intermuscular_filler 3.4; extensor_carpi_radialis_longus 3.2; capsule_anterior 3.1; humerus 2.8; flexor_digitorum_superficialis_radial 2.7; radius 1.7; biceps_long 1.5; extensor_carpi_radialis_brevis 1.1; elbow_fat_pads 1.1; flexor_pollicis_longus 0.4; cartilage_trochlea 0.3; flexor_digitorum_superficialis_humeroulnar 0.2 |
| extensor_carpi_radialis_longus | subcutaneous_fat 33.4; extensor_carpi_radialis_brevis 24.8; deep_fascia 23.1; brachioradialis 18.7; elbow_fat 6.3; supinator 6.1; radius 4.4; intermuscular_filler 3.9; pronator_teres 3.2; humerus 3.0; neurovascular_bundles 2.1; flexor_pollicis_longus 2.0; extensor_digitorum 1.9; abductor_pollicis_brevis 1.4; extensor_pollicis_brevis 1.1; abductor_pollicis_longus 0.8; vein_channel 0.6; second_metacarpal 0.6; extensor_pollicis_longus 0.4; trapezoid 0.4; anconeus 0.3; trapezium 0.2; extensor_digiti_minimi 0.2; outside 0.1; brachialis 0.1; triceps_lateral 0.1; cartilage_dish 0.1; flexor_pollicis_brevis_deep 0.1 |
| triceps_long | subcutaneous_fat 71.8; deep_fascia 47.5; intermuscular_filler 41.1; triceps_lateral 33.2; triceps_medial 18.4; axillary_fat 7.9; teres_major 4.8; scapula 2.3; capsule_posterior 2.1; teres_minor 1.1; triceps_tendon 0.1; elbow_fat 0.0 |
| triceps_lateral | subcutaneous_fat 54.3; intermuscular_filler 41.0; deep_fascia 36.6; triceps_long 33.2; humerus 23.9; deltoid_spinal 17.3; triceps_medial 6.6; axillary_fat 3.5; brachialis 3.1; brachioradialis 2.7; capsule_posterior 1.2; elbow_fat_pads 0.4; neurovascular_bundles 0.1; extensor_carpi_radialis_longus 0.1; triceps_tendon 0.0; elbow_fat 0.0 |
| triceps_medial | intermuscular_filler 46.3; humerus 35.0; subcutaneous_fat 22.9; triceps_long 18.4; deep_fascia 15.8; neurovascular_bundles 6.9; triceps_lateral 6.6; brachialis 6.1; elbow_fat 5.8; ulna 5.3; triceps_tendon 4.0; coracobrachialis 3.4; elbow_fat_pads 3.1; capsule_posterior 2.6; anconeus 1.3; flexor_carpi_ulnaris_ulnar 0.5; cartilage_notch 0.3; cartilage_trochlea 0.2; mcl_posterior_bundle 0.1 |
| humerus | brachialis 52.6; axillary_fat 45.5; triceps_medial 35.0; intermuscular_filler 24.7; triceps_lateral 23.9; elbow_fat 15.5; supraspinatus 9.6; subcutaneous_fat 9.2; biceps_long 7.5; cartilage_trochlea 6.9; subscapularis 6.8; infraspinatus 6.7; deep_fascia 6.7; cartilage_capitellum 5.8; deltoid_acromial 5.6; deltoid_spinal 5.3; elbow_fat_pads 5.2; teres_minor 4.9; pectoralis_major_clavicular 3.4; coracobrachialis 3.2; extensor_carpi_radialis_longus 3.0; pronator_teres 2.8; brachioradialis 2.3; pectoralis_major_abdominal 2.2; scapula 2.2; teres_major 2.1; pectoralis_major_sternocostal 1.8; capsule_anterior 1.8; ulna 1.5; cartilage_notch 1.4; capsule_posterior 1.3; extensor_carpi_radialis_brevis 1.3; biceps_short 1.3; flexor_digitorum_superficialis_humeroulnar 1.3; deltoid_clavicular 1.2; supinator 1.2; flexor_carpi_ulnaris_humeral 0.8; neurovascular_bundles 0.7; flexor_carpi_radialis 0.5; lcl_radial 0.4; extensor_carpi_ulnaris_humeral 0.4; extensor_digitorum 0.4; anconeus 0.4; cartilage_dish 0.3; palmaris_longus 0.3; mcl_anterior_bundle 0.3; extensor_digiti_minimi 0.2; mcl_posterior_bundle 0.1 |
| ulna | flexor_digitorum_profundus 24.9; flexor_carpi_ulnaris_ulnar 11.5; anconeus 9.8; intermuscular_filler 9.8; elbow_fat 8.9; extensor_carpi_ulnaris_ulnar 8.7; supinator 6.5; extensor_pollicis_longus 5.7; pronator_quadratus 5.5; triceps_medial 5.3; abductor_pollicis_longus 5.0; interosseous_membrane 4.5; brachialis 4.5; extensor_indicis 3.7; subcutaneous_fat 3.1; deep_fascia 2.9; triceps_tendon 2.8; extensor_carpi_ulnaris_humeral 2.8; flexor_carpi_ulnaris_humeral 2.4; cartilage_trochlea 2.3; elbow_fat_pads 1.8; humerus 1.5; extensor_digiti_minimi 1.1; cartilage_notch 1.0; extensor_digitorum 1.0; mcl_anterior_bundle 0.9; neurovascular_bundles 0.7; lcl_lateral_ulnar 0.5; capsule_anterior 0.4; pronator_teres_ulnar 0.3; flexor_digitorum_superficialis_humeroulnar 0.2; radius 0.2; abductor_pollicis_brevis 0.1 |
| radius | supinator 23.1; flexor_pollicis_longus 15.2; intermuscular_filler 12.2; pronator_quadratus 10.1; abductor_pollicis_longus 9.1; elbow_fat 8.2; extensor_carpi_radialis_brevis 7.0; flexor_digitorum_profundus 5.0; extensor_pollicis_brevis 4.8; extensor_carpi_radialis_longus 4.4; flexor_digitorum_superficialis_radial 4.3; brachioradialis 4.3; pronator_teres_ulnar 4.2; neurovascular_bundles 3.5; interosseous_membrane 3.0; extensor_digitorum 2.1; pronator_teres 1.7; extensor_indicis 1.5; subcutaneous_fat 1.4; annular 1.4; brachialis 1.3; extensor_digiti_minimi 1.2; abductor_pollicis_brevis 1.1; biceps_long 1.1; extensor_pollicis_longus 1.0; scaphoid 0.6; lcl_lateral_ulnar 0.6; deep_fascia 0.6; vein_channel 0.2; ulna 0.2; capsule_anterior 0.0; flexor_carpi_radialis 0.0 |

## The owner's choices compared

The same rules with the other choices (`--filler`, `--build`). Volumes of the builder's muscles and of the filler in cm³; at mid-humerus (z 1183) the space inside the fascia, its muscle and filler, and the whole section, cm²; the largest sections, cm².

| quantity | filler anatomy, build atlas | filler anatomy, build composite | filler atlas, build atlas | filler atlas, build composite |
|---|---|---|---|---|
| biceps_long (cm³) | 65.3 | 50.0 | 94.2 | 45.6 |
| biceps_short (cm³) | 60.3 | 37.4 | 71.0 | 35.8 |
| brachialis (cm³) | 127.1 | 94.0 | 72.7 | 83.2 |
| brachioradialis (cm³) | 57.9 | 55.8 | 78.8 | 67.2 |
| pronator_teres (cm³) | 25.8 | 24.8 | 11.0 | 11.0 |
| extensor_carpi_radialis_longus (cm³) | 31.7 | 32.4 | 25.3 | 25.3 |
| triceps_long (cm³) | 128.5 | 128.5 | 128.5 | 128.5 |
| triceps_lateral (cm³) | 125.0 | 125.0 | 125.0 | 125.0 |
| triceps_medial (cm³) | 62.4 | 62.4 | 62.4 | 62.4 |
| axillary_fat (cm³) | 130.5 | 124.8 | 130.5 | 124.8 |
| elbow_fat_pads (cm³) | 3.5 | 3.6 | 3.5 | 3.6 |
| elbow_fat (cm³) | 20.9 | 21.8 | 20.9 | 21.8 |
| neurovascular_bundles (cm³) | 17.3 | 18.1 | 17.3 | 18.1 |
| vein_channel (cm³) | 7.9 | 7.8 | 7.8 | 7.8 |
| intermuscular_filler (cm³) | 90.3 | 94.4 | 213.0 | 231.0 |
| deep_fascia (cm³) | 230.7 | 231.6 | 230.7 | 231.6 |
| subcutaneous_fat (cm³) | 1399.4 | 1401.6 | 1399.4 | 1401.6 |
| skin (cm³) | 414.7 | 412.8 | 414.7 | 412.8 |
| inside the fascia at z 1183 (cm²) | 62.4 | 56.8 | 62.4 | 56.8 |
| muscle at z 1183 (cm²) | 56.2 | 49.7 | 56.2 | 49.7 |
| filler at z 1183 (cm²) | 3.0 | 3.9 | 3.0 | 3.9 |
| whole section at z 1183 (cm²) | 114.5 | 108.1 | 114.5 | 108.1 |
| largest section, biceps_long + biceps_short (measured 7.2) | 10.48 at 0.50 | 7.54 at 0.50 | 14.37 at 0.50 | 7.23 at 0.48 |
| largest section, brachialis (measured 8.3) | 9.14 at 0.58 | 9.16 at 0.62 | 6.85 at 0.58 | 7.84 at 0.59 |
| largest section, brachioradialis (measured 5.6) | 5.52 at 0.40 | 4.51 at 0.40 | 6.60 at 0.40 | 5.62 at 0.39 |
