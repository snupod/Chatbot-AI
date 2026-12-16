//! Proses `chat_pemenuhan` — perpanjangan langganan idempoten (murni):
//! `hitung_perpanjangan` dalam jumlah besar pada jalur yang sama.

use std::time::{Duration, Instant};

use app::modules::chat::domain::langganan::hitung_perpanjangan;
use app::testing::performa::periksa;
use jiff::Timestamp;

fn saat(teks: &str) -> Timestamp {
    teks.parse().expect("cap waktu uji valid")
}

#[test]
#[ignore = "suite performa dijalankan terpisah (release)"]
fn performa_chat_pemenuhan() {
    let sekarang = saat("2026-12-16T10:00:00Z");

    // 100_000 perpanjangan baru (jalur pemenuhan langganan).
    let mulai = Instant::now();
    for i in 0..100_000 {
        assert!(hitung_perpanjangan(sekarang, None, None, 30 + (i % 3), false).is_some());
    }
    periksa(
        "chat_pemenuhan 100_000 perpanjangan baru",
        Duration::from_secs(2),
        mulai.elapsed(),
    );

    // 100_000 penolakan idempoten (order sudah diterapkan) — jalur sama.
    let mulai = Instant::now();
    for _ in 0..100_000 {
        assert_eq!(hitung_perpanjangan(sekarang, None, None, 30, true), None);
    }
    periksa(
        "chat_pemenuhan 100_000 penolakan idempoten",
        Duration::from_secs(2),
        mulai.elapsed(),
    );
}
