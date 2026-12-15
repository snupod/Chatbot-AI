import { usePrefsStore } from '../lib/prefs-store.js';

/**
 * Tombol bulat di pojok bawah untuk ganti tema gelap/terang.
 * Ikon matahari tampil saat gelap (klik → terang), bulan saat terang (klik → gelap).
 */
export function ThemeToggle() {
  const theme = usePrefsStore((s) => s.theme);
  const set = usePrefsStore((s) => s.set);
  const isDark = theme === 'dark';

  return (
    <button
      type="button"
      className="theme-toggle"
      aria-label={isDark ? 'Ganti ke mode terang' : 'Ganti ke mode gelap'}
      title={isDark ? 'Mode terang' : 'Mode gelap'}
      onClick={() => set({ theme: isDark ? 'light' : 'dark' })}
    >
      {isDark ? (
        <svg
          viewBox="0 0 24 24"
          width="18"
          height="18"
          fill="none"
          stroke="currentColor"
          strokeWidth="1.8"
          strokeLinecap="round"
          strokeLinejoin="round"
          aria-hidden="true"
        >
          <circle cx="12" cy="12" r="4" />
          <line x1="12" y1="2.5" x2="12" y2="4.5" />
          <line x1="12" y1="19.5" x2="12" y2="21.5" />
          <line x1="2.5" y1="12" x2="4.5" y2="12" />
          <line x1="19.5" y1="12" x2="21.5" y2="12" />
          <line x1="5.3" y1="5.3" x2="6.7" y2="6.7" />
          <line x1="17.3" y1="17.3" x2="18.7" y2="18.7" />
          <line x1="5.3" y1="18.7" x2="6.7" y2="17.3" />
          <line x1="17.3" y1="6.7" x2="18.7" y2="5.3" />
        </svg>
      ) : (
        <svg
          viewBox="0 0 24 24"
          width="18"
          height="18"
          fill="none"
          stroke="currentColor"
          strokeWidth="1.8"
          strokeLinecap="round"
          strokeLinejoin="round"
          aria-hidden="true"
        >
          <path d="M21 12.8A8.5 8.5 0 1 1 11.2 3a6.6 6.6 0 0 0 9.8 9.8z" />
        </svg>
      )}
    </button>
  );
}
