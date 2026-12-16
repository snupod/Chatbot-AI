import { useEffect, useRef, useState } from 'react';
import { useNavigate } from 'react-router';
import { useAuthStore } from '../lib/auth-store.js';
import { config } from '../lib/config.js';
import { formatIDR } from '../lib/format.js';
import { useWorkspaceStore } from '../store/workspace-store.js';
import { Hint } from './Hint.js';

const ROLE_LABELS: Record<string, string> = {
  student: 'Siswa',
  mentor: 'Mentor',
  admin: 'Admin',
};

/**
 * Chip akun di dasar sidebar + menu popover (gaya aplikasi desktop).
 * Mode tamu: akses terbatas, tawarkan masuk.
 */
export function AccountMenu({ rail = false }: { rail?: boolean }) {
  const user = useAuthStore((s) => s.user);
  const status = useAuthStore((s) => s.status);
  const logout = useAuthStore((s) => s.logout);
  const usage = useWorkspaceStore((s) => s.usage);
  const setSettingsOpen = useWorkspaceStore((s) => s.setSettingsOpen);
  const navigate = useNavigate();
  const [open, setOpen] = useState(false);
  const wrapRef = useRef<HTMLDivElement>(null);

  const isGuest = status !== 'authed' || !user;
  const isPro = usage?.plan === 'pro';
  const balance = usage?.balance ?? usage?.credits ?? 0;
  const currency = usage?.pricing?.currency ?? 'IDR';
  const fmtBalance = (n: number) =>
    currency === 'IDR'
      ? formatIDR(n)
      : `${currency} ${n.toLocaleString('id-ID', { maximumFractionDigits: 4 })}`;

  // Tutup menu saat klik di luar atau ESC.
  useEffect(() => {
    if (!open) return;
    const onDown = (e: MouseEvent) => {
      if (!wrapRef.current?.contains(e.target as Node)) setOpen(false);
    };
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') setOpen(false);
    };
    document.addEventListener('mousedown', onDown);
    document.addEventListener('keydown', onKey);
    return () => {
      document.removeEventListener('mousedown', onDown);
      document.removeEventListener('keydown', onKey);
    };
  }, [open]);

  const closeSidebar = () => {
    document.getElementById('sidebar')?.classList.remove('open');
  };

  const doLogout = () => {
    setOpen(false);
    closeSidebar();
    void logout().then(() => navigate('/login', { replace: true }));
  };

  const doLogin = () => {
    setOpen(false);
    closeSidebar();
    navigate('/login');
  };

  return (
    <div className="acct-wrap" ref={wrapRef}>
      {open && (
        <div className="acct-menu" role="menu">
          <div className="acct-menu-head" title={user?.email ?? ''}>
            {user
              ? `${user.email} · Saldo ${fmtBalance(balance)}`
              : 'Mode tamu (belum masuk)'}
          </div>
          {!isGuest && (
            <button
              type="button"
              className="acct-item"
              role="menuitem"
              onClick={() => {
                setOpen(false);
                closeSidebar();
                setSettingsOpen(true);
              }}
            >
              <span className="acct-ico">⚙</span>
              <span>Pengaturan</span>
              <kbd className="acct-kbd">Ctrl+Shift+,</kbd>
            </button>
          )}
          <a
            className="acct-item"
            role="menuitem"
            href={`${config.lmsWebUrl}/hubungi-kami`}
            target="_blank"
            rel="noreferrer"
            onClick={() => setOpen(false)}
          >
            <span className="acct-ico">?</span>
            <span>Bantuan</span>
          </a>
          {!isGuest && (
            <button
              type="button"
              className="acct-item"
              role="menuitem"
              onClick={() => {
                setOpen(false);
                closeSidebar();
                navigate('/upgrade');
              }}
            >
              <span className="acct-ico">▤</span>
              <span>Billing &amp; Top-up</span>
            </button>
          )}
          {!isGuest && (
            <a
              className="acct-item"
              role="menuitem"
              href={`${config.lmsWebUrl}/profil`}
              target="_blank"
              rel="noreferrer"
              onClick={() => setOpen(false)}
              title="Profil, kata sandi, dan langganan dikelola di LMS"
            >
              <span className="acct-ico">↗</span>
              <span>Kelola akun di LMS</span>
            </a>
          )}
          <div className="acct-sep" />
          {isGuest ? (
            <button type="button" className="acct-item" role="menuitem" onClick={doLogin}>
              <span className="acct-ico">→</span>
              <span>Masuk untuk fitur lengkap</span>
            </button>
          ) : (
            <button type="button" className="acct-item acct-item-out" role="menuitem" onClick={doLogout}>
              <span className="acct-ico">⏻</span>
              <span>Keluar</span>
            </button>
          )}
        </div>
      )}
      {isGuest ? (
        <Hint label="Masuk" enabled={rail}>
        <button type="button" className="login-btn" onClick={doLogin}>
          Masuk
        </button>
        </Hint>
      ) : (
        <Hint label={user?.name ?? 'Akun'} enabled={rail}>
        <button
          type="button"
          className="acct-chip"
          aria-haspopup="menu"
          aria-expanded={open}
          onClick={() => setOpen((v) => !v)}
        >
          <span className="avatar">{user?.name?.trim().charAt(0).toUpperCase() ?? 'T'}</span>
          <span className="acct-chip-text">
            <strong>{user?.name ?? 'Tamu'}</strong>
            <small>{`${isPro ? 'Pro' : 'Free'} · ${ROLE_LABELS[user?.role ?? ''] ?? user?.role ?? '—'}`}</small>
          </span>
          <span className="acct-chev">⌄</span>
        </button>
        </Hint>
      )}
    </div>
  );
}
