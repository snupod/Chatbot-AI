use laravel::prelude::*;

pub fn routes(route: &mut Router) {
    // Rute JSON/API sesi akun (`/auth/*`, `/users/me`) — di grup web agar
    // login sesi halaman web dan API lama berbagi guard yang sama.
    crate::modules::akun::routes(route);

    // Halaman Inertia tiap modul, tepat satu kali, sebelum fallback.
    crate::modules::akun::handlers::halaman::routes_halaman(route);
    crate::modules::chat::handlers::halaman::routes_halaman(route);

    route.fallback(async || laravel::abort(404));
}
