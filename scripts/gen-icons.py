#!/usr/bin/env python3
"""Generate the PoKo tray icon + bundle icons (simple, dependency-free PNG).

The pill shape echoes the Idle state of the Island. RGBA, so it also proves
transparency end-to-end.
"""
import struct
import zlib
import os

BASE = os.path.join(os.path.dirname(__file__), "..", "src-tauri", "icons")
os.makedirs(BASE, exist_ok=True)

def make_png(size: int, path: str) -> None:
    # Draw a rounded "pill" on transparent background, PoKo accent color.
    W = H = size
    # pill: rounded rect covering 25%..75% width, 38%..62% height
    x0, x1 = int(W * 0.25), int(W * 0.75)
    y0, y1 = int(H * 0.38), int(H * 0.62)
    r = (y1 - y0) // 2  # full pill radius

    def inside(x: int, y: int) -> bool:
        # rounded rectangle test
        if x0 + r <= x <= x1 - r and y0 <= y <= y1:
            return True
        if x0 <= x < x0 + r:
            cx = x0 + r
        elif x1 - r < x <= x1:
            cx = x1 - r
        else:
            return False
        cy0, cy1 = y0 + r, y1 - r
        if y0 <= y <= y1:
            if cy0 <= y <= cy1:
                return True
            cy = cy0 if y < cy0 else cy1
            return (x - cx) ** 2 + (y - cy) ** 2 <= r * r
        return False

    rows = []
    color = (245, 160, 172, 255)  # PoKo pink accent
    for y in range(H):
        row = bytearray([0])  # filter type 0
        for x in range(W):
            if inside(x, y):
                row += bytes(color)
            else:
                row += bytes((0, 0, 0, 0))
        rows.append(bytes(row))

    def chunk(tag: bytes, data: bytes) -> bytes:
        c = struct.pack(">I", len(data)) + tag + data
        return c + struct.pack(">I", zlib.crc32(tag + data) & 0xFFFFFFFF)

    ihdr = struct.pack(">IIBBBBB", W, H, 8, 6, 0, 0, 0)
    png = b"\x89PNG\r\n\x1a\n"
    png += chunk(b"IHDR", ihdr)
    png += chunk(b"IDAT", zlib.compress(b"".join(rows), 9))
    png += chunk(b"IEND", b"")
    with open(path, "wb") as f:
        f.write(png)
    print(f"wrote {path} ({size}x{size}, {len(png)} bytes)")

make_png(512, os.path.join(BASE, "icon.png"))
make_png(32, os.path.join(BASE, "32x32.png"))
make_png(128, os.path.join(BASE, "128x128.png"))
