import { Head, Link } from '@inertiajs/react';
import { useEffect, useState } from 'react';

interface Props {
    story: { slug: string; title: string };
    chapter: { title: string; position: number };
    body: string;
    previous: string | null;
    next: string | null;
}

const themes = {
    light: 'bg-white text-stone-900',
    sepia: 'bg-amber-50 text-amber-950',
    dark: 'bg-stone-950 text-stone-100',
};
const defaultSettings = { theme: 'light', font: 18, spacing: 1.8 } as const;
type Settings = { theme: keyof typeof themes; font: number; spacing: number };
const storageKey = 'vi-cam-quyt-reader';

export default function Read({ story, chapter, body, previous, next }: Props) {
    const [settings, setSettings] = useState<Settings>(defaultSettings);
    const [ready, setReady] = useState(false);

    useEffect(() => {
        try {
            const stored = JSON.parse(localStorage.getItem(storageKey) ?? 'null') as Partial<Settings> | null;
            if (stored) {
                setSettings({
                    theme: stored.theme === 'dark' || stored.theme === 'sepia' ? stored.theme : 'light',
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
        <div className={`min-h-dvh ${themes[settings.theme]}`}>
            <Head title={`Chương ${chapter.position} – ${story.title} · Vị Cam Quýt`} />
            <main className="mx-auto grid max-w-[74ch] gap-6 px-5 py-8">
                <Link href={`/truyen/${story.slug}`} className="inline-flex min-h-11 w-fit items-center underline">
                    {story.title} · Mục lục
                </Link>
                <header>
                    <p>Chương {chapter.position}</p>
                    <h1 className="font-serif text-4xl [overflow-wrap:anywhere]">{chapter.title}</h1>
                </header>
                <details className="rounded-lg border border-current px-3">
                    <summary className="cursor-pointer py-3">Cài đặt đọc</summary>
                    <div className="grid gap-4 pb-3 sm:grid-cols-3">
                        <label className="grid gap-1">
                            Nền
                            <select
                                className="min-h-11 rounded border px-2 text-stone-900 bg-white"
                                value={settings.theme}
                                onChange={(event) => changeSettings({ theme: event.target.value as Settings['theme'] })}
                            >
                                <option value="light">Sáng</option>
                                <option value="sepia">Sepia</option>
                                <option value="dark">Tối</option>
                            </select>
                        </label>
                        <label className="grid gap-1">
                            Cỡ chữ
                            <select
                                className="min-h-11 rounded border px-2 text-stone-900 bg-white"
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
                                className="min-h-11 rounded border px-2 text-stone-900 bg-white"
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
                    className="whitespace-pre-wrap [overflow-wrap:anywhere]"
                    style={{ fontSize: settings.font, lineHeight: settings.spacing }}
                >
                    {body}
                </article>
                <nav aria-label="Điều hướng chương" className="flex flex-wrap justify-between gap-4">
                    {previous && (
                        <Link
                            href={`/truyen/${story.slug}/chuong/${previous}`}
                            className="inline-flex min-h-11 items-center rounded-lg border px-4"
                        >
                            Chương trước
                        </Link>
                    )}
                    {next && (
                        <Link
                            href={`/truyen/${story.slug}/chuong/${next}`}
                            className="ml-auto inline-flex min-h-11 items-center rounded-lg border px-4"
                        >
                            Chương sau
                        </Link>
                    )}
                </nav>
            </main>
        </div>
    );
}
