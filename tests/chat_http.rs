//! Feature test HTTP modul ai: sesi + relay pesan (503 jujur tanpa
//! layanan; balasan tersimpan dari HTTP fake framework), kuota tamu,
//! billing usage/products, dan checkout katalog -> dev-settle ->
//! orders-me + jalur subscription -> langganan aktif.
//!
//! Relay membaca kredensial dari section config `Ai`: test tanpa layanan
//! memakai aplikasi test bawaan (`.env` tanpa kunci AI), test dengan
//! layanan memakai builder `with_envs` per test — tanpa process env dan
//! tanpa mutex, aman dijalankan paralel.

use app::modules::akun::models::{Role, User};
use app::modules::chat::models::Order;
use app::modules::chat::models::{
    AiCreditLedger, AiMessage, AiPricingSettings, AiSubscription, AiSubscriptionPlan, AiUsageDaily, AlasanLedger,
    PeranPesan, StatusLangganan,
};
use laravel::http::client;
use laravel::model::create;
use laravel::testing::prelude::*;

const SEHARI_MS: i64 = 86_400_000;
const URL_AI_UJI: &str = "https://ai-documents.uji.invalid/v1/chat";

/// Aplikasi test dengan relay AI terkonfigurasi ke layanan palsu lewat
/// `with_envs`; actions ai membaca section config `Ai`.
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

/// Balasan layanan gaya OpenAI dengan usage nyata (11/7/3 token).
fn balasan_layanan_uji() -> serde_json::Value {
    json!({
        "choices": [{ "message": { "content": "Balasan layanan uji" } }],
        "usage": {
            "prompt_tokens": 11,
            "completion_tokens": 7,
            "prompt_tokens_details": { "cached_tokens": 3 }
        }
    })
}

async fn pengguna(role: Role) -> laravel::Result<User> {
    create!(User::factory() { password: "password", is_active: true, role }).await
}

#[laravel::test]
async fn gagal_kirim_pesan_tanpa_konfigurasi_layanan_503_tanpa_pesan_dan_ledger(
    app: Application,
) -> laravel::Result<()> {
    let siswa = pengguna(Role::Student).await?;
    let orang_lain = pengguna(Role::Student).await?;

    let sesi = app
        .post("/api/ai/sessions")
        .acting_as(&siswa)
        .json(json!({ "tool": "documents", "title": "Sesi uji relay" }))
        .await;
    sesi.assert_ok();
    let body: serde_json::Value = sesi.json();
    let id_sesi = body["id"].as_u64().expect("buat sesi wajib membalas id");

    // Layanan eksternal tidak dikonfigurasi -> 503 jujur.
    app.post(format!("/api/ai/sessions/{id_sesi}/messages"))
        .acting_as(&siswa)
        .json(json!({ "text": "Halo layanan uji" }))
        .await
        .assert_status(503);

    // Tidak ada pesan (user/assistant), ledger, atau pemakaian tercatat.
    app.assert_database_count("ai_messages", 0).await;
    app.assert_database_count("ai_credit_ledger", 0).await;
    app.assert_database_count("ai_usage_daily", 0).await;

    let tanggapan = app.get(format!("/api/ai/sessions/{id_sesi}")).acting_as(&siswa).await;
    tanggapan.assert_ok().assert_json_count_at("messages", 0);

    // Sesi orang lain tidak terlihat (404, bukan bocor isi).
    app.get(format!("/api/ai/sessions/{id_sesi}"))
        .acting_as(&orang_lain)
        .await
        .assert_status(404);

    Ok(())
}

