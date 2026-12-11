import { Form, Head, Link, usePage } from '@inertiajs/react';
import { useEffect, useRef, useState } from 'react';

import type { SitePageProps } from '../components/SiteHeader';
import StoryCover from '../components/StoryCover';

type Story = { id: number; title: string; slug: string; completed: boolean };
type CatalogStory = Story & { author_name: string; chapter_count: number };
type Genre = { id: number; name: string };

interface Props {
    latest: {
        data: CatalogStory[];
        current_page: number;
        last_page: number;
        prev_page_url: string | null;
        next_page_url: string | null;
    };
    featured: Story[];
    serials: Story[];
    completed: Story[];
    genres: Genre[];
}

const routes = {
    catalog: '/truyen',
    serials: '/truyen?completed=false',
    completed: '/truyen?completed=true',
};

const pill =
    'inline-flex min-h-11 items-center justify-center rounded-full px-4 text-sm font-bold transition-colors focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-site-link';
const action = `${pill} bg-site-action text-site-on-action hover:bg-site-action-hover`;
const panel = 'rounded-3xl border border-site-line bg-site-surface text-site-text shadow-site-card';

function GenreLinks({ genres }: { genres: Genre[] }) {
    return (
        <ul className="grid grid-cols-2 gap-x-3 gap-y-1">
            {genres.map((genre) => (
                <li key={genre.id} className="min-w-0 border-b border-site-line">
                    <Link
                        href={`/truyen?genre=${genre.id}`}
                        className="flex min-h-11 items-center gap-2 py-2 text-sm font-semibold text-site-text [overflow-wrap:anywhere] hover:text-site-link"
                    >
                        <span aria-hidden="true" className="text-site-link">
                            ›
                        </span>
                        {genre.name}
                    </Link>
                </li>
            ))}
        </ul>
    );
}

function SectionTitle({ id, title }: { id: string; title: string }) {
    return (
        <h2 id={id} className="relative py-2 pl-4 text-xl leading-tight font-bold tracking-tight sm:text-[1.65rem]">
            <span aria-hidden="true" className="absolute inset-y-3 left-0 w-1 rounded-full bg-site-action" />
            {title}
        </h2>
    );
}

function Tile({ story, details }: { story: Story; details?: CatalogStory }) {
    return (
        <Link
            href={`/truyen/${story.slug}`}
            className={`group flex h-full flex-col overflow-hidden rounded-[1.05rem] border border-site-line bg-site-surface text-site-text shadow-site-card transition-colors hover:border-site-link focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-site-link`}
        >
            <div className="relative overflow-hidden border-b border-site-line">
                <StoryCover slug={story.slug} title={story.title} />
                <span className="absolute top-2 left-2 rounded-full bg-site-surface px-2 py-1 text-[10px] font-extrabold text-site-text sm:text-xs">
                    {story.completed ? 'Hoàn thành' : 'Đang ra'}
                </span>
            </div>
            <div className="flex flex-1 flex-col items-center px-2.5 pt-3 pb-3.5 text-center">
                <h3 className="line-clamp-2 text-[0.92rem] leading-snug font-bold [overflow-wrap:anywhere] group-hover:text-site-link">
                    {story.title}
                </h3>
                {details && (
                    <>
                        <p className="mt-1 max-w-full truncate text-xs text-site-muted">{details.author_name}</p>
                        <p className="mt-1 mb-3 text-xs font-semibold text-site-muted">
                            {details.chapter_count} chương
                        </p>
                        <span className="mt-auto inline-flex min-h-8 items-center rounded-full bg-site-soft px-3 text-xs font-bold text-site-link">
                            Xem truyện{' '}
                            <span aria-hidden="true" className="ml-1">
                                ↗
                            </span>
                        </span>
                    </>
                )}
            </div>
        </Link>
    );
}

