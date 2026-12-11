import { Form, Head, Link, usePage } from '@inertiajs/react';

import ContentReportForm from '../../components/ContentReportForm';
import type { SitePageProps } from '../../components/SiteHeader';
import StoryRating from '../../components/StoryRating';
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
    related: { id: number; title: string; slug: string }[];
    followed: boolean;
    ratingCount: number;
    ratingAverage: number | null;
    myRating: number | null;
    resumeChapter: string | null;
    chapters: { id: number; slug: string; title: string; position: number }[];
}

export default function Show({
    story,
    chapters,
    followed,
    resumeChapter,
    ratingCount,
    ratingAverage,
    myRating,
    related,
}: Props) {
    const { signedIn } = usePage<SitePageProps>().props;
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
            <div className="flex flex-wrap items-center gap-3">
                {(resumeChapter || chapters[0]) && (
                    <Link
                        href={`/truyen/${story.slug}/chuong/${resumeChapter ?? chapters[0].slug}`}
                        className="inline-flex min-h-11 items-center rounded-lg bg-site-action px-4 font-medium text-site-on-action hover:bg-site-action-hover"
                    >
                        {resumeChapter ? 'Đọc tiếp' : 'Đọc từ đầu'}
                    </Link>
                )}
                {signedIn && (
                    <Form
                        action={`/truyen/${story.slug}/theo-doi`}
                        method={followed ? 'delete' : 'post'}
                        options={{ preserveScroll: true }}
                    >
                        {({ processing }) => (
                            <button
                                disabled={processing}
                                className="min-h-11 rounded-lg border border-site-line bg-site-surface px-4 font-medium text-site-link hover:bg-site-soft disabled:opacity-60"
                            >
                                {processing ? 'Đang cập nhật…' : followed ? 'Bỏ theo dõi' : 'Theo dõi truyện'}
                            </button>
                        )}
                    </Form>
                )}
            </div>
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
            {!!related.length && (
                <section aria-labelledby="related-title" className="grid gap-3">
                    <h2 id="related-title" className="text-2xl font-bold">
                        Truyện liên quan
                    </h2>
                    <ul className="grid grid-cols-2 gap-3 sm:grid-cols-3">
                        {related.map((item) => (
                            <li key={item.id}>
                                <Link
                                    href={`/truyen/${item.slug}`}
                                    className="flex min-h-11 items-center rounded-xl border border-site-line bg-site-surface p-3 font-semibold hover:bg-site-soft"
                                >
                                    {item.title}
                                </Link>
                            </li>
                        ))}
                    </ul>
                </section>
            )}
            <StoryRating slug={story.slug} count={ratingCount} average={ratingAverage} own={myRating} />
            <ContentReportForm story={story.slug} />
        </main>
    );
}
