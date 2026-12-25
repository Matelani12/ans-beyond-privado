#!/usr/bin/env python3
"""Compares the quads of two runs of src/engine/examples/texels.rs, before and after a change to
the textures that must not show: the same quads, and on each the same texels.

  tools/texels.py <old quads> <old assets/ans> <new quads> <new assets/ans>
"""
import collections, pathlib, re, sys

import numpy as np
from PIL import Image

REC = np.dtype([("sprite", "<u4"), ("uv", "<f4", 4), ("rest", "<u4")])


def load(quads, ans):
    names = pathlib.Path(quads + ".names").read_text().split("\n")
    images = {}
    for n in names:
        p = pathlib.Path(ans) / "textures" / (n.removeprefix("ans:") + ".png")
        if n.startswith("ans:"):
            images[n] = np.array(Image.open(p).convert("RGBA")) if p.exists() else None
    return np.fromfile(quads, REC), names, images


def main():
    old, new = load(*sys.argv[1:3]), load(*sys.argv[3:5])
    assert len(old[0]) == len(new[0]), (len(old[0]), len(new[0]))
    assert (old[0]["rest"] == new[0]["rest"]).all(), "corners, tint or light differ"
    both = np.empty(len(old[0]), [("a", "<u4"), ("ua", "<f4", 4), ("b", "<u4"), ("ub", "<f4", 4)])
    both["a"], both["ua"], both["b"], both["ub"] = old[0]["sprite"], old[0]["uv"], new[0]["sprite"], new[0]["uv"]
    uniq = np.unique(both)
    seen, bad = collections.Counter(), collections.defaultdict(list)
    for r in uniq:
        a, b = old[1][r["a"]], new[1][r["b"]]
        if not a.startswith("ans:"):
            seen["game's texture"] += 1
            if a != b or (r["ua"] != r["ub"]).any():
                bad["game's"].append((a, b))
            continue
        ia = old[2][a]
        if ia is None:
            seen["not in the pack"] += 1
            if a != b:
                bad["missing"].append((a, b))
            continue
        h, w = ia.shape[:2]
        ua = r["ua"] / 16 * [w, h, w, h]
        # As many points across the face as it has texels, all over it.
        n = [min(64, 2 * int(abs(ua[i + 2] - ua[i])) + 3) for i in (0, 1)]
        t = [(np.arange(k) + 0.5) / k for k in n]
        # Not on the line between two texels, where rounding picks either.
        at = [ua[i] + (ua[i + 2] - ua[i]) * t[i] for i in (0, 1)]
        t = [t[i][abs(at[i] - np.round(at[i])) > 0.01] for i in (0, 1)]
        # A face that is all such a line: the texels on both sides of it.
        side = [0.0, 0.0]
        for i in (0, 1):
            if not len(t[i]):
                t[i], side[i] = np.array([0.5, 0.5]), np.array([-0.3, 0.3])
                seen["on a line"] += 1
        xy = [np.floor(ua[i] + (ua[i + 2] - ua[i]) * t[i] + side[i]).astype(int) for i in (0, 1)]
        # Past the border the game shows whatever lies beside it in the atlas.
        ok = [(v >= -1) & (v <= s) for v, s in zip(xy, (w, h))]
        if not (ok[0].any() and ok[1].any()):
            seen["wholly past its texture"] += 1
            continue
        ta = ia[np.clip(xy[1], 0, h - 1)][:, np.clip(xy[0], 0, w - 1)]
        if b == "":
            tb = np.zeros_like(ta)
        else:
            ib = new[2][b]
            if ib is None:
                bad["no such texture"].append((a, b))
                continue
            hb, wb = ib.shape[:2]
            ub = r["ub"] / 16 * [wb, hb, wb, hb]
            zz = [np.floor(ub[i] + (ub[i + 2] - ub[i]) * t[i] + side[i]).astype(int) for i in (0, 1)]
            tb = ib[np.clip(zz[1], 0, hb - 1)][:, np.clip(zz[0], 0, wb - 1)]
        same = (ta == tb).all(-1) | ((ta[..., 3] == 0) & (tb[..., 3] == 0)) | ~(ok[1][:, None] & ok[0][None])
        seen["moved" if a != b or (r["ua"] != r["ub"]).any() else "as it was"] += 1
        seen["nothing on it, left out"] += b == ""
        if not same.all():
            bad[re.sub(r"__p\d$", "", a)].append((b, [round(float(x), 3) for x in ua], int((~same).sum()), same.size))
    sprites = {re.sub(r"__p\d$", "", old[1][i]) for i in np.unique(old[0]["sprite"])}
    print(f"{len(old[0])} quads, {len(uniq)} kinds on {len(sprites)} textures:", dict(seen))
    print("DIFFER:" if bad else "all the same texels", {k: (len(v), v[0]) for k, v in list(bad.items())[:12]} or "")
    sys.exit(bool(bad))


main()
