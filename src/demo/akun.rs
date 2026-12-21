//! Akun demo: satu pengguna admin dan contoh percakapan supaya demo langsung terisi.

use laravel::db::Json;
use laravel::model::create;

use crate::modules::akun::models::{Role, User};
use crate::modules::chat::models::{AiMessage, AiSession, Lampiran, PeranPesan, ToolAi};

/// Email akun demo.
pub const EMAIL: &str = "demo@arjuna.test";

/// Sandi akun demo.
pub const SANDI: &str = "demo-arjuna";

/// Pastikan akun demo dan contoh percakapannya ada. Aman dijalankan berulang.
pub async fn siapkan() -> laravel::Result<()> {
    let pengguna = akun_demo().await?;

    contoh_percakapan(pengguna.id).await
}

/// Akun demo, dibuat sekali dengan sandi dari [`SANDI`].
async fn akun_demo() -> laravel::Result<User> {
    User::first_or_create(
        User::email.eq(EMAIL),
        create!(User {
            name: "Admin Demo",
            email: EMAIL,
            email_verified_at: laravel::now(),
            password: SANDI,
            password_set: true,
            role: Role::Admin,
        }),
    )
    .await
}

/// Satu sesi contoh berisi pesan pembuka, dibuat sekali per pengguna demo.
async fn contoh_percakapan(user_id: u64) -> laravel::Result<()> {
    let sudah_ada = AiSession::query()
        .filter(AiSession::user_id.eq(user_id))
        .first()
        .await?
        .is_some();
    if sudah_ada {
        return Ok(());
    }

    let sesi = create!(AiSession {
        user_id,
        tool: ToolAi::Documents,
        title: "Contoh percakapan demo",
    })
    .await?;

    create!(AiMessage {
        session_id: sesi.id,
        role: PeranPesan::User,
        text: "Halo! Apa saja yang bisa dilakukan di Arjuna AI?",
        attachments: None::<Json<Vec<Lampiran>>>,
    })
    .await?;

    create!(AiMessage {
        session_id: sesi.id,
        role: PeranPesan::Assistant,
        text: "Halo! Di sini Anda bisa mengobrol dengan asisten AI, mengelola riwayat sesi, \
               memantau pemakaian, dan mengatur langganan. Ini lingkungan demo: data \
               dikembalikan ke keadaan awal setiap kali Anda keluar.",
        attachments: None::<Json<Vec<Lampiran>>>,
    })
    .await?;

    Ok(())
}
