import { useEffect, useRef, useState, type CSSProperties } from 'react';
import { useNavigate } from 'react-router';
import { TOOLS } from '../lib/tools.js';
import { esc, fileIcon } from '../lib/format.js';
import { GUEST_MAX_TRIES } from '../lib/api.js';
import type { AiMessage } from '../lib/api.js';
import { useAuthStore } from '../lib/auth-store.js';
import { useWorkspaceStore } from '../store/workspace-store.js';
import { ToolIconSvg } from './ToolButtons.js';
import { Markdown } from './Markdown.js';

const STICK_THRESHOLD = 90;

/** Tombol salin isi pesan assistant. */
function CopyMessageButton({ text }: { text: string }) {
  const [copied, setCopied] = useState(false);
  const onCopy = async () => {
    try {
      if (navigator.clipboard?.writeText) {
        await navigator.clipboard.writeText(text);
        setCopied(true);
        window.setTimeout(() => setCopied(false), 1500);
      }
    } catch {
      /* izin clipboard ditolak — abaikan */
    }
  };
  return (
    <button
      type="button"
      className="assistant-copy"
      aria-label="Salin pesan"
      title="Salin pesan"
      onClick={() => void onCopy()}
    >
      {copied ? 'Tersalin ✓' : 'Salin'}
    </button>
  );
}

/** Cursor mengetik bergaya terminal saat streaming. */
function TypingCursor() {
  return <span className="stream-cursor" aria-hidden="true" />;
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
      <Markdown text={msg.text} />
      <div className="assistant-actions">
        <CopyMessageButton text={msg.text} />
      </div>
    </div>
  );
}

export function Thread() {
  const tool = useWorkspaceStore((s) => s.tool);
  const activeSession = useWorkspaceStore((s) => s.activeSession);
  const loadingSession = useWorkspaceStore((s) => s.loadingSession);
  const activeSessionId = useWorkspaceStore((s) => s.activeSessionId);
  const sending = useWorkspaceStore((s) => s.sending);
  const streaming = useWorkspaceStore((s) => s.streaming);
  const streamText = useWorkspaceStore((s) => s.streamText);
  const streamError = useWorkspaceStore((s) => s.streamError);
  const guestTries = useWorkspaceStore((s) => s.guestTries);
  const isGuest = useAuthStore((s) => s.status) !== 'authed';
  const navigate = useNavigate();
  const thRef = useRef<HTMLDivElement>(null);
  const stickRef = useRef(true);
  const cfg = TOOLS[tool];

  // Autoscroll ke bawah saat pesan/streaming berubah — kecuali user sudah
  // menggulir ke atas (jarak dari dasar > STICK_THRESHOLD piksel).
  useEffect(() => {
    const el = thRef.current;
    if (!el || !stickRef.current) return;
    el.scrollTop = el.scrollHeight;
  }, [activeSession?.messages.length, streaming, streamText, streamError, sending]);

  const onScroll = () => {
    const el = thRef.current;
    if (!el) return;
    const distance = el.scrollHeight - el.scrollTop - el.clientHeight;
    stickRef.current = distance < STICK_THRESHOLD;
  };

  const isEmpty = !activeSessionId || !activeSession;
  const guestExhausted = isGuest && guestTries >= GUEST_MAX_TRIES;

  return (
    <section className="thread" id="thread" ref={thRef} onScroll={onScroll}>
      {guestExhausted ? (
        <div className="welcome tool-transition" key={`guest-blocked-${tool}`}>
          <img src="/logo.png" alt="Arjuna Insight" className="mark mark-logo" />
          <span className="eyebrow">ARJUNA INSIGHT</span>
          <h2>Kuota tamu habis</h2>
          <p>
            Kamu sudah memakai {GUEST_MAX_TRIES} pesan tamu hari ini. Masuk dengan
            akun Arjuna Insight (LMS) untuk melanjutkan percakapan, menyimpan
            riwayat, dan melihat kuota.
          </p>
          <div className="guest-exhausted-actions">
            <button
              type="button"
              className="plan-action-btn primary"
              onClick={() => navigate('/login')}
            >
              Masuk sekarang
            </button>
          </div>
        </div>
      ) : isEmpty && !loadingSession ? (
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
        <>
          {activeSession?.messages.map((m, i) => (
            <MessageRow key={`${activeSessionId}-${i}`} msg={m} />
          ))}
          {streaming && (
            <div className="message assistant streaming">
              <span className="tag">✧ ARJUNA AI</span>
              {streamText ? (
                <div className="stream-body">
                  <Markdown text={streamText} />
                  <TypingCursor />
                </div>
              ) : (
                <p className="stream-body stream-empty">
                  Menyusun jawaban
                  <TypingCursor />
                </p>
              )}
            </div>
          )}
          {streamError && (
            <div className="stream-error" role="alert">
              {streamError.message}
            </div>
          )}
        </>
      )}
    </section>
  );
}
