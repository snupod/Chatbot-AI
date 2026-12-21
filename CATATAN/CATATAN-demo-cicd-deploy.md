# Catatan — Mode demo dan CI/CD deploy ke VPS

- **Dibuka**: 2026-12-22
- **Ditutup**: 2026-12-22
- **Status**: CI/CD disiapkan; deploy pertama dijalankan GitHub Actions

## Tujuan
Pemilik proyek meminta demo aplikasi ini (pola sama dengan proyek Medical): mode
demo yang datanya dikembalikan ke keadaan awal, lalu CI/CD membangun dan
men-deploy ke VPS. Pemilik menegaskan deploy harus lewat CI/CD, bukan SSH manual.

## Yang dikerjakan
- **Mode demo** (pola Medical):
  - `src/config/demo.rs` — section `Demo` (`DEMO_MODE`, `DEMO_DATABASE`).
  - `src/demo/mod.rs` — salin keadaan database menjadi tabel
    `demo_baseline_<tabel>`, lalu pulihkan saat diminta. Pemulihan menolak
    berjalan bila database aktif bukan `DEMO_DATABASE` (salinan test
    bersuffix `_<angka>` diterima).
  - `src/demo/akun.rs` — akun admin demo `demo@arjuna.test` (sandi
    `demo-arjuna`) plus satu contoh percakapan; idempoten.
  - Command `demo:persiapan` (dengan `--force`), `demo:akun`, `demo:reset`.
  - Middleware `setelah_keluar`: `POST /platform/logout` atau `/logout` pada
    instalasi demo memulihkan data setelah logout.
- **`trust_proxies(["127.0.0.1"])`** di `src/app.rs` supaya skema HTTPS dan IP
  klien terbaca benar di belakang nginx.
- **CI/CD**: `.github/workflows/deploy.yml` berjalan setelah workflow CI
  sukses di `main` (atau manual): build binary release + aset Vite, paket
  rilis (binary + `public/` + `resources/views/`), kirim lewat SSH, buat
  direktori rilis per-SHA, arahkan symlink `current`, jalankan `migrate`,
  `db:seed`, `demo:akun`, `demo:persiapan --force`, lalu restart layanan.
- **Server demo** (`root@109.123.235.168` port `20143`, VPS Ubuntu 24.04 yang
  sama dengan LMS dan Medical):
  - pengguna sistem `ai`; `/opt/ai-server/{releases,shared}` dengan storage
    bersama; `.env` di `/opt/ai-server/shared/.env` (640, ai);
  - database `ai_chat_demo` di MariaDB kontena;
  - Redis DB **2** (Medical DB 0, LMS DB 1) sesuai instruksi pemilik;
  - nginx `ai.snupod.web.id` proxy ke `127.0.0.1:8124` (HTTP dulu; HTTPS
    menyusul setelah sertifikat);
  - unit `ai-server.service` + `ai-server-queue.service`, cron
    `schedule:run` tiap menit.
- **DNS** `ai.snupod.web.id` → `109.123.235.168` sudah dibuat pemilik.
- **Kunci deploy** `ai-server-deploy` dibuat di `%TEMP%\opencode\ai_deploy`
  (di luar repo); kunci publiknya terpasang di `authorized_keys` server.
  Pemilik mengisi secret `DEPLOY_SSH_KEY` di repo GitHub.

## Keputusan dan alasan
| Keputusan | Alasan |
|---|---|
| Deploy lewat GitHub Actions, bukan SSH manual | Instruksi pemilik; rilis konsisten dan bisa diulang |
| Baseline demo berupa tabel salinan di database yang sama | Pola Medical; reset hanya menyentuh database demo yang dikonfigurasi |
| Guard `DEMO_DATABASE` sebelum reset | Reset tidak mungkin menyentuh database lain (mis. `ai_chat` asli) |
| Rilis per-SHA dengan symlink `current` | Rollback cukup mengarahkan symlink ke rilis lama |
| `.env` dan `storage` di `shared/` | Bertahan antar-rilis; tidak pernah ikut repo |
| Artefak rilis: binary + `public/` + `resources/views/` | Sesuai panduan deployment framework (migrasi tertanam di binary) |
| Redis DB 2 | Instruksi pemilik; DB 0 dipakai Medical, DB 1 dipakai LMS |
| Domain `ai.snupod.web.id` | Pilihan pemilik |

## Hasil verifikasi
| Pemeriksaan | Hasil |
|---|---|
| `cargo test --test demo` (10 test) | Lulus |
| Suite penuh `cargo test` (16 target) | Semua target `ok`, 0 gagal |
| `cargo clippy --all-targets -- -D warnings` | Hijau |
| `npm run build` (aset Vite) | Sukses |
| Penyiapan server (nginx, systemd, cron, `.env`, `ai_chat_demo`) | Terpasang |
| Deploy pertama via GitHub Actions | Menunggu hasil |

## Terblokir
- Tidak ada. DNS sudah mengarah ke VPS.

## Lanjutan
- HTTPS dengan Certbot setelah deploy pertama hidup.
- Kredensial relay AI (`AI_APP_URL`, `AI_*_BASE_URL`, kunci API) menyusul di
  `.env` server; tanpa itu relay menjawab 503 jujur.
