mod demo;
mod inspire;

use laravel::schedule::{self, Schedule};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();

    // Antrean email invoice: pindai yang jatuh tempo tiap 60 detik
    // (paritas pola pembayaran LMS; 20 email per putaran, idempoten).
    schedule
        .call(kirim_email_invoice_tertunda)
        .name("chat-email-invoice")
        .every_minute()
        .without_overlapping();
}

/// Satu putaran kirim email invoice yang jatuh tempo (gagal dicatat, jadwal
/// berikutnya mencoba lagi — actions idempoten di level baris).
async fn kirim_email_invoice_tertunda() -> laravel::Result<()> {
    if let Err(galat) = crate::modules::chat::actions::kirim_email_invoice_tertunda(20).await {
        tracing::warn!(error = %galat, "kirim email invoice tertunda gagal");
    }
    Ok(())
}
