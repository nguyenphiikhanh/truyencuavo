import { Head, Link } from '@inertiajs/react';
import { ChapterForm, publicationStatus, scheduledDate, StoryForm } from '../../components/editorial/forms';

type Option = { id: number; name: string };
interface Props {
    publicationNow: string;
    story: {
        id: number;
        title: string;
        slug: string;
        author_id: number;
        description: string;
        completed: boolean;
        published_at: string | null;
    };
    authors: Option[];
    genres: Option[];
    selected: Option[];
    chapters: { id: number; title: string; position: number; published_at: string | null }[];
}

export default function Story({ story, authors, genres, selected, chapters, publicationNow }: Props) {
    return (
        <main className="mx-auto grid max-w-3xl gap-8 px-5 py-8 text-stone-900">
            <Head title={`Biên tập ${story.title} · Vị Cam Quýt`} />
            <Link href="/admin" className="inline-flex min-h-11 w-fit items-center text-orange-800 underline">
                Quản trị truyện
            </Link>
            <h1 className="font-serif text-4xl">{story.title}</h1>
            <StoryForm
                id={story.id}
                authors={authors}
                genres={genres}
                initial={{
                    ...story,
                    published: story.published_at !== null,
                    publish_at: scheduledDate(story.published_at, publicationNow),
                    genre_ids: selected.map((item) => item.id),
                }}
            />
            <section>
                <h2 className="mb-3 font-serif text-3xl">Chương</h2>
                {chapters.length ? (
                    <ol className="divide-y divide-stone-200">
                        {chapters.map((chapter) => (
                            <li key={chapter.id}>
                                <Link
                                    href={`/admin/chuong/${chapter.id}`}
                                    className="flex min-h-11 flex-wrap items-center justify-between gap-2 py-2 text-orange-800"
                                >
                                    <span>
                                        {chapter.position}. {chapter.title}
                                    </span>
                                    <span className="text-sm text-stone-600">
                                        {publicationStatus(chapter.published_at, publicationNow)}
                                    </span>
                                </Link>
                            </li>
                        ))}
                    </ol>
                ) : (
                    <p>Chưa có chương.</p>
                )}
            </section>
            <section className="grid gap-4">
                <h2 className="font-serif text-3xl">Thêm chương</h2>
                <ChapterForm storyId={story.id} position={(chapters.at(-1)?.position ?? 0) + 1} />
            </section>
        </main>
    );
}
