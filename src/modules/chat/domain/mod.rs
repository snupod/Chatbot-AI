//! Logika murni modul chat: entitas, aturan, dan perhitungan. Hanya memakai std, jiff, dan kernel.

pub mod checkout;
pub mod harga;
pub mod hash;
pub mod invoice;
pub mod konsumsi;
pub mod langganan;
pub mod sesi;
pub mod status;
pub mod tamu;
pub mod token;

pub use checkout::{durasi_hari_ai, periksa_checkout_ai};
pub use hash::{sha256_hex, sha512_hex, tanda_tangan_untuk, verifikasi_tanda_tangan};
pub use invoice::{
    DataInvoicePdf, LEASE_EMAIL_MENIT, ULANG_EMAIL_DETIK, baris_pdf, boleh_klaim_email, format_rupiah, nomor_invoice,
    render_pdf, waktu_epoch,
};
pub use status::{
    FaktaNotifikasi, JenisProdukAi, LEASE_PEMENUHAN_MENIT, StatusBayar, boleh_klaim_pemenuhan, boleh_transisi,
    nominal_cocok, petakan_status, status_valid,
};
