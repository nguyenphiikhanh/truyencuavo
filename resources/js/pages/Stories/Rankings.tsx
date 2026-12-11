import { Head, Link } from '@inertiajs/react';

interface Props {
    ranked: { title: string; slug: string; reader_count: number }[];
    period: 'day' | 'week';
}

const tab =
    'inline-flex min-h-11 items-center rounded-full border border-site-line bg-site-surface px-4 text-sm font-semibold text-site-link aria-[current=page]:bg-site-soft';

export default function Rankings({ ranked, period }: Props) {
    return (
        <main id="noi-dung" className="mx-auto grid w-full max-w-3xl gap-5 px-4 py-8 sm:px-6">
            <Head title="Bảng xếp hạng · Vị Cam Quýt" />
            <h1 className="text-3xl font-bold">Bảng xếp hạng</h1>
            <nav aria-label="Khoảng thời gian" className="flex flex-wrap gap-3">
                <Link href="/xep-hang" aria-current={period === 'day' ? 'page' : undefined} className={tab}>
                    Hôm nay
                </Link>
                <Link
                    href="/xep-hang?period=week"
                    aria-current={period === 'week' ? 'page' : undefined}
                    className={tab}
                >
                    7 ngày gần nhất
                </Link>
            </nav>
            <p className="text-sm text-site-muted">
                Xếp theo số thành viên khác nhau đã đọc chương trong{' '}
                {period === 'day' ? 'ngày hiện tại' : '7 ngày gần nhất'}, tính theo giờ Việt Nam.
            </p>
            {ranked.length ? (
                <ol className="divide-y divide-site-line overflow-hidden rounded-xl border border-site-line bg-site-surface">
                    {ranked.map((story) => (
                        <li key={story.slug}>
                            <Link
                                href={`/truyen/${story.slug}`}
                                className="flex min-h-11 flex-wrap items-center justify-between gap-2 px-4 py-3 hover:bg-site-soft"
                            >
                                <span className="font-semibold [overflow-wrap:anywhere]">{story.title}</span>
                                <span className="text-sm text-site-muted">{story.reader_count} thành viên</span>
                            </Link>
                        </li>
                    ))}
                </ol>
            ) : (
                <p className="rounded-xl border border-site-line bg-site-surface p-4 text-site-muted">
                    Chưa có lượt đọc trong khoảng thời gian này.
                </p>
            )}
        </main>
    );
}
