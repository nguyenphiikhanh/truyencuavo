import { Form, Head, Link, useForm, usePage } from '@inertiajs/react';

import { button, field, Field } from '../../components/editorial/forms';

type Story = {
    id: number;
    title: string;
    published_at: string | null;
    position: number | null;
    starts_at: string | null;
    ends_at: string | null;
};

interface Props {
    stories: { data: Story[]; prev_page_url: string | null; next_page_url: string | null };
    search: string;
}

const vietnamTime = new Intl.DateTimeFormat('en-GB', {
    timeZone: 'Asia/Ho_Chi_Minh',
    year: 'numeric',
    month: '2-digit',
    day: '2-digit',
    hour: '2-digit',
    minute: '2-digit',
    hourCycle: 'h23',
});

function toLocalInput(value: string | null) {
    if (!value) return '';
    const date = Object.fromEntries(vietnamTime.formatToParts(new Date(value)).map((part) => [part.type, part.value]));
    return `${date.year}-${date.month}-${date.day}T${date.hour}:${date.minute}`;
}

function FeatureForm({ story }: { story: Story }) {
    const form = useForm({
        position: story.position ?? null,
        starts_at: toLocalInput(story.starts_at),
        ends_at: toLocalInput(story.ends_at),
    });

    return (
        <li className="rounded-xl border border-stone-200 p-4 shadow-sm">
            <div className="mb-3 flex flex-wrap items-center justify-between gap-2">
                <Link
                    href={`/admin/truyen/${story.id}`}
                    className="inline-flex min-h-11 items-center font-semibold text-orange-900 underline"
                >
                    {story.title}
                </Link>
                <span className="text-sm text-stone-600">
                    {story.published_at ? 'Đã đặt lịch xuất bản hoặc đang công khai' : 'Riêng tư'}
                </span>
            </div>
            <form
                className="grid gap-3 sm:grid-cols-3"
                onSubmit={(event) => {
                    event.preventDefault();
                    form.put(`/admin/noi-bat/${story.id}`, { preserveScroll: true });
                }}
            >
                <Field label="Thứ tự nổi bật" error={form.errors.position}>
                    <input
                        className={field}
                        type="number"
                        min={1}
                        max={999}
                        placeholder="Để trống nếu bỏ chọn"
                        value={form.data.position ?? ''}
                        onChange={(event) =>
                            form.setData('position', event.target.value ? Number(event.target.value) : null)
                        }
                    />
                </Field>
                <Field label="Bắt đầu" error={form.errors.starts_at}>
                    <input
                        className={field}
                        type="datetime-local"
                        value={form.data.starts_at}
                        onChange={(event) => form.setData('starts_at', event.target.value)}
                    />
                </Field>
                <Field label="Kết thúc" error={form.errors.ends_at}>
                    <input
                        className={field}
                        type="datetime-local"
                        value={form.data.ends_at}
                        onChange={(event) => form.setData('ends_at', event.target.value)}
                    />
                </Field>
                <button className={`${button} w-fit`} disabled={form.processing || !form.isDirty}>
                    {form.processing ? 'Đang lưu…' : 'Lưu lịch nổi bật'}
                </button>
            </form>
        </li>
    );
}

export default function Features({ stories, search }: Props) {
    const { flash } = usePage();
    return (
        <main className="mx-auto grid min-h-dvh max-w-5xl content-start gap-5 bg-white px-5 py-8 text-stone-900">
            <Head title="Truyện nổi bật · Vị Cam Quýt" />
            <Link href="/admin" className="inline-flex min-h-11 w-fit items-center text-orange-800 underline">
                Quản trị truyện
            </Link>
            <h1 className="text-3xl font-bold">Truyện nổi bật</h1>
            <p className="text-sm text-stone-700">
                Số nhỏ hiển thị trước. Để trống thời gian để hiển thị ngay hoặc không giới hạn ngày kết thúc. Lịch dùng
                giờ Việt Nam.
            </p>
            {typeof flash.adminStatus === 'string' && (
                <p role="status" className="rounded-lg bg-orange-50 px-4 py-3">
                    {flash.adminStatus}
                </p>
            )}
            <Form action="/admin/noi-bat" method="get" className="flex flex-wrap items-end gap-2">
                {({ processing }) => (
                    <>
                        <Field label="Tên truyện">
                            <input name="q" type="search" defaultValue={search} maxLength={100} className={field} />
                        </Field>
                        <button className={button} disabled={processing}>
                            {processing ? 'Đang tìm…' : 'Tìm truyện'}
                        </button>
                    </>
                )}
            </Form>
            {stories.data.length ? (
                <ul className="grid gap-3">
                    {stories.data.map((story) => (
                        <FeatureForm key={story.id} story={story} />
                    ))}
                </ul>
            ) : (
                <p className="text-stone-600">Chưa có truyện phù hợp.</p>
            )}
            {(stories.prev_page_url || stories.next_page_url) && (
                <nav aria-label="Phân trang" className="flex flex-wrap gap-3 text-orange-800">
                    {stories.prev_page_url && (
                        <Link href={stories.prev_page_url} className="inline-flex min-h-11 items-center underline">
                            Trang trước
                        </Link>
                    )}
                    {stories.next_page_url && (
                        <Link href={stories.next_page_url} className="inline-flex min-h-11 items-center underline">
                            Trang sau
                        </Link>
                    )}
                </nav>
            )}
        </main>
    );
}