#[laravel::test(app = aplikasi_ai_terkonfigurasi)]
async fn sukses_kirim_pesan_dengan_layanan_palsu_tersimpan_dan_usage_tercatat(app: Application) -> laravel::Result<()> {
    let http = client::fake().with("ai-documents.uji.invalid/*", balasan_layanan_uji());

    let siswa = pengguna(Role::Student).await?;

    let sesi = app
        .post("/api/ai/sessions")
        .acting_as(&siswa)
        .json(json!({ "tool": "documents" }))
        .await;
    sesi.assert_ok();
    let body: serde_json::Value = sesi.json();
    let id_sesi = body["id"].as_u64().expect("buat sesi wajib membalas id");

    let kirim = app
        .post(format!("/api/ai/sessions/{id_sesi}/messages"))
        .acting_as(&siswa)
        .json(json!({ "text": "Halo layanan uji" }))
        .await;
    kirim
        .assert_ok()
        .assert_json_path("assistantText", "Balasan layanan uji")
        .assert_json_path("breakdown.inputTokens", 11)
        .assert_json_path("breakdown.outputTokens", 7)
        .assert_json_path("breakdown.cacheTokens", 3)
        .assert_json_path("breakdown.totalTokens", 21);
    let body_kirim: serde_json::Value = kirim.json();
    let biaya = body_kirim["cost"].as_f64().expect("respons wajib membawa cost");
    assert!(biaya > 0.0, "cost pesan harus positif: {body_kirim}");

    // Satu panggilan keluar ke layanan palsu, ber-token Bearer.
    http.assert_sent_count(1);
    http.assert_sent(|request| request.url() == URL_AI_UJI && request.has_header("authorization", "Bearer kunci-uji"));

    // Kedua pesan tersimpan dengan peran masing-masing.
    app.assert_database_has(
        "ai_messages",
        json!({ "session_id": id_sesi, "role": "user", "text": "Halo layanan uji" }),
    )
    .await;
    app.assert_database_has(
        "ai_messages",
        json!({ "session_id": id_sesi, "role": "assistant", "text": "Balasan layanan uji" }),
    )
    .await;

    // Usage hari ini tercatat: 1 pesan gratis terpakai, 21 token.
    let usage = app.get("/api/ai/billing/usage").acting_as(&siswa).await;
    usage
        .assert_ok()
        .assert_json_path("free.usedToday", 1)
        .assert_json_path("tokensUsedToday", 21)
        .assert_json_path("tokenBreakdownToday.totalTokens", 21);
    let body_usage: serde_json::Value = usage.json();
    let cost_used = body_usage["costUsedToday"]
        .as_f64()
        .expect("usage wajib membawa costUsedToday");
    assert!(cost_used > 0.0, "costUsedToday harus positif: {body_usage}");

    Ok(())
}

#[laravel::test(app = aplikasi_ai_terkonfigurasi)]
async fn kuota_tamu_habis_setelah_lima_pesan_ditolak_401(app: Application) -> laravel::Result<()> {
    let http = client::fake().with("ai-documents.uji.invalid/*", balasan_layanan_uji());

    // Lima pesan dari IP yang sama berhasil (kuota harian tamu).
    for _ in 0..5 {
        app.post("/api/ai/guest/message")
            .with_ip([203, 0, 113, 7])
            .json(json!({ "text": "Halo tamu uji" }))
            .await
            .assert_ok()
            .assert_json_path("reply", "Balasan layanan uji")
            .assert_json_path("guest", true);
    }

    // Pesan ke-6 dari IP sama: kuota habis -> 401, relay tidak dipanggil.
    app.post("/api/ai/guest/message")
        .with_ip([203, 0, 113, 7])
        .json(json!({ "text": "Halo tamu uji" }))
        .await
        .assert_status(401);
    http.assert_sent_count(5);

    // IP lain kuotanya sendiri, masih boleh.
    app.post("/api/ai/guest/message")
        .with_ip([203, 0, 113, 8])
        .json(json!({ "text": "Halo tamu uji" }))
        .await
        .assert_ok();

    Ok(())
}

#[laravel::test]
async fn usage_dan_products_dari_endpoint_json(app: Application) -> laravel::Result<()> {
    let siswa = pengguna(Role::Student).await?;
    let admin = pengguna(Role::Admin).await?;

    app.get("/api/ai/billing/usage").await.assert_status(401);

    let usage = app.get("/api/ai/billing/usage").acting_as(&siswa).await;
    usage
        .assert_ok()
        .assert_json_path("plan", "free")
        .assert_json_path("canUse", true)
        .assert_json_path("free.usedToday", 0)
        .assert_json_path("free.limit", 20)
        .assert_json_path("pro.active", false);

    let products = app.get("/api/ai/billing/products").acting_as(&siswa).await;
    products.assert_ok();
    let body_produk: serde_json::Value = products.json();
    let items = body_produk["items"].as_array().expect("products: {items:[...]}");
    let topup = items
        .iter()
        .find(|item| item["id"] == "topup_25k")
        .expect("produk bawaan topup_25k harus ada");
    assert_eq!(topup["kind"], "topup");
    assert_eq!(topup["amount"], 25_000);
    assert_eq!(topup["balance"], 25_000);
    assert_eq!(topup["price"], 25_000);

    // Pricing hanya admin (ditegakkan actions): siswa 403, admin 200.
    app.get("/api/ai/billing/pricing")
        .acting_as(&siswa)
        .await
        .assert_status(403);
    app.get("/api/ai/billing/pricing")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_json_path("currency", "IDR");

    Ok(())
}

