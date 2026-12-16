import { Link } from '@inertiajs/react';
import type { ResolvedComponent } from '@inertiajs/react';

import MarketingLayout from '../../Layouts/MarketingLayout';

/** Kartu satu produk (Dokumen / Medis) di seksi fitur. */
function ProdukCard({
    judul,
    deskripsi,
    poin,
    badge,
    warnaBadge,
}: {
    judul: string;
    deskripsi: string;
    poin: string[];
    badge: string;
    warnaBadge: string;
}) {
    return (
        <div className="flex flex-col rounded-2xl border border-black/10 bg-white p-6 shadow-[0_1px_2px_rgba(13,18,24,0.04)]">
            <span
                className={`inline-block w-fit rounded-full px-3 py-1 text-[10px] font-bold uppercase tracking-[0.16em] ${warnaBadge}`}
            >
                {badge}
            </span>
            <h3 className="mt-4 text-xl font-bold tracking-tight">{judul}</h3>
            <p className="mt-2 text-sm leading-6 text-[#4a5a6a]">{deskripsi}</p>
            <ul className="mt-4 space-y-2 text-sm text-[#0d1218]">
                {poin.map((p) => (
                    <li key={p} className="flex gap-2.5">
                        <span className="mt-1.5 h-1.5 w-1.5 flex-none rounded-full bg-[#14b8a6]" />
                        {p}
                    </li>
                ))}
            </ul>
        </div>
    );
}

/**
 * Beranda marketing publik `/` (gaya openai.com/id-ID): hero produk, fitur
 * per produk, cara kerja, teaser harga, CTA. Halaman aplikasi penuh ada di
 * area /platform.
 */
