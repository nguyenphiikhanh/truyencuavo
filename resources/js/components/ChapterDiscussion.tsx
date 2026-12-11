import { Form, Link, router, useForm, usePage } from '@inertiajs/react';
import { useEffect, useMemo, useRef, useState, type RefObject } from 'react';

import type { SitePageProps } from './SiteHeader';

export type ChapterComments = {
    data: { id: number; author: string | null; body: string; quote: string | null }[];
    prev_page_url: string | null;
    next_page_url: string | null;
};

function previewQuote(text: string) {
    const characters =
        typeof Intl.Segmenter === 'function'
            ? Array.from(new Intl.Segmenter('vi', { granularity: 'grapheme' }).segment(text), ({ segment }) => segment)
            : Array.from(text);
    return characters.length <= 200
        ? text
        : `${characters.slice(0, 97).join('')} .... ${characters.slice(-97).join('')}`;
}

const button =
    'min-h-11 rounded-lg border border-site-line bg-site-surface px-3 text-sm font-semibold text-site-link hover:bg-site-soft disabled:opacity-60';

export default function ChapterDiscussion({
    article,
    endpoint,
    comments,
}: {
    article: RefObject<HTMLElement | null>;
    endpoint: string;
    comments: ChapterComments;
}) {
    const {
        props: { signedIn },
        flash,
    } = usePage<SitePageProps>();
    const form = useForm({ body: '', quote: '' });
    const setData = form.setData;
    const excerpt = useMemo(() => previewQuote(form.data.quote), [form.data.quote]);
    const composer = useRef<HTMLTextAreaElement>(null);
    const [selection, setSelection] = useState<{ quote: string; top: number; left: number } | null>(null);

    useEffect(() => {
        function readSelection() {
            const selected = window.getSelection();
            if (!article.current || !selected?.rangeCount || selected.isCollapsed) {
                setSelection(null);
                return;
            }
            const range = selected.getRangeAt(0);
            const quote = selected.toString().trim();
            if (!quote || !article.current.contains(range.commonAncestorContainer)) {
                setSelection(null);
                return;
            }
            const end = range.getBoundingClientRect();
            if (end.bottom < 0 || end.top > window.innerHeight) {
                setSelection(null);
                return;
            }
            setSelection({
                quote,
                top: Math.min(Math.max(end.bottom + 8, 8), window.innerHeight - 52),
                left: Math.min(Math.max(end.left, 8), window.innerWidth - 184),
            });
        }
        document.addEventListener('selectionchange', readSelection);
        window.addEventListener('scroll', readSelection, { passive: true });
        return () => {
            document.removeEventListener('selectionchange', readSelection);
            window.removeEventListener('scroll', readSelection);
        };
    }, [article]);

    useEffect(() => {
        if (!signedIn) return;
        try {
            const draft = sessionStorage.getItem(endpoint);
            if (draft) {
                setData('quote', draft);
                sessionStorage.removeItem(endpoint);
            }
        } catch {
            // Comments still work when storage is unavailable.
        }
    }, [endpoint, setData, signedIn]);

    function quoteSelection() {
        if (!selection) return;

        if (signedIn) {
            form.setData('quote', selection.quote);
            composer.current?.scrollIntoView({ block: 'center' });
            composer.current?.focus({ preventScroll: true });
        } else {
            try {
                sessionStorage.setItem(endpoint, selection.quote);
            } catch {
                // The reader can select the passage again after signing in.
            }
            router.visit(endpoint);
        }
        window.getSelection()?.removeAllRanges();
        setSelection(null);
    }

    return (
        <section id="binh-luan" aria-labelledby="binh-luan-heading" className="grid gap-4 scroll-mt-4">
            {selection && (
                <button
                    type="button"
                    style={
                        {
                            '--selection-top': `${selection.top}px`,
                            '--selection-left': `${selection.left}px`,
                        } as React.CSSProperties
                    }
                    className="fixed bottom-[max(1rem,env(safe-area-inset-bottom))] left-1/2 z-40 min-h-11 -translate-x-1/2 rounded-full bg-site-action px-4 text-sm font-semibold whitespace-nowrap text-site-on-action shadow-lg md:top-[var(--selection-top)] md:bottom-auto md:left-[var(--selection-left)] md:translate-x-0"
                    onPointerDown={(event) => event.preventDefault()}
                    onClick={quoteSelection}
                >
                    Bình luận đoạn này
                </button>
            )}
            <h2 id="binh-luan-heading" className="text-xl font-bold">
                Bình luận
            </h2>
            {typeof flash.commentStatus === 'string' && (
                <p role="status" className="text-sm text-site-link">
                    {flash.commentStatus}
                </p>
            )}
            {signedIn ? (
                <form
                    className="grid gap-2"
                    onSubmit={(event) => {
                        event.preventDefault();
                        form.post(endpoint, { preserveScroll: true, onSuccess: () => form.reset() });
                    }}
                >
                    {form.data.quote && (
                        <div className="grid gap-1">
                            <blockquote className="border-l-2 border-site-line bg-site-soft px-3 py-2 text-sm whitespace-pre-wrap [overflow-wrap:anywhere]">
                                {excerpt}
                            </blockquote>
                            <button
                                type="button"
                                className="min-h-11 w-fit text-sm font-semibold text-site-link underline"
                                onClick={() => form.setData('quote', '')}
                            >
                                Bỏ trích dẫn
                            </button>
                        </div>
                    )}
                    {form.errors.quote && (
                        <p role="alert" className="text-sm text-site-danger">
                            {form.errors.quote}
                        </p>
                    )}
                    <label className="grid gap-1 text-sm">
                        Nội dung bình luận
                        <textarea
                            ref={composer}
                            rows={3}
                            required
                            maxLength={2000}
                            value={form.data.body}
                            onChange={(event) => form.setData('body', event.target.value)}
                            className="rounded-lg border border-site-line bg-site-surface p-3 text-base"
                        />
                    </label>
                    {form.errors.body && (
                        <p role="alert" className="text-sm text-site-danger">
                            {form.errors.body}
                        </p>
                    )}
                    <button className={`${button} w-fit`} disabled={form.processing}>
                        {form.processing ? 'Đang đăng…' : 'Đăng bình luận'}
                    </button>
                </form>
            ) : (
                <Link
                    href={endpoint}
                    className="inline-flex min-h-11 w-fit items-center text-sm font-semibold text-site-link underline"
                >
                    Đăng nhập để bình luận
                </Link>
            )}
            {comments.data.length ? (
                <ul className="grid gap-3">
                    {comments.data.map((comment) => (
                        <li
                            key={comment.id}
                            className="grid gap-2 rounded-xl border border-site-line bg-site-surface p-4"
                        >
                            <p className="font-semibold [overflow-wrap:anywhere]">{comment.author ?? 'Thành viên'}</p>
                            {comment.quote && (
                                <blockquote className="border-l-2 border-site-line pl-3 text-sm whitespace-pre-wrap [overflow-wrap:anywhere] text-site-muted">
                                    {comment.quote}
                                </blockquote>
                            )}
                            <p className="whitespace-pre-wrap [overflow-wrap:anywhere]">{comment.body}</p>
                            {signedIn && (
                                <details className="text-sm">
                                    <summary className="inline-flex min-h-11 cursor-pointer items-center text-site-link">
                                        Báo cáo bình luận
                                    </summary>
                                    <Form
                                        action={`/binh-luan/${comment.id}/bao-cao`}
                                        method="post"
                                        resetOnSuccess
                                        options={{ preserveScroll: true }}
                                        className="grid gap-2"
                                        errorBag={`comment-report-${comment.id}`}
                                    >
                                        {({ errors, processing }) => (
                                            <>
                                                <label className="grid gap-1">
                                                    Lý do báo cáo
                                                    <input
                                                        name="reason"
                                                        required
                                                        minLength={5}
                                                        maxLength={500}
                                                        className="min-h-11 rounded-lg border border-site-line bg-site-surface px-3 text-base"
                                                    />
                                                </label>
                                                {errors.reason && (
                                                    <p role="alert" className="text-site-danger">
                                                        {errors.reason}
                                                    </p>
                                                )}
                                                <button className={`${button} w-fit`} disabled={processing}>
                                                    {processing ? 'Đang gửi…' : 'Gửi báo cáo'}
                                                </button>
                                            </>
                                        )}
                                    </Form>
                                </details>
                            )}
                        </li>
                    ))}
                </ul>
            ) : (
                <p className="text-sm text-site-muted">Chưa có bình luận.</p>
            )}
            {(comments.prev_page_url || comments.next_page_url) && (
                <nav aria-label="Phân trang bình luận" className="flex flex-wrap gap-3 text-site-link">
                    {comments.prev_page_url && (
                        <Link href={`${comments.prev_page_url}#binh-luan`} className={button}>
                            Trang trước
                        </Link>
                    )}
                    {comments.next_page_url && (
                        <Link href={`${comments.next_page_url}#binh-luan`} className={button}>
                            Trang sau
                        </Link>
                    )}
                </nav>
            )}
        </section>
    );
}
