//! Matriks uji: memastikan setiap proses terdaftar diuji di seluruh kategori dan tercatat
//! benar di `TUGAS.md`. Hasilnya daftar pelanggaran; kosong berarti matriks lengkap.

use std::collections::{BTreeSet, HashMap};
use std::fs;
use std::io;
use std::path::Path;

use crate::kernel::proses::{KATEGORI, Proses, STATUS};

/// Judul bagian daftar proses di `TUGAS.md`.
const BAGIAN_PROSES: &str = "## Daftar proses per modul";

/// Tanda bahwa kategori test sudah lulus, di kolom centang `TUGAS.md`.
const LOLOS: &str = "✓";

/// Nama direktori suite performa, yang test-nya dijalankan terpisah dengan `#[ignore]`.
const SUITE_PERFORMA: &str = "performa";

/// Jumlah kolom satu baris proses: id, nama, status, satu centang per kategori, catatan.
const JUMLAH_KOLOM: usize = 4 + KATEGORI.len();

/// Cakupan test satu proses: satu nilai per [`KATEGORI`].
type Cakupan = [bool; KATEGORI.len()];

/// Satu baris proses di `TUGAS.md`.
struct Baris {
    id: String,
    nama: String,
    status: String,
    centang: Vec<bool>,
}

/// Kembalikan pelanggaran matriks uji atas proses terdaftar, nama fungsi test yang ditemukan, dan
/// isi `TUGAS.md`. Bila `harus_selesai`, proses yang belum `Selesai` juga dilaporkan; dipakai saat
/// pemeriksaan di tiap Gerbang.
pub fn periksa(proses: &[&Proses], nama_test: &BTreeSet<String>, tugas: &str, harus_selesai: bool) -> Vec<String> {
    let mut pelanggaran = periksa_id(proses);
    let baris = baris_proses(tugas, &mut pelanggaran);
    let cakupan = cakupan_semua(proses, nama_test);

    for (p, cakupan) in proses.iter().zip(&cakupan) {
        match baris.iter().find(|baris| baris.id == p.id) {
            None => pelanggaran.push(format!("proses `{}` tidak punya baris di `TUGAS.md`", p.id)),
            Some(baris) => periksa_baris(p, baris, cakupan, harus_selesai, &mut pelanggaran),
        }
    }

    let terdaftar: BTreeSet<&str> = proses.iter().map(|p| p.id).collect();
    pelanggaran.extend(
        baris
            .iter()
            .filter(|baris| !terdaftar.contains(baris.id.as_str()))
            .map(|baris| {
                format!(
                    "`TUGAS.md` mencatat proses `{}`, tetapi tidak terdaftar di kode",
                    baris.id
                )
            }),
    );
    pelanggaran
}

/// Satu baris ringkasan per proses, untuk laporan: status dan kategori yang sudah tercakup.
pub fn ringkasan(proses: &[&Proses], nama_test: &BTreeSet<String>, tugas: &str) -> Vec<String> {
    let baris = baris_proses(tugas, &mut Vec::new());
    let cakupan = cakupan_semua(proses, nama_test);

    proses
        .iter()
        .zip(&cakupan)
        .map(|(p, cakupan)| {
            let status = baris
                .iter()
                .find(|baris| baris.id == p.id)
                .map_or("tanpa baris", |baris| baris.status.as_str());
            let kategori: Vec<String> = KATEGORI.iter().zip(cakupan).map(|(k, ada)| tandai(*ada, k)).collect();

            format!("`{}` {}: {status} [{}]", p.id, p.nama, kategori.join(" "))
        })
        .collect()
}

/// Laporkan id ganda dan id yang menjadi awalan id proses lain di batas garis bawah.
fn periksa_id(proses: &[&Proses]) -> Vec<String> {
    let mut pelanggaran = Vec::new();

    for (i, p) in proses.iter().enumerate() {
        if proses[..i].iter().any(|lain| lain.id == p.id) {
            pelanggaran.push(format!("id proses `{}` terdaftar lebih dari sekali", p.id));
        }
        if proses[..i].iter().any(|lain| milik_proses(p.id, lain.id)) {
            pelanggaran.push(format!(
                "id proses `{}` berawalan id proses lain, sehingga nama test jadi ambigu",
                p.id
            ));
        }
    }
    pelanggaran
}

