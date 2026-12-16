use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use app::kernel::proses::{KATEGORI, Proses};
use app::modul;
use app::testing::matriks_uji::{nama_test_di, periksa, ringkasan};

const LOLOS: [&str; KATEGORI.len()] = ["✓"; KATEGORI.len()];
const BELUM: [&str; KATEGORI.len()] = ["-"; KATEGORI.len()];

#[test]
fn matriks_uji_seluruh_proses_lengkap_dan_tercatat() {
    let akar = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut nama_test = nama_test_di(&akar.join("tests")).expect("memindai tests/");
    nama_test.append(&mut nama_test_di(&akar.join("src")).expect("memindai src/"));
    let tugas = fs::read_to_string(akar.join("TUGAS.md")).expect("membaca TUGAS.md");
    let terdaftar: Vec<&Proses> = modul::semua_proses().collect();
    let harus_selesai = std::env::var_os("MATRIKS_UJI_HARUS_SELESAI").is_some();

    let pelanggaran = periksa(&terdaftar, &nama_test, &tugas, harus_selesai);

    eprintln!(
        "Matriks uji: {} proses terdaftar, {} fungsi test ditemukan\n{}",
        terdaftar.len(),
        nama_test.len(),
        ringkasan(&terdaftar, &nama_test, &tugas).join("\n")
    );
    assert!(
        pelanggaran.is_empty(),
        "matriks uji tidak lengkap:\n{}",
        pelanggaran.join("\n")
    );
}

#[test]
fn sukses_matriks_uji_menerima_proses_lengkap() {
    let p = [proses("katalog_kursus_simpan")];
    let tugas = tugas("katalog_kursus_simpan", "Selesai", LOLOS);

    assert!(periksa(&p, &nama_lengkap("katalog_kursus_simpan"), &tugas, true).is_empty());
}

#[test]
fn sukses_matriks_uji_test_berseta_sebab_dihitung_untuk_prosesnya() {
    let p = [proses("identitas_login")];
    let tugas = tugas("identitas_login", "Selesai", LOLOS);
    let nama: BTreeSet<String> = KATEGORI
        .iter()
        .map(|k| format!("{k}_identitas_login{}", if *k == "gagal" { "_sandi_salah" } else { "" }))
        .collect();

    assert!(periksa(&p, &nama, &tugas, true).is_empty());
}

#[test]
fn sukses_matriks_uji_proses_berjalan_boleh_belum_lengkap() {
    let p = [proses("katalog_kursus_simpan")];
    let mut nama = nama_lengkap("katalog_kursus_simpan");
    nama.remove("performa_katalog_kursus_simpan");
    let centang = ["✓", "✓", "✓", "✓", "-"];

    assert!(periksa(&p, &nama, &tugas("katalog_kursus_simpan", "Berjalan", centang), false).is_empty());
}

#[test]
fn gagal_matriks_uji_proses_tanpa_baris_di_tugas() {
    let pelanggaran = periksa(&[proses("katalog_kursus_simpan")], &BTreeSet::new(), "", false);

    assert!(
        pelanggaran
            .iter()
            .any(|p| p.contains("tidak punya baris di `TUGAS.md`")),
        "{pelanggaran:#?}"
    );
}

#[test]
fn gagal_matriks_uji_baris_tugas_tanpa_proses_di_kode() {
    let pelanggaran = periksa(
        &[],
        &BTreeSet::new(),
        &tugas("katalog_kursus_hapus", "Belum", BELUM),
        false,
    );

    assert!(
        pelanggaran.iter().any(|p| p.contains("tidak terdaftar di kode")),
        "{pelanggaran:#?}"
    );
}

