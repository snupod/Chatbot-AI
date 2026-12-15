import { create } from 'zustand';

/**
 * Preferensi tampilan lokal (localStorage): ukuran teks, lebar transkrip,
 * gerakan (animasi), dan notifikasi respons selesai.
 */

export type ThemePref = 'dark' | 'light';
export type ChatFontSize = 'small' | 'medium' | 'large';
export type TranscriptWidth = 'narrow' | 'medium' | 'wide';
export type MotionPref = 'full' | 'reduced' | 'off';

interface PrefsState {
  fontSize: ChatFontSize;
  width: TranscriptWidth;
  motion: MotionPref;
  notifyOnComplete: boolean;
  theme: ThemePref;
  set: (patch: Partial<Omit<PrefsState, 'set'>>) => void;
}

const KEY = 'aitools_prefs';

const DEFAULTS = {
  fontSize: 'medium',
  width: 'medium',
  motion: 'full',
  notifyOnComplete: true,
  theme: 'dark',
} as const;

type PrefsData = Omit<PrefsState, 'set'>;

function load(): PrefsData {
  try {
    const raw = localStorage.getItem(KEY);
    if (raw) return { ...DEFAULTS, ...(JSON.parse(raw) as Partial<PrefsData>) };
  } catch {
    /* abaikan data rusak */
  }
  return DEFAULTS;
}

export const usePrefsStore = create<PrefsState>((set, get) => ({
  ...load(),
  set: (patch) => {
    set(patch);
    const { fontSize, width, motion, notifyOnComplete, theme } = get();
    try {
      localStorage.setItem(
        KEY,
        JSON.stringify({ fontSize, width, motion, notifyOnComplete, theme }),
      );
    } catch {
      /* penyimpanan penuh — abaikan */
    }
  },
}));
