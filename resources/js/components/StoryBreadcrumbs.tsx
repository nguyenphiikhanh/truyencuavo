import { Link } from '@inertiajs/react';

export default function StoryBreadcrumbs({
    story,
    chapter,
}: {
    story: { title: string; slug: string };
    chapter?: string;
}) {
    return (
        <nav aria-label="Đường dẫn" className="text-sm text-site-muted">
            <ol className="flex flex-wrap items-center gap-x-2">
                <li>
                    <Link href="/" className="inline-flex min-h-11 items-center text-site-link hover:underline">
                        Trang chủ
                    </Link>
                </li>
                <li aria-hidden="true">/</li>
                <li>
                    <Link href="/truyen" className="inline-flex min-h-11 items-center text-site-link hover:underline">
                        Danh mục truyện
                    </Link>
                </li>
                <li aria-hidden="true">/</li>
                {chapter ? (
                    <>
                        <li>
                            <Link
                                href={`/truyen/${story.slug}`}
                                className="inline-flex min-h-11 items-center text-site-link hover:underline"
                            >
                                {story.title}
                            </Link>
                        </li>
                        <li aria-hidden="true">/</li>
                        <li aria-current="page">{chapter}</li>
                    </>
                ) : (
                    <li aria-current="page">{story.title}</li>
                )}
            </ol>
        </nav>
    );
}
