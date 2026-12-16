//! Estimasi token & biaya, judul/batas sesi, sanitasi produk dan pajak
//! (domain murni, port service lama).

use app::modules::chat::domain::harga::{
    ProdukLangganan, ProdukTopup, format_rupiah, hitung_pajak, label_topup_custom, sanitasi_langganan, sanitasi_topup,
    validasi_topup_custom,
};
use app::modules::chat::domain::sesi::{JUDUL_BAWAAN, boleh_tambah_pesan, judul_untuk, potongan_delta, teks_relay};
use app::modules::chat::domain::token::{TarifToken, biaya_mikro, estimasi_token, mikro_ke_rupiah};

#[test]
fn alur_chat_token() {
    let rincian = estimasi_token("halo dunia", 0, Some("jawaban"));
    assert_eq!(rincian.input, 3); // ceil(10/4)
    assert_eq!(rincian.output, 2); // ceil(8/4)
    assert_eq!(rincian.cache, 0);
    assert_eq!(rincian.total(), 5);
}

#[test]
fn sukses_chat_token_biaya() {
    let tarif = TarifToken {
        input_per_1m: 150_000,
        output_per_1m: 75_000,
        cache_per_1m: 30_000,
    };
    let rincian = estimasi_token("x".repeat(4_000).as_str(), 0, Some("y".repeat(4_000).as_str()));
    assert_eq!(rincian.input, 1_000);
    assert_eq!(rincian.output, 1_000);
    // 1000×150000 + 1000×75000 mikro = Rp225,00
    assert_eq!(biaya_mikro(&rincian, &tarif), 225_000_000);
    assert_eq!(mikro_ke_rupiah(225_000_000), 225.0);
    // Cache ikut tarifnya sendiri.
    let dengan_cache = app::modules::chat::domain::token::RincianToken {
        input: 1_000_000,
        output: 2_000_000,
        cache: 500_000,
    };
    assert_eq!(biaya_mikro(&dengan_cache, &tarif), 315_000_000_000);
    assert_eq!(mikro_ke_rupiah(315_000_000_000), 315_000.0);
}

#[test]
fn gagal_chat_token_tarif_nol() {
    let tarif = TarifToken {
        input_per_1m: 0,
        output_per_1m: 0,
        cache_per_1m: 0,
    };
    let rincian = estimasi_token("pesan apa pun", 2, None);
    assert_eq!(biaya_mikro(&rincian, &tarif), 0);
}

#[test]
fn peringatan_chat_token_tanpa_peringatan() {
    // Tanpa balasan: output 80% input dibatasi 32..=1024 (port lama).
    let kecil = estimasi_token("halo", 0, None);
    assert_eq!(kecil.output, 32);
    // Overhead lampiran 150 token sebelum ceil.
    let lampiran = estimasi_token("", 1, None);
    assert_eq!(lampiran.input, 38); // ceil(150/4)
}

#[test]
fn alur_chat_sesi() {
    let panjang = "a".repeat(40);
    let judul = judul_untuk(&panjang, JUDUL_BAWAAN);
    assert_eq!(judul, format!("{}...", "a".repeat(36)));
    assert!(boleh_tambah_pesan(399, 400));
}

#[test]
fn sukses_chat_sesi_judul() {
    assert_eq!(judul_untuk("halo", JUDUL_BAWAAN), "halo");
    // Judul kustom tidak ditimpa pesan pertama.
    assert_eq!(judul_untuk("halo", "Judulku"), "Judulku");
    // Teks relay persis lama termasuk catatan lampiran.
    assert_eq!(teks_relay("tanya", &[]), "tanya");
    assert_eq!(
        teks_relay("tanya", &["a.pdf".to_owned(), "b.png".to_owned()]),
        "tanya\n\n[Pengguna melampirkan berkas: a.pdf, b.png]"
    );
}

#[test]
fn gagal_chat_sesi_batas_pesan() {
    assert!(!boleh_tambah_pesan(400, 400));
    assert!(!boleh_tambah_pesan(401, 400));
}

