//! Feature test halaman web modul akun: login/register/logout sesi (Inertia)
//! di area /platform, dasbor, dan pengaturan (profil + ganti sandi) lewat
//! page-handler web.

use app::modules::akun::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

async fn pengguna() -> laravel::Result<User> {
    create!(User::factory() { password: "password", is_active: true }).await
}

#[laravel::test]
async fn sukses_halaman_login_dan_register_render(app: Application) -> laravel::Result<()> {
    app.get("/platform/login")
        .await
        .assert_inertia()
        .component("Platform/Auth/Login");
    app.get("/platform/register")
        .await
        .assert_inertia()
        .component("Platform/Auth/Register");
    Ok(())
}

#[laravel::test]
async fn alur_register_web_lalu_masuk_dan_dasbor(app: Application) -> laravel::Result<()> {
    // Register web: akun langsung aktif + masuk sesi + ke dasbor.
    let daftar = app
        .post("/platform/register")
        .form([
            ("name", "Budi Web"),
            ("email", "budi-web@contoh.id"),
            ("password", "sandi-rahasia"),
            ("password_confirmation", "sandi-rahasia"),
        ])
        .await;
    daftar.assert_redirect_to("/platform");
    let user = User::first_where(User::email.eq("budi-web@contoh.id"))
        .await?
        .expect("akun baru tersimpan");
    assert!(user.email_verified_at.is_some(), "register langsung terverifikasi");

    // Dasbor platform (wajib sesi) terbuka dengan cookie pendaftaran —
    // auth.user ada pada shared props.
    let dasbor = app.get("/platform").with_cookies_from(&daftar).await;
    dasbor.assert_inertia().component("Platform/Dashboard").has("auth.user");
    dasbor.assert_inertia().scope("auth.user", |user| {
        user.equals("email", "budi-web@contoh.id").has("saldoMicro").etc()
    });

    // Halaman wajib sesi terbuka dengan cookie pendaftaran.
    app.get("/platform/pengaturan")
        .with_cookies_from(&daftar)
        .await
        .assert_inertia()
        .component("Platform/Pengaturan/Index")
        .scope("profil", |profil| profil.equals("email", "budi-web@contoh.id").etc());

    // Tamu tanpa sesi ditolak ke halaman login platform.
    app.get("/platform/pengaturan")
        .await
        .assert_redirect_to("/platform/login");
    Ok(())
}

#[laravel::test]
async fn alur_login_web_salah_lalu_benar_dan_keluar(app: Application) -> laravel::Result<()> {
    let user = pengguna().await?;

    // Salah kredensial: kembali ke form dengan error pada email.
    app.post("/platform/login")
        .from("/platform/login")
        .form([("email", user.email.as_str()), ("password", "sandi-salah")])
        .await
        .assert_redirect_back_with_errors(&["email"]);

    // Benar: masuk sesi, redirect intended/dasbor.
    let masuk = app
        .post("/platform/login")
        .form([
            ("email", user.email.as_str()),
            ("password", "password"),
            ("remember", "1"),
        ])
        .await;
    masuk.assert_redirect().assert_authenticated_as(&user);

    // Keluar: sesi cabut, tamu kembali.
    let keluar = app.post("/platform/logout").with_cookies_from(&masuk).await;
    keluar.assert_redirect();
    app.post("/platform/logout")
        .with_cookies_from(&masuk)
        .await
        .assert_guest();
    Ok(())
}

#[laravel::test]
async fn gagal_register_web_validasi(app: Application) -> laravel::Result<()> {
    app.post("/platform/register")
        .from("/platform/register")
        .form([("name", "B"), ("email", "bukan-email"), ("password", "pendek")])
        .await
        .assert_redirect_back_with_errors(&["name", "email", "password"]);
    Ok(())
}

#[laravel::test]
async fn peringatan_register_web_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    // Register web normal tidak membuat akun nonaktif dan langsung masuk.
    let daftar = app
        .post("/platform/register")
        .form([
            ("name", "Cici Web"),
            ("email", "cici-web@contoh.id"),
            ("password", "sandi-rahasia"),
            ("password_confirmation", "sandi-rahasia"),
        ])
        .await;
    daftar.assert_redirect_to("/platform");
    app.assert_database_has("users", json!({ "email": "cici-web@contoh.id", "is_active": true }))
        .await;
    Ok(())
}

#[laravel::test]
async fn peringatan_login_halaman_login_mengalihkan_pengguna_masuk(app: Application) -> laravel::Result<()> {
    let user = pengguna().await?;
    let masuk = app
        .post("/platform/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;
    masuk.assert_redirect();

    // RedirectIfAuthenticated: pengguna masuk tidak perlu halaman login lagi.
    app.get("/platform/register")
        .with_cookies_from(&masuk)
        .await
        .assert_redirect();
    Ok(())
}

#[laravel::test]
async fn sukses_pengaturan_ganti_sandi_web(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password", is_active: true, password_set: true }).await?;
    let masuk = app
        .post("/platform/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;
    masuk.assert_redirect();

    // Sandi lama salah: error pada current_password.
    app.post("/platform/pengaturan/sandi")
        .from("/platform/pengaturan")
        .with_cookies_from(&masuk)
        .form([
            ("current_password", "sandi-salah"),
            ("new_password", "sandi-baru-123"),
            ("new_password_confirmation", "sandi-baru-123"),
        ])
        .await
        .assert_redirect_back_with_errors(&["current_password"]);

    // Benar: redirect + flash sukses; sandi baru dipakai masuk.
    let ganti = app
        .post("/platform/pengaturan/sandi")
        .with_cookies_from(&masuk)
        .form([
            ("current_password", "password"),
            ("new_password", "sandi-baru-123"),
            ("new_password_confirmation", "sandi-baru-123"),
        ])
        .await;
    ganti.assert_redirect_to("/platform/pengaturan");
    app.post("/platform/login")
        .form([("email", user.email.as_str()), ("password", "sandi-baru-123")])
        .await
        .assert_redirect();
    Ok(())
}

#[laravel::test]
async fn sukses_pengaturan_ubah_profil_web(app: Application) -> laravel::Result<()> {
    let user = pengguna().await?;
    let masuk = app
        .post("/platform/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;
    masuk.assert_redirect();

    let ubah = app
        .post("/platform/pengaturan/profil")
        .with_cookies_from(&masuk)
        .form([("name", "Nama Baru Web"), ("bio", "Bio dari web")])
        .await;
    ubah.assert_redirect_to("/platform/pengaturan");
    app.assert_database_has("users", json!({ "id": user.id, "name": "Nama Baru Web" }))
        .await;
    Ok(())
}

#[laravel::test]
async fn sukses_pengaturan_ubah_profil_web_avatar_kosong(app: Application) -> laravel::Result<()> {
    let user = pengguna().await?;
    let masuk = app
        .post("/platform/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;
    masuk.assert_redirect();

    let ubah = app
        .post("/platform/pengaturan/profil")
        .with_cookies_from(&masuk)
        .form([("name", "Tanpa Avatar"), ("bio", ""), ("avatar_url", "")])
        .await;
    ubah.assert_redirect_to("/platform/pengaturan");
    app.assert_database_has(
        "users",
        json!({ "id": user.id, "name": "Tanpa Avatar", "bio": "", "avatar_url": "" }),
    )
    .await;
    Ok(())
}
