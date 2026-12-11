import { Form, Head, Link, useForm, usePage } from '@inertiajs/react';

import { button, field, Field } from '../../components/editorial/forms';

const statuses = {
    new: 'Mới',
    in_progress: 'Đang xử lý',
    resolved: 'Đã xử lý',
};

type Status = keyof typeof statuses;
type Admin = { id: number; name: string };
type Report = {
    id: number;
    story: { id: number; title: string };
    chapter: { id: number; title: string } | null;
    description: string;
    status: Status;
    internal_note: string | null;
    assignee_id: number | null;
};

interface Props {
    reports: {
        data: Report[];
        prev_page_url: string | null;
        next_page_url: string | null;
    };
    status: Status | null;
    admins: Admin[];
    stats: { total: number; resolved: number; average_seconds: number | null };
}

function ReportCard({ report, admins }: { report: Report; admins: Admin[] }) {
    const form = useForm({
        status: report.status,
        internal_note: report.internal_note ?? '',
        assignee_id: report.assignee_id,
    });
    return (
        <li className="grid gap-4 rounded-xl border border-stone-200 bg-white p-4 sm:p-5">
            <div className="flex flex-wrap items-center justify-between gap-x-3 gap-y-1">
                <Link
                    href={report.chapter ? `/admin/chuong/${report.chapter.id}` : `/admin/truyen/${report.story.id}`}
                    className="inline-flex min-h-11 items-center font-semibold text-orange-800 underline"
                >
                    {report.story.title}
                    {report.chapter && ` · ${report.chapter.title}`}
                </Link>
                <span className="text-sm text-stone-700">{statuses[report.status]}</span>
            </div>
            <p className="whitespace-pre-wrap [overflow-wrap:anywhere]">{report.description}</p>
            <form
                className="grid gap-3 sm:grid-cols-2"
                onSubmit={(event) => {
                    event.preventDefault();
                    form.put(`/admin/bao-loi/${report.id}`, { preserveScroll: true });
                }}
            >
                <Field label="Trạng thái" error={form.errors.status}>
                    <select
                        className={field}
                        value={form.data.status}
                        onChange={(event) => form.setData('status', event.target.value as Status)}
                    >
                        {Object.entries(statuses).map(([value, label]) => (
                            <option key={value} value={value}>
                                {label}
                            </option>
                        ))}
                    </select>
                </Field>
                <Field label="Người xử lý" error={form.errors.assignee_id}>
                    <select
                        className={field}
                        value={form.data.assignee_id ?? ''}
                        onChange={(event) =>
                            form.setData('assignee_id', event.target.value ? Number(event.target.value) : null)
                        }
                    >
                        <option value="">Chưa phân công</option>
                        {admins.map((admin) => (
                            <option key={admin.id} value={admin.id}>
                                {admin.name}
                            </option>
                        ))}
                        {form.data.assignee_id !== null &&
                            !admins.some((admin) => admin.id === form.data.assignee_id) && (
                                <option value={form.data.assignee_id}>Tài khoản đã mất quyền quản trị</option>
                            )}
                    </select>
                </Field>
                <div className="sm:col-span-2">
                    <Field label="Ghi chú nội bộ" error={form.errors.internal_note}>
                        <textarea
                            className={`${field} py-2`}
                            rows={3}
                            maxLength={2000}
                            value={form.data.internal_note}
                            onChange={(event) => form.setData('internal_note', event.target.value)}
                        />
                    </Field>
                </div>
                <button className={`${button} w-fit`} disabled={form.processing}>
                    {form.processing ? 'Đang lưu…' : 'Lưu xử lý'}
                </button>
            </form>
        </li>
    );
}

function duration(seconds: number | null) {
    if (seconds === null) return 'Chưa có dữ liệu';
    if (seconds < 60) return 'Dưới 1 phút';
    const minutes = Math.floor(seconds / 60);
    if (minutes < 60) return `${minutes} phút`;
    const hours = Math.floor(minutes / 60);
    return minutes % 60 ? `${hours} giờ ${minutes % 60} phút` : `${hours} giờ`;
}

export default function Reports({ reports, status, admins, stats }: Props) {
    const { flash } = usePage();
    return (
        <main className="mx-auto grid min-h-dvh max-w-4xl content-start gap-5 bg-white px-5 py-8 text-stone-900">
            <Head title="Báo lỗi nội dung · Vị Cam Quýt" />
            <Link href="/admin" className="inline-flex min-h-11 w-fit items-center text-orange-800 underline">
                Quản trị truyện
            </Link>
            <h1 className="text-3xl font-bold">Báo lỗi nội dung</h1>
            {typeof flash.reportStatus === 'string' && (
                <p role="status" className="rounded-lg bg-orange-50 px-4 py-3">
                    {flash.reportStatus}
                </p>
            )}
            <dl className="grid grid-cols-2 gap-3 sm:grid-cols-3">
                <div className="rounded-xl border border-stone-200 p-3">
                    <dt className="text-sm text-stone-700">Chờ xử lý</dt>
                    <dd className="mt-1 font-bold">{stats.total - stats.resolved}</dd>
                </div>
                <div className="rounded-xl border border-stone-200 p-3">
                    <dt className="text-sm text-stone-700">Đã xử lý</dt>
                    <dd className="mt-1 font-bold">{stats.resolved}</dd>
                </div>
                <div className="col-span-2 rounded-xl border border-stone-200 p-3 sm:col-span-1">
                    <dt className="text-sm text-stone-700">Thời gian xử lý trung bình</dt>
                    <dd className="mt-1 font-bold">{duration(stats.average_seconds)}</dd>
                </div>
            </dl>
            <Form action="/admin/bao-loi" method="get" className="flex flex-wrap items-end gap-2">
                {({ processing }) => (
                    <>
                        <Field label="Lọc theo trạng thái">
                            <select name="status" defaultValue={status ?? ''} className={field}>
                                <option value="">Tất cả</option>
                                {Object.entries(statuses).map(([value, label]) => (
                                    <option key={value} value={value}>
                                        {label}
                                    </option>
                                ))}
                            </select>
                        </Field>
                        <button disabled={processing} className={button}>
                            {processing ? 'Đang lọc…' : 'Lọc báo lỗi'}
                        </button>
                    </>
                )}
            </Form>
            {reports.data.length ? (
                <ul className="grid gap-3">
                    {reports.data.map((report) => (
                        <ReportCard key={report.id} report={report} admins={admins} />
                    ))}
                </ul>
            ) : (
                <p className="text-stone-700">Chưa có báo lỗi phù hợp.</p>
            )}
            {(reports.prev_page_url || reports.next_page_url) && (
                <nav aria-label="Phân trang" className="flex flex-wrap gap-4 text-orange-800">
                    {reports.prev_page_url && (
                        <Link href={reports.prev_page_url} className="inline-flex min-h-11 items-center underline">
                            Trang trước
                        </Link>
                    )}
                    {reports.next_page_url && (
                        <Link href={reports.next_page_url} className="inline-flex min-h-11 items-center underline">
                            Trang sau
                        </Link>
                    )}
                </nav>
            )}
        </main>
    );
}
