import { Form, usePage } from '@inertiajs/react';

import type { SitePageProps } from './SiteHeader';

export default function ContentReportForm({ story, chapter }: { story: string; chapter?: string }) {
    const { props, flash } = usePage<SitePageProps>();
    if (!props.signedIn) return null;

    const confirmation = typeof flash.reportStatus === 'string' ? flash.reportStatus : null;

    return (
        <section aria-label="Báo lỗi nội dung" className="grid gap-2">
            {confirmation && (
                <p role="status" className="rounded-lg bg-site-soft px-4 py-3 text-sm">
                    {confirmation}
                </p>
            )}
            <details className="rounded-xl border border-site-line bg-site-surface px-4">
                <summary className="cursor-pointer py-3 font-semibold text-site-link">Báo lỗi nội dung</summary>
                <Form
                    action={`/truyen/${story}/bao-loi`}
                    method="post"
                    resetOnSuccess
                    options={{ preserveScroll: true }}
                    className="grid gap-3 pb-4"
                >
                    {({ errors, processing }) => (
                        <>
                            {chapter && <input type="hidden" name="chapter" value={chapter} />}
                            <label className="grid gap-1.5 text-sm font-medium">
                                Mô tả lỗi
                                <textarea
                                    name="description"
                                    rows={4}
                                    required
                                    minLength={5}
                                    maxLength={2000}
                                    aria-invalid={!!errors.description}
                                    className="rounded-lg border border-site-line bg-site-surface px-3 py-2 text-base"
                                />
                            </label>
                            {errors.description && (
                                <p role="alert" className="text-sm text-site-danger">
                                    {errors.description}
                                </p>
                            )}
                            {errors.chapter && (
                                <p role="alert" className="text-sm text-site-danger">
                                    {errors.chapter}
                                </p>
                            )}
                            <button
                                disabled={processing}
                                className="min-h-11 w-fit rounded-lg bg-site-action px-4 text-sm font-semibold text-site-on-action hover:bg-site-action-hover disabled:opacity-60"
                            >
                                {processing ? 'Đang gửi…' : 'Gửi báo lỗi'}
                            </button>
                        </>
                    )}
                </Form>
            </details>
        </section>
    );
}
