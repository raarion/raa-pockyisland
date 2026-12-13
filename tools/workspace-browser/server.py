#!/usr/bin/env python3
"""Penjelajah Workspace Langit — server stdlib untuk menelusuri, melihat, dan
mengunduh isi workspace sandbox (/home/user) dari browser.

Tanpa dependensi eksternal. Jalankan:
    python3 tools/workspace-browser/server.py --port 8080
    RAA_BROWSE_PORT=8080 python3 tools/workspace-browser/server.py

Perubahan penting dibanding versi awal (lihat CHANGELOG di USAGE.md):
  * Presisi: hanya membuang artefak build/cache yang benar-benar berat.
    Folder proyek seperti .github/ dan berkas .gitignore TIDAK lagi hilang,
    sehingga ZIP folder tetap utuh sebagai repository.
  * Pratinjau teks/markdown/gambar langsung di browser, dengan penyorotan
    ukuran berkas yang aman.
  * Pencarian nama berkas lintas-folder.
  * Gerbang keamanan opsional (token) karena server mendengarkan 0.0.0.0.
  * Perlindungan anti path-traversal yang diuji, termasuk symlink keluar ROOT.

Sifat: baca-saja. Server ini tidak pernah menulis, menghapus, atau mengubah
berkas apa pun di workspace.
"""

from __future__ import annotations

import argparse
import hashlib
import html
import io
import json
import mimetypes
import os
import posixpath
import re
import secrets
import time
import urllib.parse
import zipfile
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from typing import Any, Iterable

# ---------------------------------------------------------------------------
# Konfigurasi
# ---------------------------------------------------------------------------

ROOT = os.path.realpath(os.environ.get("RAA_BROWSE_ROOT", "/home/user"))
DEFAULT_PORT = int(os.environ.get("RAA_BROWSE_PORT", "8080"))
BIND = os.environ.get("RAA_BROWSE_BIND", "0.0.0.0")
ACCESS_TOKEN = os.environ.get("RAA_BROWSE_TOKEN", "").strip()
APP_NAME = "Penjelajah Workspace Langit"
APP_VERSION = "2.1.0"

MAX_PREVIEW_BYTES = 2 * 1024 * 1024      # 2 MiB — batas pratinjau teks
MAX_DOWNLOAD_BYTES = 512 * 1024 * 1024   # 512 MiB — batas unduhan langsung
MAX_ZIP_INPUT_BYTES = 1024 * 1024 * 1024 # 1 GiB — batas total isi ZIP
MAX_ZIP_ENTRIES = 20000                  # batas entri ZIP

# Artefak build & cache yang benar-benar berat. Folder proyek (.github,
# .vscode) sengaja TIDAK ada di sini.
# Hanya artefak yang tidak pernah berisi konten yang dimaksud pengguna.
# Nama seperti dist/, build/, out/ TIDAK dimasukkan: di banyak proyek itu
# justru folder hasil rilis yang ingin diunduh.
SKIP_DIRS = {
    "target", "node_modules", "__pycache__", ".venv", "venv",
    ".mypy_cache", ".pytest_cache", ".ruff_cache",
    ".next", ".nuxt", ".svelte-kit", ".turbo", ".vite",
    ".parcel-cache", ".tox", ".nox", ".output", ".playwright-cli",
}
# Direktori tersembunyi yang tetap ditampilkan (bernilai bagi sebuah repo).
HIDDEN_KEEP = {".github", ".vscode", ".devcontainer", ".githooks", ".editorconfig"}

# "Home" toolchain di akar workspace: besar (ratusan MB) dan tidak pernah
# merupakan isi proyek. Hanya dilewati pada kedalaman 0; kalau muncul di dalam
# sebuah proyek (mis. proj/.cargo/config.toml) tetap ditampilkan.
HEAVY_HOME_DIRS = {
    ".cargo", ".rustup", ".local", ".cache", ".npm", ".config", ".arena",
    ".git", ".playwright-cli", ".nvm", ".gradle", ".m2", ".conda", ".pyenv",
}

TEXT_EXT = {
    ".md", ".markdown", ".txt", ".rst", ".log", ".csv", ".tsv",
    ".rs", ".toml", ".lock", ".json", ".jsonc", ".yaml", ".yml",
    ".py", ".sh", ".bash", ".zsh", ".fish",
    ".ts", ".tsx", ".js", ".jsx", ".mjs", ".cjs", ".vue", ".svelte",
    ".html", ".htm", ".css", ".scss", ".sass", ".less", ".xml", ".svg",
    ".c", ".h", ".cpp", ".hpp", ".go", ".java", ".kt", ".rb", ".php",
    ".sql", ".ini", ".cfg", ".conf", ".env", ".gitignore", ".gitattributes",
    ".desktop", ".service", ".patch", ".diff", "", "dockerfile", "makefile",
}
IMAGE_EXT = {".png", ".jpg", ".jpeg", ".gif", ".webp", ".svg", ".bmp", ".ico"}
AUDIO_EXT = {".mp3", ".wav", ".ogg", ".opus", ".flac", ".m4a"}
PDF_EXT = {".pdf"}

LANGUAGE_BY_EXT = {
    ".rs": "rust", ".toml": "toml", ".ts": "typescript", ".tsx": "typescript",
    ".js": "javascript", ".mjs": "javascript", ".json": "json", ".sh": "bash",
    ".py": "python", ".md": "markdown", ".yml": "yaml", ".yaml": "yaml",
    ".css": "css", ".html": "html", ".xml": "xml", ".svg": "xml", ".c": "c",
    ".cpp": "cpp", ".go": "go", ".java": "java", ".sql": "sql",
}


# ---------------------------------------------------------------------------
# Utilitas
# ---------------------------------------------------------------------------

def human(n: float) -> str:
    """Format byte menjadi satuan yang mudah dibaca."""
    step = 1024.0
    for unit in ("B", "KB", "MB", "GB", "TB"):
        if n < step or unit == "TB":
            return f"{int(n)} {unit}" if unit == "B" else f"{n:.1f} {unit}"
        n /= step
    return f"{n:.1f} TB"


def safe(rel: str) -> str | None:
    """Rel path → path absolut yang dijamin berada di dalam ROOT.

    Menolak traversal ('../'), path absolut, dan symlink yang menunjuk keluar.
    Mengembalikan None bila tidak aman.
    """
    if rel is None:
        return None
    rel = urllib.parse.unquote(rel).lstrip("/")
    if "\x00" in rel:
        return None
    full = os.path.realpath(os.path.join(ROOT, rel))
    if full != ROOT and not full.startswith(ROOT + os.sep):
        return None
    return full


def rel_of(full: str) -> str:
    return os.path.relpath(full, ROOT).replace(os.sep, "/").lstrip("./")


def should_skip_dir(name: str, rel: str, show_hidden: bool, depth: int = 0) -> bool:
    """Aturan satu tempat untuk semua keputusan 'lewati folder ini?'."""
    if name in SKIP_DIRS:
        return True
    if depth == 0 and name in HEAVY_HOME_DIRS:
        return True
    if name.startswith("."):
        if name in HIDDEN_KEEP:
            return False
        return not show_hidden
    return False


