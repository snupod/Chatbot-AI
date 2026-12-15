import type { AiToolId } from './api.js';

export interface ToolConfig {
  id: AiToolId;
  name: string;
  subtitle: string;
  title: string;
  intro: string;
  suggestions: string[];
  icons: string[];
}

const SVG = (body: string) =>
  `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${body}</svg>`;

const ICONS = {
  clipboard: SVG(
    '<rect x="8" y="2" width="8" height="4" rx="1"/><path d="M16 4h2a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2h2"/><path d="m9 14 2 2 4-4"/>',
  ),
  file: SVG(
    '<path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z"/><polyline points="14 2 14 8 20 8"/><line x1="16" y1="13" x2="8" y2="13"/><line x1="16" y1="17" x2="8" y2="17"/><polyline points="10 9 9 9 8 9"/>',
  ),
  search: SVG(
    '<circle cx="11" cy="11" r="8"/><line x1="21" y1="21" x2="16.65" y2="16.65"/>',
  ),
  shield: SVG(
    '<path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z"/>',
  ),
  fileDoc: SVG(
    '<path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z"/><polyline points="14 2 14 8 20 8"/><line x1="16" y1="13" x2="8" y2="13"/><line x1="16" y1="17" x2="8" y2="17"/>',
  ),
};

export const TOOLS: Record<AiToolId, ToolConfig> = {
  documents: {
    id: 'documents',
    name: 'Persiapan Dokumen Akreditasi',
    subtitle: 'SK · SOP · Pedoman · Kebijakan',
    title: 'Apa yang ingin kamu persiapkan hari ini?',
    intro:
      'Tinjau struktur SK, SOP, pedoman, atau kebijakan untuk persiapan akreditasi. Mulai dengan pertanyaan atau pilih contoh instruksi.',
    suggestions: [
      'Apa saja bagian penting dalam sebuah SOP?',
      'Buat checklist review surat keputusan.',
      'Bagaimana cara menilai konsistensi antar-dokumen?',
      'Apa yang perlu diperiksa sebelum audit internal?',
    ],
    icons: [ICONS.clipboard, ICONS.file, ICONS.search, ICONS.shield],
  },
  medical: {
    id: 'medical',
    name: 'Audit Rekam Medis',
    subtitle: 'Kelengkapan · Konsistensi · SOAP',
    title: 'Apa yang ingin kamu audit hari ini?',
    intro:
      'Bantu susun kerangka audit kelengkapan dan konsistensi rekam medis. Gunakan contoh anonim atau sintetis; jangan memasukkan data pasien asli pada halaman preview.',
    suggestions: [
      'Buat checklist audit kelengkapan SOAP.',
      'Apa yang diperiksa pada autentikasi rekam medis?',
      'Bagaimana memeriksa konsistensi dokumentasi?',
      'Bantu susun format ringkasan temuan audit.',
    ],
    icons: [ICONS.clipboard, ICONS.shield, ICONS.search, ICONS.fileDoc],
  },
};

export const TOOL_LIST: AiToolId[] = ['documents', 'medical'];

export const TOOL_EMOJI: Record<string, string> = {
  documents: 'Akreditasi',
  medical: 'Rekam Medis',
};
