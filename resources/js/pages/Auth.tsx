import { Form, Head, Link } from '@inertiajs/react';

export default function Auth({ registering }: { registering: boolean }) {
    const title = registering ? 'Đăng ký' : 'Đăng nhập';

    return (
        <main className="grid min-h-dvh place-items-center bg-orange-50 px-5 py-10 text-stone-900">
            <Head title={title} />
            <section className="w-full max-w-md rounded-3xl border border-orange-100 bg-white p-6 shadow-sm sm:p-9">
                <Link href="/" className="font-semibold text-orange-800">
                    Vị Cam Quýt
                </Link>
                <h1 className="mt-5 mb-6 font-serif text-4xl">{title}</h1>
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
                                    className="min-h-11 rounded-lg border border-stone-400 px-3 text-base focus-visible:outline-2 focus-visible:outline-orange-700"
                                />
                                {errors.username && (
                                    <span id="username-error" role="alert" className="text-red-700">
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
                                    className="min-h-11 rounded-lg border border-stone-400 px-3 text-base focus-visible:outline-2 focus-visible:outline-orange-700"
                                />
                                {errors.password && (
                                    <span id="password-error" role="alert" className="text-red-700">
                                        {errors.password}
                                    </span>
                                )}
                            </label>
                            <button
                                disabled={processing}
                                className="min-h-11 rounded-lg bg-orange-800 px-4 font-medium text-white hover:bg-orange-900 disabled:opacity-60"
                            >
                                {processing ? 'Đang xử lý…' : title}
                            </button>
                        </div>
                    )}
                </Form>
                <Link
                    href={registering ? '/dang-nhap' : '/dang-ky'}
                    className="mt-4 inline-flex min-h-11 items-center text-sm font-medium text-orange-800 underline"
                >
                    {registering ? 'Đã có tài khoản? Đăng nhập' : 'Chưa có tài khoản? Đăng ký'}
                </Link>
            </section>
        </main>
    );
}