export default function Home() {
    return (
        <>
            {/* Hero */}
            <section className="mx-auto max-w-6xl px-4 pb-20 pt-20 text-center sm:pt-28">
                <span className="inline-block rounded-full border border-[#14b8a6]/30 bg-[#14b8a6]/10 px-4 py-1.5 text-[11px] font-bold uppercase tracking-[0.18em] text-[#0d9488]">
                    Asisten AI Dokumen &amp; Medis
                </span>
                <h1 className="mx-auto mt-6 max-w-3xl text-4xl font-extrabold leading-tight tracking-tight sm:text-6xl">
                    Tanya apa saja ke dokumen dan rekam medis Anda —{' '}
                    <span className="text-[#0d9488]">jawaban langsung terkutip sumbernya.</span>
                </h1>
                <p className="mx-auto mt-6 max-w-2xl text-base leading-7 text-[#4a5a6a] sm:text-lg">
                    Arjuna AI membantu menelusuri dokumen kerja dan informasi medis dalam bahasa sehari-hari: kirim
                    pertanyaan, dapat jawaban ringkas dengan riwayat tersimpan, kuota jelas, dan biaya per pemakaian.
                </p>
                <div className="mt-10 flex flex-wrap items-center justify-center gap-3">
                    <Link
                        href="/platform/register"
                        className="rounded-xl bg-[#0d9488] px-7 py-3.5 text-sm font-bold text-white hover:bg-[#14b8a6]"
                    >
                        Mulai gratis
                    </Link>
                    <Link
                        href="/platform/chat"
                        className="rounded-xl border border-black/15 px-7 py-3.5 text-sm font-semibold text-[#0d1218] hover:border-[#14b8a6]/60"
                    >
                        Coba tanpa akun
                    </Link>
                </div>
                <p className="mt-4 text-xs text-[#7a8896]">
                    Kuota gratis harian — tanpa kartu kredit. Sudah punya akun?{' '}
                    <Link href="/platform/login" className="text-[#0d9488] hover:underline">
                        Masuk
                    </Link>
                </p>
            </section>

            {/* Fitur per produk */}
            <section id="fitur" className="mx-auto max-w-6xl scroll-mt-20 px-4 py-20">
                <h2 className="text-center text-3xl font-extrabold tracking-tight">Dua asisten, satu tempat</h2>
                <p className="mx-auto mt-3 max-w-xl text-center text-sm leading-6 text-[#4a5a6a]">
                    Setiap produk punya ruang kerja sendiri — riwayat percakapan terpisah per tool, kuota terlihat,
                    streaming jawaban seketika.
                </p>
                <div className="mt-10 grid gap-5 md:grid-cols-2">
                    <ProdukCard
                        badge="Arjuna Documents"
                        warnaBadge="bg-[#14b8a6]/10 text-[#0d9488]"
                        judul="Jawaban dari dokumen Anda"
                        deskripsi="Lampirkan kontrak, laporan, atau SOP, lalu tanyakan isinya. Sesi tersimpan agar penelusuran bisa dilanjutkan kapan saja."
                        poin={[
                            'Tanya-jawab dokumen dengan streaming jawaban',
                            'Riwayat sesi per topik — buka kembali, lanjutkan diskusi',
                            'Konversi bahasa teknis jadi ringkasan siap pakai',
                        ]}
                    />
                    <ProdukCard
                        badge="Arjuna Medical"
                        warnaBadge="bg-[#f59e0b]/10 text-[#b45309]"
                        judul="Penjelasan medis yang mudah dipahami"
                        deskripsi="Terjemahkan istilah medis dan hasil pemeriksaan menjadi penjelasan bertahap dalam bahasa sehari-hari."
                        poin={[
                            'Penjelasan diagnosis & istilah medis bertahap',
                            'Pertanyaan lanjutan memakai konteks percakapan yang sama',
                            'Penanda jelas bila jawaban perlu verifikasi dokter',
                        ]}
                    />
                </div>
            </section>

            {/* Cara kerja */}
            <section id="cara-kerja" className="scroll-mt-20 bg-[#fafcfc] py-20">
                <div className="mx-auto max-w-6xl px-4">
                    <h2 className="text-center text-3xl font-extrabold tracking-tight">Cara kerjanya sederhana</h2>
                    <div className="mt-10 grid gap-5 sm:grid-cols-3">
                        {[
                            {
                                n: '1',
                                judul: 'Buat akun gratis',
                                isi: 'Daftar dengan email — langsung aktif tanpa verifikasi, kuota harian tersedia begitu masuk.',
                            },
                            {
                                n: '2',
                                judul: 'Pilih tool & tanya',
                                isi: 'Dokumen atau Medis. Kirim pertanyaan (dengan lampiran bila perlu) dan jawaban mengalir seketika.',
                            },
                            {
                                n: '3',
                                judul: 'Pantau pemakaian',
                                isi: 'Kuota, token, dan biaya terlihat per hari. Perlu lebih? Naik ke Pro atau top-up saldo.',
                            },
                        ].map((s) => (
                            <div key={s.n} className="rounded-2xl border border-black/10 bg-white p-6">
                                <span className="num grid h-9 w-9 place-items-center rounded-full bg-[#0d9488] text-sm font-bold text-white">
                                    {s.n}
                                </span>
                                <h3 className="mt-4 font-bold">{s.judul}</h3>
                                <p className="mt-2 text-sm leading-6 text-[#4a5a6a]">{s.isi}</p>
                            </div>
                        ))}
                    </div>
                </div>
            </section>

            {/* Teaser harga */}
            <section id="harga" className="mx-auto max-w-6xl scroll-mt-20 px-4 py-20">
                <h2 className="text-center text-3xl font-extrabold tracking-tight">Harga yang transparan</h2>
                <p className="mx-auto mt-3 max-w-xl text-center text-sm leading-6 text-[#4a5a6a]">
                    Mulai gratis, bayar sesuai pemakaian. Detail paket lengkap ada di dalam platform setelah masuk.
                </p>
                <div className="mt-10 grid gap-5 sm:grid-cols-3">
                    {[
                        {
                            judul: 'Gratis',
                            harga: 'Rp0',
                            isi: 'Kuota pesan gratis tiap hari untuk kedua tool — cukup untuk mencoba sehari-hari.',
                            cta: 'Mulai gratis',
                            tujuan: '/platform/register',
                            sorot: false,
                        },
                        {
                            judul: 'Pro',
                            harga: 'per bulan',
                            isi: 'Langganan tanpa batas kuota harian, berlaku sesuai durasi paket yang dipilih.',
                            cta: 'Lihat paket Pro',
                            tujuan: '/platform/register',
                            sorot: true,
                        },
                        {
                            judul: 'Top-up',
                            harga: 'sesuai kebutuhan',
                            isi: 'Isi saldo sekali pakai — biaya pesan dipotong dari saldo, tanpa langganan.',
                            cta: 'Isi saldo',
                            tujuan: '/platform/register',
                            sorot: false,
                        },
                    ].map((p) => (
                        <div
                            key={p.judul}
                            className={`flex flex-col rounded-2xl border p-6 ${
                                p.sorot ? 'border-[#14b8a6]/60 bg-[#14b8a6]/5' : 'border-black/10 bg-white'
                            }`}
                        >
                            <h3 className="font-bold">{p.judul}</h3>
                            <p className="num mt-2 text-2xl font-extrabold text-[#0d9488]">{p.harga}</p>
                            <p className="mt-3 flex-1 text-sm leading-6 text-[#4a5a6a]">{p.isi}</p>
                            <Link
                                href={p.tujuan}
                                className={`mt-5 w-fit rounded-lg px-4 py-2 text-sm font-bold ${
                                    p.sorot
                                        ? 'bg-[#0d9488] text-white hover:bg-[#14b8a6]'
                                        : 'border border-black/15 text-[#0d1218] hover:border-[#14b8a6]/60'
                                }`}
                            >
                                {p.cta}
                            </Link>
                        </div>
                    ))}
                </div>
            </section>

            {/* CTA penutup */}
            <section className="bg-[#0d1218] py-20 text-white">
                <div className="mx-auto max-w-3xl px-4 text-center">
                    <h2 className="text-3xl font-extrabold tracking-tight">Mulai dari kuota gratis hari ini.</h2>
                    <p className="mx-auto mt-3 max-w-xl text-sm leading-6 text-[#8494a5]">
                        Belum yakin? Coba mode tamu di konsol chat — tanpa akun, dengan kuota terbatas.
                    </p>
                    <div className="mt-8 flex flex-wrap items-center justify-center gap-3">
                        <Link
                            href="/platform/register"
                            className="rounded-xl bg-[#14b8a6] px-7 py-3.5 text-sm font-bold text-[#06251f] hover:bg-[#2dd4bf]"
                        >
                            Mulai gratis
                        </Link>
                        <Link
                            href="/platform/chat"
                            className="rounded-xl border border-[#263444] px-7 py-3.5 text-sm font-semibold text-[#dde5ed] hover:border-[#14b8a6]/60"
                        >
                            Coba sebagai tamu
                        </Link>
                    </div>
                </div>
            </section>
        </>
    );
}

// Halaman marketing memakai shell terangnya sendiri, bukan shell platform.
(Home as ResolvedComponent).layout = MarketingLayout;
