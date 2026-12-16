import { useRef, useState, type ComponentPropsWithoutRef } from 'react';
import ReactMarkdown from 'react-markdown';
import remarkGfm from 'remark-gfm';

/** Tombol salin untuk satu blok kode (menyalin isi <pre>). */
function CopyCodeButton({ preRef }: { preRef: React.RefObject<HTMLPreElement | null> }) {
    const [copied, setCopied] = useState(false);
    const onCopy = async () => {
        const text = preRef.current?.textContent ?? '';
        if (!text) return;
        try {
            if (navigator.clipboard?.writeText) {
                await navigator.clipboard.writeText(text);
            } else {
                // Fallback tanpa Clipboard API.
                const ta = document.createElement('textarea');
                ta.value = text;
                document.body.appendChild(ta);
                ta.select();
                document.execCommand('copy');
                ta.remove();
            }
            setCopied(true);
            window.setTimeout(() => setCopied(false), 1500);
        } catch {
            /* izin clipboard ditolak — abaikan */
        }
    };
    return (
        <button type="button" className="md-code-copy" onClick={() => void onCopy()}>
            {copied ? 'Tersalin ✓' : 'Salin'}
        </button>
    );
}

/** Blok kode dengan bar judul + tombol salin. */
function PreBlock({ children, ...rest }: ComponentPropsWithoutRef<'pre'>) {
    const preRef = useRef<HTMLPreElement>(null);
    return (
        <div className="md-code">
            <div className="md-code-bar">
                <span className="md-code-label">Kode</span>
                <CopyCodeButton preRef={preRef} />
            </div>
            <pre ref={preRef} {...rest}>
                {children}
            </pre>
        </div>
    );
}

/** Tautan markdown dibuka di tab baru. */
function Anchor({ children, ...rest }: ComponentPropsWithoutRef<'a'>) {
    return (
        <a {...rest} target="_blank" rel="noreferrer">
            {children}
        </a>
    );
}

/**
 * Render markdown jawaban assistant (GFM: tabel, checklist, strikethrough).
 * Teks mengalir (streaming) diperbolehkan — react-markdown toleran terhadap
 * markdown setengah jadi.
 */
export function Markdown({ text }: { text: string }) {
    return (
        <div className="md">
            <ReactMarkdown remarkPlugins={[remarkGfm]} components={{ pre: PreBlock, a: Anchor }}>
                {text}
            </ReactMarkdown>
        </div>
    );
}
