#!/usr/bin/env python3
"""Render the raster icons from the SVG application icon.

Writes, from `packaging/linux/io.github.aufkrawall.Taskman.svg`:

  crates/tm-app/assets/icon_64.raw  64x64 RGBA: window, tray and installer
  crates/tm-app/assets/icon.ico     Windows icon, PNG entries
  crates/tm-app/assets/app.res      the same icon as a linkable resource

Needs `rsvg-convert` (librsvg). The .ico and .res are written here directly, so
no Windows SDK is involved. Run it after changing the SVG and commit the result.
"""

from __future__ import annotations

import struct
import subprocess
import zlib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SVG = ROOT / "packaging" / "linux" / "io.github.aufkrawall.Taskman.svg"
ASSETS = ROOT / "crates" / "tm-app" / "assets"
SIZES = (16, 32, 48, 64, 128, 256)
RT_ICON, RT_GROUP_ICON = 3, 14


def png(size: int) -> bytes:
    return subprocess.run(
        ["rsvg-convert", "-w", str(size), "-h", str(size), str(SVG)],
        check=True,
        capture_output=True,
    ).stdout


def rgba(data: bytes) -> bytes:
    """Decode the 8-bit RGBA, non-interlaced PNG rsvg-convert writes."""
    pos, idat, width, height = 8, b"", 0, 0
    while pos < len(data):
        length, kind = struct.unpack(">I4s", data[pos : pos + 8])
        chunk = data[pos + 8 : pos + 8 + length]
        if kind == b"IHDR":
            width, height, depth, color, _, _, interlace = struct.unpack(">IIBBBBB", chunk)
            if (depth, color, interlace) != (8, 6, 0):
                raise SystemExit("expected an 8-bit RGBA PNG")
        elif kind == b"IDAT":
            idat += chunk
        pos += 12 + length
    raw, stride = zlib.decompress(idat), width * 4
    out, previous = bytearray(), bytearray(stride)
    for y in range(height):
        start = y * (stride + 1)
        mode, line = raw[start], bytearray(raw[start + 1 : start + 1 + stride])
        for i in range(stride):
            a = line[i - 4] if i >= 4 else 0
            b, c = previous[i], previous[i - 4] if i >= 4 else 0
            if mode == 1:
                line[i] = (line[i] + a) & 0xFF
            elif mode == 2:
                line[i] = (line[i] + b) & 0xFF
            elif mode == 3:
                line[i] = (line[i] + (a + b) // 2) & 0xFF
            elif mode == 4:
                p = a + b - c
                pa, pb, pc = abs(p - a), abs(p - b), abs(p - c)
                line[i] = (line[i] + (a if pa <= pb and pa <= pc else b if pb <= pc else c)) & 0xFF
        out += line
        previous = line
    return bytes(out)


def directory(images: list[tuple[int, bytes]], last: list[bytes]) -> bytes:
    """ICONDIR / GRPICONDIR; `last` is the per-entry tail that differs."""
    out = struct.pack("<HHH", 0, 1, len(images))
    for (size, data), tail in zip(images, last):
        side = 0 if size == 256 else size
        out += struct.pack("<BBBBHHI", side, side, 0, 0, 1, 32, len(data)) + tail
    return out


def ico(images: list[tuple[int, bytes]]) -> bytes:
    offset = 6 + 16 * len(images)
    offsets = []
    for _, data in images:
        offsets.append(struct.pack("<I", offset))
        offset += len(data)
    return directory(images, offsets) + b"".join(data for _, data in images)


def resource(kind: int, name: int, data: bytes, flags: int) -> bytes:
    header = struct.pack(
        "<IIHHHHIHHII", len(data), 32, 0xFFFF, kind, 0xFFFF, name, 0, flags, 0x0409, 0, 0
    )
    return header + data + b"\0" * (-len(data) % 4)


def res(images: list[tuple[int, bytes]]) -> bytes:
    empty = struct.pack("<IIHHHHIHHII", 0, 32, 0xFFFF, 0, 0xFFFF, 0, 0, 0, 0, 0, 0)
    ids = [struct.pack("<H", i) for i in range(1, len(images) + 1)]
    out = empty + b"".join(
        resource(RT_ICON, i, data, 0x1010) for i, (_, data) in enumerate(images, 1)
    )
    return out + resource(RT_GROUP_ICON, 1, directory(images, ids), 0x1030)


def main() -> None:
    images = [(size, png(size)) for size in SIZES]
    (ASSETS / "icon_64.raw").write_bytes(rgba(png(64)))
    (ASSETS / "icon.ico").write_bytes(ico(images))
    (ASSETS / "app.res").write_bytes(res(images))
    print(f"icons written to {ASSETS.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
