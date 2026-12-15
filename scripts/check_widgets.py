#!/usr/bin/env python3
"""Lint konten bawaan widget & tema (Fase 2').

Cermin ringan dari validator Rust (raa_core::widgets::manifest + theme)
untuk dijalankan tanpa kompilasi — dipakai CI dan kontributor sebelum push.
Dijalankan dari akar repo:

    python3 scripts/check_widgets.py
"""
from __future__ import annotations

import json
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
WIDGETS = ROOT / "widgets"
THEMES = ROOT / "themes"

KNOWN_PERMISSIONS = {"network", "mpris:read", "system:read"}
KNOWN_CONFIG_TYPES = {"string", "number", "boolean"}
MIN_SIZE, MAX_SIZE = 16, 2048
KEBAB = re.compile(r"^[a-z0-9]+(-[a-z0-9]+)*$")
THEME_NAME = re.compile(r"^[a-z0-9]+(-[a-z0-9]+)*$")

problems: list[str] = []


def fail(msg: str) -> None:
    problems.append(msg)


def check_manifest(folder: pathlib.Path) -> None:
    raw_path = folder / "widget.json"
    if not raw_path.is_file():
        fail(f"{folder.name}: widget.json tidak ada")
        return
    try:
        manifest = json.loads(raw_path.read_text(encoding="utf-8"))
    except json.JSONDecodeError as e:
        fail(f"{folder.name}: widget.json bukan JSON valid: {e}")
        return

    for field in ("id", "name", "version", "width", "height"):
        if field not in manifest:
            fail(f"{folder.name}: field wajib '{field}' hilang")

    widget_id = manifest.get("id", "")
    if not KEBAB.fullmatch(str(widget_id)):
        fail(f"{folder.name}: id '{widget_id}' bukan kebab-case")
    if widget_id != folder.name:
        fail(f"{folder.name}: id '{widget_id}' harus sama dengan nama folder")

    for key in ("width", "height"):
        value = manifest.get(key)
        if not isinstance(value, int) or not MIN_SIZE <= value <= MAX_SIZE:
            fail(f"{folder.name}: {key}={value} di luar {MIN_SIZE}..{MAX_SIZE}")

    perms = manifest.get("permissions", [])
    if not isinstance(perms, list):
        fail(f"{folder.name}: permissions harus array")
        return
    for p in perms:
        if p not in KNOWN_PERMISSIONS:
            fail(f"{folder.name}: izin '{p}' tidak dikenal ({sorted(KNOWN_PERMISSIONS)})")

    schema = manifest.get("config_schema", {})
    if not isinstance(schema, dict):
        fail(f"{folder.name}: config_schema harus objek")
        return
    for key, entry in schema.items():
        if not isinstance(entry, dict) or "type" not in entry:
            fail(f"{folder.name}: config_schema[{key}] tanpa 'type'")
            continue
        if entry["type"] not in KNOWN_CONFIG_TYPES:
            fail(f"{folder.name}: config_schema[{key}] tipe '{entry['type']}' tidak dikenal")
        if "default" in entry and entry["default"] is not None:
            ok = {
                "string": lambda v: isinstance(v, str),
                "number": lambda v: isinstance(v, (int, float)) and not isinstance(v, bool),
                "boolean": lambda v: isinstance(v, bool),
            }[entry["type"]](entry["default"])
            if not ok:
                fail(f"{folder.name}: config_schema[{key}] default tidak cocok dengan tipe")

    if not (folder / "index.html").is_file():
        fail(f"{folder.name}: index.html tidak ada (wajib)")


def main() -> int:
    if not WIDGETS.is_dir():
        fail("widgets/ tidak ditemukan di akar repo")
    else:
        found_any = False
        for folder in sorted(WIDGETS.iterdir()):
            if not folder.is_dir():
                continue
            if folder.name.startswith("_"):
                # folder reservasi (_template): struktur tetap harus valid.
                if not (folder / "index.html").is_file():
                    fail(f"{folder.name}: template tanpa index.html")
                if not (folder / "widget.json").is_file():
                    fail(f"{folder.name}: template tanpa widget.json")
                continue
            found_any = True
            check_manifest(folder)
        if not found_any:
            fail("tidak ada widget bawaan sama sekali di widgets/")

    if not THEMES.is_dir():
        fail("themes/ tidak ditemukan di akar repo")
    else:
        for folder in sorted(THEMES.iterdir()):
            if not folder.is_dir():
                continue
            if not THEME_NAME.fullmatch(folder.name):
                fail(f"themes/{folder.name}: nama tema tidak valid")
            if not (folder / "variables.css").is_file():
                fail(f"themes/{folder.name}: variables.css tidak ada")
            if not (folder / "dock.css").is_file():
                fail(f"themes/{folder.name}: dock.css tidak ada")

    if problems:
        print("KONTEN BAWAAN TIDAK LOLOS:")
        for p in problems:
            print(f"  - {p}")
        return 1
    print("OK — semua widget & tema bawaan lolos validasi.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
