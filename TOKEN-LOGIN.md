# Login token LMS (pengganti SSO redirect)

Aplikasi AI punya form login sendiri (`/login`) untuk akun LMS. Tidak ada
redirect login ke LMS dan tidak ada lagi `/callback` SSO (rute lama dialihkan ke `/`).

## Alur

1. Form email + password → `POST {LMS}/api/auth/token` → `{token, token_type:"Bearer", user}`.
   Password kosong / format email tidak valid ditolak di form; galat 401 dari server ditampilkan apa adanya (`message`/`error`).
2. Token disimpan di `localStorage` (`aitools_token`, `src/lib/token-store.ts`).
   Semua panggilan API menyertakan `Authorization: Bearer <token>` dari satu interceptor di `src/lib/api.ts`.
3. Boot: token ada → `GET /api/auth/me`; gagal → token & workspace dibersihkan, langsung ke `/login`.
   Tanpa token → mode tamu seperti sebelumnya (batas tamu tetap berlaku).
4. Respons 401 di tengah jalan (selain `/auth/*` & `/ai/guest/*`): token dihapus + event `aitools:unauthorized` → App membersihkan sesi dan menampilkan `/login` (tanpa redirect keluar).
5. Logout: `DELETE /api/auth/token` (best-effort) → bersihkan storage & workspace → `/login`.
6. Registrasi akun baru tidak diimplementasikan di sini: tautan "Buat akun di LMS" ke `{VITE_LMS_WEB_URL}/register`.

## Env

- `VITE_LMS_API_URL` — default `http://localhost:8123/api` (nilai origin `http://localhost:8123` diterima, otomatis ditambah `/api`).
- `VITE_LMS_WEB_URL` — default `http://localhost:8123` (tautan registrasi/kelola akun, bukan login).

## Berkas utama

- Baru: `src/pages/LoginPage.tsx` (route `/login`).
- Diubah: `src/lib/config.ts`, `src/lib/token-store.ts`, `src/lib/api.ts`, `src/lib/auth-store.ts`, `src/App.tsx`, tombol masuk di `AccountMenu`/`Composer`/`SettingsModal`/`UpgradePage`, `src/styles.css`.
- Dihapus: `src/lib/sso-callback.ts`, `src/pages/SsoCallback.tsx`, `e2e/sso-callback.e2e.mjs`.
- Test: mock auth di `e2e/ai-flow.e2e.mjs` disesuaikan ke kontrak token (login, boot `/auth/me`, 401 membersihkan token, logout mencabut token).
