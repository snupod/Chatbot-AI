import { useCallback, useEffect, useRef, useState, type CSSProperties } from 'react';
import { Link, usePage, type ResolvedComponent } from '@inertiajs/react';

import { Composer } from '../../../components/chat/Composer';
import { Sidebar } from '../../../components/chat/Sidebar';
import { Thread } from '../../../components/chat/Thread';
import { StreamUnavailable, streamChatMessage } from '../../../lib/stream';
import {
    TAMU_KUOTA,
    clearAllSessions,
    createSession,
    deleteSession,
    getSession,
    getUsage,
    guestMessage,
    listSessions,
} from '../../../lib/api';
import { toolConfig } from '../../../lib/tools';
import type { AiMessage, AiSessionSummary, AiToolId, AiUsage, PageProps } from '../../../types';

const GUEST_SESSION: AiMessage[] = [];

/** Halaman utama workspace: null = belum ada sesi aktif (tampilan sambutan). */
type ActiveSession = { id: number | null; tool: AiToolId; title: string; messages: AiMessage[] };

export default function Index({ tool: toolAwal, sesi }: { tool?: string | null; sesi?: string | null }) {
    const { auth, flash } = usePage<PageProps>().props;
    const user = auth?.user ?? null;

    const [tool, setTool] = useState<AiToolId>(toolAwal === 'medical' ? 'medical' : 'documents');
    const [sessions, setSessions] = useState<AiSessionSummary[]>([]);
    const [sessionsLoaded, setSessionsLoaded] = useState(false);
    const [active, setActive] = useState<ActiveSession | null>(null);
    const [sending, setSending] = useState(false);
    const [streaming, setStreaming] = useState(false);
    const [streamText, setStreamText] = useState('');
    const [streamError, setStreamError] = useState<{ kind: string; message: string } | null>(null);
    const [usage, setUsage] = useState<AiUsage | null>(null);
    const [guestBlocked, setGuestBlocked] = useState(false);
    const [notice, setNotice] = useState<string | null>(flash?.error ?? null);
    const abortRef = useRef<AbortController | null>(null);

    const cfg = toolConfig(tool);
    const blocked = !!usage && !usage.canUse;

    // Muat workspace sesi untuk pengguna masuk; tamu tetap di mode lokal.
    useEffect(() => {
        if (!user) {
            setSessionsLoaded(true);
            return;
        }
        void (async () => {
            try {
                const data = await listSessions();
                setSessions(data.items);
            } finally {
                setSessionsLoaded(true);
            }
            try {
                setUsage(await getUsage());
            } catch {
                /* biarkan usage kosong */
            }
        })();
    }, [user]);

    // Buka sesi dari query ?sesi= sekali saat masuk halaman.
    const sesiDimuat = useRef(false);
    useEffect(() => {
        if (!user || !sesi || sesiDimuat.current) return;
        sesiDimuat.current = true;
        void bukaSesi(Number(sesi));
        // eslint-disable-next-line react-hooks/exhaustive-deps
    }, [user, sesi]);

    const muatUlangRiwayat = useCallback(async () => {
        if (!user) return;
        try {
            const data = await listSessions();
            setSessions(data.items);
        } catch {
            /* abaikan */
        }
    }, [user]);

    const segarkanUsage = useCallback(async () => {
        if (!user) return;
        try {
            setUsage(await getUsage());
        } catch {
            /* biarkan usage lama */
        }
    }, [user]);

    const bukaSesi = useCallback(async (id: number) => {
        setStreamError(null);
        try {
            const sesi = await getSession(id);
            setTool(sesi.tool);
            setActive({ id: sesi.id, tool: sesi.tool, title: sesi.title, messages: sesi.messages });
        } catch {
            setNotice('Sesi tidak ditemukan');
        }
    }, []);

    const mulaiBaru = useCallback(() => {
        abortRef.current?.abort();
        setActive(null);
        setStreamError(null);
        setStreamText('');
        setStreaming(false);
    }, []);

    const hapusSesi = useCallback(async (id: number) => {
        try {
            await deleteSession(id);
            setSessions((prev) => prev.filter((s) => s.id !== id));
            setActive((prev) => (prev?.id === id ? null : prev));
        } catch {
            setNotice('Gagal menghapus percakapan');
        }
    }, []);

    const bersihkanRiwayat = useCallback(async () => {
        try {
            await clearAllSessions();
            setSessions([]);
            setActive(null);
        } catch {
            setNotice('Gagal membersihkan riwayat');
        }
    }, []);

    /** Finalisasi stream: teks (parsial) jadi pesan assistant di sesi aktif. */
    const finalisasi = useCallback((selesai: boolean, pesanGalat: { kind: string; message: string } | null) => {
        abortRef.current = null;
        setStreaming(false);
        setStreamText('');
        setStreamError(pesanGalat);
        setActive((prev) => {
            if (!prev) return prev;
            const parsial = selesai && streamTextRef.current.trim().length > 0;
            const messages = parsial
                ? [
                      ...prev.messages,
                      { role: 'assistant' as const, text: streamTextRef.current, createdAt: new Date().toISOString() },
                  ]
                : prev.messages;
            return { ...prev, messages };
        });
    }, []);

    // Ref teks stream terkini (finalisasi membaca nilai terakhir, bukan closure).
    const streamTextRef = useRef('');
    useEffect(() => {
        streamTextRef.current = streamText;
    }, [streamText]);

    /** Kirim pesan pengguna masuk dengan streaming SSE (fallback POST). */
    const kirimStream = useCallback(
        async (text: string) => {
            setStreamError(null);
            let idSesi = active?.id ?? null;
            try {
                if (!idSesi) {
                    const sesi = await createSession(tool);
                    idSesi = sesi.id;
                    setActive({ id: sesi.id, tool: sesi.tool, title: sesi.title, messages: sesi.messages });
                }
            } catch (e) {
                setNotice((e as Error).message);
                return false;
            }

            setActive((prev) =>
                prev
                    ? {
                          ...prev,
                          messages: [...prev.messages, { role: 'user', text, createdAt: new Date().toISOString() }],
                      }
                    : prev,
            );

            const controller = new AbortController();
            abortRef.current = controller;
            setStreaming(true);
            setStreamText('');
            streamTextRef.current = '';

            let hasil;
            try {
                hasil = await streamChatMessage(
                    idSesi,
                    text,
                    (chunk) => setStreamText((prev) => prev + chunk),
                    controller.signal,
                );
            } catch (e) {
                if (e instanceof StreamUnavailable) {
                    // Endpoint SSE tidak tersedia → jalur POST existing.
                    abortRef.current = null;
                    setStreaming(false);
                    setStreamText('');
                    return kirimPost(idSesi, text, [], true);
                }
                // Jaringan gagal di tengah stream: pesan parsial tetap tampil.
                finalisasi(true, null);
                setNotice('Koneksi ke layanan AI terputus.');
                void segarkanUsage();
                void muatUlangRiwayat();
                return false;
            }

            if (hasil.kind === 'done') {
                finalisasi(true, null);
                void segarkanUsage();
                void muatUlangRiwayat();
                return true;
            }
            if (hasil.kind === 'aborted') {
                finalisasi(true, null);
                void segarkanUsage();
                void muatUlangRiwayat();
                return false;
            }

            // Event error dari server.
            const { kind, message } = hasil.error;
            if (kind === 'service_unavailable') {
                abortRef.current = null;
                setStreaming(false);
                setStreamText('');
                setStreamError({
                    kind,
                    message: message ?? 'Layanan AI sedang tidak tersedia. Silakan coba lagi beberapa saat.',
                });
                void segarkanUsage();
                return false;
            }
            finalisasi(false, { kind, message: message ?? 'Pesan tidak dapat ditagih. Top-up saldo atau coba lagi.' });
            void segarkanUsage();
            return false;
        },
        [active, tool, finalisasi, segarkanUsage, muatUlangRiwayat],
    );

    /** Jalur POST (fallback streaming & lampiran): hasil final tersimpan. */
    const kirimPost = useCallback(
        async (
            idSesi: number,
            text: string,
            attachments: Array<{ name: string; size: number }>,
            hapusOptimis: boolean,
        ) => {
            setSending(true);
            try {
                const payload: { text: string; attachments?: Array<{ name: string; size: number }> } = { text };
                if (attachments.length > 0) payload.attachments = attachments;
                const res = await fetch(`/api/ai/sessions/${idSesi}/messages`, {
                    method: 'POST',
                    headers: { 'Content-Type': 'application/json' },
                    body: JSON.stringify(payload),
                });
                if (!res.ok) {
                    const body = await res.json().catch(() => null);
                    setNotice(body?.message ?? `Gagal mengirim pesan (HTTP ${res.status})`);
                    if (hapusOptimis) {
                        setActive((prev) => {
                            if (!prev) return prev;
                            let removed = false;
                            const next = [...prev.messages];
                            for (let i = next.length - 1; i >= 0; i--) {
                                if (!removed && next[i].role === 'user' && next[i].text === text) {
                                    next.splice(i, 1);
                                    removed = true;
                                }
                            }
                            return { ...prev, messages: next };
                        });
                    }
                    return false;
                }
                const data = (await res.json()) as {
                    session: { id: number; tool: AiToolId; title: string; messages: AiMessage[] };
                    usage: AiUsage;
                };
                setActive({
                    id: data.session.id,
                    tool: data.session.tool,
                    title: data.session.title,
                    messages: data.session.messages,
                });
                setUsage(data.usage);
                void muatUlangRiwayat();
                return true;
            } finally {
                setSending(false);
            }
        },
        [muatUlangRiwayat],
    );

    /** Pesan tamu: thread lokal di memori, relay POST /api/ai/guest/message. */
    const kirimTamu = useCallback(
        async (text: string, attachments: Array<{ name: string; size: number }>) => {
            setSending(true);
            const pesanUser: AiMessage = {
                role: 'user',
                text,
                ...(attachments.length ? { attachments } : {}),
                createdAt: new Date().toISOString(),
            };
            const dasar = active ?? { id: null, tool, title: 'Coba Tamu', messages: GUEST_SESSION };
            const denganUser: ActiveSession = { ...dasar, messages: [...dasar.messages, pesanUser] };
            setActive(denganUser);
            try {
                const reply = await guestMessage(text);
                setActive({
                    ...denganUser,
                    messages: [
                        ...denganUser.messages,
                        { role: 'assistant', text: reply, createdAt: new Date().toISOString() },
                    ],
                });
                setGuestBlocked(false);
                setSending(false);
                return true;
            } catch (e) {
                setSending(false);
                const status = (e as { status?: number }).status;
                if (status === 401) {
                    setGuestBlocked(true);
                    setNotice('Kuota tamu untuk IP Anda sudah habis. Masuk untuk melanjutkan.');
                } else if (status === 503) {
                    setNotice('Layanan AI sedang tidak tersedia. Silakan coba lagi beberapa saat.');
                } else {
                    setNotice((e as Error).message);
                }
                return false;
            }
        },
        [active, tool],
    );

    const onSend = useCallback(
        (text: string, attachments: Array<{ name: string; size: number }>) => {
            if (!user) {
                void kirimTamu(text, attachments);
            } else if (attachments.length > 0) {
                // Kontrak SSE hanya membawa text — lampiran lewat jalur POST.
                void (async () => {
                    let idSesi = active?.id ?? null;
                    try {
                        if (!idSesi) {
                            const sesi = await createSession(tool);
                            idSesi = sesi.id;
                            setActive({ id: sesi.id, tool: sesi.tool, title: sesi.title, messages: sesi.messages });
                        }
                    } catch (e) {
                        setNotice((e as Error).message);
                        return;
                    }
                    await kirimPost(idSesi, text, attachments, false);
                })();
            } else {
                void kirimStream(text);
            }
        },
        [user, active, tool, kirimTamu, kirimStream, kirimPost],
    );

    const isEmpty = !active;
    const sambutan = (
        <div className="m-auto max-w-xl text-center">
            <span className="eyebrow mb-3 inline-block rounded-full border border-[#1c2735] bg-[#111823] px-3 py-1 text-[10px] font-bold uppercase tracking-[0.18em] text-[#2dd4bf]">
                ARJUNA AI
            </span>
            <h1 className="text-xl font-bold">{cfg.title}</h1>
            <p className="mt-2 text-sm leading-6 text-[#8494a5]">{cfg.intro}</p>
            <div className="mt-5 grid gap-2 sm:grid-cols-2">
                {cfg.suggestions.map((s, i) => (
                    <button
                        key={s}
                        type="button"
                        style={{ '--i': i } as CSSProperties}
                        className="panel px-3.5 py-2.5 text-left text-[13px] text-[#aebccb] hover:border-[#14b8a6]/60 hover:text-[#dde5ed]"
                        onClick={() => window.dispatchEvent(new CustomEvent('arjuna:suggest', { detail: s }))}
                    >
                        {s}
                    </button>
                ))}
            </div>
            {guestBlocked && (
                <div className="panel mt-5 border-[#f43f5e]/40 p-4 text-sm">
                    <p className="font-semibold text-[#fda4af]">Kuota tamu habis ({TAMU_KUOTA} pesan/IP/hari)</p>
                    <p className="mt-1 text-[#8494a5]">
                        Masuk dengan akun untuk melanjutkan, menyimpan riwayat, dan melihat kuota.
                    </p>
                    <Link
                        href="/platform/login"
                        className="mt-3 inline-block rounded-lg bg-[#0d9488] px-4 py-2 text-sm font-semibold text-[#06251f] hover:bg-[#14b8a6]"
                    >
                        Masuk sekarang
                    </Link>
                </div>
            )}
        </div>
    );

    return (
        <div className="chat-shell">
            <Sidebar
                user={user}
                sessions={sessions}
                sessionsLoaded={sessionsLoaded}
                activeSessionId={active?.id ?? null}
                tool={tool}
                onTool={(id) => {
                    setTool(id);
                    mulaiBaru();
                }}
                onOpen={bukaSesi}
                onDelete={hapusSesi}
                onClear={bersihkanRiwayat}
                onNew={mulaiBaru}
            />
            <div className="chat-main">
                {notice && (
                    <div
                        role="alert"
                        className="mx-4 mt-3 rounded-lg border border-[#f59e0b]/40 bg-[#f59e0b]/10 px-3 py-2 text-xs text-[#fcd34d]"
                    >
                        {notice}
                        <button
                            type="button"
                            className="float-right text-[#fcd34d]"
                            onClick={() => setNotice(null)}
                            aria-label="Tutup"
                        >
                            ✕
                        </button>
                    </div>
                )}
                {blocked && user && (
                    <div
                        role="status"
                        className="mx-4 mt-3 rounded-lg border border-[#f59e0b]/40 bg-[#f59e0b]/10 px-4 py-3 text-xs"
                    >
                        <p className="font-semibold text-[#fcd34d]">
                            {usage?.blockReason === 'insufficient_balance'
                                ? `Saldo tidak mencukupi (${usage ? usage.balance.toLocaleString('id-ID') : ''})`
                                : 'Kuota gratis harian habis'}
                        </p>
                        <p className="mt-0.5 text-[#fcd34d]/80">Top-up saldo atau aktifkan Pro untuk melanjutkan.</p>
                        <Link
                            href="/platform/tagihan"
                            className="mt-2 inline-block rounded-lg bg-[#0d9488] px-3 py-1.5 text-[11px] font-semibold text-[#06251f] hover:bg-[#14b8a6]"
                        >
                            Lihat paket & top-up
                        </Link>
                    </div>
                )}
                {isEmpty ? (
                    sambutan
                ) : (
                    <>
                        <div className="flex-none px-4 pt-3 text-xs text-[#8fa1b5]">
                            <h1 className="inline font-semibold text-[#aebccb]">{active?.title}</h1>
                            <span
                                className={`tool-badge tool-badge-${tool === 'medical' ? 'medical' : 'documents'} ml-2`}
                            >
                                {tool === 'medical' ? 'Medis' : 'Dokumen'}
                            </span>
                        </div>
                        <Thread
                            session={active?.messages ?? null}
                            streaming={streaming}
                            streamText={streamText}
                            streamError={streamError}
                        />
                    </>
                )}
                <Composer
                    disabled={sending}
                    streaming={streaming}
                    isGuest={!user}
                    usage={user ? usage : null}
                    onStop={() => abortRef.current?.abort()}
                    onSend={onSend}
                />
            </div>
        </div>
    );
}

// Konsol chat full-bleed: tanpa shell AppLayout.
(Index as ResolvedComponent).layout = Bare;
function Bare({ children }: { children: import('react').ReactNode }) {
    return <>{children}</>;
}
