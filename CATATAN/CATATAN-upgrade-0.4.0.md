# CATATAN-upgrade-0.4.0 — Upgrade laravel-rust 0.3.0 → 0.4.0

Tanggal: 18 Des 2026. Diikuti skill `upgrading-laravel-rust`: mulai dari
`cargo pkgid` (0.3.0, tanpa patch lokal), bump `Cargo.toml` ke `0.4`
(features `database-mysql`, `redis` dipertahankan), `cargo update -p
laravel-rust` → ter-resolve 0.4.0, lalu baca `docs/upgrade.md` milik crate
0.4.0. Bagian yang berlaku hanya v0.4.0 (v0.3.0 adalah baseline versi awal).

## Item panduan v0.4.0

| Item | Berlaku? | Tindakan |
|---|---|---|
| Validasi: `one_of`/`not_one_of`/`contains`/`doesnt_contain` kini array (`one_of(["a", "b"])`) | Ya, 1 tempat | `src/modules/chat/handlers/sesi.rs`: `one_of("documents", "medical")` → `one_of(["documents", "medical"])` |
| Conditional rules cocokkan elemen array | Tidak | Tak ada `required_if`/`required_unless`/`required_with` di aplikasi |
| Model `load_where` bentrok | Tidak | Tak ada field/method bernama `load_where` |
| `laravel::str::Ulid` tipe sendiri, lowercase | Tidak | Aplikasi tak memakai `Ulid` sama sekali (id bigint); tak ada dependensi `ulid` langsung di `Cargo.toml`. Sekalipun ada, MariaDB tak perlu migrasi lower-case |
| `TypesenseEngine.embedding_api_key` | Tidak | Tak ada pemakaian `TypesenseEngine`/search |
| Remember-me cookie diperiksa kedaluwarsanya | Perilaku | Cookie lama tanpa tanggal kedaluwarsa ditolak: pengguna "ingat saya" dari 0.3 diminta masuk ulang setelah sesi berakhir. Tak ada perubahan kode |

## Perubahan di luar panduan

- Signature `RequestGuard::user` kini `&mut Request` (tidak tercantum di
  `docs/upgrade.md` v0.4.0; ditemukan compiler E0053 saat clippy pertama):
  `src/modules/akun/guard.rs` — `request: &Request` → `&mut Request`.

## Verifikasi

- `cargo fmt`: bersih.
- `cargo clippy --all-targets -- -D warnings`: hijau (exit 0).
- `cargo test`: seluruh suite lulus (exit 0; suite performa 12 ignored
  seperti biasa — dijalankan terpisah di release).
- `cargo run -- route:list`: rute tampil normal.
- `cargo run -- migrate` + `db:seed`: DB dev utuh (test `refresh_database`
  sudah memigrasi ulang; seed idempoten dijalankan lagi setelah test, admin
  env kosong tetap dilewati).
- Setelah upgrade, atas permintaan pengguna DB dev diganti nama dari
  `ai_platform` menjadi `ai_chat` (dibuat ulang, migrate + seed, DB lama
  dihapus; `.env`, `AGENTS.md`, `TUGAS.md`, `ci.yml` diperbarui).

Frontend tidak berubah: paket Inertia (`@inertiajs/* ^3.8.0`) tetap sesuai;
panduan 0.4.0 tak menuntut perubahan frontend. `node_modules` lokal memang
belum terpasang (`npm install` terpisah dari upgrade ini).
