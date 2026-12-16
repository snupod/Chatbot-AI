# AI Platform — ai-server (Laravel for Rust)

Backend platform Web AI, aplikasi TERPISAH dari LMS: akun sendiri, DB MariaDB
sendiri (`ai_platform`), billing Midtrans sendiri, relay layanan chatbot
sendiri. Pola modular monolith diadopsi penuh dari LMS.

## Project Layout

- `src/app.rs` — Application configuration (`Application::configure()`), migrations, auth, routing, middleware.
- `src/modul.rs` — peta modular monolith (`DAFTAR`): urutan = arah dependensi, `tabel` = tabel milik modul, `proses` = proses terdaftar.
- `src/modules/` — kode bisnis per modul (`akun`, `chat`); API publik hanya lewat `mod.rs`.
- `src/kernel/` — Rust murni (galat, hasil, proses, waktu); tidak menyebut framework.
- `src/adaptor/` — jembatan kernel ↔ framework, tetap tipis.
- `src/config/` — section config framework (`Ai`, `Pembayaran`, cors, database).
- `database/migrations/` — SQL migrations (MariaDB).
- `tests/` — feature tests (`#[laravel::test]`) + test penjaga (`batas_modul`, `batas_framework`, `matriks_uji`).

## Perintah

- Run tests: `cargo test`
- Run app commands: `cargo run -- <command>` (e.g. `route:list`, `migrate`, `db:seed`)
- Server dev: `cargo run -- serve --port=8124`
- Lint Rust: `cargo clippy --all-targets` — wajib hijau, `-D warnings`
- Format Rust: `cargo fmt`

## Modular monolith

- Modul hanya membaca/mengubah tabel miliknya (lihat `tabel` di `src/modul.rs`).
- Modul hanya boleh mengimpor modul yang lebih dasar (`akun` → `chat`).
- `cargo test --test batas_modul` menggagalkan build bila tabel tak punya pemilik,
  tabel diklaim dua modul, modul mengimpor modul lebih lanjut, atau kode modul
  menyebut tabel modul lain.
- `cargo test --test batas_framework` menggagalkan build bila kernel/`domain/`
  menyebut `laravel`.
- `cargo test --test matriks_uji` menggagalkan build bila proses terdaftar tak
  punya baris di `TUGAS.md` atau centang kategorinya tidak sesuai test nyata.
- Handler tidak berisi aturan bisnis; logika murni di `domain/` + kernel; kasus
  pakai di `actions.rs`.

## Kemajuan wajib dicatat

- `TUGAS.md` — status tiap proses dan keputusan; `CATATAN/` — satu catatan per pengerjaan.
- Status `Selesai` hanya bila test lulus, `cargo clippy --all-targets -- -D warnings`
  hijau, dan verifikasi manual yang relevan dilakukan.

## Skills

Load the relevant skill under `.agents/skills/` when working on these areas:

- `writing-laravel-rust-apps` — Dokumentasi framework versi terpasang, struktur aplikasi, resource handlers, action functions, gaya Rust.
- `database-and-models` — Model, typed queries, relasi, forward-only migrations, schema builder, factories.
- `validation-and-input` — Typed request bodies (`Valid<T>`), query structs (`Query<T>`), authorization hooks, custom rules.
- `auth-and-authorization` — Session/request authentication, `#[policy]`, permission checks.
- `queues-and-workflows` — Queued jobs, durable workflows, events, listeners, scheduled tasks.
- `testing-laravel-rust-apps` — Feature tests, database/factory/seeder setup, faking subsystems, testing jobs and scheduled code directly.
- `inertia-frontend` — Inertia v3 + React + TypeScript pages, forms, shared props, Vite Plus assets.
- `upgrading-laravel-rust` — Upgrade `laravel-rust` dan penerapan `docs/upgrade.md`.
