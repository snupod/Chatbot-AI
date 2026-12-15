import { useEffect, useRef, useState } from 'react';
import { useNavigate, useSearchParams } from 'react-router';
import { useAuthStore, redirectToLmsLogin } from '../lib/auth-store.js';
import { useWorkspaceStore } from '../store/workspace-store.js';
import { completeSsoCallback, safeReturnPath } from '../lib/sso-callback.js';

/**
 * Titik kembali dari LMS: menukar token SSO menjadi sesi aplikasi,
 * lalu masuk ke workspace. Kegagalan berhenti di sini sampai pengguna mencoba lagi.
 */
export function SsoCallback() {
  const [params] = useSearchParams();
  const navigate = useNavigate();
  const exchange = useAuthStore((s) => s.exchange);
  const loadSessions = useWorkspaceStore((s) => s.loadSessions);
  const refreshUsage = useWorkspaceStore((s) => s.refreshUsage);
  const [state, setState] = useState<'working' | 'error'>('working');
  const started = useRef(false);

  useEffect(() => {
    if (started.current) return;
    started.current = true;
    void completeSsoCallback(params, {
      exchange,
      loadSessions,
      refreshUsage,
      navigate: (path) => navigate(path, { replace: true }),
      fail: () => setState('error'),
      removeToken: () => {
        const clean = new URL(window.location.href);
        clean.searchParams.delete('token');
        window.history.replaceState(window.history.state, '', `${clean.pathname}${clean.search}${clean.hash}`);
      },
    });
  }, [params, exchange, navigate, loadSessions, refreshUsage]);

  return (
    <div className="fullscreen-center">
      <div className="card">
        <img src="/logo.png" alt="Arjuna Insight" className="mark mark-logo" />
        {state === 'working' ? (
          <>
            <h2>Menyiapkan workspace…</h2>
            <p>Menghubungkan sesi Arjuna Insight dengan AI Tools.</p>
          </>
        ) : (
          <>
            <h2>Sesi tidak dapat ditukar</h2>
            <p>
              Token SSO tidak valid atau kadaluarsa. Masuk kembali melalui LMS
              untuk melanjutkan.
            </p>
            <button
              className="plan-action-btn primary"
              onClick={() =>
                redirectToLmsLogin(
                  safeReturnPath(params.get('return')),
                )
              }
            >
              Masuk via LMS
            </button>
          </>
        )}
      </div>
    </div>
  );
}
