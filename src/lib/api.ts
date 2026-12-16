import axios, { AxiosError } from 'axios';
import { config } from './config.js';
import { clearToken, getToken } from './token-store.js';

export const api = axios.create({
  baseURL: config.apiUrl,
  headers: { 'Content-Type': 'application/json' },
});

/** Event di window saat sesi berakhir (401 di tengah jalan); App mendengarkannya untuk ke form login. */
export const AUTH_EXPIRED_EVENT = 'aitools:unauthorized';

api.interceptors.request.use((cfg) => {
  const token = getToken();
  if (token) {
    cfg.headers = cfg.headers ?? {};
    (cfg.headers as Record<string, string>)['Authorization'] =
      `Bearer ${token}`;
  }
  return cfg;
});

api.interceptors.response.use(
  (res) => res,
  async (error: AxiosError) => {
    const url = error.config?.url ?? '';
    // /auth/* ditangani pemanggil (form login, boot, logout). Endpoint tamu publik
    // memakai 401 untuk kuota habis — bukan sesi berakhir.
    const isAuthCall = url.includes('/auth/');
    const isGuestCall = url.includes('/ai/guest/');
    if (
      error.response?.status === 401 &&
      !isAuthCall &&
      !isGuestCall &&
      getToken()
    ) {
      clearToken();
      if (typeof window !== 'undefined') {
        window.dispatchEvent(new Event(AUTH_EXPIRED_EVENT));
      }
    }
    throw error;
  },
);

/* ===== Tipe dasar ===== */

export interface SafeUser {
  id: string;
  name: string;
  email: string;
  role: string;
  bio?: string;
  avatarUrl?: string;
  isActive?: boolean;
}

/** Respons POST /auth/token dari LMS. */
export interface TokenResponse {
  token: string;
  token_type: string;
  user: SafeUser;
}

/* ===== Auth (token LMS via form login aplikasi ini) ===== */

/** Masuk dengan email + password akun LMS; 401 bila salah. */
export async function loginWithPassword(
  email: string,
  password: string,
): Promise<TokenResponse> {
  const { data } = await api.post<TokenResponse>('/auth/token', {
    email,
    password,
  });
  return data;
}

/** Pulihkan user dari token tersimpan. Respons boleh polos atau terbungkus `{ user }`. */
export async function fetchMe(): Promise<SafeUser> {
  const { data } = await api.get<SafeUser | { user: SafeUser }>('/auth/me');
  if (data && typeof data === 'object' && 'user' in data && data.user) {
    return data.user;
  }
  return data as SafeUser;
}

/** Cabut token di server LMS (best-effort saat logout). */
export async function revokeToken(): Promise<void> {
  await api.delete('/auth/token');
}

/* ===== AI Workspace: sesi & pesan ===== */

export type AiToolId = 'documents' | 'medical';

export interface AiMessage {
  role: 'user' | 'assistant';
  text: string;
  attachments?: Array<{ name: string; size: number }>;
  createdAt?: string;
}

export interface AiSession {
  id: string;
  tool: string;
  title: string;
  messages: AiMessage[];
  createdAt?: string;
  updatedAt?: string;
}

export interface AiSessionSummary {
  id: string;
  tool: string;
  title: string;
  messagesCount: number;
  createdAt?: string;
  updatedAt?: string;
}

export interface TokenBreakdown {
  inputTokens: number;
  outputTokens: number;
  cacheTokens: number;
  totalTokens: number;
}

export interface AiPricing {
  currency: string;
  inputPer1M: number;
  outputPer1M: number;
  cachePer1M: number;
  topupProducts: Array<{ id: string; label: string; amount: number; price: number }>;
  /** Nominal minimum top-up saldo custom (IDR). */
  minTopupAmount?: number;
}

export interface AiUsage {
  plan: 'free' | 'pro';
  pro: { active: boolean; expiresAt: string | null };
  /** Saldo uang (mata uang mengikuti pricing.currency). */
  balance: number;
  /** @deprecated alias balance */
  credits: number;
  free: { usedToday: number; limit: number; remaining: number };
  tokensUsedToday: number;
  tokenBreakdownToday?: TokenBreakdown;
  costUsedToday?: number;
  pricing?: AiPricing;
  canUse: boolean;
  blockReason: 'free_limit_reached' | 'insufficient_balance' | null;
}

