import { Form, Head, Link } from '@inertiajs/react';

export default function Account({ name, isAdmin }: { name: string; isAdmin: boolean }) {
    return (
        <main className="min-h-dvh bg-orange-50 px-5 py-10 text-stone-900">
            <Head title="Tài khoản" />
            <section className="mx-auto grid max-w-xl gap-5 rounded-3xl border border-orange-100 bg-white p-6 sm:p-9">
                <Link href="/" className="w-fit font-semibold text-orange-800">
                    Vị Cam Quýt
                </Link>
                <h1 className="font-serif text-4xl">Tài khoản</h1>
                <p>{name}</p>
                {isAdmin && (
                    <Link href="/admin" className="inline-flex min-h-11 w-fit items-center text-orange-800 underline">
                        Khu quản trị
                    </Link>
                )}
                <Form action="/dang-xuat" method="post">
                    {({ processing }) => (
                        <button
                            disabled={processing}
                            className="min-h-11 rounded-lg bg-orange-800 px-4 font-medium text-white hover:bg-orange-900 disabled:opacity-60"
                        >
                            {processing ? 'Đang đăng xuất…' : 'Đăng xuất'}
                        </button>
                    )}
                </Form>
            </section>
        </main>
    );
}
