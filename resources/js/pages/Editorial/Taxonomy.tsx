import { Form, Link, useForm, usePage } from '@inertiajs/react';
import { type FormEvent, useState } from 'react';
import { button, Field } from '../../components/editorial/forms';

const field = 'min-h-11 w-full rounded-lg border border-site-line bg-site-surface px-3 text-base text-site-text';

type Entry = { id: number; name: string; slug?: string; description?: string | null };

interface Props {
    kind: 'tac-gia' | 'the-loai';
    search: string;
    targets: Pick<Entry, 'id' | 'name'>[];
    records: {
        data: Entry[];
        prev_page_url: string | null;
        next_page_url: string | null;
    };
}

function EntryForm({ entry, path }: { entry: Entry; path: string }) {
    const form = useForm({ name: entry.name, description: entry.description ?? '' });
    function save(event: FormEvent<HTMLFormElement>) {
        event.preventDefault();
        form.put(`${path}/${entry.id}`, { preserveScroll: true });
    }

    return (
        <form onSubmit={save} className="grid gap-3 rounded-xl border border-site-line bg-site-surface p-4">
            <Field label="Tên" error={form.errors.name}>
                <input
                    className={field}
                    value={form.data.name}
                    onChange={(event) => form.setData('name', event.target.value)}
                    required
                    maxLength={255}
                />
            </Field>
            {entry.slug && (
                <Field label="Giới thiệu thể loại" error={form.errors.description}>
                    <textarea
                        className={field}
                        value={form.data.description}
                        onChange={(event) => form.setData('description', event.target.value)}
                        rows={3}
                        maxLength={1200}
                    />
                </Field>
            )}
            <div className="flex flex-wrap items-center gap-3">
                <button className={button} disabled={form.processing}>
                    {form.processing ? 'Đang lưu…' : 'Lưu'}
                </button>
                {entry.slug && (
                    <Link
                        href={`/the-loai/${entry.slug}`}
                        className="inline-flex min-h-11 items-center text-site-link underline"
                    >
                        Xem trang thể loại
                    </Link>
                )}
                {form.recentlySuccessful && <span role="status">Đã lưu thay đổi.</span>}
            </div>
        </form>
    );
}

function MergeForm({ entry, targets, path }: { entry: Entry; targets: Props['targets']; path: string }) {
    const [open, setOpen] = useState(false);
    const form = useForm<{ target_id: number | null }>({ target_id: null });
    const target = targets.find((item) => item.id === form.data.target_id);

    if (targets.length < 2) return null;
    if (!open) {
        return (
            <button type="button" className="min-h-11 text-site-link underline" onClick={() => setOpen(true)}>
                Gộp {entry.name}
            </button>
        );
    }
    return (
        <form
            className="grid gap-3 rounded-xl border border-site-line bg-site-surface p-4"
            onSubmit={(event) => {
                event.preventDefault();
                if (
                    target &&
                    window.confirm(`Chuyển toàn bộ truyện từ “${entry.name}” sang “${target.name}” và xóa mục nguồn?`)
                ) {
                    form.post(`${path}/${entry.id}/gop`, { preserveScroll: true });
                }
            }}
        >
            <Field label={`Gộp ${entry.name} vào`} error={form.errors.target_id}>
                <select
                    className={field}
                    required
                    value={form.data.target_id ?? ''}
                    onChange={(event) => form.setData('target_id', Number(event.target.value) || null)}
                >
                    <option value="">Chọn mục đích</option>
                    {targets
                        .filter((item) => item.id !== entry.id)
                        .map((item) => (
                            <option key={item.id} value={item.id}>
                                {item.name}
                            </option>
                        ))}
                </select>
            </Field>
            {entry.slug && (
                <p className="text-sm text-site-muted">URL thể loại nguồn sẽ ngừng hoạt động sau khi gộp.</p>
            )}
            <div className="flex flex-wrap gap-4">
                <button className={button} disabled={!target || form.processing}>
                    {form.processing ? 'Đang gộp…' : 'Gộp'}
                </button>
                <button
                    type="button"
                    className="min-h-11 text-site-link underline"
                    disabled={form.processing}
                    onClick={() => setOpen(false)}
                >
                    Hủy
                </button>
            </div>
        </form>
    );
}

export default function Taxonomy({ kind, records, search, targets }: Props) {
    const { flash } = usePage();
    const path = `/admin/${kind}`;
    const title = kind === 'the-loai' ? 'Thể loại' : 'Tác giả';
    return (
        <main className="mx-auto grid max-w-5xl gap-5 px-4 py-8 text-site-text sm:px-6">
            <Link href="/admin" className="inline-flex min-h-11 w-fit items-center text-site-link underline">
                Quản trị
            </Link>
            <h1 className="text-3xl font-bold">{title}</h1>
            {typeof flash.adminStatus === 'string' && <p role="status">{flash.adminStatus}</p>}
            <Form action={path} method="get" className="flex flex-wrap items-end gap-3">
                <Field label={`Tìm ${title.toLowerCase()}`}>
                    <input className={field} type="search" name="q" defaultValue={search} maxLength={100} />
                </Field>
                <button className={button}>Tìm</button>
            </Form>
            {records.data.length ? (
                <ul className="grid gap-4 sm:grid-cols-2">
                    {records.data.map((entry) => (
                        <li key={`${kind}:${entry.id}`} className="grid content-start gap-2">
                            <EntryForm entry={entry} path={path} />
                            <MergeForm entry={entry} path={path} targets={targets} />
                        </li>
                    ))}
                </ul>
            ) : (
                <p className="text-site-muted">Không tìm thấy kết quả.</p>
            )}
            <nav aria-label="Phân trang" className="flex gap-4 text-site-link">
                {records.prev_page_url && (
                    <Link className="inline-flex min-h-11 items-center underline" href={records.prev_page_url}>
                        Trang trước
                    </Link>
                )}
                {records.next_page_url && (
                    <Link className="inline-flex min-h-11 items-center underline" href={records.next_page_url}>
                        Trang sau
                    </Link>
                )}
            </nav>
        </main>
    );
}
