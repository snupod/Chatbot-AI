import '../css/app.css';

import { createInertiaApp, router } from '@inertiajs/react';
import type { ResolvedComponent } from '@inertiajs/react';

import AppLayout from './Layouts/AppLayout';

void createInertiaApp<Record<string, unknown>>({
    serverHead: true,
    progress: {
        // Aksen teal — bukan oranye bawaan.
        color: '#14b8a6',
    },
    // Layout default (Inertia v3, persistent): halaman tanpa properti
    // `layout` sendiri dibungkus AppLayout. Halaman konsol chat menimpa
    // dengan `Chat.layout = BareLayout` (shell sendiri, full-bleed).
    resolve: async (name) => {
        const pages = import.meta.glob<{ default: ResolvedComponent }>('./pages/**/*.tsx');
        const page = await pages[`./pages/${name}.tsx`]?.();
        if (!page) {
            throw new Error(`Page not found: ${name}`);
        }
        if (!page.default.layout) {
            page.default.layout = AppLayout;
        }
        return page.default;
    },
});

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
