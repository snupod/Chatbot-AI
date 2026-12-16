//! Model pengguna milik modul akun (tabel `users`).
//!
//! Kolom `password` dan `remember_token` tidak pernah ter-serialize.

use laravel::auth::{Authenticatable, RememberToken, policy};
use laravel::hash::PasswordHash;
use laravel::mail::Address;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

/// Peran pengguna. Teks serialisasi wajib sama dengan konstanta di `domain::akun`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    /// Pengguna umum platform AI — peran bawaan semua akun baru.
    #[default]
    Student,
    /// Pengelola — dibuat lewat seeder, bukan formulir.
    Admin,
}

impl Role {
    /// Teks peran di basis data/API (`"student"`, `"admin"`).
    pub fn sebagai_str(&self) -> &'static str {
        match self {
            Self::Student => super::super::domain::akun::PERAN_UMUM,
            Self::Admin => super::super::domain::akun::PERAN_ADMIN,
        }
    }

    /// Peran dari teksnya; teks tak dikenal menjadi `None`.
    pub fn dari_str(teks: &str) -> Option<Self> {
        match teks {
            super::super::domain::akun::PERAN_UMUM => Some(Self::Student),
            super::super::domain::akun::PERAN_ADMIN => Some(Self::Admin),
            _ => None,
        }
    }
}

#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: u64,
    pub name: String,
    pub email: String,
    pub email_verified_at: Option<Timestamp>,
    /// Hash sandi bcrypt.
    #[serde(skip)]
    pub password: PasswordHash,
    /// True bila sandi pernah diatur pengguna sendiri.
    #[default]
    pub password_set: bool,
    #[default]
    pub role: Role,
    #[default]
    pub bio: String,
    #[default]
    pub avatar_url: String,
    #[default]
    pub is_active: bool,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// Alamat email untuk pengiriman mail framework.
impl From<&User> for Address {
    fn from(user: &User) -> Self {
        Address::new(&user.email).with_name(&user.name)
    }
}

/// Kebijakan pengguna: profil diubah pemiliknya.
pub struct UserPolicy;

#[policy]
impl UserPolicy {
    /// Profil boleh diubah pemiliknya sendiri.
    pub fn update_profile(user: &User, target: &User) -> bool {
        user.id == target.id
    }
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            name: fake.name(),
            email: fake.unique().email(),
            email_verified_at: laravel::now(),
            password: "password",
        })
    }

    /// Akun yang dinonaktifkan (tidak bisa masuk).
    pub fn nonaktif(self) -> Self {
        self.state(|user, _| user.is_active(false))
    }

    /// Akun admin.
    pub fn admin(self) -> Self {
        self.state(|user, _| user.role(Role::Admin))
    }
}
