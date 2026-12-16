import { describe, it, before, after } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import crypto from 'node:crypto';
import { fileURLToPath } from 'node:url';
import { createServer as createViteServer } from 'vite';
import React from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { MemoryRouter } from 'react-router';

// Ensure React 19 SSR renderToStaticMarkup reads live Zustand store state
// rather than the static initial snapshot.
const origUseSyncExternalStore = React.useSyncExternalStore;
React.useSyncExternalStore = (subscribe, getSnapshot) =>
  origUseSyncExternalStore(subscribe, getSnapshot, getSnapshot);

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const ROOT_DIR = path.resolve(__dirname, '..');
const LMS_PUBLIC_DIR = 'D:/medivista/apps/web/public';

// ── Setup minimal browser globals for Zustand, Axios & React components ──
const storageMap = new Map();
globalThis.localStorage = {
  getItem: (k) => (storageMap.has(k) ? storageMap.get(k) : null),
  setItem: (k, v) => storageMap.set(k, String(v)),
  removeItem: (k) => storageMap.delete(k),
  clear: () => storageMap.clear(),
};

const eventListeners = new Map();
globalThis.window = {
  location: {
    origin: 'http://localhost:5174',
    href: 'http://localhost:5174/',
    search: '',
    assign(url) {
      this.href = url;
    },
  },
  innerWidth: 1280,
  setTimeout: globalThis.setTimeout.bind(globalThis),
  clearTimeout: globalThis.clearTimeout.bind(globalThis),
  addEventListener(type, fn) {
    if (!eventListeners.has(type)) eventListeners.set(type, new Set());
    eventListeners.get(type).add(fn);
  },
  removeEventListener(type, fn) {
    eventListeners.get(type)?.delete(fn);
  },
  dispatchEvent(evt) {
    const set = eventListeners.get(evt.type);
    if (set) for (const fn of set) fn(evt);
    return true;
  },
};

globalThis.CustomEvent = class CustomEvent extends Event {
  constructor(type, opts) {
    super(type);
    this.detail = opts?.detail;
  }
};

globalThis.document = {
  documentElement: {
    style: { setProperty() {} },
    classList: { toggle() {} },
  },
  getElementById() {
    return null;
  },
  addEventListener() {},
  removeEventListener() {},
};

