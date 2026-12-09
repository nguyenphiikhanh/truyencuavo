import { Head, Link } from '@inertiajs/react';

export default function Welcome({ signedIn }: { signedIn: boolean }) {
    return (
        <div className="min-h-dvh bg-orange-50 text-stone-900">
            <Head title="Vị Cam Quýt" />
            <header className="border-b border-orange-200">
                <nav
                    aria-label="Điều hướng chính"
                    className="mx-auto flex max-w-5xl flex-wrap items-center justify-between gap-x-5 px-5 py-3"
                >
                    <Link href="/" className="inline-flex min-h-11 items-center font-bold text-orange-900">
                        Vị Cam Quýt
                    </Link>
                    {signedIn ? (
                        <Link href="/tai-khoan" className="inline-flex min-h-11 items-center text-sm font-medium">
                            Tài khoản
                        </Link>
                    ) : (
                        <div className="flex flex-wrap items-center gap-x-4 text-sm font-medium">
                            <Link href="/dang-nhap" className="inline-flex min-h-11 items-center">
                                Đăng nhập
                            </Link>
                            <Link href="/dang-ky" className="inline-flex min-h-11 items-center">
                                Đăng ký
                            </Link>
                        </div>
                    )}
                </nav>
            </header>
            <main className="mx-auto max-w-5xl px-5 py-12">
                <h1 className="font-serif text-5xl sm:text-6xl">Vị Cam Quýt</h1>
            </main>
        </div>
    );
}
