import type { PropsWithChildren } from 'react';

import SiteHeader from '../components/SiteHeader';

export default function SiteLayout({ children }: PropsWithChildren) {
    return (
        <div className="site-shell flex min-h-dvh flex-col text-site-text">
            <a
                href="#noi-dung"
                className="sr-only z-50 rounded bg-site-surface px-4 py-3 focus:not-sr-only focus:absolute focus:top-2 focus:left-2"
            >
                Bỏ qua điều hướng
            </a>
            <SiteHeader />
            {children}
        </div>
    );
}
