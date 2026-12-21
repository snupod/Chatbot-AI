//! Mode demo: instalasi yang boleh diutak-atik bebas, lalu datanya dikembalikan ke awal.

use laravel::config::Section;

/// Pengaturan instalasi demo.
#[derive(Clone, Section)]
pub struct Demo {
    /// Dibaca dari `DEMO_MODE`. Bila mati, tidak ada pemulihan otomatis saat logout.
    #[env("DEMO_MODE", default = false)]
    pub aktif: bool,
    /// Dibaca dari `DEMO_DATABASE`: satu-satunya database yang boleh direset. Kosong menutup reset.
    #[env("DEMO_DATABASE")]
    pub database: Option<String>,
}
