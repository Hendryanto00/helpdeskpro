import { Link } from '@inertiajs/react';

export default function Brand({ href = '/' }: { href?: string }) {
    return (
        <Link href={href} aria-label="HelpDeskPro — beranda" className="inline-flex shrink-0 items-center">
            <img src="/Logo-HelpdeskPro.png" alt="HelpDeskPro" className="h-11 w-40 object-cover object-[center_35%]" />
        </Link>
    );
}
