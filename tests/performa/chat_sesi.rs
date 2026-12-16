//! Proses `chat_sesi` — sesi AI: buat 5 sesi lalu daftar (ukur waktu + hitung
//! kueri), tambah hingga 50 sesi, daftar ulang — hitungan kueri daftar wajib
//! konstan (anti N+1).

use std::time::{Duration, Instant};

use app::kernel::hasil::HasilProses;
use app::modules::akun::models::User;
use app::modules::chat::actions::{self, BuatSesiMasuk};
use app::testing::performa::{PenghitungKueri, kueri_konstan, periksa};
use laravel::model::create;
use laravel::testing::prelude::*;

/// Hasil proses wajib sukses (peringatan tetap diterima) — versi `expect`.
fn harus_sukses<T>(hasil: HasilProses<T>) -> T {
    match hasil {
        HasilProses::Sukses(nilai) | HasilProses::DenganPeringatan { nilai, .. } => nilai,
        HasilProses::Gagal(galat) => panic!("performa chat_sesi gagal: {galat:?}"),
    }
}

#[laravel::test]
#[ignore = "suite performa dijalankan terpisah (release)"]
async fn performa_chat_sesi(_app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password", is_active: true }).await?;
    let buat = |tool: &str| BuatSesiMasuk {
        tool: tool.to_owned(),
        title: None,
    };

    let hitung = PenghitungKueri::mulai();

    // --- Data kecil: 5 sesi, lalu daftar. ---
    let mulai = Instant::now();
    for _ in 0..5 {
        harus_sukses(actions::buat_sesi(user.id, buat("documents")).await);
    }
    periksa("chat_sesi buat 5 sesi", Duration::from_secs(5), mulai.elapsed());

    hitung.reset();
    let mulai = Instant::now();
    let kecil = harus_sukses(actions::daftar_sesi(user.id).await);
    periksa("chat_sesi daftar (5 sesi)", Duration::from_secs(2), mulai.elapsed());
    assert_eq!(kecil.items.len(), 5);
    let kueri_kecil = hitung.jumlah();

    // --- Data besar: 50 sesi, jalur daftar yang sama. ---
    let mulai = Instant::now();
    for i in 5..50 {
        harus_sukses(actions::buat_sesi(user.id, buat(if i % 2 == 0 { "documents" } else { "medical" })).await);
    }
    periksa("chat_sesi buat 50 sesi", Duration::from_secs(10), mulai.elapsed());

    hitung.reset();
    let mulai = Instant::now();
    let besar = harus_sukses(actions::daftar_sesi(user.id).await);
    periksa("chat_sesi daftar (50 sesi)", Duration::from_secs(2), mulai.elapsed());
    assert_eq!(besar.items.len(), 50);
    let kueri_besar = hitung.jumlah();

    // Daftar sesi memuat ringkasan tanpa N+1: hitungan kueri konstan.
    kueri_konstan("chat_sesi daftar_sesi", kueri_kecil, kueri_besar);
    Ok(())
}
