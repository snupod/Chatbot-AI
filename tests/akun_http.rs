//! Feature test HTTP modul akun: register sederhana (langsung terverifikasi),
//! login sesi, me, ganti sandi, dan token bearer (jalur Web AI).

use app::modules::akun::models::{ApiToken, User};
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;

async fn pengguna_uji() -> laravel::Result<User> {
    create!(User::factory() { password: "password", is_active: true }).await
}

#[laravel::test]
async fn alur_akun_daftar_lalu_login_dan_me(app: Application) -> laravel::Result<()> {
    // Register: akun baru langsung terverifikasi (keputusan port, tanpa challenge email).
    let daftar = app
        .post("/auth/register")
        .json(json!({
            "name": "Budi Uji",
            "email": "Budi@Contoh.id",
            "password": "sandi-rahasia",
            "password_confirmation": "sandi-rahasia",
        }))
        .await;
    daftar
        .assert_ok()
        .assert_json_path("email", "budi@contoh.id")
        .assert_json_path("hasUserPassword", true);
    app.assert_database_has("users", json!({ "email": "budi@contoh.id" }))
        .await;

    // Login sesi dengan kredensial yang baru dibuat.
    let login: TestResponse = app
        .post("/auth/login")
        .json(json!({ "email": "budi@contoh.id", "password": "sandi-rahasia" }))
        .await;
    login.assert_ok();
    let user = User::first_where(User::email.eq("budi@contoh.id"))
        .await?
        .expect("akun ada");

    // /auth/me dan /users/me menerima sesi login.
    app.get("/auth/me")
        .with_cookies_from(&login)
        .await
        .assert_ok()
        .assert_json_path("email", "budi@contoh.id");
    app.get("/users/me")
        .with_cookies_from(&login)
        .await
        .assert_ok()
        .assert_json_path("id", user.id);

    Ok(())
}

#[laravel::test]
async fn gagal_akun_daftar_email_duplikat(app: Application) -> laravel::Result<()> {
    let ada = pengguna_uji().await?;
    app.post("/auth/register")
        .json(json!({
            "name": "Budi Lagi",
            "email": ada.email.as_str(),
            "password": "sandi-rahasia",
            "password_confirmation": "sandi-rahasia",
        }))
        .await
        .assert_status(422);
    Ok(())
}

#[laravel::test]
async fn gagal_akun_daftar_validasi_bentuk_salah(app: Application) {
    app.post("/auth/register")
        .json(json!({ "name": "B", "email": "bukan-email", "password": "pendek" }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["email", "name", "password"]);
}

#[laravel::test]
async fn peringatan_akun_daftar_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    // Register normal tidak menghasilkan akun nonaktif dan tidak butuh verifikasi.
    app.post("/auth/register")
        .json(json!({
            "name": "Cici Uji",
            "email": "cici@contoh.id",
            "password": "sandi-rahasia",
            "password_confirmation": "sandi-rahasia",
        }))
        .await
        .assert_ok();
    app.assert_database_has("users", json!({ "email": "cici@contoh.id", "is_active": true }))
        .await;
    Ok(())
}

#[laravel::test]
async fn sukses_akun_profil_ubah_profil_dan_ganti_sandi(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password", is_active: true, password_set: true }).await?;
    let login: TestResponse = app
        .post("/auth/login")
        .json(json!({ "email": user.email, "password": "password" }))
        .await;
    login.assert_ok().assert_authenticated_as(&user);

    // PATCH profil sendiri.
    app.patch("/users/me")
        .with_cookies_from(&login)
        .json(json!({ "bio": "Pengguna AI" }))
        .await
        .assert_ok()
        .assert_json_path("bio", "Pengguna AI");

    // PATCH ganti sandi: sandi lama salah ditolak 401; benar sukses.
    app.patch("/auth/password")
        .with_cookies_from(&login)
        .json(json!({ "current_password": "sandi-salah", "new_password": "sandi-baru-123", "new_password_confirmation": "sandi-baru-123" }))
        .await
        .assert_status(401);
    app.patch("/auth/password")
        .with_cookies_from(&login)
        .json(json!({ "current_password": "password", "new_password": "sandi-baru-123", "new_password_confirmation": "sandi-baru-123" }))
        .await
        .assert_ok()
        .assert_json_path("success", true);

    // Login dengan sandi baru.
    app.post("/auth/login")
        .json(json!({ "email": user.email, "password": "sandi-baru-123" }))
        .await
        .assert_ok();
    Ok(())
}

