//! Handler halaman web (Inertia) modul akun: login/register/logout sesi dan
//! pengaturan (profil + ganti sandi).
//!
//! Handler tipis di atas actions & input structs existing; pola form mengikuti
//! docs inertia: sukses → redirect + flash sesi `success`, gagal field →
//! `invalid!` (redirect back + errors), lainnya kembali dengan flash `error`.

use laravel::auth::Auth;
use laravel::http::middleware::Throttle;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::routing::Router;
use laravel::validation::{ValidRequest, invalid};

use super::super::actions::{self, UbahProfil};
use super::super::domain;
use super::super::models::User;
use super::autentikasi::{GantiSandi, Masuk};
use super::pendaftaran::Daftar;
use super::pengguna::UbahSaya;

/// Kunci sesi intended framework (`laravel-rust-http` auth::INTENDED, 0.3.0 —
/// const tidak pub, sama seperti pola LMS). `Redirect::intended` hanya bisa
/// memakai fallback handler terdaftar; fallback `/platform` di sini adalah
/// halaman dasbor modul chat, jadi intended dibaca manual lalu hanya path-nya
/// yang dipakai (aman origin).
const KUNCI_INTENDED: &str = "url.intended";

/// Ambil path dari URL intended (absolut same-origin atau path), tolak sisanya.
fn jalur_aman(url: &str) -> Option<String> {
    let path = if let Some(pos) = url.find("://") {
        let rest = &url[pos + 3..];
        rest.find('/').map(|i| &rest[i..])?
    } else {
        url
    };
    if path.starts_with('/') && !path.starts_with("//") {
        Some(path.to_owned())
    } else {
        None
    }
}

/// Halaman tujuan setelah masuk/daftar: intended aman (disimpan middleware
/// Authenticate) atau dasbor platform `/platform`.
fn tujuan_masuk(request: &Request) -> Redirect {
    if let Ok(session) = request.session()
        && let Some(url) = session.pull::<String>(KUNCI_INTENDED)
        && let Some(path) = jalur_aman(&url)
    {
        return Redirect::to(path);
    }
    Redirect::to("/platform")
}

// ---------------------------------------------------------------------------
// Login
// ---------------------------------------------------------------------------

/// GET /platform/login — halaman masuk (kartu tengah minimal di atas latar
/// platform; layout AuthLayout diatur per halaman di React). Ditandai
/// `page(login)`: tujuan middleware Authenticate mengalihkan tamu.
#[laravel::auth::page(login)]
pub async fn tampil_login() -> Page {
    inertia::render("Platform/Auth/Login", props! {})
}

/// POST /login — periksa kredensial lewat guard; akun nonaktif ditolak sesudah
/// sandi benar (urutan lama). Sukses: intended atau dasbor.
pub async fn masuk_web(auth: Auth<User>, form: ValidRequest<Masuk>) -> laravel::Result<Redirect> {
    let (form, request) = form.into_parts();
    let Some(user) = auth.validate(&form.email, &form.password).await? else {
        invalid!(email => "Email atau password salah");
    };
    match domain::akun::keputusan_masuk(true, user.is_active) {
        domain::akun::KeputusanMasuk::Boleh => {}
        domain::akun::KeputusanMasuk::AkunNonaktif => {
            invalid!(email => "Akun dinonaktifkan");
        }
        domain::akun::KeputusanMasuk::KredensialSalah => {
            invalid!(email => "Email atau password salah");
        }
    }
    auth.login(&user).remember(form.remember).await?;
    Ok(tujuan_masuk(&request).with("success", "Berhasil masuk. Selamat datang kembali!"))
}

// ---------------------------------------------------------------------------
// Register
// ---------------------------------------------------------------------------

/// GET /platform/register — formulir nama/email/sandi (register langsung
/// aktif, keputusan port: tanpa verifikasi email).
pub async fn tampil_register() -> Page {
    inertia::render("Platform/Auth/Register", props! {})
}

