import { useEffect, useRef, useState } from 'react';
import { TOOLS, TOOL_LIST } from '../lib/tools.js';
import { formatTimeAgo } from '../lib/format.js';
import { useAuthStore } from '../lib/auth-store.js';
import { useWorkspaceStore } from '../store/workspace-store.js';
import * as Tooltip from '@radix-ui/react-tooltip';
import { Hint } from './Hint.js';
import { ToolButtons } from './ToolButtons.js';
import { SearchChatsModal } from './SearchChatsModal.js';
import { AccountMenu } from './AccountMenu.js';

type HistoryFilter = 'all' | (typeof TOOL_LIST)[number];

const FILTER_LABEL: Record<HistoryFilter, string> = {
  all: 'Semua',
  documents: 'Akreditasi',
  medical: 'Rekam Medis',
};

const FILTER_DOT: Record<Exclude<HistoryFilter, 'all'>, string> = {
  documents: '#4f8cff',
  medical: '#f2765c',
};

/** Baris riwayat: judul + badge tool + waktu + hapus (konfirmasi inline). */
function HistoryItem({
  title,
  tool,
  updatedAt,
  createdAt,
  active,
  onOpen,
  onDelete,
}: {
  title: string;
  tool: string;
  updatedAt?: string;
  createdAt?: string;
  active: boolean;
  onOpen: () => void;
  onDelete: () => void;
}) {
  const [confirming, setConfirming] = useState(false);
  return (
    <div
      className={`history-item${active ? ' active' : ''}`}
      role="button"
      tabIndex={0}
      onClick={onOpen}
      onKeyDown={(e) => {
        if (e.key === 'Enter') onOpen();
      }}
    >
      <div className="history-item-body">
        <div className="history-item-title" title={title}>
          {title}
        </div>
        <div className="history-item-meta">
          <span
            className={`tool-badge tool-badge-${tool === 'medical' ? 'medical' : 'documents'}`}
          >
            {TOOLS[tool as keyof typeof TOOLS]?.id === 'medical'
              ? 'Medis'
              : 'Dokumen'}
          </span>
          <span>{formatTimeAgo(updatedAt ?? createdAt)}</span>
        </div>
      </div>
      {confirming ? (
        <span className="history-confirm" onClick={(e) => e.stopPropagation()}>
          <button
            type="button"
            className="history-confirm-yes"
            onClick={() => {
              setConfirming(false);
              onDelete();
            }}
          >
            Hapus
          </button>
          <button
            type="button"
            className="history-confirm-no"
            onClick={() => setConfirming(false)}
          >
            Batal
          </button>
        </span>
      ) : (
        <button
          type="button"
          className="history-item-del"
          aria-label="Hapus percakapan"
          title="Hapus percakapan"
          onClick={(e) => {
            e.stopPropagation();
            setConfirming(true);
          }}
        >
          ✕
        </button>
      )}
    </div>
  );
}

