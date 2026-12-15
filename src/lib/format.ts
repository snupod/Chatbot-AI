export function esc(x: string): string {
  return String(x).replace(
    /[&<>"']/g,
    (c) =>
      ({
        '&': '&amp;',
        '<': '&lt;',
        '>': '&gt;',
        '"': '&quot;',
        "'": '&#39;',
      })[c] ?? c,
  );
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

export function formatTimeAgo(iso?: string): string {
  if (!iso) return '';
  const ts = new Date(iso).getTime();
  const diffSec = Math.floor((Date.now() - ts) / 1000);
  if (diffSec < 60) return 'Baru saja';
  const diffMin = Math.floor(diffSec / 60);
  if (diffMin < 60) return `${diffMin}m lalu`;
  const diffHour = Math.floor(diffMin / 60);
  if (diffHour < 24) return `${diffHour}j lalu`;
  const diffDay = Math.floor(diffHour / 24);
  if (diffDay < 7) return `${diffDay}h lalu`;
  return new Date(ts).toLocaleDateString('id-ID', {
    day: 'numeric',
    month: 'short',
  });
}

/** Label usia percakapan ala ChatGPT: Hari ini / Kemarin / N hr / N mg / N bln / N thn. */
export function chatAgeLabel(iso?: string): string {
  if (!iso) return '';
  const d = new Date(iso);
  if (Number.isNaN(d.getTime())) return '';
  const startOfDay = (x: Date) =>
    new Date(x.getFullYear(), x.getMonth(), x.getDate()).getTime();
  const diffDay = Math.round((startOfDay(new Date()) - startOfDay(d)) / 86400000);
  if (diffDay <= 0) return 'Hari ini';
  if (diffDay === 1) return 'Kemarin';
  if (diffDay < 7) return `${diffDay} hr`;
  if (diffDay < 30) return `${Math.floor(diffDay / 7)} mg`;
  if (diffDay < 365) return `${Math.floor(diffDay / 30)} bln`;
  return `${Math.floor(diffDay / 365)} thn`;
}

export function formatIDR(amount: number): string {
  const hasSmallFraction =
    amount > 0 && amount < 100 && Math.abs(amount - Math.round(amount)) >= 0.01;
  return new Intl.NumberFormat('id-ID', {
    style: 'currency',
    currency: 'IDR',
    minimumFractionDigits: hasSmallFraction ? 2 : 0,
    maximumFractionDigits: hasSmallFraction ? 2 : 0,
  }).format(amount);
}
