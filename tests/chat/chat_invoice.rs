//! Invoice: nomor deterministik, format rupiah, PDF minimal, antrean email.

use app::modules::chat::domain::{
    DataInvoicePdf, boleh_klaim_email, format_rupiah, nomor_invoice, render_pdf, waktu_epoch,
};

fn saat(teks: &str) -> jiff::Timestamp {
    teks.parse().expect("cap waktu uji valid")
}

fn contoh_pdf() -> Vec<u8> {
    render_pdf(&DataInvoicePdf {
        nomor: "INV-ABCDEF0123456789ABCDEF01".to_owned(),
        order_id: "ai-topup_25k-654321-1700000000000".to_owned(),
        nama_pembeli: "Budi (Uji)".to_owned(),
        email_pembeli: "budi@contoh.id".to_owned(),
        judul_item: "Top-up saldo Rp135.000".to_owned(),
        jumlah: 135_000,
        diskon: 15_000,
        metode: "bank_transfer".to_owned(),
        label_tanggal: "2026-12-16T03:00:00Z".to_owned(),
        mock: false,
    })
}

#[test]
fn alur_chat_invoice() {
    // Nomor deterministik per order, PDF terbaca awalan/header-nya.
    let nomor = nomor_invoice("ai-topup_25k-654321-1700000000000");
    assert!(nomor.starts_with("INV-"));
    assert_eq!(nomor.len(), 28);
    assert_eq!(nomor, nomor_invoice("ai-topup_25k-654321-1700000000000"));
    let pdf = contoh_pdf();
    assert!(pdf.starts_with(b"%PDF-1.4"));
    assert!(pdf.ends_with(b"%%EOF\n"));
}

#[test]
fn sukses_chat_invoice_nomor_dan_rupiah() {
    // SHA-256 vektor dikenal (FIPS 180-4) mendasari nomor invoice.
    assert_eq!(
        app::modules::chat::domain::sha256_hex("abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    assert_ne!(nomor_invoice("order-a"), nomor_invoice("order-b"));
    assert!(
        nomor_invoice("order-a")[4..]
            .chars()
            .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_lowercase())
    );
    assert_eq!(format_rupiah(0), "Rp0");
    assert_eq!(format_rupiah(1_500), "Rp1.500");
    assert_eq!(format_rupiah(150_000), "Rp150.000");
    assert_eq!(format_rupiah(1_000_000), "Rp1.000.000");
}

#[test]
fn sukses_chat_invoice_pdf_isi() {
    let pdf = String::from_utf8_lossy(&contoh_pdf()).into_owned();
    assert!(pdf.contains("INV-ABCDEF0123456789ABCDEF01"));
    assert!(pdf.contains("Budi \\(Uji\\)"));
    assert!(pdf.contains("Rp135.000"));
    assert!(pdf.contains("Diskon: Rp15.000"));
    assert!(pdf.contains("startxref"));
    // Offset xref menunjuk tepat ke awal objek 1.
    let posisi_objek = pdf.find("1 0 obj").expect("objek 1 ada");
    assert!(pdf.contains(&format!("{posisi_objek:010} 00000 n")));
}

#[test]
fn gagal_chat_invoice_email_belum_jatuh_tempo() {
    let kini = saat("2026-12-16T10:00:00Z");
    // Sudah terkirim: tidak boleh klaim ulang.
    assert!(!boleh_klaim_email(Some(kini), waktu_epoch(), kini));
    // Retry masih masa depan: tunggu.
    assert!(!boleh_klaim_email(None, saat("2026-12-16T10:05:00Z"), kini));
    // Epoch awal + belum terkirim: langsung due.
    assert!(boleh_klaim_email(None, waktu_epoch(), kini));
}

#[test]
fn peringatan_chat_invoice_tanpa_peringatan() {
    // Invoice mock tetap ter-render dengan label simulasi (bukan peringatan).
    let pdf = render_pdf(&DataInvoicePdf {
        nomor: "INV-000000000000000000000000".to_owned(),
        order_id: "ai-x".to_owned(),
        nama_pembeli: "A".to_owned(),
        email_pembeli: "a@b.id".to_owned(),
        judul_item: "Top-up".to_owned(),
        jumlah: 25_000,
        diskon: 0,
        metode: "mock".to_owned(),
        label_tanggal: "2026-12-16T03:00:00Z".to_owned(),
        mock: true,
    });
    let teks = String::from_utf8_lossy(&pdf).into_owned();
    assert!(teks.contains("LUNAS - SIMULASI"));
    assert!(!teks.contains("Diskon:"));
}