/// Periksa satu proses terhadap barisnya: nama, status, centang yang harus sesuai test yang ada,
/// dan kelengkapan bila berstatus `Selesai`.
fn periksa_baris(p: &Proses, baris: &Baris, cakupan: &Cakupan, harus_selesai: bool, pelanggaran: &mut Vec<String>) {
    if baris.nama != p.nama {
        pelanggaran.push(format!(
            "proses `{}`: nama di `TUGAS.md` (`{}`) berbeda dari kode (`{}`)",
            p.id, baris.nama, p.nama
        ));
    }
    if !STATUS.contains(&baris.status.as_str()) {
        pelanggaran.push(format!(
            "proses `{}`: status `{}` tidak dikenal (yang sah: {})",
            p.id,
            baris.status,
            STATUS.join(", ")
        ));
    }

    let kurang: Vec<&str> = KATEGORI
        .iter()
        .zip(cakupan)
        .filter(|(_, ada)| !**ada)
        .map(|(k, _)| *k)
        .collect();

    for ((k, ada), tertanda) in KATEGORI.iter().zip(cakupan).zip(&baris.centang) {
        if *tertanda && !*ada {
            pelanggaran.push(format!(
                "proses `{}`: `{k}` dicentang di `TUGAS.md`, tetapi fungsi testnya tidak ada",
                p.id
            ));
        }
        if *ada && !*tertanda {
            pelanggaran.push(format!(
                "proses `{}`: fungsi test `{k}` ada, tetapi belum dicentang di `TUGAS.md`",
                p.id
            ));
        }
    }

    if baris.status == "Selesai" && !kurang.is_empty() {
        pelanggaran.push(format!(
            "proses `{}` berstatus `Selesai`, tetapi belum punya test: {}",
            p.id,
            kurang.join(", ")
        ));
    }
    if harus_selesai && baris.status != "Selesai" {
        pelanggaran.push(format!(
            "proses `{}` berstatus `{}`, padahal seluruh proses dituntut `Selesai`",
            p.id, baris.status
        ));
    }
}

/// Apakah `teks` adalah `id` proses atau lanjutannya setelah garis bawah: `katalog_kursus` dan
/// `katalog_kursus_simpan` sama-sama berawalan `katalog_kursus`, `katalog_kursuss` tidak.
fn milik_proses(teks: &str, id: &str) -> bool {
    teks.strip_prefix(id)
        .is_some_and(|sisa| sisa.is_empty() || sisa.starts_with('_'))
}

/// Ambil baris proses dari bagian daftar proses `TUGAS.md`; baris rusak dilaporkan.
fn baris_proses(tugas: &str, pelanggaran: &mut Vec<String>) -> Vec<Baris> {
    tugas
        .lines()
        .skip_while(|baris| !baris.starts_with(BAGIAN_PROSES))
        .skip(1)
        .take_while(|baris| !baris.starts_with("## "))
        .filter(|baris| baris.starts_with('|'))
        .filter_map(|baris| olah_baris(baris, pelanggaran))
        .collect()
}

/// Ubah satu baris tabel menjadi [`Baris`]; `None` untuk baris judul dan baris pemisah.
fn olah_baris(baris: &str, pelanggaran: &mut Vec<String>) -> Option<Baris> {
    let sel: Vec<&str> = baris.trim_matches('|').split('|').map(str::trim).collect();

    match sel.first().copied() {
        Some("ID") => return None,
        Some(id) if id.starts_with('-') => return None,
        _ => {}
    }
    if sel.len() != JUMLAH_KOLOM {
        pelanggaran.push(format!(
            "`TUGAS.md`: baris proses harusnya {JUMLAH_KOLOM} kolom: {baris}"
        ));
        return None;
    }

    let centang = sel[3..JUMLAH_KOLOM - 1].iter().map(|c| *c == LOLOS).collect();
    Some(Baris {
        id: sel[0].to_owned(),
        nama: sel[1].to_owned(),
        status: sel[2].to_owned(),
        centang,
    })
}

