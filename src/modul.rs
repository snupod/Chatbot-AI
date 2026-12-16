use crate::kernel::proses::Proses;

/// Tabel milik framework (dibuat migrasi dan makro bawaannya), bukan milik modul mana pun.
pub const TABEL_FRAMEWORK: &[&str] = &[
    "cache",
    "cache_locks",
    "failed_jobs",
    "job_batch_jobs",
    "job_batches",
    "jobs",
    "sessions",
];

/// Tabel aplikasi lama yang sengaja tidak ditulis ulang, beserta alasannya.
pub const TABEL_TIDAK_DIBUAT_ULANG: &[(&str, &str)] = &[];

/// Satu modul bisnis.
pub struct Modul {
    /// Nama modul, sama dengan nama direktorinya di `src/modules/`.
    pub nama: &'static str,
    /// Tabel yang hanya boleh dibaca dan diubah lewat API publik modul ini.
    pub tabel: &'static [&'static str],
    /// Proses yang wajib diuji di seluruh kategori.
    pub proses: &'static [Proses],
}

/// Seluruh modul, diurutkan dari yang paling dasar. Modul hanya boleh memanggil modul yang lebih
/// dasar (berada lebih awal di daftar ini); aliran sebaliknya lewat event dan listener.
pub const DAFTAR: &[Modul] = &[
    Modul {
        nama: "akun",
        tabel: &["api_tokens", "users"],
        proses: &[
            Proses {
                id: "akun_daftar",
                nama: "Pendaftaran akun publik",
            },
            Proses {
                id: "akun_masuk",
                nama: "Masuk & keluar sesi",
            },
            Proses {
                id: "akun_profil",
                nama: "Profil sendiri & ganti kata sandi",
            },
            Proses {
                id: "akun_token_api",
                nama: "Token API bearer untuk Web AI",
            },
        ],
    },
    Modul {
        nama: "chat",
        tabel: &[
            "ai_credit_ledger",
            "ai_messages",
            "ai_pricing_settings",
            "ai_sessions",
            "ai_subscriptions",
            "ai_subscription_plans",
            "ai_topup_products",
            "ai_usage_daily",
            "invoices",
            "orders",
        ],
        proses: &[
            Proses {
                id: "chat_sesi",
                nama: "Sesi AI: CRUD milik sendiri dan relay pesan",
            },
            Proses {
                id: "chat_relay",
                nama: "Relay pesan ke layanan AI eksternal per tool",
            },
            Proses {
                id: "chat_tamu",
                nama: "Pesan tamu publik dengan kuota per IP",
            },
            Proses {
                id: "chat_konsumsi",
                nama: "Konsumsi billing pesan: keputusan pro/gratis/debit",
            },
            Proses {
                id: "chat_token",
                nama: "Estimasi token dan biaya pesan per 1M token",
            },
            Proses {
                id: "chat_harga",
                nama: "Pengaturan harga dan produk AI (admin)",
            },
            Proses {
                id: "chat_pembayaran",
                nama: "Checkout AI: order, Midtrans Snap/mock, dev-settle",
            },
            Proses {
                id: "chat_webhook",
                nama: "Webhook gateway: tanda tangan SHA-512, pemetaan & transisi status",
            },
            Proses {
                id: "chat_invoice",
                nama: "Invoice: nomor deterministik, PDF minimal, antrean email",
            },
            Proses {
                id: "chat_pemenuhan",
                nama: "Pemenuhan order AI: langganan & top-up idempoten",
            },
        ],
    },
];

/// Seluruh proses terdaftar, seurutan dengan [`DAFTAR`].
pub fn semua_proses() -> impl Iterator<Item = &'static Proses> + use<> {
    DAFTAR.iter().flat_map(|modul| modul.proses.iter())
}
