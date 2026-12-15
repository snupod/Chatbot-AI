/** Konfigurasi aplikasi dari env (di-resolve saat build). */

const metaEnv = (import.meta as { env?: Record<string, string | undefined> }).env;

export const config = {
  /** Basis URL API LMS, mis. https://lms.domain-anda/api */
  apiUrl: metaEnv?.VITE_LMS_API_URL ?? 'http://localhost:3000/api',
  /** URL web LMS untuk halaman login SSO, mis. https://lms.domain-anda */
  lmsWebUrl: metaEnv?.VITE_LMS_WEB_URL ?? 'http://localhost:5173',
} as const;

/** Origin aplikasi ini (untuk membangun URL callback SSO). */
export function appOrigin(): string {
  return window.location.origin;
}
