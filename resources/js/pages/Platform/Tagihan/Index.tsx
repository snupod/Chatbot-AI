import { Deferred, Form, usePage } from '@inertiajs/react';

import { formatIDR, formatDate, labelOrderStatus, labelPaymentType } from '../../../lib/format';
import type { AiOrder, AiProduct, AiUsage, PageProps } from '../../../types';

/** Kartu satu paket dengan formulir checkout (Inertia <Form>, CSRF otomatis). */
function PaketCard({ produk }: { produk: AiProduct }) {
    const isLangganan = produk.kind === 'subscription';
    return (
        <div className="panel flex flex-col p-5">
            <p className="text-[10px] font-bold uppercase tracking-widest text-[#8fa1b5]">
                {isLangganan ? 'Langganan Pro' : 'Top-up saldo'}
            </p>
            <p className="mt-1.5 text-lg font-bold">{produk.label}</p>
            {isLangganan ? (
                <p className="text-xs text-[#8494a5]">
                    Akses tanpa batas kuota harian selama {produk.durationDays} hari.
                </p>
            ) : (
                <p className="num text-xs text-[#8494a5]">+{formatIDR(produk.amount)} ke saldo</p>
            )}
            <p className="num mt-3 text-xl font-bold text-[#2dd4bf]">
                {formatIDR(produk.price)}
                {produk.originalPrice && (
                    <span className="ml-2 text-xs font-normal text-[#5b6b7d] line-through">
                        {formatIDR(produk.originalPrice)}
                    </span>
                )}
            </p>
            {produk.discountLabel && (
                <span className="mt-1 inline-block w-fit rounded-md bg-[#10b981]/15 px-2 py-0.5 text-[10px] font-bold text-[#6ee7b7]">
                    {produk.discountLabel}
                </span>
            )}
            <Form action="/platform/tagihan/checkout" method="post" className="mt-4">
                {({ processing }) => (
                    <>
                        <input type="hidden" name="productId" value={produk.id} />
                        <button
                            type="submit"
                            disabled={processing}
                            className="w-full rounded-lg bg-[#14b8a6] px-4 py-2 text-sm font-bold text-[#042f2e] hover:bg-[#2dd4bf] disabled:opacity-60"
                        >
                            {processing ? 'Memproses…' : isLangganan ? 'Upgrade sekarang' : 'Beli saldo'}
                        </button>
                    </>
                )}
            </Form>
        </div>
    );
}

/** Halaman tagihan: paket, checkout (Snap/mock), riwayat order (deferred). */
export default function Index({
    products,
    usage,
    orders,
}: {
    products: AiProduct[];
    usage: AiUsage;
    orders?: { items: AiOrder[] } | undefined;
}) {
    const { flash } = usePage<PageProps>().props;
    const checkout = flash?.checkout ?? null;
    const langganan = products.filter((p) => p.kind === 'subscription');
    const topup = products.filter((p) => p.kind === 'topup');
    const productLabelById = new Map(products.map((p) => [p.id, p.label]));

    return (
        <div>
            <h1 className="text-xl font-bold">Tagihan</h1>
            <p className="text-sm text-[#8494a5]">
                Saldo saat ini <span className="num text-[#2dd4bf]">{formatIDR(usage.balance)}</span> ·{' '}
                {usage.pro.active ? 'Langganan Pro aktif' : 'Belum berlangganan Pro'}
            </p>

            {checkout && (
                <div role="status" className="panel mt-5 border-[#14b8a6]/50 p-5">
                    <p className="text-sm font-bold text-[#2dd4bf]">Order dibuat (mode mock/dev)</p>
                    <p className="num mt-1 text-xs text-[#8494a5]">
                        {checkout.label} · {formatIDR(checkout.grossAmount)} · {checkout.orderId}
                    </p>
                    <p className="mt-2 text-xs text-[#8494a5]">
                        Gateway Midtrans belum diatur (.env kosong) — selesaikan order ini manual untuk mengaktifkan
                        pemenuhan langganan/topup.
                    </p>
                    <Form action="/platform/tagihan/settle" method="post" className="mt-3">
                        {({ processing }) => (
                            <>
                                <input type="hidden" name="orderId" value={checkout.orderId} />
                                <button
                                    type="submit"
                                    disabled={processing}
                                    className="rounded-lg bg-[#10b981] px-4 py-2 text-sm font-bold text-[#032017] hover:bg-[#34d399] disabled:opacity-60"
                                >
                                    {processing ? 'Menyelesaikan…' : 'Settle manual (dev)'}
                                </button>
                            </>
                        )}
                    </Form>
                </div>
            )}

            <h2 className="mt-6 text-sm font-bold uppercase tracking-widest text-[#8fa1b5]">Langganan</h2>
            <div className="mt-3 grid gap-4 sm:grid-cols-3">
                {langganan.map((p) => (
                    <PaketCard key={p.id} produk={p} />
                ))}
            </div>

            <h2 className="mt-6 text-sm font-bold uppercase tracking-widest text-[#8fa1b5]">Top-up saldo</h2>
            <div className="mt-3 grid gap-4 sm:grid-cols-3">
                {topup.map((p) => (
                    <PaketCard key={p.id} produk={p} />
                ))}
            </div>

            <h2 className="mt-6 text-sm font-bold uppercase tracking-widest text-[#8fa1b5]">Riwayat order</h2>
            <div className="panel mt-3 overflow-x-auto p-2">
                <Deferred data="orders" fallback={<p className="p-4 text-sm text-[#8fa1b5]">Memuat riwayat order…</p>}>
                    {orders && orders.items.length > 0 ? (
                        <table className="table-thin">
                            <thead>
                                <tr>
                                    <th>Order</th>
                                    <th>Produk</th>
                                    <th className="text-right">Nominal</th>
                                    <th>Status</th>
                                    <th>Metode</th>
                                    <th>Dibuat</th>
                                </tr>
                            </thead>
                            <tbody>
                                {orders.items.map((o) => (
                                    <tr key={o.id}>
                                        <td className="num">{o.orderId}</td>
                                        <td>{productLabelById.get(o.productId) ?? o.productId}</td>
                                        <td className="num text-right">{formatIDR(o.grossAmount)}</td>
                                        <td>
                                            <span
                                                className={`rounded-md px-1.5 py-0.5 text-[10px] font-bold ${
                                                    o.status === 'settlement'
                                                        ? 'bg-[#10b981]/15 text-[#6ee7b7]'
                                                        : o.status === 'pending'
                                                          ? 'bg-[#f59e0b]/15 text-[#fcd34d]'
                                                          : 'bg-[#263444]/60 text-[#aebccb]'
                                                }`}
                                            >
                                                {labelOrderStatus(o.status)}
                                            </span>
                                        </td>
                                        <td>{labelPaymentType(o.paymentType)}</td>
                                        <td>{formatDate(o.createdAt)}</td>
                                    </tr>
                                ))}
                            </tbody>
                        </table>
                    ) : (
                        <p className="p-4 text-sm text-[#8fa1b5]">Belum ada order.</p>
                    )}
                </Deferred>
            </div>
        </div>
    );
}
