/** Saldo/angka: rupiah dari nilai (IDR) — pakai Intl id-ID. */
export function formatIDR(amount: number): string {
    const hasSmallFraction = amount > 0 && amount < 100 && Math.abs(amount - Math.round(amount)) >= 0.01;
    return new Intl.NumberFormat('id-ID', {
        style: 'currency',
        currency: 'IDR',
        minimumFractionDigits: hasSmallFraction ? 2 : 0,
        maximumFractionDigits: hasSmallFraction ? 2 : 0,
    }).format(amount);
}

/** Saldo mikro (µIDR) → teks rupiah. */
export function formatMicro(micro: number): string {
    return formatIDR(micro / 1_000_000);
}

/** Format angka polos dengan pemisah ribuan (untuk token). */
export function formatNumber(value: number): string {
    return new Intl.NumberFormat('id-ID').format(value);
}

const FILE_ICONS: Record<string, string> = {
    pdf: '📄',
    doc: '📝',
    docx: '📝',
    txt: '📃',
    png: '🖼️',
    jpg: '🖼️',
    jpeg: '🖼️',
    webp: '🖼️',
};

export function getExt(name: string): string {
    return (name.split('.').pop() ?? '').toLowerCase();
}

export function fileIcon(name: string): string {
    return FILE_ICONS[getExt(name)] ?? '📎';
}

export function fmtSize(bytes: number): string {
    if (bytes < 1024) return `${bytes}B`;
    if (bytes < 1048576) return `${(bytes / 1024).toFixed(0)}KB`;
    return `${(bytes / 1048576).toFixed(1)}MB`;
}

/** Usia singkat ala daftar chat: Baru saja / Nm / Nj / Nh / tanggal. */
export function timeAgo(iso?: string): string {
    if (!iso) return '';
    const ts = new Date(iso).getTime();
    if (Number.isNaN(ts)) return '';
    const diffSec = Math.floor((Date.now() - ts) / 1000);
    if (diffSec < 60) return 'Baru saja';
    const diffMin = Math.floor(diffSec / 60);
    if (diffMin < 60) return `${diffMin}m lalu`;
    const diffHour = Math.floor(diffMin / 60);
    if (diffHour < 24) return `${diffHour}j lalu`;
    const diffDay = Math.floor(diffHour / 24);
    if (diffDay < 7) return `${diffDay}h lalu`;
    return new Date(ts).toLocaleDateString('id-ID', { day: 'numeric', month: 'short' });
}

/** Label plan dalam Bahasa Indonesia. */
export function labelPlan(plan?: string | null): string {
    if (plan === 'pro') return 'Pro';
    if (plan === 'free') return 'Gratis';
    return plan ? plan : '—';
}

/** Label peran pengguna dalam Bahasa Indonesia. */
export function labelRole(role?: string | null): string {
    if (role === 'admin') return 'Admin';
    if (role === 'student') return 'Pengguna';
    return role ? role : '—';
}

/** Label status order/langganan dalam Bahasa Indonesia. */
export function labelOrderStatus(status?: string | null): string {
    switch (status) {
        case 'settlement':
            return 'Berhasil';
        case 'active':
            return 'Aktif';
        case 'pending':
            return 'Menunggu';
        case 'expire':
        case 'expired':
            return 'Kedaluwarsa';
        case 'cancel':
        case 'cancelled':
            return 'Dibatalkan';
        case 'deny':
            return 'Ditolak';
        case 'failure':
            return 'Gagal';
        default:
            return status ? status : '—';
    }
}

/** Label metode pembayaran dalam Bahasa Indonesia. */
export function labelPaymentType(paymentType?: string | null): string {
    if (!paymentType) return '—';
    if (paymentType === 'mock') return 'Simulasi (dev)';
    return paymentType.replace(/_/g, ' ');
}

/** Tanggal singkat untuk tabel (id-ID). */
export function formatDate(iso?: string | null): string {
    if (!iso) return '—';
    const d = new Date(iso);
    if (Number.isNaN(d.getTime())) return '—';
    return d.toLocaleString('id-ID', {
        day: 'numeric',
        month: 'short',
        year: 'numeric',
        hour: '2-digit',
        minute: '2-digit',
    });
}
