//! Suite performa (`#[ignore]`, dijalankan release terpisah): satu test
//! `performa_<id>` per proses terdaftar. Anggaran waktu longgar; jalur data
//! kecil vs besar diukur pada jalur yang sama.

mod akun_daftar;
mod akun_masuk;
mod akun_profil;
mod akun_token_api;
mod chat_harga;
mod chat_invoice;
mod chat_konsumsi;
mod chat_pemenuhan;
mod chat_relay;
mod chat_sesi;
mod chat_tamu;
mod chat_token;
