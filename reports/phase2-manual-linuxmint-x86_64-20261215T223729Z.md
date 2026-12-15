# Laporan Uji Mesin Target — Fase 2′ (N-1 … N-5)

| Field | Isi |
| :--- | :--- |
| Tanggal (UTC) | 20261215T223729Z |
| Commit diuji | `93fc580` |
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
| N-1 | PASS |
| N-2 | PASS |
| N-3 | PASS |
| N-4 | PASS |
| N-5 | FAIL |

## Rincian

- **B-1** [PASS] npm ci + gen-icons + npm run build
- **B-2** [PASS] check_widgets.py
- **B-3** [PASS] bash -n semua skrip
- **B-4** [PASS] cargo build (jobs=1, frontend ter-embed)
- **N-1a** [PASS] aplikasi mencapai status 'siap'
- **N-1b** [PASS] log: widget aktif = 5
- **N-1c** [PASS] kelima jendela widget dibuat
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
- **N-5b** [FAIL] aplikasi start dengan tema minimal-dark — ** (process:27176): ERROR **: 06:29:04.554: WebProcess didn't exit as expected after the UI process connection was closed |  | ** (process:27166): ERROR **: 06:29:04.622: WebProcess didn't exit as expected after the UI process connection was closed

## Memori saat 5 widget aktif (N-1)

Kolom: proses, RSS (MB), PSS (MB). PSS membagi halaman bersama secara adil, jadi TOTAL PSS ≈ pemakaian nyata; TOTAL RSS adalah batas atas.

```
WebKitWebProces 161,4 40,1
WebKitWebProces 190,1 58,1
raa-pockyisland 177,4 78,1
WebKitWebProces 182,2 53,2
WebKitWebProces 160,1 39,0
WebKitWebProces 185,5 54,8
WebKitNetworkPr 56,7 27,0
WebKitWebProces 188,1 56,8
WebKitWebProces 189,2 56,6
WebKitWebProces 162,3 40,3
WebKitWebProces 189,3 60,4
WebKitWebProces 185,6 56,2
TOTAL 2027,8 620,6
```

Acuan charter §14: ~150–250 MB untuk 5–8 widget.

## Catatan

- N-3 asli meminta "pelanggaran tercatat di log"; widget System Monitor bawaan berhenti di sisi klien saat izin hilang, jadi pencatatan backend diuji lewat widget probe sementara (N-3d).
- Widget uji sementara dihapus dan berkas widget/tema dipulihkan lewat `git checkout` setelah uji.
- Tangkapan layar disimpan lokal (`reports/local/`, git-ignored) dan tidak di-commit.

## Bukti log (disanitasi, 50 baris terakhir yang relevan)

