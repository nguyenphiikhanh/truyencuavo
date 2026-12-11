import { Form, Head, Link } from '@inertiajs/react';

export default function Account({ name, isAdmin }: { name: string; isAdmin: boolean }) {
    return (
        <main id="noi-dung" className="flex-1 px-5 py-10 text-site-text">
            <Head title="Tài khoản" />
            <section className="mx-auto grid w-full max-w-xl gap-5 rounded-3xl border border-site-line bg-site-surface p-6 sm:p-9">
                <h1 className="font-serif text-4xl">Tài khoản</h1>
                <p>{name}</p>
                <nav aria-label="Đọc truyện" className="flex flex-wrap gap-4 text-site-link">
                    <Link href="/tu-truyen" className="inline-flex min-h-11 items-center underline">
                        Tủ truyện
                    </Link>
                    <Link href="/lich-su" className="inline-flex min-h-11 items-center underline">
                        Lịch sử đọc
                    </Link>
                </nav>
                {isAdmin && (
                    <Link href="/admin" className="inline-flex min-h-11 w-fit items-center text-site-link underline">
                        Khu quản trị
                    </Link>
                )}
                <Form action="/dang-xuat" method="post">
                    {({ processing }) => (
                        <button
                            disabled={processing}
                            className="min-h-11 rounded-lg bg-site-action px-4 font-medium text-site-on-action hover:bg-site-action-hover disabled:opacity-60"
                        >
                            {processing ? 'Đang đăng xuất…' : 'Đăng xuất'}
                        </button>
                    )}
                </Form>
            </section>
        </main>
    );
}
