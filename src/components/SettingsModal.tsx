import { Fragment, useEffect, useMemo, useRef, useState } from 'react';
import { useNavigate } from 'react-router';
import { useAuthStore } from '../lib/auth-store.js';
import { config } from '../lib/config.js';
import { formatIDR } from '../lib/format.js';
import { listOrders, type AiOrder } from '../lib/api.js';
import {
  usePrefsStore,
  type ChatFontSize,
  type TranscriptWidth,
  type MotionPref,
} from '../lib/prefs-store.js';
import { toast } from '../lib/toast.js';
import { useWorkspaceStore } from '../store/workspace-store.js';

type SectionId = 'umum' | 'akun' | 'penagihan' | 'privasi';

interface NavItem {
  id: SectionId;
  icon: string;
  label: string;
}

interface NavGroup {
  group: string;
  items: NavItem[];
}

const NAV: NavGroup[] = [
  {
    group: 'Preferensi',
    items: [
      { id: 'umum', icon: '⚙', label: 'Umum' },
      { id: 'akun', icon: '◉', label: 'Akun' },
      { id: 'penagihan', icon: '▤', label: 'Penagihan' },
      { id: 'privasi', icon: '◈', label: 'Privasi' },
    ],
  },
];

const ROLE_LABELS: Record<string, string> = {
  student: 'Siswa',
  mentor: 'Mentor',
  admin: 'Admin',
};

const FONT_OPTIONS: Array<[ChatFontSize, string]> = [
  ['small', 'Kecil'],
  ['medium', 'Sedang'],
  ['large', 'Besar'],
];

const WIDTH_OPTIONS: Array<[TranscriptWidth, string]> = [
  ['narrow', 'Sempit'],
  ['medium', 'Sedang'],
  ['wide', 'Lebar'],
];

const MOTION_OPTIONS: Array<[MotionPref, string]> = [
  ['full', 'Penuh'],
  ['reduced', 'Dikurangi'],
  ['off', 'Mati'],
];

const SHARED_FEATURES = [
  'Dua AI tool: Persiapan Dokumen Akreditasi & Audit Rekam Medis',
  'Riwayat percakapan tersimpan di server mengikuti akun LMS',
  'Lampiran PDF, gambar, dan teks',
  'Pembayaran aman via Midtrans melalui LMS',
];

const STATUS_LABEL: Record<string, string> = {
  settlement: 'Lunas',
  pending: 'Menunggu',
  expire: 'Kedaluwarsa',
  cancel: 'Dibatalkan',
  deny: 'Ditolak',
  refund: 'Dikembalikan',
};

const fmtDate = (iso?: string): string => {
  if (!iso) return '—';
  const d = new Date(iso);
  return Number.isNaN(d.getTime())
    ? '—'
    : d.toLocaleDateString('id-ID', {
      day: '2-digit',
      month: 'short',
      year: 'numeric',
    });
};

/**
 * Modal "Pengaturan" dengan navigasi kiri (bisa dicari) dan panel kanan,
 * meniru pola pengaturan aplikasi desktop.
 */
