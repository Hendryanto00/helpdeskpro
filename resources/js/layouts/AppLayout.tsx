import { Form, Head, Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

export default function AppLayout({ title, children }: { title: string; children: ReactNode }) {
    const {
        can_manage_users,
        can_manage_ticket_categories,
        can_view_ticket_queue,
        can_manage_asset_masters,
        can_view_assets,
        status,
        unread_notifications,
        can_view_activity_logs,
    } = usePage<{
        can_manage_users: boolean;
        can_manage_ticket_categories: boolean;
        can_view_ticket_queue: boolean;
        can_manage_asset_masters: boolean;
        can_view_assets: boolean;
        status?: string;
        unread_notifications: number;
        can_view_activity_logs: boolean;
    }>().props;
    return (
        <div className="min-h-screen bg-slate-50 text-slate-900">
            <Head title={`${title} | HelpDeskPro`} />
            <header className="border-b border-slate-200 bg-white">
                <div className="mx-auto flex max-w-6xl flex-wrap items-center justify-between gap-4 px-6 py-4">
                    <Link href="/dashboard" className="flex items-center">
                        <img
                            src="/Logo-HelpdeskPro.png"
                            alt="HelpDeskPro"
                            className="h-10 w-36 object-cover object-[center_35%]"
                        />
                    </Link>
                    <nav aria-label="Navigasi utama" className="flex flex-wrap items-center gap-5 text-sm font-medium">
                        <Link href="/dashboard">Dashboard &amp; Laporan</Link>
                        <Link href="/notifications">Notifikasi ({unread_notifications.toLocaleString('id-ID')})</Link>
                        {can_view_activity_logs && <Link href="/activity-logs">Audit Aktivitas</Link>}
                        <Link href="/tickets">Tiket Saya</Link>
                        <Link href="/tickets/create">Buat Tiket</Link>
                        {can_view_ticket_queue && <Link href="/tickets/queue">Antrean Tiket</Link>}
                        {can_view_ticket_queue && <Link href="/tickets/assigned">Tiket Ditugaskan</Link>}
                        {can_manage_users && <Link href="/users">Pengguna</Link>}
                        {can_manage_ticket_categories && <Link href="/ticket-categories">Kategori Tiket</Link>}
                        {can_view_assets && <Link href="/assets">Data Aset</Link>}
                        {can_manage_asset_masters && <Link href="/asset-categories">Kategori Aset</Link>}
                        {can_manage_asset_masters && <Link href="/locations">Lokasi</Link>}
                        <Form action="/logout" method="post">
                            {({ processing }) => (
                                <button
                                    disabled={processing}
                                    className="rounded-lg border border-slate-300 px-4 py-2 disabled:opacity-60"
                                >
                                    {processing ? 'Memproses...' : 'Keluar'}
                                </button>
                            )}
                        </Form>
                    </nav>
                </div>
            </header>
            <main className="mx-auto max-w-6xl px-6 py-10">
                {status && (
                    <p role="status" className="mb-6 rounded-lg bg-emerald-50 px-4 py-3 text-sm text-emerald-800">
                        {status}
                    </p>
                )}
                {children}
            </main>
        </div>
    );
}