// ── In-memory LMS Backend Simulator (faithful to D:/medivista/apps/api) ──
function createMockLmsBackend() {
  const state = {
    user: {
      id: '67f000000000000000000001',
      name: 'dr. Citra Medivista',
      email: 'citra@medcert.local',
      role: 'student',
      isActive: true,
    },
    password: 'rahasia-123',
    accessToken: null,
    tokenCounter: 1,
    forceNext401: false,
    sessions: new Map(),
    sessionCounter: 0,
    usedToday: 0,
    freeLimit: 20,
    tokensUsedToday: 0,
    inputTokensToday: 0,
    outputTokensToday: 0,
    cacheTokensToday: 0,
    costUsedToday: 0,
    balance: 0,
    proActive: false,
    proExpiresAt: null,
    orders: [],
    orderCounter: 0,
    pricing: {
      currency: 'IDR',
      inputPer1M: 150000,
      outputPer1M: 75000,
      cachePer1M: 30000,
      minTopupAmount: 10000,
      topupProducts: [
        { id: 'topup_25k', label: 'Top-up Rp25.000', amount: 25000, price: 25000 },
        { id: 'topup_50k', label: 'Top-up Rp50.000', amount: 50000, price: 50000 },
        { id: 'topup_100k', label: 'Top-up Rp100.000', amount: 100000, price: 100000 },
      ],
      subscriptionPlans: [],
      taxPercent: 0,
    },
  };

  const AI_ANSWERS = {
    documents:
      'Berikut kerangka review administratif yang dapat digunakan sebagai titik awal:\n\n' +
      '1. Identitas dokumen: judul, nomor, tanggal, unit pemilik, dan riwayat revisi.\n' +
      '2. Struktur dan kewenangan: tujuan, ruang lingkup, definisi, pihak yang menetapkan serta tanggung jawab.\n' +
      '3. Konsistensi: istilah, rujukan, alur kegiatan, dan hubungan dengan kebijakan lain.\n' +
      '4. Implementasi: bukti sosialisasi, pengendalian versi, serta mekanisme evaluasi.\n\n' +
      'Contoh ini bukan hasil pembacaan file atau penilaian pemenuhan standar akreditasi. Kriteria final perlu disesuaikan dengan regulasi dan standar yang berlaku.',
    medical:
      'Contoh checklist audit rekam medis berbasis dokumentasi:\n\n' +
      '1. Identitas dan konteks pelayanan: pastikan jenis layanan dan tanggal pencatatan lengkap.\n' +
      '2. SOAP/CPPT: periksa kelengkapan subyektif, obyektif, asesmen, dan rencana sesuai konteks.\n' +
      '3. Autentikasi: penanggung jawab pencatatan dan waktu entri harus dapat ditelusuri.\n' +
      '4. Konsistensi: periksa hubungan temuan, asesmen, rencana, dan tindak lanjut.\n' +
      '5. Temuan dan rekomendasi: catat fakta, tingkat prioritas, serta unit yang menindaklanjuti.\n\n' +
      'Ini hanya contoh format. Tidak ada rekam medis yang dianalisis dan tidak ada penilaian klinis otomatis.',
  };

  function estimateBreakdown(text, attachments, replyText) {
    const inputTokens = Math.max(
      1,
      Math.ceil((text.length + (attachments?.length ?? 0) * 150) / 4),
    );
    const outputTokens = replyText
      ? Math.max(1, Math.ceil(replyText.length / 4))
      : Math.max(32, Math.min(1024, Math.ceil(inputTokens * 0.8)));
    return {
      inputTokens,
      outputTokens,
      cacheTokens: 0,
      totalTokens: inputTokens + outputTokens,
    };
  }

  function costFor(b) {
    const c =
      (b.inputTokens / 1_000_000) * state.pricing.inputPer1M +
      (b.outputTokens / 1_000_000) * state.pricing.outputPer1M;
    return Math.round(c * 1_000_000) / 1_000_000;
  }

  // Replicates D:/medivista/apps/api/src/modules/ai-billing/ai-billing.service.ts getUsage()
  function buildRawServerUsage() {
    const canUseFree = state.usedToday < state.freeLimit;
    const canUse = state.proActive || canUseFree || state.balance > 0;
    let blockReason = null;
    if (!canUse) {
      // Exact behavior of LMS backend (which had the inverted ternary)
      blockReason = state.balance <= 0 ? 'insufficient_balance' : 'free_limit_reached';
    }
    return {
      plan: state.proActive ? 'pro' : 'free',
      pro: {
        active: state.proActive,
        expiresAt: state.proExpiresAt,
      },
      balance: state.balance,
      credits: state.balance,
      free: {
        usedToday: state.usedToday,
        limit: state.freeLimit,
        remaining: Math.max(0, state.freeLimit - state.usedToday),
      },
      tokensUsedToday: state.tokensUsedToday,
      tokenBreakdownToday: {
        inputTokens: state.inputTokensToday,
        outputTokens: state.outputTokensToday,
        cacheTokens: state.cacheTokensToday,
        totalTokens: state.tokensUsedToday,
      },
      costUsedToday: state.costUsedToday,
      pricing: state.pricing,
      canUse,
      blockReason,
    };
  }

  function listProducts() {
    return [
      {
        id: 'pro_monthly',
        kind: 'subscription',
        label: 'Pro Bulanan',
        price: 49000,
        amount: 30,
        durationDays: 30,
        subtotal: 49000,
        tax: 0,
        taxPercent: 0,
      },
      {
        id: 'pro_yearly',
        kind: 'subscription',
        label: 'Pro Tahunan',
        price: 490000,
        amount: 365,
        durationDays: 365,
        subtotal: 490000,
        tax: 0,
        taxPercent: 0,
      },
      ...state.pricing.topupProducts.map((p) => ({
        id: p.id,
        kind: 'topup',
        label: p.label,
        price: p.price,
        amount: p.amount,
        balance: p.amount,
      })),
    ];
  }

  async function adapter(cfg) {
    const url = (cfg.url || '').replace(cfg.baseURL || '', '');
    const method = (cfg.method || 'get').toUpperCase();
    const body =
      typeof cfg.data === 'string' && cfg.data
        ? JSON.parse(cfg.data)
        : (cfg.data ?? {});
    const authHeader =
      cfg.headers?.Authorization || cfg.headers?.authorization || '';

    const respond = (status, data) => {
      if (status >= 400) {
        const err = new Error(`Request failed with status code ${status}`);
        err.config = cfg;
        err.response = { status, data, headers: {}, config: cfg };
        throw err;
      }
      return {
        status,
        statusText: 'OK',
        headers: {},
        config: cfg,
        data,
      };
    };

    // Public auth endpoints (kontrak token LMS)
    if (method === 'POST' && url === '/auth/token') {
      if (body.email !== state.user.email || body.password !== state.password) {
        return respond(401, { message: 'Email atau kata sandi salah.' });
      }
      state.tokenCounter += 1;
      state.accessToken = `lms-token-${state.tokenCounter}`;
      return respond(200, {
        token: state.accessToken,
        token_type: 'Bearer',
        user: state.user,
      });
    }

    if (method === 'GET' && url === '/auth/me') {
      if (authHeader !== `Bearer ${state.accessToken}` || !state.accessToken) {
        return respond(401, { message: 'Unauthorized' });
      }
      return respond(200, state.user);
    }

    if (method === 'DELETE' && url === '/auth/token') {
      if (authHeader !== `Bearer ${state.accessToken}` || !state.accessToken) {
        return respond(401, { message: 'Unauthorized' });
      }
      state.accessToken = null;
      return respond(200, { success: true });
    }

    // Authenticated endpoints
    if (state.forceNext401) {
      state.forceNext401 = false;
      return respond(401, { message: 'Access token expired' });
    }
    if (authHeader !== `Bearer ${state.accessToken}`) {
      return respond(401, { message: 'Unauthorized' });
    }

    if (method === 'GET' && url === '/ai/billing/usage') {
      return respond(200, buildRawServerUsage());
    }

    if (method === 'GET' && url === '/ai/billing/products') {
      return respond(200, { items: listProducts() });
    }

    if (method === 'GET' && url === '/ai/billing/pricing') {
      if (state.user.role !== 'admin') {
        return respond(403, { message: 'Forbidden resource' });
      }
      return respond(200, state.pricing);
    }

    if (method === 'GET' && url === '/ai/billing/orders/me') {
      return respond(200, { items: [...state.orders].reverse() });
    }

    if (method === 'POST' && url === '/ai/billing/checkout') {
      const products = listProducts();
      let product = products.find((p) => p.id === body.productId) ?? null;
      if (body.productId === 'topup_custom') {
        const amt = Math.round(Number(body.amount));
        if (!Number.isFinite(amt) || amt < state.pricing.minTopupAmount) {
          return respond(400, {
            message: `Nominal minimum top-up adalah ${state.pricing.minTopupAmount} IDR`,
          });
        }
        product = {
          id: 'topup_custom',
          kind: 'topup',
          label: `Top-up saldo Rp${amt.toLocaleString('id-ID')}`,
          price: amt,
          amount: amt,
          balance: amt,
        };
      }
      if (!product) return respond(404, { message: 'Produk tidak dikenal' });
      state.orderCounter += 1;
      const orderId = `ai-${product.id}-000001-${1700000000000 + state.orderCounter}`;
      state.orders.push({
        id: `ord-${state.orderCounter}`,
        productId: product.id,
        orderId,
        grossAmount: product.price,
        status: 'pending',
        createdAt: new Date().toISOString(),
        _product: product,
      });
      return respond(201, {
        orderId,
        token: null,
        redirectUrl: null,
        mock: true,
        grossAmount: product.price,
        product,
      });
    }

    if (method === 'POST' && url === '/ai/billing/dev-settle') {
      const ord = state.orders.find((o) => o.orderId === body.orderId);
      if (!ord) return respond(404, { message: 'Pesanan tidak ditemukan' });
      if (ord.status === 'pending') {
        ord.status = 'settlement';
        ord.paymentType = 'mock';
        ord.settledAt = new Date().toISOString();
        if (ord._product.kind === 'subscription') {
          state.proActive = true;
          state.proExpiresAt = new Date(
            Date.now() + ord._product.amount * 86400000,
          ).toISOString();
        } else {
          state.balance =
            Math.round((state.balance + ord._product.amount) * 1_000_000) /
            1_000_000;
        }
      }
      return respond(201, {
        id: ord.id,
        orderId: ord.orderId,
        status: ord.status,
      });
    }

    // Sessions CRUD
    if (method === 'GET' && url === '/ai/sessions') {
      const items = Array.from(state.sessions.values())
        .reverse()
        .map((s) => ({
          id: s.id,
          tool: s.tool,
          title: s.title,
          messagesCount: s.messages.length,
          createdAt: s.createdAt,
          updatedAt: s.updatedAt,
        }));
      return respond(200, { items, total: items.length });
    }

    if (method === 'POST' && url === '/ai/sessions') {
      state.sessionCounter += 1;
      const id = `67f0000000000000000001${String(state.sessionCounter).padStart(2, '0')}`;
      const now = new Date().toISOString();
      const session = {
        id,
        tool: body.tool,
        title: body.title?.trim() || 'Percakapan baru',
        messages: [],
        createdAt: now,
        updatedAt: now,
      };
      state.sessions.set(id, session);
      return respond(201, { ...session, messages: [...session.messages] });
    }

    if (method === 'DELETE' && url === '/ai/sessions') {
      const deleted = state.sessions.size;
      state.sessions.clear();
      return respond(200, { success: true, deleted });
    }

    const sessionMatch = url.match(/^\/ai\/sessions\/([^/]+)$/);
    if (sessionMatch) {
      const id = sessionMatch[1];
      const s = state.sessions.get(id);
      if (!s) return respond(404, { message: 'Sesi tidak ditemukan' });
      if (method === 'GET') {
        return respond(200, { ...s, messages: [...s.messages] });
      }
      if (method === 'DELETE') {
        state.sessions.delete(id);
        return respond(200, { success: true });
      }
    }

    const msgMatch = url.match(/^\/ai\/sessions\/([^/]+)\/messages$/);
    if (method === 'POST' && msgMatch) {
      const id = msgMatch[1];
      const s = state.sessions.get(id);
      if (!s) return respond(404, { message: 'Sesi tidak ditemukan' });

      const baseAnswer = AI_ANSWERS[s.tool] || AI_ANSWERS.documents;
      const reply =
        body.attachments && body.attachments.length > 0
          ? `${baseAnswer}\n\n[Catatan: ${body.attachments.length} file dilampirkan: ${body.attachments.map((f) => `"${f.name}"`).join(', ')}. Pada mode preview ini konten file tidak dibaca secara nyata — ini adalah respons simulasi.]`
          : baseAnswer;

      const breakdown = estimateBreakdown(body.text, body.attachments, reply);
      const cost = costFor(breakdown);

      if (state.proActive) {
        state.tokensUsedToday += breakdown.totalTokens;
        state.inputTokensToday += breakdown.inputTokens;
        state.outputTokensToday += breakdown.outputTokens;
        state.costUsedToday =
          Math.round((state.costUsedToday + cost) * 1_000_000) / 1_000_000;
      } else if (state.usedToday < state.freeLimit) {
        state.usedToday += 1;
        state.tokensUsedToday += breakdown.totalTokens;
        state.inputTokensToday += breakdown.inputTokens;
        state.outputTokensToday += breakdown.outputTokens;
        state.costUsedToday =
          Math.round((state.costUsedToday + cost) * 1_000_000) / 1_000_000;
      } else if (state.balance >= cost || state.balance > 0) {
        if (state.balance < cost) {
          return respond(402, {
            message:
              'Saldo tidak cukup untuk perkiraan biaya pesan ini. Silakan top-up saldo.',
            code: 'INSUFFICIENT_BALANCE',
            reason: 'insufficient_balance',
            required: cost,
            balance: state.balance,
          });
        }
        state.balance =
          Math.round((state.balance - cost) * 1_000_000) / 1_000_000;
        state.tokensUsedToday += breakdown.totalTokens;
        state.inputTokensToday += breakdown.inputTokens;
        state.outputTokensToday += breakdown.outputTokens;
        state.costUsedToday =
          Math.round((state.costUsedToday + cost) * 1_000_000) / 1_000_000;
      } else {
        return respond(402, {
          message:
            'Kuota harian gratis habis dan saldo tidak mencukupi. Top-up saldo atau aktifkan Pro untuk melanjutkan.',
          code: 'QUOTA_EXCEEDED',
          reason: 'free_limit_reached',
        });
      }

      const now = new Date().toISOString();
      s.messages.push(
        {
          role: 'user',
          text: body.text,
          ...(body.attachments?.length ? { attachments: body.attachments } : {}),
          createdAt: now,
        },
        {
          role: 'assistant',
          text: reply,
          createdAt: now,
        },
      );
      if (s.title === 'Percakapan baru' && body.text) {
        s.title =
          body.text.length > 36 ? `${body.text.slice(0, 36)}...` : body.text;
      }
      s.updatedAt = now;

      return respond(201, {
        session: { ...s, messages: [...s.messages] },
        usage: buildRawServerUsage(),
        assistantText: reply,
        breakdown,
        cost,
      });
    }

    return respond(404, { message: `Route not found: ${method} ${url}` });
  }

  return { state, adapter };
}

