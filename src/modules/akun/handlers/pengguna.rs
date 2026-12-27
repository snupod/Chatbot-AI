//! Handler profil sendiri: `me` dan ubah profil. Tidak ada hapus pengguna
//! (paritas lama — nonaktifkan lewat `is_active`).

use laravel::prelude::*;
use laravel::validation::Sometimes;

use super::super::actions::{self, UbahProfil};
use super::super::models::User;

/// GET pengguna yang sedang masuk (paritas `GET auth/me` + `GET users/me` lama).
pub async fn saya(Authenticated(user): Authenticated<User>) -> Json<actions::PenggunaAman> {
    Json(actions::aman(&user))
}

#[laravel::input]
#[validate(authenticated)]
pub struct UbahSaya {
    #[validate(max_length(80))]
    pub name: Sometimes<String>,
    #[validate(max_length(400))]
    pub bio: Sometimes<Option<String>>,
    #[validate(max_length(500))]
    pub avatar_url: Sometimes<Option<String>>,
}

/// PATCH profil sendiri: hanya field yang dikirim yang berubah.
pub async fn ubah_saya(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<UbahSaya>,
) -> laravel::Result<Json<actions::PenggunaAman>> {
    let ubah = UbahProfil {
        name: form.name.present().cloned(),
        bio: form.bio.present().map(|v| v.clone().unwrap_or_default()),
        avatar_url: form.avatar_url.present().map(|v| v.clone().unwrap_or_default()),
    };
    Ok(Json(actions::ubah_profil(user.id, ubah).await?))
}