#[test]
fn gagal_matriks_uji_centang_tanpa_fungsi_test() {
    let p = [proses("katalog_kursus_simpan")];
    let mut nama = nama_lengkap("katalog_kursus_simpan");
    nama.remove("gagal_katalog_kursus_simpan");

    let pelanggaran = periksa(&p, &nama, &tugas("katalog_kursus_simpan", "Berjalan", LOLOS), false);

    assert!(
        pelanggaran
            .iter()
            .any(|p| p.contains("`gagal` dicentang di `TUGAS.md`, tetapi fungsi testnya tidak ada")),
        "{pelanggaran:#?}"
    );
}

#[test]
fn gagal_matriks_uji_fungsi_test_tanpa_centang() {
    let p = [proses("katalog_kursus_simpan")];
    let centang = ["✓", "✓", "-", "✓", "✓"];

    let pelanggaran = periksa(
        &p,
        &nama_lengkap("katalog_kursus_simpan"),
        &tugas("katalog_kursus_simpan", "Berjalan", centang),
        false,
    );

    assert!(
        pelanggaran
            .iter()
            .any(|p| p.contains("fungsi test `gagal` ada, tetapi belum dicentang")),
        "{pelanggaran:#?}"
    );
}

#[test]
fn gagal_matriks_uji_selesai_tetapi_kategori_kurang() {
    let p = [proses("katalog_kursus_simpan")];
    let mut nama = nama_lengkap("katalog_kursus_simpan");
    nama.remove("gagal_katalog_kursus_simpan");
    nama.remove("peringatan_katalog_kursus_simpan");

    let pelanggaran = periksa(&p, &nama, &tugas("katalog_kursus_simpan", "Selesai", BELUM), false);

    assert!(
        pelanggaran
            .iter()
            .any(|p| p.contains("berstatus `Selesai`, tetapi belum punya test: gagal, peringatan")),
        "{pelanggaran:#?}"
    );
}

#[test]
fn gagal_matriks_uji_harus_selesai_menuntut_proses_belum_selesai() {
    let p = [proses("katalog_kursus_simpan")];

    let pelanggaran = periksa(
        &p,
        &nama_lengkap("katalog_kursus_simpan"),
        &tugas("katalog_kursus_simpan", "Uji", LOLOS),
        true,
    );

    assert!(
        pelanggaran
            .iter()
            .any(|p| p.contains("berstatus `Uji`, padahal seluruh proses dituntut `Selesai`")),
        "{pelanggaran:#?}"
    );
}

#[test]
fn gagal_matriks_uji_id_berawalan_id_proses_lain() {
    let p = [proses("katalog_kursus"), proses("katalog_kursus_simpan")];
    let tugas = format!(
        "{}{}",
        tugas("katalog_kursus", "Belum", BELUM),
        tugas("katalog_kursus_simpan", "Belum", BELUM)
    );

    let pelanggaran = periksa(&p, &BTreeSet::new(), &tugas, false);

    assert!(
        pelanggaran.iter().any(|p| p.contains("berawalan id proses lain")),
        "{pelanggaran:#?}"
    );
}

#[test]
fn gagal_matriks_uji_id_ganda() {
    let p = [proses("identitas_login"), proses("identitas_login")];
    let tugas = tugas("identitas_login", "Belum", BELUM);

    let pelanggaran = periksa(&p, &BTreeSet::new(), &tugas, false);

    assert!(
        pelanggaran.iter().any(|p| p.contains("terdaftar lebih dari sekali")),
        "{pelanggaran:#?}"
    );
}

#[test]
fn gagal_matriks_uji_status_tak_dikenal() {
    let p = [proses("katalog_kursus_simpan")];

    let pelanggaran = periksa(
        &p,
        &BTreeSet::new(),
        &tugas("katalog_kursus_simpan", "Draft", BELUM),
        false,
    );

    assert!(
        pelanggaran.iter().any(|p| p.contains("status `Draft` tidak dikenal")),
        "{pelanggaran:#?}"
    );
}

