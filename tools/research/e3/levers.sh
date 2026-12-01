#!/bin/sh
# Elbow round E3: each forearm muscle's elbow flexion lever (mm) from the
# line model at forearm -30, 0 and +30 degrees (Ettema's range), wrist
# straight, the other joints at zero.
# Usage: levers.sh <elbow_levers binary> <arm.json> [muscles]
bin="$1"
arm="$2"
m="${3:-brachioradialis,pronator_teres,flexor_carpi_radialis,flexor_carpi_ulnaris,extensor_carpi_radialis_longus,extensor_carpi_radialis_brevis,extensor_carpi_ulnaris,supinator,pronator_quadratus}"
for p in -30 0 30; do
  echo "== forearm_pronation $p"
  "$bin" "$arm" elbow_flexion "$m" "forearm_pronation=$p"
done
