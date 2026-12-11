import { Head, Link } from '@inertiajs/react';

const actions: Record<string, string> = {
    user_locked: 'Khóa tài khoản',
    user_unlocked: 'Mở khóa tài khoản',
    admin_granted: 'Cấp quyền Admin',
    admin_revoked: 'Thu hồi quyền Admin',
    merged: 'Gộp danh mục',
    published: 'Xuất bản',
    scheduled: 'Đặt lịch xuất bản',
    comment_hidden: 'Ẩn bình luận',
    comment_restored: 'Khôi phục bình luận',
    comment_reports_dismissed: 'Bỏ qua báo cáo bình luận',
    unpublished: 'Gỡ xuất bản',
};
const resources: Record<string, string> = {
    user: 'Tài khoản',
    author: 'Tác giả',
    genre: 'Thể loại',
    story: 'Truyện',
    chapter: 'Chương',
    comment: 'Bình luận',
};
const dates = new Intl.DateTimeFormat('vi-VN', {
    dateStyle: 'short',
    timeStyle: 'short',
    timeZone: 'Asia/Ho_Chi_Minh',
});

interface Props {
    entries: {
        data: {
            id: number;
            action: string;
            resource: string;
            resource_id: number;
            actor: { name: string } | null;
            created_at: string;
        }[];
        prev_page_url: string | null;
        next_page_url: string | null;
    };
}

export default function AuditLogs({ entries }: Props) {
    return (
        <main className="mx-auto grid min-h-dvh max-w-4xl content-start gap-5 bg-white px-5 py-8 text-stone-900">
            <Head title="Nhật ký quản trị · Vị Cam Quýt" />
            <Link href="/admin" className="inline-flex min-h-11 w-fit items-center text-orange-800 underline">
                Quản trị truyện
            </Link>
            <h1 className="text-3xl font-bold">Nhật ký quản trị</h1>
            {entries.data.length ? (
                <ul className="divide-y divide-stone-200 rounded-xl border border-stone-200">
                    {entries.data.map((entry) => (
                        <li key={entry.id} className="flex flex-wrap items-center justify-between gap-2 px-4 py-3">
                            <div className="grid gap-1">
                                <span className="font-semibold">
                                    {actions[entry.action] ?? entry.action} ·{' '}
                                    {resources[entry.resource] ?? entry.resource} #{entry.resource_id}
                                </span>
                                <span className="text-sm text-stone-600">
                                    {entry.actor?.name ?? 'Tài khoản đã xóa'}
                                </span>
                            </div>
                            <time dateTime={entry.created_at} className="text-sm text-stone-600">
                                {dates.format(new Date(entry.created_at))}
                            </time>
                        </li>
                    ))}
                </ul>
            ) : (
                <p>Chưa có thao tác được ghi lại.</p>
            )}
            {(entries.prev_page_url || entries.next_page_url) && (
                <nav aria-label="Phân trang nhật ký" className="flex flex-wrap gap-4 text-orange-800">
                    {entries.prev_page_url && (
                        <Link href={entries.prev_page_url} className="inline-flex min-h-11 items-center underline">
                            Trang trước
                        </Link>
                    )}
                    {entries.next_page_url && (
                        <Link href={entries.next_page_url} className="inline-flex min-h-11 items-center underline">
                            Trang sau
                        </Link>
                    )}
                </nav>
            )}
        </main>
    );
}
