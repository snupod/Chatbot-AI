import type { PageProps as InertiaPageProps } from '@inertiajs/core';

/** Pengguna pada shared props: bidang aman + status billing (tanpa sandi). */
export interface AuthUser {
    id: number;
    name: string;
    email: string;
    role: string;
    /** Saldo mikro-IDR dari modul chat (Σ ledger). */
    saldoMicro: number;
    langganan: { status: string; expiresAt: string } | null;
}

export interface CheckoutFlash {
    orderId: string;
    label: string;
    grossAmount: number;
}

/** Shared props HandleInertiaRequests (lihat src/http/middleware). */
export interface PageProps extends InertiaPageProps {
    name?: string;
    auth?: { user: AuthUser | null };
    flash?: { success?: string; error?: string; checkout?: CheckoutFlash | null };
    status?: string;
    [key: string]: unknown;
}

/* ---------- Bentuk API modul chat (paritas DTO Rust) ---------- */

export type AiToolId = 'documents' | 'medical';

export interface AiMessage {
    role: 'user' | 'assistant';
    text: string;
    attachments?: Array<{ name: string; size: number }>;
    createdAt: string;
}

export interface AiSession {
    id: number;
    tool: AiToolId;
    title: string;
    messages: AiMessage[];
    createdAt: string;
    updatedAt: string;
}

export interface AiSessionSummary {
    id: number;
    tool: AiToolId;
    title: string;
    messagesCount: number;
    createdAt: string;
    updatedAt: string;
}

export interface AiPricing {
    currency: string;
    inputPer1M: number;
    outputPer1M: number;
    cachePer1M: number;
    topupProducts: Array<{ id: string; label: string; amount: number; price: number }>;
    minTopupAmount: number;
    subscriptionPlans: Array<{
        id: string;
        label: string;
        durationDays: number;
        price: number;
        originalPrice?: number;
        discountLabel?: string;
    }>;
    taxPercent: number;
}

export interface AiUsage {
    plan: 'free' | 'pro';
    pro: { active: boolean; expiresAt: string | null };
    balance: number;
    credits: number;
    free: { usedToday: number; limit: number; remaining: number };
    tokensUsedToday: number;
    tokenBreakdownToday: { inputTokens: number; outputTokens: number; cacheTokens: number; totalTokens: number };
    costUsedToday: number;
    pricing: AiPricing;
    canUse: boolean;
    blockReason: string | null;
}

export interface AiProduct {
    id: string;
    kind: 'subscription' | 'topup';
    label: string;
    price: number;
    amount: number;
    balance?: number;
    subtotal?: number;
    tax?: number;
    taxPercent?: number;
    originalPrice?: number;
    discountLabel?: string;
    durationDays?: number;
}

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
