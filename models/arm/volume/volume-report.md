# Labelled volume of the arm: build report

Written by `cargo run --release -p arm_volume` from `models/arm/volume/volume-rules.toml`. Do not edit.

Choices: filler `anatomy`, build `atlas`. Voxels 1 mm (196 × 164 × 582 = 18707808 voxels, origin (-306.0, -158.0, 764.0) mm in the atlas frame); surfaces on 2 mm cells.

**Licence.** The bone and muscle surfaces are remeshed from BodyParts3D, © The Database Center for Life Science licensed under CC Attribution 4.0 International (release 4.0; models/atlas/bodyparts3d/LICENSE-AND-ATTRIBUTION.md), and stay under CC BY 4.0. Changes: voxelised, overlaps resolved, gaps filled by the rules of models/arm/volume/volume-rules.toml, and re-surfaced by crates/arm_volume. The layers and fillers are placed from published measurements (each label's source).

Arm levels (atlas z): shoulder 1314.7 mm (level 0), elbow 1051.8 mm (level 1), wrist 805.7 mm (level 2).

## Labels

Each voxel carries one label. Volumes in cm³: the atlas surface's own; the voxels the body claims; after the overlaps are resolved; after keeping its largest piece (and the composite scaling, when chosen); at the end (after growing into the gaps); and enclosed by its final shared surface.

| # | label | kind | tissue | placed by | source | atlas | claimed | after overlaps | after pieces | final | surface | closed |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | scapula | bone | scapula | atlas surface FJ3384 | `bodyparts3d-licence` | 73.15 | 46.11 | 45.45 | 45.45 | 45.45 | 50.17 | yes |
| 2 | clavicle | bone | clavicle | atlas surface FJ3362 | `bodyparts3d-licence` | 27.25 | 1.51 | 1.51 | 1.51 | 1.51 | 1.41 | yes |
| 3 | humerus | bone | humerus | atlas surface FJ3368 | `bodyparts3d-licence` | 155.62 | 155.66 | 153.49 | 153.48 | 153.48 | 158.37 | yes |
| 4 | ulna | bone | ulna | atlas surface FJ3391 | `bodyparts3d-licence` | 38.25 | 38.26 | 37.41 | 37.41 | 37.41 | 39.47 | yes |
| 5 | radius | bone | radius | atlas surface FJ3349 | `bodyparts3d-licence` | 39.39 | 39.39 | 38.93 | 38.93 | 38.93 | 40.05 | yes |
| 6 | scaphoid | bone | scaphoid | atlas surface FJ3383 | `bodyparts3d-licence` | 1.65 | 1.64 | 1.63 | 1.63 | 1.63 | 1.87 | yes |
| 7 | lunate | bone | lunate | atlas surface FJ3374 | `bodyparts3d-licence` | 1.24 | 1.25 | 1.25 | 1.25 | 1.25 | 1.47 | yes |
| 8 | triquetral | bone | triquetral | atlas surface FJ3390 | `bodyparts3d-licence` | 0.97 | 0.97 | 0.96 | 0.96 | 0.96 | 1.09 | yes |
| 9 | pisiform | bone | pisiform | atlas surface FJ3382 | `bodyparts3d-licence` | 0.46 | 0.46 | 0.45 | 0.45 | 0.45 | 0.51 | yes |
| 10 | trapezium | bone | trapezium | atlas surface FJ3388 | `bodyparts3d-licence` | 1.52 | 1.53 | 1.52 | 1.52 | 1.52 | 1.74 | yes |
| 11 | trapezoid | bone | trapezoid | atlas surface FJ3389 | `bodyparts3d-licence` | 0.79 | 0.79 | 0.79 | 0.79 | 0.79 | 0.81 | yes |
| 12 | capitate | bone | capitate | atlas surface FJ3361 | `bodyparts3d-licence` | 2.38 | 2.38 | 2.37 | 2.37 | 2.37 | 2.56 | yes |
| 13 | hamate | bone | hamate | atlas surface FJ3367 | `bodyparts3d-licence` | 1.86 | 1.86 | 1.83 | 1.83 | 1.83 | 2.03 | yes |
| 14 | first_metacarpal | bone | first metacarpal | atlas surface FJ3350 | `bodyparts3d-licence` | 4.17 | 3.85 | 3.83 | 3.83 | 3.83 | 4.18 | yes |
| 15 | second_metacarpal | bone | second metacarpal | atlas surface FJ3352 | `bodyparts3d-licence` | 5.94 | 2.31 | 2.29 | 2.29 | 2.29 | 2.50 | yes |
| 16 | third_metacarpal | bone | third metacarpal | atlas surface FJ3354 | `bodyparts3d-licence` | 5.62 | 1.88 | 1.86 | 1.86 | 1.86 | 1.97 | yes |
| 17 | fourth_metacarpal | bone | fourth metacarpal | atlas surface FJ3356 | `bodyparts3d-licence` | 3.58 | 1.21 | 1.21 | 1.21 | 1.21 | 1.23 | yes |
| 18 | fifth_metacarpal | bone | fifth metacarpal | atlas surface FJ3358 | `bodyparts3d-licence` | 3.41 | 1.31 | 1.21 | 1.21 | 1.21 | 1.47 | yes |
| 19 | cartilage_trochlea | cartilage | articular cartilage of the trochlea | the hexahedra of `cartilage_trochlea` in models/arm/cartilage.json | `built (models/arm/cartilage-build-report.md)` | — | 1.07 | 0.83 | 0.83 | 0.83 | 0.90 | yes |
| 20 | cartilage_capitellum | cartilage | articular cartilage of the capitellum | the hexahedra of `cartilage_capitellum` in models/arm/cartilage.json | `built (models/arm/cartilage-build-report.md)` | — | 0.96 | 0.70 | 0.70 | 0.70 | 1.26 | yes |
| 21 | cartilage_notch | cartilage | articular cartilage of the trochlear notch | the hexahedra of `cartilage_notch` in models/arm/cartilage.json | `built (models/arm/cartilage-build-report.md)` | — | 0.68 | 0.60 | 0.60 | 0.60 | 0.34 | yes |
| 22 | cartilage_dish | cartilage | articular cartilage of the radial head's dish | the hexahedra of `cartilage_dish` in models/arm/cartilage.json | `built (models/arm/cartilage-build-report.md)` | — | 0.44 | 0.36 | 0.36 | 0.36 | 0.31 | yes |
| 23 | annular | ligament | annular ligament | the hexahedra of `annular` in models/arm/ligaments.json | `built (models/arm/ligament-build-report.md)` | — | 0.51 | 0.37 | 0.37 | 0.37 | 0.18 | yes |
| 24 | mcl_anterior_bundle | ligament | medial collateral ligament, anterior bundle | the hexahedra of `mcl_anterior_bundle` in models/arm/ligaments.json | `built (models/arm/ligament-build-report.md)` | — | 0.58 | 0.42 | 0.42 | 0.42 | 0.45 | yes |
| 25 | mcl_posterior_bundle | ligament | medial collateral ligament, posterior bundle | the hexahedra of `mcl_posterior_bundle` in models/arm/ligaments.json | `built (models/arm/ligament-build-report.md)` | — | 0.09 | 0.07 | 0.07 | 0.07 | 0.04 | yes |
| 26 | lcl_radial | ligament | radial collateral ligament | the hexahedra of `lcl_radial` in models/arm/ligaments.json | `built (models/arm/ligament-build-report.md)` | — | 0.20 | 0.16 | 0.16 | 0.16 | 0.11 | yes |
| 27 | lcl_lateral_ulnar | ligament | lateral ulnar collateral ligament | the hexahedra of `lcl_lateral_ulnar` in models/arm/ligaments.json | `built (models/arm/ligament-build-report.md)` | — | 0.42 | 0.28 | 0.28 | 0.28 | 0.27 | yes |
| 28 | capsule_anterior | ligament | elbow joint capsule, anterior | the hexahedra of `capsule_anterior` in models/arm/ligaments.json | `built (models/arm/ligament-build-report.md)` | — | 1.84 | 1.41 | 1.41 | 1.41 | 1.81 | yes |
| 29 | capsule_posterior | ligament | elbow joint capsule, posterior | the hexahedra of `capsule_posterior` in models/arm/ligaments.json | `built (models/arm/ligament-build-report.md)` | — | 3.21 | 2.93 | 2.93 | 2.93 | 3.41 | yes |
| 30 | interosseous_membrane | ligament | interosseous membrane of the forearm | atlas surface FJ1476 | `bodyparts3d-licence` | 4.02 | 4.03 | 3.94 | 3.94 | 3.94 | 4.18 | yes |
| 31 | biceps_long | muscle | biceps brachii, long head | atlas surface FJ1478 | `bodyparts3d-licence` | 95.46 | 95.45 | 94.18 | 94.18 | 95.57 | 98.79 | yes |
| 32 | biceps_short | muscle | biceps brachii, short head | atlas surface FJ1512 | `bodyparts3d-licence` | 74.01 | 74.02 | 73.41 | 73.40 | 74.24 | 77.09 | yes |
| 33 | brachialis | muscle | brachialis | atlas surface FJ1486 | `bodyparts3d-licence` | 76.71 | 76.76 | 74.26 | 74.26 | 75.84 | 78.09 | yes |
| 34 | brachioradialis | muscle | brachioradialis | atlas surface FJ1487 | `bodyparts3d-licence` | 79.10 | 79.17 | 79.03 | 79.03 | 83.59 | 86.79 | yes |
| 35 | pronator_teres | muscle | pronator teres, humeral head | atlas surface FJ1474 | `bodyparts3d-licence` | 12.14 | 12.10 | 11.92 | 11.91 | 14.80 | 15.54 | yes |
| 36 | extensor_carpi_radialis_longus | muscle | extensor carpi radialis longus | atlas surface FJ1490 | `bodyparts3d-licence` | 25.28 | 25.32 | 25.31 | 25.30 | 28.42 | 29.87 | yes |
| 37 | triceps_long | muscle | triceps brachii, long head | atlas surface FJ1479 | `bodyparts3d-licence` | 133.25 | 133.27 | 131.33 | 131.32 | 132.27 | 137.26 | yes |
| 38 | triceps_lateral | muscle | triceps brachii, lateral head | atlas surface FJ1477 | `bodyparts3d-licence` | 129.89 | 129.84 | 125.90 | 125.89 | 127.28 | 131.57 | yes |
| 39 | triceps_medial | muscle | triceps brachii, medial head | atlas surface FJ1480 | `bodyparts3d-licence` | 64.15 | 64.10 | 61.31 | 61.05 | 62.42 | 64.83 | yes |
| 40 | deltoid_acromial | muscle | deltoid, acromial part | atlas surface FJ1467 | `bodyparts3d-licence` | 93.17 | 92.13 | 91.91 | 91.89 | 92.75 | 97.73 | yes |
| 41 | deltoid_clavicular | muscle | deltoid, clavicular part | atlas surface FJ1468 | `bodyparts3d-licence` | 54.99 | 52.39 | 51.57 | 51.57 | 52.17 | 55.36 | yes |
| 42 | deltoid_spinal | muscle | deltoid, spinal part | atlas surface FJ1513 | `bodyparts3d-licence` | 170.27 | 168.59 | 165.97 | 165.97 | 167.00 | 173.27 | yes |
| 43 | coracobrachialis | muscle | coracobrachialis | atlas surface FJ1488 | `bodyparts3d-licence` | 21.05 | 21.07 | 20.88 | 20.88 | 21.57 | 23.25 | yes |
| 44 | anconeus | muscle | anconeus | atlas surface FJ1485 | `bodyparts3d-licence` | 7.46 | 7.48 | 7.46 | 7.45 | 8.67 | 9.39 | yes |
| 45 | pronator_teres_ulnar | muscle | pronator teres, ulnar head | atlas surface FJ1516 | `bodyparts3d-licence` | 4.94 | 4.96 | 4.84 | 4.84 | 7.00 | 7.06 | yes |
| 46 | supinator | muscle | supinator | atlas surface FJ1505 | `bodyparts3d-licence` | 11.30 | 11.30 | 11.27 | 11.26 | 16.36 | 16.76 | yes |
| 47 | extensor_carpi_radialis_brevis | muscle | extensor carpi radialis brevis | atlas surface FJ1489 | `bodyparts3d-licence` | 19.77 | 19.80 | 19.75 | 19.73 | 24.16 | 24.85 | yes |
| 48 | extensor_digitorum | muscle | extensor digitorum | atlas surface FJ1492 | `bodyparts3d-licence` | 29.12 | 26.85 | 26.81 | 26.81 | 31.25 | 33.83 | yes |
| 49 | extensor_digiti_minimi | muscle | extensor digiti minimi | atlas surface FJ1491 | `bodyparts3d-licence` | 6.71 | 6.47 | 6.47 | 6.47 | 9.26 | 9.70 | yes |
| 50 | extensor_carpi_ulnaris_humeral | muscle | extensor carpi ulnaris, humeral head | atlas surface FJ1472 | `bodyparts3d-licence` | 10.28 | 10.25 | 10.21 | 10.20 | 12.58 | 13.71 | yes |
| 51 | extensor_carpi_ulnaris_ulnar | muscle | extensor carpi ulnaris, ulnar head | atlas surface FJ1517 | `bodyparts3d-licence` | 6.33 | 6.36 | 6.22 | 6.21 | 7.49 | 7.25 | yes |
| 52 | abductor_pollicis_longus | muscle | abductor pollicis longus | atlas surface FJ1484 | `bodyparts3d-licence` | 15.94 | 15.96 | 15.71 | 15.71 | 18.64 | 19.37 | yes |
| 53 | extensor_pollicis_longus | muscle | extensor pollicis longus | atlas surface FJ1495 | `bodyparts3d-licence` | 4.99 | 4.81 | 4.67 | 4.39 | 5.99 | 6.07 | yes |
| 54 | extensor_pollicis_brevis | muscle | extensor pollicis brevis | atlas surface FJ1494 | `bodyparts3d-licence` | 3.67 | 3.57 | 3.56 | 3.56 | 5.27 | 5.64 | yes |
| 55 | extensor_indicis | muscle | extensor indicis | atlas surface FJ1493 | `bodyparts3d-licence` | 3.02 | 2.59 | 2.50 | 2.49 | 5.03 | 5.00 | yes |
| 56 | flexor_carpi_radialis | muscle | flexor carpi radialis | atlas surface FJ1496 | `bodyparts3d-licence` | 21.96 | 21.93 | 21.91 | 21.88 | 25.17 | 26.06 | yes |
| 57 | palmaris_longus | muscle | palmaris longus | atlas surface FJ1502 | `bodyparts3d-licence` | 15.74 | 13.61 | 13.42 | 13.41 | 16.76 | 17.78 | yes |
| 58 | flexor_carpi_ulnaris_humeral | muscle | flexor carpi ulnaris, humeral head | atlas surface FJ1473 | `bodyparts3d-licence` | 26.05 | 26.09 | 26.02 | 25.83 | 30.03 | 32.34 | yes |
| 59 | flexor_carpi_ulnaris_ulnar | muscle | flexor carpi ulnaris, ulnar head | atlas surface FJ1518 | `bodyparts3d-licence` | 20.32 | 20.30 | 18.94 | 18.93 | 22.85 | 24.35 | yes |
| 60 | flexor_digitorum_superficialis_humeroulnar | muscle | flexor digitorum superficialis, humero-ulnar head | atlas surface FJ1475 | `bodyparts3d-licence` | 47.67 | 46.07 | 45.71 | 45.70 | 56.58 | 58.21 | yes |
| 61 | flexor_digitorum_superficialis_radial | muscle | flexor digitorum superficialis, radial head | atlas surface FJ1499 | `bodyparts3d-licence` | 16.77 | 16.75 | 15.86 | 15.85 | 18.56 | 19.48 | yes |
| 62 | flexor_digitorum_profundus | muscle | flexor digitorum profundus | atlas surface FJ1497 | `bodyparts3d-licence` | 53.97 | 51.92 | 50.27 | 50.23 | 59.98 | 60.51 | yes |
| 63 | flexor_pollicis_longus | muscle | flexor pollicis longus | atlas surface FJ1498 | `bodyparts3d-licence` | 5.45 | 5.31 | 5.30 | 5.24 | 7.96 | 8.19 | yes |
| 64 | pronator_quadratus | muscle | pronator quadratus | atlas surface FJ1503 | `bodyparts3d-licence` | 6.55 | 6.56 | 6.50 | 6.49 | 8.71 | 9.16 | yes |
| 65 | subscapularis | muscle | subscapularis | atlas surface FJ1504 | `bodyparts3d-licence` | 46.49 | 18.08 | 18.05 | 18.05 | 18.25 | 19.66 | yes |
| 66 | supraspinatus | muscle | supraspinatus | atlas surface FJ1506 | `bodyparts3d-licence` | 33.65 | 20.32 | 19.74 | 19.74 | 19.74 | 20.24 | yes |
| 67 | infraspinatus | muscle | infraspinatus | atlas surface FJ1500 | `bodyparts3d-licence` | 106.28 | 52.88 | 51.47 | 51.38 | 51.59 | 52.47 | yes |
| 68 | teres_minor | muscle | teres minor | atlas surface FJ1508 | `bodyparts3d-licence` | 32.78 | 32.67 | 31.06 | 31.06 | 31.42 | 32.44 | yes |
| 69 | teres_major | muscle | teres major | atlas surface FJ1507 | `bodyparts3d-licence` | 37.44 | 33.14 | 32.40 | 32.40 | 33.52 | 36.86 | yes |
| 70 | pectoralis_major_clavicular | muscle | pectoralis major, clavicular part | atlas surface FJ1447 | `bodyparts3d-licence` | 47.23 | 26.60 | 26.52 | 26.52 | 26.78 | 28.97 | yes |
| 71 | pectoralis_major_sternocostal | muscle | pectoralis major, sternocostal part | atlas surface FJ1464 | `bodyparts3d-licence` | 397.11 | 56.57 | 56.25 | 56.25 | 56.93 | 60.38 | yes |
| 72 | pectoralis_major_abdominal | muscle | pectoralis major, abdominal part | atlas surface FJ1446 | `bodyparts3d-licence` | 25.10 | 7.74 | 7.13 | 7.13 | 7.48 | 8.19 | yes |
| 73 | abductor_pollicis_brevis | muscle | abductor pollicis brevis | atlas surface FJ1483 | `bodyparts3d-licence` | 1.82 | 1.83 | 1.78 | 1.78 | 2.26 | 2.44 | yes |
| 74 | flexor_pollicis_brevis_superficial | muscle | flexor pollicis brevis, superficial head | atlas surface FJ1514 | `bodyparts3d-licence` | 0.96 | 0.96 | 0.95 | 0.94 | 1.14 | 1.24 | yes |
| 75 | flexor_pollicis_brevis_deep | muscle | flexor pollicis brevis, deep head | atlas surface FJ1469 | `bodyparts3d-licence` | 0.85 | 0.84 | 0.79 | 0.79 | 1.66 | 1.63 | yes |
| 76 | opponens_pollicis | muscle | opponens pollicis | atlas surface FJ1501 | `bodyparts3d-licence` | 2.02 | 2.02 | 1.79 | 1.79 | 3.11 | 3.16 | yes |
| 77 | adductor_pollicis_oblique | muscle | adductor pollicis, oblique head | atlas surface FJ1481 | `bodyparts3d-licence` | 1.19 | 1.18 | 1.16 | 1.16 | 2.32 | 2.32 | yes |
| 78 | adductor_pollicis_transverse | muscle | adductor pollicis, transverse head | atlas surface FJ1515 | `bodyparts3d-licence` | 3.04 | 1.05 | 1.04 | 1.04 | 2.31 | 2.37 | yes |
| 79 | abductor_digiti_minimi | muscle | abductor digiti minimi | atlas surface FJ1466 | `bodyparts3d-licence` | 1.78 | 0.79 | 0.79 | 0.79 | 1.35 | 1.68 | yes |
| 80 | flexor_digiti_minimi_brevis | muscle | flexor digiti minimi brevis | atlas surface FJ1470 | `bodyparts3d-licence` | 0.65 | 0.24 | 0.23 | 0.21 | 0.44 | 0.46 | yes |
| 81 | opponens_digiti_minimi | muscle | opponens digiti minimi | atlas surface FJ1482 | `bodyparts3d-licence` | 0.98 | 0.60 | 0.56 | 0.56 | 1.40 | 1.43 | yes |
| 82 | lumbricals | muscle | lumbricals | atlas surface FJ1510 | `bodyparts3d-licence` | 2.31 | 0.08 | 0.07 | 0.02 | 0.11 | 0.08 | yes |
| 83 | dorsal_interossei | muscle | dorsal interossei | atlas surface FJ1509 | `bodyparts3d-licence` | 4.07 | 0.61 | 0.61 | 0.57 | 1.21 | 1.27 | yes |
| 84 | palmar_interossei | muscle | palmar interossei | atlas surface FJ1511 | `bodyparts3d-licence` | 0.85 | 0.01 | 0.01 | 0.01 | 0.14 | 0.14 | yes |
| 85 | flexor_retinaculum | ligament | flexor retinaculum of the wrist | atlas surface FJ1471 | `bodyparts3d-licence` | 1.13 | 1.12 | 1.02 | 1.02 | 1.02 | 1.36 | yes |
| 86 | axillary_fat | fat | axillary fat with its lymph nodes and the axillary vessels and cords (outside the model's arm; R14f 3.2) | Fill in levels [[-1.0, 0.2]] | `gray1918` | — | — | — | — | 101.66 | 94.02 | yes |
| 87 | elbow_fat_pads | fat | the fat pads of the olecranon, coronoid and radial fossae (fibro-adipose folds) | NearBone in levels [[0.92, 1.12]] | `mercer2007` | — | — | — | — | 3.89 | 2.70 | yes |
| 88 | elbow_fat | fat | the fat and loose tissue of the cubital fossa round the biceps tendon, brachial artery and median nerve, and the fat round the olecranon | Fill in levels [[0.92, 1.12]] | `konschake2017` | — | — | — | — | 18.52 | 15.78 | yes |
| 89 | intermuscular_filler | filler | loose areolar tissue and intermuscular fat, with the septa and neurovascular bundles not yet separated (R14f 3.2 rows 5, 8 and 9) | GrowToBudget in levels [[0.2, 0.92], [1.12, 2.5]] | `gallagher2014` | — | — | — | — | 70.23 | 55.13 | yes |
| 90 | deep_fascia | fascia | deep (brachial and antebrachial) fascia | a layer outside the deep fascia's envelope, by measured thickness | `pirri2021` | — | — | — | — | 150.53 | 57.57 | yes |
| 91 | subcutaneous_fat | fat | subcutaneous fat, superficial and deep layers, with the superficial fascia, superficial veins and lymphatics | a layer outside the deep fascia's envelope, by measured thickness | `neumann2018` | — | — | — | — | 845.79 | 885.28 | yes |
| 92 | skin | skin | skin (epidermis and dermis) | a layer outside the deep fascia's envelope, by measured thickness | `neumann2018` | — | — | — | — | 251.74 | 350.31 | yes |

## Overlaps

34971 voxels (34.97 cm³) were claimed by more than one body. The largest pairs (voxels, cm³), each voxel given to the body of higher kind, or between two muscles to the one it lies deeper in:

| pair | cm³ |
|---|---|
| triceps_lateral / deltoid_spinal | 4.01 |
| triceps_long / triceps_lateral | 2.06 |
| scapula / teres_minor | 1.48 |
| ulna / triceps_medial | 1.45 |
| ulna / flexor_carpi_ulnaris_ulnar | 1.41 |
| humerus / brachialis | 1.31 |
| scapula / infraspinatus | 1.06 |
| capsule_posterior / triceps_long | 1.05 |
| capsule_anterior / brachialis | 0.95 |
| capsule_posterior / triceps_medial | 0.95 |
| interosseous_membrane / flexor_digitorum_profundus | 0.92 |
| biceps_long / brachialis | 0.82 |
| flexor_digitorum_superficialis_humeroulnar / flexor_digitorum_superficialis_radial | 0.78 |
| humerus / triceps_medial | 0.65 |
| biceps_short / pectoralis_major_abdominal | 0.64 |
| scapula / deltoid_clavicular | 0.61 |
| scapula / deltoid_spinal | 0.59 |
| biceps_long / pectoralis_major_sternocostal | 0.58 |
| humerus / supraspinatus | 0.57 |
| humerus / pectoralis_major_clavicular | 0.51 |

## The space between the muscles

The envelope of the deep fascia holds 2194.8 cm³. In the levels of the grow-to-budget rule, section by section: the space inside the envelope, the space no body claims (the atlas's gap), the filler left, its share of the inside, and how far the muscles grew into the gap (the geodesic distance from the nearest muscle up to which the gap became muscle, smoothed over ±5 mm along the arm; 0 where the gap was already within the budget). Every 10th layer, and the R14f levels:

| z (mm) | level | inside (cm²) | gap (cm²) | filler left (cm²) | share | grown up to (mm) |
|---|---|---|---|---|---|---|
| 764.5 | 2.17 | 13.4 | 6.48 | 1.00 | 7.5 % | 4.1 |
| 774.5 | 2.13 | 16.7 | 7.87 | 0.89 | 5.3 % | 3.5 |
| 784.5 | 2.09 | 17.3 | 6.74 | 1.47 | 8.5 % | 3.5 |
| 794.5 | 2.05 | 16.1 | 6.70 | 1.34 | 8.3 % | 4.8 |
| 804.5 | 2.00 | 12.7 | 6.12 | 0.62 | 4.9 % | 5.9 |
| 814.5 | 1.96 | 12.1 | 3.52 | 0.40 | 3.3 % | 5.1 |
| 824.5 | 1.92 | 11.8 | 3.00 | 0.81 | 6.9 % | 2.4 |
| 834.5 | 1.88 | 11.8 | 3.01 | 0.66 | 5.6 % | 2.0 |
| 844.5 | 1.84 | 12.2 | 2.99 | 0.91 | 7.4 % | 1.7 |
| 854.5 | 1.80 | 13.2 | 2.41 | 0.57 | 4.3 % | 1.1 |
| 864.5 | 1.76 | 14.6 | 2.24 | 0.72 | 4.9 % | 1.0 |
| 874.5 | 1.72 | 16.2 | 2.50 | 0.90 | 5.5 % | 1.2 |
| 884.5 | 1.68 | 18.1 | 2.42 | 0.67 | 3.7 % | 1.0 |
| 894.5 | 1.64 | 20.4 | 2.86 | 0.99 | 4.9 % | 1.0 |
| 904.5 | 1.60 | 22.8 | 2.93 | 1.16 | 5.1 % | 1.0 |
| 914.5 | 1.56 | 25.4 | 3.40 | 1.55 | 6.1 % | 1.2 |
| 924.5 | 1.52 | 27.8 | 4.02 | 1.41 | 5.1 % | 1.4 |
| 934.5 | 1.48 | 30.0 | 4.09 | 1.90 | 6.3 % | 1.4 |
| 944.5 | 1.44 | 32.4 | 4.39 | 1.76 | 5.4 % | 1.0 |
| 954.5 | 1.40 | 34.2 | 4.63 | 1.46 | 4.3 % | 1.0 |
| 964.5 | 1.35 | 35.9 | 4.93 | 1.52 | 4.2 % | 1.0 |
| 974.5 | 1.31 | 37.6 | 6.51 | 2.97 | 7.9 % | 1.4 |
| 984.5 | 1.27 | 39.2 | 8.29 | 2.83 | 7.2 % | 2.0 |
| 994.5 | 1.23 | 39.8 | 9.50 | 3.02 | 7.6 % | 2.4 |
| 1004.5 | 1.19 | 39.6 | 9.64 | 2.02 | 5.1 % | 2.4 |
| 1014.5 | 1.15 | 37.9 | 8.92 | 2.48 | 6.5 % | 2.6 |
| 1075.5 | 0.91 | 25.3 | 2.55 | 1.24 | 4.9 % | 1.0 |
| 1085.5 | 0.87 | 27.0 | 2.39 | 0.98 | 3.6 % | 1.0 |
| 1095.5 | 0.83 | 29.2 | 2.23 | 0.77 | 2.6 % | 1.0 |
| 1105.5 | 0.80 | 32.1 | 2.02 | 2.02 | 6.3 % | 0.5 |
| 1115.5 | 0.76 | 35.0 | 1.63 | 1.63 | 4.7 % | 0.0 |
| 1125.5 | 0.72 | 37.8 | 1.43 | 1.43 | 3.8 % | 0.0 |
| 1135.5 | 0.68 | 40.7 | 1.84 | 1.84 | 4.5 % | 0.0 |
| 1145.5 | 0.64 | 42.9 | 1.89 | 1.89 | 4.4 % | 0.0 |
| 1155.5 | 0.61 | 43.9 | 1.70 | 1.70 | 3.9 % | 0.0 |
| 1165.5 | 0.57 | 44.2 | 1.71 | 1.71 | 3.9 % | 0.0 |
| 1175.5 | 0.53 | 43.9 | 1.85 | 1.85 | 4.2 % | 0.0 |
| 1185.5 | 0.49 | 42.5 | 1.92 | 1.92 | 4.5 % | 0.0 |
| 1195.5 | 0.45 | 41.1 | 1.83 | 1.83 | 4.5 % | 0.0 |
| 1205.5 | 0.42 | 41.5 | 2.19 | 2.19 | 5.3 % | 0.0 |
| 1215.5 | 0.38 | 43.0 | 2.36 | 2.36 | 5.5 % | 0.0 |
| 1225.5 | 0.34 | 45.8 | 2.93 | 2.93 | 6.4 % | 0.5 |
| 1235.5 | 0.30 | 51.2 | 5.01 | 2.35 | 4.6 % | 1.0 |
| 1245.5 | 0.26 | 56.6 | 4.74 | 2.11 | 3.7 % | 1.0 |
| 1255.5 | 0.23 | 69.0 | 6.22 | 2.54 | 3.7 % | 1.0 |

## Sections against the atlas (R14f section 1.2)

The atlas columns repeat R14f's measurement (its slicing script, now `arm_volume::section`, on the same 35 files at 0.25 mm): the convex hull of the muscle and bone sections, the sum of the muscles' areas, the bones', the area claimed twice and the hull less the union. The volume columns are the voxel layer nearest each level: the envelope of the deep fascia (the volume's counterpart of the hull), the muscles, the bones, the filler, the fat inside the envelope (axilla and elbow), and the whole arm with its fat and skin. Areas in cm².

| z | atlas hull | atlas muscle | atlas bone | atlas overlap | atlas void | void share | envelope | muscle | bone | filler | fat inside | filler + fat share | whole section | subcutaneous fat | skin |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1280 | 76.9 | 40.3 | 4.9 | 0.03 | 31.7 | 41 % | 85.4 | 68.2 | 6.7 | 0.00 | 10.47 | 12.3 % | 137.8 | 39.2 | 7.2 |
| 1249 | 51.6 | 33.4 | 4.0 | 0.26 | 14.5 | 28 % | 60.6 | 53.0 | 4.8 | 2.69 | 0.00 | 4.4 % | 113.1 | 39.4 | 7.8 |
| 1220 | 41.4 | 30.8 | 3.9 | 0.62 | 7.4 | 18 % | 44.3 | 37.5 | 4.2 | 2.61 | 0.00 | 5.9 % | 82.7 | 27.8 | 6.9 |
| 1183 | 48.3 | 38.1 | 3.2 | 0.27 | 7.2 | 15 % | 42.8 | 37.8 | 3.2 | 1.85 | 0.00 | 4.3 % | 68.1 | 17.7 | 5.0 |
| 1150 | 47.3 | 39.0 | 2.9 | 0.25 | 5.7 | 12 % | 43.5 | 39.0 | 2.8 | 1.73 | 0.00 | 4.0 % | 66.1 | 15.8 | 4.4 |
| 1117 | 37.6 | 31.6 | 2.9 | 0.54 | 3.7 | 10 % | 35.6 | 31.3 | 2.8 | 1.54 | 0.00 | 4.3 % | 54.7 | 13.1 | 3.8 |
| 1100 | 32.2 | 25.8 | 3.0 | 0.46 | 3.9 | 12 % | 30.6 | 25.5 | 2.9 | 2.18 | 0.00 | 7.1 % | 48.2 | 12.1 | 3.5 |
| 1078 | 27.6 | 19.6 | 3.9 | 0.35 | 4.4 | 16 % | 25.8 | 20.8 | 3.8 | 1.22 | 0.00 | 4.7 % | 42.6 | 11.6 | 3.4 |
| 1065 | 26.3 | 17.2 | 5.5 | 0.52 | 4.2 | 16 % | 24.2 | 15.4 | 6.8 | 0.00 | 2.00 | 8.3 % | 41.0 | 11.7 | 3.4 |
| 1052 | 28.5 | 14.9 | 9.5 | 0.59 | 4.7 | 16 % | 27.2 | 13.8 | 10.4 | 0.00 | 2.88 | 10.6 % | 45.0 | 12.3 | 3.6 |
| 1035 | 34.0 | 16.1 | 4.3 | 0.66 | 14.4 | 42 % | 30.8 | 15.3 | 6.2 | 0.00 | 9.35 | 30.3 % | 43.7 | 7.4 | 3.3 |
| 1020 | 39.1 | 22.4 | 6.1 | 0.47 | 11.1 | 28 % | 36.1 | 27.5 | 6.4 | 2.27 | 0.00 | 6.3 % | 49.4 | 7.4 | 3.5 |
| 1000 | 42.7 | 26.2 | 4.2 | 0.38 | 12.8 | 30 % | 39.8 | 33.3 | 4.2 | 2.30 | 0.00 | 5.8 % | 53.4 | 7.5 | 3.7 |
| 966 | 40.2 | 28.1 | 3.0 | 0.14 | 9.2 | 23 % | 36.2 | 31.4 | 3.2 | 1.69 | 0.00 | 4.7 % | 50.3 | 7.8 | 3.8 |

## The fat's share of the section against MULTIS

| segment | level (z) | subcutaneous fat share here | MULTIS young lean men |
|---|---|---|---|
| upper arm | 1165 | 0.246 | 0.216 (`neumann2018`) |
| forearm | 916 | 0.167 | 0.141 (`neumann2018`) |

## Largest sections against Kobayashi et al. 2026

The largest anatomical cross-section of each muscle group along the atlas z, and its place as a share of the group's length from its upper end; the atlas columns from the atlas surfaces (sections every 2 mm), the volume's from its voxels.

| muscles | atlas (cm²) | atlas place | volume (cm²) | volume place | measured (cm²) | measured place | source |
|---|---|---|---|---|---|---|---|
| biceps_long + biceps_short | 14.55 | 0.50 | 14.53 | 0.49 | 7.2 | 0.48 | `kobayashi2026` |
| brachialis | 7.09 | 0.58 | 7.40 | 0.57 | 8.3 | 0.56 | `kobayashi2026` |
| brachioradialis | 6.57 | 0.40 | 7.33 | 0.37 | 5.6 | 0.57 | `kobayashi2026` |

## Shared surfaces

The surfaces are drawn on 2 mm cells, each labelled by the most common of its voxels. 105 cells joined a bone or muscle to reconnect pieces that coarsening broke it into (a path of cells that hold some of its voxels), and 22 cells in stray pieces of a bone or muscle joined their neighbours. To make every label edge-manifold 22730 cells were changed (0 problems left). The result: 825 interfaces, 627648 triangles, 267611 vertices (193694 free, 64773 on junction lines, 9144 fixed where junction lines meet).

**Checks.**

- Every voxel carries exactly one label: yes.
- Every label's surface is closed and consistently oriented (each edge used by exactly two of its triangles, in opposite directions): yes.
- The volumes enclosed by the labels' surfaces add up to the volume inside the outer surface: 3549.856 cm³ against 3549.856 cm³ (difference 4.1e-14), so the surfaces leave no gap and no overlap.
- Each triangle belongs to one interface, seen from its two sides (by construction).

### Triangle quality of the builder's bodies

For each body: the shared surface built here, the atlas's own surface, and the surface the solver uses today (`models/arm/tissue.json`, after its overlap relaxation). Edge lengths in mm; angles in degrees; the radius ratio R/2r is 1 for an equilateral triangle and 1.21 for a right isosceles one; the last column is the coefficient of variation of the triangle areas.

| body | surface | triangles | mean edge | edge CV | edge range | smallest angle | 5th pct smallest angle | mean smallest angle | under 20° | under 5° | radius ratio, 95th pct | area CV |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| biceps_long | shared (this build) | 13504 | 1.98 | 0.26 | 0.43–4.02 | 7.8 | 26.9 | 41.6 | 1.4 % | 0.00 % | 1.64 | 0.37 |
| biceps_long | atlas FJ1478 | 1426 | 8.10 | 0.96 | 0.00–48.91 | 0.3 | 2.2 | 13.6 | 77.8 % | 22.30 % | 67.75 | 1.67 |
| biceps_long | tissue.json | 1416 | 8.42 | 0.94 | 0.04–49.33 | 0.1 | 2.3 | 13.3 | 78.4 % | 22.60 % | 71.35 | 1.66 |
| biceps_short | shared (this build) | 11700 | 1.96 | 0.27 | 0.31–4.18 | 7.1 | 26.2 | 41.7 | 1.6 % | 0.00 % | 1.63 | 0.38 |
| biceps_short | atlas FJ1512 | 1856 | 6.23 | 1.14 | 0.02–57.57 | 0.4 | 2.3 | 13.9 | 78.0 % | 21.34 % | 67.42 | 2.01 |
| biceps_short | tissue.json | 1842 | 6.73 | 1.08 | 0.02–58.05 | 0.4 | 2.2 | 13.6 | 78.8 % | 21.93 % | 66.76 | 2.00 |
| brachialis | shared (this build) | 15120 | 1.99 | 0.25 | 0.31–4.43 | 5.5 | 26.8 | 41.2 | 1.5 % | 0.00 % | 1.64 | 0.36 |
| brachialis | atlas FJ1486 | 1746 | 7.13 | 1.11 | 0.03–105.84 | 0.2 | 2.7 | 15.0 | 73.9 % | 17.24 % | 51.74 | 1.93 |
| brachialis | tissue.json | 1738 | 7.28 | 1.07 | 0.03–105.69 | 0.2 | 2.7 | 14.9 | 73.9 % | 16.97 % | 52.07 | 1.92 |
| brachioradialis | shared (this build) | 14400 | 1.95 | 0.27 | 0.43–4.15 | 6.8 | 24.8 | 41.5 | 2.3 % | 0.00 % | 1.74 | 0.40 |
| brachioradialis | atlas FJ1487 | 4874 | 5.18 | 0.89 | 0.00–34.06 | 0.4 | 2.3 | 12.6 | 80.8 % | 23.64 % | 76.16 | 1.33 |
| brachioradialis | tissue.json | 4874 | 5.15 | 0.89 | 0.00–34.13 | 0.4 | 2.3 | 12.6 | 80.9 % | 23.76 % | 76.05 | 1.33 |
| pronator_teres | shared (this build) | 5184 | 1.95 | 0.25 | 0.43–4.06 | 13.7 | 27.8 | 42.1 | 1.3 % | 0.00 % | 1.61 | 0.36 |
| pronator_teres | atlas FJ1474 | 1846 | 3.85 | 1.08 | 0.00–34.35 | 0.0 | 2.7 | 15.4 | 73.1 % | 16.41 % | 49.31 | 1.74 |
| pronator_teres | tissue.json | 1846 | 4.06 | 1.04 | 0.00–34.37 | 0.0 | 2.7 | 15.4 | 73.1 % | 16.41 % | 49.26 | 1.74 |
| extensor_carpi_radialis_longus | shared (this build) | 7628 | 2.00 | 0.26 | 0.43–4.01 | 10.3 | 27.1 | 41.5 | 1.2 % | 0.00 % | 1.63 | 0.36 |
| extensor_carpi_radialis_longus | atlas FJ1490 | 2474 | 5.00 | 0.96 | 0.01–32.76 | 0.4 | 2.5 | 12.9 | 80.7 % | 23.48 % | 74.97 | 1.40 |
| extensor_carpi_radialis_longus | tissue.json | 2458 | 5.13 | 0.94 | 0.04–32.75 | 0.4 | 2.5 | 12.8 | 81.2 % | 23.68 % | 75.08 | 1.39 |
| triceps_long | shared (this build) | 16252 | 1.96 | 0.27 | 0.31–4.02 | 5.4 | 25.2 | 41.5 | 2.0 % | 0.00 % | 1.67 | 0.39 |
| triceps_long | atlas FJ1479 | 1588 | 8.39 | 1.05 | 0.02–66.16 | 0.5 | 2.4 | 14.0 | 76.2 % | 23.68 % | 64.70 | 1.57 |
| triceps_long | tissue.json | 1586 | 8.79 | 1.02 | 0.28–66.23 | 0.4 | 2.4 | 13.9 | 76.2 % | 23.64 % | 68.12 | 1.57 |
| triceps_lateral | shared (this build) | 15336 | 1.95 | 0.26 | 0.31–4.04 | 5.5 | 26.9 | 41.6 | 1.4 % | 0.00 % | 1.62 | 0.37 |
| triceps_lateral | atlas FJ1477 | 2606 | 5.94 | 0.97 | 0.03–59.06 | 0.8 | 3.2 | 16.6 | 69.1 % | 13.66 % | 46.07 | 1.91 |
| triceps_lateral | tissue.json | 2602 | 6.03 | 0.96 | 0.13–59.06 | 0.4 | 3.2 | 16.5 | 69.9 % | 13.80 % | 46.21 | 1.90 |
| triceps_medial | shared (this build) | 11444 | 2.01 | 0.25 | 0.31–4.07 | 4.3 | 27.7 | 41.4 | 1.6 % | 0.01 % | 1.61 | 0.35 |
| triceps_medial | atlas FJ1480 | 832 | 8.08 | 1.21 | 0.05–92.62 | 0.9 | 3.2 | 17.8 | 65.6 % | 11.18 % | 39.75 | 2.01 |
| triceps_medial | tissue.json | 830 | 8.39 | 1.19 | 0.23–92.68 | 0.9 | 3.3 | 17.8 | 65.2 % | 11.08 % | 39.75 | 2.01 |
| humerus | shared (this build) | 21072 | 1.95 | 0.25 | 0.31–4.47 | 5.7 | 27.7 | 41.6 | 1.4 % | 0.00 % | 1.63 | 0.35 |
| humerus | atlas FJ3368 | 3784 | 4.18 | 1.21 | 0.22–64.21 | 1.4 | 9.1 | 32.0 | 20.8 % | 1.16 % | 6.58 | 1.91 |
| humerus | tissue.json | 3784 | 4.33 | 1.19 | 0.22–64.21 | 1.4 | 9.1 | 32.0 | 20.8 % | 1.16 % | 6.58 | 1.91 |
| ulna | shared (this build) | 9180 | 1.96 | 0.26 | 0.31–3.88 | 5.6 | 26.7 | 41.5 | 1.7 % | 0.00 % | 1.71 | 0.37 |
| ulna | atlas FJ3391 | 834 | 6.88 | 1.18 | 0.61–70.40 | 0.8 | 5.9 | 26.7 | 37.1 % | 3.24 % | 11.62 | 1.57 |
| ulna | tissue.json | 834 | 6.81 | 1.18 | 0.61–70.40 | 0.8 | 5.9 | 26.7 | 37.1 % | 3.24 % | 11.62 | 1.57 |
| radius | shared (this build) | 8760 | 1.95 | 0.25 | 0.43–3.99 | 11.5 | 28.4 | 42.0 | 1.0 % | 0.00 % | 1.63 | 0.35 |
| radius | atlas FJ3349 | 672 | 7.83 | 1.24 | 0.66–73.95 | 1.4 | 5.2 | 27.2 | 33.3 % | 4.46 % | 14.82 | 1.78 |
| radius | tissue.json | 672 | 7.61 | 1.24 | 0.66–73.95 | 1.4 | 5.2 | 27.2 | 33.3 % | 4.46 % | 14.82 | 1.78 |

### Interfaces of the builder's bodies

Each interface is one set of triangles (area in cm²).

| body | neighbours (area) |
|---|---|
| biceps_long | subcutaneous_fat 40.3; biceps_short 39.4; brachialis 35.5; deep_fascia 33.1; intermuscular_filler 17.8; axillary_fat 12.3; humerus 12.0; deltoid_clavicular 3.4; pectoralis_major_sternocostal 2.8; elbow_fat 2.7; radius 2.6; pronator_teres 2.5; pectoralis_major_clavicular 2.4; pronator_teres_ulnar 2.1; capsule_anterior 1.0; elbow_fat_pads 0.8; pectoralis_major_abdominal 0.3; supraspinatus 0.1; scapula 0.1; flexor_digitorum_superficialis_radial 0.0; deltoid_acromial 0.0 |
| biceps_short | subcutaneous_fat 49.0; biceps_long 39.4; deep_fascia 34.2; intermuscular_filler 17.2; brachialis 15.4; axillary_fat 12.5; coracobrachialis 4.2; pectoralis_major_abdominal 2.8; humerus 1.8; deltoid_clavicular 1.7; pectoralis_major_sternocostal 1.4; subscapularis 0.6; scapula 0.1; pectoralis_major_clavicular 0.0; elbow_fat 0.0 |
| brachialis | humerus 48.8; intermuscular_filler 38.9; biceps_long 35.5; subcutaneous_fat 27.4; deep_fascia 17.7; biceps_short 15.4; capsule_anterior 11.7; brachioradialis 8.6; elbow_fat 8.1; triceps_medial 5.7; ulna 4.2; triceps_lateral 3.0; elbow_fat_pads 2.4; pronator_teres_ulnar 2.2; flexor_digitorum_profundus 1.5; pronator_teres 1.4; radius 1.1; cartilage_trochlea 1.0; lcl_lateral_ulnar 0.9; flexor_digitorum_superficialis_humeroulnar 0.5; cartilage_capitellum 0.5; mcl_anterior_bundle 0.3; deltoid_spinal 0.2; coracobrachialis 0.2; cartilage_dish 0.2; annular 0.1; deltoid_clavicular 0.0 |
| brachioradialis | subcutaneous_fat 72.6; deep_fascia 47.7; intermuscular_filler 21.4; extensor_carpi_radialis_longus 17.9; pronator_teres 15.8; elbow_fat 13.2; brachialis 8.6; radius 5.3; supinator 4.3; triceps_lateral 2.7; humerus 2.6; flexor_pollicis_longus 2.2; cartilage_capitellum 2.1; flexor_digitorum_superficialis_radial 0.8; elbow_fat_pads 0.5; cartilage_dish 0.4; abductor_pollicis_longus 0.4; annular 0.4; pronator_quadratus 0.4; capsule_anterior 0.2; pronator_teres_ulnar 0.1; lcl_radial 0.0; skin 0.0 |
| pronator_teres | brachioradialis 15.8; pronator_teres_ulnar 14.2; subcutaneous_fat 9.2; intermuscular_filler 7.4; deep_fascia 7.1; flexor_carpi_radialis 3.7; elbow_fat 3.3; capsule_anterior 2.8; humerus 2.6; biceps_long 2.5; supinator 2.4; radius 1.7; flexor_digitorum_superficialis_radial 1.7; brachialis 1.4; extensor_carpi_radialis_brevis 1.2; elbow_fat_pads 1.2; extensor_carpi_radialis_longus 0.5; cartilage_trochlea 0.2; flexor_pollicis_longus 0.1 |
| extensor_carpi_radialis_longus | subcutaneous_fat 29.7; extensor_carpi_radialis_brevis 22.6; deep_fascia 21.6; brachioradialis 17.9; intermuscular_filler 8.0; elbow_fat 6.2; radius 3.8; supinator 3.0; humerus 2.5; abductor_pollicis_longus 1.8; extensor_pollicis_brevis 1.0; trapezoid 0.7; trapezium 0.5; extensor_digitorum 0.5; second_metacarpal 0.5; pronator_teres 0.5; extensor_pollicis_longus 0.5; scaphoid 0.2; extensor_indicis 0.1; cartilage_dish 0.1; triceps_lateral 0.0 |
| triceps_long | subcutaneous_fat 74.9; deep_fascia 48.6; intermuscular_filler 36.7; triceps_lateral 36.0; triceps_medial 24.7; capsule_posterior 9.3; axillary_fat 8.0; teres_major 6.7; scapula 2.3; ulna 1.8; teres_minor 1.1; elbow_fat 0.3; elbow_fat_pads 0.2; flexor_carpi_ulnaris_ulnar 0.1 |
| triceps_lateral | subcutaneous_fat 56.4; deep_fascia 38.1; triceps_long 36.0; intermuscular_filler 34.9; humerus 24.7; deltoid_spinal 19.3; triceps_medial 10.5; axillary_fat 3.7; brachialis 3.0; brachioradialis 2.7; capsule_posterior 1.8; elbow_fat_pads 1.5; elbow_fat 0.4; ulna 0.3; anconeus 0.3; extensor_carpi_radialis_longus 0.0 |
| triceps_medial | intermuscular_filler 43.0; humerus 36.9; subcutaneous_fat 24.7; triceps_long 24.7; deep_fascia 15.7; capsule_posterior 10.6; triceps_lateral 10.5; brachialis 5.7; coracobrachialis 3.7; elbow_fat_pads 3.0; ulna 2.7; elbow_fat 2.3; cartilage_notch 0.2; flexor_carpi_ulnaris_ulnar 0.1; cartilage_trochlea 0.0 |
| humerus | brachialis 48.8; axillary_fat 45.3; triceps_medial 36.9; triceps_lateral 24.7; intermuscular_filler 22.0; elbow_fat 15.3; biceps_long 12.0; supraspinatus 9.6; subcutaneous_fat 9.5; subscapularis 6.7; cartilage_trochlea 6.7; deep_fascia 6.7; infraspinatus 6.7; deltoid_spinal 6.0; deltoid_acromial 5.8; cartilage_capitellum 5.7; elbow_fat_pads 5.2; teres_minor 4.9; pectoralis_major_clavicular 3.4; coracobrachialis 3.3; pronator_teres 2.6; brachioradialis 2.6; extensor_carpi_radialis_longus 2.5; teres_major 2.2; scapula 2.2; pectoralis_major_abdominal 2.2; capsule_posterior 1.9; biceps_short 1.8; pectoralis_major_sternocostal 1.7; capsule_anterior 1.6; ulna 1.6; cartilage_notch 1.4; extensor_carpi_radialis_brevis 1.3; deltoid_clavicular 1.3; supinator 1.2; flexor_digitorum_superficialis_humeroulnar 1.1; flexor_carpi_ulnaris_humeral 0.7; flexor_carpi_radialis 0.5; mcl_anterior_bundle 0.5; lcl_radial 0.5; extensor_carpi_ulnaris_humeral 0.4; extensor_digitorum 0.4; anconeus 0.4; cartilage_dish 0.3; palmaris_longus 0.3; extensor_digiti_minimi 0.2; mcl_posterior_bundle 0.1; lcl_lateral_ulnar 0.0 |
| ulna | flexor_digitorum_profundus 20.6; intermuscular_filler 15.0; flexor_carpi_ulnaris_ulnar 14.4; elbow_fat 10.4; extensor_carpi_ulnaris_ulnar 9.6; anconeus 7.9; extensor_pollicis_longus 5.6; abductor_pollicis_longus 5.2; interosseous_membrane 4.4; pronator_quadratus 4.2; brachialis 4.2; supinator 4.2; extensor_carpi_ulnaris_humeral 4.0; extensor_indicis 3.8; elbow_fat_pads 3.7; subcutaneous_fat 3.2; flexor_carpi_ulnaris_humeral 3.2; deep_fascia 3.1; triceps_medial 2.7; cartilage_trochlea 2.2; triceps_long 1.8; humerus 1.6; mcl_anterior_bundle 1.2; cartilage_notch 1.0; extensor_digiti_minimi 0.9; lcl_lateral_ulnar 0.5; flexor_digitorum_superficialis_humeroulnar 0.3; triceps_lateral 0.3; pronator_teres_ulnar 0.3; radius 0.2; capsule_anterior 0.2; extensor_digitorum 0.1; capsule_posterior 0.0 |
| radius | supinator 19.5; intermuscular_filler 17.5; flexor_pollicis_longus 14.1; abductor_pollicis_longus 12.3; pronator_quadratus 8.7; extensor_carpi_radialis_brevis 8.2; elbow_fat 8.2; extensor_pollicis_brevis 5.4; brachioradialis 5.3; flexor_digitorum_profundus 4.6; flexor_digitorum_superficialis_radial 3.9; extensor_carpi_radialis_longus 3.8; interosseous_membrane 3.2; pronator_teres_ulnar 3.1; extensor_indicis 2.6; biceps_long 2.6; pronator_teres 1.7; deep_fascia 1.6; annular 1.4; subcutaneous_fat 1.3; extensor_pollicis_longus 1.2; brachialis 1.1; lcl_lateral_ulnar 0.9; scaphoid 0.6; abductor_pollicis_brevis 0.4; ulna 0.2; extensor_digitorum 0.2; capsule_anterior 0.0 |

## The owner's choices compared

The same rules with the other choices (`--filler`, `--build`). Volumes of the builder's muscles and of the filler in cm³; at mid-humerus (z 1183) the space inside the fascia, its muscle and filler, and the whole section, cm²; the largest sections, cm².

| quantity | filler anatomy, build atlas | filler anatomy, build composite | filler atlas, build atlas | filler atlas, build composite |
|---|---|---|---|---|
| biceps_long (cm³) | 95.6 | 49.5 | 94.2 | 45.6 |
| biceps_short (cm³) | 74.2 | 38.8 | 73.4 | 36.1 |
| brachialis (cm³) | 75.8 | 92.8 | 74.3 | 86.0 |
| brachioradialis (cm³) | 83.6 | 72.8 | 79.0 | 67.4 |
| pronator_teres (cm³) | 14.8 | 15.1 | 11.9 | 11.9 |
| extensor_carpi_radialis_longus (cm³) | 28.4 | 28.8 | 25.3 | 25.3 |
| triceps_long (cm³) | 132.3 | 134.0 | 131.3 | 131.3 |
| triceps_lateral (cm³) | 127.3 | 129.4 | 125.9 | 125.9 |
| triceps_medial (cm³) | 62.4 | 65.6 | 61.1 | 61.1 |
| axillary_fat (cm³) | 101.7 | 94.4 | 101.7 | 94.4 |
| elbow_fat_pads (cm³) | 3.9 | 4.0 | 3.9 | 4.0 |
| elbow_fat (cm³) | 18.5 | 19.6 | 18.5 | 19.6 |
| intermuscular_filler (cm³) | 70.2 | 67.3 | 178.1 | 195.8 |
| deep_fascia (cm³) | 150.5 | 151.4 | 150.5 | 151.4 |
| subcutaneous_fat (cm³) | 845.8 | 843.2 | 845.8 | 843.2 |
| skin (cm³) | 251.7 | 249.3 | 251.7 | 249.3 |
| inside the fascia at z 1183 (cm²) | 42.8 | 36.7 | 42.8 | 36.7 |
| muscle at z 1183 (cm²) | 37.8 | 31.3 | 37.8 | 31.3 |
| filler at z 1183 (cm²) | 1.9 | 2.2 | 1.9 | 2.2 |
| whole section at z 1183 (cm²) | 68.1 | 60.3 | 68.1 | 60.3 |
| largest section, biceps_long + biceps_short (measured 7.2) | 14.53 at 0.49 | 7.55 at 0.50 | 14.53 at 0.49 | 7.23 at 0.48 |
| largest section, brachialis (measured 8.3) | 7.40 at 0.57 | 8.70 at 0.58 | 7.03 at 0.58 | 8.15 at 0.59 |
| largest section, brachioradialis (measured 5.6) | 7.33 at 0.37 | 6.46 at 0.37 | 6.60 at 0.40 | 5.62 at 0.39 |
