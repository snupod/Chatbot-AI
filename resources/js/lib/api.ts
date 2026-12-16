import type { AiProduct, AiSession, AiSessionSummary, AiToolId, AiUsage } from '../types';

const AI = '/api/ai';

/** Kuota pesan tamu per IP per 24 jam (domain `tamu`, dihitung server). */
export const TAMU_KUOTA = 5;

async function json<T>(url: string, init?: RequestInit): Promise<T> {
    const headers: Record<string, string> = { 'Content-Type': 'application/json' };
    if (init?.headers) Object.assign(headers, init.headers);
    const res = await fetch(url, { ...init, headers });
    if (!res.ok) {
        const body = await res.json().catch(() => null);
        const message = body && typeof body.message === 'string' ? body.message : `HTTP ${res.status}`;
        throw Object.assign(new Error(message), { status: res.status, body });
    }
    return (await res.json()) as T;
}

/** Daftar sesi milik pengguna (maks 200, terbaru diperbarui di depan). */
export function listSessions(): Promise<{ items: AiSessionSummary[]; total: number }> {
    return json(`${AI}/sessions`);
}

/** Buat sesi baru milik pengguna. */
export function createSession(tool: AiToolId, title?: string): Promise<AiSession> {
    return json(`${AI}/sessions`, { method: 'POST', body: JSON.stringify({ tool, title }) });
}

/** Ambil satu sesi beserta pesannya. */
export function getSession(id: number | string): Promise<AiSession> {
    return json(`${AI}/sessions/${id}`);
}

/** Hapus satu sesi milik pengguna. */
export function deleteSession(id: number | string): Promise<void> {
    return json(`${AI}/sessions/${id}`, { method: 'DELETE' });
}

/** Hapus semua sesi milik pengguna. */
export function clearAllSessions(): Promise<void> {
    return json(`${AI}/sessions`, { method: 'DELETE' });
}

/** Usage pengguna: saldo, kuota, token & biaya hari ini, harga. */
export function getUsage(): Promise<AiUsage> {
    return json(`${AI}/billing/usage`);
}

/** Daftar produk yang bisa dibeli (langganan + topup). */
export function listProducts(): Promise<{ items: AiProduct[] }> {
    return json(`${AI}/billing/products`);
}

/** Pesan tamu publik: tool documents, kuota per IP dihitung server. */
export async function guestMessage(text: string): Promise<string> {
    const data = await json<{ reply: string }>(`${AI}/guest/message`, {
        method: 'POST',
        body: JSON.stringify({ text }),
    });
    return data.reply;
}
