import { useEffect, useRef, useState } from 'react';

import { Markdown } from './Markdown';
import { fileIcon, fmtSize } from '../../lib/format';
import type { AiMessage } from '../../types';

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
        <button type="button" className="assistant-copy" aria-label="Salin pesan" onClick={() => void onCopy()}>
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
                        <div className="mb-2 flex flex-wrap gap-1.5">
                            {msg.attachments.map((f, i) => (
                                <span key={`${f.name}-${i}`} className="attach-chip">
                                    <span>{fileIcon(f.name)}</span>
                                    <span>{f.name}</span>
                                    <span className="num text-[#8494a5]">{fmtSize(f.size)}</span>
                                </span>
                            ))}
                        </div>
                    )}
                    {msg.text ? (
                        <span>{msg.text}</span>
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
            <div>
                <CopyMessageButton text={msg.text} />
            </div>
        </div>
    );
}

const STICK_THRESHOLD = 90;

export interface ThreadProps {
    session: AiMessage[] | null;
    streaming: boolean;
    streamText: string;
    streamError: { kind: string; message: string } | null;
}

/**
 * Area percakapan: pesan tersimpan + streaming berjalan. Gulir otomatis ke
 * bawah kecuali pengguna sudah menggulir ke atas.
 */
export function Thread({ session, streaming, streamText, streamError }: ThreadProps) {
    const thRef = useRef<HTMLDivElement>(null);
    const stickRef = useRef(true);

    useEffect(() => {
        const el = thRef.current;
        if (!el || !stickRef.current) return;
        el.scrollTop = el.scrollHeight;
    }, [session?.length, streaming, streamText, streamError]);

    const onScroll = () => {
        const el = thRef.current;
        if (!el) return;
        const distance = el.scrollHeight - el.scrollTop - el.clientHeight;
        stickRef.current = distance < STICK_THRESHOLD;
    };

    return (
        <section className="thread" id="thread" ref={thRef} onScroll={onScroll}>
            {session?.map((m, i) => (
                <MessageRow key={i} msg={m} />
            ))}
            {streaming && (
                <div className="message assistant">
                    <span className="tag">✧ ARJUNA AI</span>
                    {streamText ? (
                        <div>
                            <Markdown text={streamText} />
                            <TypingCursor />
                        </div>
                    ) : (
                        <p>
                            Menyusun jawaban
                            <TypingCursor />
                        </p>
                    )}
                </div>
            )}
            {streamError && (
                <div
                    role="alert"
                    className="rounded-lg border border-[#f43f5e]/40 bg-[#f43f5e]/10 px-4 py-3 text-sm text-[#fda4af]"
                >
                    {streamError.message}
                </div>
            )}
        </section>
    );
}
