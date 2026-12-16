//! Feature test token API bearer: terbit dari kredensial, pakai di grup api
//! (AI), cabut, kedaluwarsa, dan fallback cookie sesi tetap jalan.
//!
//! Login sungguhan seperti `smoke_grup`: pengguna dibuat factory bersandi
//! `password`, token diterbitkan lewat HTTP nyata, bukan `acting_as`.

use app::modules::akun::models::{ApiToken, User};
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;

async fn pengguna_uji() -> laravel::Result<User> {
    create!(User::factory() { password: "password", is_active: true }).await
}

/// Terbitkan token lewat endpoint nyata dan kembalikan token aslinya.
async fn token_diterbitkan(app: &Application, user: &User) -> String {
    let respons = app
        .post("/api/auth/token")
        .json(json!({ "email": user.email, "password": "password", "name": "ai-web" }))
        .await;
    respons
        .assert_ok()
        .assert_json_path("token_type", "Bearer")
        .assert_json_path("user.id", user.id)
        .assert_json_path("user.email", user.email.as_str())
        .assert_json_path("user.role", "student");
    respons.json()["token"]
        .as_str()
        .expect("respons terbit wajib membawa token")
        .to_owned()
}

fn bearer(token: &str) -> String {
    format!("Bearer {token}")
}

#[laravel::test]
async fn sukses_akun_token_api_salah_kredensial_401_benar_terbit_dan_hash_beda_plaintext(
    app: Application,
) -> laravel::Result<()> {
    let user = pengguna_uji().await?;

    // Salah kredensial: 401 dengan pesan, tidak ada baris token.
    app.post("/api/auth/token")
        .json(json!({ "email": user.email, "password": "sandi-salah-123" }))
        .await
        .assert_unauthorized()
        .assert_see("Email atau password salah");
    app.assert_database_count("api_tokens", 0).await;

    // Kredensial benar: token + user persis kontrak.
    let token = token_diterbitkan(&app, &user).await;
    assert_eq!(token.len(), 64, "token asli 64 karakter acak");

    // Di DB hanya hash: berbeda dari plaintext, hex 64 karakter.
    let baris = ApiToken::first_where(ApiToken::user_id.eq(user.id))
        .await?
        .expect("baris token harus tersimpan");
    assert_ne!(baris.token_hash, token, "DB wajib menyimpan hash, bukan token asli");
    assert_eq!(baris.token_hash.len(), 64);
    assert!(
        baris.token_hash.chars().all(|c| c.is_ascii_hexdigit()),
        "token_hash harus hex: {}",
        baris.token_hash
    );
    assert_eq!(baris.name, "ai-web");
    assert!(baris.expires_at.is_none(), "token terbitan tanpa umur bawaan");

    // /api/auth/me menerima bearer yang sama.
    app.get("/api/auth/me")
        .header("authorization", bearer(&token))
        .await
        .assert_ok()
        .assert_json_path("email", user.email.as_str());

    // Sentuhan last_used_at: pemakaian pertama mengisinya.
    let sesudah = ApiToken::find(baris.id).await?.expect("baris token tetap ada");
    assert!(sesudah.last_used_at.is_some(), "last_used_at tersentuh guard");

    Ok(())
}

#[laravel::test]
async fn sukses_akun_token_api_bearer_akses_api_ai(app: Application) -> laravel::Result<()> {
    let user = pengguna_uji().await?;
    let token = token_diterbitkan(&app, &user).await;

    // Bearer sah: endpoint terautentikasi AI di grup api terbuka.
    app.get("/api/ai/sessions")
        .header("authorization", bearer(&token))
        .await
        .assert_ok();

    // Tanpa bearer (dan tanpa cookie): 401.
    app.get("/api/ai/sessions").await.assert_unauthorized();

    // Bearer palsu: 401, tidak jatuh ke sesi.
    app.get("/api/ai/sessions")
        .header("authorization", bearer("token-palsu-yang-tidak-terdaftar"))
        .await
        .assert_unauthorized();

    Ok(())
}

