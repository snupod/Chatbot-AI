# CATATAN-pertama — Port platform Web AI ke ai-server

Tanggal: 16 Des 2026. Sumber: monolit LMS (modul `ai` utuh, identitas bagian
token/user, pembayaran jalur AI). Semua sumber dibaca dari git LMS saat modul
ai baru saja dipisahkan dari monolit (working tree LMS sedang menghapusnya —
berkas diambil byte-exact dari `git show HEAD:`).

## Struktur

- `src/kernel/` — galat, hasil, proses, waktu (murni; salinan LMS tanpa kontrak).
- `src/adaptor/` — galat, waktu (tipis).
- `src/modules/akun/` — users, api_tokens: register sederhana, login/logout
  sesi, me, ubah profil, ganti sandi, token bearer (POST/DELETE `/api/auth/token`,
  GET `/api/auth/me`), guard `ApiTokens` + fallback sesi.
- `src/modules/chat/` — 8 tabel ai_* + `orders` + `invoices`: sesi CRUD, pesan
  + relay eksternal per tool, stream SSE, tamu berkuota per IP, konsumsi
  billing (pro/gratis/debit/refund-race), pricing admin, checkout Midtrans
  Snap/mock, webhook bertanda tangan SHA-512, dev-settle, pemenuhan idempoten
  (langganan + topup), invoice + PDF + antrean email (jadwal tiap menit).
- `src/modul.rs` — 2 modul + 14 proses; test penjaga: `batas_modul`,
  `batas_framework`, `matriks_uji`.

## Konfigurasi

- DB: MariaDB `ai_platform` (container `Mariadb`, root/root).
- Redis: session DB 3, cache DB 4 (LMS memakai 0/1) — tak bentrok.
- Midtrans: `MIDTRANS_SERVER_KEY` kosong → mode mock (dev-settle); sandbox=true.
- APP_URL `http://127.0.0.1:8124`, CORS origin `http://localhost:5174`
  (credentials true — fallback cookie sesi).
- Relay AI: `AI_DOCUMENTS_*`, `AI_MEDICAL_*`, `AI_SERVICE_TIMEOUT_MS`,
  `AI_FREE_DAILY_MESSAGES`, `AI_MAX_MESSAGES_PER_SESSION` — kosong = 503 jujur.

## Keputusan penting

1. Register langsung terverifikasi (tanpa challenge email) — lihat TUGAS.md.
2. `ai_orders` → `orders`; `invoices` tetap `invoices`; tabel ai_* tak diubah.
3. Tidak ada kontrak kernel — hanya 2 modul, arah akun ← chat searah.
4. Webhook di path `/api/ai/billing/webhook` (publik), sesuai kontrak Web AI;
   LMS meletakkannya di `/api/payments/webhook`.
5. Skema `mariadb://` dipakai di `DATABASE_URL` (driver framework mendukung
   `mariadb://` dan `mysql://` untuk MariaDB).

## Verifikasi port pertama (16 Des 2026)

- `cargo check --all-targets`: exit 0. `cargo clippy --all-targets -- -D warnings`: exit 0. `cargo fmt --check`: exit 0.
- `cargo test`: **126 passed, 0 failed** — lib 11, akun 10, akun_http 9, api 1,
  batas_framework 3, batas_modul 12, chat 47, chat_http 10, matriks_uji 16,
  token_auth 6, welcome 1.
- `cargo run -- migrate`: **15 migrasi jalan** (users+identitas, api_tokens,
  8 tabel ai_*, orders, invoices) tanpa gagal; ulangan "nothing to migrate".
- `cargo run -- db:seed`: sukses — pricing default + 3 topup produk
  (topup_25k/50k/100k dari domain LMS) + user test@example.com; admin env
  kosong dilewati (idempoten).
- `cargo run -- route:list`: path kontrak Web AI lengkap (lihat laporan).
- Smoke (port 8124, curl): `POST /api/auth/token` 200 (token 64 char,
  user 4 field) → `GET /api/auth/me` bearer 200 → `POST /api/ai/sessions` 200
  → list 200 → `GET /api/ai/billing/usage` 200 plan=free → `POST …/messages`
  **503 jujur** (relay belum dikonfigurasi, tanpa tagihan) → `DELETE` sesi 200
  → `DELETE /api/auth/token` 200. Server dimatikan setelah smoke.

## Blocker

- Tidak ada. Catatan: kunci Midtrans sandbox TIDAK ditemukan di .env LMS
  (kosong di working tree maupun riwayat git `69b263f`) — aplikasi berjalan
  mode mock (`PAYMENTS_MOCK=true`); isi `MIDTRANS_SERVER_KEY`/`CLIENT_KEY`
  nanti untuk Snap nyata.
