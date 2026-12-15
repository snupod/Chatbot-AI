import { useEffect, useRef, useState } from 'react';
import { Route, Routes } from 'react-router';
import { useAuthStore } from './lib/auth-store.js';
import { Sidebar } from './components/Sidebar.js';
import { Thread } from './components/Thread.js';
import { Composer } from './components/Composer.js';
import { SettingsModal } from './components/SettingsModal.js';
import { Toasts } from './components/Toasts.js';
import { SsoCallback } from './pages/SsoCallback.js';
import { BillingFinish } from './pages/BillingFinish.js';
import { UpgradePage } from './pages/UpgradePage.js';
import { useWorkspaceStore } from './store/workspace-store.js';
import { usePrefsStore } from './lib/prefs-store.js';
import { ThemeToggle } from './components/ThemeToggle.js';

export default function App() {
  const status = useAuthStore((s) => s.status);
  const boot = useAuthStore((s) => s.boot);
  const bootTask = useRef<Promise<boolean> | null>(null);
  const [booted, setBooted] = useState(false);
  const [sidebarOpen, setSidebarOpen] = useState(() =>
    typeof window !== 'undefined' ? window.innerWidth > 900 : true,
  );
  const loadSessions = useWorkspaceStore((s) => s.loadSessions);
  const refreshUsage = useWorkspaceStore((s) => s.refreshUsage);
  const setSettingsOpen = useWorkspaceStore((s) => s.setSettingsOpen);

  const toggleSidebar = () => setSidebarOpen((v) => !v);
  const theme = usePrefsStore((s) => s.theme);

  // Terapkan tema ke <html> untuk seluruh stylesheet.
  useEffect(() => {
    document.documentElement.dataset.theme = theme;
  }, [theme]);

  // Pintasan: Ctrl+Shift+, Pengaturan (authed). Ctrl/Cmd+B, toggle sidebar.
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if ((e.ctrlKey || e.metaKey) && !e.shiftKey && e.key.toLowerCase() === 'b') {
        e.preventDefault();
        setSidebarOpen((v) => !v);
        return;
      }
      if (status !== 'authed') return;
      if (e.ctrlKey && e.shiftKey && e.key === ',') {
        e.preventDefault();
        setSettingsOpen(true);
      }
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [setSettingsOpen, status]);

  // Terapkan preferensi tampilan (ukuran teks, lebar, gerakan) ke dokumen.
  const fontSize = usePrefsStore((s) => s.fontSize);
  const width = usePrefsStore((s) => s.width);
  const motion = usePrefsStore((s) => s.motion);

  useEffect(() => {
    const root = document.documentElement;
    const sizes = { small: '13px', medium: '14px', large: '15.5px' } as const;
    const widths = { narrow: '640px', medium: '850px', wide: '1050px' } as const;
    root.style.setProperty('--chat-font-size', sizes[fontSize]);
    root.style.setProperty('--thread-max-width', widths[width]);
    root.classList.toggle('motion-reduced', motion === 'reduced');
    root.classList.toggle('motion-off', motion === 'off');
  }, [fontSize, width, motion]);

  useEffect(() => {
    // Deep-link tool opsional, mis. ?tool=medical (dibuka dari menu Produk LMS).
    if (window.location.pathname === '/callback') {
      // SSO owns authentication on this route; don't race it with an old refresh.
      useAuthStore.getState().clear();
      setBooted(true);
      return;
    }
    const toolParam = new URLSearchParams(window.location.search).get('tool');
    if (toolParam === 'documents' || toolParam === 'medical') {
      useWorkspaceStore.getState().setTool(toolParam);
    }

    (bootTask.current ??= boot())
      .then((authed) => {
        if (authed) {
          void Promise.all([loadSessions(), refreshUsage()]);
        } else {
          // Pastikan tidak ada sisa riwayat/usage akun sebelumnya di memori.
          useWorkspaceStore.getState().reset();
        }
        // Tamu (tanpa login): boleh masuk dengan batasan, tanpa redirect paksa.
      })
      .finally(() => setBooted(true));
  }, [boot, loadSessions, refreshUsage]);

  if (!booted || status === 'booting') {
    return (
      <div className="fullscreen-center">
        <div className="card">
          <img src="/logo.png" alt="Arjuna Insight" className="mark mark-logo" />
          <h2>Menyalakan workspace…</h2>
          <p>Menghubungkan ke Arjuna Insight.</p>
        </div>
      </div>
    );
  }

  return (
    <>
      <Routes>
        <Route
          path="/"
          element={
            <div className={`layout${sidebarOpen ? '' : ' sidebar-collapsed'}`}>
              <Sidebar open={sidebarOpen} onToggle={toggleSidebar} />
              <main className="main">
                {!sidebarOpen && (
                  <button
                    type="button"
                    className="sidebar-trigger floating"
                    aria-label="Buka sidebar"
                    title="Buka sidebar (Ctrl+B)"
                    onClick={toggleSidebar}
                  >
                    <svg
                      viewBox="0 0 24 24"
                      width="18"
                      height="18"
                      fill="none"
                      stroke="currentColor"
                      strokeWidth="1.6"
                      strokeLinecap="round"
                      strokeLinejoin="round"
                      aria-hidden="true"
                    >
                      <rect x="3" y="4" width="18" height="16" rx="3" />
                      <line x1="9.5" y1="4" x2="9.5" y2="20" />
                    </svg>
                  </button>
                )}
                <Thread />
                <Composer />
                <ThemeToggle />
              </main>
            </div>
          }
        />
        <Route path="/callback" element={<SsoCallback />} />
        <Route path="/billing/finish" element={<BillingFinish />} />
        <Route path="/upgrade" element={<UpgradePage />} />
      </Routes>
      <SettingsModal />
      <Toasts />
    </>
  );
}