#[laravel::test]
async fn sukses_akun_token_api_dicabut_lalu_ditolak(app: Application) -> laravel::Result<()> {
    let user = pengguna_uji().await?;
    let token = token_diterbitkan(&app, &user).await;

    app.get("/api/ai/sessions")
        .header("authorization", bearer(&token))
        .await
        .assert_ok();

    // Cabut tanpa bearer wajib ditolak: bearer tidak wajib di header = 401.
    app.delete("/api/auth/token").await.assert_unauthorized();
    app.get("/api/ai/sessions")
        .header("authorization", bearer(&token))
        .await
        .assert_ok();

    // Cabut dengan bearer yang disajikan: 200, baris hilang, token mati.
    app.delete("/api/auth/token")
        .header("authorization", bearer(&token))
        .await
        .assert_ok()
        .assert_json_path("success", true);
    app.assert_database_count("api_tokens", 0).await;
    app.get("/api/ai/sessions")
        .header("authorization", bearer(&token))
        .await
        .assert_unauthorized();

    Ok(())
}

#[laravel::test]
async fn gagal_akun_token_api_kedaluwarsa_401(app: Application) -> laravel::Result<()> {
    let user = pengguna_uji().await?;
    let token = token_diterbitkan(&app, &user).await;

    // Kedaluwarsakan baris DB: expires_at di masa lampau.
    let lampau = Timestamp::from_second(1).expect("timestamp lampau sah");
    let kena = ApiToken::query()
        .filter(ApiToken::user_id.eq(user.id))
        .update()
        .expires_at(Some(lampau))
        .await?;
    assert_eq!(kena, 1, "satu baris token diperbarui");

    app.get("/api/ai/sessions")
        .header("authorization", bearer(&token))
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

    // Login sesi nyata (grup web) seperti smoke_grup.
    let login: TestResponse = app
        .post("/auth/login")
        .json(json!({ "email": user.email, "password": "password" }))
        .await;
    login.assert_ok().assert_authenticated_as(&user);

    // Grup web: /auth/me tetap sesi.
    app.get("/auth/me")
        .with_cookies_from(&login)
        .await
        .assert_ok()
        .assert_json_path("email", user.email.as_str());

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
async fn alur_akun_token_api_terbit_pakai_cabut(app: Application) -> laravel::Result<()> {
    let user = pengguna_uji().await?;

    // Alur penuh token bearer: terbit dari kredensial → pakai di grup api
    // (AI) → cabut → token mati.
    let token = token_diterbitkan(&app, &user).await;
    app.get("/api/ai/sessions")
        .header("authorization", bearer(&token))
        .await
        .assert_ok();
    app.delete("/api/auth/token")
        .header("authorization", bearer(&token))
        .await
        .assert_ok()
        .assert_json_path("success", true);
    app.get("/api/ai/sessions")
        .header("authorization", bearer(&token))
        .await
        .assert_unauthorized();
    app.assert_database_count("api_tokens", 0).await;
    Ok(())
}

#[laravel::test]
async fn peringatan_akun_token_api_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    let user = pengguna_uji().await?;

    // Terbitan normal tanpa peringatan: token tanpa umur bawaan, DB hanya
    // menyimpan hash (bukan plaintext), last_used_at belum tersentuh.
    let token = token_diterbitkan(&app, &user).await;
    let baris = ApiToken::first_where(ApiToken::user_id.eq(user.id))
        .await?
        .expect("baris token tersimpan");
    assert!(baris.expires_at.is_none(), "tanpa kedaluwarsa bawaan");
    assert_ne!(baris.token_hash, token, "DB menyimpan hash");
    assert!(baris.last_used_at.is_none(), "belum dipakai berarti belum disentuh");
    Ok(())
}
