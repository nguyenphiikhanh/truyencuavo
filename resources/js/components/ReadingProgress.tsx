import { useEffect, useState } from 'react';

export default function ReadingProgress({ endpoint }: { endpoint: string }) {
    const [attempt, setAttempt] = useState(0);
    const [state, setState] = useState<'pending' | 'failed' | 'saved'>('pending');

    useEffect(() => {
        const controller = new AbortController();

        async function save() {
            try {
                const token = document.cookie
                    .split('; ')
                    .find((cookie) => cookie.startsWith('XSRF-TOKEN='))
                    ?.slice(11);
                if (!token) throw new Error('Missing CSRF token');

                const response = await fetch(endpoint, {
                    method: 'POST',
                    signal: controller.signal,
                    headers: { Accept: 'application/json', 'X-XSRF-TOKEN': decodeURIComponent(token) },
                });

                if (response.status !== 204) throw new Error('Progress could not be saved');
                if (!controller.signal.aborted) setState('saved');
            } catch {
                if (!controller.signal.aborted) setState('failed');
            }
        }

        void save();
        return () => controller.abort();
    }, [endpoint, attempt]);

    if (state === 'saved') return null;

    return (
        <div className="flex flex-wrap items-center gap-x-3 text-sm text-site-muted">
            <span role="status">{state === 'pending' ? 'Đang lưu tiến độ…' : 'Chưa lưu được tiến độ đọc.'}</span>
            {state === 'failed' && (
                <button
                    type="button"
                    className="min-h-11 font-semibold text-site-link underline"
                    onClick={() => {
                        setState('pending');
                        setAttempt(attempt + 1);
                    }}
                >
                    Thử lại
                </button>
            )}
        </div>
    );
}
