use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde_json::json;

use crate::kernel::hasil::HasilProses;
use crate::modules::akun::models::User;
use crate::modules::chat::actions;

pub struct HandleInertiaRequests;

/// Kontrak shared props untuk semua halaman Inertia (lihat `resources/js/types.ts`):
/// `name`, `auth.user` (bidang aman + status billing modul chat, tanpa hash sandi),
/// `flash` {success,error} dari sesi, dan `status` (pola expired-page: session `status`).
impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<User> = request.user().await?;

        // DTO dibangun manual: model User tidak pernah masuk props utuh.
        // Saldo & langganan dibaca lewat API publik modul chat (pemilik tabelnya).
        let auth_user = if let Some(user) = &user {
            let status = match actions::status_platform(user.id).await {
                HasilProses::Sukses(status) | HasilProses::DenganPeringatan { nilai: status, .. } => status,
                HasilProses::Gagal(_) => {
                    // Shared props tidak boleh mematikan halaman: tanpa data
                    // billing UI masih jalan dengan saldo nol.
                    actions::StatusSingkatDto {
                        saldo_micro: 0,
                        langganan: None,
                    }
                }
            };
            json!({
                "id": user.id,
                "name": user.name,
                "email": user.email,
                "role": user.role.sebagai_str(),
                "saldoMicro": status.saldo_micro,
                "langganan": status.langganan,
            })
        } else {
            serde_json::Value::Null
        };

        let session = request.session().ok();
        let flash_success = session.as_ref().and_then(|session| session.get::<String>("success"));
        let flash_error = session.as_ref().and_then(|session| session.get::<String>("error"));
        // Flash checkout (order mock/dev) dari page-handler /tagihan/checkout.
        let flash_checkout = session
            .as_ref()
            .and_then(|session| session.get::<serde_json::Value>("checkout"));

        Ok(props! {
            name => laravel::config().app.name.clone(),
            auth => json!({ "user": auth_user }),
            flash => json!({ "success": flash_success, "error": flash_error, "checkout": flash_checkout }),
            status => session.and_then(|session| session.get::<String>("status")),
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}