def is_text_like(path: str) -> bool:
    ext = os.path.splitext(path)[1].lower()
    if ext in TEXT_EXT:
        return True
    base = os.path.basename(path).lower()
    return base in {"makefile", "dockerfile", "license", "readme", "changelog"}


def language_for(path: str) -> str:
    return LANGUAGE_BY_EXT.get(os.path.splitext(path)[1].lower(), "plain")


def read_text_head(path: str, limit: int = MAX_PREVIEW_BYTES) -> tuple[str, bool]:
    """Baca sampai `limit` byte. Mengembalikan (teks, terpotong?)."""
    size = os.path.getsize(path)
    with open(path, "rb") as fh:
        raw = fh.read(limit)
    # Tolak berkas biner yang menyamar berekstensi teks.
    if b"\x00" in raw[:8192]:
        raise ValueError("biner")
    return raw.decode("utf-8", errors="replace"), size > limit


# ---------------------------------------------------------------------------
# Pohon berkas
# ---------------------------------------------------------------------------

def build_tree(rel: str = "", show_hidden: bool = True, depth: int = 0) -> list[dict]:
    """Daftar rekursif (folder dulu, lalu file; alfabetis).

    `show_hidden=True` menampilkan juga folder tersembunyi yang bukan artefak
    build — penting agar .github/ dan .gitignore terlihat dan ikut ter-ZIP.
    """
    full = safe(rel)
    if full is None or not os.path.isdir(full):
        return []
    if depth > 24:  # pengaman terhadap symlink melingkar
        return []
    dirs: list[dict] = []
    files: list[dict] = []
    try:
        entries = sorted(os.scandir(full), key=lambda e: (not e.is_dir(), e.name.lower()))
    except OSError:
        return []

    for e in entries:
        if should_skip_dir(e.name, rel, show_hidden, depth):
            continue
        child_rel = posixpath.join(rel, e.name) if rel else e.name
        try:
            if e.is_symlink():
                target = os.path.realpath(e.path)
                inside = target == ROOT or target.startswith(ROOT + os.sep)
                files.append({
                    "name": e.name, "rel": child_rel, "type": "symlink",
                    "size": 0, "inside": inside,
                    "target": os.path.relpath(target, ROOT) if inside else "(luar workspace)",
                })
                continue
            if e.is_dir(follow_symlinks=False):
                kids = build_tree(child_rel, show_hidden, depth + 1)
                dirs.append({
                    "name": e.name, "rel": child_rel, "type": "dir",
                    "size": 0, "children": kids, "count": len(kids),
                })
            elif e.is_file(follow_symlinks=False):
                st = e.stat(follow_symlinks=False)
                files.append({
                    "name": e.name, "rel": child_rel, "type": "file",
                    "size": st.st_size, "mtime": int(st.st_mtime),
                })
        except OSError:
            continue
    return dirs + files


def tree_stats(nodes: Iterable[dict]) -> tuple[int, int, int]:
    """(jumlah_file, total_byte, jumlah_folder)."""
    files = size = dirs = 0
    for n in nodes:
        if n["type"] == "file":
            files += 1
            size += n.get("size", 0)
        elif n["type"] == "dir":
            dirs += 1
            f, s, d = tree_stats(n.get("children", []))
            files += f
            size += s
            dirs += d
    return files, size, dirs


def search_nodes(nodes: Iterable[dict], needle: str, limit: int = 200) -> list[dict]:
    """Pencarian substring pada nama berkas/folder (tanpa peduli huruf besar)."""
    needle = needle.lower()
    out: list[dict] = []

    def walk(items: Iterable[dict]) -> None:
        for n in items:
            if len(out) >= limit:
                return
            if needle in n["name"].lower():
                out.append({"name": n["name"], "rel": n["rel"], "type": n["type"],
                            "size": n.get("size", 0)})
            if n["type"] == "dir":
                walk(n.get("children", []))

    walk(nodes)
    return out


# ---------------------------------------------------------------------------
# ZIP
# ---------------------------------------------------------------------------

def zip_dir(rel: str, include_hidden: bool = True,
            include_build: bool = False) -> tuple[io.BytesIO, dict] | None:
    """ZIP sebuah folder. Mengembalikan (buffer, metadata) atau None.

    Default: menyertakan folder proyek tersembunyi (.github, .vscode) dan
    berkas titik (.gitignore) supaya hasilnya tetap utuh sebagai repository,
    tetapi tetap membuang artefak build/cache yang berat.
    """
    full = safe(rel)
    if full is None or not os.path.isdir(full):
        return None

    buf = io.BytesIO()
    base = os.path.basename(full.rstrip(os.sep)) or "folder"
    entries = skipped = 0
    total = 0
    truncated = False

    with zipfile.ZipFile(buf, "w", zipfile.ZIP_DEFLATED, compresslevel=6) as z:
        for cur, subdirs, filenames in os.walk(full):
            # Kedalaman relatif terhadap folder yang di-zip.
            depth = 0 if cur == full else os.path.relpath(cur, full).count(os.sep) + 1
            keep = []
            for d in sorted(subdirs):
                if d in SKIP_DIRS and not include_build:
                    skipped += 1
                    continue
                if depth == 0 and d in HEAVY_HOME_DIRS:
                    skipped += 1
                    continue
                if d.startswith(".") and d not in HIDDEN_KEEP and not include_hidden:
                    skipped += 1
                    continue
                keep.append(d)
            subdirs[:] = keep

            for fn in sorted(filenames):
                if fn.startswith(".") and fn not in {".gitignore", ".gitattributes",
                                                     ".editorconfig", ".env.example"}:
                    if not include_hidden:
                        skipped += 1
                        continue
                p = os.path.join(cur, fn)
                if os.path.islink(p) and not os.path.exists(p):
                    continue
                try:
                    size = os.path.getsize(p)
                except OSError:
                    continue
                if entries >= MAX_ZIP_ENTRIES or total + size > MAX_ZIP_INPUT_BYTES:
                    truncated = True
                    break
                arc = posixpath.join(base, os.path.relpath(p, full).replace(os.sep, "/"))
                try:
                    z.write(p, arc)
                    entries += 1
                    total += size
                except OSError:
                    skipped += 1
            if truncated:
                break

    buf.seek(0)
    return buf, {
        "entries": entries, "skipped": skipped,
        "raw_bytes": total, "zip_bytes": buf.getbuffer().nbytes,
        "truncated": truncated, "base": base,
    }


# ---------------------------------------------------------------------------
# HTML
# ---------------------------------------------------------------------------