export function Sidebar({
  open,
  onToggle,
}: {
  open: boolean;
  onToggle: () => void;
}) {
  const sessions = useWorkspaceStore((s) => s.sessions);
  const sessionsLoaded = useWorkspaceStore((s) => s.sessionsLoaded);
  // Bagian workspace/riwayat disembunyikan untuk tamu (belum masuk).
  const isGuest = useAuthStore((s) => s.status) !== 'authed';
  const activeSessionId = useWorkspaceStore((s) => s.activeSessionId);
  const openSession = useWorkspaceStore((s) => s.openSession);
  const removeSession = useWorkspaceStore((s) => s.removeSession);
  const startNewChat = useWorkspaceStore((s) => s.startNewChat);
  const clearHistory = useWorkspaceStore((s) => s.clearHistory);
  const [filter, setFilter] = useState<HistoryFilter>('all');
  const [filterOpen, setFilterOpen] = useState(false);
  const [searchOpen, setSearchOpen] = useState(false);
  const [query, setQuery] = useState('');
  const filterRef = useRef<HTMLDivElement>(null);

  // Pintasan Ctrl/Cmd+K: buka pencarian percakapan.
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'k') {
        e.preventDefault();
        setSearchOpen(true);
      }
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, []);

  // Tutup menu filter saat klik di luar atau ESC.
  useEffect(() => {
    if (!filterOpen) return;
    const onDown = (e: MouseEvent) => {
      if (!filterRef.current?.contains(e.target as Node)) setFilterOpen(false);
    };
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') setFilterOpen(false);
    };
    document.addEventListener('mousedown', onDown);
    document.addEventListener('keydown', onKey);
    return () => {
      document.removeEventListener('mousedown', onDown);
      document.removeEventListener('keydown', onKey);
    };
  }, [filterOpen]);

  const closeSidebar = () => {
    // Tutup hanya pada mode drawer/mobile; di desktop biarkan sidebar tetap terbuka.
    if (open && typeof window !== 'undefined' && window.innerWidth <= 900) {
      onToggle();
    }
  };

  const q = query.trim().toLowerCase();
  const filtered = sessions.filter(
    (s) =>
      (filter === 'all' || s.tool === filter) &&
      (!q || s.title.toLowerCase().includes(q)),
  );

  const applyFilter = (f: HistoryFilter) => {
    setFilter(f);
    setFilterOpen(false);
  };

  return (
    <aside className={`sidebar${open ? ' open' : ''}`} id="sidebar">
      <Tooltip.Provider delayDuration={250} skipDelayDuration={100}>
      <div className="sidebar-head">
        <Hint label="Buka sidebar" enabled={!open}>
        <div
          className="brand"
          onClick={!open ? onToggle : undefined}
        >
          <img src="/logo.png" alt="Arjuna Insight" className="brand-logo" />
          <svg
            className="brand-toggle-ico"
            viewBox="0 0 24 24"
            width="18"
            height="18"
            fill="none"
            stroke="currentColor"
            strokeWidth="1.7"
            strokeLinecap="round"
            strokeLinejoin="round"
            aria-hidden="true"
          >
            <rect x="3" y="4" width="18" height="16" rx="3" />
            <line x1="9.5" y1="4" x2="9.5" y2="20" />
          </svg>
          <span>
            Arjuna <strong>Insight AI</strong>
          </span>
        </div>
        </Hint>
        <button
          type="button"
          className="sidebar-search"
          aria-label="Telusuri percakapan"
          title="Telusuri percakapan (Ctrl+K)"
          onClick={() => setSearchOpen(true)}
        >
          <svg
            viewBox="0 0 24 24"
            width="18"
            height="18"
            fill="none"
            stroke="currentColor"
            strokeWidth="1.7"
            strokeLinecap="round"
            strokeLinejoin="round"
            aria-hidden="true"
          >
            <circle cx="11" cy="11" r="7" />
            <line x1="21" y1="21" x2="16.3" y2="16.3" />
          </svg>
        </button>
        <button
          type="button"
          className="sidebar-toggle"
          aria-label="Tutup sidebar"
          title="Tutup sidebar (Ctrl+B)"
          onClick={onToggle}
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
      </div>
      <Hint label="Chat baru" enabled={!open}>
      <button
        className="new"
        id="newChat"
        title={open ? 'Chat baru' : undefined}
        onClick={() => {
          startNewChat();
          closeSidebar();
        }}
      >
        <svg
          className="new-icon"
          viewBox="0 0 24 24"
          fill="none"
          stroke="currentColor"
          strokeWidth={1.8}
          strokeLinecap="round"
          strokeLinejoin="round"
          aria-hidden="true"
        >
          <path d="M12 20h9" />
          <path d="M16.5 3.5a2.1 2.1 0 0 1 3 3L7 19l-4 1 1-4Z" />
        </svg>
        <span className="new-label">Chat baru</span>
      </button>
      </Hint>
      <Hint label="Telusuri percakapan (Ctrl+K)" enabled={!open}>
      <button
        type="button"
        className="rail-search"
        aria-label="Telusuri percakapan"
        onClick={() => setSearchOpen(true)}
      >
        <svg
          viewBox="0 0 24 24"
          width="18"
          height="18"
          fill="none"
          stroke="currentColor"
          strokeWidth="1.7"
          strokeLinecap="round"
          strokeLinejoin="round"
          aria-hidden="true"
        >
          <circle cx="11" cy="11" r="7" />
          <line x1="21" y1="21" x2="16.3" y2="16.3" />
        </svg>
      </button>
      </Hint>
      <ToolButtons rail={!open} />
      {!isGuest && (
      <>
      <div className="workspace-header">
        <span className="ws-label">{FILTER_LABEL[filter]}</span>
        <span className="ws-actions">
          {sessions.length > 0 && (
            <button
              type="button"
              className="icon-btn"
              aria-label="Bersihkan semua riwayat percakapan"
              title="Bersihkan semua riwayat percakapan"
              onClick={() => void clearHistory()}
            >
              <svg
                viewBox="0 0 24 24"
                width="16"
                height="16"
                fill="none"
                stroke="currentColor"
                strokeWidth="1.6"
                strokeLinecap="round"
                strokeLinejoin="round"
                aria-hidden="true"
              >
                <path d="M3 6h18" />
                <path d="M8 6V4a1 1 0 0 1 1-1h6a1 1 0 0 1 1 1v2" />
                <path d="M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6" />
                <line x1="10" y1="11" x2="10" y2="17" />
                <line x1="14" y1="11" x2="14" y2="17" />
              </svg>
            </button>
          )}
          <div className="filter-wrap" ref={filterRef}>
            <button
              type="button"
              className="icon-btn"
              aria-label="Filter riwayat"
              aria-expanded={filterOpen}
              aria-haspopup="menu"
              title="Filter riwayat"
              onClick={() => setFilterOpen((v) => !v)}
            >
              <svg
                viewBox="0 0 24 24"
                width="16"
                height="16"
                fill="none"
                stroke="currentColor"
                strokeWidth="1.6"
                strokeLinecap="round"
                strokeLinejoin="round"
                aria-hidden="true"
              >
                <path d="M4 5h16" />
                <path d="M7 12h10" />
                <path d="M10 19h4" />
              </svg>
            </button>
            <div
              className={`filter-menu${filterOpen ? ' open' : ''}`}
              role="menu"
              aria-label="Filter riwayat"
            >
              <button
                type="button"
                className="filter-item"
                role="menuitemradio"
                aria-checked={filter === 'all'}
                onClick={() => applyFilter('all')}
              >
                <svg
                  viewBox="0 0 24 24"
                  width="16"
                  height="16"
                  fill="none"
                  stroke="currentColor"
                  strokeWidth="1.6"
                  strokeLinecap="round"
                  strokeLinejoin="round"
                  aria-hidden="true"
                >
                  <path d="M4 6h16" />
                  <path d="M6 12h12" />
                  <path d="M9 18h6" />
                </svg>
                <span>Semua</span>
                {filter === 'all' && <span className="filter-check">✓</span>}
              </button>
              {TOOL_LIST.map((id) => (
                <button
                  key={id}
                  type="button"
                  className="filter-item"
                  role="menuitemradio"
                  aria-checked={filter === id}
                  onClick={() => applyFilter(id)}
                >
                  <span
                    className="filter-dot"
                    style={{ background: FILTER_DOT[id] }}
                    aria-hidden="true"
                  />
                  <span>{FILTER_LABEL[id]}</span>
                  {filter === id && <span className="filter-check">✓</span>}
                </button>
              ))}
            </div>
          </div>
        </span>
      </div>
      <div className="history-search">
        <svg
          viewBox="0 0 24 24"
          width="15"
          height="15"
          fill="none"
          stroke="currentColor"
          strokeWidth="1.7"
          strokeLinecap="round"
          strokeLinejoin="round"
          aria-hidden="true"
        >
          <circle cx="11" cy="11" r="7" />
          <line x1="21" y1="21" x2="16.3" y2="16.3" />
        </svg>
        <input
          type="text"
          value={query}
          placeholder="Cari percakapan…"
          aria-label="Cari percakapan"
          onChange={(e) => setQuery(e.target.value)}
        />
        {query && (
          <button
            type="button"
            className="history-search-clear"
            aria-label="Bersihkan pencarian"
            onClick={() => setQuery('')}
          >
            ✕
          </button>
        )}
      </div>
      <div className="history-list" id="historyList">
        {!sessionsLoaded ? (
          <div className="history-empty">Memuat riwayat…</div>
        ) : filtered.length === 0 ? (
          <div className="history-empty">
            {sessions.length === 0
              ? 'Belum ada riwayat percakapan. Mulai percakapan baru untuk menyimpannya di sini.'
              : q
                ? 'Tidak ada percakapan yang cocok.'
                : 'Tidak ada percakapan untuk filter ini.'}
          </div>
        ) : (
          filtered.map((s) => (
            <HistoryItem
              key={s.id}
              title={s.title}
              tool={s.tool}
              updatedAt={s.updatedAt}
              createdAt={s.createdAt}
              active={s.id === activeSessionId}
              onOpen={() => {
                void openSession(s.id);
                closeSidebar();
              }}
              onDelete={() => void removeSession(s.id)}
            />
          ))
        )}
      </div>
      </>
      )}
      <div className="spacer"></div>
      <AccountMenu rail={!open} />
      </Tooltip.Provider>
      <SearchChatsModal open={searchOpen} onClose={() => setSearchOpen(false)} />
    </aside>
  );
}
