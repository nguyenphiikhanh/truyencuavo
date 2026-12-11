import '@fontsource/be-vietnam-pro/400.css';
import '@fontsource/be-vietnam-pro/500.css';
import '@fontsource/be-vietnam-pro/600.css';
import '@fontsource/be-vietnam-pro/700.css';
import '@fontsource/be-vietnam-pro/800.css';
import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/react';

import SiteLayout from './layouts/SiteLayout';

const sitePages = new Set([
    'Welcome',
    'Library/Follows',
    'Library/History',
    'Stories/Index',
    'Stories/Show',
    'Stories/Read',
    'Stories/Rankings',
    'Auth',
    'Account',
    'Error',
]);

void createInertiaApp({
    serverHead: true,
    layout: (name) => (sitePages.has(name) ? SiteLayout : undefined),
    progress: {
        color: '#F53003',
    },
});

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
