//! Aturan akun pengguna (tabel `users`): normalisasi email, keputusan masuk/ganti sandi,
//! dan validasi field profil.
//!
//! Port dari domain identitas LMS, dipangkas ke yang dipakai platform AI: pendaftaran
//! sederhana, masuk, profil, ganti sandi, dan token API. Peran di sini adalah konstanta
//! string; enum `Role` di lapisan model adalah satu-satunya definisi bertipe dan teks
//! serialisasinya wajib sama dengan konstanta ini.

/// Peran bawaan akun baru.
pub const PERAN_UMUM: &str = "student";
/// Peran pengelola.
pub const PERAN_ADMIN: &str = "admin";

/// Email dinormalisasi: potong spasi pinggir dan huruf kecil (paritas `lowercase: true` lama).
pub fn normalisasi_email(email: &str) -> String {
    email.trim().to_lowercase()
}

/// Keputusan akhir masuk setelah kredensial diperiksa pemanggil.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeputusanMasuk {
    /// Sandi cocok dan akun aktif.
    Boleh,
    /// Sandi salah atau akun tidak ada (pesan untuk pengguna sengaja disamakan).
    KredensialSalah,
    /// Sandi cocok tetapi akun dinonaktifkan.
    AkunNonaktif,
}

/// Urutan lama dipertahankan: sandi diperiksa dulu; akun nonaktif hanya terungkap bila
/// sandi benar, supaya percobaan sandi salah tidak membocorkan status akun.
pub fn keputusan_masuk(sandi_cocok: bool, is_active: bool) -> KeputusanMasuk {
    if !sandi_cocok {
        KeputusanMasuk::KredensialSalah
    } else if !is_active {
        KeputusanMasuk::AkunNonaktif
    } else {
        KeputusanMasuk::Boleh
    }
}

/// Boleh mengganti sandi? Akun yang sandinya belum pernah diatur sendiri
/// (`password_set=false`) boleh langsung mengatur tanpa sandi lama (paritas lama).
pub fn boleh_ganti_sandi(password_set: bool, sandi_lama_cocok: bool) -> bool {
    !password_set || sandi_lama_cocok
}

/// Sandi pengguna: 8—72 bita (72 adalah batas bcrypt; dihitung bita, bukan karakter).
pub fn sandi_valid(sandi: &str) -> bool {
    (8..=72).contains(&sandi.len())
}

/// Nama: 2—80 karakter setelah spasi pinggir dipotong pemanggil (paritas Zod lama).
pub fn nama_valid(nama: &str) -> bool {
    (2..=80).contains(&nama.chars().count())
}

/// Bio: maksimal 400 karakter (boleh kosong).
pub fn bio_valid(bio: &str) -> bool {
    bio.chars().count() <= 400
}

/// Avatar: kosong, URL `http://`/`https://`, atau key media berpola `<bucket>/<path>`
/// (paritas regex lama: bucket diawali huruf kecil lalu huruf kecil/angka/strip).
/// Maksimal 500 karakter.
pub fn avatar_valid(avatar: &str) -> bool {
    if avatar.chars().count() > 500 {
        return false;
    }
    if avatar.is_empty() || avatar.starts_with("https://") || avatar.starts_with("http://") {
        return true;
    }
    let Some((bucket, path)) = avatar.split_once('/') else {
        return false;
    };
    let bucket_valid = bucket.chars().next().is_some_and(|c| c.is_ascii_lowercase())
        && bucket
            .chars()
            .skip(1)
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
    let path_valid = !path.is_empty()
        && path
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '/' | '-'));
    bucket_valid && path_valid
}
