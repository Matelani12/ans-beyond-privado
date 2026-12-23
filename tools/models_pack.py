#!/usr/bin/env python3
"""Packs the model, animation and bundle JSON into assets/ans/models.pack, or unpacks it.

Starling's compile server refuses a mod over 64 MB unpacked, and this JSON alone is 78 MB.
The engine reads the pack (src/engine/src/pack.rs); a loose file of the same path wins over it.

  tools/models_pack.py pack      packs the loose files and removes them
  tools/models_pack.py unpack    writes the loose files back and removes the pack

Format, little endian: b"ANSP0001", u32 count, then per file (sorted by path): u16 path length,
path, u32 offset from the end of this table, u32 packed size, u32 size; then raw deflate streams.
"""
import pathlib, struct, sys, zlib

ROOT = pathlib.Path(__file__).resolve().parent.parent
ANS = ROOT / "assets/ans"
PACK = ANS / "models.pack"
MAGIC = b"ANSP0001"


def read_pack():
    data = PACK.read_bytes()
    assert data[:8] == MAGIC
    (count,), at, rows = struct.unpack_from("<I", data, 8), 12, []
    for _ in range(count):
        (n,) = struct.unpack_from("<H", data, at)
        path = data[at + 2 : at + 2 + n].decode()
        at += 2 + n
        rows.append((path, *struct.unpack_from("<III", data, at)))
        at += 12
    out = {}
    for path, off, packed, size in rows:
        out[path] = zlib.decompress(data[at + off : at + off + packed], -15)
        assert len(out[path]) == size
    return out


def pack():
    files = {}
    if PACK.exists():
        files = read_pack()
    loose = [p for d in ("attachable", "entity", "geckolib") for p in (ANS / d).rglob("*.json")]
    files.update((p.relative_to(ROOT).as_posix(), p.read_bytes()) for p in loose)
    table, parts, at = b"", [], 0
    for path in sorted(files, key=str.encode):
        c = zlib.compressobj(9, zlib.DEFLATED, -15, 9)
        z = c.compress(files[path]) + c.flush()
        name = path.encode()
        table += struct.pack("<H", len(name)) + name + struct.pack("<III", at, len(z), len(files[path]))
        at += len(z)
        parts.append(z)
    PACK.write_bytes(MAGIC + struct.pack("<I", len(files)) + table + b"".join(parts))
    assert read_pack() == files
    for p in loose:
        p.unlink()
    print(len(files), "files,", PACK.stat().st_size, "bytes")


def unpack():
    for path, data in read_pack().items():
        to = ROOT / path
        to.parent.mkdir(parents=True, exist_ok=True)
        to.write_bytes(data)
    PACK.unlink()


if __name__ == "__main__":
    {"pack": pack, "unpack": unpack}[sys.argv[1]]()
