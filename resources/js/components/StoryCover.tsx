import { sampleCoverImage } from '../assets/sampleStoryCovers';

const sampleCovers: Readonly<Record<string, string>> = {
    'mua-quyt-qua-hien': '0% 0%',
    'con-tau-qua-doi-suong': '50% 0%',
    'thu-vien-mo-cua-luc-mua': '100% 0%',
    'bep-nho-mua-gio': '0% 100%',
    'nhung-trang-viet-ben-song': '50% 100%',
    'nha-ga-sau-canh-cua': '100% 100%',
};

export default function StoryCover({ slug, title }: { slug: string; title: string }) {
    const position = Object.hasOwn(sampleCovers, slug) ? sampleCovers[slug] : undefined;

    if (position) {
        return (
            <div
                aria-hidden="true"
                className="aspect-[3/4] bg-site-soft bg-no-repeat transition-transform duration-300 motion-safe:group-hover:scale-[1.04] motion-reduce:transition-none"
                style={{
                    backgroundImage: `url(${sampleCoverImage})`,
                    backgroundPosition: position,
                    backgroundSize: '300% 200%',
                }}
            />
        );
    }

    return (
        <div
            className="grid aspect-[3/4] place-items-center bg-site-soft p-4 text-center text-site-link"
            aria-hidden="true"
        >
            <div className="grid h-full w-full place-items-center border border-site-line p-3">
                <span className="line-clamp-4 font-serif text-2xl leading-tight [overflow-wrap:anywhere]">{title}</span>
            </div>
        </div>
    );
}
