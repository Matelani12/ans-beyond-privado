#!/usr/bin/env python3
"""Cuts the textures under assets/ans/textures/entity down to the texels the models use.

The game stitches every one of them, decoded, into one atlas when it starts (width x height x 4
bytes each, drawn or not): 181 MB of them, most of it empty, which phones short of memory did not
survive. No texel that is drawn changes:

  * textures with the same pixels are kept once, and the others point at the one kept;
  * a big texture is replaced by a sheet of the rectangles the models' faces take from it, each
    with the texels around it (at the texture's edge, the edge's own, as the game's border);
  * textures cut in 512 row parts (split_textures.json) become one sheet, and the parts go.

assets/ans/texture_sheets.json says where each went; the engine follows it (`render::Sheet`).
Textures whose UVs are animated keep their size. Needs numpy and Pillow, and the pack
(tools/models_pack.py); run it once on the converted textures.

  tools/texture_sheets.py [assets/ans to change]
"""
import collections, hashlib, json, math, pathlib, re, sys

import numpy as np
from PIL import Image

import models_pack

ANS = pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else models_pack.ANS
ENTITY = ANS / "textures/entity"
OUT = ANS / "texture_sheets.json"
# What the game's atlas takes of one texture, less its border.
MAX_W, MAX_H = 1024, 512
# Only a texture of at least this many texels, and only if at least a quarter goes.
MIN_TEXELS, KEEP = 64 * 64, 0.75
# (texture, geometry) pairs of one controller that its scripts never put together: the banner's
# `v.ggcegi==16?Texture.cekgje:Texture.black`, whose geometry 16 is `cekgje` (halvdl).
NEVER = {("ans:textures/attachable/dim.png", "ans:attachable/halvdl")}

FILES = models_pack.read_pack()


def box_uv(u, v, size):
    w, h, d = size
    return [
        (u + d, v + d, u + d + w, v + d + h),
        (u + d + w + d, v + d, u + d + w + d + w, v + d + h),
        (u, v + d, u + d, v + d + h),
        (u + d + w, v + d, u + d + w + d, v + d + h),
        (u + d, v, u + d + w, v + d),
        (u + d + w, v, u + d + w + w, v + d),
    ]


def faces(geometry, cache={}):
    """The geometry's texture size and its faces' UV rectangles (as src/engine/src/geo.rs)."""
    if geometry not in cache:
        ns, path = geometry.split(":")
        data = FILES.get(f"assets/{ns}/geckolib/models/{path}.geo.json")
        size, out = None, set()
        if data:
            geo = json.loads(data)["minecraft:geometry"][0]
            desc = geo["description"]
            size = desc.get("texture_width", 64), desc.get("texture_height", 64)
            for bone in geo.get("bones", []):
                for cube in bone.get("cubes", []):
                    uv = cube.get("uv", [0, 0])
                    if isinstance(uv, list):
                        found = box_uv(uv[0], uv[1], cube.get("size", [0, 0, 0]))
                    else:
                        found = [
                            (*f["uv"], f["uv"][0] + f["uv_size"][0], f["uv"][1] + f["uv_size"][1])
                            for f in uv.values()
                            if "uv" in f and "uv_size" in f
                        ]
                    for a, b, c, d in found:
                        if (a, b) != (c, d):
                            out.add((min(a, c), min(b, d), max(a, c), max(b, d)))
        cache[geometry] = size, out
    return cache[geometry]


def last(name):
    return str(name).lower().split(".")[-1]


def named(expr, kind, arrays, all_):
    """The bundle's `kind`s (geometry, texture) an expression can name; every one if it names none."""
    expr = str(expr).lower()
    got = set(re.findall(kind + r"\.(\w+)", expr))
    for a in re.findall(r"array\.(\w+)", expr):
        got |= set(arrays.get(a, []))
    return got & all_ or all_


