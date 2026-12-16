import type { FormEvent } from 'react';
import { Link, useForm, type ResolvedComponent } from '@inertiajs/react';

import AuthLayout from '../../../Layouts/AuthLayout';
import PasswordInput from './PasswordInput';

/** Halaman masuk sesi platform AI (keputusan port: register langsung aktif). */
export default function Login() {
    const { data, setData, post, processing, errors, reset } = useForm({
        email: '',
        password: '',
        remember: false,
    });

    const submit = (event: FormEvent) => {
        event.preventDefault();
        post('/platform/login', { onFinish: () => reset('password') });
    };

    return (
        <>
            <h1 className="text-2xl font-bold">Masuk ke platform</h1>
            <p className="mt-1 mb-6 text-sm text-[#8494a5]">
                Akses chat dokumen &amp; medis, riwayat, kuota, dan tagihan Anda.
            </p>
            <form onSubmit={submit} className="space-y-4">
                <div>
                    <label htmlFor="email" className="mb-1.5 block text-sm font-medium text-[#aebccb]">
                        Email
                    </label>
                    <input
                        id="email"
                        type="email"
                        autoComplete="email"
                        required
                        disabled={processing}
                        maxLength={160}
                        value={data.email}
                        onChange={(event) => setData('email', event.target.value)}
                        placeholder="nama@contoh.id"
                        className="h-11 w-full rounded-lg border border-[#1c2735] bg-[#0a0e13] px-3 text-sm outline-none focus:border-[#14b8a6] disabled:opacity-60"
                    />
                    {errors.email && (
                        <p role="alert" className="mt-1 text-sm text-[#fda4af]">
                            {errors.email}
                        </p>
                    )}
                </div>
                <div>
                    <label htmlFor="password" className="mb-1.5 block text-sm font-medium text-[#aebccb]">
                        Password
                    </label>
                    <PasswordInput
                        id="password"
                        autoComplete="current-password"
                        required
                        disabled={processing}
                        maxLength={72}
                        value={data.password}
                        onChange={(value) => setData('password', value)}
                    />
                    {errors.password && (
                        <p role="alert" className="mt-1 text-sm text-[#fda4af]">
                            {errors.password}
                        </p>
                    )}
                    <label className="mt-2 flex items-center gap-2 text-sm text-[#8494a5]">
                        <input
                            type="checkbox"
                            checked={data.remember}
                            onChange={(event) => setData('remember', event.target.checked)}
                        />
                        Ingat saya
                    </label>
                </div>
                <button
                    type="submit"
                    disabled={processing}
                    className="h-11 w-full rounded-lg bg-[#0d9488] text-sm font-bold text-[#06251f] hover:bg-[#14b8a6] disabled:opacity-60"
                >
                    {processing ? 'Memproses...' : 'Masuk'}
                </button>
            </form>
            <p className="mt-4 text-center text-sm text-[#8494a5]">
                Belum punya akun?{' '}
                <Link className="text-[#2dd4bf] underline underline-offset-2" href="/platform/register">
                    Daftar di sini
                </Link>
            </p>
            <p className="mt-2 text-center text-xs text-[#5b6b7d]">
                Tamu tetap bisa mencoba{' '}
                <Link className="underline underline-offset-2" href="/platform/chat">
                    chat di /chat
                </Link>
                .
            </p>
        </>
    );
}

(Login as ResolvedComponent).layout = AuthLayout;
