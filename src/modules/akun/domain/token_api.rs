//! Aturan token API bearer (tabel `api_tokens`): nama bawaan, keputusan valid
//! (belum kedaluwarsa), dan kapan `last_used_at` perlu disentuh lagi.
//!
//! Token diterbitkan tanpa umur bawaan (`expires_at` null): hidup sampai dicabut
//! pemanggil lewat DELETE, atau sampai `expires_at` diisi manual (mis. oleh
//! kebijakan rotasi kelak). Hanya hash token yang disimpan di DB; token asli
//! hanya dikembalikan sekali saat penerbitan.

use jiff::{Span, Timestamp};

/// Nama token bawaan untuk klien web AI bila pemanggil tidak menyebut nama.
pub const NAMA_BAWAAN: &str = "ai-web";
/// Panjang token asli (karakter acak kuat) yang diterbitkan.
pub const PANJANG_TOKEN: usize = 64;
/// Jeda minimum antarpenulisan `last_used_at`: pemakaian lebih rapat dari ini
/// tidak menulis DB lagi, supaya guard tidak menulis setiap request.
pub const JEDA_SENTUH_DETIK: i64 = 60;

/// Nama token efektif: nama pemanggil yang dipotong spasinya bila terisi,
/// selain itu [`NAMA_BAWAAN`].
pub fn nama_token(nama: Option<&str>) -> String {
    match nama.map(str::trim).filter(|isi| !isi.is_empty()) {
        Some(isi) => isi.to_owned(),
        None => NAMA_BAWAAN.to_owned(),
    }
}

/// Token valid pada `sekarang` bila belum punya umur atau umurnya belum lewat
/// (batas tepat = kedaluwarsa, sama seperti aturan token SSO).
pub fn valid(expires_at: Option<Timestamp>, sekarang: Timestamp) -> bool {
    expires_at.is_none_or(|batas| sekarang < batas)
}

/// Perlukah `last_used_at` ditulis ulang pada `sekarang`? Ya bila belum pernah
/// dipakai atau pemakaian terakhir sudah lewat [`JEDA_SENTUH_DETIK`].
pub fn perlu_sentuh(last_used_at: Option<Timestamp>, sekarang: Timestamp) -> bool {
    match last_used_at {
        None => true,
        Some(terakhir) => {
            sekarang
                >= terakhir
                    .checked_add(Span::new().seconds(JEDA_SENTUH_DETIK))
                    .expect("tambah jeda sentuh token API tidak meluap")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{JEDA_SENTUH_DETIK, nama_token, perlu_sentuh, valid};
    use jiff::{Span, Timestamp};

    fn pada(detik: i64) -> Timestamp {
        Timestamp::from_second(detik).expect("detik uji sah")
    }

    #[test]
    fn nama_kosong_jadi_bawaan() {
        assert_eq!(nama_token(None), "ai-web");
        assert_eq!(nama_token(Some("   ")), "ai-web");
        assert_eq!(nama_token(Some("  ai-web-ponsel ")), "ai-web-ponsel");
    }

    #[test]
    fn valid_tanpa_umur_dan_sebelum_batas() {
        assert!(valid(None, pada(100)));
        assert!(valid(Some(pada(200)), pada(100)));
        assert!(!valid(Some(pada(100)), pada(100)));
        assert!(!valid(Some(pada(50)), pada(100)));
    }

    #[test]
    fn sentuh_hanya_bila_berlalu_jeda() {
        let kini = pada(1_000);
        assert!(perlu_sentuh(None, kini));
        let rapat = kini
            .checked_sub(Span::new().seconds(JEDA_SENTUH_DETIK - 1))
            .expect("kurang jeda sah");
        assert!(!perlu_sentuh(Some(rapat), kini));
        let lama = kini
            .checked_sub(Span::new().seconds(JEDA_SENTUH_DETIK))
            .expect("kurang jeda sah");
        assert!(perlu_sentuh(Some(lama), kini));
    }
}
