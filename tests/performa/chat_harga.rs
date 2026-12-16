//! Proses `chat_harga` — sanitasi produk top-up/langganan dan pajak (murni):
//! daftar kecil vs besar pada jalur yang sama.

use std::time::{Duration, Instant};

use app::modules::chat::domain::harga::{
    ProdukLangganan, ProdukTopup, hitung_pajak, sanitasi_langganan, sanitasi_topup,
};
use app::testing::performa::periksa;

fn topup(id: &str, nominal: i64) -> ProdukTopup {
    ProdukTopup {
        id: id.to_owned(),
        label: format!("Top-up Rp{nominal}"),
        amount: nominal,
        price: nominal,
    }
}

fn langganan(id: &str, harga: i64) -> ProdukLangganan {
    ProdukLangganan {
        id: id.to_owned(),
        label: "Langganan Pro".to_owned(),
        price: harga,
        duration_days: 30,
        original_price: Some(harga * 2),
        discount_label: Some("Promo".to_owned()),
    }
}

#[test]
#[ignore = "suite performa dijalankan terpisah (release)"]
fn performa_chat_harga() {
    // Kecil: daftar 3 paket seperti seeder, 1_000 kali.
    let kecil = vec![topup("a", 25_000), topup("b", 50_000), topup("c", 100_000)];
    let mulai = Instant::now();
    for _ in 0..1_000 {
        assert_eq!(sanitasi_topup(kecil.clone()).len(), 3);
    }
    periksa(
        "chat_harga sanitasi 1_000 daftar 3 paket",
        Duration::from_secs(2),
        mulai.elapsed(),
    );

    // Besar: 5_000 paket pada jalur sanitasi yang sama.
    let besar: Vec<ProdukTopup> = (0..5_000).map(|i| topup(&format!("p{i}"), 1_000 + i)).collect();
    let mulai = Instant::now();
    assert_eq!(sanitasi_topup(besar).len(), 5_000);
    periksa(
        "chat_harga sanitasi 5_000 paket",
        Duration::from_secs(2),
        mulai.elapsed(),
    );

    // Langganan + pajak: jalur sama, ukuran 500.
    let langganans: Vec<ProdukLangganan> = (0..500).map(|i| langganan(&format!("l{i}"), 150_000 + i)).collect();
    let mulai = Instant::now();
    assert_eq!(sanitasi_langganan(langganans).len(), 500);
    assert_eq!(hitung_pajak(150_000, 11.0).2, 166_500);
    periksa(
        "chat_harga langganan 500 + pajak",
        Duration::from_secs(2),
        mulai.elapsed(),
    );
}
