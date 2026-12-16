use laravel::config::Section;

/// Konfigurasi gateway pembayaran (Midtrans) modul pembayaran.
#[derive(Debug, Clone, Section)]
pub struct Pembayaran {
    #[env("MIDTRANS_SERVER_KEY", default = "")]
    pub server_key: String,
    #[env("MIDTRANS_IS_SANDBOX", default = true)]
    pub sandbox: bool,
    /// Mode mock pengembangan (dev-settle); dihormati hanya di luar production.
    #[env("PAYMENTS_MOCK", default = false)]
    pub mock: bool,
    /// URL callback finish/error Snap; kosong jatuh ke `APP_URL` aplikasi.
    #[env("PAYMENTS_APP_URL")]
    pub app_url: Option<String>,
    /// Kedaluwarsa transaksi Snap dalam jam; tak sah/`<=0` jatuh ke 24 di modul.
    #[env("PAYMENTS_EXPIRY_HOURS")]
    pub expiry_jam: Option<i64>,
    /// Persen fee platform dari gross; tak terisi jatuh ke 10 di modul.
    #[env("PLATFORM_FEE_PERCENT")]
    pub fee_persen: Option<f64>,
}
