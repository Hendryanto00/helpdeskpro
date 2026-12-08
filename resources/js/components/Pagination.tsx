import { Link } from '@inertiajs/react';

export default function Pagination({
    links,
    label,
}: {
    links: { url: string | null; label: string; active: boolean }[];
    label: string;
}) {
    return (
        <nav aria-label={label} className="mt-6 flex flex-wrap gap-2">
            {links.map((link, index) => {
                const text = link.label.replace('&laquo; Previous', 'Sebelumnya').replace('Next &raquo;', 'Berikutnya');
                return link.url ? (
                    <Link
                        key={index}
                        href={link.url}
                        aria-current={link.active ? 'page' : undefined}
                        className={`rounded-lg border px-3 py-2 text-sm ${link.active ? 'border-indigo-600 bg-indigo-600 text-white' : 'border-slate-300 bg-white text-slate-700 hover:bg-slate-100'}`}
                    >
                        {text}
                    </Link>
                ) : (
                    <span key={index} className="px-3 py-2 text-sm text-slate-400">
                        {text}
                    </span>
                );
            })}
        </nav>
    );
}
