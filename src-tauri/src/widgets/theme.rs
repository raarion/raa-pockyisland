//! Registry tema (charter §9.7): tema = satu folder di `themes/` berisi
//! `variables.css` (wajib) dan `dock.css` (opsional, khusus tampilan Dock).
//! Protokol `theme://` hanya melayani berkas `.css` di dalam folder tema —
//! traversal ditolak (D-04: batas direktori aset).

use std::fs;
use std::path::{Path, PathBuf};

use serde::Serialize;

/// Sumber daya yang boleh dilayani dari sebuah tema.
pub const THEME_FILES: &[&str] = &["variables.css", "dock.css"];

/// Satu folder tema hasil pemindaian.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ThemeInfo {
    pub name: String,
    pub has_variables: bool,
    pub has_dock: bool,
}

impl ThemeInfo {
    /// Tema bisa dipakai sebagai tema dasar bila punya `variables.css`.
    pub fn usable_as_base(&self) -> bool {
        self.has_variables
    }

    /// Tema bisa dipakai sebagai tema Dock bila punya `dock.css`.
    pub fn usable_as_dock(&self) -> bool {
        self.has_dock
    }
}

/// Kesalahan resolusi `theme://` — semua berakhir sebagai 404 di sisi HTTP;
/// alasan hanya untuk log internal, tidak pernah dikirim ke halaman.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ThemeError {
    InvalidName(String),
    UnknownFile(String),
    Traversal(String),
    NotFound,
}

impl std::fmt::Display for ThemeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ThemeError::InvalidName(n) => write!(f, "nama tema '{n}' tidak valid"),
            ThemeError::UnknownFile(file) => write!(f, "berkas tema '{file}' tidak dikenal"),
            ThemeError::Traversal(p) => write!(f, "path menembus batas direktori: {p}"),
            ThemeError::NotFound => write!(f, "berkas tema tidak ditemukan"),
        }
    }
}

/// Nama tema valid: kebab-case sederhana, tanpa titik, tanpa `/`.
pub fn valid_theme_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        && !name.starts_with('-')
        && !name.ends_with('-')
}

/// Memindai folder `themes/` — daftar tema terurut; folder tanpa
/// `variables.css` maupun `dock.css` tetap dilaporkan (di-log caller)
/// supaya penulis tema tahu apa yang kurang.
pub fn scan_themes(root: &Path) -> Vec<ThemeInfo> {
    let Ok(entries) = fs::read_dir(root) else {
        return Vec::new();
    };
    let mut themes: Vec<ThemeInfo> = entries
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().map(|t| t.is_dir()).unwrap_or(false))
        .filter_map(|e| e.file_name().to_str().map(str::to_string))
        .filter(|n| valid_theme_name(n))
        .map(|name| {
            let dir = root.join(&name);
            ThemeInfo {
                has_variables: dir.join("variables.css").is_file(),
                has_dock: dir.join("dock.css").is_file(),
                name,
            }
        })
        .collect();
    themes.sort_by(|a, b| a.name.cmp(&b.name));
    themes
}

