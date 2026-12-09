import { Form, Head, Link } from '@inertiajs/react';

export default function Auth({ registering }: { registering: boolean }) {
    const title = registering ? 'Đăng ký' : 'Đăng nhập';

    return (
        <main id="noi-dung" className="grid flex-1 place-items-center px-5 py-10 text-site-text">
            <Head title={title} />
            <section className="w-full max-w-md rounded-3xl border border-site-line bg-site-surface p-6 shadow-sm sm:p-9">
                <h1 className="mb-6 font-serif text-4xl">{title}</h1>
                <Form action={registering ? '/dang-ky' : '/dang-nhap'} method="post" resetOnError={['password']}>
                    {({ errors, processing }) => (
                        <div className="grid gap-5">
                            <label className="grid gap-2 text-sm font-medium">
                                Tên đăng nhập
                                <input
                                    name="username"
                                    autoComplete="username"
                                    required
                                    minLength={registering ? 6 : undefined}
                                    maxLength={20}
                                    aria-invalid={!!errors.username}
                                    aria-describedby={errors.username ? 'username-error' : undefined}
                                    className="min-h-11 rounded-lg border border-site-line bg-site-surface px-3 text-base focus-visible:outline-2 focus-visible:outline-site-link"
                                />
                                {errors.username && (
                                    <span id="username-error" role="alert" className="text-site-danger">
                                        {errors.username}
                                    </span>
                                )}
                            </label>
                            <label className="grid gap-2 text-sm font-medium">
                                Mật khẩu
                                <input
                                    name="password"
                                    type="password"
                                    autoComplete={registering ? 'new-password' : 'current-password'}
                                    required
                                    minLength={registering ? 8 : undefined}
                                    maxLength={registering ? 16 : undefined}
                                    aria-invalid={!!errors.password}
                                    aria-describedby={errors.password ? 'password-error' : undefined}
                                    className="min-h-11 rounded-lg border border-site-line bg-site-surface px-3 text-base focus-visible:outline-2 focus-visible:outline-site-link"
                                />
                                {errors.password && (
                                    <span id="password-error" role="alert" className="text-site-danger">
                                        {errors.password}
                                    </span>
                                )}
                            </label>
                            <button
                                disabled={processing}
                                className="min-h-11 rounded-lg bg-site-action px-4 font-medium text-site-on-action hover:bg-site-action-hover disabled:opacity-60"
                            >
                                {processing ? 'Đang xử lý…' : title}
                            </button>
                        </div>
                    )}
                </Form>
                <Link
                    href={registering ? '/dang-nhap' : '/dang-ky'}
                    className="mt-4 inline-flex min-h-11 items-center text-sm font-medium text-site-link underline"
                >
                    {registering ? 'Đã có tài khoản? Đăng nhập' : 'Chưa có tài khoản? Đăng ký'}
                </Link>
            </section>
        </main>
    );
}
