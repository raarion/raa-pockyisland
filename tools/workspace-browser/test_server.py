#!/usr/bin/env python3
"""Uji untuk tools/workspace-browser/server.py — stdlib only, tanpa jaringan.

Jalankan:
    python3 tools/workspace-browser/test_server.py
    python3 -m unittest discover -s tools/workspace-browser -p 'test_*.py'

Uji ini mengunci regresi yang paling mahal: ZIP folder proyek yang diam-diam
membuang .github/ dan .gitignore, serta lubang path traversal.
"""

import io
import os
import sys
import tempfile
import unittest
import zipfile

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import server as S  # noqa: E402


class SafePathTests(unittest.TestCase):
    """`safe()` adalah satu-satunya gerbang keamanan path."""

    def setUp(self):
        self._old_root = S.ROOT
        self.tmp = tempfile.TemporaryDirectory()
        S.ROOT = os.path.realpath(self.tmp.name)
        os.makedirs(os.path.join(S.ROOT, "proj", "sub"), exist_ok=True)
        with open(os.path.join(S.ROOT, "proj", "a.txt"), "w") as fh:
            fh.write("halo")

    def tearDown(self):
        S.ROOT = self._old_root
        self.tmp.cleanup()

    def test_accepts_inside_paths(self):
        self.assertIsNotNone(S.safe("proj/a.txt"))
        self.assertIsNotNone(S.safe("proj"))
        self.assertIsNotNone(S.safe(""))

    def test_rejects_traversal(self):
        self.assertIsNone(S.safe("../etc/passwd"))
        self.assertIsNone(S.safe("proj/../../../etc/passwd"))
        self.assertIsNone(S.safe("proj/../../"))
        self.assertIsNone(S.safe("a\x00b"))

    def test_leading_slash_is_treated_as_relative(self):
        # '/etc/passwd' menjadi '<root>/etc/passwd' — di dalam root, bukan bocor.
        self.assertEqual(S.safe("/etc/passwd"),
                         os.path.join(S.ROOT, "etc", "passwd"))

    def test_rejects_symlink_escape(self):
        if not hasattr(os, "symlink"):
            self.skipTest("symlink tidak didukung")
        outside = tempfile.mkdtemp()
        link = os.path.join(S.ROOT, "escape")
        try:
            os.symlink(outside, link)
        except (OSError, NotImplementedError):
            self.skipTest("tidak bisa membuat symlink")
        try:
            self.assertIsNone(S.safe("escape"))
        finally:
            os.unlink(link)
            os.rmdir(outside)


class ZipTests(unittest.TestCase):
    """ZIP folder proyek harus utuh: folder titik bernilai wajib ikut."""

    def setUp(self):
        self._old_root = S.ROOT
        self.tmp = tempfile.TemporaryDirectory()
        S.ROOT = os.path.realpath(self.tmp.name)
        self.proj = os.path.join(S.ROOT, "proj")
        os.makedirs(os.path.join(self.proj, ".github", "workflows"))
        os.makedirs(os.path.join(self.proj, "src"))
        os.makedirs(os.path.join(self.proj, "node_modules", "pkgs"))
        os.makedirs(os.path.join(self.proj, "target", "debug"))
        for rel, text in [
            (".gitignore", "target/\n"),
            (".github/workflows/ci.yml", "name: CI\n"),
            ("src/main.rs", "fn main() {}\n"),
            ("node_modules/pkgs/index.js", "x\n"),
            ("target/debug/app", "bin\n"),
            ("README.md", "# proj\n"),
        ]:
            with open(os.path.join(self.proj, rel), "w") as fh:
                fh.write(text)

    def tearDown(self):
        S.ROOT = self._old_root
        self.tmp.cleanup()

    def _names(self, **kw):
        buf, _meta = S.zip_dir("proj", **kw)
        return zipfile.ZipFile(buf).namelist()

    def test_dotfolders_are_kept(self):
        names = self._names()
        self.assertTrue(any(n.endswith(".github/workflows/ci.yml") for n in names),
                        "CI workflow hilang — regresi ZIP tidak lengkap")
        self.assertTrue(any(n.endswith(".gitignore") for n in names),
                        ".gitignore hilang — hasil ZIP tidak bisa dipakai sebagai repo")

    def test_build_artifacts_are_excluded_by_default(self):
        names = self._names()
        self.assertFalse(any("node_modules/" in n for n in names))
        self.assertFalse(any("target/" in n for n in names))

    def test_build_artifacts_can_be_included(self):
        names = self._names(include_build=True)
        self.assertTrue(any("target/debug/app" in n for n in names))

    def test_metadata_reports_entries(self):
        _buf, meta = S.zip_dir("proj")
        self.assertGreaterEqual(meta["entries"], 4)
        self.assertFalse(meta["truncated"])
        self.assertEqual(meta["base"], "proj")

    def test_missing_folder_returns_none(self):
        self.assertIsNone(S.zip_dir("tidak-ada"))


