import {
  useEffect,
  useRef,
  useState,
  type FormEvent,
  type KeyboardEvent as ReactKeyboardEvent,
} from 'react';
import { useNavigate } from 'react-router';
import { estimateMinMessageCost } from '../lib/api.js';
import {
  fileIcon,
  fmtSize,
  formatIDR,
} from '../lib/format.js';
import { TOOLS } from '../lib/tools.js';
import { useWorkspaceStore } from '../store/workspace-store.js';
import { useAuthStore } from '../lib/auth-store.js';
import { toastError } from '../lib/toast.js';

const MAX_CHARS = 2400;
const MAX_FILES = 10;
const ACCEPTED = '.pdf,.txt,.docx,.doc,.png,.jpg,.jpeg,.webp';

interface AttachedFile {
  name: string;
  size: number;
}

export function Composer() {
  const tool = useWorkspaceStore((s) => s.tool);
  const sending = useWorkspaceStore((s) => s.sending);
  const streaming = useWorkspaceStore((s) => s.streaming);
  const usage = useWorkspaceStore((s) => s.usage);
  const quotaBlocked = useWorkspaceStore((s) => s.quotaBlocked);
  const quotaModalSignal = useWorkspaceStore((s) => s.quotaModalSignal);
  const blockInfo = useWorkspaceStore((s) => s.blockInfo);
  const sendStreamed = useWorkspaceStore((s) => s.sendStreamed);
  const sendGuest = useWorkspaceStore((s) => s.sendGuest);
  const stopStream = useWorkspaceStore((s) => s.stopStream);
  const authStatus = useAuthStore((s) => s.status);
  const isGuest = authStatus !== 'authed';
  const navigate = useNavigate();
  const [value, setValue] = useState('');
  const [files, setFiles] = useState<AttachedFile[]>([]);
  const [expanded, setExpanded] = useState(false);
  /** True saat isi textarea membungkus >= 2 baris — menampilkan tombol perluas. */
  const [multi, setMulti] = useState(false);
  const [upgradePromptOpen, setUpgradePromptOpen] = useState(false);
  const [upgradePromptDismissed, setUpgradePromptDismissed] = useState(false);
  const [loginPromptOpen, setLoginPromptOpen] = useState(false);
  const taRef = useRef<HTMLTextAreaElement>(null);
  const fileRef = useRef<HTMLInputElement>(null);

  // Dengarkan saran dari welcome cards.
  useEffect(() => {
    const onSuggest = (e: Event) => {
      const text = (e as CustomEvent<string>).detail;
      setValue(text.slice(0, MAX_CHARS));
      taRef.current?.focus();
    };
    window.addEventListener('aitools:suggest', onSuggest);
    return () => window.removeEventListener('aitools:suggest', onSuggest);
  }, []);

  // Auto-resize textarea (kecuali saat expanded).
  useEffect(() => {
    const ta = taRef.current;
    if (!ta || expanded) return;
    ta.style.height = 'auto';
    const maxH = 240;
    const h = Math.min(ta.scrollHeight, maxH);
    ta.style.height = `${h}px`;
    ta.classList.toggle('scrollable', ta.scrollHeight > maxH);
    // Satu baris ≈ 34px, dua baris ≈ 58px, tiga baris ≈ 82px (tinggi scroll termasuk padding).
    // Tombol perluas baru muncul saat isi mencapai >= 3 baris agar tak berebut ruang dengan tombol kirim.
    setMulti(ta.scrollHeight > 62);
  }, [value, expanded]);

  // Tutup dropdown tool & ESC untuk collapse.
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') {
        if (expanded) setExpanded(false);
        window.dispatchEvent(new CustomEvent('aitools:close-dropdown'));
      }
    };
    document.addEventListener('keydown', onKey);
    return () => document.removeEventListener('keydown', onKey);
  }, [expanded]);

  const canSend =
    (value.trim().length > 0 || files.length > 0) && !sending && !streaming;

  const balance = usage?.balance ?? usage?.credits ?? 0;
  const minCost = estimateMinMessageCost(usage?.pricing);
  const blocked =
    !isGuest && (quotaBlocked || (!!usage && !usage.canUse));
  const blockReason: 'free_limit_reached' | 'insufficient_balance' =
    blockInfo?.reason ??
    usage?.blockReason ??
    (balance > 0 ? 'insufficient_balance' : 'free_limit_reached');
  const usingBalance =
    !isGuest &&
    !blocked &&
    usage?.plan !== 'pro' &&
    !!usage &&
    usage.free.remaining === 0 &&
    balance >= minCost;

  // Tampilkan modal upgrade otomatis saat kuota/saldo habis (pengguna masuk).
  useEffect(() => {
    if (blocked && !upgradePromptDismissed) setUpgradePromptOpen(true);
    if (!blocked) {
      setUpgradePromptOpen(false);
      setUpgradePromptDismissed(false);
    }
  }, [blocked, upgradePromptDismissed]);

  // Buka kembali modal bila pengguna mencoba kirim pesan dan ditolak (signal naik).
  useEffect(() => {
    if (quotaModalSignal > 0 && !isGuest) {
      setUpgradePromptDismissed(false);
      setUpgradePromptOpen(true);
    }
  }, [quotaModalSignal, isGuest]);

  const onSubmit = async (e: FormEvent) => {
    e.preventDefault();
    if (!canSend) return;
    if (isGuest) {
      // Tamu: beri kesempatan mencoba beberapa kali sebelum diminta masuk.
      const text = value.trim();
      const prevValue = value;
      const prevFiles = files;
      const attachments = files.map((f) => ({ name: f.name, size: f.size }));
      setValue('');
      setFiles([]);
      if (fileRef.current) fileRef.current.value = '';
      try {
        const ok = await sendGuest(text, attachments);
        if (!ok) {
          // Kuota coba tamu di browser habis → ajak masuk.
          setValue(prevValue);
          setFiles(prevFiles);
          setLoginPromptOpen(true);
        }
      } catch (e) {
        setValue(prevValue);
        setFiles(prevFiles);
        const status = (e as { response?: { status?: number } })?.response?.status;
        if (status === 503) {
          // Layanan AI eksternal mati — bukan soal login; jangan buka modal masuk.
          toastError('Layanan AI sedang tidak tersedia. Silakan coba lagi beberapa saat.');
        } else {
          setLoginPromptOpen(true);
        }
      }
      return;
    }
    if (blocked) {
      setUpgradePromptDismissed(false);
      setUpgradePromptOpen(true);
      return;
    }
    const text = value.trim();
    const prevValue = value;
    const prevFiles = files;
    const attachments = files.map((f) => ({ name: f.name, size: f.size }));
    setValue('');
    setFiles([]);
    if (fileRef.current) fileRef.current.value = '';
    const ok = await sendStreamed(text, attachments);
    if (!ok && !streaming) {
      // Kembalikan input & lampiran bila gagal terkirim agar pengguna tidak kehilangan teks.
      setValue(prevValue);
      setFiles(prevFiles);
    }
  };

  const onKeyDown = (e: ReactKeyboardEvent<HTMLTextAreaElement>) => {
    if (e.key === 'Enter' && !e.shiftKey) {
      e.preventDefault();
      void onSubmit(e as unknown as FormEvent);
    }
  };

  const onFileChange = () => {
    const incoming = Array.from(fileRef.current?.files ?? []);
    setFiles((prev) => {
      const merged = [...prev];
      for (const f of incoming) {
        if (!merged.some((x) => x.name === f.name && x.size === f.size)) {
          merged.push({ name: f.name, size: f.size });
        }
      }
      if (merged.length > MAX_FILES) {
        toastError(`Maksimal ${MAX_FILES} lampiran`);
        return merged.slice(0, MAX_FILES);
      }
      return merged;
    });
    if (fileRef.current) fileRef.current.value = '';
  };

  return (
    <div className="composer-outer">
      <div className="disclaimer">
        Jawaban dihasilkan layanan AI eksternal dan wajib divalidasi
        dokter/tenaga medis. Jangan unggah informasi pasien sensitif.
      </div>
      {blocked && (
        <div
          className="composer-limit-banner"
          role="status"
          aria-live="polite"
          data-testid="limit-banner"
        >
          <div className="composer-limit-info">
            <strong>
              {blockReason === 'insufficient_balance'
                ? `Saldo tidak mencukupi (${formatIDR(balance)})`
                : `Kuota gratis harian habis (${usage?.free.usedToday ?? 20}/${usage?.free.limit ?? 20} pesan)`}
            </strong>
            <span>
              {blockReason === 'insufficient_balance'
                ? `Kuota gratis harian telah habis dan sisa saldo Anda (${formatIDR(balance)}) kurang dari perkiraan biaya pesan (${formatIDR(blockInfo?.required ?? minCost)}) pada ${TOOLS[tool].name}. Silakan top-up saldo atau upgrade ke Pro untuk melanjutkan.`
                : `Batas kuota harian berlaku gabungan untuk semua model AI (Persiapan Dokumen Akreditasi & Audit Rekam Medis) dan saldo Anda ${formatIDR(balance)}. Upgrade ke Pro untuk akses tanpa batas atau top-up saldo untuk melanjutkan.`}
            </span>
          </div>
          <div className="composer-limit-actions">
            <button
              type="button"
              className="plan-action-btn primary"
              onClick={() => navigate('/upgrade')}
            >
              {blockReason === 'insufficient_balance'
                ? 'Top-up / Upgrade'
                : 'Lihat Paket & Upgrade'}
            </button>
            <button
              type="button"
              className="ghost-btn"
              onClick={() => {
                setUpgradePromptDismissed(false);
                setUpgradePromptOpen(true);
              }}
            >
              Detail
            </button>
          </div>
        </div>
      )}
      <form className="composer" id="composer" onSubmit={(e) => void onSubmit(e)}>
        <label className="sr-only" htmlFor="prompt">
          Tulis pesan
        </label>
        {files.length > 0 && (
          <div className="attach-preview">
            {files.map((f, i) => (
              <span key={`${f.name}-${i}`} className="attach-chip">
                <span className="attach-chip-icon">{fileIcon(f.name)}</span>
                <span className="attach-chip-name" title={f.name}>
                  {f.name}
                </span>
                <span className="attach-chip-size">{fmtSize(f.size)}</span>
                <button
                  type="button"
                  className="attach-chip-remove"
                  aria-label={`Hapus ${f.name}`}
                  onClick={() =>
                    setFiles((prev) => prev.filter((_, idx) => idx !== i))
                  }
                >
                  ✕
                </button>
              </span>
            ))}
          </div>
        )}
        <div
          className={`composer-input-wrap${expanded ? ' is-expanded' : ''}`}
        >
          <button
            type="button"
            className="attach"
            aria-label="Lampirkan file"
            title="Lampirkan file (PDF, gambar, atau teks)"
            onClick={() => fileRef.current?.click()}
          >
            <svg
              viewBox="0 0 24 24"
              width="19"
              height="19"
              fill="none"
              stroke="currentColor"
              strokeWidth="1.8"
              strokeLinecap="round"
              strokeLinejoin="round"
              aria-hidden="true"
            >
              <line x1="12" y1="5" x2="12" y2="19" />
              <line x1="5" y1="12" x2="19" y2="12" />
            </svg>
          </button>
          <input
            type="file"
            ref={fileRef}
            accept={ACCEPTED}
            multiple
            hidden
            onChange={onFileChange}
          />
          <textarea
            rows={1}
            ref={taRef}
            id="prompt"
            placeholder="Tanya Arjuna Insight"
            maxLength={MAX_CHARS}
            value={value}
            readOnly={streaming}
            onChange={(e) => setValue(e.target.value)}
            onKeyDown={onKeyDown}
          />
          {(expanded || multi) && (
          <button
            type="button"
            className="expand"
            aria-label={expanded ? 'Perkecil input' : 'Perluas input'}
            title={expanded ? 'Perkecil input' : 'Perluas input'}
            onClick={() => setExpanded((v) => !v)}
          >
            <svg
              viewBox="0 0 24 24"
              width="14"
              height="14"
              fill="none"
              stroke="currentColor"
              strokeWidth="2"
              strokeLinecap="round"
              strokeLinejoin="round"
              aria-hidden="true"
            >
              {expanded ? (
                <>
                  <polyline points="4 14 10 14 10 20" />
                  <polyline points="20 10 14 10 14 4" />
                  <line x1="14" y1="10" x2="21" y2="3" />
                  <line x1="3" y1="21" x2="10" y2="14" />
                </>
              ) : (
                <>
                  <polyline points="15 3 21 3 21 9" />
                  <polyline points="9 21 3 21 3 15" />
                  <line x1="21" y1="3" x2="14" y2="10" />
                  <line x1="3" y1="21" x2="10" y2="14" />
                </>
              )}
            </svg>
          </button>
          )}
          {streaming ? (
            <button
              type="button"
              className="send stop"
              title="Hentikan respons"
              aria-label="Hentikan respons"
              onClick={stopStream}
            >
              <span className="stop-icon" aria-hidden="true" />
            </button>
          ) : (
          <button
            type="submit"
            className="send"
            title="Kirim pesan"
            aria-label="Kirim pesan"
            disabled={!canSend}
          >
            <span className="send-icon">↑</span>
          </button>
          )}
        </div>
        {!isGuest && (usage || blocked) && (
        <div className="composer-bottom">
          {!isGuest &&
            (usage?.plan === 'pro' ? (
            <span className="quota-text">Pro aktif</span>
          ) : usingBalance ? (
            <div
              className="quota-bar-wrap using-balance"
              title={`Kuota gratis harian habis (0/${usage.free.limit}) · Menggunakan saldo ${formatIDR(balance)}`}
            >
              <div className="quota-bar-head">
                <span>Pakai saldo</span>
                <span>{formatIDR(balance)}</span>
              </div>
              <div
                className="quota-bar"
                role="progressbar"
                aria-valuemin={0}
                aria-valuemax={100}
                aria-valuenow={100}
              >
                <div className="quota-bar-fill" style={{ width: '100%' }} />
              </div>
            </div>
          ) : (
            <div
              className={`quota-bar-wrap${blocked ? ' exhausted' : ''}`}
              title={
                usage
                  ? blocked
                    ? blockReason === 'insufficient_balance'
                      ? `Kuota gratis habis (0/${usage.free.limit}) & saldo tidak mencukupi (${formatIDR(balance)})`
                      : `Kuota gratis harian habis (${usage.free.usedToday}/${usage.free.limit}) & saldo ${formatIDR(balance)}`
                    : `Sisa ${usage.free.remaining} dari ${usage.free.limit} pesan gratis hari ini${balance > 0 ? ` · Saldo ${formatIDR(balance)}` : ''}`
                  : 'Memuat kuota…'
              }
            >
              <div className="quota-bar-head">
                <span>
                  {blocked
                    ? blockReason === 'insufficient_balance'
                      ? 'Saldo tidak cukup'
                      : 'Kuota gratis habis'
                    : 'Gratis hari ini'}
                </span>
                <span>
                  {usage
                    ? blocked && blockReason === 'insufficient_balance'
                      ? formatIDR(balance)
                      : `${usage.free.remaining}/${usage.free.limit}`
                    : '…'}
                </span>
              </div>
              <div
                className="quota-bar"
                role="progressbar"
                aria-valuemin={0}
                aria-valuemax={usage?.free.limit ?? 20}
                aria-valuenow={usage ? usage.free.remaining : 0}
              >
                <div
                  className="quota-bar-fill"
                  style={{
                    width: usage
                      ? `${Math.max(
                          0,
                          Math.min(100, (usage.free.remaining / usage.free.limit) * 100),
                        )}%`
                      : '0%',
                  }}
                />
              </div>
            </div>
          ))}
        </div>
        )}
      </form>

      {upgradePromptOpen && (
        <div
          className="quota-modal-backdrop"
          role="presentation"
          onClick={(e) => {
            if (e.target === e.currentTarget) {
              setUpgradePromptOpen(false);
              setUpgradePromptDismissed(true);
            }
          }}
        >
          <div
            className="quota-modal"
            role="dialog"
            aria-modal="true"
            aria-labelledby="quota-modal-title"
          >
            <div className="quota-modal-head">
              <h3 id="quota-modal-title">
                {blockReason === 'insufficient_balance'
                  ? 'Saldo tidak mencukupi'
                  : 'Kuota penggunaan habis'}
              </h3>
              <button
                type="button"
                aria-label="Tutup"
                onClick={() => {
                  setUpgradePromptOpen(false);
                  setUpgradePromptDismissed(true);
                }}
              >
                ✕
              </button>
            </div>
            {usage && (
              <div className="quota-modal-stats">
                <div className="quota-stat-box">
                  <span>KUOTA GRATIS HARI INI</span>
                  <strong>
                    {usage.free.usedToday}/{usage.free.limit} pesan
                  </strong>
                </div>
                <div className="quota-stat-box">
                  <span>SALDO SAAT INI</span>
                  <strong>{formatIDR(balance)}</strong>
                </div>
                {blockReason === 'insufficient_balance' && (
                  <div className="quota-stat-box">
                    <span>ESTIMASI BIAYA PESAN</span>
                    <strong>{formatIDR(blockInfo?.required ?? minCost)}</strong>
                  </div>
                )}
              </div>
            )}
            <p className="quota-modal-text">
              {usage
                ? blockReason === 'insufficient_balance'
                  ? `Kuota gratis hari ini (${usage.free.usedToday}/${usage.free.limit} pesan) telah habis dan sisa saldo Anda (${formatIDR(balance)}) tidak cukup untuk perkiraan biaya pesan ini (${formatIDR(blockInfo?.required ?? minCost)}).`
                  : `Kuota gratis hari ini sudah terpakai (${usage.free.usedToday}/${usage.free.limit} pesan) dan saldo Anda ${formatIDR(balance)}.`
                : 'Kuota gratis atau saldo Anda sudah habis.'}{' '}
              Batas kuota dan saldo ini berlaku gabungan pada seluruh model AI (
              <strong>Persiapan Dokumen Akreditasi</strong> &{' '}
              <strong>Audit Rekam Medis</strong>). Upgrade ke{' '}
              <strong>Pro</strong> untuk pesan tanpa batas, atau{' '}
              <strong>top-up saldo</strong> agar bisa lanjut (biaya dipotong per 1M token: input/output/cache).
            </p>
            <div className="quota-modal-actions">
              <button
                type="button"
                className="plan-action-btn primary"
                onClick={() => navigate('/upgrade')}
              >
                Lihat paket & upgrade
              </button>
              <button
                type="button"
                className="ghost-btn"
                onClick={() => {
                  setUpgradePromptOpen(false);
                  setUpgradePromptDismissed(true);
                }}
              >
                Nanti saja
              </button>
            </div>
          </div>
        </div>
      )}

      {loginPromptOpen && (
        <div
          className="quota-modal-backdrop"
          role="presentation"
          onClick={(e) => {
            if (e.target === e.currentTarget) setLoginPromptOpen(false);
          }}
        >
          <div
            className="quota-modal"
            role="dialog"
            aria-modal="true"
            aria-labelledby="login-modal-title"
          >
            <div className="quota-modal-head">
              <h3 id="login-modal-title">Masuk untuk menggunakan AI Tools</h3>
              <button
                type="button"
                aria-label="Tutup"
                onClick={() => setLoginPromptOpen(false)}
              >
                ✕
              </button>
            </div>
            <p className="quota-modal-text">
              Anda sedang menggunakan <strong>mode tamu</strong> (akses terbatas).
              Untuk <strong>mengirim pesan</strong>, menyimpan <strong>riwayat
              percakapan</strong> di server, melihat kuota, dan mengelola paket/token,
              silakan masuk dengan akun Arjuna Insight (LMS). Belum punya akun?
              Buat akun lewat tautan di halaman masuk.
            </p>
            <div className="quota-modal-actions">
              <button
                type="button"
                className="plan-action-btn primary"
                onClick={() => {
                  setLoginPromptOpen(false);
                  navigate('/login');
                }}
              >
                Masuk
              </button>
              <button
                type="button"
                className="ghost-btn"
                onClick={() => setLoginPromptOpen(false)}
              >
                Lanjut jelajah
              </button>
            </div>
          </div>
        </div>
      )}
    </div>
  );
}
