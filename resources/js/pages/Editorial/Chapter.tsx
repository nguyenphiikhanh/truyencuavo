import { Head, Link } from '@inertiajs/react';
import { ChapterForm, scheduledDate } from '../../components/editorial/forms';

interface Props {
    publicationNow: string;
    story: { id: number; title: string };
    chapter: { id: number; title: string; position: number; slug: string; published_at: string | null };
    body: string;
}

export default function Chapter({ story, chapter, body, publicationNow }: Props) {
    return (
        <main className="mx-auto grid max-w-3xl gap-6 px-5 py-8 text-stone-900">
            <Head title={`Biên tập ${chapter.title} · Vị Cam Quýt`} />
            <Link
                href={`/admin/truyen/${story.id}`}
                className="inline-flex min-h-11 w-fit items-center text-orange-800 underline"
            >
                {story.title}
            </Link>
            <h1 className="font-serif text-4xl">Biên tập chương {chapter.position}</h1>
            <ChapterForm
                storyId={story.id}
                chapterId={chapter.id}
                position={chapter.position}
                initial={{
                    ...chapter,
                    body,
                    published: chapter.published_at !== null,
                    publish_at: scheduledDate(chapter.published_at, publicationNow),
                }}
            />
            <details className="rounded-xl border border-stone-200 px-4">
                <summary className="cursor-pointer py-3">Xem trước nội dung đã lưu</summary>
                <p className="pb-4 whitespace-pre-wrap [overflow-wrap:anywhere]">{body}</p>
            </details>
        </main>
    );
}
