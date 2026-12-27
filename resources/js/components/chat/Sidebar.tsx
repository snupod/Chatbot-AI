import { useMemo, useState } from 'react';
import { Link } from '@inertiajs/react';

import { timeAgo } from '../../lib/format';
import { TOOL_LIST, toolBadge, toolConfig } from '../../lib/tools';
import type { AiSessionSummary, AuthUser, AiToolId } from '../../types';

const FILTER_LABEL: Record<string, string> = { all: 'Semua', documents: 'Dokumen', medical: 'Medis' };

/** Baris riwayat: judul + badge tool + waktu + hapus (konfirmasi inline). */
function HistoryItem({
    title,
    tool,
    updatedAt,
    active,
    onOpen,
    onDelete,
}: {
    title: string;
    tool: string;
    updatedAt: string;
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
            <div className="min-w-0 flex-1">
                <div className="truncate" title={title}>
                    {title}
                </div>
                <div className="mt-0.5 flex items-center gap-1.5 text-[10px] text-[#5b6b7d]">
                    <span className={`tool-badge tool-badge-${tool === 'medical' ? 'medical' : 'documents'}`}>
                        {toolBadge(tool)}
                    </span>
                    <span>{timeAgo(updatedAt)}</span>
                </div>
            </div>
            {confirming ? (
                <span className="flex flex-none gap-1" onClick={(e) => e.stopPropagation()}>
                    <button
                        type="button"
                        className="rounded border border-[#f43f5e]/50 px-1.5 py-0.5 text-[10px] text-[#fda4af]"
                        onClick={() => {
                            setConfirming(false);
                            onDelete();
                        }}
                    >
                        Hapus
                    </button>
                    <button
                        type="button"
                        className="rounded border border-[#263444] px-1.5 py-0.5 text-[10px] text-[#8494a5]"
                        onClick={() => setConfirming(false)}
                    >
                        Batal
                    </button>
                </span>
            ) : (
                <button
                    type="button"
                    className="flex-none rounded px-1 text-[#5b6b7d] hover:text-[#f43f5e]"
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

export interface SidebarProps {
    user: AuthUser | null;
    sessions: AiSessionSummary[];
    sessionsLoaded: boolean;
    activeSessionId: number | null;
    tool: AiToolId;
    onTool: (tool: AiToolId) => void;
    onOpen: (id: number) => void;
    onDelete: (id: number) => void;
    onClear: () => void;
    onNew: () => void;
}

/** Sidebar konsol chat: chat baru, pilih tool, riwayat per tool, akun. */
export function Sidebar({
    user,
    sessions,
    sessionsLoaded,
    activeSessionId,
    tool,
    onTool,
    onOpen,
    onDelete,
    onClear,
    onNew,
}: SidebarProps) {
    const [filter, setFilter] = useState<'all' | AiToolId>('all');
    const [query, setQuery] = useState('');
    const [confirmClear, setConfirmClear] = useState(false);

    const filtered = useMemo(
        () =>
            sessions.filter(
                (s) =>
                    (filter === 'all' || s.tool === filter) &&
                    (!query.trim() || s.title.toLowerCase().includes(query.trim().toLowerCase())),
            ),
        [sessions, filter, query],
    );

    return (
        <aside className="flex w-72 flex-none flex-col border-r border-[#1c2735] bg-[#0d1218]">
            <div className="flex items-center gap-2 px-4 py-4">
                <Link
                    href="/"
                    className="grid h-8 w-8 flex-none place-items-center rounded-lg bg-[#14b8a6] font-mono text-[10px] font-bold text-[#042f2e]"
                >
                    AI
                </Link>
                <Link href="/" className="flex-1 truncate text-sm font-bold tracking-tight">
                    Arjuna <span className="text-[#2dd4bf]">AI</span>
                </Link>
            </div>

            <div className="px-3">
                <button
                    type="button"
                    className="flex w-full items-center justify-center gap-2 rounded-lg bg-[#14b8a6] px-3 py-2 text-sm font-semibold text-[#042f2e] hover:bg-[#2dd4bf]"
                    onClick={onNew}
                >
                    + Chat baru
                </button>
            </div>

            <div className="mt-4 px-3">
                <p className="px-1 pb-1 text-[10px] font-bold uppercase tracking-widest text-[#8fa1b5]">Tool AI</p>
                {TOOL_LIST.map((id) => (
                    <button
                        key={id}
                        type="button"
                        className={`flex w-full flex-col items-start rounded-lg px-2.5 py-1.5 text-left text-[13px] ${
                            tool === id ? 'bg-[#151d29] text-[#dde5ed]' : 'text-[#aebccb] hover:bg-[#111823]'
                        }`}
                        onClick={() => onTool(id)}
                    >
                        <span className="font-medium">{toolConfig(id).name}</span>
                        <span className="text-[10px] text-[#8fa1b5]">{toolConfig(id).subtitle}</span>
                    </button>
                ))}
            </div>

            {user && (
                <div className="mt-4 flex min-h-0 flex-1 flex-col px-3">
                    <div className="flex items-center justify-between px-1 pb-1">
                        <p className="text-[10px] font-bold uppercase tracking-widest text-[#8fa1b5]">
                            Riwayat · {FILTER_LABEL[filter]}
                        </p>
                        {sessions.length > 0 &&
                            (confirmClear ? (
                                <span className="flex flex-none gap-1">
                                    <button
                                        type="button"
                                        className="rounded border border-[#f43f5e]/60 px-1.5 py-0.5 text-[10px] font-semibold text-[#fda4af] hover:bg-[#f43f5e]/15"
                                        onClick={() => {
                                            setConfirmClear(false);
                                            onClear();
                                        }}
                                    >
                                        Hapus semua
                                    </button>
                                    <button
                                        type="button"
                                        className="rounded border border-[#263444] px-1.5 py-0.5 text-[10px] text-[#aebccb] hover:text-[#dde5ed]"
                                        onClick={() => setConfirmClear(false)}
                                    >
                                        Batal
                                    </button>
                                </span>
                            ) : (
                                <button
                                    type="button"
                                    className="text-[10px] text-[#8fa1b5] hover:text-[#fda4af]"
                                    onClick={() => setConfirmClear(true)}
                                    title="Bersihkan semua riwayat"
                                >
                                    Bersihkan
                                </button>
                            ))}
                    </div>
                    <div className="flex flex-none gap-1 px-1 pb-1.5">
                        {(['all', ...TOOL_LIST] as const).map((id) => (
                            <button
                                key={id}
                                type="button"
                                className={`rounded-md px-2 py-0.5 text-[10px] ${
                                    filter === id
                                        ? 'bg-[#1c2735] text-[#dde5ed]'
                                        : 'text-[#8fa1b5] hover:text-[#dde5ed]'
                                }`}
                                onClick={() => setFilter(id)}
                            >
                                {FILTER_LABEL[id]}
                            </button>
                        ))}
                    </div>
                    <input
                        type="text"
                        value={query}
                        onChange={(e) => setQuery(e.target.value)}
                        placeholder="Cari percakapan…"
                        aria-label="Cari percakapan"
                        className="mb-1.5 w-full rounded-md border border-[#1c2735] bg-[#0a0e13] px-2.5 py-1.5 text-xs outline-none focus:border-[#14b8a6]"
                    />
                    <div className="min-h-0 flex-1 overflow-y-auto pb-2">
                        {!sessionsLoaded ? (
                            <div className="px-1 py-3 text-xs text-[#5b6b7d]">Memuat riwayat…</div>
                        ) : filtered.length === 0 ? (
                            <div className="px-1 py-3 text-xs text-[#5b6b7d]">
                                {sessions.length === 0
                                    ? 'Belum ada riwayat. Mulai percakapan baru.'
                                    : 'Tidak ada percakapan yang cocok.'}
                            </div>
                        ) : (
                            filtered.map((s) => (
                                <HistoryItem
                                    key={s.id}
                                    title={s.title}
                                    tool={s.tool}
                                    updatedAt={s.updatedAt}
                                    active={s.id === activeSessionId}
                                    onOpen={() => onOpen(s.id)}
                                    onDelete={() => onDelete(s.id)}
                                />
                            ))
                        )}
                    </div>
                </div>
            )}

            <div className="mt-auto flex-none border-t border-[#1c2735] p-3">
                {user ? (
                    <div className="flex items-center gap-2">
                        <div className="min-w-0 flex-1">
                            <div className="truncate text-xs font-semibold" title={user.name}>
                                {user.name}
                            </div>
                            <div className="truncate text-[10px] text-[#5b6b7d]" title={user.email}>
                                {user.email}
                            </div>
                        </div>
                        <Link
                            href="/platform/logout"
                            method="post"
                            as="button"
                            className="flex-none rounded-md border border-[#263444] px-2 py-1 text-[11px] text-[#8494a5] hover:border-[#f43f5e]/60 hover:text-[#fda4af]"
                        >
                            Keluar
                        </Link>
                    </div>
                ) : (
                    <div className="flex items-center justify-between gap-2">
                        <span className="text-[11px] text-[#8fa1b5]">Mode tamu</span>
                        <Link
                            href="/platform/login"
                            className="rounded-md bg-[#14b8a6] px-2.5 py-1 text-[11px] font-semibold text-[#042f2e] hover:bg-[#2dd4bf]"
                        >
                            Masuk
                        </Link>
                    </div>
                )}
            </div>
        </aside>
    );
}
