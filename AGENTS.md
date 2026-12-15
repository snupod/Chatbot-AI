# Aturan proyek AI (Arjuna AI Tools)

## Versi dan tag Git (setiap push ke GitLab/GitHub)
Setiap push ke GitLab/GitHub wajib menyertakan penulisan versi dan tag menurut aturan berikut.

- Format utama: Semantic Versioning `MAJOR.MINOR.PATCH`.
  - **MAJOR** (`1.x.x`): perubahan besar yang tidak kompatibel dengan versi sebelumnya (breaking changes), perombakan arsitektur, atau perubahan tampilan/fitur inti secara menyeluruh.
  - **MINOR** (`x.4.x`): penambahan fitur baru yang masih kompatibel dengan versi sebelumnya (backwards-compatible).
  - **PATCH** (`x.x.2`): perbaikan bug, penambalan keamanan (security patch), atau optimasi minor tanpa menambah fitur baru.
- Tahap pengembangan sebelum rilis stabil: tanda hubung setelah nomor patch.
  - `1.0.0-alpha.1` — tahap awal pengujian internal, fitur belum lengkap.
  - `1.0.0-beta.2` — fitur sudah lengkap, pengujian oleh pengguna terbatas.
  - `1.0.0-rc.1` — kandidat rilis final bila tidak ditemukan bug fatal.
  - Build metadata (opsional): `1.0.0+20261211` atau `1.0.0+build.45` (nomor build CI/CD, tanda `+`).
- Mulai dari `0.1.0` selama aplikasi masih dalam tahap pengembangan awal (initial development) hingga siap rilis publik di `1.0.0`. Saat push pertama proyek ini, mulai dari `0.1.0-alpha.1` (tag: `v0.1.0-alpha.1`).
- Awalan `v` hanya untuk penamaan tag di Git atau judul rilis (contoh: `v1.2.0`); tulis angkanya saja (`1.2.0`) di dalam berkas konfigurasi seperti `package.json` atau `composer.json`.
- Reset angka di sebelah kanan ke 0 setiap kali angka di sebelah kirinya naik: `1.2.5` → `1.3.0`, `1.3.0` → `2.0.0`.
