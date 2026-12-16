//! Proses `chat_konsumsi` — keputusan konsumsi pesan (murni): `putuskan`
//! dalam jumlah besar pada jalur yang sama.

use std::time::{Duration, Instant};

use app::modules::chat::domain::konsumsi::{KeadaanKonsumsi, KeputusanKonsumsi, putuskan};
use app::testing::performa::periksa;

#[test]
#[ignore = "suite performa dijalankan terpisah (release)"]
fn performa_chat_konsumsi() {
    let keadaan = KeadaanKonsumsi {
        pro_aktif: false,
        terpakai_hari_ini: 20,
        batas_harian: 20,
        saldo_mikro: 500_000_000,
    };

    // 100_000 keputusan debit (jalur tiap pesan berbayar).
    let mulai = Instant::now();
    for i in 0..100_000 {
        assert_eq!(putuskan(&keadaan, 250_000 + (i % 100)), KeputusanKonsumsi::DebitSaldo);
    }
    periksa(
        "chat_konsumsi 100_000 keputusan debit",
        Duration::from_secs(2),
        mulai.elapsed(),
    );

    // Keadaan Pro & kuota: jalur yang sama, biaya apa pun.
    let pro = KeadaanKonsumsi {
        pro_aktif: true,
        ..keadaan
    };
    let mulai = Instant::now();
    for i in 0..100_000 {
        assert_eq!(putuskan(&pro, i), KeputusanKonsumsi::Pro);
    }
    periksa(
        "chat_konsumsi 100_000 keputusan pro",
        Duration::from_secs(2),
        mulai.elapsed(),
    );
}
