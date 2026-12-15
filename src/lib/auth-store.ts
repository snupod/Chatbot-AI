import { create } from 'zustand';
import {
  api,
  ssoExchange,
  setAccessToken,
  type AuthPayload,
  type SafeUser,
} from './api.js';
import { getRefreshToken, setRefreshToken } from './token-store.js';
import { config } from './config.js';
import { useWorkspaceStore } from '../store/workspace-store.js';

interface AuthState {
  user: SafeUser | null;
  status: 'booting' | 'authed' | 'guest';
  setAuth: (payload: AuthPayload) => void;
  clear: () => void;
  boot: () => Promise<boolean>;
  exchange: (ssoToken: string) => Promise<void>;
  logout: () => Promise<void>;
}

export const useAuthStore = create<AuthState>((set) => ({
  user: null,
  status: 'booting',

  setAuth: (payload) => {
    setAccessToken(payload.accessToken);
    setRefreshToken(payload.refreshToken);
    set({ user: payload.user, status: 'authed' });
  },

  clear: () => {
    setAccessToken(null);
    setRefreshToken(null);
    // Penting: jangan biarkan riwayat chat/usage akun sebelumnya tertinggal di memori.
    useWorkspaceStore.getState().reset();
    set({ user: null, status: 'guest' });
  },

  /**
   * Boot: coba perbarui sesi dari refresh token tersimpan.
   * Kembalikan true bila pengguna terautentikasi.
   */
  boot: async () => {
    if (!getRefreshToken()) {
      setAccessToken(null);
      set({ user: null, status: 'guest' });
      return false;
    }
    try {
      const { data } = await api.post<{
        user: SafeUser;
        accessToken: string;
        refreshToken?: string;
      }>('/auth/refresh', { refreshToken: getRefreshToken() });
      setAccessToken(data.accessToken);
      if (data.refreshToken) setRefreshToken(data.refreshToken);
      set({ user: data.user, status: 'authed' });
      return true;
    } catch {
      setAccessToken(null);
      setRefreshToken(null);
      set({ user: null, status: 'guest' });
      return false;
    }
  },

  /** Tukar token SSO (dari redirect LMS) menjadi sesi aplikasi ini. */
  exchange: async (ssoToken) => {
    const payload = await ssoExchange(ssoToken);
    setAccessToken(payload.accessToken);
    setRefreshToken(payload.refreshToken);
    set({ user: payload.user, status: 'authed' });
  },

  /**
   * Keluar: cabut sesi AI Tools di server, sekaligus bersihkan sesi LMS
   * (cookie refresh) di browser agar logout tidak hanya berlaku di AI Tools.
   */
  logout: async () => {
    const rt = getRefreshToken();
    try {
      // withCredentials agar cookie refresh LMS (httpOnly, path /api/auth)
      // ikut terkirim & dihapus oleh server — menyelaraskan logout lintas app.
      await api.post(
        '/auth/logout',
        rt ? { refreshToken: rt } : {},
        { withCredentials: true },
      );
    } catch {
      /* tetap bersihkan lokal walau server gagal */
    }
    setAccessToken(null);
    setRefreshToken(null);
    // Wajib: bersihkan semua sesi/riwayat chat & usage dari memori agar tidak bocor ke akun/tamu berikutnya.
    useWorkspaceStore.getState().reset();
    set({ user: null, status: 'guest' });
  },
}));

/**
 * Arahkan pengguna ke halaman login LMS dengan `next` kembali
 * ke /callback aplikasi ini; setelah login LMS menautkan token SSO.
 */
export function redirectToLmsLogin(returnPath?: string): void {
  const callback = new URL('/callback', window.location.origin);
  if (returnPath) callback.searchParams.set('return', returnPath);
  const login = new URL('/login', config.lmsWebUrl);
  login.searchParams.set('next', callback.toString());
  window.location.href = login.toString();
}

/** Setelah keluar: ke halaman login LMS dengan `force=1` agar formulir tampil. */
export function redirectToLmsLoginAfterLogout(): void {
  const login = new URL('/login', config.lmsWebUrl);
  login.searchParams.set('force', '1');
  window.location.href = login.toString();
}
