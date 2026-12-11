import { Link } from '@inertiajs/react';

import LibraryList, { type LibraryPage, type LibraryStory } from '../../components/LibraryList';

type ReadStory = LibraryStory & { chapter_slug: string | null; chapter_title: string | null };

export default function History({ stories }: { stories: LibraryPage<ReadStory> }) {
    return (
        <LibraryList
            title="Lịch sử đọc"
            current="history"
            stories={stories}
            empty="Bạn chưa có chương nào trong lịch sử đọc."
        >
            {stories.data.map((story) => (
                <li key={story.slug}>
                    <Link
                        href={`/truyen/${story.slug}${story.chapter_slug ? `/chuong/${story.chapter_slug}` : ''}`}
                        className="grid min-h-11 gap-1 px-4 py-3 hover:bg-site-soft"
                    >
                        <span className="font-semibold">{story.title}</span>
                        <span className="text-sm text-site-muted">
                            {story.chapter_title ? `Đọc tiếp · ${story.chapter_title}` : 'Chọn chương còn công khai'}
                        </span>
                    </Link>
                </li>
            ))}
        </LibraryList>
    );
}
