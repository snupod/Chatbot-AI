//! Relay layanan AI eksternal (uraian balasan murni) + kuota tamu.
//!
//! Relay gagal menghasilkan `None` dari `parse_balasan_layanan`; jalur
//! `tambah_pesan`/`pesan_tamu` di actions mengubahnya menjadi galat
//! layanan-tidak-tersedia (503) SEBELUM `consume_for_message` dipanggil —
//! jadi kegagalan relay tidak pernah menagih billing.

use serde_json::json;

use app::modules::chat::actions::parse_balasan_layanan;
use app::modules::chat::domain::tamu::{MAKS_TAMU, UMUR_KUNCI_TAMU_DTK, boleh_tamu, kunci_tamu};

#[test]
fn alur_chat_relay() {
    let data = json!({
        "choices": [{ "message": { "role": "assistant", "content": "  Halo dunia  " } }]
    });
    let balasan = parse_balasan_layanan(&data).expect("balasan terurai");
    assert_eq!(balasan.teks, "Halo dunia");
    assert_eq!(balasan.rincian, None);
}

#[test]
fn sukses_chat_relay_usage_layanan() {
    // Usage nyata layanan dipakai apa adanya, cache terpisah untuk tarif cache.
    let data = json!({
        "choices": [{ "message": { "content": "Jawaban" } }],
        "usage": {
            "prompt_tokens": 100,
            "completion_tokens": 50,
            "prompt_tokens_details": { "cached_tokens": 10 }
        }
    });
    let balasan = parse_balasan_layanan(&data).expect("balasan terurai");
    let rincian = balasan.rincian.expect("rincian dari usage layanan");
    assert_eq!(rincian.input, 100);
    assert_eq!(rincian.output, 50);
    assert_eq!(rincian.cache, 10);
    assert_eq!(rincian.total(), 160);
}

#[test]
fn gagal_chat_relay_tanpa_tagihan() {
    // Tak ada jawaban layak → None → actions membalas 503 tanpa konsumsi.
    assert_eq!(parse_balasan_layanan(&json!({ "choices": [] })), None);
    assert_eq!(
        parse_balasan_layanan(&json!({
            "choices": [{ "message": { "content": "   " } }]
        })),
        None
    );
    assert_eq!(parse_balasan_layanan(&json!({})), None);
    assert_eq!(parse_balasan_layanan(&json!(null)), None);
}

#[test]
fn peringatan_chat_relay_tanpa_peringatan() {
    // Usage parsial (tanpa completion) → teks tetap dipakai, rincian None
    // (actions jatuh ke estimasi token lama).
    let data = json!({
        "choices": [{ "message": { "content": "Baik" } }],
        "usage": { "prompt_tokens": 10 }
    });
    let balasan = parse_balasan_layanan(&data).expect("balasan terurai");
    assert_eq!(balasan.teks, "Baik");
    assert_eq!(balasan.rincian, None);
}

#[test]
fn alur_chat_tamu() {
    assert_eq!(
        kunci_tamu("203.0.113.7", "2026-12-16"),
        "ai:tamu:203.0.113.7:2026-12-16"
    );
    assert!(boleh_tamu(1));
    assert!(boleh_tamu(MAKS_TAMU));
}

#[test]
fn sukses_chat_tamu_kuota_lima() {
    // Lima pesan pertama lewat (kontrak kuota tamu 5/IP/hari), kenaikan
    // ke-6 ditolak; umur kunci 24 jam + margin.
    for i in 1..=MAKS_TAMU {
        assert!(boleh_tamu(i));
    }
    assert!(!boleh_tamu(MAKS_TAMU + 1));
    assert_eq!(UMUR_KUNCI_TAMU_DTK, 25 * 3600);
}

#[test]
fn gagal_chat_tamu_kuota_habis() {
    assert_eq!(MAKS_TAMU, 5);
    assert!(!boleh_tamu(MAKS_TAMU + 1));
    assert!(!boleh_tamu(99));
}

#[test]
fn peringatan_chat_tamu_tanpa_peringatan() {
    // Kunci berbeda per IP dan per tanggal (jendela berganti harian).
    assert_ne!(
        kunci_tamu("198.51.100.1", "2026-12-16"),
        kunci_tamu("198.51.100.2", "2026-12-16")
    );
    assert_ne!(
        kunci_tamu("198.51.100.1", "2026-12-16"),
        kunci_tamu("198.51.100.1", "2026-12-17")
    );
}
