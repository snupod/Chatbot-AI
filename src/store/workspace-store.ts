import { create } from 'zustand';
import {
  clearAllSessions,
  createSession,
  deleteSession,
  estimateCostForBreakdown,
  estimateTokenBreakdown,
  AUTH_EXPIRED_EVENT,
  getSession,
  getUsage,
  listSessions,
  guestMessage,
  guestTriesUsed,
  GUEST_MAX_TRIES,
  sendMessage,
  type AiMessage,
  type AiSession,
  type AiSessionSummary,
  type AiToolId,
  type AiUsage,
} from '../lib/api.js';
import { StreamUnavailable, streamChatMessage, type StreamResult } from '../lib/stream.js';
import { clearToken } from '../lib/token-store.js';
import { TOOLS } from '../lib/tools.js';
import { toast, toastError } from '../lib/toast.js';
import { usePrefsStore } from '../lib/prefs-store.js';

export interface PendingAttachment {
  file: File;
}

export interface QuotaBlockInfo {
  reason: 'free_limit_reached' | 'insufficient_balance';
  message: string;
  required?: number;
  balance?: number;
}

/** Kesalahan streaming yang tampil inline di area percakapan. */
export interface StreamErrorInfo {
  kind: string;
  message: string;
}

interface WorkspaceState {
  tool: AiToolId;
  sessions: AiSessionSummary[];
  sessionsLoaded: boolean;
  activeSessionId: string | null;
  activeSession: AiSession | null;
  loadingSession: boolean;
  sending: boolean;
  /** Streaming jawaban berjalan (teks parsial ada di streamText). */
  streaming: boolean;
  streamText: string;
  streamError: StreamErrorInfo | null;
  usage: AiUsage | null;
  quotaBlocked: boolean;
  quotaModalSignal: number;
  blockInfo: QuotaBlockInfo | null;
  billingOpen: boolean;
  settingsOpen: boolean;
  /** Jumlah percobaan tamu terpakai hari ini (sinkron localStorage). */
  guestTries: number;

  setTool: (tool: AiToolId) => void;
  startNewChat: () => void;
  loadSessions: () => Promise<void>;
  openSession: (id: string) => Promise<void>;
  removeSession: (id: string) => Promise<void>;
  clearHistory: () => Promise<void>;
  refreshUsage: () => Promise<void>;
  sendGuest: (
    text: string,
    attachments?: Array<{ name: string; size: number }>,
    opts?: { reasoning?: boolean },
  ) => Promise<boolean>;
  send: (
    text: string,
    attachments: Array<{ name: string; size: number }>,
    opts?: { reasoning?: boolean },
  ) => Promise<boolean>;
  /** Kirim pesan dengan streaming SSE; jatuh ke POST bila endpoint stream tak tersedia. */
  sendStreamed: (text: string, attachments: Array<{ name: string; size: number }>) => Promise<boolean>;
  /** Hentikan streaming berjalan (teks parsial tetap tampil). */
  stopStream: () => void;
  setBillingOpen: (open: boolean) => void;
  setSettingsOpen: (open: boolean) => void;
  /** Hapus semua data sesi/usage dari memori (wajib saat logout/ganti akun). */
  reset: () => void;
}

/** Abort controller streaming berjalan — bukan state reaktif. */
let activeStreamAbort: AbortController | null = null;

