import { useEffect, useState } from 'react';

export default function ThemeToggle() {
    const [dark, setDark] = useState(false);

    useEffect(() => {
        setDark(document.documentElement.dataset.theme === 'dark');
    }, []);

    function toggle() {
        const theme = document.documentElement.dataset.theme === 'dark' ? 'light' : 'dark';
        document.documentElement.dataset.theme = theme;
        setDark(theme === 'dark');
        try {
            localStorage.setItem('vi-cam-quyt-theme', theme);
        } catch {
            // The selected theme remains active for this visit.
        }
    }

    return (
        <button
            type="button"
            aria-label="Chế độ tối"
            aria-pressed={dark}
            title="Đổi chế độ sáng hoặc tối"
            onClick={toggle}
            className="inline-grid size-11 shrink-0 place-items-center rounded-full border border-site-line bg-site-surface text-xl leading-none text-site-link hover:bg-site-soft focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-site-link"
        >
            <span className="site-theme-light" aria-hidden="true">
                ☾
            </span>
            <span className="site-theme-dark" aria-hidden="true">
                ☼
            </span>
        </button>
    );
}