PAGE = """<!doctype html>
<html lang="id">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>__APP_NAME__</title>
<style>
  :root{--bg:#0f1116;--panel:#171a21;--panel2:#1d212a;--line:#272d38;--fg:#e7e9ef;
        --dim:#8d95a7;--acc:#f5c542;--blue:#5aa9ff;--green:#5bd68a;--red:#ff6b6b;}
  *{box-sizing:border-box}
  body{margin:0;background:var(--bg);color:var(--fg);
       font:14px/1.55 ui-sans-serif,system-ui,"Segoe UI",sans-serif}
  a{color:var(--blue);text-decoration:none}
  header{padding:16px 22px;border-bottom:1px solid var(--line);
         background:linear-gradient(180deg,#171b23,#12151b);position:sticky;top:0;z-index:20}
  h1{margin:0;font-size:17px;letter-spacing:.3px;font-weight:650}
  h1 span{color:var(--acc)}
  .meta{color:var(--dim);font-size:12px;margin-top:5px}
  .meta b{color:var(--fg);font-weight:600}
  .toolbar{display:flex;gap:8px;flex-wrap:wrap;margin-top:12px;align-items:center}
  input[type=search]{flex:1;min-width:200px;padding:7px 11px;border-radius:8px;
    border:1px solid var(--line);background:#0c0e13;color:var(--fg);font-size:13px}
  input[type=search]:focus{outline:none;border-color:var(--acc)}
  .chip{font-size:12px;color:var(--dim);border:1px solid var(--line);
        border-radius:20px;padding:3px 10px}
  .chip b{color:var(--green)}
  main{padding:14px 18px 80px;max-width:1100px;margin:0 auto}
  ul{list-style:none;margin:0;padding:0}
  .row{display:flex;align-items:center;gap:8px;padding:6px 10px;border-radius:8px;flex-wrap:wrap}
  .row:hover{background:var(--panel)}
  .ico{width:18px;text-align:center;flex:none;opacity:.9}
  .name{flex:1;min-width:150px;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
  .name a{color:inherit}
  .name a:hover{color:var(--blue)}
  .size{color:var(--dim);font-size:12px;flex:none;font-variant-numeric:tabular-nums}
  .btn{flex:none;font-size:12px;padding:3px 9px;border-radius:6px;border:1px solid var(--line);
       background:#1b2029;color:var(--fg);cursor:pointer;text-decoration:none;white-space:nowrap}
  .btn:hover{border-color:var(--acc);color:var(--acc)}
  .btn.primary{border-color:#2f6b4a;background:#16241c;color:var(--green)}
  details{margin-left:12px}
  details>summary{list-style:none;cursor:pointer}
  details>summary::-webkit-details-marker{display:none}
  .tree{border-left:1px dashed var(--line);margin-left:18px;padding-left:5px}
  .hint{color:var(--dim);font-size:12px;margin:8px 4px 14px}
  .empty{color:var(--dim);font-style:italic;padding:14px}
  footer{color:var(--dim);font-size:11px;text-align:center;padding:20px}
  #toast{position:fixed;bottom:20px;left:50%;transform:translateX(-50%);
         background:#20452f;color:#d8ffe7;border:1px solid #2f6b4a;
         padding:8px 18px;border-radius:20px;font-size:13px;opacity:0;
         transition:opacity .22s;pointer-events:none;z-index:50}
  #toast.show{opacity:1}
  .notice{margin-top:10px;padding:9px 12px;border:1px solid #4a3d13;border-radius:8px;
          background:#241f0f;color:#e8d9a0;font-size:12.5px}
  .notice code{background:#15181f;padding:1px 6px;border-radius:4px;color:var(--acc);
               word-break:break-all}
  .warn{color:var(--red)}
  .dlbox{margin-top:12px;border:1px solid var(--line);border-radius:10px;background:#12151b;padding:12px 14px}
  .dlbox h2{margin:0 0 8px;font-size:13px;font-weight:650;color:var(--fg)}
  .dlbox .row2{display:flex;gap:8px;flex-wrap:wrap;align-items:center}
  .dlbox input{flex:1;min-width:180px;padding:7px 10px;border-radius:8px;border:1px solid var(--line);
               background:#0b0d12;color:var(--fg);font:12.5px/1.4 ui-monospace,monospace}
  .dlbox .small{color:var(--dim);font-size:11.5px;margin-top:7px;line-height:1.55}
  .badge{font-size:11px;border-radius:20px;padding:2px 9px;border:1px solid var(--line)}
  .badge.blocked{border-color:#6b3a3a;background:#2a1616;color:#ff9b9b}
  .badge.ok{border-color:#2f6b4a;background:#16241c;color:var(--green)}
</style>
</head>
<body>
<header>
  <h1>🗂 <span>__APP_NAME__</span></h1>
  <div class="meta" id="meta">memuat…</div>
  <div class="meta" id="pub" hidden></div>
  <div class="toolbar">
    <input type="search" id="q" placeholder="Cari nama berkas di seluruh workspace…" autocomplete="off">
    <span class="chip">v__APP_VERSION__</span>
    <button class="btn" id="reload" title="Muat ulang pohon berkas">↻ muat ulang</button>
  </div>
  <div class="dlbox" id="dlbox">
    <h2>↧ Cara mengunduh dari sandbox ini
      <span class="badge" id="ctxbadge">memeriksa…</span></h2>
    <div class="row2">
      <input id="curlcmd" readonly value="memuat…">
      <button class="btn" id="copycurl">📋 salin</button>
      <button class="btn" id="relaybtn">⇄ mode relay</button>
      <a class="btn" id="openlink" href="#" target="_blank" rel="noopener">↗ tab baru</a>
    </div>
    <div class="small" id="ctxhelp"></div>
  </div>
</header>
<main>
  <div class="hint" id="hint">
    Klik nama berkas untuk <b>pratinjau</b> · <b>⤓</b> unduh · <b>ZIP</b> unduh folder
    (tanpa <code>target/</code>, <code>node_modules/</code>, cache — tetapi
    <code>.github/</code> dan <code>.gitignore</code> tetap ikut)
  </div>
  <ul id="root"></ul>
  <ul id="results" hidden></ul>
  <footer>Diproses lokal di sandbox · baca-saja · tanpa pelacak</footer>
</main>
<div id="toast"></div>
<script>
const $ = (id) => document.getElementById(id);
function human(n){const u=["B","KB","MB","GB","TB"];let i=0;while(n>=1024&&i<4){n/=1024;i++}
  return (i===0?n:n.toFixed(1))+" "+u[i];}
function toast(msg){const t=$("toast");t.textContent=msg;t.classList.add("show");
  clearTimeout(t._h);t._h=setTimeout(()=>t.classList.remove("show"),1700);}
function copy(text,btn){
  const done=()=>{toast("Tautan disalin ✓");
    if(btn){const o=btn.textContent;btn.textContent="✓";btn.classList.add("primary");
      setTimeout(()=>{btn.textContent=o;btn.classList.remove("primary");},1200);}};
  const fallback=()=>{const ta=document.createElement("textarea");ta.value=text;
    document.body.appendChild(ta);ta.select();
    try{document.execCommand("copy");done();}catch(e){window.prompt("Salin manual:",text);}
    document.body.removeChild(ta);};
  if(navigator.clipboard&&navigator.clipboard.writeText){
    navigator.clipboard.writeText(text).then(done).catch(fallback);
  } else fallback();
}
const dl  = (rel) => "/download/" + encodeURI(rel);
const zip = (rel) => "/zip/" + encodeURI(rel);
const view = (rel) => "/view/" + encodeURI(rel);

function fileRow(f){
  const li=document.createElement("li");
  const icon = f.type==="symlink" ? "🔗" : "📄";
  const sym  = f.type==="symlink"
    ? `<span class="size ${f.inside?"":"warn"}">→ ${f.target}</span>` : "";
  li.innerHTML=`<div class="row"><span class="ico">${icon}</span>
    <span class="name"><a href="${view(f.rel)}" target="_blank">${f.name}</a></span>
    ${sym}<span class="size">${f.type==="symlink"?"":human(f.size)}</span>
    <a class="btn" href="${dl(f.rel)}" download>⤓ unduh</a>
    <a class="btn" href="/export/${encodeURI(f.rel)}" target="_blank" title="Halaman ekspor — tetap bekerja bila unduhan diblokir">⇧ ekspor</a>
    <a class="btn" href="${view(f.rel)}" target="_blank">👁 lihat</a>
    <button class="btn" data-copy="${dl(f.rel)}">📋</button></div>`;
  li.querySelector("[data-copy]").onclick=e=>copy(location.origin+dl(f.rel),e.currentTarget);
  return li;
}
function dirNode(d){
  const det=document.createElement("details");
  det.open = !d.rel.includes("/");
  const sum=document.createElement("summary");
  sum.innerHTML=`<div class="row"><span class="ico">📁</span>
    <span class="name"><b>${d.name}/</b></span>
    <span class="size">${d.count} item</span>
    <a class="btn primary" href="${zip(d.rel)}" download>⤓ ZIP</a>
    <button class="btn" data-copy="${zip(d.rel)}">📋</button>
    <button class="btn" data-curl="${d.rel}" title="Salin perintah curl untuk folder ini">curl</button></div>`;
  sum.querySelector("[data-copy]").onclick=e=>copy(location.origin+zip(d.rel),e.currentTarget);
  sum.querySelector("[data-curl]").onclick=e=>copy(curlFor(d.rel),e.currentTarget);
  det.appendChild(sum);
  const wrap=document.createElement("div"); wrap.className="tree";
  const ul=document.createElement("ul");
  d.children.forEach(c=>ul.appendChild(c.type==="dir"?dirNode(c):fileRow(c)));
  wrap.appendChild(ul); det.appendChild(wrap);
  return det;
}
function renderRoot(t){
  const ul=$("root"); ul.textContent="";
  if(!t.tree.length){ul.innerHTML='<li class="empty">Workspace kosong.</li>';return;}
  t.tree.forEach(c=>ul.appendChild(c.type==="dir"?dirNode(c):fileRow(c)));
  $("meta").innerHTML=`Akar: <b>${t.root}</b> · <b>${t.files}</b> berkas ·
    <b>${t.dirs}</b> folder · <b>${human(t.bytes)}</b> (tanpa artefak build &amp; cache)`;
  const pub=$("pub");
  if(pub){const o=baseOrigin(); if(o){pub.hidden=false; pub.innerHTML="Origin aktif: <b>"+o+"</b>";}}
}
let TREE=null;
function load(){
  $("meta").textContent="memuat…";
  fetch("/api/tree").then(r=>r.json()).then(t=>{TREE=t;renderRoot(t);})
    .catch(e=>{
      $("meta").innerHTML = '<span class="warn">Gagal memuat pohon berkas: '
        + e.message + '</span> — jika ini berjalan di dalam pratinjau, buka halaman '
        + 'ini di tab baru atau gunakan perintah curl di panel atas.';
    });
}
function runSearch(needle){
  const box=$("results"), root=$("root");
  if(!needle){box.hidden=true;box.textContent="";root.hidden=false;$("hint").hidden=false;return;}
  const out=[];
  (function walk(items){
    for(const n of items){
      if(out.length>=300) return;
      if(n.name.toLowerCase().includes(needle)) out.push(n);
      if(n.type==="dir"&&n.children) walk(n.children);
    }
  })(TREE?TREE.tree:[]);
  root.hidden=true;$("hint").hidden=true;box.hidden=false;box.textContent="";
  if(!out.length){box.innerHTML='<li class="empty">Tidak ada yang cocok.</li>';return;}
  out.forEach(n=>{
    const li=document.createElement("li");
    const dir=n.type==="dir";
    li.innerHTML=`<div class="row"><span class="ico">${dir?"📁":"📄"}</span>
      <span class="name">${dir?`<a href="${zip(n.rel)}" download>${n.rel}/</a>`
                              :`<a href="${view(n.rel)}" target="_blank">${n.rel}</a>`}</span>
      <span class="size">${dir?"":human(n.size)}</span></div>`;
    box.appendChild(li);
  });
}
/* ---------- deteksi konteks & jalur unduh alternatif ---------- */
const PUBKEY = "raa.pub.origin";
function pubOrigin(){
  // Origin publik disimpan terpisah: di dalam iframe, location.origin = "null".
  let v = null;
  try{ v = localStorage.getItem(PUBKEY); }catch(e){}
  if(!v){ const q = new URLSearchParams(location.search).get("origin"); if(q) v = q; }
  return v;
}
function remember(origin){
  if(!origin) return;
  try{ localStorage.setItem(PUBKEY, origin); }catch(e){}
}
function baseOrigin(){
  if(location.origin && location.origin !== "null") { remember(location.origin); return location.origin; }
  if(location.host) return location.protocol + "//" + location.host;
  return pubOrigin() || "";
}
function curlFor(rel){
  return 'curl -fLOJ "' + baseOrigin() + zip(rel) + '"';
}
function isSandboxed(){
  // Di dalam iframe sandbox, unduhan diblokir dan location.origin = "null".
  try{ return window.self !== window.top || location.origin === "null"; }catch(e){ return true; }
}
async function detectContext(){
  const badge = $("ctxbadge"), help = $("ctxhelp"), cmd = $("curlcmd");
  const sandboxed = isSandboxed();
  let fetchOk = false;
  try{ const r = await fetch("/api/health", {cache:"no-store"}); fetchOk = r.ok; }catch(e){ fetchOk = false; }

  // Mode relay: muat ulang halaman lewat proxy publik bila fetch diblokir.
  const relay = new URLSearchParams(location.search).get("relay");
  let proxyOk = false;
  if(relay){
    try{ const r = await fetch("/api/health?relay=1", {cache:"no-store"}); proxyOk = r.ok; }catch(e){}
  }

  cmd.value = curlFor("raa-pockyisland") + "   # ganti dengan folder/berkas yang diinginkan";
  $("openlink").href = baseOrigin() + "/?origin=" + encodeURIComponent(baseOrigin());

  if(!sandboxed && fetchOk){
    badge.className = "badge ok"; badge.textContent = "tab langsung";
    help.innerHTML = "Anda membuka halaman ini di tab penuh — tombol <b>⤓ unduh</b> dan "
      + "<b>ZIP</b> berfungsi normal. Untuk salinan otomatis, gunakan perintah curl di atas "
      + "dari terminal mesin Anda.";
  } else if(sandboxed && fetchOk){
    badge.className = "badge ok"; badge.textContent = "iframe · fetch OK";
    help.innerHTML = "Halaman berjalan di dalam pratinjau. Unduhan biasa bisa diblokir browser — "
      + "gunakan <b>⇧ ekspor</b> pada tiap berkas (memakai <code>Blob</code>, tetap bekerja), "
      + "atau salin perintah curl."
      + (relay ? "" : " Klik <b>⇄ mode relay</b> bila panel ini tidak memuat data.");
  } else if(sandboxed && relay && !proxyOk){
    badge.className = "badge blocked"; badge.textContent = "origin diblokir";
    help.innerHTML = "<span class='bad'>Iframe tidak mengizinkan akses jaringan ke origin ini.</span> "
      + "Unduhan mustahil dari dalam pratinjau. Dua cara pasti: "
      + "(1) buka <a href='" + baseOrigin() + "/' target='_blank' rel='noopener'>tab baru</a>, atau "
      + "(2) jalankan perintah curl di atas dari terminal Anda.";
  } else {
    badge.className = "badge blocked"; badge.textContent = "iframe · fetch diblokir";
    help.innerHTML = "<span class='bad'>Browser memblokir permintaan jaringan dari dalam iframe.</span> "
      + "Ini batasan keamanan iframe, bukan bug server. "
      + "Buka <a href='" + baseOrigin() + "/' target='_blank' rel='noopener'>di tab baru</a> "
      + "atau jalankan perintah curl di atas dari terminal Anda.";
  }
}
$("copycurl").onclick = e => copy($("curlcmd").value, e.currentTarget);
$("relaybtn").onclick = () => {
  const b = baseOrigin();
  const u = new URL(location.href);
  u.searchParams.set("relay", b);
  u.searchParams.set("origin", b);
  location.href = u.toString();
};

$("q").addEventListener("input",e=>runSearch(e.target.value.trim().toLowerCase()));
$("reload").onclick=load;
detectContext();
load();
</script>
</body>
</html>
"""

