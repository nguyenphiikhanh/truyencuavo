import { Form, Head, Link, useForm, usePage } from '@inertiajs/react';

import { button, field, Field } from '../../components/editorial/forms';

type ManagedUser = { id: number; name: string; username: string | null; is_admin: boolean; is_locked: boolean };

interface Props {
    accounts: {
        data: ManagedUser[];
        prev_page_url: string | null;
        next_page_url: string | null;
    };
    search: string;
}

function UserRow({ account }: { account: ManagedUser }) {
    const form = useForm({ is_admin: account.is_admin, is_locked: account.is_locked });
    const error = form.errors.is_admin ?? form.errors.is_locked;
    return (
        <li className="rounded-xl border border-stone-200 bg-white p-4">
            <div className="flex flex-wrap items-baseline gap-x-3">
                <h2 className="font-semibold [overflow-wrap:anywhere]">{account.name}</h2>
                {account.username && <span className="text-sm text-stone-600">@{account.username}</span>}
            </div>
            <form
                className="mt-2 flex flex-wrap items-center gap-x-5 gap-y-2"
                onSubmit={(event) => {
                    event.preventDefault();
                    form.put(`/admin/tai-khoan/${account.id}`, { preserveScroll: true });
                }}
            >
                <label className="inline-flex min-h-11 items-center gap-2 text-sm">
                    <input
                        type="checkbox"
                        checked={form.data.is_admin}
                        onChange={(event) => form.setData('is_admin', event.target.checked)}
                    />
                    Quyền Admin
                </label>
                <label className="inline-flex min-h-11 items-center gap-2 text-sm">
                    <input
                        type="checkbox"
                        checked={form.data.is_locked}
                        onChange={(event) => form.setData('is_locked', event.target.checked)}
                    />
                    Khóa tài khoản
                </label>
                <button className={button} disabled={form.processing || !form.isDirty}>
                    {form.processing ? 'Đang lưu…' : 'Lưu thay đổi'}
                </button>
                {error && (
                    <p role="alert" className="w-full text-sm text-red-700">
                        {error}
                    </p>
                )}
            </form>
        </li>
    );
}

export default function Users({ accounts, search }: Props) {
    const { flash } = usePage();
    return (
        <main className="mx-auto grid min-h-dvh max-w-4xl content-start gap-5 bg-white px-5 py-8 text-stone-900">
            <Head title="Quản lý tài khoản · Vị Cam Quýt" />
            <Link href="/admin" className="inline-flex min-h-11 w-fit items-center text-orange-800 underline">
                Quản trị truyện
            </Link>
            <h1 className="text-3xl font-bold">Quản lý tài khoản</h1>
            {typeof flash.adminStatus === 'string' && (
                <p role="status" className="rounded-lg bg-orange-50 px-4 py-3">
                    {flash.adminStatus}
                </p>
            )}
            <Form action="/admin/tai-khoan" method="get" className="flex flex-wrap items-end gap-2">
                {({ processing }) => (
                    <>
                        <Field label="Tên hiển thị hoặc username">
                            <input type="search" className={field} name="q" defaultValue={search} maxLength={100} />
                        </Field>
                        <button disabled={processing} className={button}>
                            {processing ? 'Đang tìm…' : 'Tìm tài khoản'}
                        </button>
                    </>
                )}
            </Form>
            {accounts.data.length ? (
                <ul className="grid gap-3">
                    {accounts.data.map((account) => (
                        <UserRow key={account.id} account={account} />
                    ))}
                </ul>
            ) : (
                <p>Chưa có tài khoản phù hợp.</p>
            )}
            {(accounts.prev_page_url || accounts.next_page_url) && (
                <nav aria-label="Phân trang tài khoản" className="flex flex-wrap gap-4 text-orange-800">
                    {accounts.prev_page_url && (
                        <Link href={accounts.prev_page_url} className="inline-flex min-h-11 items-center underline">
                            Trang trước
                        </Link>
                    )}
                    {accounts.next_page_url && (
                        <Link href={accounts.next_page_url} className="inline-flex min-h-11 items-center underline">
                            Trang sau
                        </Link>
                    )}
                </nav>
            )}
        </main>
    );
}
