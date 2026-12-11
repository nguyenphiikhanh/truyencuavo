import { Link, usePage } from '@inertiajs/react';

import ThemeToggle from './ThemeToggle';

export type SitePageProps = { signedIn: boolean };

const links = [
    { href: '/', label: 'Trang chủ' },
    { href: '/truyen', label: 'Danh sách truyện' },
    { href: '/truyen?completed=false', label: 'Đang ra' },
    { href: '/truyen?completed=true', label: 'Hoàn thành' },
    { href: '/xep-hang', label: 'Xếp hạng' },
    { href: '/#the-loai', label: 'Thể loại' },
];

export default function SiteHeader() {
    const { props, url } = usePage<SitePageProps>();
    const activeUrl = url.split('#')[0];
    const atHome = activeUrl.split('?')[0] === '/';

    return (
        <header className="border-b border-site-line bg-site-surface text-site-text">
            <div className="mx-auto max-w-6xl px-4 sm:px-6">
                <div className="flex flex-wrap items-center justify-between gap-2 py-3 sm:py-4">
                    <Link
                        href="/"
                        className="inline-flex min-h-11 shrink-0 items-center gap-2.5 rounded-md focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-site-link"
                    >
                        <span
                            aria-hidden="true"
                            className="relative size-8 shrink-0 rounded-full bg-[#f4a74f] shadow-[inset_0_0_0_3px_#743d55,inset_0_0_0_5px_#ffd694] after:absolute after:-top-1 after:right-0.5 after:h-2.5 after:w-3.5 after:-rotate-30 after:rounded-full after:bg-[#cad38f] sm:size-9"
                        />
                        <span className="text-lg leading-tight font-bold text-site-text sm:text-2xl">Vị Cam Quýt</span>
                    </Link>
                    <div className="flex items-center gap-2">
                        <ThemeToggle />
                        {!props.signedIn && (
                            <Link
                                href="/dang-ky"
                                className="hidden min-h-11 items-center rounded-full px-3 text-sm font-semibold hover:bg-site-soft sm:inline-flex"
                            >
                                Đăng ký
                            </Link>
                        )}
                        <Link
                            href={props.signedIn ? '/tai-khoan' : '/dang-nhap'}
                            className="inline-flex min-h-11 items-center rounded-full bg-site-action px-3 text-sm font-bold text-site-on-action hover:bg-site-action-hover sm:px-4"
                        >
                            {props.signedIn ? 'Tài khoản' : 'Đăng nhập'}
                        </Link>
                    </div>
                </div>
                <nav
                    aria-label="Điều hướng chính"
                    className="flex flex-wrap items-center gap-x-3 gap-y-0 border-t border-site-line pt-0.5 text-xs font-semibold sm:gap-x-7 sm:text-sm"
                >
                    {links.map(({ href, label }) => {
                        const active =
                            href === activeUrl ||
                            (href === '/xep-hang' && activeUrl.startsWith('/xep-hang?')) ||
                            (href === '/' && atHome);
                        return (
                            <Link
                                key={href}
                                href={href}
                                aria-current={active ? 'page' : undefined}
                                className={`inline-flex min-h-11 items-center border-b-2 px-0.5 hover:text-site-link ${active ? 'border-site-link text-site-link' : 'border-transparent'}`}
                            >
                                {label}
                            </Link>
                        );
                    })}
                    {props.signedIn && (
                        <Link
                            href="/tu-truyen"
                            aria-current={activeUrl === '/tu-truyen' ? 'page' : undefined}
                            className="inline-flex min-h-11 items-center border-b-2 border-transparent px-0.5 hover:text-site-link aria-[current=page]:border-site-link aria-[current=page]:text-site-link"
                        >
                            Tủ truyện
                        </Link>
                    )}
                    <Link
                        href="/#tim-truyen"
                        className="inline-flex min-h-11 items-center border-b-2 border-transparent px-0.5 hover:text-site-link"
                    >
                        Tìm truyện
                    </Link>
                </nav>
            </div>
        </header>
    );
}
