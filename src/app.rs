use laravel::cookie::EncryptCookies;
use laravel::foundation::ApplicationBuilder;
use laravel::session::StartSession;
use laravel::{Application, inertia, model};

use crate::http::middleware::{HandleInertiaRequests, example_middleware};
use crate::modules::akun::models::User;
use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_middleware(|middleware, _| {
            // nginx lokal adalah satu-satunya proxy langsung: tanpa ini aplikasi
            // melihat 127.0.0.1 sebagai IP klien dan mengira permintaan selalu http.
            middleware.trust_proxies(["127.0.0.1"]);

            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests))
                    .append(example_middleware)
                    // Instalasi demo: data dipulihkan ke baseline setelah logout.
                    .append(crate::http::middleware::demo::setelah_keluar);
            });
            // Klien API ini adalah Web AI ber-token bearer; fallback cookie sesi
            // (login web) tetap diterima di semua rute /api — pasangan
            // web-tanpa-CSRF (EncryptCookies lalu StartSession) dipasang sama
            // seperti pola LMS agar guard mendelegasikan ke sesi framework.
            middleware.api(|api| {
                api.append(EncryptCookies::default()).append(StartSession);
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
