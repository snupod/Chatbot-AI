import { useEffect, useRef, useState, type KeyboardEvent as ReactKeyboardEvent } from 'react';
import { Link } from '@inertiajs/react';

import { fileIcon, fmtSize, formatIDR } from '../../lib/format';
import type { AiUsage } from '../../types';

const MAX_CHARS = 2400;
const GUEST_MAX_CHARS = 2000;
const MAX_FILES = 10;
const ACCEPTED = '.pdf,.txt,.docx,.doc,.png,.jpg,.jpeg,.webp';

interface AttachedFile {
    name: string;
    size: number;
}

export interface ComposerProps {
    disabled: boolean;
    streaming: boolean;
    isGuest: boolean;
    usage: AiUsage | null;
    onStop: () => void;
    onSend: (text: string, attachments: AttachedFile[]) => void;
}

/**
 * Composer pesan: textarea auto-resize, lampiran (nama+ukuran), Enter kirim,
 * streaming bisa dihentikan. Port Composer Web AI lama tanpa modal —
 * pemblokiran kuota/saldo jadi banner inline di atasnya.
 */
export function Composer({ disabled, streaming, isGuest, usage, onStop, onSend }: ComposerProps) {
    const [value, setValue] = useState('');
    const [files, setFiles] = useState<AttachedFile[]>([]);
    const taRef = useRef<HTMLTextAreaElement>(null);
    const fileRef = useRef<HTMLInputElement>(null);

    const maxChars = isGuest ? GUEST_MAX_CHARS : MAX_CHARS;

    // Dengarkan saran dari kartu sambutan.
    useEffect(() => {
        const onSuggest = (e: Event) => {
            const text = (e as CustomEvent<string>).detail;
            setValue(text.slice(0, maxChars));
            taRef.current?.focus();
        };
        window.addEventListener('arjuna:suggest', onSuggest);
        return () => window.removeEventListener('arjuna:suggest', onSuggest);
    }, [maxChars]);

    // Auto-resize textarea.
    useEffect(() => {
        const ta = taRef.current;
        if (!ta) return;
        ta.style.height = 'auto';
        ta.style.height = `${Math.min(ta.scrollHeight, 192)}px`;
    }, [value]);

    const canSend = !disabled && !streaming && (value.trim().length > 0 || files.length > 0);

    const submit = () => {
        if (!canSend) return;
        const text = value.trim();
        const attachments = files.map((f) => ({ name: f.name, size: f.size }));
        setValue('');
        setFiles([]);
        if (fileRef.current) fileRef.current.value = '';
        onSend(text, attachments);
    };

    const onKeyDown = (e: ReactKeyboardEvent<HTMLTextAreaElement>) => {
        if (e.key === 'Enter' && !e.shiftKey) {
            e.preventDefault();
            submit();
        }
    };

    const onFileChange = () => {
        const incoming = Array.from(fileRef.current?.files ?? []).map((f) => ({ name: f.name, size: f.size }));
        setFiles((prev) => {
            const merged = [...prev];
            for (const f of incoming) {
                if (!merged.some((x) => x.name === f.name && x.size === f.size)) merged.push(f);
            }
            return merged.slice(0, MAX_FILES);
        });
        if (fileRef.current) fileRef.current.value = '';
    };

    const balance = usage?.balance ?? usage?.credits ?? 0;
    const showQuota = !isGuest && usage !== null;

    return (
        <div className="composer-wrap">
            <p className="mb-2 text-center text-[11px] leading-4 text-[#8fa1b5]">
                Jawaban dihasilkan layanan AI eksternal dan wajib divalidasi dokter/tenaga medis. Jangan unggah
                informasi pasien sensitif.
            </p>
            {files.length > 0 && (
                <div className="mb-2 flex flex-wrap gap-1.5">
                    {files.map((f, i) => (
                        <span key={`${f.name}-${i}`} className="attach-chip">
                            <span>{fileIcon(f.name)}</span>
                            <span title={f.name}>{f.name}</span>
                            <span className="num text-[#8494a5]">{fmtSize(f.size)}</span>
                            <button
                                type="button"
                                aria-label={`Hapus ${f.name}`}
                                className="text-[#8494a5] hover:text-[#f43f5e]"
                                onClick={() => setFiles((prev) => prev.filter((_, idx) => idx !== i))}
                            >
                                ✕
                            </button>
                        </span>
                    ))}
                </div>
            )}
            <div className="composer-box">
                <button
                    type="button"
                    aria-label="Lampirkan file"
                    disabled={isGuest}
                    title={isGuest ? 'Lampiran tersedia setelah masuk akun' : 'Lampirkan file (PDF, gambar, atau teks)'}
                    className="grid h-9 w-9 flex-none place-items-center rounded-lg text-[#8fa1b5] hover:bg-[#1c2735] hover:text-[#dde5ed] disabled:cursor-not-allowed disabled:opacity-40"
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
                        aria-hidden="true"
                    >
                        <line x1="12" y1="5" x2="12" y2="19" />
                        <line x1="5" y1="12" x2="19" y2="12" />
                    </svg>
                </button>
                <input type="file" ref={fileRef} accept={ACCEPTED} multiple hidden onChange={onFileChange} />
                <textarea
                    rows={1}
                    ref={taRef}
                    id="prompt"
                    aria-label="Pertanyaan untuk Arjuna AI"
                    placeholder="Tanya Arjuna AI"
                    maxLength={maxChars}
                    value={value}
                    readOnly={streaming}
                    onChange={(e) => setValue(e.target.value)}
                    onKeyDown={onKeyDown}
                />
                {streaming ? (
                    <button
                        type="button"
                        className="btn-send btn-stop"
                        title="Hentikan respons"
                        aria-label="Hentikan respons"
                        onClick={onStop}
                    >
                        <span className="block h-2.5 w-2.5 rounded-[2px] bg-current" aria-hidden="true" />
                    </button>
                ) : (
                    <button
                        type="button"
                        className="btn-send"
                        title="Kirim pesan"
                        aria-label="Kirim pesan"
                        disabled={!canSend}
                        onClick={submit}
                    >
                        ↑
                    </button>
                )}
            </div>
            {showQuota && (
                <div className="mt-2 flex items-center justify-between text-[11px] text-[#8494a5]">
                    <span>
                        {usage?.plan === 'pro' && usage?.pro.active
                            ? 'Pro aktif'
                            : `Gratis hari ini ${usage.free.remaining}/${usage.free.limit}`}
                    </span>
                    <span className="num">{formatIDR(balance)}</span>
                </div>
            )}
            {isGuest && (
                <div className="mt-2 text-center text-[11px] text-[#8fa1b5]">
                    Mode tamu: kuota terbatas per IP, riwayat tidak tersimpan.{' '}
                    <Link href="/platform/login" className="text-[#2dd4bf] underline underline-offset-2">
                        Masuk
                    </Link>{' '}
                    untuk workspace penuh.
                </div>
            )}
        </div>
    );
}
