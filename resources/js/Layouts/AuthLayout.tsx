import { Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import type { PageProps } from '../types';

/**
 * Layout polos halaman auth (tema gelap). Tanpa nav; tetap tampilkan
 * banner flash dari shared props.
 */
export default function AuthLayout({ children }: { children: ReactNode }) {
    const { props } = usePage<PageProps>();
    const { flash, status } = props;
    const success = flash?.success ?? status;
    const error = flash?.error;

    return (
        <div className="grid min-h-screen place-items-center bg-[#0a0e13] p-4 text-[#dde5ed]">
            <div className="w-full max-w-md">
                <Link href="/" className="mb-6 flex items-center justify-center gap-2.5">
                    <span className="grid h-10 w-10 place-items-center rounded-xl bg-[#14b8a6] font-mono text-xs font-bold text-[#06251f]">
                        AI
                    </span>
                    <span className="text-xl font-extrabold tracking-tight">
                        Arjuna <span className="text-[#2dd4bf]">AI</span>
                    </span>
                </Link>
                {success && (
                    <div
                        role="status"
                        className="mb-4 rounded-lg border border-[#10b981]/40 bg-[#10b981]/10 px-4 py-3 text-center text-sm font-semibold text-[#6ee7b7]"
                    >
                        {success}
                    </div>
                )}
                {error && (
                    <div
                        role="alert"
                        className="mb-4 rounded-lg border border-[#f43f5e]/40 bg-[#f43f5e]/10 px-4 py-3 text-center text-sm font-semibold text-[#fda4af]"
                    >
                        {error}
                    </div>
                )}
                <main className="rounded-2xl border border-[#1c2735] bg-[#111823] p-6 shadow-[0_20px_50px_-20px_rgba(0,0,0,0.6)] sm:p-8">
                    {children}
                </main>
            </div>
        </div>
    );
}
