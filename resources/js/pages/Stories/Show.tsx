import { Head, Link } from '@inertiajs/react';

interface Props {
    story: {
        slug: string;
        title: string;
        description: string;
        completed: boolean;
        author: { name: string };
        genres: { id: number; name: string }[];
    };
    chapters: { id: number; slug: string; title: string; position: number }[];
}

export default function Show({ story, chapters }: Props) {
    return (
        <main className="mx-auto grid max-w-3xl gap-6 px-5 py-8 text-stone-900">
            <Head title={`${story.title} · Vị Cam Quýt`} />
            <Link href="/truyen" className="inline-flex min-h-11 w-fit items-center text-orange-800 underline">
                Danh mục truyện
            </Link>
            <header className="grid gap-3">
                <h1 className="font-serif text-4xl [overflow-wrap:anywhere]">{story.title}</h1>
                <p className="text-stone-600">
                    {story.author.name} · {story.completed ? 'Hoàn thành' : 'Đang ra'}
                </p>
                {story.genres.length > 0 && (
                    <ul className="flex flex-wrap gap-2">
                        {story.genres.map((genre) => (
                            <li key={genre.id}>
                                <Link
                                    href={`/truyen?genre=${genre.id}`}
                                    className="inline-flex min-h-11 items-center rounded-lg bg-orange-50 px-3 text-sm text-orange-900"
                                >
                                    {genre.name}
                                </Link>
                            </li>
                        ))}
                    </ul>
                )}
                <p className="whitespace-pre-line [overflow-wrap:anywhere]">{story.description}</p>
            </header>
            {chapters[0] && (
                <Link
                    href={`/truyen/${story.slug}/chuong/${chapters[0].slug}`}
                    className="inline-flex min-h-11 w-fit items-center rounded-lg bg-orange-800 px-4 font-medium text-white"
                >
                    Đọc từ đầu
                </Link>
            )}
            <section aria-labelledby="chapters">
                <h2 id="chapters" className="mb-3 font-serif text-3xl">
                    Danh sách chương
                </h2>
                {chapters.length ? (
                    <ol className="divide-y divide-stone-200 rounded-xl border border-stone-200">
                        {chapters.map((chapter) => (
                            <li key={chapter.id}>
                                <Link
                                    href={`/truyen/${story.slug}/chuong/${chapter.slug}`}
                                    className="flex min-h-11 items-center px-4 py-2 hover:bg-orange-50"
                                >
                                    Chương {chapter.position} · {chapter.title}
                                </Link>
                            </li>
                        ))}
                    </ol>
                ) : (
                    <p className="text-stone-600">Truyện chưa có chương công khai.</p>
                )}
            </section>
        </main>
    );
}
