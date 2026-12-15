import { useEffect, useState } from 'react';
import { Link, useSearchParams } from 'react-router';
import { getUsage, type AiUsage } from '../lib/api.js';
import { formatIDR } from '../lib/format.js';
import { useWorkspaceStore } from '../store/workspace-store.js';

/** Halaman kembali dari Midtrans (callbacks.finish) setelah pembayaran. */
export function BillingFinish() {
  const [params] = useSearchParams();
  const [usage, setUsage] = useState<AiUsage | null>(null);
  const [loading, setLoading] = useState(true);
  const refreshUsage = useWorkspaceStore((s) => s.refreshUsage);

  const orderId = params.get('order_id') ?? '';
  const status = params.get('transaction_status') ?? params.get('status') ?? '';

  useEffect(() => {
    // Beri waktu webhook untuk masuk sebelum membaca ulang status.
    const read = () =>
      getUsage()
        .then((u) => {
          setUsage(u);
          void refreshUsage();
        })
        .catch(() => undefined)
        .finally(() => setLoading(false));
    const t1 = window.setTimeout(read, 2500);
    return () => window.clearTimeout(t1);
  }, [refreshUsage]);

  const isPro = usage?.plan === 'pro';
  const paid = ['settlement', 'capture'].includes(status);
  const headline = isPro
    ? 'Pembayaran berhasil 🎉'
    : paid
      ? 'Pembayaran sedang diproses'
      : 'Kembali dari halaman pembayaran';

  return (
    <div className="fullscreen-center">
      <div className="card">
        <img src="/logo.png" alt="Arjuna Insight" className="mark mark-logo" />
        <h2>{loading ? 'Memeriksa status…' : headline}</h2>
        <p>
          {orderId ? (
            <>
              Pesanan <code>{orderId}</code>
              {status ? (
                <>
                  {' '}
                  berstatus <code>{status}</code>
                </>
              ) : null}
              .
              <br />
            </>
          ) : null}
          {isPro
            ? 'Langganan Pro Anda aktif. Selamat menggunakan AI Tools tanpa batas.'
            : usage
              ? `Plan saat ini: ${usage.plan === 'pro' ? 'Pro' : 'Free'} · saldo ${formatIDR(usage.balance ?? usage.credits ?? 0)}. Setelah notifikasi Midtrans diterima, status akan diperbarui otomatis.`
              : 'Status pembayaran akan diperbarui otomatis setelah notifikasi diterima.'}
        </p>
        <div className="billing-actions" style={{ justifyContent: 'center' }}>
          <Link to="/" className="plan-action-btn primary" style={{ textAlign: 'center' }}>
            Kembali ke Workspace
          </Link>
        </div>
      </div>
    </div>
  );
}
