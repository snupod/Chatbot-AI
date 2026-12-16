use laravel::auth::Auth;
use laravel::http::{Next, Request, Response, middleware};

use crate::modules::akun::models::{Role, User};

/// Peran minimum yang boleh melewati guard: `Admin` hanya admin.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PeranMinimum {
    Admin,
}

impl PeranMinimum {
    fn terpenuhi(self, role: Role) -> bool {
        match self {
            Self::Admin => role == Role::Admin,
        }
    }
}

/// Tolak pengguna terautentikasi yang perannya di bawah minimum dengan 403.
/// Tamu tidak sampai ke sini bila `Authenticate` dipasang mendahuluinya
/// dalam tuple middleware yang sama.
#[middleware]
pub async fn require_role(
    auth: Auth<User>,
    request: Request,
    next: Next,
    peran: PeranMinimum,
) -> laravel::Result<Response> {
    let user = auth.user().await?;

    laravel::abort_unless(user.is_some_and(|user| peran.terpenuhi(user.role)), 403)?;

    Ok(next.run(request).await)
}
