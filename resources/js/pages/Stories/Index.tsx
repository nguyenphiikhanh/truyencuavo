import { Form, Head, Link } from '@inertiajs/react';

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
}

export default function Index({ stories, genres, search, genre, completed }: Props) {
    return (
        <main className="mx-auto grid max-w-5xl gap-6 px-5 py-8 text-stone-900">
            <Head title="Danh mục truyện · Vị Cam Quýt" />
            <Link href="/" className="inline-flex min-h-11 w-fit items-center text-orange-800">
                Vị Cam Quýt
            </Link>
            <h1 className="font-serif text-4xl">Danh mục truyện</h1>
            <Form action="/truyen" method="get" className="grid gap-3 sm:grid-cols-[2fr_1fr_1fr_auto] sm:items-end">
                {({ processing }) => (
                    <>
                        <label className="grid gap-1 text-sm font-medium">
                            Tên truyện hoặc tác giả
                            <input
                                className="min-h-11 min-w-0 rounded-lg border border-stone-400 px-3 text-base"
                                name="q"
                                type="search"
                                defaultValue={search}
                                maxLength={100}
                            />
                        </label>
                        <label className="grid gap-1 text-sm font-medium">
                            Thể loại
                            <select
                                className="min-h-11 min-w-0 rounded-lg border border-stone-400 px-3"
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
                                className="min-h-11 min-w-0 rounded-lg border border-stone-400 px-3"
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
                            className="min-h-11 rounded-lg bg-orange-800 px-5 font-medium text-white disabled:opacity-60"
                        >
                            {processing ? 'Đang cập nhật…' : 'Tìm truyện'}
                        </button>
                    </>
                )}
            </Form>
            {stories.data.length ? (
                <ul className="grid gap-3 sm:grid-cols-2 lg:grid-cols-3">
                    {stories.data.map((story) => (
                        <li key={story.id}>
                            <Link
                                href={`/truyen/${story.slug}`}
                                className="block h-full rounded-xl border border-orange-100 bg-orange-50 p-4 hover:border-orange-300"
                            >
                                <h2 className="text-lg font-semibold">{story.title}</h2>
                                <p className="text-sm text-stone-600">
                                    {story.author.name} · {story.completed ? 'Hoàn thành' : 'Đang ra'}
                                </p>
                            </Link>
                        </li>
                    ))}
                </ul>
            ) : (
                <p className="rounded-xl bg-stone-100 p-5 text-stone-700">Chưa có truyện phù hợp.</p>
            )}
            <nav aria-label="Phân trang" className="flex flex-wrap gap-4 text-orange-800">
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
