//! Modul chat: sesi & pesan AI, relay layanan AI eksternal, pesan tamu,
//! billing (harga/produk/konsumsi), order & pembayaran AI (Midtrans, webhook,
//! invoice), dan pemenuhan langganan/top-up.
//!
//! Tabel milik modul ini hanya diubah di sini; modul lain mengaksesnya lewat API publik modul ini.

pub mod actions;
pub mod domain;
pub mod handlers;
pub mod models;
pub mod routes;
pub mod seeder;

pub use routes::routes;
