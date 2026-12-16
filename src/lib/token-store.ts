/** Penyimpanan token Bearer LMS (localStorage). Satu token untuk semua panggilan API. */

const TOKEN_KEY = 'aitools_token';
/** Kunci lama refresh-token (alur SSO lama); dibersihkan agar tidak tertinggal. */
const LEGACY_REFRESH_KEY = 'aitools_rt';

export function getToken(): string | null {
  try {
    return localStorage.getItem(TOKEN_KEY);
  } catch {
    return null;
  }
}

export function setToken(token: string | null): void {
  try {
    if (token) localStorage.setItem(TOKEN_KEY, token);
    else localStorage.removeItem(TOKEN_KEY);
    localStorage.removeItem(LEGACY_REFRESH_KEY);
  } catch {
    /* mode privat/storage penuh: sesi hanya bertahan di memori halaman */
  }
}

export function clearToken(): void {
  setToken(null);
}
