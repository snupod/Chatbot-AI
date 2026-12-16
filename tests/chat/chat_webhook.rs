//! Webhook gateway: pemetaan status, transisi sah, nominal, tanda tangan SHA-512.

use app::modules::chat::domain::{
    FaktaNotifikasi, StatusBayar, boleh_transisi, nominal_cocok, petakan_status, sha512_hex, tanda_tangan_untuk,
    verifikasi_tanda_tangan,
};

fn fakta<'a>(ts: &'a str, kode: &'a str, fraud: Option<&'a str>) -> FaktaNotifikasi<'a> {
    FaktaNotifikasi {
        transaction_status: ts,
        status_code: kode,
        fraud_status: fraud,
    }
}

#[test]
fn alur_chat_webhook() {
    // Capture kartu terverifikasi menjadi settlement.
    assert_eq!(
        petakan_status(&fakta("capture", "200", Some("accept"))),
        Some(StatusBayar::Settlement)
    );
    assert!(boleh_transisi(StatusBayar::Pending, StatusBayar::Settlement));
    assert!(nominal_cocok("150000.00", 150_000));
}

#[test]
fn sukses_chat_webhook_pemetaan_status() {
    assert_eq!(
        petakan_status(&fakta("settlement", "200", None)),
        Some(StatusBayar::Settlement)
    );
    assert_eq!(
        petakan_status(&fakta("pending", "201", None)),
        Some(StatusBayar::Pending)
    );
    assert_eq!(petakan_status(&fakta("deny", "202", None)), Some(StatusBayar::Deny));
    assert_eq!(petakan_status(&fakta("cancel", "200", None)), Some(StatusBayar::Cancel));
    assert_eq!(petakan_status(&fakta("expire", "407", None)), Some(StatusBayar::Expire));
    assert_eq!(petakan_status(&fakta("refund", "200", None)), Some(StatusBayar::Refund));
    assert_eq!(
        petakan_status(&fakta("partial_refund", "200", None)),
        Some(StatusBayar::Refund)
    );
}

#[test]
fn gagal_chat_webhook_status_diabaikan() {
    // Capture tanpa fraud accept tidak pernah menjadi settlement.
    assert_eq!(petakan_status(&fakta("capture", "200", Some("challenge"))), None);
    assert_eq!(petakan_status(&fakta("capture", "201", Some("accept"))), None);
    assert_eq!(petakan_status(&fakta("capture", "200", None)), None);
    assert_eq!(petakan_status(&fakta("settlement", "200", Some("deny"))), None);
    assert_eq!(petakan_status(&fakta("authorize", "200", None)), None);
}

#[test]
fn gagal_chat_webhook_transisi_terlarang() {
    assert!(!boleh_transisi(StatusBayar::Refund, StatusBayar::Settlement));
    assert!(!boleh_transisi(StatusBayar::Settlement, StatusBayar::Pending));
    assert!(!boleh_transisi(StatusBayar::Settlement, StatusBayar::Expire));
    assert!(!boleh_transisi(StatusBayar::Expire, StatusBayar::Pending));
    // Yang sah: settlement->refund saja dari settlement; pending->pending.
    assert!(boleh_transisi(StatusBayar::Settlement, StatusBayar::Refund));
    assert!(boleh_transisi(StatusBayar::Pending, StatusBayar::Pending));
    assert!(boleh_transisi(StatusBayar::Pending, StatusBayar::Expire));
    assert!(boleh_transisi(StatusBayar::Deny, StatusBayar::Settlement));
}

#[test]
fn gagal_chat_webhook_nominal_tidak_cocok() {
    assert!(nominal_cocok("150000", 150_000));
    assert!(nominal_cocok("150000.0", 150_000));
    assert!(nominal_cocok("150000.00", 150_000));
    assert!(!nominal_cocok("150000.50", 150_000));
    assert!(!nominal_cocok("149999.99", 150_000));
    assert!(!nominal_cocok("Rp150000", 150_000));
    assert!(!nominal_cocok("150000.000", 150_000));
    assert!(!nominal_cocok("", 150_000));
}

#[test]
fn sukses_chat_webhook_tanda_tangan_sha512() {
    // Vektor FIPS 180-4 SHA-512.
    assert_eq!(
        sha512_hex(""),
        "cf83e1357eefb8bdf1542850d66d8007d620e4050b5715dc83f4a921d36ce9ce47d0d13c5d85f2b0ff8318d2877eec2f63b931bd47417a81a538327af927da3e"
    );
    assert_eq!(
        sha512_hex("abc"),
        "ddaf35a193617abacc417349ae20413112e6fa4e89a97ea20a9eeee64b55d39a2192992a274fc1a836ba3c23a3feebbd454d4423643ce80e2a9ac94fa54ca49f"
    );
    let sig = tanda_tangan_untuk("ai-topup_25k-654321-1", "200", "150000.00", "kunci");
    assert_eq!(sig.len(), 128);
    assert!(verifikasi_tanda_tangan(
        "ai-topup_25k-654321-1",
        "200",
        "150000.00",
        &sig,
        "kunci"
    ));
    assert!(verifikasi_tanda_tangan(
        "ai-topup_25k-654321-1",
        "200",
        "150000.00",
        &sig.to_ascii_uppercase(),
        "kunci"
    ));
    assert!(!verifikasi_tanda_tangan(
        "ai-topup_25k-654321-1",
        "200",
        "150000.00",
        &sig,
        "kunci-lain"
    ));
    assert!(!verifikasi_tanda_tangan(
        "ai-topup_25k-654321-1",
        "200",
        "150000.00",
        &sig,
        ""
    ));
    assert!(!verifikasi_tanda_tangan(
        "ai-topup_25k-654321-1",
        "200",
        "150000.00",
        "bukan-hex",
        "kunci"
    ));
}

#[test]
fn peringatan_chat_webhook_tanpa_peringatan() {
    // Status pending gateway adalah status sah, bukan peringatan/perubahan.
    assert_eq!(
        petakan_status(&fakta("pending", "201", None)),
        Some(StatusBayar::Pending)
    );
    assert!(boleh_transisi(StatusBayar::Pending, StatusBayar::Pending));
}
