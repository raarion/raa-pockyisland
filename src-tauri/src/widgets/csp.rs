//! CSP per widget (charter D-04, §10.6): ketat untuk semua widget, dan izin
//! `network` di manifest satu-satunya hal yang membuka akses jaringan.
//!
//! Aturan:
//! - `default-src 'none'` — mulai dari nol.
//! - `script-src 'self'` — hanya `script.js` milik widget; **inline `<script>`
//!   tidak diizinkan** (konsisten dengan CSP shell Fase 1).
//! - `style-src 'self' theme: 'unsafe-inline'` — style.css + variabel tema
//!   via `theme://` + atribut style inline.
//! - `connect-src ipc: http://ipc.localhost` — jalur IPC Tauri; ditambah
//!   `https:` **hanya** bila manifest meminta `network`.

/// Membangun header `Content-Security-Policy` untuk widget dengan izin
/// manifest tertentu.
pub fn build_widget_csp(permissions: &[String]) -> String {
    let mut connect = "connect-src ipc: http://ipc.localhost".to_string();
    if permissions.iter().any(|p| p == "network") {
        connect.push_str(" https:");
    }
    format!(
        "default-src 'none'; \
         script-src 'self'; \
         style-src 'self' theme: 'unsafe-inline'; \
         img-src 'self' theme: data:; \
         font-src 'self' data:; \
         {connect}; \
         object-src 'none'; \
         frame-src 'none'; \
         base-uri 'none'; \
         form-action 'none'"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_permissions_means_no_network() {
        let csp = build_widget_csp(&[]);
        assert!(csp.contains("default-src 'none'"));
        assert!(csp.contains("script-src 'self'"));
        assert!(
            !csp.contains("https:"),
            "tanpa izin network, tidak ada https: — {csp}"
        );
        assert!(csp.contains("connect-src ipc: http://ipc.localhost"));
        // jalur IPC tetap ada agar invoke/event berfungsi
        assert!(csp.contains("ipc:"));
    }

    #[test]
    fn network_permission_adds_https() {
        let csp = build_widget_csp(&["network".to_string()]);
        assert!(
            csp.contains("https:"),
            "izin network harus membuka https: — {csp}"
        );
    }

    #[test]
    fn unrelated_permissions_do_not_open_network() {
        let csp = build_widget_csp(&["system:read".into(), "mpris:read".into()]);
        assert!(!csp.contains("https:"), "{csp}");
    }

    #[test]
    fn theme_assets_and_no_eval_everywhere() {
        for perms in [
            vec![],
            vec!["network".to_string()],
            vec!["system:read".to_string()],
        ] {
            let csp = build_widget_csp(&perms);
            assert!(
                csp.contains("theme:"),
                "style/img harus boleh dari theme:// — {csp}"
            );
            assert!(
                !csp.contains("'unsafe-eval'"),
                "eval tidak pernah diizinkan — {csp}"
            );
            assert!(csp.contains("object-src 'none'"));
            assert!(csp.contains("frame-src 'none'"));
        }
    }
}