const TOKEN_OVERHEAD_PER_ATTACHMENT = 150;
/** Panjang balasan simulasi minimum di server (584 karakter ≈ 146 token output). */
const MIN_ASSISTANT_OUTPUT_TOKENS = 146;

export function estimateTokenBreakdown(
  text: string,
  attachments?: Array<{ name: string; size: number }>,
  outputTokens = MIN_ASSISTANT_OUTPUT_TOKENS,
): TokenBreakdown {
  const inputTokens = Math.max(
    1,
    Math.ceil(
      (text.length + (attachments?.length ?? 0) * TOKEN_OVERHEAD_PER_ATTACHMENT) / 4,
    ),
  );
  const cacheTokens = 0;
  return {
    inputTokens,
    outputTokens,
    cacheTokens,
    totalTokens: inputTokens + outputTokens + cacheTokens,
  };
}

export function estimateCostForBreakdown(
  breakdown: TokenBreakdown,
  pricing?: Pick<AiPricing, 'inputPer1M' | 'outputPer1M' | 'cachePer1M'>,
): number {
  const inputPer1M = pricing?.inputPer1M ?? 150_000;
  const outputPer1M = pricing?.outputPer1M ?? 75_000;
  const cachePer1M = pricing?.cachePer1M ?? 30_000;
  const cost =
    (breakdown.inputTokens / 1_000_000) * inputPer1M +
    (breakdown.outputTokens / 1_000_000) * outputPer1M +
    (breakdown.cacheTokens / 1_000_000) * cachePer1M;
  return Math.round(cost * 1_000_000) / 1_000_000;
}

export function estimateMinMessageCost(
  pricing?: Pick<AiPricing, 'inputPer1M' | 'outputPer1M' | 'cachePer1M'>,
): number {
  return estimateCostForBreakdown(estimateTokenBreakdown('a'), pricing);
}

/**
 * Normalisasi status kuota/saldo agar alasan blokir (`free_limit_reached` vs
 * `insufficient_balance`) dan `canUse` selalu akurat, termasuk saat kuota
 * gratis 20/20 habis dengan saldo Rp 0 maupun saat sisa saldo > 0 tetapi
 * kurang dari biaya minimum 1 pesan.
 */
export function normalizeUsage(raw: AiUsage): AiUsage {
  const balance = raw.balance ?? raw.credits ?? 0;
  const proActive = raw.plan === 'pro' && Boolean(raw.pro?.active);
  const freeLimit = raw.free?.limit ?? 20;
  const usedToday = raw.free?.usedToday ?? 0;
  const remaining = Math.max(0, freeLimit - usedToday);
  const canUseFree = usedToday < freeLimit;
  const minCost = estimateMinMessageCost(raw.pricing);
  const canUseBalance = balance >= minCost;
  const canUse = proActive || canUseFree || canUseBalance;

  let blockReason: AiUsage['blockReason'] = null;
  if (!canUse) {
    // Jika ada sisa saldo positif namun < biaya minimum pesan, atau user sudah
    // pernah memakai saldo berbayar hari ini lalu habis, tandai insufficient_balance.
    // Jika kuota gratis habis dan saldo masih <= 0, tandai free_limit_reached.
    blockReason =
      balance > 0 ? 'insufficient_balance' : 'free_limit_reached';
  }

  return {
    ...raw,
    balance,
    credits: balance,
    free: {
      usedToday,
      limit: freeLimit,
      remaining,
    },
    canUse,
    blockReason,
  };
}

export async function listSessions(): Promise<AiSessionSummary[]> {
  const { data } = await api.get<{ items: AiSessionSummary[]; total: number }>(
    '/ai/sessions',
  );
  return data.items;
}

export async function createSession(
  tool: AiToolId,
): Promise<AiSession> {
  const { data } = await api.post<AiSession>('/ai/sessions', { tool });
  return data;
}

export async function getSession(id: string): Promise<AiSession> {
  const { data } = await api.get<AiSession>(`/ai/sessions/${id}`);
  return data;
}

