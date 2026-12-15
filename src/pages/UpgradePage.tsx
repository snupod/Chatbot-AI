import { useEffect, useMemo, useState } from 'react';
import { Link, useNavigate } from 'react-router';
import {
  checkout,
  devSettle,
  getPricing,
  listProducts,
  type AiPricing,
  type AiProduct,
} from '../lib/api.js';
import { formatIDR } from '../lib/format.js';
import { useWorkspaceStore } from '../store/workspace-store.js';
import { useAuthStore, redirectToLmsLogin } from '../lib/auth-store.js';
import { toast, toastError } from '../lib/toast.js';

/** Halaman checkout "Atur paket Anda" (gaya Claude) sebelum menuju Midtrans. */
export function UpgradePage() {
  const usage = useWorkspaceStore((s) => s.usage);
  const refreshUsage = useWorkspaceStore((s) => s.refreshUsage);
  const authStatus = useAuthStore((s) => s.status);
  const user = useAuthStore((s) => s.user);
  const isGuest = authStatus !== 'authed';
  const navigate = useNavigate();
  const [products, setProducts] = useState<AiProduct[]>([]);
  const [pricing, setPricing] = useState<AiPricing | null>(null);
  const [selected, setSelected] = useState<string>('pro_monthly');
  const [customAmount, setCustomAmount] = useState<string>('');
  const [agreed, setAgreed] = useState(false);
  const [buying, setBuying] = useState(false);
  const [error, setError] = useState('');
  const [mockOrder, setMockOrder] = useState<{ orderId: string } | null>(null);

  useEffect(() => {
    if (isGuest) return;
    void refreshUsage();
    listProducts()
      .then((items) => {
        setProducts(items);
        const firstSub = items.find((p) => p.kind === 'subscription') ?? items[0];
        if (firstSub) setSelected(firstSub.id);
      })
      .catch(() => setError('Gagal memuat daftar paket'));
    // Endpoint /ai/billing/pricing di server memakai guard @Roles('admin'),
    // sedangkan pengguna umum sudah mendapat objek pricing melalui /ai/billing/usage.
    if (user?.role === 'admin') {
      getPricing()
        .then(setPricing)
        .catch(() => {
          /* pricing opsional; fallback ke usage.pricing / minimum default */
        });
    }
  }, [refreshUsage, isGuest, user?.role]);

  const effectivePricing = usage?.pricing ?? pricing;
  const subscriptions = products.filter((p) => p.kind === 'subscription');
  const topups = products.filter((p) => p.kind === 'topup');
  const minTopup = Math.max(0, effectivePricing?.minTopupAmount ?? 10000);
  const parsedCustom = Math.round(Number(customAmount));
  const customValid =
    Number.isFinite(parsedCustom) && parsedCustom >= minTopup && customAmount.trim() !== '';

  const selectedProduct = useMemo(
    () => products.find((p) => p.id === selected) ?? null,
    [products, selected],
  );
  const selectedCustom = selected === 'topup_custom';

  // Pastikan pilihan valid saat daftar produk berubah (mis. paket admin berubah).
  useEffect(() => {
    if (products.length === 0) return;
    if (selected === 'topup_custom') return;
    if (!products.find((p) => p.id === selected)) {
      const def = subscriptions[0] ?? products[0];
      if (def) setSelected(def.id);
    }
  }, [products, selected, subscriptions]);

  const isPro = usage?.plan === 'pro';

  const buy = async () => {
    if (selectedCustom) {
      if (!customValid) {
        setError(
          `Nominal top-up custom minimal ${formatIDR(minTopup)}. Masukkan nominal yang sesuai.`,
        );
        return;
      }
    } else if (!selectedProduct) {
      return;
    }
    if (!agreed) {
      setError('Harap setujui syarat dan ketentuan untuk melanjutkan.');
      return;
    }
    setError('');
    setBuying(true);
    try {
      const result = selectedCustom
        ? await checkout('topup_custom', parsedCustom)
        : await checkout(selectedProduct!.id);
      if (result.mock) {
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
      setBuying(false);
    }
  };

  const settleMock = async () => {
    if (!mockOrder) return;
    try {
      await devSettle(mockOrder.orderId);
      await refreshUsage();
      setMockOrder(null);
      toast('Pembayaran mock berhasil diterapkan');
      navigate('/');
    } catch {
      toastError('Gagal menyelesaikan pesanan mock');
    }
  };

  const durationLabel = (days?: number): string => {
    const d = Number(days ?? 0);
    if (d === 30) return 'per bulan';
    if (d === 90) return 'per 3 bulan';
    if (d === 180) return 'per 6 bulan';
    if (d === 365) return 'per tahun';
    if (d === 730) return 'per 2 tahun';
    if (d > 0) return `per ${d} hari`;
    return '';
  };

  const intervalLabel = (p: AiProduct): string => {
    if (p.kind === 'subscription') return durationLabel(p.durationDays ?? p.amount);
    return 'sekali bayar';
  };

  const summaryName = selectedCustom
    ? 'Top-up saldo custom'
    : selectedProduct
      ? selectedProduct.label
      : '—';

  const renewalNote =
    !selectedCustom && selectedProduct?.kind === 'subscription'
      ? `Langganan aktif selama ${selectedProduct.durationDays ?? selectedProduct.amount} hari. Membeli langganan baru akan memperpanjang masa aktif (dapat dibeli lagi sebelum berakhir).`
      : 'Top-up saldo ditambahkan ke akun Anda sekali bayar. Pemakaian pesan memotong saldo sesuai biaya per 1M token (input/output/cache).';

  if (isGuest) {
    return (
      <div className="upgrade-page">
        <div className="upgrade-inner" style={{ gridTemplateColumns: '1fr', maxWidth: 560 }}>
          <div className="upgrade-left">
            <div className="upgrade-top-bar">
              <button
                type="button"
                className="upgrade-back"
                onClick={() => navigate(-1)}
                aria-label="Kembali"
              >
                ←
              </button>
              <div className="upgrade-brand">
                <img src="/logo.png" alt="Arjuna Insight" className="brand-logo" />
                <span>
                  Arjuna <strong>Insight AI</strong>
                </span>
              </div>
            </div>
            <h1 className="upgrade-title">Atur paket Anda</h1>
            <div className="upgrade-summary" style={{ marginTop: 18 }}>
              <h3 className="upgrade-summary-title">Masuk diperlukan</h3>
              <p className="quota-modal-text" style={{ margin: 0 }}>
                Untuk melihat paket, melakukan pembayaran (Pro/tahunan/token), dan mengelola
                langganan, silakan masuk dengan akun Arjuna Insight (LMS). Sebagai tamu Anda
                dapat menjelajah antarmuka dengan akses terbatas.
              </p>
              <div className="quota-modal-actions" style={{ marginTop: 16 }}>
                <button
                  type="button"
                  className="plan-action-btn primary"
                  onClick={() => redirectToLmsLogin()}
                >
                  Masuk / Daftar
                </button>
                <Link to="/" className="ghost-btn" style={{ textAlign: 'center', textDecoration: 'none' }}>
                  Kembali ke Workspace
                </Link>
              </div>
            </div>
          </div>
        </div>
      </div>
    );
  }

  return (
    <div className="upgrade-page">
      <div className="upgrade-inner">
        <div className="upgrade-left">
          <div className="upgrade-top-bar">
            <button
              type="button"
              className="upgrade-back"
              onClick={() => navigate(-1)}
              aria-label="Kembali"
            >
              ←
            </button>
            <div className="upgrade-brand">
              <img src="/logo.png" alt="Arjuna Insight" className="brand-logo" />
              <span>
                Arjuna <strong>Insight AI</strong>
              </span>
            </div>
          </div>
          <h1 className="upgrade-title">Atur paket Anda</h1>

          {usage && (
            <div className="quota-modal-stats" style={{ marginBottom: 18 }}>
              <div className="quota-stat-box">
                <span>PAKET SAAT INI</span>
                <strong>{isPro ? 'Pro' : 'Free'}</strong>
              </div>
              <div className="quota-stat-box">
                <span>KUOTA GRATIS HARI INI</span>
                <strong>
                  {usage.free.usedToday}/{usage.free.limit} pesan
                </strong>
              </div>
              <div className="quota-stat-box">
                <span>SALDO SAAT INI</span>
                <strong>{formatIDR(usage.balance ?? usage.credits ?? 0)}</strong>
              </div>
            </div>
          )}

          {isPro && (
            <p className="upgrade-hint">
              Paket Pro Anda aktif
              {usage?.pro.expiresAt
                ? ` hingga ${new Date(usage.pro.expiresAt).toLocaleDateString('id-ID')}`
                : ''}
              . Membeli langganan baru akan memperpanjang masa aktif.
            </p>
          )}

          <section className="upgrade-section">
            <h2 className="upgrade-section-title">Pilih langganan Pro</h2>
            <div className="upgrade-cards">
              {subscriptions.length === 0 && (
                <p className="upgrade-hint">Belum ada paket langganan yang tersedia.</p>
              )}
              {subscriptions.map((p) => (
                <button
                  key={p.id}
                  type="button"
                  className={`upgrade-card${selected === p.id ? ' selected' : ''}`}
                  onClick={() => setSelected(p.id)}
                >
                  <span className="upgrade-card-head">
                    <span className="upgrade-radio" aria-hidden="true" />
                    <span className="upgrade-card-name">{p.label}</span>
                    {p.discountLabel && <span className="upgrade-badge">{p.discountLabel}</span>}
                  </span>
                  <span className="upgrade-card-price">
                    {p.originalPrice && p.originalPrice > (p.subtotal ?? p.price) && (
                      <small style={{ textDecoration: 'line-through', opacity: 0.7, marginRight: 6 }}>
                        {formatIDR(p.originalPrice)}
                      </small>
                    )}
                    {formatIDR(p.price)} <small>{durationLabel(p.durationDays ?? p.amount)}</small>
                  </span>
                  <span className="upgrade-card-desc">
                    Akses Pro selama {p.durationDays ?? p.amount} hari.
                    {p.taxPercent && p.taxPercent > 0 ? (
                      <>
                        {' '}
                        Subtotal {formatIDR(p.subtotal ?? p.price)}
                        {' + pajak '}
                        {p.taxPercent}% ({formatIDR(p.tax ?? 0)}) = total {formatIDR(p.price)}.
                      </>
                    ) : (
                      <> Total dibayar {formatIDR(p.price)}.</>
                    )}
                  </span>
                </button>
              ))}
            </div>
          </section>

          <section className="upgrade-section">
            <h2 className="upgrade-section-title">Atau top-up saldo (bayar sesuai pemakaian token)</h2>
            <p className="upgrade-hint" style={{ marginTop: -4 }}>
              Saldo dipotong per pesan berdasarkan pemakaian: tarif per 1M token input, output, dan cache.
            </p>
            <div className="upgrade-cards">
              {topups.map((p) => (
                <button
                  key={p.id}
                  type="button"
                  className={`upgrade-card${selected === p.id ? ' selected' : ''}`}
                  onClick={() => setSelected(p.id)}
                >
                  <span className="upgrade-card-head">
                    <span className="upgrade-radio" aria-hidden="true" />
                    <span className="upgrade-card-name">{p.label}</span>
                  </span>
                  <span className="upgrade-card-price">
                    {formatIDR(p.price)}{' '}
                    <small>{intervalLabel(p)}</small>
                  </span>
                  <span className="upgrade-card-desc">
                    Tambah saldo {formatIDR(p.balance ?? p.amount)} ke akun Anda.
                  </span>
                </button>
              ))}
              <button
                type="button"
                className={`upgrade-card${selectedCustom ? ' selected' : ''}`}
                onClick={() => setSelected('topup_custom')}
              >
                <span className="upgrade-card-head">
                  <span className="upgrade-radio" aria-hidden="true" />
                  <span className="upgrade-card-name">Nominal custom</span>
                </span>
                <span className="upgrade-card-price">
                  {customValid ? formatIDR(parsedCustom) : 'Sesuaikan'}{' '}
                  <small>sekali bayar</small>
                </span>
                <span className="upgrade-card-desc" style={{ width: '100%' }}>
                  Masukkan nominal top-up sesuai kebutuhan Anda (minimum {formatIDR(minTopup)}).
                </span>
                <span style={{ width: '100%', marginTop: 4 }}>
                  <input
                    type="number"
                    min={minTopup}
                    step={1000}
                    inputMode="numeric"
                    placeholder={`Min. ${minTopup}`}
                    value={customAmount}
                    onClick={(e) => e.stopPropagation()}
                    onFocus={() => setSelected('topup_custom')}
                    onChange={(e) => {
                      setCustomAmount(e.target.value);
                      setSelected('topup_custom');
                    }}
                    style={{
                      width: '100%',
                      padding: '10px 12px',
                      borderRadius: 10,
                      border: '1px solid #3d466a',
                      background: '#0f1628',
                      color: 'inherit',
                    }}
                  />
                  {customAmount.trim() !== '' && !customValid && (
                    <span className="form-error" style={{ display: 'block', marginTop: 6 }}>
                      Minimum top-up {formatIDR(minTopup)}.
                    </span>
                  )}
                </span>
              </button>
            </div>
          </section>
        </div>

        <aside className="upgrade-right">
          <div className="upgrade-summary">
            <h3 className="upgrade-summary-title">Ringkasan pesanan</h3>
            <div className="upgrade-summary-row">
              <span>Paket</span>
              <strong>{summaryName}</strong>
            </div>
            {selectedCustom ? (
              <>
                <div className="upgrade-summary-row">
                  <span>Subtotal</span>
                  <span>{customValid ? formatIDR(parsedCustom) : '—'}</span>
                </div>
                <div className="upgrade-summary-total">
                  <span>Total hari ini</span>
                  <strong>{customValid ? formatIDR(parsedCustom) : '—'}</strong>
                </div>
              </>
            ) : selectedProduct?.kind === 'subscription' ? (
              <>
                <div className="upgrade-summary-row">
                  <span>Subtotal</span>
                  <span>{formatIDR(selectedProduct.subtotal ?? selectedProduct.price)}</span>
                </div>
                {(selectedProduct.taxPercent ?? 0) > 0 && (
                  <div className="upgrade-summary-row">
                    <span>Pajak ({selectedProduct.taxPercent}%)</span>
                    <span>{formatIDR(selectedProduct.tax ?? 0)}</span>
                  </div>
                )}
                <div className="upgrade-summary-total">
                  <span>Total hari ini</span>
                  <strong>{formatIDR(selectedProduct.price)}</strong>
                </div>
              </>
            ) : (
              <>
                <div className="upgrade-summary-row">
                  <span>Subtotal</span>
                  <span>{selectedProduct ? formatIDR(selectedProduct.price) : '—'}</span>
                </div>
                <div className="upgrade-summary-total">
                  <span>Total hari ini</span>
                  <strong>{selectedProduct ? formatIDR(selectedProduct.price) : '—'}</strong>
                </div>
              </>
            )}

            <div className="upgrade-renewal">{renewalNote}</div>

            <label className="upgrade-terms">
              <input
                type="checkbox"
                checked={agreed}
                onChange={(e) => setAgreed(e.target.checked)}
              />
              <span>
                Saya menyetujui syarat penggunaan dan kebijakan privasi AI Tools /
                Arjuna Insight, serta memahami ketentuan pembayaran di atas.
              </span>
            </label>

            {error && <p className="form-error" style={{ marginTop: 10 }}>{error}</p>}

            <button
              type="button"
              className="upgrade-submit"
              disabled={
                buying ||
                !agreed ||
                (selectedCustom ? !customValid : !selectedProduct)
              }
              onClick={() => void buy()}
            >
              {buying ? 'Memproses…' : selectedCustom || selectedProduct?.kind === 'topup' ? 'Bayar top-up' : 'Berlangganan'}
            </button>

            {mockOrder && (
              <div className="upgrade-mock">
                <p>Mode dev (tanpa Midtrans): pesanan mock <code>{mockOrder.orderId}</code></p>
                <button type="button" className="ghost-btn" onClick={() => void settleMock()}>
                  Selesaikan pembayaran (dev mock)
                </button>
              </div>
            )}

            <p className="upgrade-footnote">
              <Link to="/">← Kembali ke Workspace</Link>
            </p>
          </div>
        </aside>
      </div>
    </div>
  );
}