VIEW_TMPL = """<!doctype html>
<html lang="id"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>__NAME__</title>
<style>
 :root{--bg:#0f1116;--panel:#171a21;--line:#272d38;--fg:#e7e9ef;--dim:#8d95a7;
       --acc:#f5c542;--blue:#5aa9ff}
 *{box-sizing:border-box}
 body{margin:0;background:var(--bg);color:var(--fg);
      font:14px/1.6 ui-sans-serif,system-ui,"Segoe UI",sans-serif}
 header{padding:14px 22px;border-bottom:1px solid var(--line);display:flex;
   align-items:center;gap:12px;flex-wrap:wrap;background:#14171e;position:sticky;top:0}
 h1{margin:0;font-size:15px;font-weight:600;flex:1;min-width:200px;
    overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
 .btn{font-size:12px;padding:4px 11px;border-radius:6px;border:1px solid var(--line);
      background:#1b2029;color:var(--fg);cursor:pointer;text-decoration:none}
 .btn:hover{border-color:var(--acc);color:var(--acc)}
 main{padding:0}
 pre{margin:0;padding:16px 20px;overflow:auto;font:12.5px/1.55
     ui-monospace,"SF Mono",Consolas,monospace;white-space:pre;tab-size:4}
 img{max-width:100%;display:block;margin:16px auto}
 .md{padding:20px 26px;max-width:900px;margin:0 auto}
 .md h1,.md h2,.md h3{color:#fff;line-height:1.3}
 .md h1{border-bottom:1px solid var(--line);padding-bottom:8px}
 .md h2{border-bottom:1px solid var(--line);padding-bottom:6px;margin-top:28px}
 .md code{background:#1b2029;padding:1px 5px;border-radius:4px;font-size:12.5px}
 .md pre{background:#0b0d12;border:1px solid var(--line);border-radius:8px;margin:12px 0}
 .md pre code{background:none;padding:0}
 .md table{border-collapse:collapse;margin:12px 0;width:100%;font-size:13px}
 .md th,.md td{border:1px solid var(--line);padding:6px 10px;text-align:left}
 .md th{background:#1b2029}
 .md blockquote{border-left:3px solid var(--acc);margin:12px 0;padding:2px 14px;
   color:var(--dim);background:#14171e}
 .md a{color:var(--blue)}
 .note{padding:10px 22px;color:var(--dim);font-size:12px;border-bottom:1px solid var(--line)}
 .banner{padding:10px 22px;background:#241f0f;color:#e8d9a0;font-size:12.5px;
         border-bottom:1px solid #4a3d13}
</style></head><body>
<header><h1>__NAME__</h1>
  <span class="btn">__SIZE__</span>
  <a class="btn" href="/download/__REL__" download>⤓ unduh</a>
  <a class="btn" href="javascript:history.back()">← kembali</a>
</header>
__BANNER__
__BODY__
</body></html>
"""