/// Menyelesaikan `theme://<nama>/<berkas>` menjadi path fisik yang aman.
/// Hanya `variables.css` / `dock.css` yang dilayani; traversal ditolak dua
/// lapis (validasi string + verifikasi prefix hasil `canonicalize`).
pub fn resolve_theme_file(root: &Path, name: &str, file: &str) -> Result<PathBuf, ThemeError> {
    if !valid_theme_name(name) {
        return Err(ThemeError::InvalidName(name.to_string()));
    }
    if !THEME_FILES.contains(&file) {
        return Err(ThemeError::UnknownFile(file.to_string()));
    }
    if file.contains("..") || file.contains('/') || file.contains('\\') {
        return Err(ThemeError::Traversal(file.to_string()));
    }
    let target = root.join(name).join(file);
    if !target.is_file() {
        return Err(ThemeError::NotFound);
    }
    // Lapis kedua: canonicalize lalu pastikan tetap di bawah root tema.
    let canonical_root = fs::canonicalize(root).map_err(|_| ThemeError::NotFound)?;
    let canonical = fs::canonicalize(&target).map_err(|_| ThemeError::NotFound)?;
    if !canonical.starts_with(&canonical_root) {
        return Err(ThemeError::Traversal(file.to_string()));
    }
    Ok(canonical)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_theme(root: &Path, name: &str, variables: bool, dock: bool) {
        let dir = root.join(name);
        fs::create_dir_all(&dir).unwrap();
        if variables {
            fs::write(dir.join("variables.css"), ":root{}").unwrap();
        }
        if dock {
            fs::write(dir.join("dock.css"), ".rail{}").unwrap();
        }
    }

    #[test]
    fn theme_names_are_strict() {
        assert!(valid_theme_name("default"));
        assert!(valid_theme_name("ios-glass"));
        assert!(valid_theme_name("minimal-dark"));
        assert!(!valid_theme_name("Default"));
        assert!(!valid_theme_name("ios_glass"));
        assert!(!valid_theme_name("../etc"));
        assert!(!valid_theme_name("a/b"));
        assert!(!valid_theme_name(""));
        assert!(!valid_theme_name(".hidden"));
    }

    #[test]
    fn scan_lists_themes_sorted_with_capabilities() {
        let dir = tempfile::tempdir().unwrap();
        make_theme(dir.path(), "minimal-dark", true, true);
        make_theme(dir.path(), "default", true, false);
        make_theme(dir.path(), "hanya-dock", false, true);

        let themes = scan_themes(dir.path());
        assert_eq!(
            themes.iter().map(|t| t.name.as_str()).collect::<Vec<_>>(),
            vec!["default", "hanya-dock", "minimal-dark"]
        );
        assert!(themes[0].usable_as_base() && !themes[0].usable_as_dock());
        assert!(!themes[1].usable_as_base() && themes[1].usable_as_dock());
        assert!(themes[2].usable_as_base() && themes[2].usable_as_dock());
    }

    #[test]
    fn missing_root_is_empty() {
        assert!(scan_themes(Path::new("/tidak/ada/themes")).is_empty());
    }

    #[test]
    fn resolve_serves_only_known_css_files() {
        let dir = tempfile::tempdir().unwrap();
        make_theme(dir.path(), "default", true, false);
        let root = dir.path();

        assert!(resolve_theme_file(root, "default", "variables.css").is_ok());
        let err = resolve_theme_file(root, "default", "dock.css").unwrap_err();
        assert_eq!(err, ThemeError::NotFound);
        let err = resolve_theme_file(root, "default", "secret.txt").unwrap_err();
        assert!(matches!(err, ThemeError::UnknownFile(_)));
    }

    #[test]
    fn traversal_attempts_are_rejected() {
        let dir = tempfile::tempdir().unwrap();
        make_theme(dir.path(), "default", true, false);
        let root = dir.path();

        for (name, file) in [
            ("..", "variables.css"),
            ("default/..", "variables.css"),
            ("default", "../variables.css"),
            ("default", "variables.css/../../../etc/passwd"),
        ] {
            let err = resolve_theme_file(root, name, file);
            assert!(err.is_err(), "traversal '{name}/{file}' harus ditolak");
        }
    }

    #[test]
    fn unknown_theme_name_is_rejected() {
        let dir = tempfile::tempdir().unwrap();
        make_theme(dir.path(), "default", true, false);
        assert!(matches!(
            resolve_theme_file(dir.path(), "tidak-ada", "variables.css"),
            Err(ThemeError::NotFound)
        ));
    }

    /// Gate konten bawaan: tema yang dijanjikan charter §9.7 harus lengkap.
    #[test]
    fn shipped_themes_are_present_and_valid() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../themes");
        let themes = scan_themes(&root);
        let names: Vec<&str> = themes.iter().map(|t| t.name.as_str()).collect();
        assert_eq!(
            names,
            vec!["default", "ios-glass", "minimal-dark"],
            "tema bawaan: default, ios-glass, minimal-dark"
        );
        for t in &themes {
            assert!(t.has_variables, "tema '{}' tanpa variables.css", t.name);
            assert!(t.has_dock, "tema '{}' tanpa dock.css", t.name);
        }
    }
}
