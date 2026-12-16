//! Gerbang checkout: bentuk order id dan validasi checkout produk AI
//! (port domain pembayaran LMS, dipangkas ke jalur AI).

use crate::kernel::galat::{Galat, JenisGalat};

use super::status::JenisProdukAi;

fn tidak_valid(pesan: impl Into<String>) -> Galat {
    Galat::baru(JenisGalat::TidakValid, pesan)
}

/// Validasi checkout AI dari pemanggil modul chat: order id wajib berawalan
/// `ai-` (titik dispatch webhook), jenis produk dikenal, nominal tidak negatif.
pub fn periksa_checkout_ai(
    order_id: &str,
    jenis: &str,
    product_amount: i64,
    gross_amount: i64,
) -> Result<JenisProdukAi, Galat> {
    let order_id = order_id.trim();
    if !order_id.starts_with("ai-") || order_id.len() < 4 || order_id.len() > 120 {
        return Err(tidak_valid("Order ID AI harus berawalan ai-"));
    }
    let jenis = JenisProdukAi::dari_str(jenis).ok_or_else(|| tidak_valid("Jenis produk AI tidak dikenal"))?;
    if product_amount < 0 {
        return Err(tidak_valid("Nominal produk tidak boleh negatif"));
    }
    if gross_amount < 0 {
        return Err(tidak_valid("Nominal pembayaran tidak boleh negatif"));
    }
    Ok(jenis)
}

/// Durasi hari langganan untuk pemenuhan; topup tidak berdurasi.
pub fn durasi_hari_ai(jenis: JenisProdukAi, product_amount: i64) -> i32 {
    match jenis {
        JenisProdukAi::Subscription => product_amount.clamp(0, i32::MAX as i64) as i32,
        JenisProdukAi::Topup => 0,
    }
}