def esc(s: Any) -> str:
    return html.escape(str(s), quote=True)


def render_view(path: str, rel: str) -> tuple[str, str]:
    """HTML pratinjau untuk sebuah berkas. (html, mime)"""
    name = os.path.basename(path)
    size = human(os.path.getsize(path))
    ext = os.path.splitext(path)[1].lower()
    parts: dict[str, str] = {"NAME": esc(name), "SIZE": size,
                             "REL": esc(urllib.parse.quote(rel)), "BANNER": ""}

    if ext in IMAGE_EXT and ext != ".svg":
        parts["BODY"] = f'<main><img src="/raw/{esc(urllib.parse.quote(rel))}" alt="{esc(name)}"></main>'
    elif ext == ".svg":
        parts["BODY"] = f'<main><img src="/raw/{esc(urllib.parse.quote(rel))}" alt="{esc(name)}"></main>'
    elif ext in PDF_EXT:
        parts["BODY"] = f'<main><embed src="/raw/{esc(urllib.parse.quote(rel))}" type="application/pdf" width="100%" height="800"></main>'
    elif ext in AUDIO_EXT:
        parts["BODY"] = f'<main style="padding:20px"><audio controls src="/raw/{esc(urllib.parse.quote(rel))}"></audio></main>'
    elif is_text_like(path):
        try:
            text, truncated = read_text_head(path)
        except (OSError, ValueError):
            parts["BANNER"] = '<div class="banner">Pratinjau tidak tersedia untuk berkas ini. Gunakan unduh.</div>'
            parts["BODY"] = ""
            return VIEW_TMPL.replace("__NAME__", parts["NAME"]) \
                            .replace("__SIZE__", parts["SIZE"]) \
                            .replace("__REL__", parts["REL"]) \
                            .replace("__BANNER__", parts["BANNER"]) \
                            .replace("__BODY__", parts["BODY"]), "text/html; charset=utf-8"
        if truncated:
            parts["BANNER"] = f'<div class="banner">Berkas lebih besar dari {human(MAX_PREVIEW_BYTES)} — hanya bagian awal yang ditampilkan. <a href="/download/{esc(urllib.parse.quote(rel))}">Unduh utuh</a>.</div>'
        if ext in {".md", ".markdown"}:
            parts["BODY"] = f'<main><article class="md">{markdown_lite(text)}</article></main>'
        else:
            parts["BODY"] = f'<main><pre>{esc(text)}</pre></main>'
    else:
        parts["BANNER"] = ('<div class="banner">Tipe berkas tidak dapat dipratinjau. '
                           f'<a href="/download/{esc(urllib.parse.quote(rel))}">Unduh berkas</a>.</div>')
        parts["BODY"] = ""

    out = VIEW_TMPL
    for k, v in parts.items():
        out = out.replace(f"__{k}__", v)
    return out, "text/html; charset=utf-8"


