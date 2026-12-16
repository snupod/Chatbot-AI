//! Pemeriksa batas modul: setiap tabel yang dibuat migrasi dimiliki tepat satu modul, modul hanya
//! mengimpor modul yang lebih dasar, dan kode sebuah modul tidak menyebut tabel modul lain.
//! Hasilnya daftar pelanggaran; kosong berarti batas modul terjaga.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::io;
use std::path::Path;

use crate::modul::{Modul, TABEL_FRAMEWORK, TABEL_TIDAK_DIBUAT_ULANG};

/// Modul yang diimpor sebuah kode: setiap `crate::modules::<nama>`.
pub fn modul_diimpor(kode: &str) -> BTreeSet<String> {
    kode.split("crate::modules::")
        .skip(1)
        .filter_map(|sisa| sisa.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).next())
        .map(str::to_owned)
        .collect()
}

/// Kembalikan pelanggaran arah dependensi. `impor` memetakan nama modul ke modul yang diimpor
/// kodenya; yang diimpor harus lebih dasar, yaitu berada lebih awal di `modul`.
pub fn periksa_arah(modul: &[Modul], impor: &BTreeMap<String, BTreeSet<String>>) -> Vec<String> {
    modul
        .iter()
        .enumerate()
        .flat_map(|(i, m)| impor.get(m.nama).into_iter().flatten().map(move |x| (m.nama, i, x)))
        .filter(|(_, i, x)| modul.iter().position(|lain| lain.nama == *x).is_none_or(|j| j >= *i))
        .map(|(nama, _, x)| {
            format!(
                "modul `{nama}` mengimpor `{x}`, yang tidak lebih dasar; aliran sebaliknya lewat event atau kontrak"
            )
        })
        .collect()
}

/// Tabel modul lain yang disebut `kode` sebagai kata utuh. Komentar dibuang lebih dulu, supaya
/// komentar tidak dihitung sebagai penggunaan tabel.
///
/// Teks dalam tanda kutip diabaikan, kecuali isi `table = "…"` pada `#[model(..)]`: itu klaim
/// tabel yang dijaga. Teks lainnya mengikuti kontrak frontend (nama field form, kunci prop,
/// pesan untuk pengguna), bukan rujukan ke tabel.
pub fn tabel_silang<'a>(modul: &'a [Modul], nama: &str, kode: &str) -> BTreeSet<&'a str> {
    let tanpa_komentar: String = kode
        .lines()
        .map(|baris| baris.split("//").next().unwrap_or_default())
        .collect::<Vec<_>>()
        .join("\n");

    // `table = "users"` menjadi ` tabel users ` di luar tanda kutip; teks dalam tanda kutip
    // lainnya dibuang pada langkah berikutnya.
    let mut dengan_tabel = String::new();
    let mut sisa = tanpa_komentar.as_str();
    while let Some(posisi) = sisa.find("table = \"") {
        dengan_tabel.push_str(&sisa[..posisi]);
        let sisanya = &sisa[posisi + "table = \"".len()..];
        let akhir = sisanya.find('"').unwrap_or(sisanya.len());
        dengan_tabel.push_str(" tabel ");
        dengan_tabel.push_str(&sisanya[..akhir]);
        dengan_tabel.push(' ');
        sisa = sisanya[akhir..].trim_start_matches('"');
    }
    dengan_tabel.push_str(sisa);

    let tanpa_string: String = dengan_tabel
        .split('"')
        .enumerate()
        .filter(|(i, _)| i % 2 == 0)
        .map(|(_, bagian)| bagian)
        .collect::<Vec<_>>()
        .join(" ");
    let kata: BTreeSet<&str> = tanpa_string
        .split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .collect();
    modul
        .iter()
        .filter(|m| m.nama != nama)
        .flat_map(|m| m.tabel.iter().copied())
        .filter(|tabel| kata.contains(tabel))
        .collect()
}

/// Isi gabungan seluruh berkas Rust di bawah `akar`.
pub fn isi_rekursif(akar: &Path) -> io::Result<String> {
    let mut isi = Vec::new();
    telusuri(akar, &mut isi)?;
    Ok(isi.join("\n"))
}

fn telusuri(akar: &Path, isi: &mut Vec<String>) -> io::Result<()> {
    for entri in fs::read_dir(akar)? {
        let jalur = entri?.path();

        if jalur.is_dir() {
            telusuri(&jalur, isi)?;
        } else if jalur.extension().is_some_and(|e| e == "rs") {
            isi.push(fs::read_to_string(&jalur)?);
        }
    }
    Ok(())
}

/// Modul pemilik sebuah tabel.
pub fn pemilik<'a>(modul: &'a [Modul], tabel: &str) -> Option<&'a str> {
    modul.iter().find(|m| m.tabel.contains(&tabel)).map(|m| m.nama)
}

/// Kembalikan pelanggaran batas modul atas `tabel_migrasi`, yaitu nama tabel yang dibuat migrasi
/// proyek ini. Tabel yang sudah dideklarasikan tetapi belum punya migrasi belum dilaporkan,
/// karena migrasinya ditulis mengikuti modulnya.
pub fn periksa(modul: &[Modul], tabel_migrasi: &BTreeSet<String>) -> Vec<String> {
    let mut pelanggaran = Vec::new();
    let mut jumlah_pemilik: HashMap<&str, usize> = HashMap::new();

    for (i, m) in modul.iter().enumerate() {
        if modul[..i].iter().any(|lain| lain.nama == m.nama) {
            pelanggaran.push(format!("nama modul `{}` terdaftar lebih dari sekali", m.nama));
        }
        for tabel in m.tabel {
            *jumlah_pemilik.entry(tabel).or_default() += 1;

            if TABEL_FRAMEWORK.contains(tabel) {
                pelanggaran.push(format!(
                    "tabel `{tabel}` milik framework, tetapi diklaim modul `{}`",
                    m.nama
                ));
            }
            if TABEL_TIDAK_DIBUAT_ULANG.iter().any(|(t, _)| t == tabel) {
                pelanggaran.push(format!(
                    "tabel `{tabel}` tidak ditulis ulang, tetapi diklaim modul `{}`",
                    m.nama
                ));
            }
        }
    }

    pelanggaran.extend(
        jumlah_pemilik
            .iter()
            .filter(|(_, jumlah)| **jumlah > 1)
            .map(|(tabel, jumlah)| format!("tabel `{tabel}` diklaim {jumlah} modul")),
    );
    pelanggaran.extend(
        tabel_migrasi
            .iter()
            .filter(|tabel| !jumlah_pemilik.contains_key(tabel.as_str()) && !TABEL_FRAMEWORK.contains(&tabel.as_str()))
            .map(|tabel| format!("tabel `{tabel}` dibuat migrasi, tetapi tidak dimiliki modul mana pun")),
    );
    pelanggaran
}

/// Nama tabel yang dibuat migrasi di `akar`: setiap panggilan `create("nama", ...)`.
pub fn nama_tabel_migrasi(akar: &Path) -> io::Result<BTreeSet<String>> {
    let mut nama = BTreeSet::new();

    for berkas in fs::read_dir(akar)? {
        let isi = fs::read_to_string(berkas?.path())?;
        nama.extend(
            isi.split(".create(\"")
                .skip(1)
                .filter_map(|sisa| sisa.split('"').next())
                .filter(|n| !n.is_empty())
                .map(str::to_owned),
        );
    }
    Ok(nama)
}
