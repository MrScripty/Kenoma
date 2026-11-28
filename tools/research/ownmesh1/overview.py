#!/usr/bin/env python3
"""Own-mesh stage 1: maximum-intensity projections of each whole-arm CT, for judging its extent by eye.

    .tools/seg-env/bin/python -I tools/research/ownmesh1/overview.py <research-data dir> <png dir> [donor ...]
"""
import os
import sys

import numpy as np
from PIL import Image

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import ctio  # noqa: E402


def main():
    D, out = sys.argv[1], sys.argv[2]
    for d in sys.argv[3:] or ctio.DONORS:
        vol, sp, _ = ctio.load(D, d)
        rep = sp[0] / sp[1]
        for name, ax in (("cor", 1), ("sag", 2)):
            mip = vol.max(axis=ax).astype(np.float32)[::-1]
            g = (np.clip((mip + 200) / 1800, 0, 1) * 255).astype(np.uint8)
            im = Image.fromarray(g).resize((g.shape[1], int(round(g.shape[0] * rep))))
            im = im.resize((im.width // 2, im.height // 2))
            im.save(os.path.join(out, f"d{d}_mip_{name}.png"))
        print(d, vol.shape, sp, int(vol.min()), int(vol.max()), np.percentile(vol, [1, 50, 99]))


if __name__ == "__main__":
    main()