export async function deleteSession(id: string): Promise<void> {
  await api.delete(`/ai/sessions/${id}`);
}

export async function clearAllSessions(): Promise<void> {
  await api.delete('/ai/sessions');
}

export interface SendMessageResult {
  session: AiSession;
  usage: AiUsage;
  assistantText: string;
  breakdown?: TokenBreakdown;
  cost?: number;
}

/** Kuota pesan tamu per browser per hari (sinkron dengan batas server per-IP). */
export const GUEST_MAX_TRIES = 3;

function guestTriesKey(): string {
  return `aitools-guest-tries-${new Date().toISOString().slice(0, 10)}`;
}

export function guestTriesUsed(): number {
  try {
    return Number(localStorage.getItem(guestTriesKey()) ?? '0');
  } catch {
    return GUEST_MAX_TRIES;
  }
}

function bumpGuestTries(): void {
  try {
    localStorage.setItem(guestTriesKey(), String(guestTriesUsed() + 1));
  } catch {
    /* mode privat: biarkan, server tetap menghitung per-IP */
  }
}

/** Kirim pesan tamu (publik, tanpa akun) — diteruskan ke layanan AI eksternal oleh LMS. */
export async function guestMessage(
  text: string,
  reasoning?: boolean,
): Promise<string> {
  const { data } = await api.post<{ reply: string }>('/ai/guest/message', {
    text,
    ...(reasoning === undefined ? {} : { reasoning }),
  });
  bumpGuestTries();
  return data.reply;
}

export async function sendMessage(
  sessionId: string,
  input: {
    text: string;
    attachments?: Array<{ name: string; size: number }>;
    /** Mode berpikir (reasoning) — opsional; diabaikan bila backend belum mendukung. */
    reasoning?: boolean;
  },
): Promise<SendMessageResult> {
  const { data } = await api.post<SendMessageResult>(
    `/ai/sessions/${sessionId}/messages`,
    input,
  );
  return {
    ...data,
    usage: normalizeUsage(data.usage),
  };
}

/* ===== AI Billing ===== */

export interface AiProduct {
  id: string;
  /** subscription = langganan Pro, topup = isi saldo uang. */
  kind: 'subscription' | 'topup';
  label: string;
  /** Total dibayar (termasuk pajak untuk langganan). */
  price: number;
  /** subscription: durasi hari; topup: nominal saldo. */
  amount: number;
  /** topup: nominal saldo (alias). */
  balance?: number;
  subtotal?: number;
  tax?: number;
  taxPercent?: number;
  originalPrice?: number;
  discountLabel?: string;
  durationDays?: number;
}

export interface CheckoutResult {
  orderId: string;
  token: string | null;
  redirectUrl: string | null;
  mock: boolean;
  grossAmount: number;
  product: AiProduct;
}

export async function getUsage(): Promise<AiUsage> {
  const { data } = await api.get<AiUsage>('/ai/billing/usage');
  return normalizeUsage(data);
}

export async function getPricing(): Promise<AiPricing> {
  const { data } = await api.get<AiPricing>('/ai/billing/pricing');
  return data;
}

export async function listProducts(): Promise<AiProduct[]> {
  const { data } = await api.get<{ items: AiProduct[] }>('/ai/billing/products');
  return data.items;
}

export async function checkout(
  productId: string,
  amount?: number,
): Promise<CheckoutResult> {
  const { data } = await api.post<CheckoutResult>('/ai/billing/checkout', {
    productId,
    ...(amount !== undefined ? { amount } : {}),
  });
  return data;
}

export async function devSettle(orderId: string): Promise<void> {
  await api.post('/ai/billing/dev-settle', { orderId });
}

/* ===== Riwayat pesanan AI ===== */

export interface AiOrder {
  id: string;
  productId: string;
  orderId: string;
  grossAmount: number;
  status: string;
  paymentType?: string;
  settledAt?: string;
  createdAt?: string;
}

export async function listOrders(): Promise<AiOrder[]> {
  const { data } = await api.get<{ items: AiOrder[] }>('/ai/billing/orders/me');
  return data.items;
}