#[laravel::test]
async fn checkout_topup_katalog_dev_settle_orders_me(app: Application) -> laravel::Result<()> {
    let siswa = pengguna(Role::Student).await?;

    // Produk tak dikenal ditolak jujur sebelum order dibuat.
    app.post("/api/ai/billing/checkout")
        .acting_as(&siswa)
        .json(json!({ "productId": "produk_tidak_ada" }))
        .await
        .assert_status(404);
    app.assert_database_count("orders", 0).await;

    let checkout = app
        .post("/api/ai/billing/checkout")
        .acting_as(&siswa)
        .json(json!({ "productId": "topup_25k" }))
        .await;
    checkout.assert_ok().assert_json_path("mock", true);
    let body: serde_json::Value = checkout.json();
    let order_id = body["orderId"]
        .as_str()
        .expect("checkout wajib membawa orderId")
        .to_owned();
    assert_eq!(body["grossAmount"], 25_000);

    app.post("/api/ai/billing/dev-settle")
        .acting_as(&siswa)
        .json(json!({ "orderId": order_id }))
        .await
        .assert_ok()
        .assert_json_path("status", "settlement");

    let order = Order::first_where(Order::order_id.eq(order_id.clone()))
        .await?
        .expect("order topup harus tersimpan");
    assert_eq!(order.status, "settlement");
    assert!(!order.fulfillment_pending, "fulfillment harus tuntas");

    let entri = AiCreditLedger::first_where(
        AiCreditLedger::user_id.eq(siswa.id)
            & AiCreditLedger::order_id.eq(order_id.clone())
            & AiCreditLedger::reason.eq(AlasanLedger::Purchase),
    )
    .await?
    .expect("entri ledger purchase harus ada");
    assert_eq!(entri.delta_micro, 25_000 * 1_000_000);

    let riwayat = app.get("/api/ai/billing/orders/me").acting_as(&siswa).await;
    riwayat.assert_ok();
    let body_me: serde_json::Value = riwayat.json();
    let items = body_me["items"].as_array().expect("orders/me: {items:[...]}");
    assert_eq!(items.len(), 1);
    assert_eq!(items[0]["orderId"], order_id);
    assert!(
        items[0]["invoiceNumber"].is_string(),
        "order settled harus punya nomor invoice: {body_me}"
    );

    Ok(())
}

#[laravel::test]
async fn checkout_subscription_plan_menjadi_langganan_aktif(app: Application) -> laravel::Result<()> {
    let siswa = pengguna(Role::Student).await?;

    // Panggil products dulu agar pengaturan harga bawaan terbuat.
    app.get("/api/ai/billing/products").acting_as(&siswa).await.assert_ok();
    let settings = AiPricingSettings::first_where(AiPricingSettings::key.eq("default"))
        .await?
        .expect("settings bawaan harus ada setelah products dipanggil");
    create!(AiSubscriptionPlan {
        settings_id: settings.id,
        plan_id: "pro_uji_bulanan".to_owned(),
        label: "Pro Uji Bulanan".to_owned(),
        duration_days: 30,
        price: 49_000,
        original_price: None,
        discount_label: None,
        urutan: 99,
        ..
    })
    .await?;

    let products = app.get("/api/ai/billing/products").acting_as(&siswa).await;
    products.assert_ok();
    let body_produk: serde_json::Value = products.json();
    let items = body_produk["items"].as_array().expect("products: {items:[...]}");
    let plan = items
        .iter()
        .find(|item| item["id"] == "pro_uji_bulanan")
        .expect("plan uji harus muncul di katalog produk");
    assert_eq!(plan["kind"], "subscription");
    assert_eq!(plan["amount"], 30, "amount subscription = duration_days");
    assert_eq!(plan["durationDays"], 30);

    let checkout = app
        .post("/api/ai/billing/checkout")
        .acting_as(&siswa)
        .json(json!({ "productId": "pro_uji_bulanan" }))
        .await;
    checkout.assert_ok();
    let body: serde_json::Value = checkout.json();
    let order_id = body["orderId"]
        .as_str()
        .expect("checkout wajib membawa orderId")
        .to_owned();

    let order_row = Order::first_where(Order::order_id.eq(order_id.clone()))
        .await?
        .expect("order subscription harus tersimpan");
    assert_eq!(order_row.product_kind, "subscription");
    assert_eq!(order_row.product_amount, 30, "snapshot subscription = durasi hari");

    app.post("/api/ai/billing/dev-settle")
        .acting_as(&siswa)
        .json(json!({ "orderId": order_id }))
        .await
        .assert_ok();

    // Langganan aktif tepat 30 hari dari snapshot; order tercatat terapan.
    let sub = AiSubscription::first_where(AiSubscription::user_id.eq(siswa.id))
        .await?
        .expect("langganan harus terbit setelah dev-settle");
    assert_eq!(sub.status, StatusLangganan::Active);
    assert_eq!(sub.last_order_id, order_id);
    assert!(sub.applied_order_ids.0.iter().any(|o| o == &order_id));
    let durasi_ms = sub.expires_at.as_millisecond() - sub.started_at.as_millisecond();
    assert_eq!(durasi_ms, 30 * SEHARI_MS, "durasi = snapshot 30 hari");

    // Usage kini melaporkan plan pro aktif.
    let usage = app.get("/api/ai/billing/usage").acting_as(&siswa).await;
    usage
        .assert_ok()
        .assert_json_path("plan", "pro")
        .assert_json_path("pro.active", true);

    Ok(())
}

