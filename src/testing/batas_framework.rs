//! Pemeriksa batas framework: kode inti (kernel dan lapisan domain modul) harus Rust murni dan
//! tidak menyebut framework, supaya kebal terhadap perubahan API framework.

use std::collections::BTreeSet;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Berkas Rust di bawah `akar` yang menyebut framework, beserta rujukan yang ditemukan.
pub fn berkas_menyebut_framework(akar: &Path) -> io::Result<Vec<(PathBuf, BTreeSet<String>)>> {
    let mut ditemukan = Vec::new();
    telusuri(akar, &mut ditemukan)?;

    Ok(ditemukan)
}

fn telusuri(akar: &Path, ditemukan: &mut Vec<(PathBuf, BTreeSet<String>)>) -> io::Result<()> {
    for entri in fs::read_dir(akar)? {
        let jalur = entri?.path();

        if jalur.is_dir() {
            telusuri(&jalur, ditemukan)?;
        } else if jalur.extension().is_some_and(|e| e == "rs") {
            let rujukan = menyebut_framework(&fs::read_to_string(&jalur)?);
            if !rujukan.is_empty() {
                ditemukan.push((jalur, rujukan));
            }
        }
    }
    Ok(())
}

/// Rujukan framework pada sebuah kode, misalnya `laravel::db` dari `use laravel::db::query`.
pub fn menyebut_framework(kode: &str) -> BTreeSet<String> {
    kode.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == ':'))
        .filter(|token| {
            token.starts_with("laravel::") || token.contains("::laravel::") || token.starts_with("laravel_")
        })
        .map(|token| {
            let awal = token.find("laravel").unwrap_or(0);
            let sisa = &token[awal..];
            let mut bagian = sisa.splitn(3, "::");
            format!(
                "{}::{}",
                bagian.next().unwrap_or_default(),
                bagian.next().unwrap_or_default()
            )
        })
        .collect()
}
