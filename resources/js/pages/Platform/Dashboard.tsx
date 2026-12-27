import { Link, usePage } from '@inertiajs/react';

import { formatIDR, formatMicro, formatNumber, labelPlan } from '../../lib/format';
import type { AiUsage, PageProps } from '../../types';

/**
 * Dasbor `/platform` (wajib sesi): kartu saldo/pemakaian/langganan + aksi
 * cepat. Tamu dialihkan ke /platform/login oleh middleware Authenticate.
 */
export default function Dashboard({ usage }: { usage?: AiUsage | null }) {
    const { auth } = usePage<PageProps>().props;
    const user = auth?.user;
    if (!user) return null; // Halaman wajib sesi — tamu tak pernah sampai sini.

    const proAktif = usage?.plan === 'pro' && usage?.pro.active;

    return (
        <div>
            <div className="mb-5 flex items-end justify-between">
                <div>
                    <h1 className="text-xl font-bold">Dasbor</h1>
                    <p className="text-sm text-[#8494a5]">Selamat datang, {user.name}.</p>
                </div>
                <span className="num rounded-lg border border-[#1c2735] bg-[#111823] px-3 py-1.5 text-xs text-[#aebccb]">
                    Paket{' '}
                    <span className={proAktif ? 'font-bold text-[#6ee7b7]' : 'font-bold text-[#2dd4bf]'}>
                        {usage ? labelPlan(usage.plan) : '…'}
                    </span>
                </span>
            </div>

            <div className="grid gap-4 sm:grid-cols-3">
                <div className="panel p-5">
                    <p className="text-[10px] font-bold uppercase tracking-widest text-[#8fa1b5]">Saldo</p>
                    <p className="num mt-2 text-2xl font-bold text-[#2dd4bf]">{formatMicro(user.saldoMicro)}</p>
                    <p className="mt-1 text-xs text-[#8fa1b5]">
                        {usage ? `${formatIDR(usage.balance)} dipakai untuk pesan berbayar` : 'Memuat…'}
                    </p>
                    <Link
                        href="/platform/tagihan"
                        className="mt-3 inline-block text-xs font-semibold text-[#2dd4bf] hover:underline"
                    >
                        Top-up saldo →
                    </Link>
                </div>
                <div className="panel p-5">
                    <p className="text-[10px] font-bold uppercase tracking-widest text-[#8fa1b5]">Pemakaian hari ini</p>
                    <p className="num mt-2 text-2xl font-bold">
                        {usage ? `${usage.free.usedToday}/${usage.free.limit}` : '…'}{' '}
                        <span className="text-sm font-normal text-[#aebccb]">pesan</span>
                    </p>
                    <p className="num mt-1 text-xs text-[#8fa1b5]">
                        {usage
                            ? `${formatNumber(usage.tokensUsedToday)} token · ${formatIDR(usage.costUsedToday)}`
                            : 'Memuat…'}
                    </p>
                    <Link
                        href="/platform/pemakaian"
                        className="mt-3 inline-block text-xs font-semibold text-[#2dd4bf] hover:underline"
                    >
                        Detail pemakaian →
                    </Link>
                </div>
                <div className="panel p-5">
                    <p className="text-[10px] font-bold uppercase tracking-widest text-[#8fa1b5]">Langganan</p>
                    <p className="mt-2 text-2xl font-bold">
                        {proAktif ? (
                            <span className="text-[#6ee7b7]">Pro aktif</span>
                        ) : (
                            <span className="text-[#aebccb]">Gratis</span>
                        )}
                    </p>
                    <p className="mt-1 text-xs text-[#8fa1b5]">
                        {usage?.pro.expiresAt
                            ? `Berlaku s.d. ${new Date(usage.pro.expiresAt).toLocaleDateString('id-ID')}`
                            : 'Upgrade untuk pesan tanpa batas kuota harian'}
                    </p>
                    <Link
                        href="/platform/tagihan"
                        className="mt-3 inline-block text-xs font-semibold text-[#2dd4bf] hover:underline"
                    >
                        Paket &amp; upgrade →
                    </Link>
                </div>
            </div>

            <div className="panel mt-5 p-5">
                <p className="text-[10px] font-bold uppercase tracking-widest text-[#8fa1b5]">Aksi cepat</p>
                <div className="mt-3 flex flex-wrap gap-3">
                    <Link
                        href="/chat?tool=documents"
                        className="rounded-lg bg-[#14b8a6] px-4 py-2.5 text-sm font-bold text-[#042f2e] hover:bg-[#2dd4bf]"
                    >
                        Mulai chat Dokumen
                    </Link>
                    <Link
                        href="/chat?tool=medical"
                        className="rounded-lg border border-[#f59e0b]/50 px-4 py-2.5 text-sm font-semibold text-[#fcd34d] hover:bg-[#f59e0b]/10"
                    >
                        Mulai chat Medis
                    </Link>
                    <Link
                        href="/platform/tagihan"
                        className="rounded-lg border border-[#263444] px-4 py-2.5 text-sm font-semibold text-[#aebccb] hover:border-[#14b8a6]/60"
                    >
                        Top-up / Upgrade
                    </Link>
                </div>
            </div>
        </div>
    );
}
