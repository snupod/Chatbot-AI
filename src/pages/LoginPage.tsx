import { useEffect, useState, type FormEvent } from 'react';
import { Link, useNavigate, useSearchParams } from 'react-router';
import { useAuthStore } from '../lib/auth-store.js';
import { lmsRegisterUrl } from '../lib/config.js';
import { useWorkspaceStore } from '../store/workspace-store.js';

/** Tujuan sesudah login hanya boleh rute lokal; /login & /callback (lama) selalu ke /. */
function safeNext(value: string | null): string {
  if (!value?.startsWith('/') || value.startsWith('//') || value.startsWith('/\\')) return '/';
  try {
    const target = new URL(value, 'https://login.invalid');
    if (
      target.origin !== 'https://login.invalid' ||
      target.pathname === '/login' ||
      /^\/callback(?:\/|$)/.test(target.pathname)
    ) {
      return '/';
    }
    return `${target.pathname}${target.search}${target.hash}`;
  } catch {
    return '/';
  }
}

function serverErrorMessage(e: unknown): string {
  const resp = (e as { response?: { status?: number; data?: { message?: string; error?: string } } })
    ?.response;
  if (resp?.data?.message) return resp.data.message;
  if (resp?.data?.error) return resp.data.error;
  if (resp?.status === 401) return 'Email atau kata sandi salah.';
  return 'Tidak dapat terhubung ke LMS. Coba lagi beberapa saat.';
}

/**
 * Form login milik aplikasi ini (bukan redirect ke LMS):
 * email + password → POST /auth/token → simpan token → muat sesi & usage.
 * Registrasi akun baru hanya lewat tautan LMS.
 */
export function LoginPage() {
  const [params] = useSearchParams();
  const navigate = useNavigate();
  const status = useAuthStore((s) => s.status);
  const login = useAuthStore((s) => s.login);
  const loadSessions = useWorkspaceStore((s) => s.loadSessions);
  const refreshUsage = useWorkspaceStore((s) => s.refreshUsage);
  const [email, setEmail] = useState('');
  const [password, setPassword] = useState('');
  const [error, setError] = useState('');
  const [submitting, setSubmitting] = useState(false);

  // Sudah masuk (mis. tautan lama ke /login): langsung ke workspace.
  useEffect(() => {
    if (status === 'authed') navigate(safeNext(params.get('next')), { replace: true });
  }, [status, navigate, params]);

  const onSubmit = async (e: FormEvent) => {
    e.preventDefault();
    const cleanEmail = email.trim();
    if (!cleanEmail) return setError('Email wajib diisi.');
    if (!/^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(cleanEmail)) {
      return setError('Format email tidak valid.');
    }
    if (!password) return setError('Kata sandi wajib diisi.');
    setError('');
    setSubmitting(true);
    try {
      await login(cleanEmail, password);
      await Promise.all([loadSessions(), refreshUsage()]);
      navigate(safeNext(params.get('next')), { replace: true });
    } catch (err) {
      setError(serverErrorMessage(err));
    } finally {
      setSubmitting(false);
    }
  };

  return (
    <div className="fullscreen-center">
      <div className="card login-card">
        <img src="/logo.png" alt="Arjuna Insight" className="mark mark-logo" />
        <h2>Masuk ke Arjuna Insight AI</h2>
        <p>Pakai akun LMS Anda untuk menyimpan riwayat, kuota, dan paket.</p>
        <form className="login-form" onSubmit={(e) => void onSubmit(e)} noValidate>
          <label className="login-field">
            <span>Email</span>
            <input
              type="email"
              autoComplete="email"
              value={email}
              onChange={(e) => setEmail(e.target.value)}
              disabled={submitting}
              placeholder="nama@klinik.id"
            />
          </label>
          <label className="login-field">
            <span>Kata sandi</span>
            <input
              type="password"
              autoComplete="current-password"
              value={password}
              onChange={(e) => setPassword(e.target.value)}
              disabled={submitting}
              placeholder="Kata sandi akun LMS"
            />
          </label>
          {error && (
            <p className="form-error" role="alert" style={{ margin: 0 }}>
              {error}
            </p>
          )}
          <button
            type="submit"
            className="plan-action-btn primary"
            disabled={submitting}
          >
            {submitting ? 'Memproses…' : 'Masuk'}
          </button>
        </form>
        <p className="login-register">
          Belum punya akun?{' '}
          <a href={lmsRegisterUrl()} target="_blank" rel="noreferrer">
            Buat akun di LMS
          </a>
        </p>
        <p className="login-back">
          <Link to="/">← Kembali ke workspace</Link>
        </p>
      </div>
    </div>
  );
}
