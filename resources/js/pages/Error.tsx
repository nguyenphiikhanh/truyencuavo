interface Props {
    error: { status: number; message: string };
}

export default function Error({ error }: Props) {
    return (
        <main id="noi-dung" className="grid flex-1 place-items-center px-6 py-10">
            <div className="flex items-center gap-4 text-site-muted">
                <span className="border-r border-site-line pr-4 text-lg font-semibold text-site-text">
                    {error.status}
                </span>
                <p className="text-sm">{error.message}</p>
            </div>
        </main>
    );
}
