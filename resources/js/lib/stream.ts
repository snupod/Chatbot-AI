/**
 * Konsumsi aliran SSE `GET /api/ai/sessions/{id}/messages/stream?text=…`
 * memakai fetch + reader (same-origin, cookie sesi dikirim otomatis; guard
 * token dengan fallback sesi menerima). Port lib/stream.ts Web AI lama.
 */

/** Kontrak event SSE backend: delta (potongan teks), done (finalisasi), error. */
export type StreamErrorKind =
    | 'service_unavailable'
    | 'insufficient_balance'
    | 'forbidden'
    | 'message_limit'
    | 'internal'
    | 'stream_error';

export interface StreamError {
    kind: StreamErrorKind;
    message?: string;
}

export type StreamResult =
    | { kind: 'done'; payload?: unknown }
    | { kind: 'error'; error: StreamError }
    | { kind: 'aborted' };

/**
 * Dilempar bila endpoint stream tak tersedia (404, bukan SSE, dsb.) — pemanggil
 * wajib jatuh ke jalur POST /api/ai/sessions/{id}/messages yang sudah ada.
 */
export class StreamUnavailable extends Error {
    status: number;

    constructor(status: number, message?: string) {
        super(message ?? `Stream tidak tersedia (HTTP ${status})`);
        this.name = 'StreamUnavailable';
        this.status = status;
    }
}

interface SseBlock {
    event: string;
    data: string;
}

function parseBlock(block: string): SseBlock | null {
    let event = 'message';
    const dataLines: string[] = [];
    for (const line of block.split(/\r?\n/)) {
        if (!line || line.startsWith(':')) continue; // komentar keep-alive
        if (line.startsWith('event:')) {
            event = line.slice(6).trim();
        } else if (line.startsWith('data:')) {
            dataLines.push(line.slice(5).trimStart());
        }
    }
    if (dataLines.length === 0 && event === 'message') return null;
    return { event, data: dataLines.join('\n') };
}

function extractText(payload: unknown): string {
    if (typeof payload === 'string') return payload;
    if (payload && typeof payload === 'object') {
        const p = payload as Record<string, unknown>;
        if (typeof p.text === 'string') return p.text;
        if (typeof p.delta === 'string') return p.delta;
    }
    return '';
}

/**
 * Konsumsi aliran SSE satu pesan. Menyelesaikan dengan hasil akhir; abort
 * controller menghasilkan `{ kind: 'aborted' }`.
 */
export async function streamChatMessage(
    sessionId: number | string,
    text: string,
    onDelta: (chunk: string) => void,
    signal?: AbortSignal,
): Promise<StreamResult> {
    const res = await fetch(`/api/ai/sessions/${sessionId}/messages/stream?text=${encodeURIComponent(text)}`, {
        method: 'GET',
        headers: { Accept: 'text/event-stream' },
        signal,
    });

    if (!res.ok) throw new StreamUnavailable(res.status);
    const contentType = res.headers.get('content-type') ?? '';
    if (!contentType.includes('text/event-stream') || !res.body) {
        throw new StreamUnavailable(200, 'Respons bukan aliran SSE');
    }

    const reader = res.body.getReader();
    const decoder = new TextDecoder();
    let buffer = '';

    const handle = (block: SseBlock): StreamResult | null => {
        let payload: unknown = block.data;
        try {
            payload = JSON.parse(block.data) as unknown;
        } catch {
            /* data teks polos */
        }
        if (block.event === 'delta') {
            const chunk = extractText(payload);
            if (chunk) onDelta(chunk);
            return null;
        }
        if (block.event === 'done') return { kind: 'done', payload };
        if (block.event === 'error') {
            const p = (payload ?? {}) as Record<string, unknown>;
            const inner = (p.error ?? {}) as Record<string, unknown>;
            const kind =
                (typeof p.kind === 'string' ? p.kind : undefined) ??
                (typeof inner.kind === 'string' ? inner.kind : undefined) ??
                'stream_error';
            const message =
                (typeof p.message === 'string' ? p.message : undefined) ??
                (typeof inner.message === 'string' ? inner.message : undefined);
            return {
                kind: 'error',
                error: { kind: kind as StreamErrorKind, ...(message ? { message } : {}) },
            };
        }
        return null;
    };

    try {
        for (;;) {
            const { done, value } = await reader.read();
            if (done) break;
            buffer += decoder.decode(value, { stream: true });
            const parts = buffer.split(/\r?\n\r?\n/);
            buffer = parts.pop() ?? '';
            for (const raw of parts) {
                const block = parseBlock(raw);
                if (!block) continue;
                const result = handle(block);
                if (result) return result;
            }
        }
        // Server menutup stream tanpa event done — perlakukan sebagai selesai.
        return { kind: 'done' };
    } catch (e) {
        if (e instanceof DOMException && e.name === 'AbortError') {
            return { kind: 'aborted' };
        }
        throw e;
    }
}
