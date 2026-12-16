//! Handler pendaftaran sederhana: buat akun langsung terverifikasi
//! (keputusan port — lihat `actions::daftar` dan CATATAN).

use laravel::hash::Password;
use laravel::prelude::*;
use serde_json::Value;

use super::super::actions;
use super::super::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct Daftar {
    #[validate(required, min_length(2), max_length(80))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(160), unique(User::email))]
    pub email: String,
    #[validate(required, password, confirmed)]
    pub password: Password,
}

/// POST register: buat akun, langsung terverifikasi, tanpa email challenge.
pub async fn daftar(Valid(form): Valid<Daftar>) -> laravel::Result<Json<Value>> {
    let user = actions::daftar(&form.name, &form.email, &form.password).await?;
    Ok(Json(serde_json::to_value(&user).unwrap_or(Value::Null)))
}
