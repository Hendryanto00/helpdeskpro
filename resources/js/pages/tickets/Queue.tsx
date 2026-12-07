import { Form, Link } from '@inertiajs/react';
import { PriorityBadge, ticketDate } from '../../components/TicketMeta';
import type { TicketSummary } from '../../components/TicketMeta';
import AppLayout from '../../layouts/AppLayout';

interface QueueTicket extends TicketSummary {
    requester: { name: string };
}

interface Props {
    tickets: { data: QueueTicket[]; total: number; links: { url: string | null; label: string; active: boolean }[] };
    assignees: { id: number; name: string }[];
    can_assign: boolean;
    can_claim: boolean;
}

function Pagination({ links }: { links: Props['tickets']['links'] }) {
    return (
        <nav aria-label="Halaman antrean tiket" className="mt-6 flex flex-wrap gap-2">
            {links.map((link, index) => {
                const label = link.label
                    .replace('&laquo; Previous', 'Sebelumnya')
                    .replace('Next &raquo;', 'Berikutnya');
                return link.url ? (
                    <Link
                        key={index}
                        href={link.url}
                        aria-current={link.active ? 'page' : undefined}
                        className={`rounded-lg border px-3 py-2 text-sm ${link.active ? 'border-indigo-600 bg-indigo-600 text-white' : 'border-slate-300 bg-white text-slate-700 hover:bg-slate-100'}`}
                    >
                        {label}
                    </Link>
                ) : (
                    <span key={index} className="px-3 py-2 text-sm text-slate-400">
                        {label}
                    </span>
                );
            })}
        </nav>
    );
}

export default function Queue({ tickets, assignees, can_assign, can_claim }: Props) {
    return (
        <AppLayout title="Antrean Tiket">
            <div className="mb-6">
                <h1 className="text-2xl font-semibold">Antrean Tiket</h1>
                <p className="mt-2 text-sm text-slate-600">
                    Tiket berstatus Open yang menunggu penugasan. Total {tickets.total} tiket.
                </p>
            </div>
            <div className="overflow-x-auto rounded-xl border border-slate-200 bg-white">
                <table className="w-full text-left text-sm">
                    <thead className="border-b border-slate-200 bg-slate-50 text-slate-600">
                        <tr>
                            <th className="px-5 py-4 font-medium">Tiket</th>
                            <th className="px-5 py-4 font-medium">Pelapor</th>
                            <th className="px-5 py-4 font-medium">Kategori</th>
                            <th className="px-5 py-4 font-medium">Prioritas</th>
                            <th className="px-5 py-4 font-medium">Dibuat (WIB)</th>
                            <th className="px-5 py-4 font-medium">Tindakan</th>
                        </tr>
                    </thead>
                    <tbody className="divide-y divide-slate-100">
                        {tickets.data.map((ticket) => (
                            <tr key={ticket.id}>
                                <td className="min-w-64 px-5 py-4">
                                    <Link
                                        href={`/tickets/${ticket.id}`}
                                        className="font-medium text-indigo-600 hover:underline"
                                    >
                                        {ticket.subject}
                                    </Link>
                                    <p className="mt-1 break-all font-mono text-xs text-slate-500">
                                        {ticket.ticket_number}
                                    </p>
                                </td>
                                <td className="px-5 py-4">{ticket.requester.name}</td>
                                <td className="px-5 py-4">{ticket.category.name}</td>
                                <td className="px-5 py-4">
                                    <PriorityBadge priority={ticket.priority} />
                                </td>
                                <td className="whitespace-nowrap px-5 py-4 text-slate-500">
                                    {ticketDate(ticket.created_at)}
                                </td>
                                <td className="min-w-52 px-5 py-4">
                                    {can_assign && (
                                        <Form
                                            action={`/tickets/${ticket.id}/assignments`}
                                            method="post"
                                            className="flex items-center gap-2"
                                        >
                                            {({ processing }) => (
                                                <>
                                                    <label htmlFor={`assignee-${ticket.id}`} className="sr-only">
                                                        Petugas untuk tiket {ticket.ticket_number}
                                                    </label>
                                                    <select
                                                        id={`assignee-${ticket.id}`}
                                                        name="assignee_id"
                                                        required
                                                        defaultValue=""
                                                        disabled={assignees.length === 0 || processing}
                                                        className="min-w-28 rounded-lg border border-slate-300 bg-white px-2 py-2"
                                                    >
                                                        <option value="" disabled>
                                                            Pilih petugas
                                                        </option>
                                                        {assignees.map((assignee) => (
                                                            <option key={assignee.id} value={assignee.id}>
                                                                {assignee.name}
                                                            </option>
                                                        ))}
                                                    </select>
                                                    <button
                                                        disabled={assignees.length === 0 || processing}
                                                        className="rounded-lg bg-indigo-600 px-3 py-2 font-medium text-white disabled:opacity-60"
                                                    >
                                                        Tetapkan
                                                    </button>
                                                </>
                                            )}
                                        </Form>
                                    )}
                                    {can_claim && (
                                        <Form action={`/tickets/${ticket.id}/claim`} method="post">
                                            {({ processing }) => (
                                                <button
                                                    disabled={processing}
                                                    className="rounded-lg bg-indigo-600 px-3 py-2 font-medium text-white disabled:opacity-60"
                                                >
                                                    Ambil tiket
                                                </button>
                                            )}
                                        </Form>
                                    )}
                                    {can_assign && assignees.length === 0 && (
                                        <p className="mt-2 text-xs text-slate-500">
                                            Belum ada petugas IT Support aktif.
                                        </p>
                                    )}
                                </td>
                            </tr>
                        ))}
                        {tickets.data.length === 0 && (
                            <tr>
                                <td colSpan={6} className="px-5 py-12 text-center text-slate-500">
                                    Tidak ada tiket Open dalam antrean.
                                </td>
                            </tr>
                        )}
                    </tbody>
                </table>
            </div>
            <Pagination links={tickets.links} />
        </AppLayout>
    );
}
