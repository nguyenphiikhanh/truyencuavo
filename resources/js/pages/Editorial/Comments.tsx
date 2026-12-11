import { Form, Head, Link, usePage } from '@inertiajs/react';

import { button } from '../../components/editorial/forms';

interface Props {
    status: 'reported' | 'hidden';
    comments: {
        data: {
            id: number;
            body: string;
            quote: string | null;
            is_hidden: boolean;
            chapter: { id: number; title: string };
            reports: { id: number; reason: string; resolved_at: string | null }[];
        }[];
        prev_page_url: string | null;
        next_page_url: string | null;
    };
}

export default function Comments({ comments, status }: Props) {
    const { flash } = usePage();
    return (
        <main className="mx-auto grid min-h-dvh max-w-4xl content-start gap-5 bg-white px-5 py-8 text-stone-900">
            <Head title="Kiểm duyệt bình luận · Vị Cam Quýt" />
            <Link href="/admin" className="inline-flex min-h-11 w-fit items-center text-orange-800 underline">
                Quản trị truyện
            </Link>
            <h1 className="text-3xl font-bold">Kiểm duyệt bình luận</h1>
            {typeof flash.adminStatus === 'string' && (
                <p role="status" className="rounded-lg bg-orange-50 px-4 py-3">
                    {flash.adminStatus}
                </p>
            )}
            <nav
                aria-label="Trạng thái bình luận"
                className="flex flex-wrap gap-3 text-sm font-semibold text-orange-900"
            >
                <Link
                    href="/admin/binh-luan"
                    aria-current={status === 'reported' ? 'page' : undefined}
                    className="inline-flex min-h-11 items-center rounded-lg border border-orange-200 px-3 aria-[current=page]:bg-orange-100"
                >
                    Được báo cáo
                </Link>
                <Link
                    href="/admin/binh-luan?status=hidden"
                    aria-current={status === 'hidden' ? 'page' : undefined}
                    className="inline-flex min-h-11 items-center rounded-lg border border-orange-200 px-3 aria-[current=page]:bg-orange-100"
                >
                    Đã ẩn
                </Link>
            </nav>
            {comments.data.length ? (
                <ul className="grid gap-3">
                    {comments.data.map((comment) => (
                        <li key={comment.id} className="grid gap-3 rounded-xl border border-stone-200 p-4">
                            <Link
                                href={`/admin/chuong/${comment.chapter.id}`}
                                className="inline-flex min-h-11 w-fit items-center text-sm font-semibold text-orange-800 underline"
                            >
                                {comment.chapter.title}
                            </Link>
                            {comment.quote && (
                                <blockquote className="border-l-2 border-orange-200 pl-3 text-sm whitespace-pre-wrap [overflow-wrap:anywhere]">
                                    {comment.quote}
                                </blockquote>
                            )}
                            <p className="whitespace-pre-wrap [overflow-wrap:anywhere]">{comment.body}</p>
                            {!!comment.reports.length && (
                                <ul
                                    aria-label="Lý do báo cáo"
                                    className="grid gap-1 rounded-lg bg-orange-50 p-3 text-sm"
                                >
                                    {comment.reports.map((report) => (
                                        <li key={report.id} className="[overflow-wrap:anywhere]">
                                            {report.reason}
                                            {report.resolved_at && <span className="text-stone-600"> · Đã xử lý</span>}
                                        </li>
                                    ))}
                                </ul>
                            )}
                            <Form
                                action={`/admin/binh-luan/${comment.id}`}
                                method="put"
                                options={{ preserveScroll: true }}
                                className="flex flex-wrap gap-2"
                            >
                                {({ processing, errors }) => (
                                    <>
                                        <button
                                            name="action"
                                            value={comment.is_hidden ? 'restore' : 'hide'}
                                            className={button}
                                            disabled={processing}
                                        >
                                            {processing
                                                ? 'Đang lưu…'
                                                : comment.is_hidden
                                                  ? 'Khôi phục bình luận'
                                                  : 'Ẩn bình luận'}
                                        </button>
                                        {!comment.is_hidden && (
                                            <button
                                                name="action"
                                                value="dismiss"
                                                className="min-h-11 rounded-lg border border-orange-200 px-4 text-sm font-semibold text-orange-900"
                                                disabled={processing}
                                            >
                                                Bỏ qua báo cáo
                                            </button>
                                        )}
                                        {errors.action && (
                                            <p role="alert" className="text-sm text-red-700">
                                                {errors.action}
                                            </p>
                                        )}
                                    </>
                                )}
                            </Form>
                        </li>
                    ))}
                </ul>
            ) : (
                <p className="text-stone-600">Chưa có bình luận phù hợp.</p>
            )}
            {(comments.prev_page_url || comments.next_page_url) && (
                <nav aria-label="Phân trang kiểm duyệt" className="flex flex-wrap gap-3 text-orange-800">
                    {comments.prev_page_url && (
                        <Link href={comments.prev_page_url} className="inline-flex min-h-11 items-center underline">
                            Trang trước
                        </Link>
                    )}
                    {comments.next_page_url && (
                        <Link href={comments.next_page_url} className="inline-flex min-h-11 items-center underline">
                            Trang sau
                        </Link>
                    )}
                </nav>
            )}
        </main>
    );
}
