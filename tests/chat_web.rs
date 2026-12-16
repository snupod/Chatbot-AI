//! Feature test halaman web modul chat: beranda marketing publik, dasbor
//! platform, konsol chat publik, pemakaian, tagihan (checkout mock + settle),
//! dan smoke streaming SSE lewat sesi web (guard token fallback cookie).

use app::modules::akun::models::{Role, User};
use app::modules::chat::models::{AiMessage, Order, PeranPesan};
use laravel::http::client;
use laravel::model::create;
use laravel::testing::prelude::*;

const URL_AI_UJI: &str = "https://ai-documents.uji.invalid/v1/chat";

/// Aplikasi test dengan relay AI terkonfigurasi ke layanan palsu.
fn aplikasi_ai_terkonfigurasi() -> Application {
    app::testing::configure()
        .with_envs([
            ("AI_DOCUMENTS_BASE_URL", URL_AI_UJI),
            ("AI_DOCUMENTS_API_KEY", "kunci-uji"),
            ("AI_MEDICAL_BASE_URL", URL_AI_UJI),
            ("AI_MEDICAL_API_KEY", "kunci-uji"),
        ])
        .create()
}

fn balasan_layanan_uji() -> serde_json::Value {
    json!({
        "choices": [{ "message": { "content": "Balasan layanan uji" } }],
        "usage": { "prompt_tokens": 11, "completion_tokens": 7 }
    })
}

async fn pengguna(role: Role) -> laravel::Result<User> {
    create!(User::factory() { password: "password", is_active: true, role }).await
}

