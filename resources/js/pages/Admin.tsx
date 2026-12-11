import { Form, Head, Link } from '@inertiajs/react';
import { button, field, Field, publicationStatus, StoryForm } from '../components/editorial/forms';

type Option = { id: number; name: string };
interface Props {
    publicationNow: string;
    openReports: number;
    authors: Option[];
    genres: Option[];
    stories: {
        data: { id: number; title: string; published_at: string | null }[];
        prev_page_url: string | null;
        next_page_url: string | null;
    };
}

export default function Admin({ authors, genres, stories, openReports, publicationNow }: Props) {
    return (
        <main className="mx-auto grid max-w-5xl gap-8 px-5 py-8 text-stone-900">
            <Head title="Quản trị · Vị Cam Quýt" />
            <Link href="/tai-khoan" className="inline-flex min-h-11 w-fit items-center text-orange-800 underline">
                Tài khoản
            </Link>
            <h1 className="font-serif text-4xl">Quản trị truyện</h1>
            <nav aria-label="Công cụ quản trị" className="flex flex-wrap gap-3">
                <Link
                    href="/admin/tac-gia"
                    className="inline-flex min-h-11 items-center rounded-lg border border-orange-200 px-4 font-semibold text-orange-900 hover:bg-orange-50"
                >
                    Tác giả
                </Link>
                <Link
                    href="/admin/the-loai"
                    className="inline-flex min-h-11 items-center rounded-lg border border-orange-200 px-4 font-semibold text-orange-900 hover:bg-orange-50"
                >
                    Thể loại
                </Link>
                <Link
                    href="/admin/bao-loi"
                    className="inline-flex min-h-11 items-center rounded-lg border border-orange-200 px-4 font-semibold text-orange-900 hover:bg-orange-50"
                >
                    Báo lỗi đang chờ xử lý ({openReports})
                </Link>
                <Link
                    href="/admin/tai-khoan"
                    className="inline-flex min-h-11 items-center rounded-lg border border-orange-200 px-4 font-semibold text-orange-900 hover:bg-orange-50"
                >
                    Quản lý tài khoản
                </Link>
                <Link
                    href="/admin/nhat-ky"
                    className="inline-flex min-h-11 items-center rounded-lg border border-orange-200 px-4 font-semibold text-orange-900 hover:bg-orange-50"
                >
                    Nhật ký quản trị
                </Link>
                <Link
                    href="/admin/binh-luan"
                    className="inline-flex min-h-11 w-fit items-center rounded-lg border border-orange-200 px-4 font-semibold text-orange-900 hover:bg-orange-50"
                >
                    Kiểm duyệt bình luận
                </Link>
                <Link
                    href="/admin/noi-bat"
                    className="inline-flex min-h-11 w-fit items-center rounded-lg border border-orange-200 px-4 font-semibold text-orange-900 hover:bg-orange-50"
                >
                    Truyện nổi bật
                </Link>
            </nav>
            <section>
                <h2 className="mb-3 font-serif text-3xl">Truyện</h2>
                {stories.data.length ? (
                    <ul className="divide-y divide-stone-200">
                        {stories.data.map((story) => (
                            <li key={story.id}>
                                <Link
                                    href={`/admin/truyen/${story.id}`}
                                    className="flex min-h-11 flex-wrap items-center justify-between gap-2 px-2 py-2 hover:bg-orange-50"
                                >
                                    <span>{story.title}</span>
                                    <span className="text-sm text-stone-600">
                                        {publicationStatus(story.published_at, publicationNow)}
                                    </span>
                                </Link>
                            </li>
                        ))}
                    </ul>
                ) : (
                    <p>Chưa có truyện.</p>
                )}
                <nav aria-label="Phân trang" className="flex flex-wrap gap-4 text-orange-800">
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
            </section>
            <div className="grid gap-6 sm:grid-cols-2">
                <details className="rounded-xl border border-stone-200 p-4">
                    <summary className="cursor-pointer py-2 font-semibold">Thêm tác giả</summary>
                    <Form action="/admin/tac-gia" method="post" resetOnSuccess className="grid gap-4 py-2">
                        {({ errors, processing }) => (
                            <>
                                <Field label="Tên tác giả" error={errors.name}>
                                    <input className={field} required name="name" />
                                </Field>
                                <button className={button} disabled={processing}>
                                    {processing ? 'Đang lưu…' : 'Lưu tác giả'}
                                </button>
                            </>
                        )}
                    </Form>
                </details>
                <details className="rounded-xl border border-stone-200 p-4">
                    <summary className="cursor-pointer py-2 font-semibold">Thêm thể loại</summary>
                    <Form action="/admin/the-loai" method="post" resetOnSuccess className="grid gap-4 py-2">
                        {({ errors, processing }) => (
                            <>
                                <Field label="Tên thể loại" error={errors.name}>
                                    <input className={field} required name="name" />
                                </Field>
                                <Field label="Đường dẫn thể loại" error={errors.slug}>
                                    <input className={field} required name="slug" />
                                </Field>
                                <button className={button} disabled={processing}>
                                    {processing ? 'Đang lưu…' : 'Lưu thể loại'}
                                </button>
                            </>
                        )}
                    </Form>
                </details>
            </div>
            <section className="grid gap-4 rounded-xl border border-stone-200 p-4 sm:p-6">
                <h2 className="font-serif text-3xl">Tạo truyện</h2>
                {authors.length === 0 && <p className="text-stone-600">Thêm tác giả trước khi tạo truyện.</p>}
                <StoryForm authors={authors} genres={genres} />
            </section>
        </main>
    );
}
