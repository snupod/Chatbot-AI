//! Guard request token API bearer (`Authenticate::via::<ApiTokens>()`).
//!
//! Urutan per request:
//! 1. Ada header `Authorization: Bearer` → hash (HMAC-SHA256 pola existing),
//!    cari baris `api_tokens` ber-hash itu; tolak bila tak ada, lewat umur
//!    (`domain::token_api::valid`), atau akun nonaktif. Sentuh `last_used_at`
//!    bila sudah lewat jeda domain. Bearer yang disajikan tapi tidak sah TIDAK
//!    jatuh ke sesi — yang disajikan adalah kredensial request ini.
//! 2. Tanpa bearer → fallback sesi: delegasi ke guard sesi framework lewat
//!    `request.user()` (id pengguna dari sesi, fingerprint sandi & remember
//!    cookie diperiksa framework persis seperti rute sesi biasa). Guard tidak
//!    membaca kunci sesi mentah, jadi invalidasi sesi framework tetap utuh.
//!    Tanpa ekstensi sesi sama sekali → guest (`None`).

use laravel::auth::RequestGuard;
use laravel::container::singleton;
use laravel::prelude::*;

use super::actions;
use super::domain;
use super::models::{ApiToken, User};
use crate::adaptor::waktu::sekarang;

#[singleton]
pub struct ApiTokens;

impl RequestGuard for ApiTokens {
    type User = User;

    async fn user(&self, request: &mut Request) -> laravel::Result<Option<User>> {
        if let Some(token) = request.bearer_token() {
            let kini = sekarang();
            let token_hash = actions::hash_token_api(token)?;
            let Some(baris) = ApiToken::first_where(ApiToken::token_hash.eq(&token_hash)).await? else {
                return Ok(None);
            };
            if !domain::token_api::valid(baris.expires_at, kini) {
                return Ok(None);
            }
            let user = User::find(baris.user_id).await?.filter(|user| user.is_active);
            let Some(user) = user else {
                return Ok(None);
            };
            if domain::token_api::perlu_sentuh(baris.last_used_at, kini) {
                ApiToken::query()
                    .filter(ApiToken::id.eq(baris.id))
                    .update()
                    .last_used_at(Some(kini))
                    .await?;
            }
            return Ok(Some(user));
        }

        if request.session().is_ok() {
            return request.user().await;
        }

        Ok(None)
    }
}
