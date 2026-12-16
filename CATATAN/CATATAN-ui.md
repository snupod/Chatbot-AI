# CATATAN-ui — UI Web AI menjadi halaman Inertia (ai-server full-stack)

Tanggal: 16 Des 2026. Sumber port (BACA SAJA): `C:\Users\dhrig\Documents\Projects\AI\src\**`
(konsol chat, streaming SSE, markdown). Tidak ada berkas sumber yang diubah.

## Yang dikerjakan

1. **Dependensi** (`package.json`): `react-markdown@10.1.0`, `remark-gfm@4.0.1`,
   `lucide-react@0.562.0`, `clsx@2.1.1`, `tailwind-merge@3.7.3` (+ npm install).
2. **Auth sesi**: `app.rs` sudah memakai `.with_auth(model::Users<akun User>)`
   sejak port pertama; ditambah page-handler web di
   `src/modules/akun/handlers/halaman.rs` — GET/POST `/login`,
   GET/POST `/register` (langsung aktif, tanpa challenge), POST `/logout`,
   GET `/pengaturan` + POST `/pengaturan/profil` + POST `/pengaturan/sandi`.
   Semua handler tipis memanggil actions/input structs akun existing
   (`Masuk`, `Daftar`, `UbahSaya`, `GantiSandi`, `actions::daftar`,
   `periksa_ganti_sandi`, `update_password`, …). Gagal → `invalid!` (redirect
   back + errors); sukses → redirect + flash `success`.
3. **Shared props** (`HandleInertiaRequests`): `name`, `auth.user`
   {id, name, email, role, saldoMicro, langganan {status, expiresAt}|null,
   tanpa sandi/token}, `flash` {success, error, checkout}, `status`. Saldo +
   langganan dibaca lewat API publik modul chat baru `actions::status_platform`
   (saldo mikro Σ ledger + baris langganan; ringan — tanpa pengaturan harga).
   Gagal baca → saldo 0 agar halaman tetap jalan.
4. **Halaman web** (`src/modules/chat/handlers/halaman.rs`): GET `/` dasbor
   (publik — tamu: kartu ajakan; masuk: kartu saldo/pemakaian/langganan +
   aksi cepat), GET `/chat` (publik, props `tool`+`sesi` dari query),
   GET `/pemakaian`, GET `/tagihan` (products + usage + orders deferred),
   POST `/tagihan/checkout` (mock → flash order; Snap → `inertia::location`),
   POST `/tagihan/settle` (dev-settle). Welcome scaffold dihapus (handler +
   halaman + tests/welcome.rs; GET / kini dasbor, test digantikan chat_web).
5. **Frontend Inertia**: tema gelap slate/charcoal, aksen teal `#14b8a6` /
   emerald `#10b981` (bukan biru LMS), angka/token monospace (`.num`,
   tabular-nums), kartu flat (`.panel`), tabel bergaris tipis (`.table-thin`),
   wordmark "Arjuna AI". Struktur:
   - `resources/js/app.tsx` — glob pages, layout default AppLayout,
     progress teal.
   - `resources/js/types.ts` — PageProps + tipe DTO chat (paritas DTO Rust).
   - `lib/stream.ts` — port stream.ts lama, same-origin
     `GET /api/ai/sessions/{id}/messages/stream?text=` (fetch + reader,
     delta→done→error, abort, `StreamUnavailable` → fallback POST).
   - `lib/api.ts` — helper JSON same-origin (GET sesi/usage/products,
     POST/DELETE sesi, POST tamu). Grup `api` tanpa CSRF → fetch polos cukup
     dengan cookie sesi; guard token menerima fallback sesi.
   - `lib/tools.ts`, `lib/format.ts` — config tool + format IDR/ukuran/waktu.
   - `components/chat/` — Markdown (react-markdown + remark-gfm + tombol
     salin blok kode), Thread (autoscroll + cursor streaming + salin pesan),
     Composer (auto-resize, lampiran 10 maks, Enter kirim, stop streaming,
     bar kuota), Sidebar (chat baru, pilih tool, riwayat filter+cari,
     konfirmasi hapus, blok akun + keluar).
   - `pages/Chat/Index.tsx` — konsol penuh, layout `Bare` (tanpa shell):
     tamu = thread lokal + POST `/api/ai/guest/message` (banner kuota/IP,
     kuota 5/IP/24 jam dari domain `tamu`); masuk = workspace penuh
     (sesi per tool, streaming SSE, usage segar setelah done, fallback POST).
   - `pages/Dashboard.tsx`, `Pemakaian/Index.tsx`, `Tagihan/Index.tsx`
     (Deferred orders, checkout `<Form>`, kartu settle mock),
     `Pengaturan/Index.tsx` (profil + ganti sandi), `Auth/Login.tsx`,
     `Auth/Register.tsx`, `Error.tsx` (gelap).
   - `Layouts/AppLayout.tsx` (topbar wordmark + nav + chip akun saldo +
     menu keluar), `Layouts/AuthLayout.tsx` (kartu gelap).
