# ADR-0001 — Fase 0: Hasil Validasi Teknis

| Field | Isi |
| :--- | :--- |
| **Status** | 🔲 **TEMPLATE — belum diisi.** Isi dengan hasil nyata dari mesin target. |
| **Tanggal** | — |
| **Pemilik keputusan** | Penanggung Jawab Proyek |
| **Menggantikan** | — |
| **Terkait** | Charter §11 (Fase 0), D-01, D-03, D-07, D-08, D-09, D-11 |
| **Penanda tangan** | — |

> **Aturan:** ADR ini tidak boleh berstatus "Accepted" sebelum diisi dengan angka
> dan bukti nyata. Template yang ditandatangani tanpa data adalah pelanggaran
> quality gate, bukan kelulusan.

---

## 1. Konteks

Charter menetapkan bahwa Fase 1 tidak dimulai sebelum asumsi teknis paling
berisiko terbukti di mesin target (Mint XFCE, X11). Fase 0 dibangun untuk
membuktikan atau menggugurkan asumsi-asumsi tersebut **sebelum** investasi kode
produk.

Asumsi yang diuji:

| # | Asumsi | Keputusan yang bergantung |
| :--- | :--- | :--- |
| A1 | Jendela transparan kecil dapat meneruskan klik (`setIgnoreCursorEvents`) | D-01, Fase 6 (auto-hide Dock) |
| A2 | Compositor tersedia sehingga transparansi nyata | D-08 |
| A3 | Daftar jendela dapat dibaca **event-driven**, bukan polling | D-09, Fase 5 |
| A4 | Posisi kursor global dapat dibaca dengan biaya rendah | D-09, Fase 6 |
| A5 | Fullscreen dapat dideteksi untuk auto-hide Island/Dock | D-08 |
| A6 | Geometri monitor primer & faktor HiDPI dapat dibaca | D-07, semua penempatan |

---

## 2. Keputusan

**Status akhir:** 🔲 DITERIMA / 🔲 DITERIMA DENGAN SYARAT / 🔲 DITOLAK

**Ringkasan:** *(satu paragraf — apa yang terbukti, apa yang tidak)*

---

## 3. Hasil Terukur

### 3.1 Lingkungan

| Item | Nilai |
| :--- | :--- |
| Tanggal eksekusi | |
| Distro / versi | |
| Desktop / versi XFCE | |
| Sesi | X11 / Wayland |
| Display | |
| Compositor | aktif / mati — nama: |
| WebKitGTK | |
| Versi kernel | |
| Monitor & resolusi | |
| HiDPI scale | |

### 3.2 Hasil probe otomatis

| Check | Status | Angka / detail terukur |
| :--- | :--- | :--- |
| V-01 X11 connect | | |
| V-02 Monitor primer | | WxH @ (x,y) |
| V-03 Compositor | | |
| V-04 Atom EWMH | | n/10 |
| V-05 Event-driven | | PropertyNotify … µs |
| V-06 Fullscreen | | … jendela terdeteksi |
| V-07 Pointer | | avg … µs, peak … µs |
| V-08 HiDPI | | Xft.dpi … → scale … |
| V-09 RSS probe | | … MiB |

**Laporan JSON:** `reports/`
**Verdict:** PASS / PASS WITH WARNINGS / BLOCKED

### 3.3 Hasil uji manual

| Uji | Hasil | Catatan |
| :--- | :--- | :--- |
| C-1 Click-through | lulus / gagal / tidak diuji | |
| C-2 Transparansi nyata | | |
| C-3 Mode solid (compositor mati) | | |
| C-4 Penempatan Top/BottomCenter | | |
| C-5 Sinyal fullscreen | | |
| C-6 Biaya CPU polling kursor | | … % |

---

## 4. Konsekuensi

### 4.1 Jika diterima

- Fase 1 dimulai dengan fondasi yang terbukti.
- Angka baseline (RSS, latensi kursor) menjadi pembanding di Fase 9.
- Warning yang tercatat di §5 menjadi **persyaratan wajib** pada fase terkait,
  bukan catatan opsional.

### 4.2 Jika ditolak atau bersyarat

Tuliskan di sini keputusan apa yang berubah, D-xx baru yang perlu ditambahkan ke
charter, dan fase mana yang terdampak. Penyimpangan dari charter **tidak boleh**
terjadi diam-diam.

---

## 5. Warning & Mitigasi

Isi satu baris per warning. **Warning tanpa mitigasi = gate tidak lulus.**

| # | Warning | Dampak | Mitigasi | Fase penanganan |
| :--- | :--- | :--- | :--- | :--- |
| W-1 | | | | |
| W-2 | | | | |
| W-3 | | | | |

---

## 6. Risiko yang Terbukti Nyata

Diisi jika ada uji yang **gagal**. Ini bukan kegagalan proyek — ini alasan Fase 0
ada. Contoh format:

| # | Risiko | Status | Keputusan tindak lanjut |
| :--- | :--- | :--- | :--- |
| X-01 | Click-through jendela transparan tidak berfungsi | terbuka / tertutup | |
| X-02 | Event-driven tidak tersedia | terbuka / tertutup | |
| X-03 | Compositor tidak dapat diandalkan | terbuka / tertutup | |

---

## 7. Alternatif yang Dipertimbangkan

| Alternatif | Kenapa tidak dipilih (berdasarkan data Fase 0) |
| :--- | :--- |
| | |

---

## 8. Referensi

- `Raa-PockyIsland.md` §10.9 (kondisi khusus), §11 (Fase 0), §12 (quality gates)
- `docs/PHASE0-CHECKLIST.md`
- `docs/PHASE0-RUNBOOK.md`
- `spike/src/main.rs` (implementasi check V-01…V-09)

---

## 9. Tanda Tangan

Dengan menandatangani, Penanggung Jawab Proyek menyatakan bahwa isi ADR ini
mencerminkan hasil eksekusi nyata, bukan perkiraan, dan bahwa Fase 1 layak
dimulai (atau tidak) berdasarkan data di atas.

```
Nama      :
Peran     : Penanggung Jawab Proyek
Keputusan : DITERIMA / DITERIMA DENGAN SYARAT / DITOLAK
Tanggal   :
Catatan   :
```
