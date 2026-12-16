//! Modul akun: pengguna, auth, token API bearer.
//!
//! Tabel milik modul ini hanya diubah di sini; modul lain mengaksesnya lewat API publik modul ini.

pub mod actions;
pub mod domain;
pub mod guard;
pub mod handlers;
pub mod models;
pub mod routes;
pub mod seeder;

pub use routes::routes;
