//! Rute HTTP modul akun: pendaftaran, sesi, profil, dan token API bearer.
//!
//! Path mengikuti kontrak Web AI di bawah awalan `/auth` (grup web, sesi)
//! dan `/api/auth` (grup api, token — lewat `handlers::token::routes_token`).

use laravel::auth::Authenticate;
use laravel::http::middleware::Throttle;
use laravel::routing::Router;

use super::handlers::{autentikasi, pendaftaran, pengguna};

/// Rute publik + rute sesi aktif modul ini (didaftarkan di grup web).
pub fn routes(route: &mut Router) {
    route.prefix("/auth").group(|route| {
        // Publik: pendaftaran sederhana & sesi.
        route
            .post("/register", pendaftaran::daftar)
            .middleware(Throttle::per_minute(5).bucket("akun-daftar"));
        route
            .post("/login", autentikasi::masuk)
            .middleware(Throttle::per_minute(5).bucket("akun-masuk"));
        route.post("/logout", autentikasi::keluar);

        // Wajib sesi.
        route.middleware(Authenticate).group(|route| {
            route.get("/me", pengguna::saya);
            route.patch("/password", autentikasi::ganti_sandi);
        });
    });

    // Profil sendiri di bawah /users (paritas path lama Web AI).
    route.prefix("/users").middleware(Authenticate).group(|route| {
        route.get("/me", pengguna::saya);
        route.patch("/me", pengguna::ubah_saya);
    });
}