function Shelf({ id, title, href, stories }: { id: string; title: string; href?: string; stories: Story[] }) {
    const track = useRef<HTMLUListElement>(null);
    const [arrows, setArrows] = useState({ previous: false, next: false });

    useEffect(() => {
        const element = track.current;
        if (!element) return;
        const measure = () => {
            const previous = element.scrollLeft > 2;
            const next = element.scrollLeft + element.clientWidth < element.scrollWidth - 2;
            setArrows((current) =>
                current.previous === previous && current.next === next ? current : { previous, next },
            );
        };
        measure();
        const observer = new ResizeObserver(measure);
        observer.observe(element);
        element.addEventListener('scroll', measure, { passive: true });
        return () => {
            observer.disconnect();
            element.removeEventListener('scroll', measure);
        };
    }, [stories.length]);

    function scroll(direction: -1 | 1) {
        const element = track.current;
        if (!element) return;
        element.scrollBy({ left: direction * element.clientWidth * 0.85 });
    }

    return (
        <section aria-labelledby={id} className="site-scroll-enter grid min-w-0 grid-cols-1 gap-3">
            <div className="flex flex-wrap items-center justify-between gap-x-2 gap-y-1">
                <SectionTitle id={id} title={title} />
                <div className="flex items-center gap-1.5 sm:gap-2">
                    {href && (
                        <Link href={href} className={`${pill} bg-site-surface px-3 text-site-text hover:bg-site-soft`}>
                            Xem tất cả
                        </Link>
                    )}
                    {(arrows.previous || arrows.next) && (
                        <div className="flex gap-1" aria-label={`Cuộn kệ ${title}`}>
                            <button
                                type="button"
                                aria-label="Truyện trước"
                                aria-controls={`${id}-track`}
                                disabled={!arrows.previous}
                                onClick={() => scroll(-1)}
                                className={`${pill} w-11 bg-site-surface px-0 text-xl text-site-text hover:bg-site-soft disabled:opacity-40`}
                            >
                                <span aria-hidden="true">‹</span>
                            </button>
                            <button
                                type="button"
                                aria-label="Truyện tiếp theo"
                                aria-controls={`${id}-track`}
                                disabled={!arrows.next}
                                onClick={() => scroll(1)}
                                className={`${pill} w-11 bg-site-surface px-0 text-xl text-site-text hover:bg-site-soft disabled:opacity-40`}
                            >
                                <span aria-hidden="true">›</span>
                            </button>
                        </div>
                    )}
                </div>
            </div>
            {stories.length ? (
                <ul
                    id={`${id}-track`}
                    ref={track}
                    className="grid auto-cols-[min(42%,176px)] grid-flow-col snap-x snap-mandatory gap-3.5 overflow-x-auto px-0.5 pt-1 pb-3 [scrollbar-width:thin] sm:auto-cols-[min(27%,176px)] lg:auto-cols-[calc((100%-4.375rem)/6)] motion-safe:scroll-smooth"
                >
                    {stories.map((story) => (
                        <li key={story.id} className="min-w-0 snap-start">
                            <Tile story={story} />
                        </li>
                    ))}
                </ul>
            ) : (
                <p className="text-sm text-site-muted">Chưa có truyện trong mục này.</p>
            )}
        </section>
    );
}

function CatalogPagination({ latest }: { latest: Props['latest'] }) {
    if (latest.last_page <= 1) return null;
    const pages = [
        ...new Set([1, latest.current_page - 1, latest.current_page, latest.current_page + 1, latest.last_page]),
    ].filter((page) => page > 0 && page <= latest.last_page);
    return (
        <nav aria-label="Phân trang truyện" className="grid justify-items-center gap-2">
            <div className="flex flex-wrap justify-center gap-1.5">
                {latest.prev_page_url && (
                    <Link
                        aria-label="Trang trước"
                        href={`${latest.prev_page_url}#danh-sach`}
                        className={`${pill} bg-site-surface px-3 text-site-text`}
                    >
                        ‹
                    </Link>
                )}
                {pages.map((page) => (
                    <Link
                        key={page}
                        href={`/?page=${page}#danh-sach`}
                        aria-current={page === latest.current_page ? 'page' : undefined}
                        className={`${pill} min-w-11 px-2 ${page === latest.current_page ? 'bg-site-action text-site-on-action' : 'bg-site-surface text-site-text'}`}
                    >
                        {page}
                    </Link>
                ))}
                {latest.next_page_url && (
                    <Link
                        aria-label="Trang sau"
                        href={`${latest.next_page_url}#danh-sach`}
                        className={`${pill} bg-site-surface px-3 text-site-text`}
                    >
                        ›
                    </Link>
                )}
            </div>
            <p className="text-sm text-site-muted">
                Trang {latest.current_page} / {latest.last_page}
            </p>
        </nav>
    );
}