/// Cakupan test tiap proses, seurutan dengan `proses`. Satu nama test hanya milik satu proses:
/// id proses dicari dari awalan namanya per kata, dan id yang berawalan id lain sudah ditolak.
fn cakupan_semua(proses: &[&Proses], nama_test: &BTreeSet<String>) -> Vec<Cakupan> {
    let mut cakupan = vec![[false; KATEGORI.len()]; proses.len()];
    let urutan: HashMap<&str, usize> = proses.iter().enumerate().map(|(i, p)| (p.id, i)).collect();

    for nama in nama_test {
        let Some((kategori, sisa)) = nama.split_once('_').filter(|(k, _)| KATEGORI.contains(k)) else {
            continue;
        };
        for batas in sisa
            .match_indices('_')
            .map(|(i, _)| i)
            .chain(std::iter::once(sisa.len()))
        {
            if let Some(&i) = urutan.get(&sisa[..batas]) {
                cakupan[i][posisi(kategori)] = true;
                break;
            }
        }
    }
    cakupan
}

/// Posisi sebuah kategori dalam [`KATEGORI`].
fn posisi(kategori: &str) -> usize {
    KATEGORI
        .iter()
        .position(|k| *k == kategori)
        .expect("kategori sudah disaring saat dipanggil")
}

/// Tanda lulus (`✓`) atau belum (`-`) untuk ringkasan.
fn tandai(ada: bool, kategori: &str) -> String {
    if ada {
        format!("{kategori} {LOLOS}")
    } else {
        format!("{kategori} -")
    }
}

/// Nama fungsi test pada berkas Rust di bawah `akar`, termasuk subdirektorinya. Fungsi bertanda
/// `#[ignore]` tidak ikut dijalankan, jadi tidak dihitung, kecuali di dalam direktori suite
/// performa yang memang dijalankan terpisah (`tests/performa/`).
pub fn nama_test_di(akar: &Path) -> io::Result<BTreeSet<String>> {
    let mut nama = BTreeSet::new();
    telusuri(akar, false, &mut nama)?;
    Ok(nama)
}

fn telusuri(akar: &Path, suite_performa: bool, nama: &mut BTreeSet<String>) -> io::Result<()> {
    let suite_performa = suite_performa || akar.file_name().is_some_and(|n| n == SUITE_PERFORMA);

    for entri in fs::read_dir(akar)? {
        let jalur = entri?.path();

        if jalur.is_dir() {
            telusuri(&jalur, suite_performa, nama)?;
        } else if jalur.extension().is_some_and(|e| e == "rs") {
            nama.extend(nama_test_berkas(&fs::read_to_string(&jalur)?, suite_performa));
        }
    }
    Ok(())
}

/// Nama fungsi test dalam satu berkas: fungsi level atas yang atributnya menyebut `test` dan
/// tidak bertanda `#[ignore]`, kecuali `suite_performa`.
fn nama_test_berkas(isi: &str, suite_performa: bool) -> Vec<String> {
    let mut nama = Vec::new();
    let mut atribut: Vec<&str> = Vec::new();

    for baris in isi.lines().map(str::trim_start) {
        if baris.starts_with("#[") {
            atribut.push(baris);
        } else if !baris.starts_with("//") {
            let diabaikan = atribut.iter().any(|a| a.contains("ignore"));
            if atribut.iter().any(|a| a.contains("test")) && (suite_performa || !diabaikan) {
                nama.extend(nama_fn(baris).map(str::to_owned));
            }
            atribut.clear();
        }
    }
    nama
}

/// Nama fungsi bila barisnya mendefinisikan `fn nama(` atau `async fn nama(`.
fn nama_fn(baris: &str) -> Option<&str> {
    let sisa = baris
        .strip_prefix("fn ")
        .or_else(|| baris.strip_prefix("async ").and_then(|b| b.strip_prefix("fn ")))?;

    sisa.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).next()
}
