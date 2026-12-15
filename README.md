# Arjuna AI Tools (AI Medivista)

Aplikasi web **AI Tools untuk domain kesehatan** (React 19 + Vite + TypeScript) yang terintegrasi dengan **LMS Arjuna Insight/Medivista** untuk **SSO lintas domain, penagihan, dan penyimpanan riwayat percakapan**. Berjalan sebagai SPA di domain terpisah dari LMS.

> **Catatan arsitektur:** balasan asisten dihasilkan oleh **LLM eksternal** (slot OpenAI-compatible: GPT / Gemini / OpenRouter / Groq / DeepSeek) yang dipanggil server-side oleh API LMS (`apps/api/src/modules/ai-workspace/llm-client.ts`) — **API key tidak pernah diekspos ke browser** dan **nol kebutuhan infrastruktur AI lokal** (yang "berpikir" di server provider). Autentikasi, kuota, langganan, saldo, pesanan, dan riwayat chat dikelola oleh API LMS. Bila provider tidak dapat dihubungi, balasan otomatis jatuh ke template statis dengan catatan di akhir jawaban (env `AI_LLM_*` di LMS).

## Fitur utama

- **Dua AI tool (antarmuka):** *Persiapan Dokumen Akreditasi* dan *Audit Rekam Medis* — keduanya memakai jalur LLM eksternal yang sama dengan system prompt per-tool di LMS (`llm-client.ts`).
- **SSO lintas domain:** login lewat LMS dengan one-time token (`/callback`), access token di memori, refresh token (rotasi) disimpan lokal untuk sesi lintas domain.
- **Workspace & riwayat server-side:** sesi/pesan disimpan di LMS (MongoDB) dan terisolasi per akun.
- **Mode tamu:** dapat menjelajah antarmuka dengan batasan (tanpa simpan riwayat/billing/checkout/pengaturan); aksi terbatas memicu prompt masuk.
- **Penagihan & kuota (via LMS/Midtrans):**
  - **Saldo uang (IDR)** dipotong per pesan berdasarkan estimasi pemakaian token: tarif per 1M token **input/output/cache** (dapat diatur admin).
  - **Free:** kuota harian, lalu pakai saldo bila tersedia.
  - **Pro:** paket langganan dengan durasi & harga yang **dapat dikelola admin** (mis. bulanan/3 bulan/tahunan/2 tahun), mendukung **diskon** (harga coret/label) dan **pajak** (persentase, total = subtotal + pajak).
  - **Top-up saldo:** paket preset dan **nominal custom** (minimum ditentukan admin).
  - Checkout Midtrans Snap (`/upgrade`), webhook pesanan AI (`ai-…`) ditangani LMS; mode mock/dev tersedia bila gateway belum dikonfigurasi.

## Arsitektur singkat

- **Frontend (repo ini):** React SPA (`:5174` dev) — UI, SSO callback, workspace, upgrade/pengaturan.
- **Backend (repo LMS, NestJS + MongoDB):** autentikasi/SSO, `ai-workspace` (sesi & pesan + klien LLM eksternal), `ai-billing` (pricing, usage, saldo, langganan, pesanan, checkout, webhook).

Koleksi terkait di MongoDB (LMS): `ai_sessions`, `ai_usage_daily`, `ai_subscriptions`, `ai_credit_ledger`, `ai_orders`, `sso_tokens`, `ai_pricing_settings`, dll.

## Menjalankan (development)

Prasyarat: API LMS berjalan.

```bash
# di proyek LMS (contoh .env)
# CORS_ORIGIN=http://localhost:5173,http://localhost:5174
# AI_APP_URL=http://localhost:5174

# di proyek ini
npm install
cp .env.example .env   # sesuaikan jika perlu
npm run dev            # http://localhost:5174
```

Variabel env (`.env`):
- `VITE_LMS_API_URL` — URL API LMS (dev: `http://localhost:3000/api`)
- `VITE_LMS_WEB_URL` — URL web LMS (dev: `http://localhost:5173`)

## Build & deploy

```bash
npm run build   # output statis di dist/
```

- Host `dist/` sebagai SPA (fallback ke `index.html`, rute seperti `/`, `/callback`, `/billing/finish`, `/upgrade`).
- Set `VITE_LMS_API_URL` & `VITE_LMS_WEB_URL` ke domain produksi, dan di LMS set `CORS_ORIGIN` + `AI_APP_URL` sesuai domain AI.
- Arahkan notifikasi Midtrans ke webhook LMS (`/api/payments/webhook`) yang menangani order `ai-`.

## Catatan

- Tarif token, paket/langganan Pro (durasi, harga, diskon, pajak), dan minimum/produk top-up dikelola dari **panel admin LMS** (Harga AI), bukan hardcode di frontend.
- Token SSO sekali-pakai & berumur pendek; refresh token disimpan lokal (konsekuensi SSO lintas domain). Pertimbangkan penguatan (mis. subdomain bersama) untuk produksi.