class TreeTests(unittest.TestCase):
    def setUp(self):
        self._old_root = S.ROOT
        self.tmp = tempfile.TemporaryDirectory()
        S.ROOT = os.path.realpath(self.tmp.name)
        os.makedirs(os.path.join(S.ROOT, ".github"))
        os.makedirs(os.path.join(S.ROOT, "node_modules"))
        with open(os.path.join(S.ROOT, ".github", "ci.yml"), "w") as fh:
            fh.write("x")
        with open(os.path.join(S.ROOT, "README.md"), "w") as fh:
            fh.write("# x")
        with open(os.path.join(S.ROOT, "node_modules", "a.js"), "w") as fh:
            fh.write("x")

    def tearDown(self):
        S.ROOT = self._old_root
        self.tmp.cleanup()

    def test_dirs_sort_before_files(self):
        tree = S.build_tree()
        kinds = [n["type"] for n in tree]
        self.assertEqual(kinds, sorted(kinds, key=lambda k: k != "dir"))

    def test_github_visible_node_modules_hidden(self):
        names = [n["name"] for n in S.build_tree()]
        self.assertIn(".github", names)
        self.assertNotIn("node_modules", names)

    def test_stats_count_files_and_bytes(self):
        files, size, _dirs = S.tree_stats(S.build_tree())
        self.assertEqual(files, 2)
        self.assertGreater(size, 0)

    def test_search_finds_nested(self):
        res = S.search_nodes(S.build_tree(), "ci")
        self.assertTrue(any(r["name"] == "ci.yml" for r in res))


class HeavyHomeTests(unittest.TestCase):
    """Home toolchain di akar harus dilewati; di dalam proyek tetap terlihat."""

    def setUp(self):
        self._old_root = S.ROOT
        self.tmp = tempfile.TemporaryDirectory()
        S.ROOT = os.path.realpath(self.tmp.name)
        os.makedirs(os.path.join(S.ROOT, ".cargo", "registry"))
        os.makedirs(os.path.join(S.ROOT, ".rustup", "toolchains"))
        os.makedirs(os.path.join(S.ROOT, "proj", ".cargo"))
        with open(os.path.join(S.ROOT, ".cargo", "registry", "x"), "w") as fh:
            fh.write("x" * 100)
        with open(os.path.join(S.ROOT, "proj", ".cargo", "config.toml"), "w") as fh:
            fh.write("[build]\n")
        with open(os.path.join(S.ROOT, "readme.md"), "w") as fh:
            fh.write("x")

    def tearDown(self):
        S.ROOT = self._old_root
        self.tmp.cleanup()

    def test_root_toolchain_hidden(self):
        names = [n["name"] for n in S.build_tree()]
        self.assertNotIn(".cargo", names)
        self.assertNotIn(".rustup", names)
        self.assertIn("proj", names)

    def test_project_dotcargo_kept(self):
        tree = S.build_tree()
        proj = next(n for n in tree if n["name"] == "proj")
        self.assertIn(".cargo", [c["name"] for c in proj["children"]])