6. **Token API Bearer**: tak diubah — semua rute `/api/*` tetap (route:list).
7. **Test baru**: `tests/akun_web.rs` (8) + `tests/chat_web.rs` (8): render
   halaman (`assert_inertia`), alur daftar→masuk→dasbor→keluar, intended,
   RedirectIfAuthenticated, validasi web (`assert_redirect_back_with_errors`),
   pengaturan profil/sandi, /chat publik + props query, dasbor authed,
   pemakaian, tagihan + checkout mock flash + settle idempoten, smoke
   streaming delta→done lewat sesi web (fake HTTP layanan), error event
   `service_unavailable` tanpa layanan, anti-bocor sesi orang lain.

## Keputusan UI

1. **Dasbor tamu = kartu ajakan, tanpa redirect** (konsisten dengan chat tamu
   yang tetap tersedia di /chat). Halaman wajib sesi tetap redirect tamu.
2. **Identitas visual sendiri** memakai Tailwind v4 `@theme` + sedikit CSS
   komponen (markdown, composer, sidebar) — bukan salinan styles.css 73KB
   Web AI lama; kelas komponen lama yang dipakai UI dipetakan ulang.
3. **State konsol chat** memakai hooks lokal (tanpa zustand/router lama):
   port `workspace-store` dipangkas ke yang dipakai UI ini (sesi, streaming,
   usage, tamu); pre-flight kuota disederhanakan menjadi banner + guard
   `usage.canUse` (keputusan server tetap sumber kebenaran).
4. **Lampiran + streaming**: kontrak SSE hanya `text=`, jadi pesan
   berlampiran otomatis lewat jalur POST existing (sama seperti lama).
5. **`checking flash`**: checkout mock memakai flash `Redirect::with` yang
   dibaca middleware share (bukan field flash framework) supaya satu mekanisme
   dengan success/error dan tervalidasi test `.equals("flash.checkout.…")`.

## Verifikasi (16 Des 2026)

- `cargo test`: **141 passed, 0 failed** — lib 11, akun 10, akun_http 9,
  chat 47, chat_http 10, **akun_web 8 (baru)**, **chat_web 8 (baru)**,
  batas_modul 12, batas_framework 3, matriks_uji 16, token_auth 6, api 1.
- `cargo clippy --all-targets -- -D warnings`: hijau. `cargo fmt --check`: hijau.
- `npm run types:check`: hijau. `npm run check` (vp check): 0 error, 0 warning.
- `npm run build`: sukses (pertama pipeline frontend utuh, 13 chunk).
- `cargo run -- route:list`: halaman web + API lengkap (lihat laporan).
- Smoke (port 8124, curl): GET /login 200, GET / 200 (tamu: dasbor ajakan),
  GET /register 200, GET /chat 200, GET /pengaturan tamu 302→/login,
  GET /api/ai/billing/products tamu 401 (guard), POST /register (CSRF
  X-XSRF-TOKEN) 302→/, GET / dengan cookie sesi 200 (shared props saldoMicro
  ada), GET /api/ai/sessions dengan cookie sesi 200 (guard fallback),
  GET /pengaturan dengan sesi memuat profil. Server dimatikan setelah smoke;
  user uji dihapus dari DB.

## Git

- `git init` → commit pertama `feat: platform Web AI (backend 2 modul + UI Inertia)`
  → tag `v0.1.0-alpha.1` → `gh repo create snupod/ai-server --private --source .`
  (remote SSH gagal tanpa publickey → remote HTTPS) → push `main` + tag ke
  https://github.com/snupod/ai-server . Single-branch `main`.

## Blocker

- Tidak ada. Catatan: kunci Midtrans masih kosong → checkout web berjalan
  mode mock (flash order + dev-settle); Snap nyata otomatis aktif begitu
  `MIDTRANS_SERVER_KEY`/`CLIENT_KEY` diisi dan `PAYMENTS_MOCK=false`.
