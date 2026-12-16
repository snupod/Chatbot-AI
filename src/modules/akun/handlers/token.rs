//! Handler token API bearer: terbitkan token dari kredensial (login klien
//! eksternal seperti web AI) dan cabut token yang disajikan. Terdaftar di grup
//! api (`src/routes/api.rs`) lewat [`routes_token`], jadi path akhirnya
//! `/api/auth/token`. Kredensial diperiksa lewat guard sesi (`validate`
//! tanpa membuat sesi) dengan urutan keputusan yang sama seperti masuk sesi.

use laravel::auth::{Auth, Authenticate};
use laravel::hash::Password;
use laravel::http::middleware::Throttle;
use laravel::prelude::*;
use laravel::routing::Router;
use laravel::validation::Sometimes;
use serde_json::{Value, json};

use super::super::actions;
use super::super::domain;
use super::super::guard::ApiTokens;
use super::super::models::User;
use super::pengguna;

#[laravel::input]
#[validate(anyone)]
pub struct TerbitkanToken {
    #[transform(lowercase)]
    #[validate(required, email, max_length(160))]
    pub email: String,
    #[validate(required)]
    pub password: Password,
    #[validate(max_length(100))]
    pub name: Sometimes<String>,
}

/// POST terbitkan token: salah kredensial 401, akun nonaktif 403, bentuk
/// salah 422 (validator). Token asli hanya ada di respons ini.
pub async fn terbitkan(auth: Auth<User>, Valid(form): Valid<TerbitkanToken>) -> laravel::Result<Json<Value>> {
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
    let token = actions::terbitkan_token(&user, form.name.present().map(String::as_str)).await?;
    Ok(Json(json!({
        "token": token,
        "token_type": "Bearer",
        "user": {
            "id": user.id,
            "name": user.name,
            "email": user.email,
            "role": user.role.sebagai_str(),
        },
    })))
}

/// DELETE cabut token yang disajikan. Bearer wajib: sesi saja tidak cukup
/// (rute memang di belakang guard yang sama, tetapi pencabutan hanya bermakna
/// untuk token yang disajikan).
pub async fn cabut(request: Request) -> laravel::Result<Json<Value>> {
    let Some(token) = request.bearer_token() else {
        return Err(laravel::abort_with(401, "Token Bearer wajib"));
    };
    let token_hash = actions::hash_token_api(token)?;
    actions::cabut_token(&token_hash).await?;
    Ok(Json(json!({ "success": true })))
}

/// Rute token untuk grup api: `POST /auth/token`, `DELETE /auth/token`
/// (akhir `/api/auth/token`), plus `GET /auth/me` (akhir `/api/auth/me`,
/// handler yang sama dengan `/auth/me` sesi grup web) di belakang guard yang
/// sama — bearer maupun cookie sesi diterima.
pub fn routes_token(route: &mut Router) {
    route
        .get("/auth/me", pengguna::saya)
        .middleware(Authenticate::via::<ApiTokens>());

    route.prefix("/auth/token").group(|route| {
        route
            .post("/", terbitkan)
            .middleware(Throttle::per_minute(5).bucket("akun-token-terbit"));
        route.delete("/", cabut).middleware(Authenticate::via::<ApiTokens>());
    });
}
