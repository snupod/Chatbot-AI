/** Penyimpanan refresh token (localStorage). Dipakai lintas modul tanpa siklus. */

const REFRESH_KEY = 'aitools_rt';

export function getRefreshToken(): string | null {
  return localStorage.getItem(REFRESH_KEY);
}

export function setRefreshToken(token: string | null): void {
  if (token) localStorage.setItem(REFRESH_KEY, token);
  else localStorage.removeItem(REFRESH_KEY);
}