def uses():
    """Texture -> the geometries drawn with it; the same, with those its controllers name but never
    put together with it; and the textures a controller animates the UVs of."""
    use, loose, animated = collections.defaultdict(set), collections.defaultdict(set), set()
    for path, data in FILES.items():
        if "/geckolib/" in path or path.rsplit("/", 1)[1].startswith("_"):
            continue
        b = json.loads(data)
        tex = {k.lower(): v for k, v in (b.get("textures") or {}).items()}
        geo = {k.lower(): v for k, v in (b.get("geometry") or {}).items()}
        for rc in b.get("render_controllers") or []:
            arrays = {}
            for name, list_ in (rc.get("arrays") or {}).items():
                for n, l in list_.items() if isinstance(list_, dict) else [(name, list_)]:
                    arrays[last(n)] = [last(x) for x in l]
            g_expr = str(rc.get("geometry", "geometry.default")).lower()
            for t_expr in map(str, rc.get("textures") or []):
                # `Array.g[i]` with `Array.t[i]`: the pairs of one index.
                g, t = (re.fullmatch(r"array\.(\w+)\[(.*)\]", e) for e in (g_expr, t_expr.lower()))
                pairs = None
                if g and t and g[2] == t[2]:
                    ga, ta = arrays.get(g[1], []), arrays.get(t[1], [])
                    if len(ga) == len(ta):
                        pairs = [(a, x) for a, x in zip(ga, ta) if a in geo and x in tex]
                # `c?Geometry.a:Geometry.b` with `c?Texture.a:Texture.b`: the pairs of one branch.
                shape = lambda e: re.sub(r"\b(geometry|texture)\.\w+", "#", e)
                if not pairs and "array." not in g_expr and shape(g_expr) == shape(t_expr.lower()):
                    both = zip(re.findall(r"geometry\.(\w+)", g_expr), re.findall(r"texture\.(\w+)", t_expr.lower()))
                    pairs = [(a, x) for a, x in both if a in geo and x in tex]
                gs = named(g_expr, "geometry", arrays, set(geo))
                every = [(a, x) for x in named(t_expr, "texture", arrays, set(tex)) for a in gs]
                for a, x in every:
                    loose[tex[x]].add(geo[a])
                for a, x in pairs or every:
                    if (tex[x], geo[a]) not in NEVER:
                        use[tex[x]].add(geo[a])
                    if "uv_anim" in rc:
                        animated.add(tex[x])
    return use, loose, animated


def islands(rects):
    """The rectangles, joined where the box around two is no bigger than both (nor so long that
    it packs badly)."""
    area = lambda r: (r[2] - r[0]) * (r[3] - r[1])
    rects = sorted(rects)
    while True:
        out = []
        for r in rects:
            for i, o in enumerate(out):
                u = min(o[0], r[0]), min(o[1], r[1]), max(o[2], r[2]), max(o[3], r[3])
                fits = max(u[2] - u[0], u[3] - u[1]) <= 130 or u in (o, r)
                if fits and area(u) <= area(o) + area(r):
                    out[i] = u
                    break
            else:
                out.append(r)
        if len(out) == len(rects):
            return out
        rects = sorted(out)


def place(sizes):
    """Shelves, tallest first, at the width that takes the fewest texels: (w, h), positions."""
    order = sorted(range(len(sizes)), key=lambda i: (-sizes[i][1], -sizes[i][0]))
    best = None
    for width in range(max(8, max(w for w, _ in sizes)), MAX_W + 1, 8):
        shelves, at = [], [None] * len(sizes)
        for i in order:
            w, h = sizes[i]
            for s in shelves:
                if s[2] + w <= width:
                    break
            else:
                s = [sum(x[1] for x in shelves), h, 0]
                shelves.append(s)
            at[i] = s[2], s[0]
            s[2] += w
        w, h = max(s[2] for s in shelves), sum(s[1] for s in shelves)
        if h <= MAX_H and (best is None or w * h < best[0]):
            best = w * h, (w, h), at
    return best


