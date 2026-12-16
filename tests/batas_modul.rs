use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use app::modul::{DAFTAR, Modul};
use app::testing::batas_modul::{isi_rekursif, modul_diimpor, nama_tabel_migrasi, periksa, periksa_arah, tabel_silang};

/// Kernel tidak boleh mengimpor modul. Modul hanya boleh mengimpor modul yang lebih dasar dan
/// tidak boleh menyebut tabel modul lain. Dilewati bila `src/modules` belum ada.
#[test]
fn batas_modul_dependensi_hanya_ke_modul_lebih_dasar() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let kernel = isi_rekursif(&src.join("kernel")).expect("membaca src/kernel");
    let impor_kernel = modul_diimpor(&kernel);
    assert!(impor_kernel.is_empty(), "kernel mengimpor modul: {impor_kernel:?}");

    let entri = match fs::read_dir(src.join("modules")) {
        Ok(entri) => entri,
        Err(_) => {
            eprintln!("dilewati: {} belum ada", src.join("modules").display());
            return;
        }
    };

    let mut impor: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for m in entri {
        let jalur = m.expect("entri direktori").path();
        // Berkas di tingkat `src/modules/` (misalnya `mod.rs`) bukan modul.
        if !jalur.is_dir() {
            continue;
        }
        let nama = jalur
            .file_name()
            .and_then(|n| n.to_str())
            .expect("nama modul")
            .to_owned();
        let kode = isi_rekursif(&jalur).expect("membaca kode modul");

        assert!(
            DAFTAR.iter().any(|m| m.nama == nama),
            "modul `{nama}` tidak terdaftar di `src/modul.rs`"
        );

        let silang = tabel_silang(DAFTAR, &nama, &kode);
        assert!(
            silang.is_empty(),
            "modul `{nama}` menyebut tabel modul lain: {silang:?}"
        );

        impor.insert(nama, modul_diimpor(&kode));
    }

    let pelanggaran = periksa_arah(DAFTAR, &impor);
    assert!(
        pelanggaran.is_empty(),
        "arah dependensi salah:\n{}",
        pelanggaran.join("\n")
    );
}

#[test]
fn sukses_batas_modul_impor_ke_modul_lebih_dasar_diterima() {
    let modul = tiga_modul();
    let impor = BTreeMap::from([("belajar".to_owned(), himpunan(&["identitas", "katalog"]))]);

    assert!(periksa_arah(&modul, &impor).is_empty());
}

#[test]
fn gagal_batas_modul_impor_ke_modul_lebih_lanjut() {
    let modul = tiga_modul();
    let impor = BTreeMap::from([("identitas".to_owned(), himpunan(&["belajar"]))]);

    let pelanggaran = periksa_arah(&modul, &impor);

    assert!(
        pelanggaran
            .iter()
            .any(|p| p.contains("modul `identitas` mengimpor `belajar`")),
        "{pelanggaran:#?}"
    );
}

#[test]
fn gagal_batas_modul_impor_modul_tak_terdaftar() {
    let modul = tiga_modul();
    let impor = BTreeMap::from([("katalog".to_owned(), himpunan(&["antrean"]))]);

    let pelanggaran = periksa_arah(&modul, &impor);

    assert!(
        pelanggaran.iter().any(|p| p.contains("mengimpor `antrean`")),
        "{pelanggaran:#?}"
    );
}

#[test]
fn gagal_batas_modul_kode_menyebut_tabel_modul_lain() {
    let modul = tiga_modul();
    let kode = r#"
        // courses milik modul lain, tetapi ini hanya komentar
        #[model(table = "users")]
        struct Pemilik { id: i64, courses_id: i64 }
    "#;

    assert_eq!(tabel_silang(&modul, "belajar", kode), BTreeSet::from(["users"]));
    assert!(
        tabel_silang(&modul, "identitas", kode).is_empty(),
        "tabel sendiri dan kata yang hanya mirip tidak dihitung"
    );
}

fn tiga_modul() -> [Modul; 3] {
    [
        modul_tunggal("identitas", &["users"]),
        modul_tunggal("katalog", &["courses"]),
        modul_tunggal("belajar", &["enrollments"]),
    ]
}

fn himpunan(nama: &[&str]) -> BTreeSet<String> {
    nama.iter().map(|n| n.to_string()).collect()
}

