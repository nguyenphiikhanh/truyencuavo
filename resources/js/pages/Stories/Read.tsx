import { Head, Link, usePage } from '@inertiajs/react';
import { useEffect, useRef, useState } from 'react';

import ChapterDiscussion, { type ChapterComments } from '../../components/ChapterDiscussion';
import ReadingProgress from '../../components/ReadingProgress';
import ContentReportForm from '../../components/ContentReportForm';
import type { SitePageProps } from '../../components/SiteHeader';

interface Props {
    story: { slug: string; title: string };
    chapter: { slug: string; title: string; position: number };
    body: string;
    comments: ChapterComments;
    previous: string | null;
    next: string | null;
}

const themes = {
    site: 'border-site-line bg-site-surface text-site-text',
    light: 'border-stone-200 bg-white text-stone-900',
    sepia: 'border-amber-200 bg-amber-50 text-amber-950',
    dark: 'border-stone-700 bg-stone-950 text-stone-100',
};
const defaultSettings = { theme: 'site', font: 18, spacing: 1.8 } as const;
type Settings = { theme: keyof typeof themes; font: number; spacing: number };
const storageKey = 'vi-cam-quyt-reader';

export default function Read({ story, chapter, body, previous, next, comments }: Props) {
    const article = useRef<HTMLElement>(null);
    const { signedIn } = usePage<SitePageProps>().props;
    const progressEndpoint = `/truyen/${story.slug}/chuong/${chapter.slug}/tien-do`;
    const [settings, setSettings] = useState<Settings>(defaultSettings);
    const [ready, setReady] = useState(false);

    useEffect(() => {
        try {
            const stored = JSON.parse(localStorage.getItem(storageKey) ?? 'null') as Partial<Settings> | null;
            if (stored) {
                setSettings({
                    theme:
                        stored.theme === 'dark' || stored.theme === 'sepia' || stored.theme === 'light'
                            ? stored.theme
                            : 'site',
                    font: [16, 18, 20, 22, 24].includes(stored.font ?? 0) ? stored.font! : 18,
                    spacing: [1.5, 1.8, 2.1].includes(stored.spacing ?? 0) ? stored.spacing! : 1.8,
                });
            }
        } catch {
            // Reading remains available if browser storage is disabled.
        }
        setReady(true);
    }, []);

    function changeSettings(update: Partial<Settings>) {
        const preferences = { ...settings, ...update };
        setSettings(preferences);
        if (ready) {
            try {
                localStorage.setItem(storageKey, JSON.stringify(preferences));
            } catch {
                // The current page still uses the selected settings.
            }
        }
    }

    return (
        <main id="noi-dung" className="mx-auto grid w-full max-w-[74ch] gap-6 px-4 py-8 sm:px-6">
            <Head title={`Chương ${chapter.position} – ${story.title} · Vị Cam Quýt`} />
            <Link href={`/truyen/${story.slug}`} className="inline-flex min-h-11 w-fit items-center underline">
                {story.title} · Mục lục
            </Link>
            <header>
                <p>Chương {chapter.position}</p>
                <h1 className="text-3xl font-bold tracking-tight [overflow-wrap:anywhere]">{chapter.title}</h1>
            </header>
            <details className="rounded-xl border border-site-line bg-site-surface px-3">
                <summary className="cursor-pointer py-3">Cài đặt đọc</summary>
                <div className="grid gap-4 pb-3 sm:grid-cols-3">
                    <label className="grid gap-1">
                        Nền
                        <select
                            className="min-h-11 rounded border border-site-line bg-site-surface px-2 text-site-text"
                            value={settings.theme}
                            onChange={(event) => changeSettings({ theme: event.target.value as Settings['theme'] })}
                        >
                            <option value="site">Theo giao diện</option>
                            <option value="light">Sáng</option>
                            <option value="sepia">Sepia</option>
                            <option value="dark">Tối</option>
                        </select>
                    </label>
                    <label className="grid gap-1">
                        Cỡ chữ
                        <select
                            className="min-h-11 rounded border border-site-line bg-site-surface px-2 text-site-text"
                            value={settings.font}
                            onChange={(event) => changeSettings({ font: Number(event.target.value) })}
                        >
                            {[16, 18, 20, 22, 24].map((font) => (
                                <option key={font} value={font}>
                                    {font} px
                                </option>
                            ))}
                        </select>
                    </label>
                    <label className="grid gap-1">
                        Giãn dòng
                        <select
                            className="min-h-11 rounded border border-site-line bg-site-surface px-2 text-site-text"
                            value={settings.spacing}
                            onChange={(event) => changeSettings({ spacing: Number(event.target.value) })}
                        >
                            <option value={1.5}>Vừa</option>
                            <option value={1.8}>Thoáng</option>
                            <option value={2.1}>Rộng</option>
                        </select>
                    </label>
                </div>
            </details>
            <article
                ref={article}
                className={`rounded-2xl border p-4 whitespace-pre-wrap [overflow-wrap:anywhere] sm:p-6 ${themes[settings.theme]}`}
                style={{ fontSize: settings.font, lineHeight: settings.spacing }}
            >
                {body}
            </article>
            {signedIn && <ReadingProgress key={progressEndpoint} endpoint={progressEndpoint} />}
            <nav aria-label="Điều hướng chương" className="flex flex-wrap justify-between gap-4">
                {previous && (
                    <Link
                        href={`/truyen/${story.slug}/chuong/${previous}`}
                        className="inline-flex min-h-11 items-center rounded-lg border border-site-line bg-site-surface px-4 hover:bg-site-soft"
                    >
                        Chương trước
                    </Link>
                )}
                {next && (
                    <Link
                        href={`/truyen/${story.slug}/chuong/${next}`}
                        className="ml-auto inline-flex min-h-11 items-center rounded-lg border border-site-line bg-site-surface px-4 hover:bg-site-soft"
                    >
                        Chương sau
                    </Link>
                )}
            </nav>
            <ChapterDiscussion
                key={progressEndpoint}
                endpoint={`/truyen/${story.slug}/chuong/${chapter.slug}/binh-luan`}
                article={article}
                comments={comments}
            />
            <ContentReportForm story={story.slug} chapter={chapter.slug} />
        </main>
    );
}
