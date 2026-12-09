import { Head, Link } from '@inertiajs/react';

interface Props {
    signedIn: boolean;
    latest: { id: number; title: string; slug: string; author: { name: string } }[];
}

export default function Welcome({ signedIn, latest }: Props) {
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
                <Link
                    href="/truyen"
                    className="mt-6 inline-flex min-h-11 items-center rounded-lg bg-orange-800 px-5 font-medium text-white"
                >
                    Khám phá truyện
                </Link>
                <section className="mt-10 grid gap-4" aria-labelledby="latest-stories">
                    <h2 id="latest-stories" className="font-serif text-3xl">
                        Truyện mới cập nhật
                    </h2>
                    {latest.length ? (
                        <ul className="grid gap-3 sm:grid-cols-2 lg:grid-cols-4">
                            {latest.map((story) => (
                                <li key={story.id}>
                                    <Link
                                        href={`/truyen/${story.slug}`}
                                        className="block h-full rounded-xl border border-orange-100 bg-white p-4 hover:border-orange-300"
                                    >
                                        <h3 className="font-semibold">{story.title}</h3>
                                        <p className="text-sm text-stone-600">{story.author.name}</p>
                                    </Link>
                                </li>
                            ))}
                        </ul>
                    ) : (
                        <p className="text-stone-600">Chưa có truyện công khai.</p>
                    )}
                </section>
            </main>
        </div>
    );
}
