import { Form, Link } from '@inertiajs/react';

import StoryCover from '../../components/StoryCover';

interface Props {
    stories: {
        data: { id: number; slug: string; title: string; author: { name: string }; completed: boolean }[];
        prev_page_url: string | null;
        next_page_url: string | null;
    };
    genres: { id: number; name: string }[];
    search: string;
    genre: number | null;
    completed: boolean | null;
    landing: { name: string; slug: string; description: string | null } | null;
}

export default function Index({ stories, genres, search, genre, completed, landing }: Props) {
    return (
        <main id="noi-dung" className="mx-auto grid w-full max-w-6xl gap-6 px-4 py-8 sm:px-6 text-site-text">
            <div className="grid gap-2">
                {landing && (
                    <Link href="/truyen" className="inline-flex min-h-11 w-fit items-center text-site-link underline">
                        Danh mục truyện
                    </Link>
                )}
                <h1 className="text-3xl font-bold tracking-tight">
                    {landing ? `Truyện ${landing.name}` : 'Danh mục truyện'}
                </h1>
                {landing?.description && (
                    <p className="max-w-prose whitespace-pre-line text-site-muted">{landing.description}</p>
                )}
            </div>
            <Form
                key={JSON.stringify([search, genre, completed])}
                action="/truyen"
                method="get"
                className="grid gap-3 sm:grid-cols-[2fr_1fr_1fr_auto] sm:items-end"
            >
                {({ processing }) => (
                    <>
                        <label className="grid gap-1 text-sm font-medium">
                            Tên truyện hoặc tác giả
                            <input
                                className="min-h-11 min-w-0 rounded-lg border border-site-line bg-site-surface px-3 text-base"
                                name="q"
                                type="search"
                                defaultValue={search}
                                maxLength={100}
                            />
                        </label>
                        <label className="grid gap-1 text-sm font-medium">
                            Thể loại
                            <select
                                className="min-h-11 min-w-0 rounded-lg border border-site-line bg-site-surface px-3"
                                name="genre"
                                defaultValue={genre ?? ''}
                            >
                                <option value="">Tất cả</option>
                                {genres.map((item) => (
                                    <option key={item.id} value={item.id}>
                                        {item.name}
                                    </option>
                                ))}
                            </select>
                        </label>
                        <label className="grid gap-1 text-sm font-medium">
                            Trạng thái
                            <select
                                className="min-h-11 min-w-0 rounded-lg border border-site-line bg-site-surface px-3"
                                name="completed"
                                defaultValue={completed === null ? '' : String(completed)}
                            >
                                <option value="">Tất cả</option>
                                <option value="false">Đang ra</option>
                                <option value="true">Hoàn thành</option>
                            </select>
                        </label>
                        <button
                            disabled={processing}
                            className="min-h-11 rounded-lg bg-site-action px-5 font-medium text-site-on-action disabled:opacity-60"
                        >
                            {processing ? 'Đang cập nhật…' : 'Tìm truyện'}
                        </button>
                    </>
                )}
            </Form>
            {stories.data.length ? (
                <ul className="grid grid-cols-2 gap-3 sm:grid-cols-3 sm:gap-4 lg:grid-cols-5">
                    {stories.data.map((story) => (
                        <li key={story.id} className="site-scroll-enter">
                            <Link
                                href={`/truyen/${story.slug}`}
                                className="group block h-full overflow-hidden rounded-xl border border-site-line bg-site-surface hover:border-site-link"
                            >
                                <div className="overflow-hidden">
                                    <StoryCover slug={story.slug} title={story.title} />
                                </div>
                                <div className="p-3">
                                    <h2 className="line-clamp-2 font-semibold">{story.title}</h2>
                                    <p className="mt-1 text-sm text-site-muted">
                                        {story.author.name} · {story.completed ? 'Hoàn thành' : 'Đang ra'}
                                    </p>
                                </div>
                            </Link>
                        </li>
                    ))}
                </ul>
            ) : (
                <p className="rounded-xl bg-site-soft p-5 text-site-muted">Chưa có truyện phù hợp.</p>
            )}
            <nav aria-label="Phân trang" className="flex flex-wrap gap-4 text-site-link">
                {stories.prev_page_url && (
                    <Link className="inline-flex min-h-11 items-center underline" href={stories.prev_page_url}>
                        Trang trước
                    </Link>
                )}
                {stories.next_page_url && (
                    <Link className="inline-flex min-h-11 items-center underline" href={stories.next_page_url}>
                        Trang sau
                    </Link>
                )}
            </nav>
        </main>
    );
}