describe('Arjuna AI Tools — End-to-End (E2E) Test Suite', () => {
  let vite;
  let mockLms;
  let apiMod;
  let authStoreMod;
  let workspaceStoreMod;
  let prefsStoreMod;
  let SidebarComp;
  let ThreadComp;
  let ComposerComp;
  let ChatHeaderComp;
  let UpgradePageComp;
  let SettingsModalComp;
  let BillingFinishComp;
  let LoginPageComp;

  before(async () => {
    mockLms = createMockLmsBackend();
    vite = await createViteServer({
      root: ROOT_DIR,
      server: { middlewareMode: true },
      appType: 'custom',
      logLevel: 'silent',
    });

    const loadMod = async (spec) => {
      const resolved = await vite.pluginContainer.resolveId(
        spec,
        path.join(ROOT_DIR, 'src/App.tsx'),
      );
      return vite.ssrLoadModule(resolved ? resolved.id : spec);
    };

    apiMod = await loadMod('./lib/api.js');
    apiMod.api.defaults.adapter = mockLms.adapter;

    authStoreMod = await loadMod('./lib/auth-store.js');
    workspaceStoreMod = await loadMod('./store/workspace-store.js');
    prefsStoreMod = await loadMod('./lib/prefs-store.js');

    SidebarComp = (await loadMod('./components/Sidebar.js')).Sidebar;
    ThreadComp = (await loadMod('./components/Thread.js')).Thread;
    ComposerComp = (await loadMod('./components/Composer.js')).Composer;
    ChatHeaderComp = (await loadMod('./components/ChatHeader.js')).ChatHeader;
    UpgradePageComp = (await loadMod('./pages/UpgradePage.js')).UpgradePage;
    SettingsModalComp = (await loadMod('./components/SettingsModal.js')).SettingsModal;
    BillingFinishComp = (await loadMod('./pages/BillingFinish.js')).BillingFinish;
    LoginPageComp = (await loadMod('./pages/LoginPage.js')).LoginPage;
  });

  after(async () => {
    if (vite) await vite.close();
  });

  function renderWithRouter(element, initialEntry = '/') {
    authStoreMod.useAuthStore.getInitialState =
      authStoreMod.useAuthStore.getState;
    workspaceStoreMod.useWorkspaceStore.getInitialState =
      workspaceStoreMod.useWorkspaceStore.getState;
    prefsStoreMod.usePrefsStore.getInitialState =
      prefsStoreMod.usePrefsStore.getState;
    return renderToStaticMarkup(
      React.createElement(
        MemoryRouter,
        { initialEntries: [initialEntry] },
        element,
      ),
    );
  }

  it('1. Identitas Visual: Logo & Favicon identik (byte-for-byte) dengan LMS dan tampil di HTML & komponen UI', () => {
    for (const file of ['logo.png', 'favicon.png', 'favicon.svg']) {
      const aiFile = path.join(ROOT_DIR, 'public', file);
      assert.ok(fs.existsSync(aiFile), `File public/${file} harus ada di AI Tools`);
      if (fs.existsSync(path.join(LMS_PUBLIC_DIR, file))) {
        const aiHash = crypto
          .createHash('sha256')
          .update(fs.readFileSync(aiFile))
          .digest('hex');
        const lmsHash = crypto
          .createHash('sha256')
          .update(fs.readFileSync(path.join(LMS_PUBLIC_DIR, file)))
          .digest('hex');
        assert.equal(
          aiHash,
          lmsHash,
          `Aset ${file} di AI Tools harus identik dengan LMS`,
        );
      }
    }

    const indexHtml = fs.readFileSync(path.join(ROOT_DIR, 'index.html'), 'utf8');
    assert.match(
      indexHtml,
      /<link\s+rel="icon"\s+type="image\/png"\s+href="\/favicon\.png"\s*\/?>/i,
      'index.html wajib memuat <link rel="icon" type="image/png" href="/favicon.png">',
    );

    const sidebarHtml = renderWithRouter(
      React.createElement(SidebarComp, { open: true, onToggle: () => {} }),
    );
    assert.match(sidebarHtml, /src="\/logo\.png"/);
    assert.match(sidebarHtml, /alt="Arjuna Insight"/);

    const threadHtml = renderWithRouter(React.createElement(ThreadComp));
    assert.match(threadHtml, /src="\/logo\.png"/);

    const loginHtml = renderWithRouter(
      React.createElement(LoginPageComp),
      '/login',
    );
    assert.match(loginHtml, /src="\/logo\.png"/);
    assert.match(loginHtml, /Buat akun di LMS/);
    assert.match(loginHtml, /http:\/\/localhost:8123\/register/);

    const billingFinishHtml = renderWithRouter(
      React.createElement(BillingFinishComp),
      '/billing/finish?order_id=ai-test&transaction_status=settlement',
    );
    assert.match(billingFinishHtml, /src="\/logo\.png"/);
  });

  it('2. Mode Tamu (Guest) & Alur Login Token LMS (form email+password)', async () => {
    const { useAuthStore } = authStoreMod;
    const { useWorkspaceStore } = workspaceStoreMod;

    // Boot tanpa token tersimpan -> masuk mode tamu (guest)
    globalThis.localStorage.clear();
    const authedOnBoot = await useAuthStore.getState().boot();
    assert.equal(authedOnBoot, false);
    assert.equal(useAuthStore.getState().status, 'guest');

    const guestLoginHtml = renderWithRouter(
      React.createElement(LoginPageComp),
      '/login',
    );
    assert.match(guestLoginHtml, /Masuk ke Arjuna Insight AI/);
    assert.match(guestLoginHtml, /type="email"/);

    const guestUpgradeHtml = renderWithRouter(
      React.createElement(UpgradePageComp),
      '/upgrade',
    );
    assert.match(guestUpgradeHtml, /Masuk diperlukan/);
    assert.match(guestUpgradeHtml, /src="\/logo\.png"/);

    // Password salah -> 401 dari server, tetap guest, token tidak tersimpan
    await assert.rejects(
      () => useAuthStore.getState().login(mockLms.state.user.email, 'salah'),
      /401/,
    );
    assert.equal(useAuthStore.getState().status, 'guest');
    assert.equal(globalThis.localStorage.getItem('aitools_token'), null);

    // Login benar -> POST /auth/token, token tersimpan, user termuat
    await useAuthStore
      .getState()
      .login(mockLms.state.user.email, mockLms.state.password);
    assert.equal(useAuthStore.getState().status, 'authed');
    assert.equal(useAuthStore.getState().user?.email, 'citra@medcert.local');
    assert.equal(
      globalThis.localStorage.getItem('aitools_token'),
      mockLms.state.accessToken,
    );

    // Boot ulang dengan token tersimpan -> GET /auth/me memulihkan sesi
    assert.equal(await useAuthStore.getState().boot(), true);
    assert.equal(useAuthStore.getState().user?.email, 'citra@medcert.local');

    // Muat sesi & usage awal
    await Promise.all([
      useWorkspaceStore.getState().loadSessions(),
      useWorkspaceStore.getState().refreshUsage(),
    ]);
    const initialUsage = useWorkspaceStore.getState().usage;
    assert.equal(initialUsage?.plan, 'free');
    assert.equal(initialUsage?.free.usedToday, 0);
    assert.equal(initialUsage?.free.limit, 20);
    assert.equal(initialUsage?.free.remaining, 20);
    assert.equal(initialUsage?.canUse, true);

    // Uji 401 di tengah jalan: token tersimpan dibersihkan interceptor (App lalu ke /login)
    mockLms.state.forceNext401 = true;
    await useWorkspaceStore.getState().refreshUsage();
    assert.equal(globalThis.localStorage.getItem('aitools_token'), null);

    // Masuk kembali agar test berikutnya terautentikasi
    await useAuthStore
      .getState()
      .login(mockLms.state.user.email, mockLms.state.password);
    assert.equal(useAuthStore.getState().status, 'authed');
    await useWorkspaceStore.getState().refreshUsage();
    assert.equal(useWorkspaceStore.getState().usage?.canUse, true);
  });

  it('3. Habiskan 20 Limit Harian Gratis di Semua Model AI (Persiapan Dokumen Akreditasi & Audit Rekam Medis)', async () => {
    const { useWorkspaceStore } = workspaceStoreMod;

    // Pastikan mulai di model 1: Persiapan Dokumen Akreditasi (documents)
    useWorkspaceStore.getState().setTool('documents');
    assert.equal(useWorkspaceStore.getState().tool, 'documents');

    // Kirim 10 pesan pertama pada model "documents" (termasuk dengan lampiran pada pesan ke-1)
    for (let i = 1; i <= 10; i++) {
      const attachments =
        i === 1
          ? [
              { name: 'SOP-Triase-IGD.pdf', size: 245760 },
              { name: 'SK-Komite-Mutu.docx', size: 81920 },
            ]
          : [];
      const ok = await useWorkspaceStore
        .getState()
        .send(`Pertanyaan akreditasi ke-${i}: evaluasi dokumen SOP`, attachments);
      assert.equal(ok, true, `Pesan ke-${i} (documents) harus berhasil`);

      const st = useWorkspaceStore.getState();
      assert.equal(st.usage?.free.usedToday, i);
      assert.equal(st.usage?.free.remaining, 20 - i);
      assert.equal(st.usage?.canUse, true);
      assert.equal(st.quotaBlocked, false);
      if (i === 1) {
        const lastMsg = st.activeSession?.messages.at(-1);
        assert.match(lastMsg?.text ?? '', /2 file dilampirkan/);
      }
    }

    const docSessionId = useWorkspaceStore.getState().activeSessionId;
    assert.ok(docSessionId, 'Sesi documents harus terbentuk');
    assert.equal(
      useWorkspaceStore.getState().activeSession?.messages.length,
      20, // 10 user + 10 assistant
    );

    // Ganti ke model 2: Audit Rekam Medis (medical)
    useWorkspaceStore.getState().setTool('medical');
    assert.equal(useWorkspaceStore.getState().tool, 'medical');
    assert.equal(useWorkspaceStore.getState().activeSessionId, null);

    // Kirim pesan ke-11 s.d. ke-20 pada model "medical"
    for (let i = 11; i <= 20; i++) {
      const ok = await useWorkspaceStore
        .getState()
        .send(`Audit rekam medis SOAP kasus ke-${i}`, []);
      assert.equal(ok, true, `Pesan ke-${i} (medical) harus berhasil`);

      const st = useWorkspaceStore.getState();
      assert.equal(st.usage?.free.usedToday, i);
      assert.equal(st.usage?.free.remaining, 20 - i);

      if (i < 20) {
        assert.equal(st.usage?.canUse, true);
        assert.equal(st.quotaBlocked, false);
      } else {
        // Tepat setelah pesan ke-20 selesai dan saldo = Rp 0:
        assert.equal(st.usage?.free.remaining, 0);
        assert.equal(st.usage?.canUse, false);
        assert.equal(
          st.usage?.blockReason,
          'free_limit_reached',
          'Saat 20/20 pesan gratis habis dengan saldo Rp 0, blockReason wajib free_limit_reached',
        );
        assert.equal(st.quotaBlocked, true);
      }
    }
  });

  it('4. Verifikasi Kondisi Limit 20/20 Habis pada Semua Model AI (Tidak Macet, Pesan Jelas, Tidak Buat Sesi Kosong)', async () => {
    const { useWorkspaceStore } = workspaceStoreMod;
    const sessionsBefore = mockLms.state.sessions.size;

    // 4a. Coba kirim pesan ke-21 pada model "medical" (Audit Rekam Medis)
    useWorkspaceStore.getState().startNewChat();
    const signalBefore = useWorkspaceStore.getState().quotaModalSignal;
    const okMedical = await useWorkspaceStore
      .getState()
      .send('Pesan ke-21 di Audit Rekam Medis saat kuota habis', []);
    assert.equal(okMedical, false, 'Pesan ke-21 pada medical harus ditolak');
    assert.equal(
      mockLms.state.sessions.size,
      sessionsBefore,
      'Tidak boleh ada sesi kosong baru yang bocor di server saat terblokir',
    );
    assert.equal(
      useWorkspaceStore.getState().quotaModalSignal,
      signalBefore + 1,
      'Signal modal harus naik agar popup kuota terbuka kembali',
    );
    assert.equal(
      useWorkspaceStore.getState().blockInfo?.reason,
      'free_limit_reached',
    );

    // Render Composer saat terblokir di model "medical"
    const composerMedicalHtml = renderWithRouter(React.createElement(ComposerComp));
    assert.match(composerMedicalHtml, /Kuota gratis harian habis \(20\/20 pesan\)/);
    assert.match(composerMedicalHtml, /Lihat Paket &amp; Upgrade/);
    assert.match(composerMedicalHtml, /Kuota gratis habis/);

    // 4b. Pindah ke model "documents" (Persiapan Dokumen Akreditasi) -> harus tetap terblokir & jelas
    useWorkspaceStore.getState().setTool('documents');
    assert.equal(useWorkspaceStore.getState().tool, 'documents');
    assert.equal(
      useWorkspaceStore.getState().quotaBlocked,
      true,
      'Status quotaBlocked harus tetap aktif saat ganti model AI ke documents',
    );

    const okDocuments = await useWorkspaceStore
      .getState()
      .send('Pesan ke-21 di Persiapan Dokumen Akreditasi saat kuota habis', []);
    assert.equal(okDocuments, false, 'Pesan ke-21 pada documents harus ditolak');
    assert.equal(mockLms.state.sessions.size, sessionsBefore);

    const composerDocsHtml = renderWithRouter(React.createElement(ComposerComp));
    assert.match(composerDocsHtml, /Kuota gratis harian habis \(20\/20 pesan\)/);
    assert.match(
      composerDocsHtml,
      /Persiapan Dokumen Akreditasi &amp; Audit Rekam Medis/,
    );
  });

  it('5. Verifikasi Top-up Saldo, Pemakaian Saldo per Token, dan Kondisi Saldo Habis / Tidak Cukup di Semua Model AI', async () => {
    const { useWorkspaceStore } = workspaceStoreMod;
    const { checkout, devSettle, listOrders } = apiMod;

    // Simulasikan top-up saldo kecil (Rp 30) agar kita bisa menguji:
    // (a) berhasil kirim pesan dengan potong saldo di kedua model AI (~Rp 12,45 + ~Rp 12,68), lalu
    // (b) saldo tersisa ~Rp 4,88 (> 0 tetapi < biaya minimum pesan ~Rp 11,10 -> insufficient_balance), dan
    // (c) kondisi pre-flight & server HTTP 402.
    mockLms.state.balance = 30;
    await useWorkspaceStore.getState().refreshUsage();

    let st = useWorkspaceStore.getState();
    assert.equal(st.usage?.canUse, true, 'Dengan saldo Rp 30, pengguna bisa lanjut chat');
    assert.equal(st.quotaBlocked, false);

    // Render Composer: harus menampilkan indikator "Pakai saldo"
    const usingBalanceHtml = renderWithRouter(React.createElement(ComposerComp));
    assert.match(usingBalanceHtml, /Pakai saldo/);
    assert.match(usingBalanceHtml, /Rp\s*30/);

    // Kirim 1 pesan di model "documents" memakai saldo (~Rp 12,45)
    useWorkspaceStore.getState().setTool('documents');
    const okDocPaid = await useWorkspaceStore
      .getState()
      .send('Review pedoman pelayanan memakai saldo', []);
    assert.equal(okDocPaid, true, 'Pesan berbayar 1 di documents harus berhasil');
    assert.ok(
      useWorkspaceStore.getState().usage.balance < 30 &&
        useWorkspaceStore.getState().usage.balance > 15,
      'Saldo harus terpotong sesuai token pesan 1',
    );

    // Kirim 1 pesan di model "medical" memakai saldo (~Rp 12,68) -> sisa saldo ~Rp 4,88 (< biaya minimum ~Rp 11,10)
    useWorkspaceStore.getState().setTool('medical');
    const okMedPaid = await useWorkspaceStore
      .getState()
      .send('Audit kelengkapan resume medis memakai saldo', []);
    assert.equal(okMedPaid, true, 'Pesan berbayar 2 di medical harus berhasil');

    st = useWorkspaceStore.getState();
    assert.ok(
      st.usage.balance > 0 && st.usage.balance < 11.1,
      `Sisa saldo (${st.usage.balance}) kini di bawah biaya minimum pesan`,
    );
    assert.equal(
      st.usage.canUse,
      false,
      'normalizeUsage harus menandai canUse=false saat sisa saldo < biaya minimum pesan',
    );
    assert.equal(
      st.usage.blockReason,
      'insufficient_balance',
      'blockReason harus insufficient_balance saat sisa saldo tidak cukup',
    );
    assert.equal(st.quotaBlocked, true);

    // Verifikasi tampilan banner "Saldo tidak mencukupi" pada model "medical" & "documents"
    const lowBalanceMedHtml = renderWithRouter(React.createElement(ComposerComp));
    assert.match(lowBalanceMedHtml, /Saldo tidak mencukupi/);
    assert.match(lowBalanceMedHtml, /Top-up \/ Upgrade/);

    useWorkspaceStore.getState().setTool('documents');
    const lowBalanceDocHtml = renderWithRouter(React.createElement(ComposerComp));
    assert.match(lowBalanceDocHtml, /Saldo tidak mencukupi/);

    // Uji skenario 5a (pre-flight): saldo cukup untuk pesan pendek (Rp 15), tetapi pengguna mengirim
    // pesan dengan banyak lampiran sehingga estimasi biaya > Rp 15:
    mockLms.state.balance = 15;
    await useWorkspaceStore.getState().refreshUsage();
    assert.equal(useWorkspaceStore.getState().usage.canUse, true);

    const sessionsCountBefore402 = mockLms.state.sessions.size;
    const manyAttachments = Array.from({ length: 8 }, (_, idx) => ({
      name: `lampiran-${idx + 1}.pdf`,
      size: 10240,
    }));
    const okHeavy = await useWorkspaceStore
      .getState()
      .send('Analisis seluruh lampiran ini secara mendalam', manyAttachments);
    assert.equal(okHeavy, false, 'Pesan dengan biaya > saldo Rp 15 harus gagal dengan aman');
    assert.equal(
      mockLms.state.sessions.size,
      sessionsCountBefore402,
      'Tidak boleh ada sesi kosong yang tertinggal saat gagal saldo tidak cukup',
    );
    assert.equal(
      useWorkspaceStore.getState().blockInfo?.reason,
      'insufficient_balance',
    );
    assert.ok(
      (useWorkspaceStore.getState().blockInfo?.required ?? 0) > 15,
      'Estimasi biaya yang dibutuhkan harus tercatat pada blockInfo',
    );

    // Uji skenario 5b (server HTTP 402 fallback): bila state client mengira saldo masih Rp 15,
    // namun saldo di server ternyata sudah turun menjadi Rp 3 (di bawah biaya pesan),
    // maka server mengembalikan HTTP 402 dan client wajib menghapus sesi baru yang sempat dibuat
    // tanpa me-reload halaman.
    mockLms.state.balance = 15;
    await useWorkspaceStore.getState().refreshUsage(); // client usage.balance = 15, canUse = true
    mockLms.state.balance = 3; // server balance turun tanpa diketahui client
    useWorkspaceStore.getState().startNewChat();
    const okServer402 = await useWorkspaceStore
      .getState()
      .send('Pesan yang memicu HTTP 402 langsung dari server', []);
    assert.equal(okServer402, false);
    assert.equal(
      mockLms.state.sessions.size,
      sessionsCountBefore402,
      'Sesi kosong yang sempat dibuat wajib dihapus kembali saat server merespons HTTP 402',
    );
    assert.equal(useWorkspaceStore.getState().quotaBlocked, true);
    assert.equal(
      useWorkspaceStore.getState().blockInfo?.reason,
      'insufficient_balance',
    );

    // Uji alur checkout Top-up Saldo resmi (topup_25k) + devSettle
    const topupCheckout = await checkout('topup_25k');
    assert.equal(topupCheckout.mock, true);
    assert.equal(topupCheckout.grossAmount, 25000);
    await devSettle(topupCheckout.orderId);
    await useWorkspaceStore.getState().refreshUsage();

    assert.ok(useWorkspaceStore.getState().usage.balance >= 25000);
    assert.equal(useWorkspaceStore.getState().usage.canUse, true);
    assert.equal(useWorkspaceStore.getState().quotaBlocked, false);

    const orders = await listOrders();
    assert.equal(orders.length, 1);
    assert.equal(orders[0].status, 'settlement');
  });

  it('6. Verifikasi Upgrade Langganan Pro, Manajemen Riwayat Sesi, Pengaturan, dan Logout', async () => {
    const { useWorkspaceStore } = workspaceStoreMod;
    const { useAuthStore } = authStoreMod;
    const { usePrefsStore } = prefsStoreMod;
    const { checkout, devSettle } = apiMod;

    // Checkout & settle Pro Bulanan
    const proCheckout = await checkout('pro_monthly');
    assert.equal(proCheckout.product.kind, 'subscription');
    await devSettle(proCheckout.orderId);
    await useWorkspaceStore.getState().refreshUsage();

    const usage = useWorkspaceStore.getState().usage;
    assert.equal(usage?.plan, 'pro');
    assert.equal(usage?.pro.active, true);
    assert.equal(usage?.canUse, true);

    // Kirim pesan di kedua model AI saat Pro aktif -> tanpa batas & tidak memotong saldo
    const balanceBeforeProChat = usage.balance;
    useWorkspaceStore.getState().setTool('documents');
    assert.equal(
      await useWorkspaceStore.getState().send('Pesan Pro di Dokumen Akreditasi', []),
      true,
    );
    useWorkspaceStore.getState().setTool('medical');
    assert.equal(
      await useWorkspaceStore.getState().send('Pesan Pro di Audit Rekam Medis', []),
      true,
    );
    assert.equal(
      useWorkspaceStore.getState().usage.balance,
      balanceBeforeProChat,
      'Langganan Pro tidak boleh memotong saldo uang pengguna',
    );

    // Manajemen riwayat sesi: list, openSession, removeSession, clearHistory
    await useWorkspaceStore.getState().loadSessions();
    const sessions = useWorkspaceStore.getState().sessions;
    assert.ok(sessions.length >= 2, 'Daftar riwayat sesi harus termuat');

    const targetSession = sessions.find((s) => s.tool === 'documents') ?? sessions[0];
    await useWorkspaceStore.getState().openSession(targetSession.id);
    assert.equal(useWorkspaceStore.getState().activeSessionId, targetSession.id);
    assert.equal(useWorkspaceStore.getState().tool, targetSession.tool);

    await useWorkspaceStore.getState().removeSession(targetSession.id);
    assert.ok(
      !useWorkspaceStore.getState().sessions.some((s) => s.id === targetSession.id),
      'Sesi yang dihapus harus hilang dari daftar',
    );

    await useWorkspaceStore.getState().clearHistory();
    assert.equal(useWorkspaceStore.getState().sessions.length, 0);
    assert.equal(useWorkspaceStore.getState().activeSessionId, null);

    // Uji preferensi tampilan (usePrefsStore) & SettingsModal
    usePrefsStore.getState().set({
      fontSize: 'large',
      width: 'wide',
      motion: 'reduced',
      notifyOnComplete: true,
    });
    assert.equal(usePrefsStore.getState().fontSize, 'large');
    assert.equal(usePrefsStore.getState().width, 'wide');

    useWorkspaceStore.getState().setSettingsOpen(true);
    const settingsHtml = renderWithRouter(React.createElement(SettingsModalComp));
    assert.match(settingsHtml, /Pengaturan/);

    // Uji Logout -> bersihkan token & reset state workspace agar tidak bocor ke tamu berikutnya
    await useAuthStore.getState().logout();
    assert.equal(useAuthStore.getState().status, 'guest');
    assert.equal(useAuthStore.getState().user, null);
    assert.equal(globalThis.localStorage.getItem('aitools_token'), null);
    assert.equal(mockLms.state.accessToken, null, 'DELETE /auth/token mencabut token di server');
    assert.equal(useWorkspaceStore.getState().usage, null);
    assert.equal(useWorkspaceStore.getState().sessions.length, 0);
  });

  it('7. UI Konsol: Markdown assistant, banner tamu, streaming SSE + fallback POST, stop, dan error layanan', async () => {
    const { useAuthStore } = authStoreMod;
    const { useWorkspaceStore } = workspaceStoreMod;
    const origFetch = globalThis.fetch;
    const TE = new TextEncoder();

    // Login kembali (test 6 logout) + usage agar pre-flight lolos.
    await useAuthStore
      .getState()
      .login(mockLms.state.user.email, mockLms.state.password);
    await useWorkspaceStore.getState().refreshUsage();

    // 7a. Banner tamu di header (dinamis mengikuti konstanta kuota).
    useAuthStore.getState().clear();
    const headerGuest = renderWithRouter(React.createElement(ChatHeaderComp));
    assert.match(headerGuest, /Kuota tamu \d+ pesan/);
    assert.match(headerGuest, /Login untuk lanjutan/);
    assert.match(headerGuest, /href="\/login"/);
    // Switcher tool tetap tampil dengan dua tool.
    assert.match(headerGuest, /Dokumen/);
    assert.match(headerGuest, /Medis/);
    await useAuthStore
      .getState()
      .login(mockLms.state.user.email, mockLms.state.password);
    await useWorkspaceStore.getState().refreshUsage();

    // 7b. Thread merender markdown assistant (heading, list, blok kode + tombol salin).
    useWorkspaceStore.setState({
      activeSession: {
        id: 'sesi-markdown',
        tool: 'documents',
        title: 'Sesi Markdown',
        messages: [
          { role: 'user', text: 'Coba markdown', createdAt: new Date().toISOString() },
          {
            role: 'assistant',
            text: '# Judul\n\n- poin **tebal**\n- poin dua\n\n```js\nconst x = 1;\n```\n',
            createdAt: new Date().toISOString(),
          },
        ],
      },
      activeSessionId: 'sesi-markdown',
    });
    const mdHtml = renderWithRouter(React.createElement(ThreadComp));
    assert.match(mdHtml, /Judul/, 'heading markdown ter-render');
    assert.match(mdHtml, /<strong>tebal<\/strong>/, 'emphasis GFM ter-render');
    assert.match(mdHtml, /md-code/, 'blok kode terbungkus komponen khusus');
    assert.match(mdHtml, /Salin/, 'tombol salin per blok kode ada');
    useWorkspaceStore.setState({ activeSession: null, activeSessionId: null });

    // 7c. Endpoint SSE belum ada (HTTP 404) → fallback otomatis ke POST existing.
    globalThis.fetch = async () => ({ ok: false, status: 404 });
    const okFallback = await useWorkspaceStore
      .getState()
      .sendStreamed('Pertanyaan lewat fallback POST', []);
    assert.equal(okFallback, true, 'fallback POST harus berhasil');
    const msgsFallback =
      useWorkspaceStore.getState().activeSession?.messages ?? [];
    assert.ok(
      msgsFallback.at(-1)?.role === 'assistant' &&
        (msgsFallback.at(-1)?.text.length ?? 0) > 0,
      'jawaban assistant utuh masuk lewat jalur POST',
    );
    assert.equal(useWorkspaceStore.getState().streaming, false);
    assert.equal(useWorkspaceStore.getState().streamText, '');

    // 7d. Aliran SSE normal: delta bertambah → done → finalisasi jadi pesan.
    const sseChunks = [
      'event: delta\ndata: {"text":"Halo "}\n\n',
      'event: delta\ndata: {"text":"dunia"}\n\n',
      'event: done\ndata: {}\n\n',
    ];
    let idx = 0;
    globalThis.fetch = async () => ({
      ok: true,
      status: 200,
      headers: { get: () => 'text/event-stream' },
      body: {
        getReader: () => ({
          read: async () =>
            idx < sseChunks.length
              ? { done: false, value: TE.encode(sseChunks[idx++]) }
              : { done: true, value: undefined },
        }),
      },
    });
    useWorkspaceStore.getState().startNewChat();
    const okStream = await useWorkspaceStore
      .getState()
      .sendStreamed('Tanya lewat stream', []);
    assert.equal(okStream, true, 'streaming selesai harus sukses');
    const stStream = useWorkspaceStore.getState();
    assert.equal(stStream.streaming, false);
    assert.equal(stStream.streamText, '');
    assert.equal(
      stStream.activeSession?.messages.at(-1)?.text,
      'Halo dunia',
      'teks delta digabung jadi pesan assistant utuh',
    );
    assert.ok(stStream.usage, 'usage di-refresh setelah done');

    // 7e. Stop di tengah stream → pesan parsial tetap tampil, tidak dikirim ulang.
    let partialSent = false;
    globalThis.fetch = async (_url, init) => ({
      ok: true,
      status: 200,
      headers: { get: () => 'text/event-stream' },
      body: {
        getReader: () => ({
          read: async () => {
            if (!partialSent) {
              partialSent = true;
              return {
                done: false,
                value: TE.encode('event: delta\ndata: {"text":"Sebagian"}\n\n'),
              };
            }
            return new Promise((_resolve, reject) => {
              init?.signal?.addEventListener('abort', () =>
                reject(new DOMException('aborted', 'AbortError')),
              );
            });
          },
        }),
      },
    });
    useWorkspaceStore.getState().startNewChat();
    const pending = useWorkspaceStore.getState().sendStreamed('Tanya lalu stop', []);
    await new Promise((r) => setTimeout(r, 30));
    assert.equal(useWorkspaceStore.getState().streaming, true);
    assert.equal(useWorkspaceStore.getState().streamText, 'Sebagian');
    useWorkspaceStore.getState().stopStream();
    assert.equal(await pending, false);
    const stStop = useWorkspaceStore.getState();
    assert.equal(stStop.streaming, false);
    assert.equal(stStop.activeSession?.messages.at(-1)?.text, 'Sebagian');

    // 7f. Event error service_unavailable → pesan inline, tanpa bubble.
    globalThis.fetch = async () => ({
      ok: true,
      status: 200,
      headers: { get: () => 'text/event-stream' },
      body: {
        getReader: () => ({
          read: async () => ({
            done: false,
            value: TE.encode(
              'event: error\ndata: {"kind":"service_unavailable"}\n\n',
            ),
          }),
        }),
      },
    });
    useWorkspaceStore.getState().startNewChat();
    assert.equal(
      await useWorkspaceStore.getState().sendStreamed('Pesan saat layanan mati', []),
      false,
    );
    const stErr = useWorkspaceStore.getState();
    assert.equal(stErr.streamError?.kind, 'service_unavailable');
    const errHtml = renderWithRouter(React.createElement(ThreadComp));
    assert.match(errHtml, /Layanan AI sedang tidak tersedia/);
    assert.equal(errHtml.includes('stream-cursor'), false);

    globalThis.fetch = origFetch;
    useWorkspaceStore.getState().reset();
  });
});
