//! Handler sesi AI: CRUD sesi milik sendiri + relay pesan + pesan tamu publik.

use laravel::auth::Authenticated;
use laravel::http::Request;
use laravel::http::sse::{Event, EventStream};
use laravel::prelude::*;
use laravel::task;
use laravel::validation::ValidRequest;

use super::super::actions;
use super::super::domain::sesi as sesi_domain;
use super::super::models::Lampiran;
use super::hasil;
use crate::adaptor::galat::ke_galat_framework;
use crate::kernel::galat::{Galat, JenisGalat};
use crate::modules::akun::models::User;

/// Masukan buat sesi (padanan `createSessionSchema` lama).
#[laravel::input]
#[validate(authenticated)]
pub struct BuatSesi {
    #[validate(required, one_of(["documents", "medical"]))]
    pub tool: String,
    #[validate(max_length(120))]
    pub title: Option<String>,
}

/// Masukan ganti judul (padanan `updateSessionSchema` lama).
#[laravel::input]
#[validate(authenticated)]
pub struct GantiJudul {
    #[validate(required, min_length(1), max_length(120))]
    pub title: String,
}

/// Satu lampiran masuk: hanya nama + ukuran (batas lama 200 char / 50MB).
#[laravel::input]
pub struct LampiranMasuk {
    #[validate(required, min_length(1), max_length(200))]
    pub name: String,
    #[validate(max_value(52428800))]
    pub size: u64,
}

/// Masukan tambah pesan (padanan `appendMessageSchema` lama).
#[laravel::input]
#[validate(authenticated)]
pub struct PesanBaru {
    #[validate(required, min_length(1), max_length(8000))]
    pub text: String,
    #[validate(max_items(10))]
    pub attachments: Option<Vec<LampiranMasuk>>,
}

/// Masukan pesan tamu publik (padanan `guestMessageSchema` lama).
#[laravel::input]
#[validate(anyone)]
pub struct TamuMasuk {
    #[validate(required, min_length(3), max_length(2000))]
    pub text: String,
}

/// `GET /ai/sessions` (terautentikasi).
pub async fn daftar(Authenticated(aktor): Authenticated<User>) -> laravel::Result<Json<actions::DaftarSesiDto>> {
    Ok(Json(hasil(actions::daftar_sesi(aktor.id).await)?))
}

/// `POST /ai/sessions` (terautentikasi).
pub async fn buat(
    Authenticated(aktor): Authenticated<User>,
    Valid(form): Valid<BuatSesi>,
) -> laravel::Result<Json<actions::SesiDto>> {
    Ok(Json(hasil(
        actions::buat_sesi(
            aktor.id,
            actions::BuatSesiMasuk {
                tool: form.tool.clone(),
                title: form.title.clone(),
            },
        )
        .await,
    )?))
}

/// `GET /ai/sessions/{id}` (terautentikasi, milik sendiri).
pub async fn ambil(
    Authenticated(aktor): Authenticated<User>,
    Params(id): Params<u64>,
) -> laravel::Result<Json<actions::SesiDto>> {
    Ok(Json(hasil(actions::ambil_sesi(aktor.id, id).await)?))
}

/// `PATCH /ai/sessions/{id}` (terautentikasi, milik sendiri).
pub async fn ganti_judul(
    Authenticated(aktor): Authenticated<User>,
    Params(id): Params<u64>,
    Valid(form): Valid<GantiJudul>,
) -> laravel::Result<Json<actions::SesiDto>> {
    Ok(Json(hasil(actions::ganti_judul(aktor.id, id, &form.title).await)?))
}

/// `DELETE /ai/sessions/{id}` (terautentikasi, milik sendiri).
pub async fn hapus(
    Authenticated(aktor): Authenticated<User>,
    Params(id): Params<u64>,
) -> laravel::Result<Json<serde_json::Value>> {
    Ok(Json(hasil(actions::hapus_sesi(aktor.id, id).await)?))
}

/// `DELETE /ai/sessions` (terautentikasi): hapus semua sesi milik sendiri.
pub async fn hapus_semua(Authenticated(aktor): Authenticated<User>) -> laravel::Result<Json<serde_json::Value>> {
    Ok(Json(hasil(actions::hapus_semua_sesi(aktor.id).await)?))
}

/// DTO balik tambah pesan (padanan balik `appendMessage` lama):
/// sesi + usage + teks asisten + rincian token + biaya.
#[derive(serde::Serialize)]
pub struct HasilPesanDto {
    pub session: actions::SesiDto,
    pub usage: actions::UsageDto,
    #[serde(rename = "assistantText")]
    pub assistant_text: String,
    pub breakdown: actions::RincianDto,
    pub cost: f64,
}

