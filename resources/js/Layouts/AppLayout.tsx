import { useEffect, useRef, useState } from 'react';
import { Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import type { PageProps } from '../types';
import { formatMicro, labelOrderStatus, labelRole } from '../lib/format';

const NAV = [
    { href: '/platform', label: 'Dasbor' },
    { href: '/chat', label: 'Chat' },
    { href: '/platform/pemakaian', label: 'Pemakaian' },
    { href: '/platform/tagihan', label: 'Tagihan' },
    { href: '/platform/pengaturan', label: 'Pengaturan' },
];

/**
 * Shell platform gelap (area /platform): wordmark "Arjuna AI", nav internal,
 * chip akun dengan saldo monospace, tombol keluar. Banner flash tampil di
 * bawah topbar.
 */
export default function AppLayout({ children }: { children: ReactNode }) {
    const { props } = usePage<PageProps>();
    const { name, auth, flash, status } = props;
    const user = auth?.user ?? null;
    const success = flash?.success ?? status;
    const error = flash?.error;
    const [menuOpen, setMenuOpen] = useState(false);
    const menuWrapRef = useRef<HTMLDivElement>(null);

    useEffect(() => {
        if (!menuOpen) return;
        const onKey = (e: KeyboardEvent) => {
            if (e.key === 'Escape') setMenuOpen(false);
        };
        const onMouseDown = (e: MouseEvent) => {
            if (menuWrapRef.current && !menuWrapRef.current.contains(e.target as Node)) {
                setMenuOpen(false);
            }
        };
        window.addEventListener('keydown', onKey);
        window.addEventListener('mousedown', onMouseDown);
        return () => {
            window.removeEventListener('keydown', onKey);
            window.removeEventListener('mousedown', onMouseDown);
        };
    }, [menuOpen]);

    return (
        <div className="min-h-screen">
            <header className="sticky top-0 z-40 border-b border-[#1c2735] bg-[#0d1218]/95 backdrop-blur">
                <div className="mx-auto flex h-14 max-w-6xl items-center gap-4 px-4 md:gap-6">
                    <Link href="/" className="flex shrink-0 items-center gap-2.5">
                        <span className="grid h-8 w-8 place-items-center rounded-lg bg-[#14b8a6] font-mono text-[10px] font-bold text-[#042f2e]">
                            AI
                        </span>
                        <span className="text-[15px] font-bold tracking-tight">
                            Arjuna <span className="text-[#2dd4bf]">AI</span>
                        </span>
                    </Link>
                    <nav className="hidden items-center gap-1 md:flex">
                        {NAV.map((item) => (
                            <Link
                                key={item.href}
                                href={item.href}
                                className="rounded-lg px-3 py-1.5 text-sm text-[#aebccb] hover:bg-[#111823] hover:text-[#dde5ed]"
                            >
                                {item.label}
                            </Link>
                        ))}
                    </nav>
                    <div className="ml-auto flex items-center gap-2 sm:gap-3">
                        {user ? (
                            <div className="relative" ref={menuWrapRef}>
                                <button
                                    type="button"
                                    className="flex items-center gap-2 rounded-lg border border-[#1c2735] bg-[#111823] px-2.5 py-1.5 text-xs hover:border-[#263444] sm:px-3"
                                    onClick={() => setMenuOpen((v) => !v)}
                                    aria-haspopup="menu"
                                    aria-expanded={menuOpen}
                                >
                                    <span className="grid h-6 w-6 place-items-center rounded-md bg-[#14b8a6]/15 font-mono text-[10px] font-bold text-[#2dd4bf]">
                                        {user.name.slice(0, 2).toUpperCase()}
                                    </span>
                                    <span className="hidden max-w-[140px] truncate font-semibold text-[#dde5ed] sm:inline">
                                        {user.name}
                                    </span>
                                    <span className="num text-[11px] text-[#2dd4bf]">
                                        {formatMicro(user.saldoMicro)}
                                    </span>
                                </button>
                                {menuOpen && (
                                    <div
                                        role="menu"
                                        className="absolute right-0 z-50 mt-1 w-56 rounded-xl border border-[#1c2735] bg-[#111823] p-1.5 shadow-xl"
                                    >
                                        <div className="px-2.5 py-2">
                                            <div className="truncate text-xs font-semibold" title={user.email}>
                                                {user.email}
                                            </div>
                                            <div className="mt-0.5 flex items-center justify-between text-[10px] text-[#8fa1b5]">
                                                <span className="uppercase tracking-wider">{labelRole(user.role)}</span>
                                                <span className="num text-[#2dd4bf]">
                                                    {formatMicro(user.saldoMicro)}
                                                </span>
                                            </div>
                                            {user.langganan && (
                                                <div className="mt-1 rounded-md bg-[#0a0e13] px-2 py-1 text-[10px] text-[#aebccb]">
                                                    Langganan:{' '}
                                                    <span className="font-semibold text-[#34d399]">
                                                        {labelOrderStatus(user.langganan.status)}
                                                    </span>
                                                    {user.langganan.expiresAt && (
                                                        <>
                                                            {' '}
                                                            · s.d.{' '}
                                                            {new Date(user.langganan.expiresAt).toLocaleDateString(
                                                                'id-ID',
                                                            )}
                                                        </>
                                                    )}
                                                </div>
                                            )}
                                        </div>
                                        <Link
                                            href="/platform/pengaturan"
                                            onClick={() => setMenuOpen(false)}
                                            className="block rounded-lg px-2.5 py-1.5 text-xs text-[#aebccb] hover:bg-[#151d29]"
                                            role="menuitem"
                                        >
                                            Pengaturan akun
                                        </Link>
                                        <Link
                                            href="/platform/logout"
                                            method="post"
                                            as="button"
                                            onClick={() => setMenuOpen(false)}
                                            className="block w-full rounded-lg px-2.5 py-1.5 text-left text-xs text-[#fda4af] hover:bg-[#151d29]"
                                            role="menuitem"
                                        >
                                            Keluar
                                        </Link>
                                    </div>
                                )}
                            </div>
                        ) : (
                            <div className="flex items-center gap-2">
                                <Link
                                    href="/platform/login"
                                    className="rounded-lg px-3 py-1.5 text-sm text-[#aebccb] hover:text-[#dde5ed]"
                                >
                                    Masuk
                                </Link>
                                <Link
                                    href="/platform/register"
                                    className="rounded-lg bg-[#14b8a6] px-3 py-1.5 text-sm font-semibold text-[#042f2e] hover:bg-[#2dd4bf]"
                                >
                                    Daftar
                                </Link>
                            </div>
                        )}
                    </div>
                </div>
                <nav
                    aria-label="Navigasi mobile"
                    className="flex items-center gap-1 overflow-x-auto border-t border-[#1c2735]/70 px-3 py-1.5 md:hidden"
                >
                    {NAV.map((item) => (
                        <Link
                            key={item.href}
                            href={item.href}
                            className="shrink-0 rounded-lg px-3 py-1.5 text-xs font-medium text-[#aebccb] hover:bg-[#111823] hover:text-[#dde5ed]"
                        >
                            {item.label}
                        </Link>
                    ))}
                </nav>
            </header>
            {success && (
                <div role="status" className="mx-auto mt-4 max-w-6xl px-4">
                    <div className="rounded-lg border border-[#10b981]/40 bg-[#10b981]/10 px-4 py-2.5 text-sm text-[#6ee7b7]">
                        {success}
                    </div>
                </div>
            )}
            {error && (
                <div role="alert" className="mx-auto mt-4 max-w-6xl px-4">
                    <div className="rounded-lg border border-[#f43f5e]/40 bg-[#f43f5e]/10 px-4 py-2.5 text-sm text-[#fda4af]">
                        {error}
                    </div>
                </div>
            )}
            <main className="mx-auto max-w-6xl px-4 py-6">{children}</main>
            <footer className="mx-auto max-w-6xl px-4 pb-8 text-center text-[11px] text-[#8fa1b5]">
                {name ?? 'Arjuna AI'} — platform Web AI terpisah; backend API tetap tersedia untuk klien ber-token
                Bearer.
            </footer>
        </div>
    );
}