#[test]
fn gagal_matriks_uji_nama_proses_berbeda_dari_kode() {
    let p = [proses("katalog_kursus_simpan")];
    let tugas = tugas("katalog_kursus_simpan", "Belum", BELUM).replace("Proses uji", "Simpan data kursus");

    let pelanggaran = periksa(&p, &BTreeSet::new(), &tugas, false);

    assert!(
        pelanggaran.iter().any(|p| p.contains("berbeda dari kode")),
        "{pelanggaran:#?}"
    );
}

#[test]
fn gagal_matriks_uji_baris_proses_rusak() {
    let tugas = "## Daftar proses per modul\n| katalog_kursus_simpan | Belum |\n";

    let pelanggaran = periksa(&[], &BTreeSet::new(), tugas, false);

    assert!(
        pelanggaran.iter().any(|p| p.contains("harusnya 9 kolom")),
        "{pelanggaran:#?}"
    );
}

#[test]
fn sukses_matriks_uji_test_diabaikan_hanya_dihitung_di_suite_performa() {
    let dir = DirSementara::buat();
    fs::create_dir_all(dir.0.join("modul")).expect("membuat direktori uji");
    fs::create_dir_all(dir.0.join("performa")).expect("membuat direktori uji");

    // Ditulis baris per baris supaya pemindai tidak menganggap contoh ini test sungguhan.
    let contoh = [
        "/// Ringkasan proses untuk assertion; bukan test.",
        "fn sukses_palsu_dari_helper() {}",
        "",
        "mod di_dalam {",
        "    fn alur_palsu_berindentasi() {}",
        "}",
        "",
        "#[test]",
        "fn sukses_contoh() {}",
        "",
        "#[laravel::test]",
        "/// Keterangan test, boleh di antara atribut dan fungsi.",
        "async fn gagal_contoh_sandi_salah(_app: Application) {}",
        "",
        "#[test]",
        "#[ignore = \"suite performa\"]",
        "fn performa_contoh() {}",
    ]
    .join("\n");

    fs::write(dir.0.join("modul/contoh.rs"), &contoh).expect("menulis berkas uji");
    fs::write(dir.0.join("performa/contoh.rs"), &contoh).expect("menulis berkas uji");

    let luar = nama_test_di(&dir.0.join("modul")).expect("memindai direktori biasa");
    let suite = nama_test_di(&dir.0.join("performa")).expect("memindai suite performa");

    assert_eq!(
        luar.into_iter().collect::<Vec<_>>(),
        ["gagal_contoh_sandi_salah", "sukses_contoh"]
    );
    assert_eq!(
        suite.into_iter().collect::<Vec<_>>(),
        ["gagal_contoh_sandi_salah", "performa_contoh", "sukses_contoh"]
    );
}

/// Proses uji. Namanya sama dengan nama pada baris buatan [`tugas`].
fn proses(id: &str) -> &'static Proses {
    Box::leak(Box::new(Proses {
        id: id.to_owned().leak(),
        nama: "Proses uji",
    }))
}

/// Satu fungsi test per kategori untuk proses `id`.
fn nama_lengkap(id: &str) -> BTreeSet<String> {
    KATEGORI.iter().map(|k| format!("{k}_{id}")).collect()
}

/// Isi `TUGAS.md` dengan satu baris proses bernama `Proses uji`.
fn tugas(id: &str, status: &str, centang: [&str; KATEGORI.len()]) -> String {
    let [alur, sukses, gagal, peringatan, performa] = centang;

    format!(
        "## Daftar proses per modul\n\
         | ID | Proses | Status | Alur | Sukses | Gagal | Peringatan | Performa | Catatan |\n\
         |---|---|---|---|---|---|---|---|---|\n\
         | {id} | Proses uji | {status} | {alur} | {sukses} | {gagal} | {peringatan} | {performa} | #002 |\n\
         ## Bagian berikutnya\n"
    )
}

/// Direktori sementara yang dihapus setelah dipakai.
struct DirSementara(PathBuf);

impl DirSementara {
    fn buat() -> Self {
        Self(std::env::temp_dir().join(format!("lms-matriks-uji-{}", std::process::id())))
    }
}

impl Drop for DirSementara {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
