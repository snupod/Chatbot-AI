import { Link } from '@inertiajs/react';

interface Props {
    error: {
        status: number;
        message: string;
    };
}

/** Halaman galat Inertia dengan tema gelap platform. */
export default function Error({ error }: Props) {
    return (
        <div className="grid min-h-screen place-items-center bg-[#0a0e13] px-6 text-[#dde5ed]">
            <main className="text-center">
                <p className="num text-6xl font-bold text-[#2dd4bf]">{error.status}</p>
                <p className="mt-3 text-sm text-[#8494a5]">{error.message}</p>
                <Link
                    href="/"
                    className="mt-6 inline-block rounded-lg bg-[#0d9488] px-5 py-2.5 text-sm font-bold text-[#06251f] hover:bg-[#14b8a6]"
                >
                    Kembali ke beranda
                </Link>
            </main>
        </div>
    );
}
