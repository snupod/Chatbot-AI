import { useEffect, useRef, type CSSProperties } from 'react';
import { TOOLS } from '../lib/tools.js';
import { esc, fileIcon } from '../lib/format.js';
import type { AiMessage } from '../lib/api.js';
import { useWorkspaceStore } from '../store/workspace-store.js';
import { ToolIconSvg } from './ToolButtons.js';

export function Thread() {
  const tool = useWorkspaceStore((s) => s.tool);
  const activeSession = useWorkspaceStore((s) => s.activeSession);
  const loadingSession = useWorkspaceStore((s) => s.loadingSession);
  const activeSessionId = useWorkspaceStore((s) => s.activeSessionId);
  const sending = useWorkspaceStore((s) => s.sending);
  const thRef = useRef<HTMLDivElement>(null);
  const cfg = TOOLS[tool];

  // Autoscroll ke bawah saat pesan berubah.
  useEffect(() => {
    const el = thRef.current;
    if (el) el.scrollTop = el.scrollHeight;
  }, [activeSession?.messages.length, sending]);

  const isEmpty = !activeSessionId || !activeSession;

  return (
    <section className="thread" id="thread" ref={thRef}>
      {isEmpty && !loadingSession ? (
        <div className="welcome tool-transition" key={tool}>
          <img src="/logo.png" alt="Arjuna Insight" className="mark mark-logo" />
          <span className="eyebrow">ARJUNA INSIGHT</span>
          <h2>{cfg.title}</h2>
          <p>{cfg.intro}</p>
          <div className="suggestions">
            {cfg.suggestions.map((s, i) => (
              <button
                key={s}
                type="button"
                style={{ '--i': i } as CSSProperties}
                onClick={() => {
                  // Isi composer lewat event global (Composer mendengarkan).
                  window.dispatchEvent(
                    new CustomEvent('aitools:suggest', { detail: s }),
                  );
                }}
              >
                <ToolIconSvg svg={cfg.icons[i] ?? ''} size={18} />
                <span
                  className="suggest-text"
                  dangerouslySetInnerHTML={{ __html: esc(s) }}
                />
              </button>
            ))}
          </div>
        </div>
      ) : loadingSession ? (
        <div className="welcome">
          <img src="/logo.png" alt="Arjuna Insight" className="mark mark-logo" />
          <p>Memuat percakapan…</p>
        </div>
      ) : (
        activeSession?.messages.map((m, i) => (
          <MessageRow
            key={`${activeSessionId}-${i}`}
            msg={m}
          />
        ))
      )}
      {sending && (
        <div className="message assistant">
          <span className="tag">✧ ARJUNA AI · MENYUSUN</span>
          <div className="bubble typing-bubble">
            <em>
              AI sedang menyusun jawaban
              <span className="typing-dots"><span>.</span><span>.</span><span>.</span></span>
            </em>
            <p className="typing-note">
              Jawaban dihasilkan layanan AI eksternal — biasanya selesai dalam
              beberapa detik. Jangan tutup halaman.
            </p>
          </div>
        </div>
      )}
    </section>
  );
}

function MessageRow({ msg }: { msg: AiMessage }) {
  if (msg.role === 'user') {
    return (
      <div className="message user">
        <div className="bubble">
          {msg.attachments && msg.attachments.length > 0 && (
            <div className="bubble-attachments">
              {msg.attachments.map((f) => (
                <span key={f.name} className="bubble-chip">
                  {fileIcon(f.name)}
                  <span>{f.name}</span>
                </span>
              ))}
            </div>
          )}
          {msg.text ? (
            <span dangerouslySetInnerHTML={{ __html: esc(msg.text) }} />
          ) : (
            <span>
              <em>File dilampirkan</em>
            </span>
          )}
        </div>
      </div>
    );
  }
  return (
    <div className="message assistant">
      <span className="tag">✧ ARJUNA AI</span>
      <div className="bubble" dangerouslySetInnerHTML={{ __html: esc(msg.text) }} />
    </div>
  );
}
