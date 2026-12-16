# CATATAN-marketing-platform — Halaman marketing publik + area `/platform`

Tanggal: 16 Des 2026. Referensi pola: openai.com (marketing publik) vs
platform.openai.com (aplikasi). Restrukturisasi rute web: `/` kini beranda
marketing untuk semua orang; seluruh halaman aplikasi pindah ke prefix
`/platform`; path lama dialihkan 301 agar tautan tidak mati.

## Yang dikerjakan

1. **Rute baru** (`src/modules/chat/handlers/halaman.rs` + akun):
   - GET `/` = `beranda_marketing` (publik, semua orang, tanpa kartu
     billing/dasbor) — render komponen `Marketing/Home`.
   - Area platform: GET `/platform` = dasbor (wajib sesi, ditandai
     `#[laravel::auth::page(home)]` — tujuan RedirectIfAuthenticated); GET
     `/platform/chat` (+query `tool`/`sesi`, publik: tamu guest mode); GET
     `/platform/pemakaian`, `/platform/tagihan`, POST `/platform/tagihan/
     checkout` + `/settle` (Throttle sama, pindah path); GET/POST
     `/platform/login`, `/platform/register` (RedirectIfAuthenticated tetap),
     POST `/platform/logout`; GET `/platform/pengaturan` + POST profil/sandi.
   - Redirect 301 permanen path lama: `/chat`, `/pemakaian`, `/tagihan`
     (modul chat) dan `/login`, `/register`, `/pengaturan` (modul akun) —
     `route.permanent_redirect` (ANY method). POST lama tidak dipertahankan.
   - Redirect tamu middleware `Authenticate` otomatis mengarah ke halaman
     login baru (handler `tampil_login` tetap satu-satunya yang ditandai
     `page(login)`, kini di `/platform/login`).
   - Fallback `tujuan_masuk` (intended kosong) → `/platform` (bukan `/` lagi).
2. **Frontend**: halaman dipindah `pages/Platform/{Dashboard,Chat/Index,
   Pemakaian/Index,Tagihan/Index,Pengaturan/Index,Auth/{Login,Register,
   PasswordInput}}.tsx` (git mv, import relatif disesuaikan); komponen Inertia
   kini `Platform/*`; halaman baru `pages/Marketing/Home.tsx` + layout
   `Layouts/MarketingLayout.tsx` (tema TERANG kontras elegan — platform
   tetap gelap; brand teal #14b8a6, wordmark "Arjuna AI" sendiri).
   Marketing: hero produk besar, seksi fitur per produk (Documents/Medical),
   cara kerja 3 langkah, teaser harga (Gratis/Pro/Top-up), CTA "Mulai
   gratis"→/platform/register + "Masuk"→/platform/login, footer; nav anchor
   Fitur/Cara kerja/Harga; pengguna masuk lihat tombol "Buka platform".
   AppLayout (shell platform): NAV internal Dasbor/Chat/Pemakaian/Tagihan/
   Pengaturan ke `/platform/*`; semua link internal (`/login`, `/logout`,
   `/tagihan`, `/pengaturan`, form checkout/settle/profil/sandi) diperbarui
   ke `/platform/*`. Dashboard.tsx kehilangan cabang tamu (dasbor kini wajib
   sesi); Error.tsx label "Kembali ke beranda".
3. **Perbaikan matriks uji (warisan rusak)**: komit `b5be079` mengangkat
   status proses jadi `Selesai` tanpa test `performa_<id>` (suite performa
   belum ada) dan beberapa kategori — `cargo test --test matriks_uji` sudah
   GAGAL di HEAD sebelum pekerjaan ini. Diperbaiki sesuai konvensi repo:
   - Port `src/testing/performa.rs` (periksa, kueri_konstan, PenghitungKueri).
   - `tests/performa/` baru (12 proses, `#[ignore]`, dijalankan release
     terpisah): akun_daftar/masuk/profil/token_api, chat_sesi (dengan
     `kueri_konstan` daftar 5 vs 50 sesi — penjaga anti N+1), relay, tamu,
     konsumsi, token, harga, invoice, pemenuhan.
   - Test kategori kurang: `sukses_akun_daftar_verifikasi_langsung`
     (akun_http), `alur_akun_token_api_terbit_pakai_cabut` +
     `peringatan_akun_token_api_tanpa_peringatan` (token_auth),
     `sukses_chat_tamu_kuota_lima` (chat/relay_tamu).
   - Centang kategori `TUGAS.md` 12 baris diperbarui agar kenyataan.
4. **Test web diperbarui**: `tests/akun_web.rs` (8) + `tests/chat_web.rs`
   (9) ke path & komponen `Platform/*`; test marketing baru
   `sukses_beranda_marketing_render_tamu_dan_pengguna` (GET / render
   `Marketing/Home` untuk tamu & pengguna masuk, tanpa prop usage; tamu GET
   /platform → redirect /platform/login).

## Keputusan

1. **Marketing handler di modul chat** (`halaman::beranda_marketing`):
   lapisan UI tipis tanpa logika baru — bukan proses modul (sama seperti
   halaman web lain, keputusan #001 TUGAS).
2. **Tema marketing terang** vs platform gelap: kontras elegan gaya
   openai.com; brand teal dipertahankan, wordmark tetap "Arjuna AI".
3. **Redirect lama 301 (ANY)**: GET halaman tujuan utama; POST lama dibiarkan
   404 (form lama tidak lagi di-link dari mana pun).
4. **Dasbor wajib sesi**: kartu ajakan tamu dihapus dari Dashboard.tsx —
   tamu diarahkan ke marketing atau chat guest; `Dashboard` render `null`
   tanpa user (tak terjangkau secara normal).
5. **`page(home)` di dasbor platform**: RedirectIfAuthenticated kini
   mengirim pengguna masuk ke `/platform` (bukan `/` marketing).

## Verifikasi (16 Des 2026)

- `cargo test`: **0 failed** — lib 11, akun 10, akun_http 10, akun_web 8,
  api 1, batas_framework 3, batas_modul 12, chat 48, chat_http 10,
  chat_web 9, **matriks_uji 16 (hijau kembali)**, token_auth 8;
  tests/performa 12 (#[ignore], dikompilasi).
- `cargo clippy --all-targets -- -D warnings`: hijau. `cargo fmt --check`: hijau.
- `npm run types:check`: hijau. `npm run check`: 0 error (vp check, 32 berkas).
- `npm run build`: sukses (chunk Marketing/Home + Platform/* terlihat).
- `cargo run -- route:list`: tanpa duplikat; redirect 301 lama→baru ada
  (login, register, pengaturan, chat, pemakaian, tagihan).
- Smoke (port 8125, curl): GET / 200 (data-page `Marketing/Home`), GET
  /platform tamu 302 → /platform/login, GET /platform/login 200
  (`Platform/Auth/Login`), GET /platform/register 200, GET /chat 301 →
  /platform/chat, GET /pemakaian 301 → /platform/pemakaian, GET /login 301
  → /platform/login, GET /platform/chat 200 (`Platform/Chat/Index`),
  GET /platform/pengaturan tamu 302 → /platform/login, POST login tanpa
  CSRF 403. Dev 8124 tidak disentuh; server smoke dimatikan.

## Blocker

- Tidak ada.