/// `POST /ai/sessions/{id}/messages` (terautentikasi): relay ke layanan AI
/// eksternal, lalu konsumsi billing hanya bila balasan sukses.
pub async fn tambah_pesan(
    Authenticated(aktor): Authenticated<User>,
    Params(id): Params<u64>,
    Valid(form): Valid<PesanBaru>,
) -> laravel::Result<Json<HasilPesanDto>> {
    let hasil_pesan = actions::tambah_pesan(
        aktor.id,
        id,
        actions::PesanMasuk {
            text: form.text.clone(),
            attachments: form
                .attachments
                .unwrap_or_default()
                .into_iter()
                .map(|l| Lampiran {
                    name: l.name,
                    size: l.size,
                })
                .collect(),
        },
    )
    .await;
    let hasil_pesan = hasil(hasil_pesan)?;
    Ok(Json(HasilPesanDto {
        breakdown: actions::RincianDto {
            input_tokens: hasil_pesan.rincian.input,
            output_tokens: hasil_pesan.rincian.output,
            cache_tokens: hasil_pesan.rincian.cache,
            total_tokens: hasil_pesan.rincian.total(),
        },
        cost: super::super::domain::token::mikro_ke_rupiah(hasil_pesan.biaya_mikro),
        session: hasil_pesan.session,
        usage: hasil_pesan.usage,
        assistant_text: hasil_pesan.assistant_text,
    }))
}

/// Masukan stream pesan (query `text`; kontrak: tanpa lampiran).
#[laravel::query]
pub struct KirimStream {
    pub text: Option<String>,
}

/// Jeda antar potongan `delta` agar jawaban terasa mengalir (streaming palsu).
const JEDA_DELTA_MS: u64 = 25;

/// `GET /ai/sessions/{id}/messages/stream?text=...` (terautentikasi):
/// perilaku bisnis PERSIS `POST /{id}/messages` (relay sekali, konsumsi
/// billing SETELAH jawaban sukses). Jawaban utuh mengalir sebagai
/// peristiwa `delta` (2 kata/potongan), ditutup `done` (id pesan asisten +
/// usage layanan) atau `error` (`kind`: service_unavailable |
/// insufficient_balance | forbidden) lalu stream tutup.
pub async fn stream_pesan(
    Authenticated(aktor): Authenticated<User>,
    Params(id): Params<u64>,
    Query(form): Query<KirimStream>,
) -> laravel::Result<EventStream> {
    let teks = form.text.unwrap_or_default();
    if teks.trim().is_empty() {
        return Err(ke_galat_framework(Galat::baru(
            JenisGalat::TidakValid,
            "Teks pesan wajib diisi",
        )));
    }
    if teks.chars().count() > 8000 {
        return Err(ke_galat_framework(Galat::baru(
            JenisGalat::TidakValid,
            "Teks pesan maksimal 8000 karakter",
        )));
    }
    let user_id = aktor.id;
    Ok(EventStream::channel(async move |sender| {
        match actions::kirim_pesan_stream(user_id, id, &teks).await {
            Ok(hasil) => {
                for potongan in sesi_domain::potongan_delta(&hasil.balasan) {
                    sender
                        .send(Event::new("delta", Json(serde_json::json!({ "text": potongan }))))
                        .await?;
                    task::sleep(std::time::Duration::from_millis(JEDA_DELTA_MS)).await;
                }
                sender
                    .send(Event::new(
                        "done",
                        Json(serde_json::json!({
                            "message_id": hasil.message_id,
                            "usage": hasil.rincian.map(|r| serde_json::json!({
                                "input": r.input,
                                "output": r.output,
                                "cache": r.cache,
                            })),
                        })),
                    ))
                    .await?;
            }
            Err(galat) => {
                sender
                    .send(Event::new(
                        "error",
                        Json(serde_json::json!({
                            "kind": galat.kind,
                            "message": galat.pesan,
                        })),
                    ))
                    .await?;
            }
        }
        Ok(())
    }))
}

/// `POST /ai/guest/message` (publik): tool documents, kuota 5/IP/24 jam.
pub async fn pesan_tamu(form: ValidRequest<TamuMasuk>) -> laravel::Result<Json<actions::TamuDto>> {
    let request: &Request = form.request();
    let ip = request.ip().to_string();
    Ok(Json(hasil(actions::pesan_tamu(&ip, &form.text).await)?))
}
