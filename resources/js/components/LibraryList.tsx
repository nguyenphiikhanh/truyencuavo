import { Head, Link } from '@inertiajs/react';
import type { ReactNode } from 'react';

export type LibraryStory = { slug: string; title: string };
export type LibraryPage<T extends LibraryStory = LibraryStory> = {
    data: T[];
    prev_page_url: string | null;
    next_page_url: string | null;
};

export default function LibraryList({
    children,
    title,
    current,
    stories,
    empty,
}: {
    children: ReactNode;
    title: string;
    current: 'follows' | 'history';
    stories: LibraryPage;
    empty: string;
}) {
    return (
        <main id="noi-dung" className="mx-auto grid w-full max-w-3xl gap-5 px-4 py-8 sm:px-6">
            <Head title={`${title} · Vị Cam Quýt`} />
            <h1 className="text-3xl font-bold">{title}</h1>
            <nav aria-label="Tủ truyện" className="flex flex-wrap gap-3 text-sm font-semibold text-site-link">
                <Link
                    href="/tu-truyen"
                    aria-current={current === 'follows' ? 'page' : undefined}
                    className="inline-flex min-h-11 items-center rounded-full border border-site-line bg-site-surface px-4 aria-[current=page]:bg-site-soft"
                >
                    Đang theo dõi
                </Link>
                <Link
                    href="/lich-su"
                    aria-current={current === 'history' ? 'page' : undefined}
                    className="inline-flex min-h-11 items-center rounded-full border border-site-line bg-site-surface px-4 aria-[current=page]:bg-site-soft"
                >
                    Lịch sử đọc
                </Link>
            </nav>
            {stories.data.length ? (
                <ul className="divide-y divide-site-line overflow-hidden rounded-xl border border-site-line bg-site-surface">
                    {children}
                </ul>
            ) : (
                <>
                    <p className="text-site-muted">{empty}</p>
                    <Link
                        href="/truyen"
                        className="inline-flex min-h-11 w-fit items-center font-semibold text-site-link underline"
                    >
                        Khám phá truyện
                    </Link>
                </>
            )}
            {(stories.prev_page_url || stories.next_page_url) && (
                <nav aria-label="Phân trang" className="flex flex-wrap gap-4 text-site-link">
                    {stories.prev_page_url && (
                        <Link href={stories.prev_page_url} className="inline-flex min-h-11 items-center underline">
                            Trang trước
                        </Link>
                    )}
                    {stories.next_page_url && (
                        <Link href={stories.next_page_url} className="inline-flex min-h-11 items-center underline">
                            Trang sau
                        </Link>
                    )}
                </nav>
            )}
        </main>
    );
}
