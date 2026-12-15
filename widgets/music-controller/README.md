# Music Controller

Izin: `mpris:read`. Menampilkan pemutar MPRIS aktif (judul — artis — status)
lewat command `widget_mpris_state` (D-Bus via zbus, read-only).

- `interval_ms` (number, default 2000, minimum 1000) — interval poll.
- Pemutar yang sedang bermain selalu diprioritaskan.
- Tanpa sesi D-Bus / tanpa pemutar: empty state, bukan error.

**Read-only di fase ini.** Daftar izin charter tertutup (`network`,
`mpris:read`, `system:read`); menambahkan kontrol pemutaran
(play/pause/next) memerlukan izin baru (mis. `mpris:control`) yang hanya
sah lewat revisi dokumen yang disetujui Penanggung Jawab Proyek (§10.7).
