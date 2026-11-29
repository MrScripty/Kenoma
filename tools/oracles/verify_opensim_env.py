#!/usr/bin/env python3
"""Check that the OpenSim oracle environment is the one the fixtures were made with.

    .tools/opensim-env/bin/python -I tools/oracles/verify_opensim_env.py

Imports opensim, loads the pinned Arm26 model, prints its coordinates and
muscles, and exits non-zero if the import, the model, or the pinned OpenSim
version does not match.
"""

import hashlib
import sys
from pathlib import Path

EXPECTED_OPENSIM_VERSION = "4.6-2026-03-27-4e5ffda9c"
EXPECTED_ARM26_SHA256 = "e2224d0044eb393b05d64926c3fa1682c451a9adc7f510e5517ef9958d3d41b9"
EXPECTED_COORDINATES = ["r_shoulder_elev", "r_elbow_flex"]
EXPECTED_MUSCLES = ["TRIlong", "TRIlat", "TRImed", "BIClong", "BICshort", "BRA"]

REPO_ROOT = Path(__file__).resolve().parents[2]
# OpenSim's arm26 model is third-party and stays out of git (owner's data rule,
# 2026-11-28): copy it here from an OpenSim 4.x distribution; its SHA-256 is checked.
ARM26 = REPO_ROOT / "local" / "research-data" / "opensim-arm26" / "arm26.osim"


def main():
    try:
        import numpy
        import opensim as osim
    except ImportError as exc:
        print(f"FAIL: cannot import the OpenSim environment: {exc}")
        return 1
    osim.Logger.setLevelString("error")
    failures = []

    version = osim.GetVersion()
    print(f"python   {sys.version.split()[0]}  ({sys.prefix})")
    print(f"numpy    {numpy.__version__}")
    print(f"opensim  {osim.GetVersionAndDate()}")
    if version != EXPECTED_OPENSIM_VERSION:
        failures.append(f"OpenSim version is {version}, the fixtures were made with {EXPECTED_OPENSIM_VERSION}")

    digest = hashlib.sha256(ARM26.read_bytes()).hexdigest()
    print(f"model    {ARM26.relative_to(REPO_ROOT)}  sha256 {digest}")
    if digest != EXPECTED_ARM26_SHA256:
        failures.append("the Arm26 model file is not the pinned one")

    model = osim.Model(str(ARM26))
    state = model.initSystem()
    coords = model.getCoordinateSet()
    names = []
    print("coordinates")
    for i in range(coords.getSize()):
        coord = coords.get(i)
        names.append(coord.getName())
        print(f"  {coord.getName():<18} default {coord.getDefaultValue():.6f} rad  "
              f"range [{coord.getRangeMin():.6f}, {coord.getRangeMax():.6f}] rad  "
              f"value {coord.getValue(state):.6f}")
    if names != EXPECTED_COORDINATES:
        failures.append(f"coordinates are {names}")

    muscles = model.getMuscles()
    names = []
    print("muscles")
    for i in range(muscles.getSize()):
        muscle = muscles.get(i)
        names.append(muscle.getName())
        print(f"  {muscle.getName():<9} {muscle.getConcreteClassName():<17} "
              f"Fmax {muscle.getMaxIsometricForce():8.2f} N  "
              f"lopt {muscle.getOptimalFiberLength():.4f} m  "
              f"lts {muscle.getTendonSlackLength():.4f} m  "
              f"pennation {muscle.getPennationAngleAtOptimalFiberLength():.8f} rad")
    if names != EXPECTED_MUSCLES:
        failures.append(f"muscles are {names}")

    for failure in failures:
        print("FAIL:", failure)
    if not failures:
        print("OK")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
