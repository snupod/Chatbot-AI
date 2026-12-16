use std::path::{Path, PathBuf};

use app::testing::batas_framework::{berkas_menyebut_framework, menyebut_framework};

/// Kernel dan lapisan `domain` tiap modul harus Rust murni: tidak boleh menyebut framework.
#[test]
fn batas_framework_kernel_dan_domain_tanpa_rujukan_framework() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut akar = vec![src.join("kernel")];
    if let Ok(modul) = std::fs::read_dir(src.join("modules")) {
        for m in modul {
            let domain = m.expect("entri direktori").path().join("domain");
            if domain.is_dir() {
                akar.push(domain);
            }
        }
    }

    let mut pelanggaran = Vec::new();
    for a in &akar {
        for (berkas, rujukan) in berkas_menyebut_framework(a).expect("memindai kode inti") {
            let rujukan: Vec<String> = rujukan.into_iter().collect();
            pelanggaran.push(format!("{}: {}", tampil(&berkas).display(), rujukan.join(", ")));
        }
    }

    assert!(
        pelanggaran.is_empty(),
        "kode inti menyebut framework:\n{}",
        pelanggaran.join("\n")
    );
}

#[test]
fn gagal_batas_framework_rujukan_terdeteksi() {
    let kode = "use laravel::db;\nfn f() { laravel::now(); let _ = laravel_rust::x; }";

    let rujukan = menyebut_framework(kode);

    assert_eq!(
        rujukan.into_iter().collect::<Vec<_>>(),
        ["laravel::db", "laravel::now", "laravel_rust::x"]
    );
}

#[test]
fn sukses_batas_framework_kode_murni_tanpa_rujukan() {
    let kode = "use jiff::Timestamp;\nfn f(utc: Timestamp) -> Timestamp { utc }\n// framework tidak dipanggil";

    assert!(menyebut_framework(kode).is_empty());
}

/// Alamat berkas relatif terhadap akar proyek, supaya pesan test pendek.
fn tampil(berkas: &Path) -> PathBuf {
    berkas
        .strip_prefix(Path::new(env!("CARGO_MANIFEST_DIR")))
        .unwrap_or(berkas)
        .to_path_buf()
}