export const useWorkspaceStore = create<WorkspaceState>((set, get) => {
  /**
   * Pre-flight kuota/saldo bersama untuk send & sendStreamed: bila kuota gratis
   * habis & bukan Pro, periksa kecukupan saldo terhadap estimasi biaya pesan ini
   * sebelum membuat sesi kosong di server. Mengembalikan false bila terblokir.
   */
  const preflightQuota = (
    text: string,
    attachments: Array<{ name: string; size: number }>,
  ): boolean => {
    const state = get();
    if (!state.usage) return true;
    const isPro = state.usage.plan === 'pro' && Boolean(state.usage.pro?.active);
    const hasFree = state.usage.free.usedToday < state.usage.free.limit;
    if (isPro || hasFree) return true;
    const balance = state.usage.balance ?? state.usage.credits ?? 0;
    const outputTokens = state.tool === 'medical' ? 147 : 146;
    const breakdown = estimateTokenBreakdown(text, attachments, outputTokens);
    const estimatedCost = estimateCostForBreakdown(breakdown, state.usage.pricing);
    if (state.usage.canUse && balance >= estimatedCost) return true;
    const reason = balance > 0 ? 'insufficient_balance' : 'free_limit_reached';
    const msg =
      reason === 'insufficient_balance'
        ? 'Saldo tidak cukup untuk perkiraan biaya pesan ini. Silakan top-up saldo.'
        : 'Kuota harian gratis habis dan saldo tidak mencukupi. Top-up saldo atau aktifkan Pro untuk melanjutkan.';
    set((s) => ({
      quotaBlocked: true,
      quotaModalSignal: s.quotaModalSignal + 1,
      blockInfo: {
        reason,
        message: msg,
        required: estimatedCost,
        balance,
      },
      usage: s.usage
        ? { ...s.usage, canUse: false, blockReason: reason }
        : s.usage,
    }));
    toastError(msg);
    return false;
  };

  return {
  tool: 'documents',
  sessions: [],
  sessionsLoaded: false,
  activeSessionId: null,
  activeSession: null,
  loadingSession: false,
  sending: false,
  streaming: false,
  streamText: '',
  streamError: null,
  usage: null,
  quotaBlocked: false,
  quotaModalSignal: 0,
  blockInfo: null,
  billingOpen: false,
  settingsOpen: false,
  guestTries: guestTriesUsed(),

  setTool: (tool) => {
    set((s) => ({
      tool,
      activeSessionId: null,
      activeSession: null,
      quotaBlocked: s.usage ? !s.usage.canUse : false,
    }));
  },

  startNewChat: () => {
    set((s) => ({
      activeSessionId: null,
      activeSession: null,
      quotaBlocked: s.usage ? !s.usage.canUse : false,
    }));
  },

  loadSessions: async () => {
    try {
      const items = await listSessions();
      set({ sessions: items, sessionsLoaded: true });
    } catch {
      set({ sessionsLoaded: true });
      toastError('Gagal memuat riwayat percakapan');
    }
  },

  openSession: async (id) => {
    const existing = get().sessions.find((s) => s.id === id);
    if (existing) get().setTool(existing.tool as AiToolId);
    set({ activeSessionId: id, loadingSession: true, activeSession: null });
    try {
      const session = await getSession(id);
      set({
        activeSession: session,
        tool: (session.tool as AiToolId) ?? get().tool,
        loadingSession: false,
      });
    } catch {
      set({ loadingSession: false, activeSessionId: null });
      toastError('Sesi tidak ditemukan');
    }
  },

  removeSession: async (id) => {
    try {
      await deleteSession(id);
      const wasActive = get().activeSessionId === id;
      set((s) => ({ sessions: s.sessions.filter((x) => x.id !== id) }));
      if (wasActive) set({ activeSessionId: null, activeSession: null });
      toast('Percakapan dihapus');
    } catch {
      toastError('Gagal menghapus percakapan');
    }
  },

  clearHistory: async () => {
    try {
      await clearAllSessions();
      set({ sessions: [], activeSessionId: null, activeSession: null });
      toast('Semua riwayat dibersihkan');
    } catch {
      toastError('Gagal membersihkan riwayat');
    }
  },

  refreshUsage: async () => {
    try {
      const usage = await getUsage();
      set((s) => ({
        usage,
        quotaBlocked: !usage.canUse,
        blockInfo: usage.canUse
          ? null
          : (s.blockInfo ?? {
              reason: usage.blockReason ?? 'free_limit_reached',
              message:
                usage.blockReason === 'insufficient_balance'
                  ? 'Saldo tidak cukup untuk perkiraan biaya pesan berikutnya. Silakan top-up saldo.'
                  : 'Kuota harian gratis habis dan saldo tidak mencukupi. Top-up saldo atau aktifkan Pro untuk melanjutkan.',
              balance: usage.balance ?? usage.credits ?? 0,
            }),
      }));
    } catch {
      /* biarkan usage lama */
    }
  },

  /** Pesan mode tamu: thread lokal di memori, tanpa sesi server. */
  sendGuest: async (text, attachments, opts) => {
    if (guestTriesUsed() >= GUEST_MAX_TRIES) return false;
    const files = attachments ?? [];
    const now = new Date().toISOString();
    const base = get().activeSession ?? {
      id: 'guest-local',
      tool: get().tool,
      title: 'Coba Tamu',
      messages: [],
    };
    const withUser = {
      ...base,
      messages: [
        ...base.messages,
        { role: 'user' as const, text, ...(files.length ? { attachments: files } : {}), createdAt: now },
      ],
    };
    // activeSessionId ikut diisi — Thread merender pesan hanya bila keduanya ada.
    set({ activeSession: withUser, activeSessionId: withUser.id, sending: true });
    try {
      const reply = await guestMessage(text, opts?.reasoning);
      set({
        activeSession: {
          ...withUser,
          messages: [
            ...withUser.messages,
            { role: 'assistant' as const, text: reply, createdAt: new Date().toISOString() },
          ],
        },
        sending: false,
        guestTries: guestTriesUsed(),
      });
      return true;
    } catch (e) {
      set({ sending: false, guestTries: guestTriesUsed() });
      const status = (e as { response?: { status?: number } })?.response?.status;
      if (status === 401) {
        // Kuota tamu per-IP habis di server — sisa kuota browser ikut ditutup.
        try { localStorage.setItem(`aitools-guest-tries-${new Date().toISOString().slice(0,10)}`, String(GUEST_MAX_TRIES)); } catch { /* noop */ }
      }
      throw e;
    }
  },

  send: async (text, attachments, opts) => {
    const state = get();
    if (state.sending || state.streaming) return false;

    // Pre-flight: blokir pesan bila kuota/saldo tidak cukup (helper bersama).
    if (!preflightQuota(text, attachments)) return false;

    set({ sending: true });

    let createdNewSession = false;
    let sessionId = state.activeSessionId;

    try {
      // Pastikan ada sesi aktif — dibuat lazily pada pesan pertama.
      let session = state.activeSession;
      if (!sessionId) {
        session = await createSession(state.tool);
        sessionId = session.id;
        createdNewSession = true;
        set({ activeSessionId: sessionId, activeSession: session });
      }

      // Optimistik: tampilkan pesan user dulu.
      const optimistic: AiMessage = {
        role: 'user',
        text,
        ...(attachments.length ? { attachments } : {}),
        createdAt: new Date().toISOString(),
      };
      set((s) => ({
        activeSession: s.activeSession
          ? { ...s.activeSession, messages: [...s.activeSession.messages, optimistic] }
          : s.activeSession,
      }));

      try {
        const result = await sendMessage(sessionId, {
          text,
          ...(attachments.length ? { attachments } : {}),
          ...(opts?.reasoning === undefined ? {} : { reasoning: opts.reasoning }),
        });
        set({
          activeSession: result.session,
          usage: result.usage,
          quotaBlocked: !result.usage.canUse,
          blockInfo: result.usage.canUse
            ? null
            : {
                reason: result.usage.blockReason ?? 'free_limit_reached',
                message:
                  result.usage.blockReason === 'insufficient_balance'
                    ? 'Saldo Anda kini di bawah estimasi biaya minimum untuk pesan berikutnya. Silakan top-up saldo atau aktifkan Pro.'
                    : 'Kuota harian gratis hari ini telah terpakai seluruhnya. Top-up saldo atau aktifkan Pro untuk melanjutkan.',
                balance: result.usage.balance ?? result.usage.credits ?? 0,
              },
        });
        if (usePrefsStore.getState().notifyOnComplete) {
          toast('Respons selesai ✓');
        }
      } catch (e) {
        // Gulung balik pesan optimistik bila gagal.
        if (createdNewSession && sessionId) {
          const orphanId = sessionId;
          set({ activeSessionId: null, activeSession: null });
          await deleteSession(orphanId).catch(() => undefined);
        } else {
          set((s) => ({
            activeSession: s.activeSession
              ? {
                  ...s.activeSession,
                  messages: s.activeSession.messages.filter(
                    (m) => m !== optimistic,
                  ),
                }
              : s.activeSession,
          }));
        }

        const errResp = (
          e as {
            response?: {
              status?: number;
              data?: {
                message?: string;
                reason?: 'free_limit_reached' | 'insufficient_balance';
                required?: number;
                balance?: number;
              };
            };
          }
        ).response;
        const status = errResp?.status;
        if (status === 402) {
          const data = errResp?.data;
          const fallbackBalance =
            data?.balance ?? get().usage?.balance ?? get().usage?.credits ?? 0;
          const reason: 'free_limit_reached' | 'insufficient_balance' =
            data?.reason ??
            (fallbackBalance > 0 ? 'insufficient_balance' : 'free_limit_reached');
          const msg =
            data?.message ??
            (reason === 'insufficient_balance'
              ? 'Saldo tidak cukup untuk perkiraan biaya pesan ini. Silakan top-up saldo.'
              : 'Kuota harian gratis habis dan saldo tidak mencukupi. Top-up saldo atau aktifkan Pro untuk melanjutkan.');
          set((s) => ({
            quotaBlocked: true,
            quotaModalSignal: s.quotaModalSignal + 1,
            blockInfo: {
              reason,
              message: msg,
              ...(data?.required !== undefined ? { required: data.required } : {}),
              balance: fallbackBalance,
            },
            usage: s.usage
              ? {
                  ...s.usage,
                  balance: fallbackBalance,
                  credits: fallbackBalance,
                  canUse: false,
                  blockReason: reason,
                }
              : s.usage,
          }));
          toastError(msg);
          void get().refreshUsage();
        } else {
          const msg = errResp?.data?.message ?? 'Gagal mengirim pesan';
          toastError(msg);
        }
        return false;
      }
      void get().loadSessions();
      return true;
    } finally {
      set({ sending: false });
    }
  },

  sendStreamed: async (text, attachments) => {
    const state = get();
    if (state.sending || state.streaming) return false;

    // Pre-flight kuota (helper bersama) — blokir sebelum menyentuh server.
    if (!preflightQuota(text, attachments)) return false;

    // Kontrak SSE hanya membawa `text=` — lampiran tetap lewat POST existing.
    if (attachments.length > 0) {
      return get().send(text, attachments);
    }

    let sessionId = state.activeSessionId;
    try {
      // Pastikan ada sesi aktif — dibuat lazily pada pesan pertama.
      if (!sessionId) {
        const session = await createSession(state.tool);
        sessionId = session.id;
        set({ activeSessionId: sessionId, activeSession: session });
      }
    } catch (e) {
      const msg =
        (e as { response?: { data?: { message?: string } } })?.response?.data
          ?.message ?? 'Gagal membuat sesi percakapan';
      toastError(msg);
      return false;
    }

    // Optimistik: tampilkan pesan user dulu.
    const optimistic: AiMessage = {
      role: 'user',
      text,
      createdAt: new Date().toISOString(),
    };
    set((s) => ({
      activeSession: s.activeSession
        ? { ...s.activeSession, messages: [...s.activeSession.messages, optimistic] }
        : s.activeSession,
      streaming: true,
      streamText: '',
      streamError: null,
    }));

    const controller = new AbortController();
    activeStreamAbort = controller;

    /** Finalisasi: teks (parsial) jadi pesan assistant utuh di sesi aktif. */
    const finalize = (reason: 'done' | 'aborted' | 'error') => {
      activeStreamAbort = null;
      set((s) => {
        const partial = s.streamText.trim().length > 0;
        const base = s.activeSession;
        const messages = partial && base
          ? [
              ...base.messages,
              {
                role: 'assistant' as const,
                text: s.streamText,
                createdAt: new Date().toISOString(),
              },
            ]
          : (base?.messages ?? []);
        return {
          streaming: false,
          streamText: '',
          streamError: reason === 'error' ? s.streamError : null,
          activeSession: base
            ? { ...base, messages }
            : base,
        };
      });
    };

    let result: StreamResult;
    try {
      result = await streamChatMessage(
        sessionId,
        text,
        (chunk) => set((s) => ({ streamText: s.streamText + chunk })),
        controller.signal,
      );
    } catch (e) {
      if (e instanceof StreamUnavailable) {
        // Endpoint SSE belum tersedia (404/bukan SSE) → jalur POST existing.
        // Kembalikan dulu pesan optimistik agar tidak dobel saat POST sukses.
        activeStreamAbort = null;
        set((s) => ({
          streaming: false,
          streamText: '',
          streamError: null,
          activeSession: s.activeSession
            ? {
                ...s.activeSession,
                messages: s.activeSession.messages.filter((m) => m !== optimistic),
              }
            : s.activeSession,
        }));
        return get().send(text, attachments);
      }
      // Jaringan gagal di tengah stream: pesan parsial tetap tampil.
      finalize('aborted');
      toastError('Koneksi ke layanan AI terputus.');
      void get().refreshUsage();
      return false;
    }

    if (result.kind === 'done') {
      finalize('done');
      if (usePrefsStore.getState().notifyOnComplete) toast('Respons selesai ✓');
      // Refresh usage/saldo ringan + riwayat (judul sesi bisa berubah di server).
      void get().refreshUsage();
      void get().loadSessions();
      return true;
    }

    if (result.kind === 'aborted') {
      finalize('aborted');
      void get().refreshUsage();
      void get().loadSessions();
      return false;
    }

    // Event `error` dari server.
    const { kind, message } = result.error;
    if (kind === 'service_unavailable') {
      activeStreamAbort = null;
      set({
        streaming: false,
        streamText: '',
        streamError: {
          kind,
          message:
            message ??
            'Layanan AI sedang tidak tersedia. Silakan coba lagi beberapa saat.',
        },
      });
      void get().refreshUsage();
      return false;
    }
    if (kind === 'insufficient_balance') {
      finalize('error');
      const balance = get().usage?.balance ?? get().usage?.credits ?? 0;
      set((s) => ({
        quotaBlocked: true,
        quotaModalSignal: s.quotaModalSignal + 1,
        blockInfo: {
          reason: 'insufficient_balance',
          message:
            message ??
            'Saldo tidak cukup untuk pesan berikutnya. Silakan top-up saldo.',
          balance,
        },
        usage: s.usage
          ? { ...s.usage, canUse: false, blockReason: 'insufficient_balance' }
          : s.usage,
      }));
      void get().refreshUsage();
      return false;
    }
    // forbidden → sesi login berakhir: bersihkan token, App mengarahkan ke /login.
    clearToken();
    activeStreamAbort = null;
    set({ streaming: false, streamText: '' });
    if (typeof window !== 'undefined') {
      window.dispatchEvent(new Event(AUTH_EXPIRED_EVENT));
    }
    return false;
  },

  stopStream: () => {
    activeStreamAbort?.abort();
  },

  setBillingOpen: (open) => set({ billingOpen: open }),
  setSettingsOpen: (open) => set({ settingsOpen: open }),
  reset: () => {
    activeStreamAbort?.abort();
    activeStreamAbort = null;
    set({
      sessions: [],
      sessionsLoaded: false,
      activeSessionId: null,
      activeSession: null,
      loadingSession: false,
      sending: false,
      streaming: false,
      streamText: '',
      streamError: null,
      usage: null,
      quotaBlocked: false,
      quotaModalSignal: 0,
      blockInfo: null,
      billingOpen: false,
      settingsOpen: false,
      guestTries: guestTriesUsed(),
    });
  },
  };
});

/** Judul sambutan untuk tool aktif. */
export function toolConfig(tool: string) {
  return TOOLS[(tool as AiToolId) in TOOLS ? (tool as AiToolId) : 'documents'];
}