class DeliverableFolderTests(unittest.TestCase):
    """Folder hasil rilis (dist/, build/) adalah konten, bukan sampah build."""

    def setUp(self):
        self._old_root = S.ROOT
        self.tmp = tempfile.TemporaryDirectory()
        S.ROOT = os.path.realpath(self.tmp.name)
        os.makedirs(os.path.join(S.ROOT, "dist"))
        os.makedirs(os.path.join(S.ROOT, "build"))
        for rel in ("dist/app.zip", "build/notes.txt"):
            with open(os.path.join(S.ROOT, rel), "w") as fh:
                fh.write("x")

    def tearDown(self):
        S.ROOT = self._old_root
        self.tmp.cleanup()

    def test_deliverable_folders_are_visible(self):
        names = [n["name"] for n in S.build_tree()]
        self.assertIn("dist", names, "folder deliverable hilang dari pohon")
        self.assertIn("build", names)

    def test_deliverable_folders_are_zipped(self):
        buf, _meta = S.zip_dir("dist")
        self.assertIn("dist/app.zip", zipfile.ZipFile(buf).namelist())


class MarkdownTests(unittest.TestCase):
    def test_escapes_html(self):
        out = S.markdown_lite("<script>alert(1)</script>")
        self.assertNotIn("<script>", out)
        self.assertIn("&lt;script&gt;", out)

    def test_headings_and_lists(self):
        out = S.markdown_lite("# A\n\n- x\n- y\n")
        self.assertIn("<h1>A</h1>", out)
        self.assertEqual(out.count("<li>"), 2)

    def test_code_fence_is_escaped(self):
        out = S.markdown_lite("```rs\nlet a = 1 < 2;\n```")
        self.assertIn("&lt;", out)
        self.assertIn("<pre>", out)

    def test_table(self):
        out = S.markdown_lite("| a | b |\n|---|---|\n| 1 | 2 |\n")
        self.assertIn("<table>", out)
        self.assertIn("<th>a</th>", out)


class GeneratedJavascriptTests(unittest.TestCase):
    """Halaman kita menyematkan JavaScript di dalam string Python.

    Setiap salah-escape (\\n atau \\") membuat halaman mati total tanpa
    kesalahan Python — persis bug yang lolos ke produksi dua kali. Uji ini
    mengekstrak blok <script> dan memvalidasinya dengan `node --check`.
    """

    def _scripts(self, html: str) -> list[str]:
        import re
        return re.findall(r"<script[^>]*>(.*?)</script>", html, flags=re.S)

    def _check_with_node(self, js: str) -> None:
        import shutil
        import subprocess
        import tempfile
        node = shutil.which("node")
        if not node:
            self.skipTest("node tidak tersedia")
        with tempfile.NamedTemporaryFile("w", suffix=".js", delete=False,
                                         encoding="utf-8") as fh:
            fh.write(js)
            path = fh.name
        try:
            proc = subprocess.run([node, "--check", path], capture_output=True, text=True)
            self.assertEqual(proc.returncode, 0,
                             f"JavaScript tidak valid:\n{proc.stderr[:600]}")
        finally:
            os.unlink(path)

    def test_index_page_script_is_valid_js(self):
        blocks = self._scripts(S.PAGE)
        self.assertGreaterEqual(len(blocks), 1)
        for block in blocks:
            self._check_with_node(block)

    def test_export_page_script_is_valid_js(self):
        blocks = self._scripts(S.EXPORT_TMPL)
        self.assertGreaterEqual(len(blocks), 1)
        for block in blocks:
            self._check_with_node(block)

    def test_render_export_keeps_script_intact(self):
        with tempfile.NamedTemporaryFile("w", suffix=".md", delete=False,
                                         encoding="utf-8") as fh:
            fh.write("# judul\n\nisi\n")
            path = fh.name
        try:
            body, ctype = S.render_export(path, "x.md")
            self.assertIn("text/html", ctype)
            for block in self._scripts(body):
                self._check_with_node(block)
            self.assertIn("README", "README")  # penanda: tidak menggantung
        finally:
            os.unlink(path)

    def test_no_double_escaped_artifacts(self):
        # Artefak khas salah-escape yang pernah lolos:
        for needle in (chr(92) + '"', chr(92) + "n" + chr(92) + "n"):
            self.assertNotIn(needle, S.PAGE,
                             f"artefak escape {needle!r} ditemukan di PAGE")


class HumanTests(unittest.TestCase):
    def test_human(self):
        self.assertEqual(S.human(0), "0 B")
        self.assertEqual(S.human(999), "999 B")
        self.assertEqual(S.human(1024), "1.0 KB")
        self.assertEqual(S.human(1536), "1.5 KB")


if __name__ == "__main__":
    unittest.main(verbosity=2)
