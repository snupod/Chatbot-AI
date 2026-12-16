//! Kasus pakai modul akun: pendaftaran sederhana, masuk/keluar sesi (handler),
//! profil sendiri, ganti sandi, dan token API bearer untuk Web AI.
//!
//! Port dari actions identitas LMS, dipangkas ke yang dipakai platform AI.
//! Handler hanya menerjemahkan HTTP; aturan ada di `domain/`, I/O (sandi, DB) di sini.
//! Sesi memakai guard sesi framework — token API hanya untuk klien eksternal ber-bearer.

use laravel::hash::{Password, check, make};
use laravel::model::{create, update};
use laravel::time::Timestamp;
use serde::Serialize;

use super::domain;
use super::models::{ApiToken, Role, User};
use crate::adaptor::galat::ke_galat_framework;

type Hasil<T> = laravel::Result<T>;

fn galat(jenis: crate::kernel::galat::JenisGalat, pesan: &str) -> laravel::Error {
    ke_galat_framework(crate::kernel::galat::Galat::baru(jenis, pesan.to_string()))
}

fn dengan_status(status: u16, pesan: &str) -> laravel::Error {
    laravel::abort_with(status, pesan.to_string())
}

fn tidak_valid(pesan: &str) -> laravel::Error {
    galat(crate::kernel::galat::JenisGalat::TidakValid, pesan)
}

fn konflik(pesan: &str) -> laravel::Error {
    galat(crate::kernel::galat::JenisGalat::Konflik, pesan)
}

// ---------------------------------------------------------------------------
// DTO aman (paritas SafeUser lama: tanpa hash sandi)
// ---------------------------------------------------------------------------

/// Representasi pengguna yang aman dikirim ke klien (paritas `SafeUser` lama).
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PenggunaAman {
    pub id: u64,
    pub name: String,
    pub email: String,
    pub role: String,
    pub bio: String,
    pub avatar_url: String,
    pub is_active: bool,
    pub has_user_password: bool,
    pub created_at: Timestamp,
}

/// Petakan model ke DTO aman. Dipakai semua respons pengguna.
pub fn aman(user: &User) -> PenggunaAman {
    PenggunaAman {
        id: user.id,
        name: user.name.clone(),
        email: user.email.clone(),
        role: user.role.sebagai_str().to_owned(),
        bio: user.bio.clone(),
        avatar_url: user.avatar_url.clone(),
        is_active: user.is_active,
        has_user_password: user.password_set,
        created_at: user.created_at,
    }
}

// ---------------------------------------------------------------------------
// Helper rahasia, hash, token acak
// ---------------------------------------------------------------------------

/// Kunci rahasia aplikasi untuk HMAC token. Tanpa `APP_KEY` hash tidak aman.
fn kunci() -> Hasil<String> {
    laravel::config().app.key.clone().ok_or_else(|| {
        galat(
            crate::kernel::galat::JenisGalat::Sistem,
            "APP_KEY belum diatur; hash token tidak aman",
        )
    })
}

fn token_acak(panjang: usize) -> String {
    laravel::str::random(panjang)
}

// ---------------------------------------------------------------------------
// Pendaftaran sederhana
// ---------------------------------------------------------------------------

/// Keputusan verifikasi email (lihat CATATAN): platform AI tidak menjalankan
/// alur verifikasi email — akun baru langsung terverifikasi. MAIL bawaan dev
/// adalah `log`, jadi tidak ada email nyata yang bisa diverifikasi pun; alur
/// challenge OTP LMS sengaja tidak diporting.
pub async fn daftar(name: &str, email: &str, password: &Password) -> Hasil<PenggunaAman> {
    let email = domain::akun::normalisasi_email(email);
    let nama = validasi_nama(name)?;
    validasi_sandi(password.as_str())?;
    if User::first_where(User::email.eq(email.clone())).await?.is_some() {
        return Err(konflik("Email sudah terdaftar"));
    }
    let user = create!(User {
        name: nama,
        email,
        email_verified_at: sekarang(),
        password: make(password.as_str()).await?,
        password_set: true,
        role: Role::Student,
    })
    .await?;
    Ok(aman(&user))
}

fn validasi_nama(nama: &str) -> Hasil<String> {
    let bersih = nama.trim().to_owned();
    if bersih.chars().count() < 2 {
        return Err(tidak_valid("Nama minimal 2 karakter"));
    }
    if !domain::akun::nama_valid(&bersih) {
        return Err(tidak_valid("Nama maksimal 80 karakter"));
    }
    Ok(bersih)
}

