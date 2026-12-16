import { Link } from '@inertiajs/react';

import { formatIDR, formatMicro, formatNumber } from '../lib/format';
import type { AiUsage, PageProps } from '../types';
import { usePage } from '@inertiajs/react';

/**
 * Dasbor `/`: pengguna masuk melihat kartu saldo/pemakaian/langganan +
 * aksi cepat; tamu melihat kartu ajakan masuk (chat tamu tetap tersedia).
 */
export default function Dashboard({ usage }: { usage?: AiUsage | null }) {
    const { auth, name } = usePage<PageProps>().props;
    const user = auth?.user ?? null;

    if (!user) {
        return (
            <div className="py-10">
                <div className="panel mx-auto max-w-2xl p-8 text-center">
                    <span className="inline-block rounded-full border border-[#1c2735] bg-[#0d1218] px-3 py-1 text-[10px] font-bold uppercase tracking-[0.18em] text-[#2dd4bf]">
                        {name ?? 'Arjuna AI'}
                    </span>
                    <h1 className="mt-4 text-2xl font-bold">Konsol AI untuk dokumen &amp; rekam medis</h1>
                    <p className="mt-3 text-sm leading-6 text-[#8494a5]">
                        Masuk untuk menyimpan riwayat percakapan, memantau kuota/token/biaya, mengelola langganan Pro,
                        dan top-up saldo. Belum punya akun? Coba mode tamu di /chat.
                    </p>
                    <div className="mt-6 flex items-center justify-center gap-3">
                        <Link
                            href="/login"
                            className="rounded-lg bg-[#0d9488] px-5 py-2.5 text-sm font-bold text-[#06251f] hover:bg-[#14b8a6]"
                        >
                            Masuk
                        </Link>
                        <Link
                            href="/register"
                            className="rounded-lg border border-[#263444] px-5 py-2.5 text-sm font-semibold text-[#aebccb] hover:border-[#14b8a6]/60"
                        >
                            Daftar
                        </Link>
                        <Link
                            href="/chat"
                            className="rounded-lg border border-[#263444] px-5 py-2.5 text-sm font-semibold text-[#aebccb] hover:border-[#14b8a6]/60"
                        >
                            Coba sebagai tamu
                        </Link>
                    </div>
                </div>
            </div>
        );
    }

    const proAktif = usage?.plan === 'pro' && usage?.pro.active;

    return (
        <div>
            <div className="mb-5 flex items-end justify-between">
                <div>
                    <h1 className="text-xl font-bold">Dasbor</h1>
                    <p className="text-sm text-[#8494a5]">Selamat datang, {user.name}.</p>
                </div>
                <span className="num rounded-lg border border-[#1c2735] bg-[#111823] px-3 py-1.5 text-xs text-[#8494a5]">
                    Plan{' '}
                    <span className={proAktif ? 'font-bold text-[#6ee7b7]' : 'font-bold text-[#2dd4bf]'}>
                        {usage?.plan ?? '…'}
                    </span>
                </span>
            </div>

            <div className="grid gap-4 sm:grid-cols-3">
                <div className="panel p-5">
                    <p className="text-[10px] font-bold uppercase tracking-widest text-[#5b6b7d]">Saldo</p>
                    <p className="num mt-2 text-2xl font-bold text-[#2dd4bf]">{formatMicro(user.saldoMicro)}</p>
                    <p className="mt-1 text-xs text-[#5b6b7d]">
                        {usage ? `${formatIDR(usage.balance)} dipakai untuk pesan berbayar` : 'Memuat…'}
                    </p>
                    <Link
                        href="/tagihan"
                        className="mt-3 inline-block text-xs font-semibold text-[#2dd4bf] hover:underline"
                    >
                        Top-up saldo →
                    </Link>
                </div>
                <div className="panel p-5">
                    <p className="text-[10px] font-bold uppercase tracking-widest text-[#5b6b7d]">Pemakaian hari ini</p>
                    <p className="num mt-2 text-2xl font-bold">
                        {usage ? `${usage.free.usedToday}/${usage.free.limit}` : '…'}{' '}
                        <span className="text-sm font-normal text-[#8494a5]">pesan</span>
                    </p>
                    <p className="num mt-1 text-xs text-[#5b6b7d]">
                        {usage
                            ? `${formatNumber(usage.tokensUsedToday)} token · ${formatIDR(usage.costUsedToday)}`
                            : 'Memuat…'}
                    </p>
                    <Link
                        href="/pemakaian"
                        className="mt-3 inline-block text-xs font-semibold text-[#2dd4bf] hover:underline"
                    >
                        Detail pemakaian →
                    </Link>
                </div>
                <div className="panel p-5">
                    <p className="text-[10px] font-bold uppercase tracking-widest text-[#5b6b7d]">Langganan</p>
                    <p className="mt-2 text-2xl font-bold">
                        {proAktif ? (
                            <span className="text-[#6ee7b7]">Pro aktif</span>
                        ) : (
                            <span className="text-[#8494a5]">Gratis</span>
                        )}
                    </p>
                    <p className="mt-1 text-xs text-[#5b6b7d]">
                        {usage?.pro.expiresAt
                            ? `Berlaku s.d. ${new Date(usage.pro.expiresAt).toLocaleDateString('id-ID')}`
                            : 'Upgrade untuk pesan tanpa batas kuota harian'}
                    </p>
                    <Link
                        href="/tagihan"
                        className="mt-3 inline-block text-xs font-semibold text-[#2dd4bf] hover:underline"
                    >
                        Paket &amp; upgrade →
                    </Link>
                </div>
            </div>

            <div className="panel mt-5 p-5">
                <p className="text-[10px] font-bold uppercase tracking-widest text-[#5b6b7d]">Aksi cepat</p>
                <div className="mt-3 flex flex-wrap gap-3">
                    <Link
                        href="/chat?tool=documents"
                        className="rounded-lg bg-[#0d9488] px-4 py-2.5 text-sm font-bold text-[#06251f] hover:bg-[#14b8a6]"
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
                        href="/tagihan"
                        className="rounded-lg border border-[#263444] px-4 py-2.5 text-sm font-semibold text-[#aebccb] hover:border-[#14b8a6]/60"
                    >
                        Top-up / Upgrade
                    </Link>
                </div>
            </div>
        </div>
    );
}
