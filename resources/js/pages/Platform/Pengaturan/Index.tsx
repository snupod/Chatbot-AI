import { Form, usePage } from '@inertiajs/react';

import type { PageProps } from '../../../types';

interface Profil {
    id: number;
    name: string;
    email: string;
    role: string;
    bio: string;
    avatarUrl: string;
    isActive: boolean;
    hasUserPassword: boolean;
}

const inputKelas =
    'h-11 w-full rounded-lg border border-[#1c2735] bg-[#0a0e13] px-3 text-sm outline-none focus:border-[#14b8a6] disabled:opacity-60';

/** Halaman pengaturan: profil + ganti kata sandi (POST page-handler akun). */
export default function Index({ profil }: { profil: Profil }) {
    const { flash } = usePage<PageProps>().props;

    return (
        <div className="max-w-2xl">
            <h1 className="text-xl font-bold">Pengaturan</h1>
            <p className="text-sm text-[#8494a5]">Profil dan kata sandi akun platform AI Anda.</p>

            {flash?.success && (
                <div
                    role="status"
                    className="mt-4 rounded-lg border border-[#10b981]/40 bg-[#10b981]/10 px-4 py-2.5 text-sm text-[#6ee7b7]"
                >
                    {flash.success}
                </div>
            )}

            <section className="panel mt-5 p-5">
                <h2 className="text-sm font-bold">Profil</h2>
                <Form action="/platform/pengaturan/profil" method="post" className="mt-4 space-y-4">
                    {({ errors, processing }) => (
                        <>
                            <div>
                                <label htmlFor="name" className="mb-1.5 block text-sm font-medium text-[#aebccb]">
                                    Nama
                                </label>
                                <input
                                    id="name"
                                    name="name"
                                    type="text"
                                    required
                                    maxLength={80}
                                    disabled={processing}
                                    defaultValue={profil.name}
                                    className={inputKelas}
                                />
                                {errors.name && (
                                    <p role="alert" className="mt-1 text-sm text-[#fda4af]">
                                        {errors.name}
                                    </p>
                                )}
                            </div>
                            <div>
                                <label htmlFor="email" className="mb-1.5 block text-sm font-medium text-[#aebccb]">
                                    Email (tidak bisa diubah)
                                </label>
                                <input
                                    id="email"
                                    type="email"
                                    disabled
                                    value={profil.email}
                                    className={`${inputKelas} opacity-60`}
                                />
                            </div>
                            <div>
                                <label htmlFor="bio" className="mb-1.5 block text-sm font-medium text-[#aebccb]">
                                    Bio
                                </label>
                                <textarea
                                    id="bio"
                                    name="bio"
                                    rows={3}
                                    maxLength={400}
                                    disabled={processing}
                                    defaultValue={profil.bio}
                                    className="w-full rounded-lg border border-[#1c2735] bg-[#0a0e13] px-3 py-2 text-sm outline-none focus:border-[#14b8a6] disabled:opacity-60"
                                />
                                {errors.bio && (
                                    <p role="alert" className="mt-1 text-sm text-[#fda4af]">
                                        {errors.bio}
                                    </p>
                                )}
                            </div>
                            <div>
                                <label htmlFor="avatar_url" className="mb-1.5 block text-sm font-medium text-[#aebccb]">
                                    URL avatar
                                </label>
                                <input
                                    id="avatar_url"
                                    name="avatar_url"
                                    type="text"
                                    maxLength={500}
                                    disabled={processing}
                                    defaultValue={profil.avatarUrl}
                                    className={inputKelas}
                                />
                                {errors.avatar_url && (
                                    <p role="alert" className="mt-1 text-sm text-[#fda4af]">
                                        {errors.avatar_url}
                                    </p>
                                )}
                            </div>
                            <button
                                type="submit"
                                disabled={processing}
                                className="rounded-lg bg-[#0d9488] px-4 py-2 text-sm font-bold text-[#06251f] hover:bg-[#14b8a6] disabled:opacity-60"
                            >
                                {processing ? 'Menyimpan…' : 'Simpan profil'}
                            </button>
                        </>
                    )}
                </Form>
            </section>

            <section className="panel mt-5 p-5">
                <h2 className="text-sm font-bold">Ganti kata sandi</h2>
                <Form action="/platform/pengaturan/sandi" method="post" className="mt-4 space-y-4">
                    {({ errors, processing }) => (
                        <>
                            {profil.hasUserPassword && (
                                <div>
                                    <label
                                        htmlFor="current_password"
                                        className="mb-1.5 block text-sm font-medium text-[#aebccb]"
                                    >
                                        Kata sandi saat ini
                                    </label>
                                    <input
                                        id="current_password"
                                        name="current_password"
                                        type="password"
                                        autoComplete="current-password"
                                        disabled={processing}
                                        className={inputKelas}
                                    />
                                    {errors.current_password && (
                                        <p role="alert" className="mt-1 text-sm text-[#fda4af]">
                                            {errors.current_password}
                                        </p>
                                    )}
                                </div>
                            )}
                            <div>
                                <label
                                    htmlFor="new_password"
                                    className="mb-1.5 block text-sm font-medium text-[#aebccb]"
                                >
                                    Kata sandi baru
                                </label>
                                <input
                                    id="new_password"
                                    name="new_password"
                                    type="password"
                                    autoComplete="new-password"
                                    required
                                    disabled={processing}
                                    className={inputKelas}
                                />
                                {errors.new_password && (
                                    <p role="alert" className="mt-1 text-sm text-[#fda4af]">
                                        {errors.new_password}
                                    </p>
                                )}
                            </div>
                            <div>
                                <label
                                    htmlFor="new_password_confirmation"
                                    className="mb-1.5 block text-sm font-medium text-[#aebccb]"
                                >
                                    Konfirmasi kata sandi baru
                                </label>
                                <input
                                    id="new_password_confirmation"
                                    name="new_password_confirmation"
                                    type="password"
                                    autoComplete="new-password"
                                    required
                                    disabled={processing}
                                    className={inputKelas}
                                />
                            </div>
                            <button
                                type="submit"
                                disabled={processing}
                                className="rounded-lg bg-[#0d9488] px-4 py-2 text-sm font-bold text-[#06251f] hover:bg-[#14b8a6] disabled:opacity-60"
                            >
                                {processing ? 'Memperbarui…' : 'Perbarui kata sandi'}
                            </button>
                        </>
                    )}
                </Form>
            </section>
        </div>
    );
}