export function SettingsModal() {
  const open = useWorkspaceStore((s) => s.settingsOpen);
  const setOpen = useWorkspaceStore((s) => s.setSettingsOpen);
  const usage = useWorkspaceStore((s) => s.usage);
  const refreshUsage = useWorkspaceStore((s) => s.refreshUsage);
  const user = useAuthStore((s) => s.user);
  const authStatus = useAuthStore((s) => s.status);
  const isGuest = authStatus !== 'authed' || !user;
  const navigate = useNavigate();

  const fontSize = usePrefsStore((s) => s.fontSize);
  const width = usePrefsStore((s) => s.width);
  const motion = usePrefsStore((s) => s.motion);
  const notifyOnComplete = usePrefsStore((s) => s.notifyOnComplete);
  const setPrefs = usePrefsStore((s) => s.set);

  const dialogRef = useRef<HTMLDialogElement>(null);
  const [section, setSection] = useState<SectionId>('umum');
  const [query, setQuery] = useState('');
  const [orders, setOrders] = useState<AiOrder[] | null>(null);
  const [expandedOrder, setExpandedOrder] = useState(-1);

  useEffect(() => {
    if (open) {
      setQuery('');
      if (!isGuest) void refreshUsage();
      dialogRef.current?.showModal();
    } else {
      dialogRef.current?.close();
    }
  }, [open, refreshUsage, isGuest]);

  // Muat riwayat pesanan saat panel Penagihan dibuka.
  useEffect(() => {
    if (!open || section !== 'penagihan') return;
    if (isGuest) {
      setOrders([]);
      return;
    }
    let alive = true;
    setOrders(null);
    setExpandedOrder(-1);
    listOrders()
      .then((items) => {
        if (alive) setOrders(items);
      })
      .catch(() => {
        if (alive) setOrders([]);
      });
    return () => {
      alive = false;
    };
  }, [open, section, isGuest]);

  // Sinkron saat dialog ditutup lewat ESC / tombol ✕.
  useEffect(() => {
    const el = dialogRef.current;
    if (!el) return;
    const onClose = () => setOpen(false);
    el.addEventListener('close', onClose);
    return () => el.removeEventListener('close', onClose);
  }, [setOpen]);

  const groups = useMemo(() => {
    const q = query.trim().toLowerCase();
    if (!q) return NAV;
    return NAV.map((g) => ({
      ...g,
      items: g.items.filter((i) => i.label.toLowerCase().includes(q)),
    })).filter((g) => g.items.length > 0);
  }, [query]);

  const isPro = usage?.plan === 'pro';
  const features = isPro
    ? ['Tanpa batas pesan selama langganan aktif', ...SHARED_FEATURES]
    : [`${usage?.free.limit ?? 20} pesan gratis setiap hari`, ...SHARED_FEATURES];

  return (
    <dialog ref={dialogRef} id="settingsDialog" className="settings-dialog">
      <div className="settings">
        <div className="settings-head">
          <h2>Pengaturan</h2>
          <button aria-label="Tutup" onClick={() => setOpen(false)}>
            ✕
          </button>
        </div>
        <div className="settings-body">
          <aside className="settings-nav">
            <div className="settings-search">
              <span className="settings-search-ico">⌕</span>
              <input
                value={query}
                onChange={(e) => setQuery(e.target.value)}
                placeholder="Cari"
                aria-label="Cari pengaturan"
              />
            </div>
            {groups.map((g) => (
              <div key={g.group} className="settings-group">
                <div className="settings-group-label">{g.group}</div>
                {g.items.map((item) => (
                  <button
                    key={item.id}
                    type="button"
                    className={`settings-nav-item${section === item.id ? ' active' : ''}`}
                    onClick={() => setSection(item.id)}
                  >
                    <span className="acct-ico">{item.icon}</span>
                    <span>{item.label}</span>
                  </button>
                ))}
              </div>
            ))}
            {groups.length === 0 && (
              <div className="settings-group-label">Tidak ada hasil</div>
            )}
            <div className="settings-group">
              <div className="settings-group-label">Platform</div>
              <a
                className="settings-nav-item"
                href={config.lmsWebUrl}
                target="_blank"
                rel="noreferrer"
              >
                <span className="acct-ico">↗</span>
                <span>Kelola akun di LMS</span>
              </a>
            </div>
          </aside>

          <section className="settings-pane">
            {section === 'umum' && (
              <>
                <h3 className="set-title">Tampilan</h3>
                <div className="set-row">
                  <span className="set-label">Tema</span>
                  <span className="set-pills">
                    <button
                      type="button"
                      className="set-pill"
                      title="Sistem"
                      onClick={() => toast('Saat ini tersedia tema Gelap.')}
                    >
                      🖥
                    </button>
                    <button
                      type="button"
                      className="set-pill"
                      title="Terang"
                      onClick={() => toast('Tema terang akan segera hadir.')}
                    >
                      ☀
                    </button>
                    <button type="button" className="set-pill active" title="Gelap">
                      🌙
                    </button>
                  </span>
                </div>
                <div className="set-row">
                  <span className="set-label">Ukuran teks percakapan</span>
                  <span className="set-pills">
                    {FONT_OPTIONS.map(([v, label]) => (
                      <button
                        key={v}
                        type="button"
                        className={`set-pill${fontSize === v ? ' active' : ''}`}
                        onClick={() => setPrefs({ fontSize: v })}
                      >
                        {label}
                      </button>
                    ))}
                  </span>
                </div>
                <div className="set-row">
                  <span className="set-label">Lebar transkrip</span>
                  <span className="set-pills">
                    {WIDTH_OPTIONS.map(([v, label]) => (
                      <button
                        key={v}
                        type="button"
                        className={`set-pill${width === v ? ' active' : ''}`}
                        onClick={() => setPrefs({ width: v })}
                      >
                        {label}
                      </button>
                    ))}
                  </span>
                </div>
                <div className="set-row">
                  <span className="set-label">Gerakan</span>
                  <span className="set-pills">
                    {MOTION_OPTIONS.map(([v, label]) => (
                      <button
                        key={v}
                        type="button"
                        className={`set-pill${motion === v ? ' active' : ''}`}
                        onClick={() => setPrefs({ motion: v })}
                      >
                        {label}
                      </button>
                    ))}
                  </span>
                </div>
                <div className="set-row">
                  <span className="set-label">Bahasa antarmuka</span>
                  <span className="set-ctrl set-static">Indonesia</span>
                </div>
                <h3 className="set-title">Notifikasi</h3>
                <div className="set-row set-row-top">
                  <span>
                    <span className="set-label">Respons selesai</span>
                    <small className="set-desc">
                      Dapatkan pemberitahuan saat asisten selesai merespons.
                    </small>
                  </span>
                  <button
                    type="button"
                    role="switch"
                    aria-checked={notifyOnComplete}
                    aria-label="Notifikasi respons selesai"
                    className={`set-switch${notifyOnComplete ? ' on' : ''}`}
                    onClick={() => setPrefs({ notifyOnComplete: !notifyOnComplete })}
                  >
                    <span className="set-switch-knob" />
                  </button>
                </div>
              </>
            )}

            {section === 'akun' && (
              <>
                <h3 className="set-title">Akun</h3>
                {isGuest ? (
                  <>
                    <div className="set-profile">
                      <span className="avatar avatar-lg">T</span>
                      <div>
                        <strong>Tamu</strong>
                        <small>Belum masuk</small>
                      </div>
                    </div>
                    <p className="set-note">
                      Anda sedang menggunakan <strong>mode tamu</strong> (akses terbatas):
                      bisa menjelajah antarmuka dan memilih AI tool, tetapi tidak dapat
                      mengirim pesan, menyimpan riwayat, atau mengelola paket/token tanpa masuk.
                    </p>
                    <div className="set-actions">
                      <button
                        type="button"
                        className="plan-action-btn primary"
                        onClick={() => {
                          setOpen(false);
                          navigate('/login');
                        }}
                      >
                        Masuk
                      </button>
                    </div>
                  </>
                ) : (
                  <>
                    <div className="set-profile">
                      <span className="avatar avatar-lg">
                        {user?.name?.trim().charAt(0).toUpperCase() ?? 'G'}
                      </span>
                      <div>
                        <strong>{user?.name ?? 'Pengunjung'}</strong>
                        <small>{user?.email ?? '—'}</small>
                        <small>{ROLE_LABELS[user?.role ?? ''] ?? ''}</small>
                      </div>
                    </div>
                    <div className="set-row">
                      <span className="set-label">Paket saat ini</span>
                      <span className="set-ctrl set-static">
                        {isPro ? 'Pro' : 'Free'}
                        {isPro && usage?.pro.expiresAt
                          ? ` · s.d. ${new Date(usage.pro.expiresAt).toLocaleDateString('id-ID')}`
                          : ''}
                      </span>
                    </div>
                    <div className="set-row">
                      <span className="set-label">Saldo</span>
                      <span className="set-ctrl set-static">
                        {formatIDR(usage?.balance ?? usage?.credits ?? 0)}
                      </span>
                    </div>
                    {usage?.pricing && (
                      <div className="set-row set-row-top">
                        <span>
                          <span className="set-label">Tarif per 1M token</span>
                          <small className="set-desc">
                            Input {formatIDR(usage.pricing.inputPer1M)} · Output{' '}
                            {formatIDR(usage.pricing.outputPer1M)} · Cache{' '}
                            {formatIDR(usage.pricing.cachePer1M)}. Biaya dipotong dari saldo
                            sesuai pemakaian (input/output/cache).
                          </small>
                        </span>
                      </div>
                    )}
                    <div className="set-actions">
                      <a
                        className="ghost-btn"
                        href={config.lmsWebUrl}
                        target="_blank"
                        rel="noreferrer"
                      >
                        Kelola akun di LMS ↗
                      </a>
                    </div>
                    <p className="set-note">
                      Profil, kata sandi, dan detail akun dikelola di LMS Arjuna Insight.
                    </p>
                  </>
                )}
              </>
            )}

            {section === 'penagihan' && (
              <>
                {isGuest ? (
                  <>
                    <h3 className="set-title">Penagihan</h3>
                    <p className="set-note">
                      Masuk untuk melihat paket, kuota, saldo token, riwayat pesanan, dan
                      melakukan pembelian.
                    </p>
                    <div className="set-actions">
                      <button
                        type="button"
                        className="plan-action-btn primary"
                        onClick={() => {
                          setOpen(false);
                          navigate('/login');
                        }}
                      >
                        Masuk
                      </button>
                    </div>
                  </>
                ) : (
                  <>
                    <div className="bill-head">
                      <img src="/logo.png" alt="Arjuna Insight" className="bill-icon bill-logo" />
                      <div className="bill-head-text">
                        <strong>{isPro ? 'Paket Pro' : 'Paket Free'}</strong>
                        <small>
                          {isPro
                            ? usage?.pro.expiresAt
                              ? `Tanpa batas pesan · aktif s.d. ${new Date(usage.pro.expiresAt).toLocaleDateString('id-ID')}`
                              : 'Tanpa batas pesan'
                            : `${usage?.free.limit ?? 20} pesan gratis per hari · sisa hari ini ${usage?.free.remaining ?? '—'}`}
                        </small>
                      </div>
                      <button
                        type="button"
                        className="plan-action-btn primary"
                        onClick={() => {
                          setOpen(false);
                          navigate('/upgrade');
                        }}
                      >
                        {isPro ? 'Perpanjang paket' : 'Tingkatkan paket'}
                      </button>
                    </div>
                    <ul className="set-check">
                      {features.map((f) => (
                        <li key={f}>{f}</li>
                      ))}
                    </ul>
                    <h3 className="set-title">Riwayat pesanan</h3>
                    {orders === null ? (
                      <p className="set-note">Memuat riwayat…</p>
                    ) : orders.length === 0 ? (
                      <p className="set-note">
                        Belum ada transaksi. Pembelian paket atau token akan tercatat di
                        sini.
                      </p>
                    ) : (
                      <div className="orders-wrap">
                        <table className="orders-table">
                          <thead>
                            <tr>
                              <th>Tanggal</th>
                              <th>Total</th>
                              <th>Status</th>
                              <th className="th-action">Tindakan</th>
                            </tr>
                          </thead>
                          <tbody>
                            {orders.map((o, i) => (
                              <Fragment key={o.id}>
                                <tr>
                                  <td>{fmtDate(o.createdAt)}</td>
                                  <td>{formatIDR(o.grossAmount)}</td>
                                  <td>
                                    <span className={`order-status st-${o.status}`}>
                                      {STATUS_LABEL[o.status] ?? o.status}
                                    </span>
                                  </td>
                                  <td className="td-action">
                                    <button
                                      type="button"
                                      className="order-view"
                                      onClick={() =>
                                        setExpandedOrder(expandedOrder === i ? -1 : i)
                                      }
                                    >
                                      {expandedOrder === i ? 'Tutup' : 'Lihat'}
                                    </button>
                                  </td>
                                </tr>
                                {expandedOrder === i && (
                                  <tr className="order-detail-row">
                                    <td colSpan={4}>
                                      <code>{o.orderId}</code>
                                      {' · '}
                                      {o.productId === 'topup_custom'
                                        ? 'Top-up saldo custom'
                                        : o.productId.startsWith('topup')
                                          ? `Top-up saldo (${o.productId})`
                                          : o.productId === 'pro_monthly'
                                            ? 'Pro Bulanan'
                                            : o.productId === 'pro_yearly'
                                              ? 'Pro Tahunan'
                                              : 'Langganan Pro'}
                                      {o.paymentType ? ` · Metode: ${o.paymentType}` : ''}
                                      {o.settledAt ? ` · Diproses ${fmtDate(o.settledAt)}` : ''}
                                    </td>
                                  </tr>
                                )}
                              </Fragment>
                            ))}
                          </tbody>
                        </table>
                      </div>
                    )}
                  </>
                )}
              </>
            )}

            {section === 'privasi' && (
              <>
                <h3 className="set-title">Privasi & keamanan</h3>
                <ul className="set-list">
                  <li>Jangan unggah data pasien asli — gunakan data sintetis atau anonim.</li>
                  <li>Riwayat percakapan tersimpan di server LMS dan terikat pada akun Anda.</li>
                  <li>Sesi masuk memakai token LMS yang tersimpan di perangkat ini; cabut token lewat tombol Keluar.</li>
                  <li>Keluar dari menu akun mengakhiri sesi AI Tools di perangkat ini.</li>
                </ul>
              </>
            )}
          </section>
        </div>
      </div>
    </dialog>
  );
}
