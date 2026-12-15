# Laporan Uji Mesin Target — Fase 2′ (N-1 … N-5)

| Field | Isi |
| :--- | :--- |
| Tanggal (UTC) | 20261215T182811Z |
| Commit diuji | `ff25f38` |
| OS | Linux Mint 22.3 (linuxmint-x86_64) |
| Kernel | 7.0.0-28-generic |
| Sesi / layar | x11 / 1366x768 |
| RAM total | 1673 MB |
| WebKitGTK | 2.52.6-0ubuntu0.24.04.2 |
| rustc / node | 1.100.1 / v22.24.0 |
| Build | debug, `--features tauri/custom-protocol` |
| Skrip | `scripts/phase2-n-check.sh` |

## Ringkasan

| Uji | Hasil |
| :--- | :--- |
| N-1 | FAIL |
| N-2 | PASS |
| N-3 | PASS |
| N-4 | PASS |
| N-5 | PASS |

## Rincian

- **B-1** [PASS] npm ci + gen-icons + npm run build
- **B-2** [PASS] check_widgets.py
- **B-3** [PASS] bash -n semua skrip
- **B-4** [PASS] cargo build (jobs=1, frontend ter-embed)
- **N-1a** [PASS] aplikasi mencapai status 'siap'
- **N-1b** [PASS] log: widget aktif = 5
- **N-1c** [FAIL] kelima jendela widget dibuat — tidak dibuat: jam-analog cuaca system-monitor music-controller calendar
- **N-1d** [PASS] config.json: 5 slot aktif, posisi di dalam layar 1366x768
- **N-1e** [PASS] tidak ada ERROR/panic di log
- **N-1f** [PASS] tampilan: 5 widget terlihat di layar + tray PoKo ada
- **N-2a** [PASS] log: edit style.css memicu reload halaman
- **N-2b** [PASS] tampilan: Jam Analog berbingkai magenta tanpa restart
- **N-2c** [PASS] log: edit variables.css memicu theme:changed
- **N-2d** [PASS] tampilan: warna tema berubah di island/widget
- **N-2e** [PASS] log: folder widget baru langsung berjendela
- **N-2f** [PASS] auto-slot tertulis ke config.json
- **N-2g** [PASS] tampilan: widget baru muncul tanpa restart
- **N-3a** [PASS] log: perubahan manifest memicu recreate jendela
- **N-3b** [PASS] aplikasi tetap hidup
- **N-3c** [PASS] tampilan: System Monitor menampilkan status izin ditolak
- **N-3d** [PASS] backend mencatat penolakan command tanpa izin (ACL + IPC dari widget:// jalan)
- **N-4a** [PASS] Jam Analog berdetak
- **N-4b** [PASS] Cuaca memuat data
- **N-4c** [PASS] System Monitor angka riil
- **N-4d** [PASS] Music Controller menampilkan pemutar aktif
- **N-4e** [PASS] Calendar menandai hari ini
- **N-5a** [PASS] theme di config.json diubah ke minimal-dark
- **N-5b** [PASS] aplikasi start dengan tema minimal-dark
- **N-5c** [PASS] config tidak dianggap rusak
- **N-5d** [PASS] tidak ada 404 theme://
- **N-5e** [PASS] tampilan: seluruh UI (island, dock, widget) gelap

## Memori saat 5 widget aktif (N-1)

RSS per proses (MB; halaman bersama terhitung ganda, jadi TOTAL adalah batas atas):

```
WebKitWebProces 157,4
WebKitWebProces 184,0
WebKitWebProces 156,9
WebKitWebProces 193,0
raa-pockyisland 172,0
WebKitWebProces 187,5
WebKitWebProces 178,5
WebKitWebProces 189,2
WebKitNetworkPr 62,4
WebKitWebProces 189,3
WebKitWebProces 157,4
WebKitWebProces 178,4
TOTAL 2006,1
```

Acuan charter §14: ~150–250 MB untuk 5–8 widget.

## Catatan

- N-3 asli meminta "pelanggaran tercatat di log"; widget System Monitor bawaan berhenti di sisi klien saat izin hilang, jadi pencatatan backend diuji lewat widget probe sementara (N-3d).
- Widget uji sementara dihapus dan berkas widget/tema dipulihkan lewat `git checkout` setelah uji.
- Tangkapan layar disimpan lokal (`reports/local/`, git-ignored) dan tidak di-commit.

## Bukti log (disanitasi, 50 baris terakhir yang relevan)

```
2026-12-15T21:28:03.982328Z  INFO manifest widget 'system-monitor' berubah — recreate jendela
2026-12-15T21:28:04.082532Z  WARN slot widget: widget 'uji-folder-baru' tidak ada di folder widgets/ — slot diabaikan
2026-12-15T21:28:04.743510Z  INFO jendela widget 'calendar' dibuat (260x240 @ (1082,24))
2026-12-15T21:28:05.497234Z  INFO jendela widget 'cuaca' dibuat (320x180 @ (1022,280))
2026-12-15T21:28:05.526041Z  WARN widget 'system-monitor' memanggil 'widget_system_stats' tanpa izin 'system:read' — ditolak & dicatat
2026-12-15T21:28:06.294540Z  INFO jendela widget 'jam-analog' dibuat (220x220 @ (1122,476))
2026-12-15T21:28:07.591072Z  INFO jendela widget 'music-controller' dibuat (320x110 @ (686,24))
2026-12-15T21:28:08.431004Z  INFO jendela widget 'system-monitor' dibuat (260x150 @ (746,150))
2026-12-15T21:28:08.431173Z  INFO widget aktif: 5 (diaktifkan: ["calendar", "cuaca", "jam-analog", "music-controller", "system-monitor"], auto-slot baru: [], ditolak: 0, di-skip: 1)
2026-12-15T21:28:22.676856Z  INFO widget 'uji-acl-probe' terdeteksi — muat tanpa restart
2026-12-15T21:28:22.681523Z  INFO auto-slot untuk widget baru: ["uji-acl-probe"] (tertulis ke config.json)
2026-12-15T21:28:22.681850Z  WARN slot widget: widget 'uji-folder-baru' tidak ada di folder widgets/ — slot diabaikan
2026-12-15T21:28:23.116130Z  INFO jendela widget 'calendar' dibuat (260x240 @ (1082,24))
2026-12-15T21:28:23.896151Z  INFO jendela widget 'cuaca' dibuat (320x180 @ (1022,280))
2026-12-15T21:28:24.669014Z  INFO jendela widget 'jam-analog' dibuat (220x220 @ (1122,476))
2026-12-15T21:28:25.459094Z  INFO jendela widget 'music-controller' dibuat (320x110 @ (686,24))
2026-12-15T21:28:26.260261Z  INFO jendela widget 'system-monitor' dibuat (260x150 @ (746,150))
2026-12-15T21:28:26.517054Z  INFO jendela widget 'uji-acl-probe' dibuat (160x60 @ (1182,24))
2026-12-15T21:28:26.517223Z  INFO widget aktif: 6 (diaktifkan: ["calendar", "cuaca", "jam-analog", "music-controller", "system-monitor", "uji-acl-probe"], auto-slot baru: ["uji-acl-probe"], ditolak: 0, di-skip: 1)
2026-12-15T21:28:27.234590Z  WARN widget 'uji-acl-probe' memanggil 'widget_system_stats' tanpa izin 'system:read' — ditolak & dicatat
2026-12-15T21:28:27.237029Z  WARN widget 'uji-acl-probe' memanggil 'widget_mpris_state' tanpa izin 'mpris:read' — ditolak & dicatat
2026-12-15T21:28:27.965646Z  INFO manifest widget 'system-monitor' berubah — recreate jendela
2026-12-15T21:28:27.968598Z  WARN slot widget: widget 'uji-folder-baru' tidak ada di folder widgets/ — slot diabaikan
2026-12-15T21:28:27.968705Z  WARN slot widget: widget 'uji-acl-probe' tidak ada di folder widgets/ — slot diabaikan
2026-12-15T21:28:28.348001Z  INFO jendela widget 'calendar' dibuat (260x240 @ (1082,24))
2026-12-15T21:28:29.160539Z  INFO jendela widget 'cuaca' dibuat (320x180 @ (1022,280))
2026-12-15T21:28:29.976712Z  INFO jendela widget 'jam-analog' dibuat (220x220 @ (1122,476))
2026-12-15T21:28:30.768407Z  INFO jendela widget 'music-controller' dibuat (320x110 @ (686,24))
2026-12-15T21:28:31.550749Z  INFO jendela widget 'system-monitor' dibuat (260x150 @ (746,150))
2026-12-15T21:28:31.550964Z  INFO widget aktif: 6 (diaktifkan: ["calendar", "cuaca", "jam-analog", "music-controller", "system-monitor"], auto-slot baru: [], ditolak: 0, di-skip: 1)
2026-12-15T21:30:08.769722Z  WARN slot widget: widget 'uji-folder-baru' tidak ada di folder widgets/ — slot diabaikan
2026-12-15T21:30:08.769771Z  WARN slot widget: widget 'uji-acl-probe' tidak ada di folder widgets/ — slot diabaikan
2026-12-15T21:30:09.843706Z  INFO jendela widget 'calendar' dibuat (260x240 @ (1082,24))
2026-12-15T21:30:10.047893Z  INFO jendela widget 'cuaca' dibuat (320x180 @ (1022,280))
2026-12-15T21:30:10.254170Z  INFO jendela widget 'jam-analog' dibuat (220x220 @ (1122,476))
2026-12-15T21:30:10.456711Z  INFO jendela widget 'music-controller' dibuat (320x110 @ (686,24))
2026-12-15T21:30:10.659150Z  INFO jendela widget 'system-monitor' dibuat (260x150 @ (746,150))
2026-12-15T21:30:10.659386Z  INFO widget aktif: 5 (diaktifkan: ["calendar", "cuaca", "jam-analog", "music-controller", "system-monitor"], auto-slot baru: [], ditolak: 0, di-skip: 1)
2026-12-15T21:30:10.661928Z  INFO hot reload aktif: ~/proyek/raa-pockyisland/src-tauri/../widgets + ~/proyek/raa-pockyisland/src-tauri/../themes (debounce 200 ms)
2026-12-15T21:30:10.868915Z  INFO jendela 'island' dibuat (410x69 @ (478,0))
2026-12-15T21:30:11.085155Z  INFO jendela 'dock' dibuat (683x77 @ (342,691))
2026-12-15T21:30:11.275520Z  INFO jendela 'panel' dibuat (574x353 @ (396,208))
2026-12-15T21:30:11.453554Z  INFO jendela 'settings' dibuat (628x399 @ (369,185))
2026-12-15T21:30:11.629631Z  INFO jendela 'diagnostics' dibuat (710x476 @ (328,146))
2026-12-15T21:30:11.685670Z  INFO Raa-PockyIsland v0.1.0 siap — outcome config: LoadedCurrent, widget aktif: 5
2026-12-15T21:30:14.111062Z ERROR asset not found: diagnostics.html
2026-12-15T21:30:14.111832Z ERROR asset not found: panel.html
2026-12-15T21:30:14.112985Z ERROR asset not found: island.html
2026-12-15T21:30:14.113081Z ERROR asset not found: dock.html
2026-12-15T21:30:14.114030Z ERROR asset not found: settings.html
```
