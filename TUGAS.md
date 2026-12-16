# TUGAS — ai-server (backend platform Web AI)

Aplikasi Laravel for Rust terpisah dari LMS: akun sendiri, DB MariaDB sendiri
(`ai_platform`), billing Midtrans sendiri, relay layanan chatbot sendiri.
Pola modular monolith diadopsi penuh dari LMS (kernel, adaptor, 5 kategori
test, penjaga batas). Sumber port: `LMS/src/modules/ai`, bagian identitas
(user/token API), dan jalur AI modul pembayaran LMS.

## Status port awal

| Pekerjaan | Modul | Status | Catatan |
|---|---|---|---|
| Scaffold + konfigurasi (.env, MariaDB ai_platform, redis 3/4, Midtrans) | - | Selesai | port 8124, CORS 5174 |
| Salin .agents/skills + pola AGENTS dari LMS | - | Selesai | 9 skill |
| Kernel/adaptor/modul.rs + 3 test penjaga | semua | Selesai | batas_modul, batas_framework, matriks_uji |
| Modul akun (users, api_tokens, token bearer, sesi) | akun | Berjalan | register sederhana, tanpa email challenge |
| Modul chat (ai_* + orders + invoices + webhook + invoice + SSE) | chat | Berjalan | port modul ai LMS + jalur AI pembayaran LMS |
| Seeder harga bawaan + 3 topup + admin env | chat/akun | Selesai | idempoten; admin lewat ADMIN_EMAIL/ADMIN_PASSWORD |
| Smoke server (token → me → sessions → relay 503 → cabut) | - | Selesai | port 8124; relay tanpa layanan 503 jujur |

## Daftar proses per modul

| ID | Proses | Status | Alur | Sukses | Gagal | Peringatan | Performa | Catatan |
|---|---|---|---|---|---|---|---|---|
| akun_daftar | Pendaftaran akun publik | Berjalan | ✓ | - | ✓ | ✓ | - | #001 register langsung terverifikasi |
| akun_masuk | Masuk & keluar sesi | Berjalan | ✓ | ✓ | ✓ | ✓ | - | #001 domain murni |
| akun_profil | Profil sendiri & ganti kata sandi | Berjalan | ✓ | ✓ | ✓ | ✓ | - | #001 domain + HTTP |
| akun_token_api | Token API bearer untuk Web AI | Berjalan | - | ✓ | ✓ | - | - | #001 token_auth diporting |
| chat_sesi | Sesi AI: CRUD milik sendiri dan relay pesan | Berjalan | ✓ | ✓ | ✓ | ✓ | - | #002 |
| chat_relay | Relay pesan ke layanan AI eksternal per tool | Berjalan | ✓ | ✓ | ✓ | ✓ | - | #002 |
| chat_tamu | Pesan tamu publik dengan kuota per IP | Berjalan | ✓ | - | ✓ | ✓ | - | #002 |
| chat_konsumsi | Konsumsi billing pesan: keputusan pro/gratis/debit | Berjalan | ✓ | ✓ | ✓ | ✓ | - | #002 |
| chat_token | Estimasi token dan biaya pesan per 1M token | Berjalan | ✓ | ✓ | ✓ | ✓ | - | #002 |
| chat_harga | Pengaturan harga dan produk AI (admin) | Berjalan | ✓ | ✓ | ✓ | ✓ | - | #002 |
| chat_pembayaran | Checkout AI: order, Midtrans Snap/mock, dev-settle | Berjalan | ✓ | ✓ | ✓ | ✓ | - | #003 |
| chat_webhook | Webhook gateway: tanda tangan SHA-512, pemetaan & transisi status | Berjalan | ✓ | ✓ | ✓ | ✓ | - | #003 |
| chat_invoice | Invoice: nomor deterministik, PDF minimal, antrean email | Berjalan | ✓ | ✓ | ✓ | ✓ | - | #003 |
| chat_pemenuhan | Pemenuhan order AI: langganan & top-up idempoten | Berjalan | ✓ | ✓ | ✓ | ✓ | - | #002 |

## Keputusan port

1. **Register tanpa verifikasi email**: akun baru langsung `email_verified_at`.
   Alasan: MAIL dev = `log` (tidak ada email nyata), alur OTP/challenge LMS
   sengaja tidak diporting; platform AI butuh register/login/logout/me/ganti
   sandi minimal. Upgrade path: port challenge email bila perlu.
2. **`ai_orders` → `orders`**: modul chat satu-satunya pemilik order + invoice
   di aplikasi ini, jadi tidak perlu prefix `ai_`. Tabel ai_* lain dipertahankan
   namanya (kontrak data & seeder mengikuti nilai domain LMS).
3. **Kontrak `PemenuhOrderAi` dihapus**: pemanggil-pemenuh kini satu modul
   (`chat`), jadi langsung panggil actions — tidak ada kontrak lintas modul.
4. **`DATABASE_URL` memakai skema `mariadb://`** (didukung driver framework;
   LMS memakai `mysql://` — dua-duanya dialirkan ke backend yang sama).
5. **Guard token + fallback sesi** dipertahankan persis LMS (bearer `api_tokens`
   atau cookie sesi web).

## Catatan kerja

- `CATATAN/CATATAN-pertama.md` — catatan port perdana.
