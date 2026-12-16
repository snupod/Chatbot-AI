import { Link } from 'react-router';
import { useAuthStore } from '../lib/auth-store.js';
import { GUEST_MAX_TRIES } from '../lib/api.js';
import { useWorkspaceStore } from '../store/workspace-store.js';
import { TOOL_LIST, TOOLS } from '../lib/tools.js';

const TOOL_SHORT: Record<string, string> = {
  documents: 'Dokumen',
  medical: 'Medis',
};

/**
 * Header tipis area utama: judul sesi aktif di kiri, switcher tool di kanan.
 * Ganti tool = mulai/daftar sesi untuk tool itu (state setTool sudah mereset chat aktif).
 */
export function ChatHeader() {
  const tool = useWorkspaceStore((s) => s.tool);
  const setTool = useWorkspaceStore((s) => s.setTool);
  const activeSession = useWorkspaceStore((s) => s.activeSession);
  const isGuest = useAuthStore((s) => s.status) !== 'authed';
  const guestTries = useWorkspaceStore((s) => s.guestTries);
  const guestExhausted = isGuest && guestTries >= GUEST_MAX_TRIES;

  const title = activeSession?.title || TOOLS[tool].name;

  return (
    <header className="chat-header">
      {isGuest && (
        <div
          className={`guest-banner${guestExhausted ? ' exhausted' : ''}`}
          role="status"
        >
          <span>
            Kuota tamu {GUEST_MAX_TRIES} pesan —{' '}
            <Link to="/login" className="guest-banner-link">
              Login untuk lanjutan
            </Link>
            {guestExhausted ? ' (kuota habis)' : ''}
          </span>
        </div>
      )}
      <div className="chat-header-row">
        <h2 className="chat-header-title" title={title}>
          {title}
        </h2>
        <div
          className="tool-switcher"
          role="tablist"
          aria-label="Ganti tool AI"
        >
          {TOOL_LIST.map((id) => (
            <button
              key={id}
              type="button"
              role="tab"
              aria-selected={tool === id}
              className={`tool-pill${tool === id ? ' active' : ''}`}
              onClick={() => {
                if (tool !== id) setTool(id);
              }}
            >
              {TOOL_SHORT[id] ?? id}
            </button>
          ))}
        </div>
      </div>
    </header>
  );
}
