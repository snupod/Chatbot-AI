# TUGAS — ai-server (platform Web AI full-stack)

Aplikasi Laravel for Rust terpisah dari LMS: akun sendiri, DB MariaDB sendiri
(`ai_chat`), billing Midtrans sendiri, relay layanan chatbot sendiri,
plus UI Web AI sebagai halaman Inertia (tema gelap slate, aksen teal/emerald,
wordmark "Arjuna AI"). Pola modular monolith diadopsi penuh dari LMS (kernel,
adaptor, 5 kategori test, penjaga batas). Sumber port: `LMS/src/modules/ai`,
bagian identitas (user/token API), jalur AI modul pembayaran LMS, dan
`Projects/AI/src/**` (konsol chat: stream.ts, Markdown, Thread/Composer/Sidebar).

## Status port awal

| Pekerjaan | Modul | Status | Catatan |
|---|---|---|---|
| Scaffold + konfigurasi (.env, MariaDB ai_chat, redis 3/4, Midtrans) | - | Selesai | port 8124, CORS 5174 |
| Salin .agents/skills + pola AGENTS dari LMS | - | Selesai | 9 skill |
| Kernel/adaptor/modul.rs + 3 test penjaga | semua | Selesai | batas_modul, batas_framework, matriks_uji |
| Modul akun (users, api_tokens, token bearer, sesi) | akun | Selesai | register sederhana, tanpa email challenge |
| Modul chat (ai_* + orders + invoices + webhook + invoice + SSE) | chat | Selesai | port modul ai LMS + jalur AI pembayaran LMS |
| Seeder harga bawaan + 3 topup + admin env | chat/akun | Selesai | idempoten; admin lewat ADMIN_EMAIL/ADMIN_PASSWORD |
| Smoke server (token → me → sessions → relay 503 → cabut) | - | Selesai | port 8124; relay tanpa layanan 503 jujur |
| Auth sesi web: /login, /register, /logout + pengaturan (page-handler akun) | akun | Selesai | handler tipis di atas actions existing; register langsung aktif |
| Shared props Inertia (auth.user + saldo/langganan, flash) | - | Selesai | saldo & langganan dibaca lewat actions::status_platform (chat) |
| Halaman web chat: /, /chat, /pemakaian, /tagihan (+checkout/settle) | chat | Selesai | dasbor publik; checkout mock → flash order |
| UI Inertia (konsol chat + streaming + markdown) | - | Selesai | port Projects/AI; dependensi react-markdown, remark-gfm, lucide-react, clsx, tailwind-merge |
| Test web: tests/akun_web.rs (8) + tests/chat_web.rs (8) | - | Selesai | termasuk smoke streaming delta→done via sesi web |
| Git init + commit + tag v0.1.0-alpha.1 + push snupod/ai-server | - | Selesai | single-branch main |
| Halaman marketing publik `/` + area `/platform` (restukturisasi rute) | - | Selesai | #004 path lama → 301; auth & dasbor pindah ke /platform |
| Suite performa tests/performa (12 proses) + helper src/testing/performa.rs | - | Selesai | #004 memulihkan matriks_uji yang rusak sejak b5be079 |
| Upgrade laravel-rust 0.3.0 → 0.4.0 | - | Selesai | panduan docs/upgrade.md v0.4.0; `one_of` array + signature `RequestGuard` `&mut Request`; clippy & test hijau |
| Mode demo (baseline, akun demo, reset saat logout) | demo | Selesai | #005 `demo:persiapan`/`demo:akun`/`demo:reset`; `tests/demo` (10 test) |
| CI/CD deploy demo ke VPS `ai.snupod.web.id` | - | Berjalan | #005 `.github/workflows/deploy.yml`; server `/opt/ai-server` siap; menunggu hasil Actions |

## Daftar proses per modul

