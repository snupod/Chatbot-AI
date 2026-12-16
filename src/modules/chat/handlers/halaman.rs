//! Handler halaman web (Inertia) modul chat: dasbor, konsol chat, pemakaian,
//! dan tagihan (paket, checkout page-handler, riwayat order).
//!
//! Handler tipis: memanggil actions modul ini; POST checkout mengikuti pola
//! docs inertia — Snap nyata → `inertia::location` (pindah domain Midtrans),
//! mode mock → kembali ke /tagihan dengan flash order dev-settle.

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

/// Halaman dasbor `/` (publik): pengguna masuk melihat kartu billing;
/// tamu melihat kartu ajakan masuk (chat tamu tetap tersedia di /chat).
pub async fn dasbor(request: Request) -> laravel::Result<Page> {
    let user: Option<User> = request.user().await?;
    let Some(user) = user else {
        return Ok(inertia::render("Dashboard", props! {}));
    };
    match hasil(actions::usage_pengguna(user.id).await) {
        Ok(usage) => Ok(inertia::render("Dashboard", props! { usage })),
        // Shared props tetap jalan tanpa data billing: dasbor tampil kosong.
        Err(_) => Ok(inertia::render("Dashboard", props! {})),
    }
}

/// Kueri halaman /chat: tool awal (query `tool`) dan sesi awal (query `sesi`).
#[laravel::query]
pub struct HalamanChat {
    pub sesi: Option<String>,
    pub tool: Option<String>,
}

/// GET /chat — konsol chat (publik): tamu = mode guest, masuk = workspace
/// penuh. Data workspace diambil klien lewat API JSON existing (sesi cookie).
pub async fn halaman_chat(Query(query): Query<HalamanChat>) -> Page {
    inertia::render(
        "Chat/Index",
        props! {
            tool => query.tool,
            sesi => query.sesi,
        },
    )
}

/// GET /pemakaian — tabel pemakaian harian + ringkasan token/biaya (wajib sesi).
pub async fn halaman_pemakaian(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    Ok(inertia::render(
        "Pemakaian/Index",
        props! {
            usage => hasil(actions::usage_pengguna(user.id).await)?,
        },
    ))
}

/// GET /tagihan — langganan aktif + paket + riwayat order (wajib sesi).
pub async fn halaman_tagihan(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let produk = hasil(actions::daftar_produk().await)?;
    let usage = hasil(actions::usage_pengguna(user.id).await)?;
    Ok(inertia::render(
        "Tagihan/Index",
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

/// POST /tagihan/checkout — buat order AI: Snap nyata → pindah ke URL Snap;
/// mock → kembali ke /tagihan dengan flash order (dev-settle tersedia).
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
        Ok(Response::new(Redirect::to("/tagihan").with(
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

/// POST /tagihan/settle — selesaikan order manual (mode mock/dev), lalu
/// pemenuhan langganan/topup jalan idempoten di actions.
pub async fn settle_web(
    Authenticated(user): Authenticated<User>,
    form: ValidRequest<DevSettleMasuk>,
) -> laravel::Result<Redirect> {
    let hasil = hasil(actions::dev_settle(user.id, &form.order_id).await)?;
    Ok(Redirect::to("/tagihan").with(
        "success",
        format!("Order {} telah diselesaikan ({}).", hasil.order_id, hasil.status),
    ))
}

/// Rute halaman web modul chat (didaftarkan di `routes/web.rs`).
pub fn routes_halaman(route: &mut Router) {
    route.get("/", dasbor);

    route.get("/chat", halaman_chat);

    route.middleware(Authenticate).group(|route| {
        route.get("/pemakaian", halaman_pemakaian);
        route.get("/tagihan", halaman_tagihan);
        route
            .post("/tagihan/checkout", checkout_web)
            .middleware(Throttle::per_minute(10).bucket("chat-checkout-web"));
        route.post("/tagihan/settle", settle_web);
    });
}
