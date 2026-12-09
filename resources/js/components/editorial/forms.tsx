import { useForm } from '@inertiajs/react';
import type { ReactNode } from 'react';

type Option = { id: number; name: string };
export type StoryFields = {
    title: string;
    slug: string;
    description: string;
    author_id: number;
    completed: boolean;
    published: boolean;
    genre_ids: number[];
};
export type ChapterFields = { title: string; slug: string; position: number; body: string; published: boolean };

export const field = 'min-h-11 w-full rounded-lg border border-stone-400 bg-white px-3 text-base';
export const button = 'min-h-11 rounded-lg bg-orange-800 px-4 font-medium text-white disabled:opacity-60';

export function Field({ label, error, children }: { label: string; error?: string; children: ReactNode }) {
    return (
        <label className="grid gap-1.5 text-sm font-medium">
            {label}
            {children}
            {error && (
                <span role="alert" className="text-red-700">
                    {error}
                </span>
            )}
        </label>
    );
}

export function StoryForm({
    authors,
    genres,
    initial,
    id,
}: {
    authors: Option[];
    genres: Option[];
    initial?: StoryFields;
    id?: number;
}) {
    const form = useForm<StoryFields>(
        initial ?? {
            title: '',
            slug: '',
            description: '',
            author_id: 0,
            completed: false,
            published: false,
            genre_ids: [],
        },
    );

    return (
        <form
            className="grid gap-4"
            onSubmit={(event) => {
                event.preventDefault();
                if (id) form.put(`/admin/truyen/${id}`);
                else form.post('/admin/truyen');
            }}
        >
            <Field label="Tên truyện" error={form.errors.title}>
                <input
                    className={field}
                    required
                    maxLength={255}
                    value={form.data.title}
                    onChange={(event) => form.setData('title', event.target.value)}
                />
            </Field>
            <Field label="Đường dẫn" error={form.errors.slug}>
                <input
                    className={field}
                    required
                    maxLength={255}
                    value={form.data.slug}
                    onChange={(event) => form.setData('slug', event.target.value)}
                />
            </Field>
            <Field label="Tác giả" error={form.errors.author_id}>
                <select
                    className={field}
                    required
                    value={form.data.author_id || ''}
                    onChange={(event) => form.setData('author_id', Number(event.target.value))}
                >
                    <option value="">Chọn tác giả</option>
                    {authors.map((author) => (
                        <option key={author.id} value={author.id}>
                            {author.name}
                        </option>
                    ))}
                </select>
            </Field>
            <Field label="Giới thiệu" error={form.errors.description}>
                <textarea
                    className={`${field} py-2`}
                    rows={5}
                    required
                    value={form.data.description}
                    onChange={(event) => form.setData('description', event.target.value)}
                />
            </Field>
            {genres.length > 0 && (
                <fieldset>
                    <legend className="font-medium">Thể loại</legend>
                    <div className="flex flex-wrap gap-x-4">
                        {genres.map((genre) => (
                            <label key={genre.id} className="inline-flex min-h-11 items-center gap-2">
                                <input
                                    type="checkbox"
                                    checked={form.data.genre_ids.includes(genre.id)}
                                    onChange={(event) =>
                                        form.setData(
                                            'genre_ids',
                                            event.target.checked
                                                ? [...form.data.genre_ids, genre.id]
                                                : form.data.genre_ids.filter((id) => id !== genre.id),
                                        )
                                    }
                                />
                                {genre.name}
                            </label>
                        ))}
                    </div>
                    {form.errors.genre_ids && (
                        <p role="alert" className="text-sm text-red-700">
                            {form.errors.genre_ids}
                        </p>
                    )}
                </fieldset>
            )}
            <label className="inline-flex min-h-11 items-center gap-2">
                <input
                    type="checkbox"
                    checked={form.data.completed}
                    onChange={(event) => form.setData('completed', event.target.checked)}
                />
                Truyện hoàn thành
            </label>
            <label className="inline-flex min-h-11 items-center gap-2">
                <input
                    type="checkbox"
                    checked={form.data.published}
                    onChange={(event) => form.setData('published', event.target.checked)}
                />
                Công khai truyện
            </label>
            <button className={button} disabled={form.processing || authors.length === 0}>
                {form.processing ? 'Đang lưu…' : 'Lưu truyện'}
            </button>
        </form>
    );
}

export function ChapterForm({
    storyId,
    chapterId,
    initial,
    position,
}: {
    storyId: number;
    chapterId?: number;
    initial?: ChapterFields;
    position: number;
}) {
    const form = useForm<ChapterFields>(initial ?? { title: '', slug: '', position, body: '', published: false });

    return (
        <form
            className="grid gap-4"
            onSubmit={(event) => {
                event.preventDefault();
                if (chapterId) form.put(`/admin/chuong/${chapterId}`);
                else form.post(`/admin/truyen/${storyId}/chuong`);
            }}
        >
            <Field label="Tên chương" error={form.errors.title}>
                <input
                    className={field}
                    required
                    maxLength={255}
                    value={form.data.title}
                    onChange={(event) => form.setData('title', event.target.value)}
                />
            </Field>
            <Field label="Đường dẫn" error={form.errors.slug}>
                <input
                    className={field}
                    required
                    maxLength={255}
                    value={form.data.slug}
                    onChange={(event) => form.setData('slug', event.target.value)}
                />
            </Field>
            <Field label="Thứ tự chương" error={form.errors.position}>
                <input
                    className={field}
                    required
                    type="number"
                    min={1}
                    value={form.data.position || ''}
                    onChange={(event) => form.setData('position', Number(event.target.value))}
                />
            </Field>
            <Field label="Nội dung chương" error={form.errors.body}>
                <textarea
                    className={`${field} py-2`}
                    required
                    rows={12}
                    value={form.data.body}
                    onChange={(event) => form.setData('body', event.target.value)}
                />
            </Field>
            <label className="inline-flex min-h-11 items-center gap-2">
                <input
                    type="checkbox"
                    checked={form.data.published}
                    onChange={(event) => form.setData('published', event.target.checked)}
                />
                Công khai chương
            </label>
            <button className={button} disabled={form.processing}>
                {form.processing ? 'Đang lưu…' : 'Lưu chương'}
            </button>
        </form>
    );
}