| ID | Proses | Status | Alur | Sukses | Gagal | Peringatan | Performa | Catatan |
|---|---|---|---|---|---|---|---|---|
| akun_daftar | Pendaftaran akun publik | Selesai | ✓ | ✓ | ✓ | ✓ | ✓ | #001 register langsung terverifikasi |
| akun_masuk | Masuk & keluar sesi | Selesai | ✓ | ✓ | ✓ | ✓ | ✓ | #001 domain murni + web sesi |
| akun_profil | Profil sendiri & ganti kata sandi | Selesai | ✓ | ✓ | ✓ | ✓ | ✓ | #001 domain + HTTP + web |
| akun_token_api | Token API bearer untuk Web AI | Selesai | ✓ | ✓ | ✓ | ✓ | ✓ | #001 token_auth diporting |
| chat_sesi | Sesi AI: CRUD milik sendiri dan relay pesan | Selesai | ✓ | ✓ | ✓ | ✓ | ✓ | #002 |
| chat_relay | Relay pesan ke layanan AI eksternal per tool | Selesai | ✓ | ✓ | ✓ | ✓ | ✓ | #002 |
| chat_tamu | Pesan tamu publik dengan kuota per IP | Selesai | ✓ | ✓ | ✓ | ✓ | ✓ | #002 |
| chat_konsumsi | Konsumsi billing pesan: keputusan pro/gratis/debit | Selesai | ✓ | ✓ | ✓ | ✓ | ✓ | #002 |
| chat_token | Estimasi token dan biaya pesan per 1M token | Selesai | ✓ | ✓ | ✓ | ✓ | ✓ | #002 |
| chat_harga | Pengaturan harga dan produk AI (admin) | Selesai | ✓ | ✓ | ✓ | ✓ | ✓ | #002 |
| chat_pembayaran | Checkout AI: order, Midtrans Snap/mock, dev-settle | Berjalan | ✓ | ✓ | ✓ | ✓ | - | #003 |
| chat_webhook | Webhook gateway: tanda tangan SHA-512, pemetaan & transisi status | Berjalan | ✓ | ✓ | ✓ | ✓ | - | #003 |
| chat_invoice | Invoice: nomor deterministik, PDF minimal, antrean email | Selesai | ✓ | ✓ | ✓ | ✓ | ✓ | #003 |
| chat_pemenuhan | Pemenuhan order AI: langganan & top-up idempoten | Selesai | ✓ | ✓ | ✓ | ✓ | ✓ | #002 |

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
6. **Dasbor `/` publik (tamu lihat kartu ajakan)**: dipilih konsisten — tamu
   tetap bisa mencoba chat di `/chat` (mode guest), jadi dasbor tidak
   memaksa redirect ke /login; halaman wajib sesi (/pemakaian, /tagihan,
   /pengaturan) tetap redirect tamu ke /login via middleware Authenticate.
7. **Halaman web bukan proses modul baru**: handler halaman Inertia adalah
   lapisan UI tipis di atas actions existing (tidak ada logika baru), jadi
   tidak didaftarkan di `modul.rs::proses`; diuji di `tests/akun_web.rs` +
   `tests/chat_web.rs`.
8. **Checkout mock → flash session `checkout`**: order mock dikembalikan ke
   halaman /tagihan lewat flash `Redirect::with("checkout", …)` yang dibaca
   middleware share (paritas flash success/error); dev-settle dipanggil dari
   halaman yang sama. Snap nyata → `inertia::location` (pindah ke Midtrans).
9. **Intended dibaca manual di halaman akun** (`url.intended`, const framework
   tidak pub): `Redirect::intended` hanya menerima fallback handler terdaftar,
   dan fallback dasbor ada di modul chat — akun tidak boleh mengimpor chat
   (penjaga batas modul), sama seperti pola LMS.

## Catatan kerja

- `CATATAN/CATATAN-pertama.md` — catatan port perdana (backend).
- `CATATAN/CATATAN-ui.md` — catatan UI Inertia full-stack.
- `CATATAN/CATATAN-marketing-platform.md` — catatan marketing `/` + area `/platform`.
- `CATATAN/CATATAN-demo-cicd-deploy.md` — catatan mode demo + CI/CD deploy ke VPS.

## Keputusan restrukturisasi rute (#004)

1. **`/` = marketing publik** (semua orang, tanpa kartu billing/dasbor);
   seluruh halaman aplikasi di area `/platform` (login, register, logout,
   dasbor, chat, pemakaian, tagihan + checkout/settle, pengaturan +
   profil/sandi). Path lama → 301 permanen (`route.permanent_redirect`);
   POST lama tidak dipertahankan.
2. **Dasbor `/platform` wajib sesi** dan ditandai `page(home)`; kartu ajakan
   tamu di Dashboard.tsx dihapus (tamunya diarahkan marketing/chat guest).
   Fallback intended login kini `/platform`.
3. **Tema marketing terang** (kontras elegan gaya openai.com) — shell
   platform tetap gelap; brand teal + wordmark "Arjuna AI" dipertahankan.
4. **Suite performa porting** (`tests/performa/`, `#[ignore]`, release
   terpisah) + test kategori kurang — memulihkan `matriks_uji` yang sudah
   gagal di komit `b5be079` (status `Selesai` diangkat tanpa testnya);
   centang `TUGAS.md` disesuaikan kenyataan.
