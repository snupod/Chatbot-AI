import { Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import type { PageProps } from '../types';

const NAV = [
    { href: '/#fitur', label: 'Fitur' },
    { href: '/#cara-kerja', label: 'Cara kerja' },
    { href: '/#harga', label: 'Harga' },
];

/**
 * Shell halaman marketing publik (tema terang, brand teal): wordmark, nav
 * anchor (Fitur, Cara kerja, Harga), CTA Masuk/Daftar, dan footer. Berbeda
 * dari shell platform gelap — pengunjung tak melihat kartu billing di sini.
 */
export default function MarketingLayout({ children }: { children: ReactNode }) {
    const { props } = usePage<PageProps>();
    const { auth } = props;
    const user = auth?.user ?? null;

    return (
        <div className="min-h-screen bg-white text-[#0d1218]">
            <header className="sticky top-0 z-40 border-b border-black/5 bg-white/90 backdrop-blur">
                <div className="mx-auto flex h-16 max-w-6xl items-center gap-8 px-4">
                    <Link href="/" className="flex items-center gap-2.5">
                        <span className="grid h-8 w-8 place-items-center rounded-lg bg-[#14b8a6] font-mono text-[10px] font-bold text-white">
                            AI
                        </span>
                        <span className="text-[15px] font-extrabold tracking-tight">
                            Arjuna <span className="text-[#0d9488]">AI</span>
                        </span>
                    </Link>
                    <nav className="hidden items-center gap-1 sm:flex">
                        {NAV.map((item) => (
                            <a
                                key={item.href}
                                href={item.href}
                                className="rounded-lg px-3 py-1.5 text-sm text-[#4a5a6a] hover:bg-black/5 hover:text-[#0d1218]"
                            >
                                {item.label}
                            </a>
                        ))}
                    </nav>
                    <div className="ml-auto flex items-center gap-2">
                        {user ? (
                            <Link
                                href="/platform"
                                className="rounded-lg bg-[#0d9488] px-4 py-2 text-sm font-semibold text-white hover:bg-[#14b8a6]"
                            >
                                Buka platform
                            </Link>
                        ) : (
                            <>
                                <Link
                                    href="/platform/login"
                                    className="rounded-lg px-3 py-2 text-sm font-medium text-[#0d1218] hover:bg-black/5"
                                >
                                    Masuk
                                </Link>
                                <Link
                                    href="/platform/register"
                                    className="rounded-lg bg-[#0d9488] px-4 py-2 text-sm font-semibold text-white hover:bg-[#14b8a6]"
                                >
                                    Mulai gratis
                                </Link>
                            </>
                        )}
                    </div>
                </div>
            </header>
            <main>{children}</main>
            <footer className="border-t border-black/5 bg-[#fafcfc]">
                <div className="mx-auto flex max-w-6xl flex-col gap-3 px-4 py-10 sm:flex-row sm:items-center sm:justify-between">
                    <div className="flex items-center gap-2.5">
                        <span className="grid h-7 w-7 place-items-center rounded-lg bg-[#14b8a6] font-mono text-[9px] font-bold text-white">
                            AI
                        </span>
                        <span className="text-sm font-bold">
                            Arjuna <span className="text-[#0d9488]">AI</span>
                        </span>
                    </div>
                    <p className="text-xs text-[#7a8896]">
                        Asisten AI Dokumen &amp; Medis — platform Web AI terpisah; API tetap tersedia untuk klien
                        ber-token Bearer.
                    </p>
                    <div className="flex items-center gap-4 text-sm">
                        <a href="/#fitur" className="text-[#4a5a6a] hover:text-[#0d1218]">
                            Fitur
                        </a>
                        <a href="/#harga" className="text-[#4a5a6a] hover:text-[#0d1218]">
                            Harga
                        </a>
                        <Link href="/platform/login" className="text-[#0d9488] hover:underline">
                            Masuk
                        </Link>
                    </div>
                </div>
            </footer>
        </div>
    );
}