def markdown_lite(src: str) -> str:
    """Markdown minimal tanpa dependensi: heading, code fence, list, tabel,
    blockquote, bold/italic, inline code, tautan. Aman: semua teks di-escape
    lebih dulu, sehingga HTML mentah di dalam markdown tidak dieksekusi."""
    def inline(s: str) -> str:
        s = esc(s)
        s = re.sub(r"`([^`]+)`", r"<code>\1</code>", s)
        s = re.sub(r"\*\*([^*]+)\*\*", r"<b>\1</b>", s)
        s = re.sub(r"(?<!\*)\*([^*]+)\*(?!\*)", r"<i>\1</i>", s)
        s = re.sub(r"\[([^\]]+)\]\((https?://[^)\s]+)\)", r'<a href="\2" target="_blank">\1</a>', s)
        return s

    lines = src.split("\n")
    out: list[str] = []
    i = 0
    in_code = False
    code_buf: list[str] = []
    list_open = False
    table_buf: list[str] = []

    def flush_list() -> None:
        nonlocal list_open
        if list_open:
            out.append("</ul>")
            list_open = False

    def flush_table() -> None:
        nonlocal table_buf
        if not table_buf:
            return
        rows = [r for r in table_buf if not re.match(r"^\s*\|?[\s:|-]+\|?\s*$", r)]
        if rows:
            out.append("<table>")
            for idx, r in enumerate(rows):
                cells = [c.strip() for c in r.strip().strip("|").split("|")]
                tag = "th" if idx == 0 else "td"
                out.append("<tr>" + "".join(f"<{tag}>{inline(c)}</{tag}>" for c in cells) + "</tr>")
            out.append("</table>")
        table_buf = []

    while i < len(lines):
        line = lines[i]
        fence = re.match(r"^\s*```(\w*)\s*$", line)
        if fence:
            if in_code:
                out.append(f'<pre><code class="lang-{esc(fence.group(1) or "text")}">'
                           + esc("\n".join(code_buf)) + "</code></pre>")
                code_buf = []
                in_code = False
            else:
                flush_list()
                flush_table()
                in_code = True
            i += 1
            continue
        if in_code:
            code_buf.append(line)
            i += 1
            continue

        if "|" in line and line.strip().startswith("|"):
            table_buf.append(line)
            i += 1
            continue
        flush_table()

        if not line.strip():
            flush_list()
            i += 1
            continue

        h = re.match(r"^(#{1,6})\s+(.*)$", line)
        if h:
            flush_list()
            lvl = len(h.group(1))
            out.append(f"<h{lvl}>{inline(h.group(2))}</h{lvl}>")
            i += 1
            continue

        if re.match(r"^\s*>\s?", line):
            out.append(f"<blockquote>{inline(re.sub(r'^\s*>\s?', '', line))}</blockquote>")
            i += 1
            continue

        li = re.match(r"^\s*[-*+]\s+(.*)$", line)
        if li:
            if not list_open:
                out.append("<ul>")
                list_open = True
            out.append(f"<li>{inline(li.group(1))}</li>")
            i += 1
            continue

        if re.match(r"^\s*(---|\*\*\*|___)\s*$", line):
            flush_list()
            out.append("<hr>")
            i += 1
            continue

        flush_list()
        out.append(f"<p>{inline(line)}</p>")
        i += 1

    if in_code and code_buf:
        out.append("<pre><code>" + esc("\n".join(code_buf)) + "</code></pre>")
    flush_list()
    flush_table()
    return "\n".join(out)


# ---------------------------------------------------------------------------
# Ekspor (jalur unduh yang tetap bekerja di iframe ber-sandbox)
# ---------------------------------------------------------------------------

