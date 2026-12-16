//! Proses `chat_relay` — uraian balasan layanan AI eksternal (murni): parse
//! payload kecil vs besar pada jalur yang sama.

use std::time::{Duration, Instant};

use app::modules::chat::actions::parse_balasan_layanan;
use app::testing::performa::periksa;
use serde_json::json;

#[test]
#[ignore = "suite performa dijalankan terpisah (release)"]
fn performa_chat_relay() {
    // Kecil: balasan satu kalimat.
    let mulai = Instant::now();
    for i in 0..1_000 {
        let data = json!({
            "choices": [{ "message": { "content": format!("Balasan uji ke-{i}") } }]
        });
        assert!(parse_balasan_layanan(&data).is_some());
    }
    periksa(
        "chat_relay parse 1_000 payload kecil",
        Duration::from_secs(2),
        mulai.elapsed(),
    );

    // Besar: balasan 100 KB — jalur uraian yang sama.
    let teks = "kalimat balasan performa ".repeat(4_000);
    let mulai = Instant::now();
    for _ in 0..100 {
        let data = json!({ "choices": [{ "message": { "content": teks } }] });
        let balasan = parse_balasan_layanan(&data).expect("payload besar terurai");
        assert_eq!(balasan.teks.len(), teks.len());
    }
    periksa(
        "chat_relay parse 100 payload 100 KB",
        Duration::from_secs(5),
        mulai.elapsed(),
    );
}