/// Uraikan badan SSE jadi daftar `(event, data)` berurutan (format
/// `event: nama\ndata: isi\n\n`; peristiwa tanpa nama = `update`).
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

#[laravel::test(app = aplikasi_ai_terkonfigurasi)]
async fn sukses_stream_pesan_delta_done_billing_tercatat_sekali(app: Application) -> laravel::Result<()> {
    let http = client::fake().with("ai-documents.uji.invalid/*", balasan_layanan_uji());
    let siswa = pengguna(Role::Student).await?;

    let sesi = app
        .post("/api/ai/sessions")
        .acting_as(&siswa)
        .json(json!({ "tool": "documents" }))
        .await;
    sesi.assert_ok();
    let body: serde_json::Value = sesi.json();
    let id_sesi = body["id"].as_u64().expect("buat sesi wajib membalas id");

    let stream = app
        .get(format!(
            "/api/ai/sessions/{id_sesi}/messages/stream?text=Halo%20stream%20uji"
        ))
        .acting_as(&siswa)
        .await;
    stream.assert_ok().assert_header("content-type", "text/event-stream");
    let peristiwa = urai_sse(&stream.text());
    // Urutan kontrak: delta berulang, ditutup satu `done`; penutup `update`
    // kerangka di belakangnya.
    let inti: Vec<&(String, String)> = peristiwa.iter().take_while(|(n, _)| n != "update").collect();
    assert!(inti.len() >= 2, "wajib ada delta + done: {peristiwa:?}");
    for (nama, _) in &inti[..inti.len() - 1] {
        assert_eq!(nama, "delta", "urutan: {inti:?}");
    }
    assert_eq!(inti.last().expect("done wajib ada").0, "done");
    // Isi gabungan delta = jawaban utuh layanan (data delta: {"text": ...}).
    let gabungan: String = inti[..inti.len() - 1]
        .iter()
        .map(|(_, d)| {
            let delta: serde_json::Value = serde_json::from_str(d).expect("delta wajib JSON");
            delta["text"].as_str().expect("delta wajib membawa text").to_owned()
        })
        .collect();
    assert_eq!(gabungan, "Balasan layanan uji");
    // done: id pesan asisten + usage yang dilaporkan layanan (11/7/3).
    let done: serde_json::Value = serde_json::from_str(&inti.last().expect("done").1)?;
    let asisten = AiMessage::first_where(AiMessage::session_id.eq(id_sesi) & AiMessage::role.eq(PeranPesan::Assistant))
        .await?
        .expect("pesan asisten harus tersimpan");
    assert_eq!(done["message_id"], asisten.id);
    assert_eq!(asisten.text, "Balasan layanan uji");
    assert_eq!(done["usage"]["input"], 11);
    assert_eq!(done["usage"]["output"], 7);
    assert_eq!(done["usage"]["cache"], 3);

    // Relay sekali; billing tercatat sekali (kuota gratis 1 pesan, 21 token).
    http.assert_sent_count(1);
    app.assert_database_count("ai_messages", 2).await;
    app.assert_database_count("ai_credit_ledger", 0).await;
    app.assert_database_has(
        "ai_usage_daily",
        json!({ "user_id": siswa.id, "user_messages": 1, "tokens_used": 21 }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn gagal_stream_tanpa_layanan_error_service_unavailable_tanpa_tagihan(app: Application) -> laravel::Result<()> {
    let siswa = pengguna(Role::Student).await?;
    let sesi = app
        .post("/api/ai/sessions")
        .acting_as(&siswa)
        .json(json!({ "tool": "documents" }))
        .await;
    let body: serde_json::Value = sesi.json();
    let id_sesi = body["id"].as_u64().expect("buat sesi wajib membalas id");

    app.get(format!("/api/ai/sessions/{id_sesi}/messages/stream"))
        .await
        .assert_status(401);

    let stream = app
        .get(format!("/api/ai/sessions/{id_sesi}/messages/stream?text=Halo"))
        .acting_as(&siswa)
        .await;
    stream.assert_ok().assert_header("content-type", "text/event-stream");
    let peristiwa = urai_sse(&stream.text());
    let galat = peristiwa
        .iter()
        .find(|(n, _)| n == "error")
        .expect("wajib ada peristiwa error");
    let isi: serde_json::Value = serde_json::from_str(&galat.1)?;
    assert_eq!(isi["kind"], "service_unavailable");
    assert!(peristiwa.iter().all(|(n, _)| n != "delta" && n != "done"));

    // Tidak ada pesan, ledger, atau pemakaian tercatat.
    app.assert_database_count("ai_messages", 0).await;
    app.assert_database_count("ai_credit_ledger", 0).await;
    app.assert_database_count("ai_usage_daily", 0).await;

    Ok(())
}

#[laravel::test(app = aplikasi_ai_terkonfigurasi)]
async fn gagal_stream_kuota_dan_saldo_habis_error_insufficient_balance(app: Application) -> laravel::Result<()> {
    let http = client::fake().with("ai-documents.uji.invalid/*", balasan_layanan_uji());
    let siswa = pengguna(Role::Student).await?;
    let sesi = app
        .post("/api/ai/sessions")
        .acting_as(&siswa)
        .json(json!({ "tool": "documents" }))
        .await;
    let body: serde_json::Value = sesi.json();
    let id_sesi = body["id"].as_u64().expect("buat sesi wajib membalas id");

    // Kuota gratis harian habis, saldo 0: relay dicoba dulu, lalu tagihan ditolak.
    let tanggal = app::modules::chat::domain::langganan::tanggal_hari_ini(app::adaptor::waktu::sekarang());
    create!(AiUsageDaily {
        user_id: siswa.id,
        date: tanggal,
        user_messages: 20,
        ..
    })
    .await?;

    let stream = app
        .get(format!("/api/ai/sessions/{id_sesi}/messages/stream?text=Halo"))
        .acting_as(&siswa)
        .await;
    stream.assert_ok();
    let peristiwa = urai_sse(&stream.text());
    let galat = peristiwa
        .iter()
        .find(|(n, _)| n == "error")
        .expect("wajib ada peristiwa error");
    let isi: serde_json::Value = serde_json::from_str(&galat.1)?;
    assert_eq!(isi["kind"], "insufficient_balance");
    assert!(peristiwa.iter().all(|(n, _)| n != "delta" && n != "done"));

    http.assert_sent_count(1);
    app.assert_database_count("ai_messages", 0).await;
    app.assert_database_count("ai_credit_ledger", 0).await;
    // Kuota tidak bertambah meski relay sukses.
    app.assert_database_has("ai_usage_daily", json!({ "user_id": siswa.id, "user_messages": 20 }))
        .await;

    Ok(())
}

#[laravel::test]
async fn gagal_stream_sesi_orang_lain_error_forbidden(app: Application) -> laravel::Result<()> {
    let siswa = pengguna(Role::Student).await?;
    let orang_lain = pengguna(Role::Student).await?;
    let sesi = app
        .post("/api/ai/sessions")
        .acting_as(&siswa)
        .json(json!({ "tool": "documents" }))
        .await;
    let body: serde_json::Value = sesi.json();
    let id_sesi = body["id"].as_u64().expect("buat sesi wajib membalas id");

    let stream = app
        .get(format!("/api/ai/sessions/{id_sesi}/messages/stream?text=Halo"))
        .acting_as(&orang_lain)
        .await;
    stream.assert_ok();
    let peristiwa = urai_sse(&stream.text());
    let galat = peristiwa
        .iter()
        .find(|(n, _)| n == "error")
        .expect("wajib ada peristiwa error");
    let isi: serde_json::Value = serde_json::from_str(&galat.1)?;
    assert_eq!(isi["kind"], "forbidden");
    assert!(peristiwa.iter().all(|(n, _)| n != "delta" && n != "done"));
    app.assert_database_count("ai_messages", 0).await;

    Ok(())
}