```
2026-12-15T22:57:45.807933Z  INFO Raa-PockyIsland v0.1.0 siap — outcome config: CreatedDefault, widget aktif: 5
2026-12-15T22:57:49.526307Z  WARN command 'diagnostics_snapshot' ditolak dari jendela 'dock' — pelanggaran ACL dicatat
2026-12-15T22:57:49.883492Z  WARN command 'diagnostics_snapshot' ditolak dari jendela 'panel' — pelanggaran ACL dicatat
2026-12-15T22:57:50.230286Z  WARN command 'diagnostics_snapshot' ditolak dari jendela 'island' — pelanggaran ACL dicatat
2026-12-15T22:58:32.769942Z  INFO konten widget 'jam-analog' berubah — reload halaman
2026-12-15T22:58:46.553334Z  INFO tema berubah — memperingatkan semua jendela
2026-12-15T22:58:59.797249Z  INFO widget 'uji-folder-baru' terdeteksi — muat tanpa restart
2026-12-15T22:58:59.803582Z  INFO auto-slot untuk widget baru: ["uji-folder-baru"] (tertulis ke config.json)
2026-12-15T22:59:00.308152Z  INFO jendela widget 'calendar' dibuat (260x240 @ (1082,24))
2026-12-15T22:59:01.060532Z  INFO jendela widget 'cuaca' dibuat (320x180 @ (1022,280))
2026-12-15T22:59:01.850083Z  INFO jendela widget 'jam-analog' dibuat (220x220 @ (1122,476))
2026-12-15T22:59:03.185946Z  INFO jendela widget 'music-controller' dibuat (320x110 @ (686,24))
2026-12-15T22:59:04.066270Z  INFO jendela widget 'system-monitor' dibuat (260x150 @ (746,150))
2026-12-15T22:59:04.331469Z  INFO jendela widget 'uji-folder-baru' dibuat (220x140 @ (1122,24))
2026-12-15T22:59:04.331640Z  INFO widget aktif: 6 (diaktifkan: ["calendar", "cuaca", "jam-analog", "music-controller", "system-monitor", "uji-folder-baru"], auto-slot baru: ["uji-folder-baru"], ditolak: 0, di-skip: 1)
2026-12-15T22:59:24.454170Z  INFO tema berubah — memperingatkan semua jendela
2026-12-15T22:59:24.456988Z  INFO konten widget 'jam-analog' berubah — reload halaman
2026-12-15T22:59:24.460753Z  WARN widget 'uji-folder-baru' tidak valid lagi — jendela ditutup
2026-12-15T22:59:28.637350Z  INFO manifest widget 'system-monitor' berubah — recreate jendela
2026-12-15T22:59:28.640363Z  WARN slot widget: widget 'uji-folder-baru' tidak ada di folder widgets/ — slot diabaikan
2026-12-15T22:59:29.134634Z  INFO jendela widget 'calendar' dibuat (260x240 @ (1082,24))
2026-12-15T22:59:29.158376Z  WARN widget 'system-monitor' memanggil 'widget_system_stats' tanpa izin 'system:read' — ditolak & dicatat
2026-12-15T22:59:29.894190Z  INFO jendela widget 'cuaca' dibuat (320x180 @ (1022,280))
2026-12-15T22:59:30.687034Z  INFO jendela widget 'jam-analog' dibuat (220x220 @ (1122,476))
2026-12-15T22:59:31.981164Z  INFO jendela widget 'music-controller' dibuat (320x110 @ (686,24))
2026-12-15T22:59:32.785375Z  INFO jendela widget 'system-monitor' dibuat (260x150 @ (746,150))
2026-12-15T22:59:32.785545Z  INFO widget aktif: 5 (diaktifkan: ["calendar", "cuaca", "jam-analog", "music-controller", "system-monitor"], auto-slot baru: [], ditolak: 0, di-skip: 1)
2026-12-15T22:59:45.468619Z  INFO widget 'uji-acl-probe' terdeteksi — muat tanpa restart
2026-12-15T22:59:45.472874Z  INFO auto-slot untuk widget baru: ["uji-acl-probe"] (tertulis ke config.json)
2026-12-15T22:59:45.473179Z  WARN slot widget: widget 'uji-folder-baru' tidak ada di folder widgets/ — slot diabaikan
2026-12-15T22:59:45.896242Z  INFO jendela widget 'calendar' dibuat (260x240 @ (1082,24))
2026-12-15T22:59:46.680504Z  INFO jendela widget 'cuaca' dibuat (320x180 @ (1022,280))
2026-12-15T22:59:47.464827Z  INFO jendela widget 'jam-analog' dibuat (220x220 @ (1122,476))
2026-12-15T22:59:48.272037Z  INFO jendela widget 'music-controller' dibuat (320x110 @ (686,24))
2026-12-15T22:59:49.090847Z  INFO jendela widget 'system-monitor' dibuat (260x150 @ (746,150))
2026-12-15T22:59:49.331514Z  INFO jendela widget 'uji-acl-probe' dibuat (160x60 @ (1182,24))
2026-12-15T22:59:49.331684Z  INFO widget aktif: 6 (diaktifkan: ["calendar", "cuaca", "jam-analog", "music-controller", "system-monitor", "uji-acl-probe"], auto-slot baru: ["uji-acl-probe"], ditolak: 0, di-skip: 1)
2026-12-15T22:59:50.040658Z  WARN widget 'uji-acl-probe' memanggil 'widget_system_stats' tanpa izin 'system:read' — ditolak & dicatat
2026-12-15T22:59:50.043044Z  WARN widget 'uji-acl-probe' memanggil 'widget_mpris_state' tanpa izin 'mpris:read' — ditolak & dicatat
2026-12-15T22:59:50.700223Z  INFO manifest widget 'system-monitor' berubah — recreate jendela
2026-12-15T22:59:50.703280Z  WARN slot widget: widget 'uji-folder-baru' tidak ada di folder widgets/ — slot diabaikan
2026-12-15T22:59:50.703386Z  WARN slot widget: widget 'uji-acl-probe' tidak ada di folder widgets/ — slot diabaikan
2026-12-15T22:59:51.083678Z  INFO jendela widget 'calendar' dibuat (260x240 @ (1082,24))
2026-12-15T22:59:51.839386Z  INFO jendela widget 'cuaca' dibuat (320x180 @ (1022,280))
2026-12-15T22:59:52.609867Z  INFO jendela widget 'jam-analog' dibuat (220x220 @ (1122,476))
2026-12-15T22:59:53.889245Z  INFO jendela widget 'music-controller' dibuat (320x110 @ (686,24))
2026-12-15T22:59:54.670086Z  INFO jendela widget 'system-monitor' dibuat (260x150 @ (746,150))
2026-12-15T22:59:54.670260Z  INFO widget aktif: 6 (diaktifkan: ["calendar", "cuaca", "jam-analog", "music-controller", "system-monitor"], auto-slot baru: [], ditolak: 0, di-skip: 1)
2026-12-15T23:29:12.586002Z  WARN slot widget: widget 'uji-folder-baru' tidak ada di folder widgets/ — slot diabaikan
2026-12-15T23:29:12.586168Z  WARN slot widget: widget 'uji-acl-probe' tidak ada di folder widgets/ — slot diabaikan
```