EXPORT_TMPL = """<!doctype html>
<html lang="id"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>Ekspor — __NAME__</title>
<style>
 :root{--bg:#0f1116;--panel:#171a21;--line:#272d38;--fg:#e7e9ef;--dim:#8d95a7;
       --acc:#f5c542;--blue:#5aa9ff;--green:#5bd68a}
 *{box-sizing:border-box}
 body{margin:0;background:var(--bg);color:var(--fg);
      font:14px/1.6 ui-sans-serif,system-ui,"Segoe UI",sans-serif;
      display:flex;align-items:center;justify-content:center;min-height:100vh;padding:22px}
 .card{width:100%;max-width:620px;background:var(--panel);border:1px solid var(--line);
       border-radius:14px;padding:24px 26px}
 h1{margin:0 0 4px;font-size:17px;font-weight:650;word-break:break-all}
 .sub{color:var(--dim);font-size:12.5px;margin-bottom:18px}
 .row{display:flex;gap:10px;flex-wrap:wrap;margin-bottom:14px}
 button,.lnk{font:inherit;font-size:13px;padding:9px 16px;border-radius:9px;cursor:pointer;
   border:1px solid var(--line);background:#1b2029;color:var(--fg);text-decoration:none;
   display:inline-flex;align-items:center;gap:7px}
 button.primary{background:#1c3a28;border-color:#2f6b4a;color:var(--green);font-weight:600}
 button:hover,.lnk:hover{border-color:var(--acc);color:var(--acc)}
 button:disabled{opacity:.55;cursor:progress}
 textarea{width:100%;height:90px;resize:vertical;background:#0b0d12;color:var(--fg);
   border:1px solid var(--line);border-radius:9px;padding:10px;font:12px/1.5 ui-monospace,monospace;
   word-break:break-all}
 .note{font-size:12px;color:var(--dim);line-height:1.6;margin-top:12px;
   border-top:1px solid var(--line);padding-top:12px}
 .note code{background:#0b0d12;padding:1px 5px;border-radius:4px;color:var(--acc)}
 .ok{color:var(--green)} .bad{color:#ff8b8b}
</style></head><body>
<div class="card">
  <h1>__NAME__</h1>
  <div class="sub">__SIZE__ · ekspor berkas tunggal</div>

  <div class="row">
    <a class="lnk" href="/raw/__REL__" target="_blank" rel="noopener">↗ buka di tab baru</a>
    <a class="lnk" href="/download/__REL__" download id="lnk">⤓ unduh langsung</a>
  </div>

  <div class="row">
    <button class="primary" id="copy">📋 salin seluruh isi</button>
    <button id="save">⤓ coba simpan berkas</button>
  </div>

  <textarea id="out" readonly placeholder="Isi berkas akan muncul di sini setelah dimuat…"></textarea>

  <div class="note" id="note">
    <b>Di dalam pratinjau, unduhan berkas memang diblokir browser</b> — iframe ber-sandbox
    tidak mengizinkan unduhan, dan ini batasan keamanan, bukan bug server.
    Yang <b>selalu</b> berhasil: <b>salin seluruh isi</b> lalu tempelkan ke berkas di mesin Anda,
    atau buka halaman ini dari URL publik di luar pratinjau.
  </div>
</div>
<script>
const FILENAME = "__NAME__";
const el = (i) => document.getElementById(i);
let BLOB = null, TEXT = null;

async function load(){
  try{
    const r = await fetch("/api/base64/__REL__", {cache:"no-store"});
    if(!r.ok) throw new Error("HTTP " + r.status);
    const b64 = (await r.text()).trim();
    const bin = atob(b64);
    const bytes = new Uint8Array(bin.length);
    for(let i=0;i<bin.length;i++) bytes[i] = bin.charCodeAt(i);
    BLOB = new Blob([bytes], {type:"text/plain;charset=utf-8"});
    TEXT = new TextDecoder("utf-8", {fatal:false}).decode(bytes);
    el("out").value = TEXT.length > 4000
      ? TEXT.slice(0,4000) + " … (" + (TEXT.length-4000) + " karakter lagi)"
      : TEXT;
    el("save").disabled = false;
  }catch(e){
    el("note").innerHTML = '<span class="bad">Gagal memuat isi berkas: '
      + e.message + '</span> — pakai tombol unduh langsung di atas.';
  }
}

el("save").onclick = async () => {
  if(!BLOB) return;
  try{
    if(window.showSaveFilePicker){
      const handle = await window.showSaveFilePicker({suggestedName:FILENAME});
      const w = await handle.createWritable();
      await w.write(BLOB); await w.close();
      el("note").innerHTML = '<span class="ok">Tersimpan ✓</span> — ' + FILENAME;
      return;
    }
  }catch(e){ if(e && e.name === "AbortError") return; }
  const a = document.createElement("a");
  a.href = URL.createObjectURL(BLOB);
  a.download = FILENAME;
  document.body.appendChild(a); a.click();
  setTimeout(()=>{URL.revokeObjectURL(a.href); a.remove();}, 1500);
  el("note").innerHTML = '<span class="bad">Browser menolak unduhan di dalam pratinjau.</span> '
    + 'Gunakan <b>salin seluruh isi</b> — itu selalu berhasil.';
};

el("copy").onclick = async () => {
  if(!TEXT) return;
  try{ await navigator.clipboard.writeText(TEXT);
       el("note").innerHTML = '<span class="ok">Isi berkas disalin ✓</span>'; }
  catch(e){ el("out").select(); document.execCommand("copy");
       el("note").innerHTML = '<span class="ok">Isi berkas disalin ✓</span>'; }
};

load();
</script>
</body></html>
"""


def render_export(path: str, rel: str) -> tuple[str, str]:
    """Halaman ekspor yang tetap berfungsi di iframe ber-sandbox."""
    name = os.path.basename(path)
    size = human(os.path.getsize(path))
    out = EXPORT_TMPL
    for k, v in {
        "NAME": esc(name),
        "SIZE": size,
        "REL": esc(urllib.parse.quote(rel)),
    }.items():
        out = out.replace(f"__{k}__", v)
    return out, "text/html; charset=utf-8"


# ---------------------------------------------------------------------------
# HTTP
# ---------------------------------------------------------------------------

