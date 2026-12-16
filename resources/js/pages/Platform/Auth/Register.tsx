import type { FormEvent } from 'react';
import { Link, useForm, type ResolvedComponent } from '@inertiajs/react';

import AuthLayout from '../../../Layouts/AuthLayout';
import PasswordInput from './PasswordInput';

/** Halaman pendaftaran: akun baru langsung aktif (tanpa verifikasi email). */
export default function Register() {
    const { data, setData, post, processing, errors } = useForm({
        name: '',
        email: '',
        password: '',
        password_confirmation: '',
    });

    const submit = (event: FormEvent) => {
        event.preventDefault();
        post('/platform/register');
    };

    return (
        <>
            <h1 className="text-2xl font-bold">Buat akun</h1>
            <p className="mt-1 mb-6 text-sm text-[#8494a5]">
                Akun langsung aktif — tanpa verifikasi email. Mulai dari kuota gratis harian.
            </p>
            <form onSubmit={submit} className="space-y-4">
                <div>
                    <label htmlFor="name" className="mb-1.5 block text-sm font-medium text-[#aebccb]">
                        Nama
                    </label>
                    <input
                        id="name"
                        type="text"
                        autoComplete="name"
                        required
                        disabled={processing}
                        maxLength={80}
                        value={data.name}
                        onChange={(event) => setData('name', event.target.value)}
                        className="h-11 w-full rounded-lg border border-[#1c2735] bg-[#0a0e13] px-3 text-sm outline-none focus:border-[#14b8a6] disabled:opacity-60"
                    />
                    {errors.name && (
                        <p role="alert" className="mt-1 text-sm text-[#fda4af]">
                            {errors.name}
                        </p>
                    )}
                </div>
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
                        autoComplete="new-password"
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
                </div>
                <div>
                    <label htmlFor="password_confirmation" className="mb-1.5 block text-sm font-medium text-[#aebccb]">
                        Konfirmasi password
                    </label>
                    <PasswordInput
                        id="password_confirmation"
                        autoComplete="new-password"
                        required
                        disabled={processing}
                        maxLength={72}
                        value={data.password_confirmation}
                        onChange={(value) => setData('password_confirmation', value)}
                    />
                </div>
                <button
                    type="submit"
                    disabled={processing}
                    className="h-11 w-full rounded-lg bg-[#0d9488] text-sm font-bold text-[#06251f] hover:bg-[#14b8a6] disabled:opacity-60"
                >
                    {processing ? 'Memproses...' : 'Daftar'}
                </button>
            </form>
            <p className="mt-4 text-center text-sm text-[#8494a5]">
                Sudah punya akun?{' '}
                <Link className="text-[#2dd4bf] underline underline-offset-2" href="/platform/login">
                    Masuk di sini
                </Link>
            </p>
        </>
    );
}

(Register as ResolvedComponent).layout = AuthLayout;
