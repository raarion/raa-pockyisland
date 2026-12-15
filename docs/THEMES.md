# Panduan Tema

> Seluruh tampilan Raa-PockyIsland dikendalikan lewat berkas — ubah CSS,
> tampilan ikut berganti tanpa rebuild dan tanpa restart (charter §9.7,
> Fase 2′). Dokumen ini adalah referensi variabel resmi + cara membuat
> tema sendiri.

- [Cara kerja tema](#1-cara-kerja-tema)
- [Referensi variabel lengkap](#2-referensi-variabel)
- [Tema bawaan](#3-tema-bawaan)
- [Membuat tema sendiri](#4-membuat-tema-sendiri)
- [Hot reload tema](#5-hot-reload-tema)

---

## 1. Cara kerja tema

Satu tema = satu folder di `themes/`:

```
themes/
├── default/        # tema dasar — identitas PoKo
│   ├── variables.css   # WAJIB — seluruh set variabel CSS
│   └── dock.css       # tampilan Dock (§9.3: "tampilan dikendalikan dock.css")
├── ios-glass/      # kaca putih pekat ala dock iOS
└── minimal-dark/   # gelap datar tanpa bayangan
```

Pemuatan berlapis (semua jendela, termasuk jendela widget):

1. `src/shared/theme.css` (ter-bundle) — dasar yang selalu ada.
2. `theme://<config.theme>/variables.css` — tema aktif, menimpa nilai dasar.
3. Jendela Dock menambah `theme://<config.dock.dock_theme>/dock.css`.

Pemilihan tema dari `config.json` (§B.1):

```json
{
  "theme": "default",
  "dock": { "dock_theme": "ios-glass" }
}
```

`config.theme` boleh berbeda dari `dock.dock_theme` — mis. tema dasar
gelap dengan dock bergaya iOS Glass.

## 2. Referensi variabel

Setiap tema **menyertakan seluruh set** (tema berdiri sendiri — widget
hanya memuat satu berkas). Salin dari `themes/default/variables.css`
lalu ubah.

| Variabel | Arti | Default |
| :--- | :--- | :--- |
| `--poko-accent` | aksen utama PoKo | `#f5a0ac` |
| `--poko-accent-strong` | aksen tekan (jarum detik, indikator) | `#e2758a` |
| `--poko-ink` | tinta di atas aksen | `#1c1b22` |
| `--poko-paper` | latar kertas | `#f7f5f2` |
| `--surface-glass` | permukaan kaca (kartu widget, island) | `rgba(255,255,255,.55)` |
| `--surface-glass-strong` | kaca pekat (dock, elemen aktif) | `rgba(255,255,255,.78)` |
| `--surface-solid` | pengganti opak saat mode solid (D-08) | `#efece7` |
| `--surface-border` | garis tepi permukaan | `rgba(0,0,0,.12)` |
| `--dock-rail-bg` | latar rel Dock | `rgba(255,255,255,.72)` |
| `--dock-rail-border` | garis tepi rel Dock | `rgba(0,0,0,.12)` |
| `--dock-rail-radius` | radius sudut rel Dock | `999px` |
| `--dock-rail-shadow` | bayangan rel Dock | `0 8px 28px rgba(0,0,0,.2)` |
| `--dock-icon-size` | ukuran ikon Dock | `34px` |
| `--dock-indicator` | titik aplikasi berjalan | `#e2758a` |
| `--dock-slot-bg` | latar slot ikon | `rgba(0,0,0,.06)` |
| `--radius-pill` | radius pil penuh | `999px` |
| `--radius-card` | radius kartu/widget | `14px` |
| `--gap-xs` / `--gap-s` / `--gap-m` / `--gap-l` | jarak bersarang | `4/8/12/20px` |
| `--text-body` / `--text-small` / `--text-tiny` | ukuran teks | `14/12/10px` |
| `--text-strong` | teks utama | `#17161d` |
| `--text-muted` | teks sekunder | `rgba(28,27,34,.62)` |
| `--ease-spring` | kurva animasi lenting | `cubic-bezier(.34,1.56,.64,1)` |
| `--dur-fast` / `--dur-mid` | durasi animasi | `120ms` / `220ms` |

Aturan mode solid (WAJIB ada di setiap tema — D-08): saat compositor mati,
host menandai `:root[data-solid-mode="true"]` dan semua permukaan transparan
harus menutup:

```css
:root[data-solid-mode="true"] {
  --surface-glass: var(--surface-solid);
  --surface-glass-strong: var(--surface-solid);
  --dock-rail-bg: var(--surface-solid);
}
```

## 3. Tema bawaan

| Tema | Karakter | cocok untuk |
| :--- | :--- | :--- |
| `default` | identitas PoKo — kaca hangat, aksen merah muda | sehari-hari |
| `ios-glass` | kaca putih tebal, ikon dock besar 48px, indikator biru | tampilan iOS |
| `minimal-dark` | gelap datar, radius kecil, tanpa bayangan | layar malam |

Semua tema bawaan memiliki `variables.css` + `dock.css` lengkap — verifikasi
dengan `python3 scripts/check_widgets.py` (berlaku juga untuk tema).

## 4. Membuat tema sendiri

1. Salin `themes/default/` → `themes/nama-tema/` (kebab-case).
2. Ubah nilai variabel di `variables.css` — **jangan menghapus variabel
   apa pun**; tema parsial membuat tampilan campur aduk.
3. Sesuaikan `dock.css` bila perlu (struktur `.rail`, `.slot`,
   `.slot.running::after` dijaga oleh Dock di Fase 4′–5′).
4. Pastikan blok `[data-solid-mode="true"]` tetap ada.
5. Cek kontras: teks di atas `--surface-glass` harus tetap terbaca
   (aksesibilitas dasar — gate Fase 6′).
6. Validasi: `python3 scripts/check_widgets.py`.
7. Pilih tema: set `"theme": "nama-tema"` di `config.json` lalu simpan —
   semua jendela (termasuk widget) mengikuti tanpa restart.

## 5. Hot reload tema

Host memantau `themes/` (debounce 200 ms). Menyimpan `variables.css` /
`dock.css` mengirim event `theme:changed` ke semua jendela; setiap
jendela memuat ulang berkas tema dengan cache-buster — perubahan langsung
terlihat tanpa restart. Event baca (open/close) tidak ditindak agar tidak
terbentuk loop (lihat [WIDGETS.md §6](WIDGETS.md#6-hot-reload)).
