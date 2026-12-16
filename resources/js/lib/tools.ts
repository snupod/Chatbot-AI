import type { AiToolId } from '../types';

export interface ToolConfig {
    id: AiToolId;
    name: string;
    subtitle: string;
    title: string;
    intro: string;
    suggestions: string[];
}

export const TOOLS: Record<AiToolId, ToolConfig> = {
    documents: {
        id: 'documents',
        name: 'Persiapan Dokumen Akreditasi',
        subtitle: 'SK · SOP · Pedoman · Kebijakan',
        title: 'Apa yang ingin kamu persiapkan hari ini?',
        intro: 'Tinjau struktur SK, SOP, pedoman, atau kebijakan untuk persiapan akreditasi. Mulai dengan pertanyaan atau pilih contoh instruksi.',
        suggestions: [
            'Apa saja bagian penting dalam sebuah SOP?',
            'Buat checklist review surat keputusan.',
            'Bagaimana cara menilai konsistensi antar-dokumen?',
            'Apa yang perlu diperiksa sebelum audit internal?',
        ],
    },
    medical: {
        id: 'medical',
        name: 'Audit Rekam Medis',
        subtitle: 'Kelengkapan · Konsistensi · SOAP',
        title: 'Apa yang ingin kamu audit hari ini?',
        intro: 'Bantu susun kerangka audit kelengkapan dan konsistensi rekam medis. Gunakan contoh anonim atau sintetis; jangan memasukkan data pasien asli.',
        suggestions: [
            'Buat checklist audit kelengkapan SOAP.',
            'Apa yang diperiksa pada autentikasi rekam medis?',
            'Bagaimana memeriksa konsistensi dokumentasi?',
            'Bantu susun format ringkasan temuan audit.',
        ],
    },
};

export const TOOL_LIST: AiToolId[] = ['documents', 'medical'];

export function toolConfig(tool: string): ToolConfig {
    return TOOLS[(tool as AiToolId) in TOOLS ? (tool as AiToolId) : 'documents'];
}

export function toolBadge(tool: string): string {
    return tool === 'medical' ? 'Medis' : 'Dokumen';
}
