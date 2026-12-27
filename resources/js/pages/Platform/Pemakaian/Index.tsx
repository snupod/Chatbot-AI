import { formatIDR, formatNumber, labelPlan } from '../../../lib/format';
import type { AiUsage } from '../../../types';

/** Halaman pemakaian: ringkasan token/biaya + tabel pemakaian hari ini. */
export default function Index({ usage }: { usage: AiUsage }) {
    const b = usage.tokenBreakdownToday;
    return (
        <div>
            <h1 className="text-xl font-bold">Pemakaian</h1>
            <p className="text-sm text-[#8494a5]">
                Ringkasan konsumsi hari ini (tanggal berjalan, reset tengah malam).
            </p>

            <div className="mt-5 grid gap-4 sm:grid-cols-4">
                <div className="panel p-4">
                    <p className="text-[10px] font-bold uppercase tracking-widest text-[#8fa1b5]">Pesan</p>
                    <p className="num mt-1.5 text-xl font-bold">
                        {usage.free.usedToday}
                        <span className="text-sm font-normal text-[#aebccb]">/{usage.free.limit}</span>
                    </p>
                </div>
                <div className="panel p-4">
                    <p className="text-[10px] font-bold uppercase tracking-widest text-[#8fa1b5]">Token</p>
                    <p className="num mt-1.5 text-xl font-bold">{formatNumber(b.totalTokens)}</p>
                </div>
                <div className="panel p-4">
                    <p className="text-[10px] font-bold uppercase tracking-widest text-[#8fa1b5]">Biaya hari ini</p>
                    <p className="num mt-1.5 text-xl font-bold text-[#2dd4bf]">{formatIDR(usage.costUsedToday)}</p>
                </div>
                <div className="panel p-4">
                    <p className="text-[10px] font-bold uppercase tracking-widest text-[#8fa1b5]">Saldo</p>
                    <p className="num mt-1.5 text-xl font-bold text-[#2dd4bf]">{formatIDR(usage.balance)}</p>
                </div>
            </div>

            <div className="panel mt-5 overflow-x-auto p-2">
                <table className="table-thin">
                    <thead>
                        <tr>
                            <th>Tanggal</th>
                            <th className="text-right">Input</th>
                            <th className="text-right">Output</th>
                            <th className="text-right">Cache</th>
                            <th className="text-right">Total token</th>
                            <th className="text-right">Biaya</th>
                            <th>Pesan</th>
                            <th>Paket</th>
                        </tr>
                    </thead>
                    <tbody>
                        <tr>
                            <td>Hari ini</td>
                            <td className="num text-right">{formatNumber(b.inputTokens)}</td>
                            <td className="num text-right">{formatNumber(b.outputTokens)}</td>
                            <td className="num text-right">{formatNumber(b.cacheTokens)}</td>
                            <td className="num text-right">{formatNumber(b.totalTokens)}</td>
                            <td className="num text-right">{formatIDR(usage.costUsedToday)}</td>
                            <td className="num">{usage.free.usedToday}</td>
                            <td className="font-semibold">{labelPlan(usage.plan)}</td>
                        </tr>
                    </tbody>
                </table>
            </div>

            <div className="panel mt-5 p-5">
                <p className="text-[10px] font-bold uppercase tracking-widest text-[#8fa1b5]">
                    Tarif per 1M token ({usage.pricing.currency})
                </p>
                <div className="mt-2 flex flex-wrap gap-6 text-sm">
                    <span className="num">
                        Input <span className="font-bold">{formatNumber(usage.pricing.inputPer1M)}</span>
                    </span>
                    <span className="num">
                        Output <span className="font-bold">{formatNumber(usage.pricing.outputPer1M)}</span>
                    </span>
                    <span className="num">
                        Cache <span className="font-bold">{formatNumber(usage.pricing.cachePer1M)}</span>
                    </span>
                    <span className="text-[#8fa1b5]">Kuota gratis harian: {usage.free.limit} pesan</span>
                </div>
            </div>
        </div>
    );
}
