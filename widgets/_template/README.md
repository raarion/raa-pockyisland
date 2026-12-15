# Template Widget Resmi

Salin folder ini sebagai titik awal widget baru Anda:

```bash
cd <akar konten>/widgets      # mode dev: repo/widgets — terinstall: ~/.local/share/io.github.raa.pockyisland/widgets
cp -r _template nama-widget-anda
cd nama-widget-anda
$EDITOR widget.json index.html style.css script.js
```

Aturan wajib (charter `Raa-PockyIsland.md` §10.7):

1. **Nama folder = `id`** di `widget.json`, keduanya `kebab-case`.
2. `widget.json` dan `index.html` wajib; `style.css` / `script.js` opsional.
3. Ukuran `width`/`height` 16–2048 px — harus terbaca di 1366x768 (D-13).
4. Izin hanya dari daftar tertutup: `network`, `mpris:read`, `system:read`.
5. `config_schema` tipe yang dikenal: `string`, `number`, `boolean`.
6. Script eksternal saja (`script.js`) — `<script>` inline diblokir CSP.
7. Nama berkas ASCII sederhana; tanpa spasi/karakter `%`.

Widget valid langsung tampil (auto-slot); ubah berkas → tampilan ter-muat
ulang tanpa rebuild dan tanpa restart. Panduan lengkap: `docs/WIDGETS.md`.