#[test]
fn batas_modul_setiap_tabel_migrasi_dimiliki_tepat_satu_modul() {
    let akar = Path::new(env!("CARGO_MANIFEST_DIR"));
    let tabel = nama_tabel_migrasi(&akar.join("database/migrations")).expect("memindai migrasi");
    let pelanggaran = periksa(DAFTAR, &tabel);

    assert!(
        pelanggaran.is_empty(),
        "batas modul terlanggar:\n{}",
        pelanggaran.join("\n")
    );
}

#[test]
fn sukses_batas_modul_tabel_belum_termigrasi_diperbolehkan() {
    let modul = [modul_tunggal("identitas", &["users", "password_resets"])];
    let tabel: BTreeSet<String> = ["users", "sessions"].map(str::to_owned).into();

    assert!(periksa(&modul, &tabel).is_empty());
}

#[test]
fn gagal_batas_modul_tabel_migrasi_tanpa_pemilik() {
    let tabel: BTreeSet<String> = ["courses"].map(str::to_owned).into();

    let pelanggaran = periksa(&[], &tabel);

    assert!(
        pelanggaran
            .iter()
            .any(|p| p.contains("`courses` dibuat migrasi, tetapi tidak dimiliki modul mana pun")),
        "{pelanggaran:#?}"
    );
}

#[test]
fn gagal_batas_modul_tabel_dimiliki_dua_modul() {
    let modul = [
        modul_tunggal("katalog", &["courses"]),
        modul_tunggal("belajar", &["courses"]),
    ];
    let tabel: BTreeSet<String> = ["courses"].map(str::to_owned).into();

    let pelanggaran = periksa(&modul, &tabel);

    assert!(
        pelanggaran.iter().any(|p| p.contains("`courses` diklaim 2 modul")),
        "{pelanggaran:#?}"
    );
}

#[test]
fn gagal_batas_modul_nama_modul_ganda() {
    let modul = [
        modul_tunggal("belajar", &["enrollments"]),
        modul_tunggal("belajar", &["notes"]),
    ];
    let tabel: BTreeSet<String> = ["enrollments", "notes"].map(str::to_owned).into();

    let pelanggaran = periksa(&modul, &tabel);

    assert!(
        pelanggaran
            .iter()
            .any(|p| p.contains("nama modul `belajar` terdaftar lebih dari sekali")),
        "{pelanggaran:#?}"
    );
}

#[test]
fn gagal_batas_modul_tabel_framework_diklaim_modul() {
    let modul = [modul_tunggal("identitas", &["sessions"])];
    let tabel: BTreeSet<String> = ["sessions"].map(str::to_owned).into();

    let pelanggaran = periksa(&modul, &tabel);

    assert!(
        pelanggaran.iter().any(|p| p.contains("`sessions` milik framework")),
        "{pelanggaran:#?}"
    );
}

/// Seluruh tabel aplikasi lama harus tercatat: dimiliki modul, milik framework, atau sengaja
/// tidak ditulis ulang. Dilewati bila folder migrasi aplikasi lama tidak ada di komputer ini;
/// sumber lama LMS adalah collection Mongo di `apps/api`, jadi pembaca migrasi PHP di helper
/// belum berlaku dan test ini baru aktif setelah agen modul menyediakan sumber skema lama.
#[test]
fn seluruh_tabel_aplikasi_lama_tercatat() {
    let migrasi_lama = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../apps/api/database/migrations");
    let Ok(berkas) = std::fs::read_dir(&migrasi_lama) else {
        eprintln!("dilewati: {} tidak ditemukan", migrasi_lama.display());
        return;
    };

    let mut tercatat: BTreeSet<String> = DAFTAR
        .iter()
        .flat_map(|m| m.tabel.iter().copied())
        .map(str::to_owned)
        .collect();
    tercatat.extend(app::modul::TABEL_FRAMEWORK.iter().map(|t| t.to_string()));
    tercatat.extend(app::modul::TABEL_TIDAK_DIBUAT_ULANG.iter().map(|(t, _)| t.to_string()));

    for berkas in berkas {
        let isi = std::fs::read_to_string(berkas.expect("entri direktori").path()).expect("membaca migrasi lama");
        for sisa in isi.split("Schema::create('").skip(1) {
            let tabel = sisa.split('\'').next().expect("nama tabel");
            assert!(
                tercatat.contains(tabel),
                "tabel aplikasi lama `{tabel}` tidak tercatat di peta modul"
            );
        }
    }
}

fn modul_tunggal(nama: &'static str, tabel: &'static [&'static str]) -> Modul {
    Modul {
        nama,
        tabel,
        proses: &[],
    }
}
