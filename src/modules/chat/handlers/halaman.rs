//! Handler halaman web (Inertia) modul chat: beranda marketing publik,
//! dasbor, konsol chat, pemakaian, dan tagihan (paket, checkout page-handler,
//! riwayat order).
//!
//! Struktur: `/` = halaman marketing publik (semua orang, tanpa kartu
//! billing); semua halaman aplikasi di area `/platform`. Handler tipis:
//! memanggil actions modul ini; POST checkout mengikuti pola docs inertia —
//! Snap nyata → `inertia::location` (pindah domain Midtrans), mode mock →
//! kembali ke /platform/tagihan dengan flash order dev-settle.

use laravel::auth::Authenticate;
use laravel::http::middleware::Throttle;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::routing::Router;
use laravel::validation::ValidRequest;

use super::super::actions;
use super::hasil;
use super::tagihan::{CheckoutMasuk, DevSettleMasuk};
use crate::kernel::hasil::HasilProses;
use crate::modules::akun::models::User;

/// GET / — beranda marketing publik (gaya openai.com): hero produk, fitur,
/// cara kerja, teaser harga, CTA daftar/masuk. Tanpa kartu billing/dasbor.
pub async fn beranda_marketing() -> Page {
    inertia::render("Marketing/Home", props! {})
}

/// GET /platform — dasbor platform (wajib sesi; tamu dialihkan ke halaman
/// login oleh middleware Authenticate). Ditandai `page(home)`: tujuan
/// RedirectIfAuthenticated bagi pengguna masuk yang membuka halaman auth.
#[laravel::auth::page(home)]
pub async fn dasbor_platform(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    match hasil(actions::usage_pengguna(user.id).await) {
        Ok(usage) => Ok(inertia::render("Platform/Dashboard", props! { usage })),
        // Shared props tetap jalan tanpa data billing: dasbor tampil kosong.
        Err(_) => Ok(inertia::render("Platform/Dashboard", props! {})),
    }
}

/// Kueri halaman /chat: tool awal (query `tool`) dan sesi awal (query `sesi`).
#[laravel::query]
pub struct HalamanChat {
    pub sesi: Option<String>,
    pub tool: Option<String>,
}

/// GET /platform/chat — konsol chat (publik): tamu = mode guest, masuk =
/// workspace penuh. Data workspace diambil klien lewat API JSON existing
/// (sesi cookie).
pub async fn halaman_chat(Query(query): Query<HalamanChat>) -> Page {
    inertia::render(
        "Platform/Chat/Index",
        props! {
            tool => query.tool,
            sesi => query.sesi,
        },
    )
}

/// GET /platform/pemakaian — tabel pemakaian harian + ringkasan token/biaya
/// (wajib sesi).
pub async fn halaman_pemakaian(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    Ok(inertia::render(
        "Platform/Pemakaian/Index",
        props! {
            usage => hasil(actions::usage_pengguna(user.id).await)?,
        },
    ))
}

/// GET /platform/tagihan — langganan aktif + paket + riwayat order (wajib sesi).
pub async fn halaman_tagihan(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let produk = hasil(actions::daftar_produk().await)?;
    let usage = hasil(actions::usage_pengguna(user.id).await)?;
    Ok(inertia::render(
        "Platform/Tagihan/Index",
        props! {
            products => produk,
            usage,
            orders => inertia::defer(async move || {
                match actions::orders_me(user.id).await {
                    HasilProses::Sukses(rows) | HasilProses::DenganPeringatan { nilai: rows, .. } => rows,
                    HasilProses::Gagal(_) => serde_json::json!({ "items": [] }),
                }
            }),
        },
    ))
}

/// POST /platform/tagihan/checkout — buat order AI: Snap nyata → pindah ke URL
/// Snap; mock → kembali ke /platform/tagihan dengan flash order (dev-settle
/// tersedia).
pub async fn checkout_web(
    Authenticated(user): Authenticated<User>,
    form: ValidRequest<CheckoutMasuk>,
) -> laravel::Result<Response> {
    let checkout = hasil(
        actions::checkout(
            user.id,
            actions::CheckoutMasuk {
                product_id: form.product_id.clone(),
                amount: form.amount,
            },
        )
        .await,
    )?;
    if checkout.mock {
        // Mock/dev: gateway belum diatur — flash order (dibaca middleware share
        // seperti flash success/error) supaya dev-settle bisa dipanggil dari
        // halaman yang sama, lalu kembali ke halaman tagihan.
        Ok(Response::new(Redirect::to("/platform/tagihan").with(
            "checkout",
            serde_json::json!({
                "orderId": checkout.order_id,
                "label": checkout.product.label,
                "grossAmount": checkout.gross_amount,
            }),
        )))
    } else {
        // Snap nyata: pindahkan browser ke halaman Snap (domain Midtrans) —
        // respons Inertia Location membuat klien pindah jendela penuh.
        let lokasi = inertia::location(url_snap(&checkout))?;
        Ok(Response::new(lokasi))
    }
}

/// URL halaman Snap: redirect_url gateway bila ada, kalau tidak halaman
/// sandbox bawaan dari token Snap.
fn url_snap(checkout: &actions::CheckoutDto) -> String {
    if let Some(url) = &checkout.redirect_url
        && !url.is_empty()
    {
        return url.clone();
    }
    format!(
        "https://app.sandbox.midtrans.com/snap/v4/token/{}",
        checkout.token.clone().unwrap_or_default()
    )
}

/// POST /platform/tagihan/settle — selesaikan order manual (mode mock/dev),
/// lalu pemenuhan langganan/topup jalan idempoten di actions.
pub async fn settle_web(
    Authenticated(user): Authenticated<User>,
    form: ValidRequest<DevSettleMasuk>,
) -> laravel::Result<Redirect> {
    let hasil = hasil(actions::dev_settle(user.id, &form.order_id).await)?;
    Ok(Redirect::to("/platform/tagihan").with(
        "success",
        format!("Order {} telah diselesaikan ({}).", hasil.order_id, hasil.status),
    ))
}

/// Rute halaman web modul chat (didaftarkan di `routes/web.rs`). Beranda
/// marketing di `/`; seluruh halaman aplikasi di area `/platform`; path lama
/// → 301 permanen agar tautan lama tidak mati.
pub fn routes_halaman(route: &mut Router) {
    // Marketing publik di / (semua orang, tanpa kartu saldo/dasbor).
    route.get("/", beranda_marketing);

    // Redirect permanen path lama → letak baru.
    route.permanent_redirect("/platform/chat", "/chat");
    route.permanent_redirect("/pemakaian", "/platform/pemakaian");
    route.permanent_redirect("/tagihan", "/platform/tagihan");

    // Konsol chat di /chat (publik: tamu = guest, masuk = workspace penuh);
    // sisanya wajib sesi.
    route.get("/chat", halaman_chat);
    route.middleware(Authenticate).group(|route| {
        route.get("/platform", dasbor_platform);
        route.get("/platform/pemakaian", halaman_pemakaian);
        route.get("/platform/tagihan", halaman_tagihan);
        route
            .post("/platform/tagihan/checkout", checkout_web)
            .middleware(Throttle::per_minute(10).bucket("chat-checkout-web"));
        route.post("/platform/tagihan/settle", settle_web);
    });
}
