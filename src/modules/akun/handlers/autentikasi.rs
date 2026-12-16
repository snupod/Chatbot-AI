//! Handler sesi: masuk/keluar dan ganti sandi. Memakai guard sesi framework
//! (bukan JWT/refresh lama).

use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::prelude::*;
use serde_json::{Value, json};

use super::super::actions;
use super::super::domain;
use super::super::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct Masuk {
    #[transform(lowercase)]
    #[validate(required, email)]
    pub email: String,
    #[validate(required)]
    pub password: Password,
    #[serde(default)]
    pub remember: bool,
}

/// POST masuk: periksa kredensial lewat guard, tolak akun nonaktif (urutan lama),
/// lalu buat sesi.
pub async fn masuk(auth: Auth<User>, Valid(form): Valid<Masuk>) -> laravel::Result<Json<Value>> {
    let Some(user) = auth.validate(&form.email, &form.password).await? else {
        return Err(laravel::abort_with(401, "Email atau password salah"));
    };
    match domain::akun::keputusan_masuk(true, user.is_active) {
        domain::akun::KeputusanMasuk::Boleh => {}
        domain::akun::KeputusanMasuk::AkunNonaktif => {
            return Err(laravel::abort_with(403, "Akun dinonaktifkan"));
        }
        domain::akun::KeputusanMasuk::KredensialSalah => {
            return Err(laravel::abort_with(401, "Email atau password salah"));
        }
    }
    auth.login(&user).remember(form.remember).await?;
    Ok(Json(json!({ "user": actions::aman(&user) })))
}

/// POST keluar: cabut sesi framework saat ini.
pub async fn keluar(auth: Auth<User>) -> laravel::Result<Json<Value>> {
    auth.logout().await?;
    Ok(Json(json!({ "success": true })))
}

#[laravel::input]
#[validate(authenticated)]
pub struct GantiSandi {
    #[serde(default)]
    pub current_password: Option<Password>,
    #[validate(required, password, confirmed)]
    pub new_password: Password,
}

/// PATCH ganti sandi sendiri: periksa sandi lama bila akun bersandi sendiri, perbarui
/// lewat framework (sesi saat ini tetap sah, sesi lain guruh), tandai sandi diatur.
pub async fn ganti_sandi(auth: Auth<User>, Valid(form): Valid<GantiSandi>) -> laravel::Result<Json<Value>> {
    let Some(user) = auth.user().await? else {
        return Err(laravel::abort_with(401, "Sesi tidak valid"));
    };
    actions::periksa_ganti_sandi(&user, form.current_password.as_ref()).await?;
    auth.update_password(&form.new_password).await?;
    actions::tandai_sandi_diatur(user.id).await?;
    Ok(Json(json!({ "success": true })))
}