def main():
    assert not OUT.exists(), f"{OUT} is there: these textures are cut already"
    sprite = lambda p: "ans:entity/" + p.relative_to(ENTITY).with_suffix("").as_posix()
    use, loose, animated = uses()
    split = json.loads((ANS / "split_textures.json").read_text())
    # Sprites the engine takes from the game's textures by name.
    composed = set(json.loads((ANS / "composites.json").read_text()))
    groups = collections.defaultdict(list)
    parts = []
    for p in sorted(ENTITY.rglob("*.png")):
        name = sprite(p)
        if re.sub(r"__p\d+$", "", name) != name and re.sub(r"__p\d+$", "", name) in split:
            parts.append(p)
            continue
        px = np.array(Image.open(p).convert("RGBA"))
        groups[px.shape, hashlib.sha256(px.tobytes()).digest()].append((name, p, px))

    out, before, after = {}, sum(Image.open(p).width * Image.open(p).height for p in parts), 0
    for group in groups.values():
        name, path, px = group[0]
        h, w = px.shape[:2]
        before += w * h * len(group)
        entry = None
        rects, whole = set(), w * h < MIN_TEXELS and h <= MAX_H
        for n, p, _ in group:
            t = "ans:textures/" + re.sub(r"__(lit|glow)$", "", n.removeprefix("ans:entity/")) + ".png"
            whole |= t in animated or t not in use or n in composed
            for g in loose[t] | use[t]:
                size, found = faces(g)
                for a in found if size else ():
                    # Whole texels, one more all round, at most one past the texture.
                    x0, x1 = (min(max(v, -1), w + 1) for v in (math.floor(a[0] / size[0] * w + 1e-3) - 1, math.ceil(a[2] / size[0] * w - 1e-3) + 1))
                    y0, y1 = (min(max(v, -1), h + 1) for v in (math.floor(a[1] / size[1] * h + 1e-3) - 1, math.ceil(a[3] / size[1] * h - 1e-3) + 1))
                    # In case one of the pairs left out is drawn after all: its faces too, but
                    # for the ones that would keep much of the texture (an item's own 16x16
                    # model over the 1024x1024 one).
                    keep = g in use[t] or size == (w, h) or w * h <= 256 * 256 and (x1 - x0) * (y1 - y0) < w * h / 16
                    if x0 < x1 and y0 < y1 and keep:
                        rects.add((x0, y0, x1, y1))
        if not whole:
            pad = np.pad(px, ((1, 1), (1, 1), (0, 0)), mode="edge")
            seen = [r for r in rects if pad[r[1] + 1 : r[3] + 1, r[0] + 1 : r[2] + 1, 3].any()]
            isl = islands(seen)
            # First a clear texel, for the faces that show nothing.
            placed = place([(1, 1)] + [(r[2] - r[0], r[3] - r[1]) for r in isl])
            if placed and (placed[0] <= w * h * KEEP or h > MAX_H):
                _, (sw, sh), at = placed
                sheet = np.zeros((sh, sw, 4), np.uint8)
                flat = []
                for r, (x, y) in zip(isl, at[1:]):
                    sheet[y : y + r[3] - r[1], x : x + r[2] - r[0]] = pad[r[1] + 1 : r[3] + 1, r[0] + 1 : r[2] + 1]
                    flat += [*r, x, y]
                sheet[sheet[..., 3] == 0] = 0
                entry = {"size": [w, h], "sheet": [sw, sh], "clear": at[0], "rects": flat}
                Image.fromarray(sheet).save(path, optimize=True)
                for r, (x, y) in zip(isl, at[1:]):
                    got, want = sheet[y : y + r[3] - r[1], x : x + r[2] - r[0]], pad[r[1] + 1 : r[3] + 1, r[0] + 1 : r[2] + 1]
                    assert ((got == want).all(-1) | ((got[..., 3] == 0) & (want[..., 3] == 0))).all(), name
        assert entry or h <= MAX_H, f"{name}: {w}x{h} does not fit the atlas"
        after += entry["sheet"][0] * entry["sheet"][1] if entry else w * h
        for n, p, _ in group:
            if n in composed or (n == name and not entry):
                continue
            out[n] = {"sprite": name, **(entry or {})} if n != name else dict(entry)
            if n != name:
                p.unlink()
    for p in parts:
        p.unlink()
    (ANS / "split_textures.json").unlink()
    OUT.write_text(json.dumps(out, separators=(",", ":"), sort_keys=True))
    sheets = sum(1 for n, e in out.items() if "size" in e and "sprite" not in e)
    print(f"{before * 4 / 2**20:.1f} MB of texels to {after * 4 / 2**20:.1f} MB: {sheets} sheets, {len(out) - sheets} doubles, {len(parts)} parts")


main()
