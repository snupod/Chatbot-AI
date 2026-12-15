import { useEffect, useRef, useState } from 'react';
import {
  checkout,
  devSettle,
  listProducts,
  type AiProduct,
} from '../lib/api.js';
import { formatIDR } from '../lib/format.js';
import { useWorkspaceStore } from '../store/workspace-store.js';
import { toast, toastError } from '../lib/toast.js';

export function BillingModal() {
  const open = useWorkspaceStore((s) => s.billingOpen);
  const setOpen = useWorkspaceStore((s) => s.setBillingOpen);
  const usage = useWorkspaceStore((s) => s.usage);
  const refreshUsage = useWorkspaceStore((s) => s.refreshUsage);
  const dialogRef = useRef<HTMLDialogElement>(null);
  const [products, setProducts] = useState<AiProduct[]>([]);
  const [buying, setBuying] = useState<string | null>(null);
  const [error, setError] = useState('');
  const [mockOrder, setMockOrder] = useState<{ orderId: string } | null>(null);

  useEffect(() => {
    if (open) {
      setError('');
      setMockOrder(null);
      void refreshUsage();
      listProducts()
        .then(setProducts)
        .catch(() => setError('Gagal memuat daftar paket'));
      dialogRef.current?.showModal();
    } else {
      dialogRef.current?.close();
    }
  }, [open, refreshUsage]);

  // Sinkron saat dialog ditutup lewat ESC/backdrop.
  useEffect(() => {
    const el = dialogRef.current;
    if (!el) return;
    const onClose = () => setOpen(false);
    el.addEventListener('close', onClose);
    return () => el.removeEventListener('close', onClose);
  }, [setOpen]);

  const buy = async (product: AiProduct) => {
    setError('');
    setBuying(product.id);
    try {
      const result = await checkout(product.id);
      if (result.mock) {
        // Mode dev tanpa Midtrans: tawarkan settle manual.
        setMockOrder({ orderId: result.orderId });
        toast(
          `Pesanan mock dibuat: ${result.orderId}. Klik "Selesaikan (dev)" untuk mensimulasikan pembayaran.`,
        );
      } else if (result.redirectUrl) {
        window.location.href = result.redirectUrl;
      } else {
        setError('Gateway pembayaran belum siap. Coba lagi nanti.');
      }
    } catch (e) {
      const msg =
        (e as { response?: { data?: { message?: string } } }).response?.data
          ?.message ?? 'Gagal memulai pembayaran';
      setError(msg);
    } finally {
      setBuying(null);
    }
  };

  const settleMock = async () => {
    if (!mockOrder) return;
    try {
      await devSettle(mockOrder.orderId);
      await refreshUsage();
      setMockOrder(null);
      setOpen(false);
      toast('Pembayaran mock berhasil diterapkan');
    } catch {
      toastError('Gagal menyelesaikan pesanan mock');
    }
  };

  const pro = products.find((p) => p.kind === 'subscription');
  const packs = products.filter((p) => p.kind === 'topup');
  const isPro = usage?.plan === 'pro';

  return (
    <dialog ref={dialogRef} id="planDialog">
      <div className="modal">
        <div className="modal-head">
          <h2>Paket, kuota & token</h2>
          <button aria-label="Tutup" onClick={() => setOpen(false)}>
            ✕
          </button>
        </div>
        <p>
          Plan Free mendapat {usage?.free.limit ?? 20} pesan gratis per hari. Beli
          langganan Pro untuk tanpa batas, atau paket token untuk bayar sesuai
          pemakaian.
        </p>

        {usage && (
          <div className="usage-summary">
            <div className="usage-box">
              <span>PLAN</span>
              <b>{isPro ? 'Pro' : 'Free'}</b>
            </div>
            <div className="usage-box">
              <span>GRATIS HARI INI</span>
              <b>
                {usage.free.usedToday}/{usage.free.limit}
              </b>
            </div>
            <div className="usage-box">
              <span>SALDO</span>
              <b>{formatIDR(usage.balance ?? usage.credits ?? 0)}</b>
            </div>
          </div>
        )}

        {error && <p className="form-error">{error}</p>}

        {pro && (
          <div className="section-label">LANGGANAN</div>
        )}
        {pro && (
          <div className="plans">
            <div className={`plan-card${!isPro ? '' : ''}`}>
              <div className="plan-card-head">
                <b>PRO</b>
                {isPro && <span className="plan-status-tag">Aktif</span>}
              </div>
              <h3>{formatIDR(pro.price)}</h3>
              <p>
                Tanpa batas pesan selama 30 hari, kuota gratis harian tidak
                berlaku, prioritas fitur berikutnya.
              </p>
              <button
                type="button"
                className="plan-action-btn primary"
                disabled={buying === pro.id}
                onClick={() => void buy(pro)}
              >
                {isPro ? 'Perpanjang 30 hari' : 'Beli Pro via Midtrans'}
              </button>
            </div>
            <div className={`plan-card${!isPro ? ' active-plan' : ''}`}>
              <div className="plan-card-head">
                <b>FREE</b>
                {!isPro && <span className="plan-status-tag">Aktif</span>}
              </div>
              <h3>Gratis</h3>
              <p>
                {usage?.free.limit ?? 20} pesan per hari. Riwayat tersimpan di
                server mengikuti akun LMS Anda.
              </p>
              <button type="button" className="plan-action-btn" disabled>
                Paket Saat Ini ✓
              </button>
            </div>
          </div>
        )}

        {packs.length > 0 && (
          <div className="section-label">TOP-UP SALDO (BAYAR SESUAI PEMAKAIAN)</div>
        )}
        {packs.length > 0 && (
          <div className="token-packs">
            {packs.map((p) => (
              <div key={p.id} className="token-pack">
                <b>{p.label}</b>
                <span className="price">{formatIDR(p.price)}</span>
                <button
                  type="button"
                  className="plan-action-btn"
                  disabled={buying === p.id}
                  onClick={() => void buy(p)}
                >
                  {buying === p.id ? 'Memproses…' : `Top-up ${formatIDR(p.balance ?? p.amount)}`}
                </button>
              </div>
            ))}
          </div>
        )}

        {mockOrder && (
          <div className="billing-actions">
            <button type="button" className="ghost-btn" onClick={() => void settleMock()}>
              Selesaikan pembayaran (dev mock)
            </button>
            <code style={{ fontSize: 11, color: '#8b98b6' }}>
              {mockOrder.orderId}
            </code>
          </div>
        )}

        <p className="note" style={{ marginTop: 16 }}>
          Pembayaran diproses oleh LMS melalui Midtrans Snap. Status langganan dan
          saldo token diperbarui otomatis setelah pembayaran berhasil.
        </p>
      </div>
    </dialog>
  );
}
