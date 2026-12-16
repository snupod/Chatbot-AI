//! Proses `chat_tamu` — kuota tamu per IP (murni): kunci + keputusan dalam
//! jumlah besar pada jalur yang sama.

use std::time::{Duration, Instant};

use app::modules::chat::domain::tamu::{boleh_tamu, kunci_tamu};
use app::testing::performa::periksa;

#[test]
#[ignore = "suite performa dijalankan terpisah (release)"]
fn performa_chat_tamu() {
    // 100_000 kunci + keputusan kuota (jalur tiap pesan tamu masuk).
    let mulai = Instant::now();
    for i in 0..100_000 {
        let kunci = kunci_tamu(&format!("203.0.113.{0}", i % 255), "2026-12-16");
        assert!(kunci.starts_with("ai:tamu:"));
        assert!(boleh_tamu(1));
        assert!(!boleh_tamu(99));
    }
    periksa(
        "chat_tamu 100_000 keputusan kuota",
        Duration::from_secs(2),
        mulai.elapsed(),
    );
}