fn validasi_sandi(sandi: &str) -> Hasil<()> {
    if sandi.len() < 8 {
        return Err(tidak_valid("Password minimal 8 karakter"));
    }
    if !domain::akun::sandi_valid(sandi) {
        return Err(tidak_valid("Password maksimal 72 karakter"));
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Profil sendiri & ganti sandi
// ---------------------------------------------------------------------------

pub struct UbahProfil {
    pub name: Option<String>,
    pub bio: Option<String>,
    pub avatar_url: Option<String>,
}

/// Ubah profil sendiri (paritas `updateProfile` lama) dengan validasi domain.
pub async fn ubah_profil(user_id: u64, ubah: UbahProfil) -> Hasil<PenggunaAman> {
    let mut user = User::find(user_id)
        .await?
        .ok_or_else(|| galat(crate::kernel::galat::JenisGalat::TidakAda, "User tidak ditemukan"))?;
    let mut berubah = false;
    let mut name_baru = user.name.clone();
    let mut bio_baru = user.bio.clone();
    let mut avatar_baru = user.avatar_url.clone();

    if let Some(name) = &ubah.name {
        name_baru = validasi_nama(name)?;
        berubah = true;
    }
    if let Some(bio) = &ubah.bio {
        let bio = bio.trim().to_owned();
        if !domain::akun::bio_valid(&bio) {
            return Err(tidak_valid("Bio maksimal 400 karakter"));
        }
        bio_baru = bio;
        berubah = true;
    }
    if let Some(avatar) = &ubah.avatar_url {
        let avatar = avatar.trim().to_owned();
        if !domain::akun::avatar_valid(&avatar) {
            return Err(tidak_valid("URL avatar tidak valid"));
        }
        avatar_baru = avatar;
        berubah = true;
    }
    if !berubah {
        return Err(tidak_valid("Minimal satu field diisi"));
    }

    update!(user {
        name: &name_baru,
        bio: &bio_baru,
        avatar_url: &avatar_baru
    })
    .await?;
    user.name = name_baru;
    user.bio = bio_baru;
    user.avatar_url = avatar_baru;
    Ok(aman(&user))
}

/// Periksa sandi lama sebelum ganti sandi (akun bersandi sendiri wajib sandi lama).
pub async fn periksa_ganti_sandi(user: &User, sandi_lama: Option<&Password>) -> Hasil<()> {
    let cocok = if user.password_set {
        match sandi_lama {
            Some(sandi) => check(sandi.as_str(), &user.password).await,
            None => false,
        }
    } else {
        false
    };
    if !domain::akun::boleh_ganti_sandi(user.password_set, cocok) {
        return Err(dengan_status(401, "Password saat ini salah"));
    }
    Ok(())
}

/// Tandai sandi sudah diatur sendiri — dipanggil sesudah hash sandi diperbarui lewat
/// mekanisme framework (`update_password`) oleh handler, supaya sesi saat ini tetap sah.
pub async fn tandai_sandi_diatur(user_id: u64) -> Hasil<()> {
    let mut user = User::find(user_id)
        .await?
        .ok_or_else(|| galat(crate::kernel::galat::JenisGalat::TidakAda, "User tidak ditemukan"))?;
    update!(user { password_set: true }).await?;
    Ok(())
}

// ---------------------------------------------------------------------------
// Token API bearer (tabel `api_tokens`)
// ---------------------------------------------------------------------------

fn sekarang() -> Timestamp {
    crate::adaptor::waktu::sekarang()
}

/// Hash HMAC-SHA256 label `api-token` (hex 64); kunci = `APP_KEY`. Dipakai
/// guard saat memeriksa token yang disajikan — token asli tidak pernah disimpan.
pub fn hash_token_api(teks: &str) -> Hasil<String> {
    Ok(domain::sandi::hmac_sha256_hex(&kunci()?, &["api-token", teks]))
}

/// Terbitkan token API untuk pengguna; hanya hashnya disimpan dan token asli
/// dikembalikan sekali di sini. Umur kosong (hidup sampai dicabut/diisi manual).
pub async fn terbitkan_token(user: &User, name: Option<&str>) -> Hasil<String> {
    let token = token_acak(domain::token_api::PANJANG_TOKEN);
    let nama = domain::token_api::nama_token(name);
    create!(ApiToken {
        user_id: user.id,
        name: &nama,
        token_hash: &hash_token_api(&token)?,
        last_used_at: None::<Timestamp>,
        expires_at: None::<Timestamp>,
    })
    .await?;
    Ok(token)
}

/// Cabut token yang hashnya disajikan: hapus barisnya. Idempoten — token yang
/// sudah tak ada perlakukan sama (tak ada yang perlu dicabut).
pub async fn cabut_token(token_hash: &str) -> Hasil<()> {
    ApiToken::query()
        .filter(ApiToken::token_hash.eq(token_hash))
        .delete()
        .await?;
    Ok(())
}
