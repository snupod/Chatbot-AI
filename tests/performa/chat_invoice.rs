//! Proses `chat_invoice` — nomor deterministik + PDF minimal (murni): render
//! PDF berulang pada jalur yang sama.

use std::time::{Duration, Instant};

use app::modules::chat::domain::{DataInvoicePdf, nomor_invoice, render_pdf};
use app::testing::performa::periksa;

fn pdf(nomor: &str, jumlah: i64) -> Vec<u8> {
    render_pdf(&DataInvoicePdf {
        nomor: nomor.to_owned(),
        order_id: format!("ai-topup_25k-654321-{jumlah}"),
        nama_pembeli: "Budi (Uji)".to_owned(),
        email_pembeli: "budi@contoh.id".to_owned(),
        judul_item: "Top-up saldo Rp25.000".to_owned(),
        jumlah,
        diskon: 0,
        metode: "bank_transfer".to_owned(),
        label_tanggal: "2026-12-16T03:00:00Z".to_owned(),
        mock: false,
    })
}

#[test]
#[ignore = "suite performa dijalankan terpisah (release)"]
fn performa_chat_invoice() {
    // 1_000 nomor deterministik (hash per order).
    let mulai = Instant::now();
    for i in 0..1_000 {
        assert!(nomor_invoice(&format!("order-performa-{i}")).starts_with("INV-"));
    }
    periksa("chat_invoice 1_000 nomor", Duration::from_secs(2), mulai.elapsed());

    // 100 render PDF pada jalur yang sama.
    let mulai = Instant::now();
    for i in 0..100 {
        let berkas = pdf(&nomor_invoice(&format!("order-performa-{i}")), 25_000);
        assert!(berkas.starts_with(b"%PDF-1.4"));
    }
    periksa("chat_invoice 100 render PDF", Duration::from_secs(5), mulai.elapsed());
}
