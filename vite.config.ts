import { defineConfig } from 'vite';
import react from '@vitejs/plugin-react';

// Saat di-deploy di bawah subpath (mis. /model-ai/), set base sesuai path.
export default defineConfig({
  plugins: [react()],
  server: {
    port: 5174,
    // Dual-bind (0.0.0.0 + ::) — 'localhost' saja hanya bind [::1] di Windows ini.
    host: true,
  },
});
