import { Form, Head, Link, usePage } from '@inertiajs/react';
import { useEffect, useRef, useState, type ReactNode } from 'react';
import Brand from '../components/Brand';
import Icon, { type IconName } from '../components/Icon';
import { roleGuides, type AuthUser } from '../components/RoleGuide';

type SharedProps = {
    auth_user: AuthUser;
    can_manage_users: boolean;
    can_manage_ticket_categories: boolean;
    can_view_ticket_queue: boolean;
    can_manage_asset_masters: boolean;
    can_view_assets: boolean;
    can_view_activity_logs: boolean;
    unread_notifications: number;
    status?: string;
    back_url?: string;
};
type NavItem = { href: string; label: string; icon: IconName; description: string; visible?: boolean; badge?: number };

export default function AppLayout({ title, children }: { title: string; children: ReactNode }) {
    const { props, url } = usePage<SharedProps>();
    const { auth_user, unread_notifications, status } = props;
    const dialog = useRef<HTMLDialogElement>(null);
    const [open, setOpen] = useState(false);
    const path = url.split('?')[0];
    const navigationPath = props.back_url && /^\/tickets\/\d+$/.test(path) ? props.back_url : path;
    useEffect(() => {
        const desktop = window.matchMedia('(min-width: 1024px)');
        const closeOnDesktop = () => {
            if (desktop.matches) dialog.current?.close();
        };
        desktop.addEventListener('change', closeOnDesktop);
        return () => desktop.removeEventListener('change', closeOnDesktop);
    }, []);
    const groups: { label: string; items: NavItem[] }[] = [
        {
            label: 'Ruang kerja',
            items: [
                {
                    href: '/dashboard',
                    label: 'Dashboard & Laporan',
                    icon: 'dashboard',
                    description: 'Ringkasan tiket dan aset sesuai kewenangan Anda.',
                },
                {
                    href: '/notifications',
                    label: 'Notifikasi',
                    icon: 'bell',
                    description: 'Ikuti perkembangan tiket yang dapat Anda akses.',
                    badge: unread_notifications,
                },
            ],
        },
        {
            label: 'Layanan bantuan',
            items: [
                {
                    href: '/tickets/create',
                    label: 'Buat Tiket',
                    icon: 'plus',
                    description: 'Laporkan kendala, pilih kategori, dan sertakan informasi pendukung.',
                },
                {
                    href: '/tickets',
                    label: 'Tiket Saya',
                    icon: 'ticket',
                    description: 'Pantau tiket pribadi, balas pesan, dan konfirmasi penyelesaian.',
                },
                {
                    href: '/tickets/queue',
                    label: 'Antrean Tiket',
                    icon: 'folder',
                    description: 'Tinjau tiket Open yang menunggu penugasan atau pengambilan.',
                    visible: props.can_view_ticket_queue,
                },
                {
                    href: '/tickets/assigned',
                    label: 'Tiket Ditugaskan',
                    icon: 'users',
                    description: 'Kelola pekerjaan yang sedang ditangani sesuai cakupan tim Anda.',
                    visible: props.can_view_ticket_queue,
                },
            ],
        },
        {
            label: 'Inventaris',
            items: [
                {
                    href: '/assets',
                    label: 'Data Aset',
                    icon: 'asset',
                    description: props.can_manage_asset_masters
                        ? 'Kelola inventaris, kondisi, lokasi, dan penanggung jawab aset.'
                        : 'Lihat identitas dan histori perangkat untuk membantu penanganan tiket.',
                    visible: props.can_view_assets,
                },
                {
                    href: '/asset-categories',
                    label: 'Kategori Aset',
                    icon: 'folder',
                    description: 'Atur kelompok perangkat untuk merapikan inventaris.',
                    visible: props.can_manage_asset_masters,
                },
                {
                    href: '/locations',
                    label: 'Lokasi',
                    icon: 'location',
                    description: 'Susun gedung, lantai, dan ruangan penempatan aset.',
                    visible: props.can_manage_asset_masters,
                },
            ],
        },
        {
            label: 'Administrasi',
            items: [
                {
                    href: '/users',
                    label: 'Pengguna & Role',
                    icon: 'users',
                    description: 'Kelola akun, gabungan role, dan status aktif pengguna.',
                    visible: props.can_manage_users,
                },
                {
                    href: '/ticket-categories',
                    label: 'Kategori Tiket',
                    icon: 'folder',
                    description: 'Atur jenis masalah dan panduan kategori yang akan dibaca pelapor.',
                    visible: props.can_manage_ticket_categories,
                },
                {
                    href: '/activity-logs',
                    label: 'Audit Aktivitas',
                    icon: 'audit',
                    description: 'Telusuri aktor, waktu, objek, dan rincian perubahan aplikasi.',
                    visible: props.can_view_activity_logs,
                },
            ],
        },
        {
            label: 'Bantuan',
            items: [
                {
                    href: '/guide',
                    label: 'Panduan & Peran',
                    icon: 'guide',
                    description: 'Kenali fitur role Anda, alur tiket, dan cara mengisi laporan.',
                },
            ],
        },
    ];
    const visible = groups.flatMap((group) => group.items).filter((item) => item.visible !== false);
    const current = visible
        .filter((item) => navigationPath === item.href || navigationPath.startsWith(`${item.href}/`))
        .sort((a, b) => b.href.length - a.href.length)[0];
    const roles = roleGuides.filter((role) => auth_user?.roles.includes(role.slug));
    const closeMenu = () => dialog.current?.close();
    const sidebar = (
        <>
            <div className="flex h-20 shrink-0 items-center justify-between border-b border-slate-100 px-6">
                <Brand href="/dashboard" />
                <button
                    type="button"
                    onClick={closeMenu}
                    aria-label="Tutup navigasi"
                    className="rounded-lg p-2 text-slate-500 hover:bg-slate-100 lg:hidden"
                >
                    <Icon name="close" className="size-5" />
                </button>
            </div>
            <nav aria-label="Navigasi utama" className="min-h-0 flex-1 space-y-6 overflow-y-auto px-4 py-6">
                {groups.map((group) => {
                    const items = group.items.filter((item) => item.visible !== false);
                    return (
                        items.length > 0 && (
                            <div key={group.label}>
                                <p className="mb-2 px-3 text-[10px] font-semibold uppercase tracking-[0.16em] text-slate-400">
                                    {group.label}
                                </p>
                                <ul className="space-y-1">
                                    {items.map((item) => {
                                        const active = current?.href === item.href;
                                        return (
                                            <li key={item.href}>
                                                <Link
                                                    href={item.href}
                                                    onClick={closeMenu}
                                                    aria-current={active ? 'page' : undefined}
                                                    title={item.description}
                                                    className={`flex items-center gap-3 rounded-xl px-3 py-2.5 text-[13px] font-medium transition ${active ? 'bg-indigo-600 text-white shadow-sm shadow-indigo-200' : 'text-slate-600 hover:bg-slate-100 hover:text-slate-900'}`}
                                                >
                                                    <Icon
                                                        name={item.icon}
                                                        className={`size-[18px] shrink-0 ${active ? 'text-indigo-100' : 'text-slate-400'}`}
                                                    />
                                                    <span className="flex-1">{item.label}</span>
                                                    {!!item.badge && (
                                                        <span
                                                            className={`rounded-full px-2 py-0.5 text-[10px] font-semibold ${active ? 'bg-white/20 text-white' : 'bg-indigo-100 text-indigo-700'}`}
                                                        >
                                                            {item.badge > 99 ? '99+' : item.badge}
                                                        </span>
                                                    )}
                                                </Link>
                                            </li>
                                        );
                                    })}
                                </ul>
                            </div>
                        )
                    );
                })}
            </nav>
            <div className="shrink-0 border-t border-slate-100 p-4">
                <div className="flex items-center gap-3 rounded-xl bg-slate-50 p-3">
                    <span
                        aria-hidden="true"
                        className="grid size-9 shrink-0 place-items-center rounded-full bg-indigo-100 text-sm font-semibold text-indigo-700"
                    >
                        {auth_user?.name.slice(0, 1).toUpperCase()}
                    </span>
                    <div className="min-w-0">
                        <p className="truncate text-sm font-semibold text-slate-800">{auth_user?.name}</p>
                        <p className="mt-0.5 text-[11px] leading-4 text-slate-500">
                            {roles.map((role) => role.shortLabel).join(' · ') || 'Employee / Pelapor'}
                        </p>
                    </div>
                </div>
                <Form action="/logout" method="post" className="mt-2">
                    {({ processing }) => (
                        <button
                            disabled={processing}
                            className="flex w-full items-center gap-3 rounded-lg px-3 py-2 text-xs font-medium text-slate-500 hover:bg-slate-50 hover:text-red-700 disabled:opacity-60"
                        >
                            <Icon name="logout" className="size-4" />
                            {processing ? 'Memproses...' : 'Keluar dari akun'}
                        </button>
                    )}
                </Form>
            </div>
        </>
    );
    return (
        <div className="min-h-screen bg-[#f6f7fb] text-slate-900">
            <Head title={`${title} | HelpDeskPro`} />
            <a
                href="#main-content"
                className="sr-only focus:not-sr-only focus:fixed focus:left-4 focus:top-4 focus:z-50 focus:rounded-lg focus:bg-white focus:p-3"
            >
                Lewati ke konten
            </a>
            <aside className="fixed inset-y-0 left-0 z-30 hidden w-72 flex-col border-r border-slate-200/80 bg-white lg:flex">
                {sidebar}
            </aside>
            <dialog
                ref={dialog}
                id="mobile-navigation"
                aria-label="Navigasi aplikasi"
                onClose={() => setOpen(false)}
                className="fixed inset-y-0 left-0 m-0 h-dvh max-h-none w-80 max-w-[90vw] border-0 bg-white p-0 text-slate-900 shadow-2xl backdrop:bg-slate-950/50"
            >
                <div className="flex h-full flex-col">{sidebar}</div>
            </dialog>
            <div className="min-w-0 lg:pl-72">
                <header className="sticky top-0 z-20 flex min-h-20 items-center justify-between gap-4 border-b border-slate-200/70 bg-white/95 px-5 py-4 backdrop-blur-sm sm:px-8">
                    <div className="flex min-w-0 items-center gap-3">
                        <button
                            type="button"
                            aria-label="Buka navigasi"
                            aria-controls="mobile-navigation"
                            aria-expanded={open}
                            onClick={() => {
                                dialog.current?.showModal();
                                setOpen(true);
                            }}
                            className="rounded-lg border border-slate-200 p-2 text-slate-600 lg:hidden"
                        >
                            <Icon name="menu" className="size-5" />
                        </button>
                        <div className="min-w-0">
                            <p className="text-xs font-medium text-slate-400">
                                Ruang kerja / <span className="text-slate-600">{title}</span>
                            </p>
                            <p className="mt-1 hidden text-xs text-slate-500 sm:block">{current?.description}</p>
                        </div>
                    </div>
                    <Link
                        href="/notifications"
                        aria-label={`Notifikasi, ${unread_notifications} belum dibaca`}
                        className="relative rounded-xl border border-slate-200 bg-white p-2.5 text-slate-600 hover:bg-slate-50"
                    >
                        <Icon name="bell" className="size-5" />
                        {unread_notifications > 0 && (
                            <span className="absolute -right-1 -top-1 grid min-w-4 place-items-center rounded-full bg-indigo-600 px-1 text-[9px] font-semibold text-white">
                                {unread_notifications > 99 ? '99+' : unread_notifications}
                            </span>
                        )}
                    </Link>
                </header>
                <main
                    id="main-content"
                    tabIndex={-1}
                    className="mx-auto min-w-0 max-w-7xl px-5 py-7 outline-none sm:px-8 sm:py-9"
                >
                    {status && (
                        <p
                            role="status"
                            className="mb-6 flex items-start gap-3 rounded-xl border border-emerald-100 bg-emerald-50 px-4 py-3 text-sm text-emerald-800"
                        >
                            <Icon name="check" className="mt-0.5 size-4 shrink-0" />
                            {status}
                        </p>
                    )}
                    {children}
                    <footer className="mt-12 flex flex-wrap items-center justify-between gap-3 border-t border-slate-200 pt-5 text-[11px] text-slate-400">
                        <span>HelpDeskPro · Layanan TI internal</span>
                        <div className="flex gap-4">
                            <Link href="/guide" className="hover:text-indigo-600">
                                Panduan penggunaan
                            </Link>
                            <Link href="/" className="hover:text-indigo-600">
                                Halaman utama
                            </Link>
                        </div>
                    </footer>
                </main>
            </div>
        </div>
    );
}
