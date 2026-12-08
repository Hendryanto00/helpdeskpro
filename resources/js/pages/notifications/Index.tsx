import { Form, Link } from '@inertiajs/react';
import AppLayout from '../../layouts/AppLayout';
import Pagination from '../../components/Pagination';
import { ticketDate } from '../../components/TicketMeta';
import type { Paginated } from '../../types/assets';

type Notification = {
    id: number;
    ticket_id: number;
    kind: string;
    title: string;
    body: string;
    read_at: string | null;
    created_at: string;
};

const kinds: Record<string, string> = {
    'ticket.created': 'Tiket baru',
    'ticket.assigned': 'Penugasan',
    'ticket.status_changed': 'Perubahan status',
    'ticket.public_reply': 'Balasan publik',
    'ticket.internal_note': 'Catatan internal',
};

export default function Index({ notifications, unread }: { notifications: Paginated<Notification>; unread: boolean }) {
    return (
        <AppLayout title="Notifikasi">
            <h1 className="text-2xl font-semibold">Notifikasi</h1>
            <p className="mt-2 text-sm text-slate-600">
                Perkembangan tiket yang dapat Anda akses. Notifikasi terbaru tampil lebih dahulu.
            </p>
            <div className="mt-6 flex flex-wrap gap-3" aria-label="Filter notifikasi">
                <Link
                    href="/notifications"
                    aria-current={!unread ? 'page' : undefined}
                    className={`rounded-lg border px-4 py-2 text-sm ${!unread ? 'border-indigo-600 bg-indigo-600 text-white' : 'border-slate-300 bg-white'}`}
                >
                    Semua
                </Link>
                <Link
                    href="/notifications?unread=true"
                    aria-current={unread ? 'page' : undefined}
                    className={`rounded-lg border px-4 py-2 text-sm ${unread ? 'border-indigo-600 bg-indigo-600 text-white' : 'border-slate-300 bg-white'}`}
                >
                    Belum dibaca
                </Link>
            </div>
            <p className="mt-4 text-sm text-slate-600">
                {notifications.total.toLocaleString('id-ID')} notifikasi{unread ? ' belum dibaca' : ''}
            </p>
            {notifications.data.length === 0 ? (
                <div className="mt-4 rounded-xl border border-slate-200 bg-white p-8 text-center text-slate-600">
                    {unread ? 'Semua notifikasi sudah dibaca.' : 'Belum ada notifikasi yang dapat ditampilkan.'}
                </div>
            ) : (
                <ul className="mt-4 space-y-3">
                    {notifications.data.map((notification) => (
                        <li
                            key={notification.id}
                            className={`rounded-xl border p-5 ${notification.read_at ? 'border-slate-200 bg-white' : 'border-indigo-200 bg-indigo-50'}`}
                        >
                            <div className="flex flex-wrap items-center gap-2 text-xs">
                                <span className="font-medium text-indigo-800">
                                    {kinds[notification.kind] ?? 'Perkembangan tiket'}
                                </span>
                                {!notification.read_at && (
                                    <span className="rounded-full bg-indigo-700 px-2 py-1 font-semibold text-white">
                                        Belum dibaca
                                    </span>
                                )}
                                <time dateTime={notification.created_at} className="text-slate-600">
                                    {ticketDate(notification.created_at)} WIB
                                </time>
                            </div>
                            <h2 className="mt-2 font-semibold">{notification.title}</h2>
                            <p className="mt-2 text-sm text-slate-700">{notification.body}</p>
                            <div className="mt-4 flex flex-wrap items-center gap-4">
                                <Link
                                    href={`/tickets/${notification.ticket_id}`}
                                    className="text-sm font-medium text-indigo-700 hover:underline"
                                >
                                    Buka tiket
                                </Link>
                                {!notification.read_at && (
                                    <Form
                                        action={`/notifications/${notification.id}`}
                                        method="put"
                                        options={{ preserveScroll: true }}
                                    >
                                        {({ processing }) => (
                                            <button
                                                disabled={processing}
                                                className="rounded-lg border border-slate-300 bg-white px-3 py-2 text-sm disabled:opacity-60"
                                            >
                                                {processing ? 'Menyimpan...' : 'Tandai sudah dibaca'}
                                            </button>
                                        )}
                                    </Form>
                                )}
                            </div>
                        </li>
                    ))}
                </ul>
            )}
            <Pagination links={notifications.links} label="Halaman notifikasi" />
        </AppLayout>
    );
}