class Handler(BaseHTTPRequestHandler):
    server_version = f"LangitWorkspaceBrowser/{APP_VERSION}"
    protocol_version = "HTTP/1.1"

    # --- respons dasar -----------------------------------------------------
    def _send(self, code: int, body: bytes, ctype: str = "text/plain; charset=utf-8",
              extra: dict | None = None, head: bool = False) -> None:
        self.send_response(code)
        self.send_header("Content-Type", ctype)
        self.send_header("Content-Length", str(len(body)))
        self.send_header("Cache-Control", "no-store")
        self.send_header("X-Content-Type-Options", "nosniff")
        self.send_header("Referrer-Policy", "no-referrer")
        # Iframe ber-sandbox memiliki origin "null"; tanpa header ini fetch gagal.
        self.send_header("Access-Control-Allow-Origin", "*")
        # Pratinjau berjalan di iframe: jangan tolak frame.
        for k, v in (extra or {}).items():
            self.send_header(k, v)
        self.end_headers()
        if not head:
            try:
                self.wfile.write(body)
            except (BrokenPipeError, ConnectionResetError):
                pass  # klien menutup koneksi; bukan kesalahan server

    def _json(self, code: int, obj: Any, head: bool = False) -> None:
        self._send(code, json.dumps(obj).encode(), "application/json", head=head)

    def _redirect(self, to: str) -> None:
        self.send_response(302)
        self.send_header("Location", to)
        self.send_header("Content-Length", "0")
        self.end_headers()

    # --- keamanan ----------------------------------------------------------
    def _authorised(self, query: dict) -> bool:
        """Token opsional. Bila RAA_BROWSE_TOKEN diset, semua rute butuh token."""
        if not ACCESS_TOKEN:
            return True
        supplied = (query.get("token", [""])[0]
                    or self.headers.get("X-Workspace-Token", ""))
        return secrets.compare_digest(supplied, ACCESS_TOKEN)

    # --- rute --------------------------------------------------------------
    def do_HEAD(self) -> None: self._route(head=True)
    def do_GET(self) -> None: self._route(head=False)

    def _route(self, head: bool) -> None:
        parsed = urllib.parse.urlparse(self.path)
        path = urllib.parse.unquote(parsed.path, errors="replace")
        query = urllib.parse.parse_qs(parsed.query)
        started = time.perf_counter()

        try:
            if not self._authorised(query):
                self._json(401, {"error": "token tidak valid atau belum diberikan"})
                return
            self._dispatch(path, query, head)
        except (BrokenPipeError, ConnectionResetError):
            pass
        except Exception as exc:  # pragma: no cover — jaring pengaman
            self._json(500, {"error": f"{type(exc).__name__}: {exc}"})
        finally:
            self._log(path, started)

    def _dispatch(self, path: str, query: dict, head: bool) -> None:
        if path in ("/", "/index.html"):
            body = (PAGE
                    .replace("__APP_NAME__", APP_NAME)
                    .replace("__APP_VERSION__", APP_VERSION)).encode()
            self._send(200, body, "text/html; charset=utf-8", head=head)
            return

        if path == "/api/tree":
            show_hidden = query.get("hidden", ["1"])[0] not in ("0", "false", "no")
            tree = build_tree(show_hidden=show_hidden)
            files, size, dirs = tree_stats(tree)
            self._json(200, {
                "root": ROOT, "tree": tree, "files": files,
                "bytes": size, "dirs": dirs, "version": APP_VERSION,
            }, head=head)
            return

        if path == "/api/search":
            needle = query.get("q", [""])[0].strip()
            if not needle:
                self._json(200, {"query": "", "results": []}, head=head)
                return
            tree = build_tree()
            results = search_nodes(tree, needle)
            self._json(200, {"query": needle, "results": results, "count": len(results)},
                       head=head)
            return

        if path == "/api/health":
            self._json(200, {
                "app": APP_NAME, "version": APP_VERSION, "root": ROOT,
                "bind": BIND, "token": bool(ACCESS_TOKEN),
            }, head=head)
            return

        if path.startswith("/view/"):
            rel = path[len("/view/"):]
            full = safe(rel)
            if full is None or not os.path.isfile(full):
                self._send(404, b"berkas tidak ditemukan", head=head)
                return
            body, ctype = render_view(full, rel)
            self._send(200, body.encode(), ctype, head=head)
            return

        if path.startswith("/raw/"):
            rel = path[len("/raw/"):]
            full = safe(rel)
            if full is None or not os.path.isfile(full):
                self._send(404, b"berkas tidak ditemukan", head=head)
                return
            ctype = mimetypes.guess_type(full)[0] or "application/octet-stream"
            self._serve_file(full, ctype, inline=True, head=head)
            return

        if path.startswith("/api/base64/"):
            rel = path[len("/api/base64/"):]
            full = safe(rel)
            if full is None or not os.path.isfile(full):
                self._send(404, b"berkas tidak ditemukan", head=head)
                return
            size = os.path.getsize(full)
            if size > MAX_PREVIEW_BYTES:
                self._send(413, (f"berkas melebihi batas ekspor "
                                 f"{human(MAX_PREVIEW_BYTES)}").encode(), head=head)
                return
            import base64 as _b64
            with open(full, "rb") as fh:
                raw = fh.read()
            body = _b64.b64encode(raw)
            self._send(200, body, "text/plain; charset=us-ascii", head=head)
            return

        if path.startswith("/export/"):
            rel = path[len("/export/"):]
            full = safe(rel)
            if full is None or not os.path.isfile(full):
                self._send(404, b"berkas tidak ditemukan", head=head)
                return
            body, ctype = render_export(full, rel)
            self._send(200, body.encode(), ctype, head=head)
            return

        if path.startswith("/download/"):
            rel = path[len("/download/"):]
            full = safe(rel)
            if full is None or not os.path.isfile(full):
                self._send(404, b"berkas tidak ditemukan", head=head)
                return
            if os.path.getsize(full) > MAX_DOWNLOAD_BYTES:
                self._send(413, f"berkas melebihi batas unduhan {human(MAX_DOWNLOAD_BYTES)}".encode(),
                           head=head)
                return
            self._serve_file(full, "application/octet-stream", inline=False, head=head)
            return

        if path.startswith("/zip/"):
            rel = path[len("/zip/"):]
            include_hidden = query.get("hidden", ["1"])[0] not in ("0", "false", "no")
            include_build = query.get("build", ["0"])[0] in ("1", "true", "yes")
            if head:
                self.send_response(200)
                self.send_header("Content-Type", "application/zip")
                self.send_header("Cache-Control", "no-store")
                self.send_header("Content-Length", "0")
                self.end_headers()
                return
            result = zip_dir(rel, include_hidden=include_hidden, include_build=include_build)
            if result is None:
                self._send(404, b"folder tidak ditemukan", head=head)
                return
            buf, meta = result
            # Nama arsip mengikuti folder yang diminta (bukan isi pertama yang ditemukan).
            name = meta["base"] or os.path.basename(rel.rstrip("/")) or "folder"
            extra = {"Content-Disposition": f'attachment; filename="{name}.zip"'}
            if meta["truncated"]:
                extra["X-Zip-Truncated"] = "1"
            self._send(200, buf.read(), "application/zip", extra, head=head)
            return

        self._send(404, b"tidak ditemukan", head=head)

    def _serve_file(self, full: str, ctype: str, inline: bool, head: bool) -> None:
        size = os.path.getsize(full)
        name = os.path.basename(full)
        disp = "inline" if inline else "attachment"
        if head:
            self.send_response(200)
            self.send_header("Content-Type", ctype)
            self.send_header("Content-Length", str(size))
            self.send_header("Content-Disposition", f'{disp}; filename="{name}"')
            self.send_header("X-Content-Type-Options", "nosniff")
            self.end_headers()
            return
        with open(full, "rb") as fh:
            data = fh.read()
        self._send(200, data, ctype,
                   {"Content-Disposition": f'{disp}; filename="{name}"'}, head=head)

    # --- log ringkas -------------------------------------------------------
    def _log(self, path: str, started: float) -> None:
        if os.environ.get("RAA_BROWSE_QUIET", "1") == "1":
            return
        ms = (time.perf_counter() - started) * 1000
        print(f"{self.command} {path} → {ms:.0f} ms", flush=True)

    def log_message(self, fmt: str, *args: Any) -> None:  # bisukan log bawaan
        pass


# ---------------------------------------------------------------------------
# Entry point
# ---------------------------------------------------------------------------

def main() -> int:
    global ROOT, BIND, ACCESS_TOKEN, DEFAULT_PORT
    ap = argparse.ArgumentParser(description=f"{APP_NAME} — penjelajah workspace baca-saja")
    ap.add_argument("--port", type=int, default=DEFAULT_PORT, help="port (default 8080)")
    ap.add_argument("--bind", default=BIND, help="alamat bind (default 0.0.0.0)")
    ap.add_argument("--root", default=ROOT, help=f"akar workspace (default {ROOT})")
    ap.add_argument("--token", default=ACCESS_TOKEN,
                    help="wajibkan token akses (?token=... atau header X-Workspace-Token)")
    ap.add_argument("--quiet", action="store_true", help="tanpa log per-request")
    args = ap.parse_args()

    ROOT = os.path.realpath(args.root)
    if not os.path.isdir(ROOT):
        print(f"akar tidak ditemukan: {ROOT}")
        return 2
    BIND = args.bind
    ACCESS_TOKEN = (args.token or "").strip()
    if args.quiet:
        os.environ["RAA_BROWSE_QUIET"] = "1"

    srv = ThreadingHTTPServer((BIND, args.port), Handler)
    srv.daemon_threads = True
    label = f"{APP_NAME} v{APP_VERSION}"
    print(f"{label} siap di http://{BIND}:{args.port}  (akar: {ROOT})", flush=True)
    if ACCESS_TOKEN:
        digest = hashlib.sha256(ACCESS_TOKEN.encode()).hexdigest()[:12]
        print(f"token aktif — buka: http://{BIND}:{args.port}/?token=<token>  (sha256:{digest})",
              flush=True)
    else:
        print("tanpa token — hanya cocok untuk sandbox pribadi", flush=True)
    try:
        srv.serve_forever()
    except KeyboardInterrupt:
        print("\nberhenti.", flush=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
