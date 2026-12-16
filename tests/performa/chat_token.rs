//! Proses `chat_token` — estimasi token & biaya (murni): teks kecil vs besar
//! pada jalur yang sama.

use std::time::{Duration, Instant};

use app::modules::chat::domain::token::{TarifToken, biaya_mikro, estimasi_token};
use app::testing::performa::periksa;

#[test]
#[ignore = "suite performa dijalankan terpisah (release)"]
fn performa_chat_token() {
    let tarif = TarifToken {
        input_per_1m: 150_000,
        output_per_1m: 75_000,
        cache_per_1m: 30_000,
    };

    // Kecil: 1_000 estimasi pesan pendek.
    let mulai = Instant::now();
    for _ in 0..1_000 {
        let rincian = estimasi_token("halo dunia", 1, None);
        assert!(biaya_mikro(&rincian, &tarif) > 0);
    }
    periksa(
        "chat_token 1_000 estimasi pesan pendek",
        Duration::from_secs(2),
        mulai.elapsed(),
    );

    // Besar: 100 estimasi teks 100 KB — jalur yang sama.
    let teks = "kalimat estimasi token performa ".repeat(2_500);
    let mulai = Instant::now();
    for _ in 0..100 {
        let rincian = estimasi_token(&teks, 3, Some(&teks));
        assert!(biaya_mikro(&rincian, &tarif) > 0);
    }
    periksa(
        "chat_token 100 estimasi teks 100 KB",
        Duration::from_secs(5),
        mulai.elapsed(),
    );
}