/// Masuk sesi web; balikkan tanggapan login (cookie sesi).
async fn masuk(app: &Application, user: &User) -> laravel::Result<laravel::testing::TestResponse> {
    let masuk: laravel::testing::TestResponse = app
        .post("/platform/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;
    masuk.assert_redirect();
    Ok(masuk)
}

/// Uraikan badan SSE jadi daftar `(event, data)` berurutan.
fn urai_sse(badan: &str) -> Vec<(String, String)> {
    badan
        .split("\n\n")
        .filter_map(|blok| {
            let mut nama = String::new();
            let mut data = Vec::new();
            for baris in blok.lines() {
                if let Some(n) = baris.strip_prefix("event: ") {
                    nama = n.to_owned();
                } else if let Some(d) = baris.strip_prefix("data: ") {
                    data.push(d.to_owned());
                }
            }
            if data.is_empty() {
                None
            } else {
                Some((
                    if nama.is_empty() { "update".to_owned() } else { nama },
                    data.join("\n"),
                ))
            }
        })
        .collect()
}

#[laravel::test]
async fn sukses_beranda_marketing_render_tamu_dan_pengguna(app: Application) -> laravel::Result<()> {
    // Tamu: beranda marketing publik di / — tanpa kartu billing/dasbor.
    app.get("/").await.assert_inertia().component("Marketing/Home");

    // Pengguna masuk: marketing sama (tanpa prop usage); dasbor kini di
    // /platform, bukan di /.
    let siswa = pengguna(Role::Student).await?;
    let masuk = masuk(&app, &siswa).await?;
    app.get("/")
        .with_cookies_from(&masuk)
        .await
        .assert_inertia()
        .component("Marketing/Home")
        .missing("usage");

    // Tamu yang membuka dasbor platform dialihkan ke halaman login platform.
    app.get("/platform").await.assert_redirect_to("/platform/login");
    Ok(())
}

#[laravel::test]
async fn sukses_chat_halaman_publik_guest_dengan_prop_tool(app: Application) -> laravel::Result<()> {
    // Publik: tamu tanpa sesi tetap melihat konsol (mode guest).
    app.get("/platform/chat")
        .await
        .assert_inertia()
        .component("Platform/Chat/Index");
    // Prop tool dari query; auth.user kosong untuk tamu.
    let dengan_tool = app.get("/platform/chat?tool=medical").await;
    dengan_tool
        .assert_inertia()
        .component("Platform/Chat/Index")
        .equals("tool", "medical");
    dengan_tool
        .assert_inertia()
        .equals("auth.user", serde_json::Value::Null);
    Ok(())
}

#[laravel::test]
async fn alur_chat_halaman_workspace_pengguna_masuk(app: Application) -> laravel::Result<()> {
    let siswa = pengguna(Role::Student).await?;
    let masuk = masuk(&app, &siswa).await?;

    // ?sesi= dibawa ke props agar klien membuka sesi itu.
    let halaman = app
        .get("/platform/chat?tool=documents&sesi=12")
        .with_cookies_from(&masuk)
        .await;
    halaman
        .assert_inertia()
        .component("Platform/Chat/Index")
        .equals("tool", "documents")
        .equals("sesi", "12")
        .scope("auth.user", |user| user.equals("email", siswa.email.as_str()).etc());
    Ok(())
}

#[laravel::test]
async fn sukses_dasbor_authed_dengan_usage(app: Application) -> laravel::Result<()> {
    let siswa = pengguna(Role::Student).await?;
    let masuk = masuk(&app, &siswa).await?;

    let dasbor = app.get("/platform").with_cookies_from(&masuk).await;
    dasbor
        .assert_inertia()
        .component("Platform/Dashboard")
        .has("usage")
        .has("auth.user.saldoMicro");
    dasbor
        .assert_inertia()
        .scope("usage", |usage| usage.equals("plan", "free").has("free.limit").etc());
    Ok(())
}

#[laravel::test]
async fn sukses_pemakaian_halaman_authed(app: Application) -> laravel::Result<()> {
    let siswa = pengguna(Role::Student).await?;
    let masuk = masuk(&app, &siswa).await?;

    let halaman = app.get("/platform/pemakaian").with_cookies_from(&masuk).await;
    halaman
        .assert_inertia()
        .component("Platform/Pemakaian/Index")
        .scope("usage", |usage| {
            usage
                .equals("tokenBreakdownToday.totalTokens", 0)
                .has("costUsedToday")
                .etc()
        });
    Ok(())
}

#[laravel::test]
async fn alur_tagihan_checkout_mock_dan_settle(app: Application) -> laravel::Result<()> {
    let siswa = pengguna(Role::Student).await?;
    let masuk = masuk(&app, &siswa).await?;

    // Halaman tagihan: produk (topup seed) + order deferred belum dimuat.
    let halaman = app.get("/platform/tagihan").with_cookies_from(&masuk).await;
    halaman
        .assert_inertia()
        .component("Platform/Tagihan/Index")
        .has("products")
        .has("usage")
        .missing("orders")
        .has_count("products", 3);

    // Checkout topup pertama (mock — gateway kosong): redirect ke /tagihan
    // dengan flash checkout (dibaca middleware share).
    let checkout = app
        .post("/platform/tagihan/checkout")
        .with_cookies_from(&masuk)
        .form([("productId", "topup_25k")])
        .await;
    checkout.assert_redirect();
    let order = Order::query()
        .filter(Order::user_id.eq(siswa.id))
        .order_by(Order::id.desc())
        .first()
        .await?
        .expect("order checkout wajib tersimpan");
    assert_eq!(order.status, "pending");
    app.assert_database_has("orders", json!({ "order_id": order.order_id, "status": "pending" }))
        .await;

    // Flash checkout tiba di halaman /tagihan lewat shared props.
    let halaman_setelah_checkout = app
        .get("/platform/tagihan")
        .with_cookies_from(&masuk)
        .follow_redirects()
        .await;
    halaman_setelah_checkout
        .assert_inertia()
        .equals("flash.checkout.orderId", order.order_id.as_str());

    // Settle manual (mock/dev): order lunas, saldo topup terkredit idempoten.
    let settle = app
        .post("/platform/tagihan/settle")
        .with_cookies_from(&masuk)
        .form([("orderId", order.order_id.as_str())])
        .await;
    settle.assert_redirect_to("/platform/tagihan");
    app.assert_database_has("orders", json!({ "order_id": order.order_id, "status": "settlement" }))
        .await;
    app.assert_database_has(
        "ai_credit_ledger",
        json!({ "user_id": siswa.id, "order_id": order.order_id, "reason": "purchase" }),
    )
    .await;

    // Idempoten: settle ulang tidak menambah ledger kedua.
    app.post("/platform/tagihan/settle")
        .with_cookies_from(&masuk)
        .form([("orderId", order.order_id.as_str())])
        .await;
    app.assert_database_count("ai_credit_ledger", 1).await;
    Ok(())
}

#[laravel::test(app = aplikasi_ai_terkonfigurasi)]
async fn sukses_stream_web_delta_done_lewat_sesi(app: Application) -> laravel::Result<()> {
    let http = client::fake().with("ai-documents.uji.invalid/*", balasan_layanan_uji());
    let siswa = pengguna(Role::Student).await?;
    let masuk = masuk(&app, &siswa).await?;

    // Sesi dibuat lewat API JSON (cookie sesi diterima guard fallback).
    let sesi = app
        .post("/api/ai/sessions")
        .with_cookies_from(&masuk)
        .json(json!({ "tool": "documents" }))
        .await;
    sesi.assert_ok();
    let id_sesi = sesi.json()["id"].as_u64().expect("sesi wajib membawa id");

    // Smoke streaming web: delta berulang ditutup done, kontrak sama API.
    let stream = app
        .get(format!("/api/ai/sessions/{id_sesi}/messages/stream?text=Halo%20web"))
        .with_cookies_from(&masuk)
        .await;
    stream.assert_ok().assert_header("content-type", "text/event-stream");
    let peristiwa = urai_sse(&stream.text());
    let inti: Vec<&(String, String)> = peristiwa.iter().take_while(|(n, _)| n != "update").collect();
    assert!(inti.len() >= 2, "wajib ada delta + done: {peristiwa:?}");
    for (nama, _) in &inti[..inti.len() - 1] {
        assert_eq!(nama, "delta", "urutan: {inti:?}");
    }
    assert_eq!(inti.last().expect("done wajib ada").0, "done");

    // Billing tercatat sekali; pesan tersimpan berpasangan.
    http.assert_sent_count(1);
    app.assert_database_count("ai_messages", 2).await;
    let asisten = AiMessage::first_where(AiMessage::session_id.eq(id_sesi) & AiMessage::role.eq(PeranPesan::Assistant))
        .await?
        .expect("pesan asisten tersimpan");
    assert_eq!(asisten.text, "Balasan layanan uji");
    Ok(())
}

#[laravel::test]
async fn gagal_stream_web_tanpa_layanan_error_event(app: Application) -> laravel::Result<()> {
    let siswa = pengguna(Role::Student).await?;
    let masuk = masuk(&app, &siswa).await?;
    let sesi = app
        .post("/api/ai/sessions")
        .with_cookies_from(&masuk)
        .json(json!({ "tool": "documents" }))
        .await;
    let id_sesi = sesi.json()["id"].as_u64().expect("sesi wajib membawa id");

    // Relay belum dikonfigurasi: aliran SSE membuka dengan peristiwa error
    // `service_unavailable` (jujur, tanpa tagihan).
    let stream = app
        .get(format!("/api/ai/sessions/{id_sesi}/messages/stream?text=Halo"))
        .with_cookies_from(&masuk)
        .await;
    stream.assert_ok();
    let peristiwa = urai_sse(&stream.text());
    let galat = peristiwa
        .iter()
        .find(|(n, _)| n == "error")
        .expect("wajib ada peristiwa error");
    let isi: serde_json::Value = serde_json::from_str(&galat.1)?;
    assert_eq!(isi["kind"], "service_unavailable");
    app.assert_database_count("ai_messages", 0).await;
    app.assert_database_count("ai_credit_ledger", 0).await;
    Ok(())
}

#[laravel::test]
async fn peringatan_chat_web_tanpa_peringatan_bocor_sesi_orang_lain(app: Application) -> laravel::Result<()> {
    let siswa = pengguna(Role::Student).await?;
    let orang_lain = pengguna(Role::Student).await?;
    let masuk_siswa = masuk(&app, &siswa).await?;
    let masuk_lain = masuk(&app, &orang_lain).await?;

    let sesi = app
        .post("/api/ai/sessions")
        .with_cookies_from(&masuk_siswa)
        .json(json!({ "tool": "documents", "title": "Sesi web" }))
        .await;
    let id_sesi = sesi.json()["id"].as_u64().expect("sesi wajib membawa id");

    // Sesi milik siswa tidak terlihat oleh pengguna lain (404).
    app.get(format!("/api/ai/sessions/{id_sesi}"))
        .with_cookies_from(&masuk_lain)
        .await
        .assert_status(404);
    app.assert_database_count("ai_credit_ledger", 0).await;
    Ok(())
}
