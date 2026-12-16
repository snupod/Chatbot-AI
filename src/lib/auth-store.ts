import { create } from 'zustand';
import {
  fetchMe,
  loginWithPassword,
  revokeToken,
  type SafeUser,
} from './api.js';
import { clearToken, getToken, setToken } from './token-store.js';
import { useWorkspaceStore } from '../store/workspace-store.js';

interface AuthState {
  user: SafeUser | null;
  status: 'booting' | 'authed' | 'guest';
  login: (email: string, password: string) => Promise<void>;
  clear: () => void;
  boot: () => Promise<boolean>;
  logout: () => Promise<void>;
}

export const useAuthStore = create<AuthState>((set) => ({
  user: null,
  status: 'booting',

  /** Masuk lewat form aplikasi ini: POST /auth/token, simpan token, muat user. */
  login: async (email, password) => {
    const payload = await loginWithPassword(email, password);
    setToken(payload.token);
    set({ user: payload.user, status: 'authed' });
  },

  clear: () => {
    clearToken();
    // Penting: jangan biarkan riwayat chat/usage akun sebelumnya tertinggal di memori.
    useWorkspaceStore.getState().reset();
    set({ user: null, status: 'guest' });
  },

  /**
   * Boot: bila token tersimpan ada, pulihkan sesi dari GET /auth/me.
   * Gagal → bersihkan token & workspace. Kembalikan true bila terautentikasi.
   */
  boot: async () => {
    if (!getToken()) {
      clearToken(); // sekalian bersihkan kunci refresh lama (alur SSO sebelumnya)
      set({ user: null, status: 'guest' });
      return false;
    }
    try {
      const user = await fetchMe();
      set({ user, status: 'authed' });
      return true;
    } catch {
      clearToken();
      useWorkspaceStore.getState().reset();
      set({ user: null, status: 'guest' });
      return false;
    }
  },

  /** Keluar: cabut token di LMS (best-effort), lalu bersihkan storage & workspace lokal. */
  logout: async () => {
    try {
      await revokeToken();
    } catch {
      /* tetap bersihkan lokal walau server gagal */
    }
    clearToken();
    useWorkspaceStore.getState().reset();
    set({ user: null, status: 'guest' });
  },
}));
