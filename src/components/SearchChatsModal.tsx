import { useEffect, useMemo, useRef, useState } from 'react';
import { chatAgeLabel } from '../lib/format.js';
import { useAuthStore } from '../lib/auth-store.js';
import { useWorkspaceStore } from '../store/workspace-store.js';

/** Modal "Telusuri percakapan" ala ChatGPT: input + daftar riwayat terbaru/hasil filter. */
export function SearchChatsModal({
  open,
  onClose,
}: {
  open: boolean;
  onClose: () => void;
}) {
  const sessions = useWorkspaceStore((s) => s.sessions);
  const authStatus = useAuthStore((s) => s.status);
  // Tamu tidak pernah memuat sesi dari server — anggap sudah dimuat agar tidak "Memuat…" selamanya.
  const sessionsLoaded = useWorkspaceStore((s) => s.sessionsLoaded) || authStatus !== 'authed';
  const activeSessionId = useWorkspaceStore((s) => s.activeSessionId);
  const openSession = useWorkspaceStore((s) => s.openSession);
  const [query, setQuery] = useState('');
  const inputRef = useRef<HTMLInputElement>(null);

  // Fokuskan input, reset kata kunci, dan tutup dengan ESC saat modal terbuka.
  useEffect(() => {
    if (!open) return;
    setQuery('');
    const t = setTimeout(() => inputRef.current?.focus(), 50);
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') onClose();
    };
    document.addEventListener('keydown', onKey);
    return () => {
      clearTimeout(t);
      document.removeEventListener('keydown', onKey);
    };
  }, [open, onClose]);

  const q = query.trim().toLowerCase();

  const items = useMemo(() => {
    const sorted = [...sessions].sort(
      (a, b) =>
        new Date(b.updatedAt ?? b.createdAt ?? 0).getTime() -
        new Date(a.updatedAt ?? a.createdAt ?? 0).getTime(),
    );
    return q ? sorted.filter((s) => s.title.toLowerCase().includes(q)) : sorted;
  }, [sessions, q]);

  if (!open) return null;

  const pick = (id: string) => {
    if (id !== activeSessionId) void openSession(id);
    onClose();
  };

  return (
    <div
      className="search-backdrop"
      role="presentation"
      onMouseDown={(e) => {
        if (e.target === e.currentTarget) onClose();
      }}
    >
      <div
        className="search-modal"
        role="dialog"
        aria-modal="true"
        aria-label="Telusuri percakapan"
      >
        <div className="search-input-row">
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
            <circle cx="11" cy="11" r="7" />
            <line x1="21" y1="21" x2="16.3" y2="16.3" />
          </svg>
          <input
            ref={inputRef}
            type="text"
            value={query}
            placeholder="Telusuri percakapan"
            aria-label="Telusuri percakapan"
            onChange={(e) => setQuery(e.target.value)}
            onKeyDown={(e) => {
              if (e.key === 'Enter') {
                const first = items[0];
                if (first) pick(first.id);
              }
            }}
          />
          <button
            type="button"
            className="search-close"
            aria-label="Tutup pencarian"
            title="Tutup (Esc)"
            onClick={onClose}
          >
            <svg
              viewBox="0 0 24 24"
              width="17"
              height="17"
              fill="none"
              stroke="currentColor"
              strokeWidth="1.8"
              strokeLinecap="round"
              strokeLinejoin="round"
              aria-hidden="true"
            >
              <line x1="6" y1="6" x2="18" y2="18" />
              <line x1="18" y1="6" x2="6" y2="18" />
            </svg>
          </button>
        </div>
        <div className="search-list">
          {!sessionsLoaded ? (
            <div className="search-empty">Memuat…</div>
          ) : items.length === 0 ? (
            <div className="search-empty">
              {q
                ? 'Tidak ada percakapan yang cocok.'
                : 'Belum ada percakapan tersimpan.'}
            </div>
          ) : (
            <>
              <div className="search-label">
                {q ? 'Hasil pencarian' : 'Terbaru'}
              </div>
              {items.map((s) => (
                <button
                  key={s.id}
                  type="button"
                  className={`search-item${s.id === activeSessionId ? ' active' : ''}`}
                  onClick={() => pick(s.id)}
                >
                  <svg
                    className="search-item-ico"
                    viewBox="0 0 24 24"
                    fill="none"
                    stroke="currentColor"
                    strokeWidth="1.7"
                    strokeLinecap="round"
                    strokeLinejoin="round"
                    aria-hidden="true"
                  >
                    <path d="M21 12a8 8 0 0 1-8 8H4l2.2-3.2A8 8 0 1 1 21 12z" />
                  </svg>
                  <span className="search-item-title">{s.title}</span>
                  <span className="search-item-time">
                    {chatAgeLabel(s.updatedAt ?? s.createdAt)}
                  </span>
                </button>
              ))}
            </>
          )}
        </div>
      </div>
    </div>
  );
}
