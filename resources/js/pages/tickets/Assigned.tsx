import { Link } from '@inertiajs/react';
import { PriorityBadge, StatusBadge, ticketDate } from '../../components/TicketMeta';
import type { TicketSummary } from '../../components/TicketMeta';
import AppLayout from '../../layouts/AppLayout';

interface AssignedTicket extends TicketSummary {
    requester: { name: string };
    assignee: { name: string } | null;
    updated_at: string;
}

interface Props {
    tickets: { data: AssignedTicket[]; total: number; links: { url: string | null; label: string; active: boolean }[] };
}

export default function Assigned({ tickets }: Props) {
    return (
        <AppLayout title="Tiket Ditugaskan">
            <div className="mb-6">
                <h1 className="text-2xl font-semibold">Tiket Ditugaskan</h1>
                <p className="mt-2 text-sm text-slate-600">
                    Tiket Assigned, In Progress, Pending, Resolved, dan Reopened. Total {tickets.total} tiket.
                </p>
            </div>
            <div className="overflow-x-auto rounded-xl border border-slate-200 bg-white">
                <table className="w-full text-left text-sm">
                    <thead className="border-b border-slate-200 bg-slate-50 text-slate-600">
                        <tr>
                            <th className="px-5 py-4 font-medium">Tiket</th>
                            <th className="px-5 py-4 font-medium">Pelapor</th>
                            <th className="px-5 py-4 font-medium">Petugas</th>
                            <th className="px-5 py-4 font-medium">Prioritas</th>
                            <th className="px-5 py-4 font-medium">Status</th>
                            <th className="px-5 py-4 font-medium">Diperbarui (WIB)</th>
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
                                <td className="px-5 py-4">{ticket.assignee?.name ?? 'Belum ditugaskan'}</td>
                                <td className="px-5 py-4">
                                    <PriorityBadge priority={ticket.priority} />
                                </td>
                                <td className="px-5 py-4">
                                    <StatusBadge status={ticket.status} />
                                </td>
                                <td className="whitespace-nowrap px-5 py-4 text-slate-500">
                                    {ticketDate(ticket.updated_at)}
                                </td>
                            </tr>
                        ))}
                        {tickets.data.length === 0 && (
                            <tr>
                                <td colSpan={6} className="px-5 py-12 text-center text-slate-500">
                                    Belum ada tiket yang ditugaskan.
                                </td>
                            </tr>
                        )}
                    </tbody>
                </table>
            </div>
            <nav aria-label="Halaman tiket ditugaskan" className="mt-6 flex flex-wrap gap-2">
                {tickets.links.map((link, index) => {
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
        </AppLayout>
    );
}