#[laravel::test]
async fn sukses_akun_token_api_dicabut_lalu_ditolak(app: Application) -> laravel::Result<()> {
    let user = pengguna_uji().await?;

    // Salah kredensial: 401 dengan pesan, tidak ada baris token.
    app.post("/api/auth/token")
        .json(json!({ "email": user.email, "password": "sandi-salah-123" }))
        .await
        .assert_unauthorized()
        .assert_see("Email atau password salah");
    app.assert_database_count("api_tokens", 0).await;

    // Kredensial benar: token + user persis kontrak.
    let respons = app
        .post("/api/auth/token")
        .json(json!({ "email": user.email, "password": "password", "name": "ai-web" }))
        .await;
    respons
        .assert_ok()
        .assert_json_path("token_type", "Bearer")
        .assert_json_path("user.id", user.id)
        .assert_json_path("user.role", "student");
    let token = respons.json()["token"]
        .as_str()
        .expect("respons terbit wajib membawa token")
        .to_owned();
    assert_eq!(token.len(), 64, "token asli 64 karakter acak");

    // Di DB hanya hash: berbeda dari plaintext, hex 64 karakter.
    let baris = ApiToken::first_where(ApiToken::user_id.eq(user.id))
        .await?
        .expect("baris token harus tersimpan");
    assert_ne!(baris.token_hash, token, "DB wajib menyimpan hash, bukan token asli");
    assert_eq!(baris.token_hash.len(), 64);
    assert!(baris.expires_at.is_none(), "token terbitan tanpa umur bawaan");

    // /api/auth/me menerima bearer yang sama; last_used_at tersentuh guard.
    app.get("/api/auth/me")
        .header("authorization", format!("Bearer {token}"))
        .await
        .assert_ok()
        .assert_json_path("email", user.email.as_str());
    let sesudah = ApiToken::find(baris.id).await?.expect("baris token tetap ada");
    assert!(sesudah.last_used_at.is_some(), "last_used_at tersentuh guard");

    // Bearer sah membuka endpoint chat; tanpa bearer dan bearer palsu 401.
    app.get("/api/ai/sessions")
        .header("authorization", format!("Bearer {token}"))
        .await
        .assert_ok();
    app.get("/api/ai/sessions").await.assert_unauthorized();
    app.get("/api/ai/sessions")
        .header("authorization", "Bearer token-palsu-yang-tidak-terdaftar")
        .await
        .assert_unauthorized();

    // Cabut tanpa bearer 401; dengan bearer 200, baris hilang, token mati.
    app.delete("/api/auth/token").await.assert_unauthorized();
    app.delete("/api/auth/token")
        .header("authorization", format!("Bearer {token}"))
        .await
        .assert_ok()
        .assert_json_path("success", true);
    app.assert_database_count("api_tokens", 0).await;
    app.get("/api/ai/sessions")
        .header("authorization", format!("Bearer {token}"))
        .await
        .assert_unauthorized();

    Ok(())
}

#[laravel::test]
async fn gagal_akun_token_api_kedaluwarsa_401(app: Application) -> laravel::Result<()> {
    let user = pengguna_uji().await?;
    let respons = app
        .post("/api/auth/token")
        .json(json!({ "email": user.email, "password": "password" }))
        .await;
    let token = respons.json()["token"].as_str().expect("token ada").to_owned();

    // Kedaluwarsakan baris DB: expires_at di masa lampau.
    let lampau = laravel::time::Timestamp::from_second(1).expect("timestamp lampau sah");
    let kena = ApiToken::query()
        .filter(ApiToken::user_id.eq(user.id))
        .update()
        .expires_at(Some(lampau))
        .await?;
    assert_eq!(kena, 1, "satu baris token diperbarui");

    app.get("/api/ai/sessions")
        .header("authorization", format!("Bearer {token}"))
        .await
        .assert_unauthorized();
    Ok(())
}

#[laravel::test]
async fn gagal_akun_token_api_validasi_422(app: Application) {
    app.post("/api/auth/token")
        .json(json!({ "email": "bukan-email" }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["email", "password"]);
    app.assert_database_count("api_tokens", 0).await;
}

#[laravel::test]
async fn sukses_cookie_sesi_web_tetap_dikenali_di_guard_token(app: Application) -> laravel::Result<()> {
    let user = pengguna_uji().await?;

    // Login sesi nyata (grup web).
    let login: TestResponse = app
        .post("/auth/login")
        .json(json!({ "email": user.email, "password": "password" }))
        .await;
    login.assert_ok().assert_authenticated_as(&user);

    // Grup api di belakang guard token: tanpa bearer, cookie sesi diterima
    // lewat fallback sesi guard (bukan acting_as).
    app.get("/api/ai/sessions").with_cookies_from(&login).await.assert_ok();
    app.get("/api/auth/me")
        .with_cookies_from(&login)
        .await
        .assert_ok()
        .assert_json_path("email", user.email.as_str());

    Ok(())
}

#[laravel::test]
async fn sukses_akun_daftar_verifikasi_langsung(app: Application) -> laravel::Result<()> {
    // Register lewat HTTP: akun langsung terverifikasi (keputusan port
    // #001, tanpa challenge email).
    app.post("/auth/register")
        .json(json!({
            "name": "Cici Uji",
            "email": "cici-performa@Contoh.id",
            "password": "sandi-rahasia",
            "password_confirmation": "sandi-rahasia",
        }))
        .await
        .assert_ok();
    let user = User::first_where(User::email.eq("cici-performa@contoh.id"))
        .await?
        .expect("akun baru tersimpan");
    assert!(user.email_verified_at.is_some(), "register langsung terverifikasi");
    assert!(user.is_active);
    Ok(())
}
