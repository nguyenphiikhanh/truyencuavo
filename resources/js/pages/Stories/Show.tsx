import { Head, Link } from '@inertiajs/react';

import StoryCover from '../../components/StoryCover';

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
        <main id="noi-dung" className="mx-auto grid w-full max-w-3xl gap-6 px-4 py-8 sm:px-6 text-site-text">
            <Head title={`${story.title} · Vị Cam Quýt`} />
            <Link href="/truyen" className="inline-flex min-h-11 w-fit items-center text-site-link underline">
                Danh mục truyện
            </Link>
            <header className="grid items-start gap-5 rounded-2xl border border-site-line bg-site-surface p-4 sm:grid-cols-[9rem_1fr] sm:p-6">
                <div className="mx-auto w-32 overflow-hidden rounded-lg border border-site-line sm:w-full">
                    <StoryCover slug={story.slug} title={story.title} />
                </div>
                <div className="grid gap-3">
                    <h1 className="text-3xl font-bold tracking-tight [overflow-wrap:anywhere]">{story.title}</h1>
                    <p className="text-site-muted">
                        {story.author.name} · {story.completed ? 'Hoàn thành' : 'Đang ra'}
                    </p>
                    {story.genres.length > 0 && (
                        <ul className="flex flex-wrap gap-2">
                            {story.genres.map((genre) => (
                                <li key={genre.id}>
                                    <Link
                                        href={`/truyen?genre=${genre.id}`}
                                        className="inline-flex min-h-11 items-center rounded-lg bg-site-soft px-3 text-sm text-site-link"
                                    >
                                        {genre.name}
                                    </Link>
                                </li>
                            ))}
                        </ul>
                    )}
                    <p className="whitespace-pre-line [overflow-wrap:anywhere]">{story.description}</p>
                </div>
            </header>
            {chapters[0] && (
                <Link
                    href={`/truyen/${story.slug}/chuong/${chapters[0].slug}`}
                    className="inline-flex min-h-11 w-fit items-center rounded-lg bg-site-action px-4 font-medium text-site-on-action"
                >
                    Đọc từ đầu
                </Link>
            )}
            <section aria-labelledby="chapters">
                <h2 id="chapters" className="mb-3 text-2xl font-bold tracking-tight">
                    Danh sách chương
                </h2>
                {chapters.length ? (
                    <ol className="divide-y divide-site-line rounded-xl border border-site-line">
                        {chapters.map((chapter) => (
                            <li key={chapter.id}>
                                <Link
                                    href={`/truyen/${story.slug}/chuong/${chapter.slug}`}
                                    className="flex min-h-11 items-center px-4 py-2 hover:bg-site-soft"
                                >
                                    Chương {chapter.position} · {chapter.title}
                                </Link>
                            </li>
                        ))}
                    </ol>
                ) : (
                    <p className="text-site-muted">Truyện chưa có chương công khai.</p>
                )}
            </section>
        </main>
    );
}
