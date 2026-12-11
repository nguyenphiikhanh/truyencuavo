import { Form, usePage } from '@inertiajs/react';

import type { SitePageProps } from './SiteHeader';

export default function StoryRating({
    slug,
    count,
    average,
    own,
}: {
    slug: string;
    count: number;
    average: number | null;
    own: number | null;
}) {
    const {
        props: { signedIn },
        flash,
    } = usePage<SitePageProps>();
    return (
        <section
            aria-labelledby="rating-heading"
            className="grid gap-3 rounded-xl border border-site-line bg-site-surface p-4"
        >
            <h2 id="rating-heading" className="font-bold">
                Đánh giá truyện
            </h2>
            <p className="text-sm text-site-muted">
                {average !== null
                    ? `${(average / 10).toFixed(1).replace('.', ',')} / 5 · ${count} lượt đánh giá`
                    : 'Chưa có đánh giá.'}
            </p>
            {typeof flash.ratingStatus === 'string' && (
                <p role="status" className="text-sm text-site-link">
                    {flash.ratingStatus}
                </p>
            )}
            {signedIn && (
                <Form
                    action={`/truyen/${slug}/danh-gia`}
                    method="post"
                    options={{ preserveScroll: true }}
                    className="grid gap-2"
                >
                    {({ errors, processing }) => (
                        <>
                            <div className="flex flex-wrap items-end gap-2">
                                <label className="grid gap-1 text-sm">
                                    Điểm của bạn
                                    <select
                                        name="score"
                                        required
                                        defaultValue={own ?? ''}
                                        className="min-h-11 rounded-lg border border-site-line bg-site-surface px-3"
                                    >
                                        <option value="" disabled>
                                            Chọn điểm
                                        </option>
                                        {[1, 2, 3, 4, 5].map((score) => (
                                            <option key={score} value={score}>
                                                {score} / 5
                                            </option>
                                        ))}
                                    </select>
                                </label>
                                <button
                                    className="min-h-11 rounded-lg bg-site-action px-4 text-sm font-semibold text-site-on-action disabled:opacity-60"
                                    disabled={processing}
                                >
                                    {processing ? 'Đang lưu…' : 'Lưu đánh giá'}
                                </button>
                            </div>
                            {errors.score && (
                                <p role="alert" className="text-sm text-site-danger">
                                    {errors.score}
                                </p>
                            )}
                        </>
                    )}
                </Form>
            )}
        </section>
    );
}