/// POST /register — buat akun (langsung terverifikasi) lalu masuk sesi.
/// Bentuk salah/duplikat ditegakkan validator input struct `Daftar` existing;
/// galat di luar validator kembali ke form dengan error pada field name.
pub async fn daftar_web(auth: Auth<User>, form: ValidRequest<Daftar>) -> laravel::Result<Redirect> {
    let (form, request) = form.into_parts();
    match actions::daftar(&form.name, &form.email, &form.password).await {
        Ok(_pengguna) => {}
        Err(galat) => invalid!(name => galat.to_string()),
    }
    // Daftar mengembalikan DTO aman; login memerlukan model User.
    let email = domain::akun::normalisasi_email(&form.email);
    let user = User::first_where(User::email.eq(email))
        .await?
        .expect("akun baru wajib tersimpan");
    auth.login(&user).await?;
    Ok(tujuan_masuk(&request).with("success", "Pendaftaran berhasil. Selamat datang di platform!"))
}

// ---------------------------------------------------------------------------
// Logout
// ---------------------------------------------------------------------------

/// POST /platform/logout — cabut sesi, kosongkan riwayat Inertia, kembali ke
/// /platform/login.
pub async fn keluar_web(auth: Auth<User>) -> laravel::Result<Redirect> {
    auth.logout().await?;
    inertia::clear_history()?;
    Ok(Redirect::to("/platform/login").with("success", "Anda telah keluar."))
}

// ---------------------------------------------------------------------------
// Pengaturan: profil & ganti sandi
// ---------------------------------------------------------------------------

/// GET /platform/pengaturan — halaman profil & ganti sandi (wajib sesi).
pub async fn tampil_pengaturan(Authenticated(user): Authenticated<User>) -> Page {
    inertia::render(
        "Platform/Pengaturan/Index",
        props! {
            profil => actions::aman(&user),
        },
    )
}

/// POST /platform/pengaturan/profil — ubah profil sendiri (field hadir = diubah).
pub async fn ubah_profil_web(
    Authenticated(user): Authenticated<User>,
    form: ValidRequest<UbahSaya>,
) -> laravel::Result<Redirect> {
    let (form, _request) = form.into_parts();
    let ubah = UbahProfil {
        name: form.name.present().cloned(),
        bio: form.bio.present().map(|v| v.clone().unwrap_or_default()),
        avatar_url: form.avatar_url.present().map(|v| v.clone().unwrap_or_default()),
    };
    match actions::ubah_profil(user.id, ubah).await {
        Ok(_pengguna) => Ok(Redirect::to("/platform/pengaturan").with("success", "Profil diperbarui.")),
        Err(galat) => invalid!(name => galat.to_string()),
    }
}

/// POST /pengaturan/sandi — ganti sandi sendiri: periksa sandi lama bila akun
/// bersandi sendiri, perbarui lewat framework (sesi tetap sah).
pub async fn ganti_sandi_web(auth: Auth<User>, form: ValidRequest<GantiSandi>) -> laravel::Result<Redirect> {
    let (form, _request) = form.into_parts();
    let Some(user) = auth.user().await? else {
        invalid!(current_password => "Sesi tidak valid");
    };
    if let Err(galat) = actions::periksa_ganti_sandi(&user, form.current_password.as_ref()).await {
        invalid!(current_password => galat.to_string());
    }
    auth.update_password(&form.new_password).await?;
    actions::tandai_sandi_diatur(user.id).await?;
    Ok(Redirect::to("/platform/pengaturan").with("success", "Kata sandi diperbarui."))
}

/// Rute halaman web modul akun (didaftarkan di `routes/web.rs`). Area platform
/// di bawah prefix `/platform`; path lama → 301 ke path baru.
pub fn routes_halaman(route: &mut Router) {
    route.get("/platform/login", tampil_login);
    route
        .post("/platform/login", masuk_web)
        .middleware(Throttle::per_minute(5).bucket("akun-masuk-web"));
    route
        .get("/platform/register", tampil_register)
        .middleware(laravel::auth::RedirectIfAuthenticated);
    route
        .post("/platform/register", daftar_web)
        .middleware(Throttle::per_minute(5).bucket("akun-daftar-web"));
    route.post("/platform/logout", keluar_web);

    route.middleware(laravel::auth::Authenticate).group(|route| {
        route.get("/platform/pengaturan", tampil_pengaturan);
        route.post("/platform/pengaturan/profil", ubah_profil_web);
        route.post("/platform/pengaturan/sandi", ganti_sandi_web);
    });

    // Path lama: tautan lama tidak mati (301 permanen).
    route.permanent_redirect("/login", "/platform/login");
    route.permanent_redirect("/register", "/platform/register");
    route.permanent_redirect("/pengaturan", "/platform/pengaturan");
}
