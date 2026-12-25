#!/usr/bin/env python3
"""Packs the model, animation and bundle JSON into assets/ans/models.pack and models/, or unpacks it.

Starling's compile server refuses a mod over 64 MB unpacked, and this JSON alone is 78 MB.
The engine reads the pack (src/engine/src/pack.rs); a loose file of the same path wins over it.

  tools/models_pack.py pack      packs the loose files and removes them
  tools/models_pack.py unpack    writes the loose files back and removes the pack

Format, little endian: models.pack is b"ANSP0002", u32 count, then per file (sorted by path): u16
path length, path, u16 piece, u32 offset in the piece, u32 packed size, u32 size; the pieces,
models/<nn>.pack, are raw deflate streams, about PIECE bytes of them each, so that the game reads
only what it draws.
"""
import pathlib, shutil, struct, sys, zlib

ROOT = pathlib.Path(__file__).resolve().parent.parent
ANS = ROOT / "assets/ans"
PACK = ANS / "models.pack"
PIECES = ANS / "models"
PIECE = 256 << 10
MAGIC = b"ANSP0002"


def read_pack():
    data = PACK.read_bytes()
    old = data[:8] == b"ANSP0001"  # one file, the streams after the table
    assert old or data[:8] == MAGIC
    (count,), at, rows = struct.unpack_from("<I", data, 8), 12, []
    row = "<III" if old else "<HIII"
    for _ in range(count):
        (n,) = struct.unpack_from("<H", data, at)
        path = data[at + 2 : at + 2 + n].decode()
        at += 2 + n
        rows.append((path, *(0,) * old, *struct.unpack_from(row, data, at)))
        at += struct.calcsize(row)
    pieces = [data[at:]] if old else [p.read_bytes() for p in sorted(PIECES.glob("*.pack"))]
    out = {}
    for path, piece, off, packed, size in rows:
        out[path] = zlib.decompress(pieces[piece][off : off + packed], -15)
        assert len(out[path]) == size
    return out


def pack():
    files = {}
    if PACK.exists():
        files = read_pack()
    loose = [p for d in ("attachable", "entity", "geckolib") for p in (ANS / d).rglob("*.json")]
    files.update((p.relative_to(ROOT).as_posix(), p.read_bytes()) for p in loose)
    table, pieces = b"", [b""]
    for path in sorted(files, key=str.encode):
        c = zlib.compressobj(9, zlib.DEFLATED, -15, 9)
        z = c.compress(files[path]) + c.flush()
        if pieces[-1] and len(pieces[-1]) + len(z) > PIECE:
            pieces.append(b"")
        name = path.encode()
        table += struct.pack("<H", len(name)) + name + struct.pack("<HIII", len(pieces) - 1, len(pieces[-1]), len(z), len(files[path]))
        pieces[-1] += z
    assert len(pieces) <= 100  # two digits, in order by name
    shutil.rmtree(PIECES, ignore_errors=True)
    PIECES.mkdir()
    for i, piece in enumerate(pieces):
        (PIECES / f"{i:02}.pack").write_bytes(piece)
    PACK.write_bytes(MAGIC + struct.pack("<I", len(files)) + table)
    assert read_pack() == files
    for p in loose:
        p.unlink()
    print(len(files), "files,", PACK.stat().st_size, "bytes and", len(pieces), "pieces,", sum(map(len, pieces)), "bytes")


def unpack():
    for path, data in read_pack().items():
        to = ROOT / path
        to.parent.mkdir(parents=True, exist_ok=True)
        to.write_bytes(data)
    PACK.unlink()
    shutil.rmtree(PIECES, ignore_errors=True)


if __name__ == "__main__":
    {"pack": pack, "unpack": unpack}[sys.argv[1]]()
