import { Link } from '@inertiajs/react';

import LibraryList, { type LibraryPage } from '../../components/LibraryList';

export default function Follows({ stories }: { stories: LibraryPage }) {
    return (
        <LibraryList title="Tủ truyện" current="follows" stories={stories} empty="Bạn chưa theo dõi truyện nào.">
            {stories.data.map((story) => (
                <li key={story.slug}>
                    <Link
                        href={`/truyen/${story.slug}`}
                        className="flex min-h-11 items-center px-4 py-3 font-semibold hover:bg-site-soft"
                    >
                        {story.title}
                    </Link>
                </li>
            ))}
        </LibraryList>
    );
}
