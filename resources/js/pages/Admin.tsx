import { Head, Link } from '@inertiajs/react';

export default function Admin() {
    return (
        <main className="mx-auto grid min-h-dvh max-w-5xl content-start gap-6 px-5 py-10 text-stone-900">
            <Head title="Quản trị" />
            <Link href="/tai-khoan" className="inline-flex min-h-11 w-fit items-center text-orange-800 underline">
                Tài khoản
            </Link>
            <h1 className="font-serif text-4xl">Quản trị Vị Cam Quýt</h1>
        </main>
    );
}
