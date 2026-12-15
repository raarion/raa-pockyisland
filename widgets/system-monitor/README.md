# System Monitor

Izin: `system:read`. Beban CPU (agregat) dan RAM terpakai/total, dihitung di
backend Rust (`sysinfo`) lewat command `widget_system_stats`. Interval poll
`interval_ms` (number, default 2000, minimum 1000).

Widget **tanpa** izin `system:read` ditolak backend (D-04) — widget
menampilkan status tolakan, aplikasi tetap jalan. Kontrol pemutaran musik
(tombol play/pause/next) **bukan** bagian fase ini: `mpris:read` hanya
membaca; kontrol butuh izin baru lewat revisi dokumen (§10.7) — lihat
widget Music Controller.