export default function Welcome({ latest, serials, completed, genres, featured }: Props) {
    const { signedIn } = usePage<SitePageProps>().props;
    return (
        <div className="w-full">
            <Head title="Vị Cam Quýt · Truyện chữ tiếng Việt" />
            <div className="mx-auto max-w-6xl px-4 sm:px-6">
                <main id="noi-dung" className="grid min-w-0 grid-cols-1 gap-7 pt-6 pb-9 sm:gap-8 sm:pt-7">
                    <h1 className="sr-only">Vị Cam Quýt</h1>
                    <Form
                        action="/truyen"
                        method="get"
                        role="search"
                        className="mx-auto flex w-full max-w-2xl gap-2 rounded-full border border-site-line bg-site-surface p-1.5 text-site-text shadow-site-card"
                    >
                        {({ processing }) => (
                            <>
                                <label htmlFor="tim-truyen" className="sr-only">
                                    Tên truyện hoặc tác giả
                                </label>
                                <input
                                    id="tim-truyen"
                                    name="q"
                                    type="search"
                                    maxLength={100}
                                    placeholder="Tìm truyện…"
                                    className="min-h-11 min-w-0 flex-1 rounded-full px-3 text-base placeholder:text-site-muted focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-site-link sm:px-5"
                                />
                                <button
                                    type="submit"
                                    disabled={processing}
                                    className={`${action} shrink-0 disabled:opacity-60`}
                                >
                                    {processing ? 'Đang tìm…' : 'Tìm truyện'}
                                </button>
                            </>
                        )}
                    </Form>
                    {!!featured.length && <Shelf id="noi-bat" title="Truyện nổi bật" stories={featured} />}
                    <Shelf id="dang-ra" title="Truyện đang ra" href={routes.serials} stories={serials} />
                    <Shelf id="hoan-thanh" title="Truyện hoàn thành" href={routes.completed} stories={completed} />
                    <section
                        id="danh-sach"
                        aria-labelledby="danh-sach-title"
                        className="grid min-w-0 grid-cols-1 scroll-mt-5 gap-4"
                    >
                        <div className="flex flex-wrap items-center justify-between gap-2">
                            <SectionTitle id="danh-sach-title" title="Danh sách truyện" />
                            <Link
                                href={routes.catalog}
                                className={`${pill} bg-site-surface text-site-text hover:bg-site-soft`}
                            >
                                Mở danh mục
                            </Link>
                        </div>
                        {latest.data.length ? (
                            <ul className="grid grid-cols-2 gap-x-3.5 gap-y-5 sm:grid-cols-3 md:grid-cols-4 lg:grid-cols-6">
                                {latest.data.map((story) => (
                                    <li key={story.id} className="site-scroll-enter min-w-0">
                                        <Tile story={story} details={story} />
                                    </li>
                                ))}
                            </ul>
                        ) : (
                            <p className="text-sm text-site-muted">Chưa có truyện công khai.</p>
                        )}
                        <CatalogPagination latest={latest} />
                    </section>
                </main>
                <footer className="grid gap-4 pb-7">
                    <div className="grid gap-4 md:grid-cols-[1fr_1.3fr]">
                        <section
                            aria-labelledby="ve-vi-cam-quyt"
                            className={`${panel} site-scroll-enter grid content-start gap-3 p-5 sm:p-6`}
                        >
                            <h2 id="ve-vi-cam-quyt" className="text-2xl font-bold tracking-tight">
                                Vị Cam Quýt
                            </h2>
                            <p className="max-w-md text-sm leading-relaxed text-site-muted">
                                Đọc truyện chữ tiếng Việt, khám phá tác giả và tìm những chương mới cập nhật.
                            </p>
                            <Link href={signedIn ? '/tai-khoan' : '/dang-ky'} className={`${action} w-fit`}>
                                {signedIn ? 'Tài khoản' : 'Tạo tài khoản'}
                            </Link>
                        </section>
                        <section
                            aria-labelledby="the-loai"
                            className={`${panel} site-scroll-enter grid content-start gap-3 p-5 sm:p-6`}
                        >
                            <h2 id="the-loai" className="text-2xl font-bold tracking-tight">
                                Thể loại
                            </h2>
                            {genres.length ? (
                                <GenreLinks genres={genres} />
                            ) : (
                                <p className="text-sm text-site-muted">Chưa có thể loại.</p>
                            )}
                        </section>
                    </div>
                    <nav
                        aria-label="Điều hướng cuối trang"
                        className={`${panel} flex flex-wrap justify-center gap-x-6 px-4 py-2 text-sm font-bold`}
                    >
                        <Link href="/" className="inline-flex min-h-11 items-center">
                            Trang chủ
                        </Link>
                        <Link href={routes.catalog} className="inline-flex min-h-11 items-center">
                            Danh sách truyện
                        </Link>
                        <Link href={routes.completed} className="inline-flex min-h-11 items-center">
                            Truyện hoàn thành
                        </Link>
                    </nav>
                </footer>
            </div>
        </div>
    );
}
