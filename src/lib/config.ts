/** Konfigurasi aplikasi dari env (di-resolve saat build). */

const metaEnv = (import.meta as { env?: Record<string, string | undefined> }).env;

const trimSlash = (v: string): string => v.replace(/\/+$/, '');

/**
 * Basis URL API LMS. Env boleh berisi origin monolith (`http://localhost:8123`)
 * atau sudah termasuk `/api` (`http://localhost:8123/api`) — keduanya dinormalisasi
 * ke bentuk berakhiri `/api` karena semua endpoint aplikasi berada di bawahnya.
 */
const rawApi = trimSlash(metaEnv?.VITE_LMS_API_URL?.trim() || 'http://localhost:8123/api');
const apiUrl = rawApi.endsWith('/api') ? rawApi : `${rawApi}/api`;

/** Origin web LMS (tanpa `/api`) untuk tautan registrasi & kelola akun — bukan login. */
const derivedWeb = apiUrl.slice(0, -'/api'.length);
const rawWeb = trimSlash(metaEnv?.VITE_LMS_WEB_URL?.trim() || derivedWeb);
const lmsWebUrl = rawWeb.endsWith('/api') ? rawWeb.slice(0, -'/api'.length) : rawWeb;

export const config = {
  /** Basis URL API LMS, mis. http://localhost:8123/api */
  apiUrl,
  /** Origin web LMS, mis. http://localhost:8123 */
  lmsWebUrl,
} as const;

/** URL registrasi akun baru di LMS (registrasi tidak diimplementasikan di app AI). */
export function lmsRegisterUrl(): string {
  return `${config.lmsWebUrl}/register`;
}