#[test]
fn peringatan_chat_sesi_tanpa_peringatan() {
    // Pesan pertama kosong tidak mengubah judul bawaan.
    assert_eq!(judul_untuk("", JUDUL_BAWAAN), JUDUL_BAWAAN);
}

#[test]
fn sukses_chat_sesi_potongan_delta() {
    // 2 kata per potongan; pemisah ikut potongan di depannya, sisa kata
    // jadi potongan penutup.
    assert_eq!(potongan_delta("Balasan layanan uji"), vec!["Balasan layanan ", "uji"]);
    // Satu potongan bila teks pendek; kosong tanpa potongan.
    assert_eq!(potongan_delta("halo"), vec!["halo"]);
    assert!(potongan_delta("").is_empty());
    // Gabungan potongan = teks utuh persis (spasi ganda & baris dipertahankan).
    let teks = "satu  dua\ntiga empat\n\nlima\n";
    assert_eq!(potongan_delta(teks).concat(), teks);
}

#[test]
fn alur_chat_harga() {
    // Pajak langganan: subtotal + round(subtotal × persen%).
    assert_eq!(hitung_pajak(100_000, 11.0), (100_000, 11_000, 111_000));
    assert_eq!(hitung_pajak(100_000, 0.0), (100_000, 0, 100_000));
    assert_eq!(label_topup_custom(25_000), "Top-up saldo Rp25.000");
    assert_eq!(format_rupiah(1_000_000), "Rp1.000.000");
}

#[test]
fn sukses_chat_harga_sanitasi() {
    // Daftar topup kosong hasil sanitasi → bawaan lama 3 paket.
    let bawaan = sanitasi_topup(vec![]);
    assert_eq!(bawaan.len(), 3);
    assert_eq!(bawaan[0].id, "topup_25k");
    // Entri tak valid dibuang; yang sah dipertahankan terpotong.
    let bersih = sanitasi_topup(vec![
        ProdukTopup {
            id: "  ".to_owned(),
            label: "x".to_owned(),
            amount: 10_000,
            price: 10_000,
        },
        ProdukTopup {
            id: "topup_x".to_owned(),
            label: " X ".to_owned(),
            amount: 0,
            price: 10_000,
        },
        ProdukTopup {
            id: "topup_ok".to_owned(),
            label: " Oke ".to_owned(),
            amount: 50_000,
            price: 50_000,
        },
    ]);
    assert_eq!(bersih.len(), 1);
    assert_eq!(bersih[0].label, "Oke");
    // Paket langganan: durasi minimal 1, entri harga 0 dibuang.
    let plans = sanitasi_langganan(vec![
        ProdukLangganan {
            id: "pro_monthly".to_owned(),
            label: "Pro Bulanan".to_owned(),
            duration_days: 0,
            price: 49_000,
            original_price: None,
            discount_label: None,
        },
        ProdukLangganan {
            id: "gratis".to_owned(),
            label: "Gratis".to_owned(),
            duration_days: 30,
            price: 0,
            original_price: None,
            discount_label: None,
        },
    ]);
    assert_eq!(plans.len(), 1);
    assert_eq!(plans[0].duration_days, 1);
}

#[test]
fn gagal_chat_harga_topup_custom() {
    assert!(validasi_topup_custom(10_000, 10_000, "IDR").is_ok());
    let kurang = validasi_topup_custom(5_000, 10_000, "IDR").expect_err("di bawah minimum");
    assert!(kurang.pesan.contains("10000 IDR"));
    assert!(validasi_topup_custom(0, 10_000, "IDR").is_err());
    assert!(validasi_topup_custom(-1, 10_000, "IDR").is_err());
}

#[test]
fn peringatan_chat_harga_tanpa_peringatan() {
    // Negatif pada pajak dijepit ke 0 oleh domain.
    assert_eq!(hitung_pajak(50_000, -5.0), (50_000, 0, 50_000));
}
