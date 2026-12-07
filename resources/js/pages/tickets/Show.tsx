import { Link } from '@inertiajs/react';
import { PriorityBadge, StatusBadge, statusLabels, ticketDate } from '../../components/TicketMeta';
import type { TicketCategoryOption, TicketStatus, TicketSummary } from '../../components/TicketMeta';
import AppLayout from '../../layouts/AppLayout';

interface Props {
    ticket: Omit<TicketSummary, 'category'> & { description: string; assignee_id: number | null };
    category: TicketCategoryOption;
    requester_name: string;
    assignee_name: string | null;
    back_url: string;
    back_label: string;
    histories: {
        id: number;
        old_status: TicketStatus | null;
        new_status: TicketStatus;
        note: string | null;
        created_at: string;
    }[];
    assignment_histories: {
        id: number;
        created_at: string;
        assignee: { name: string };
        assigned_by: { name: string };
    }[];
}

export default function Show({
    ticket,
    category,
    requester_name,
    assignee_name,
    back_url,
    back_label,
    histories,
    assignment_histories,
}: Props) {
    return (
        <AppLayout title={`Tiket ${ticket.ticket_number}`}>
            <Link href={back_url} className="text-sm font-medium text-indigo-600 hover:underline">
                {back_label}
            </Link>
            <p className="mt-5 break-all font-mono text-sm text-slate-500">{ticket.ticket_number}</p>
            <h1 className="mt-2 break-words text-2xl font-semibold">{ticket.subject}</h1>
            <div className="mt-4 flex gap-2">
                <StatusBadge status={ticket.status} />
                <PriorityBadge priority={ticket.priority} />
            </div>
            <div className="mt-6 grid gap-6 lg:grid-cols-3">
                <section
                    aria-labelledby="description-title"
                    className="rounded-xl border border-slate-200 bg-white p-6 lg:col-span-2"
                >
                    <h2 id="description-title" className="font-semibold">
                        Deskripsi masalah
                    </h2>
                    <p className="mt-4 whitespace-pre-wrap break-words text-sm leading-7 text-slate-700">
                        {ticket.description}
                    </p>
                </section>
                <section aria-labelledby="summary-title" className="rounded-xl border border-slate-200 bg-white p-6">
                    <h2 id="summary-title" className="font-semibold">
                        Ringkasan tiket
                    </h2>
                    <dl className="mt-4 flex flex-col gap-5 text-sm">
                        <div>
                            <dt className="text-slate-500">Pelapor</dt>
                            <dd className="mt-1 break-words font-medium">{requester_name}</dd>
                        </div>
                        <div>
                            <dt className="text-slate-500">Kategori</dt>
                            <dd className="mt-1 font-medium">
                                {category.name}
                                {category.is_active ? '' : ' (nonaktif)'}
                            </dd>
                        </div>
                        <div>
                            <dt className="text-slate-500">Dibuat (WIB)</dt>
                            <dd className="mt-1 font-medium">{ticketDate(ticket.created_at)}</dd>
                        </div>
                        <div>
                            <dt className="text-slate-500">Petugas</dt>
                            <dd className="mt-1 font-medium">{assignee_name ?? 'Belum ditugaskan'}</dd>
                        </div>
                    </dl>
                </section>
            </div>
            <section aria-labelledby="history-title" className="mt-6 rounded-xl border border-slate-200 bg-white p-6">
                <h2 id="history-title" className="font-semibold">
                    Riwayat status
                </h2>
                <ol className="mt-5 flex flex-col gap-5">
                    {histories.map((history) => (
                        <li key={history.id} className="border-l-2 border-indigo-200 pl-4">
                            <p className="text-sm font-medium">
                                {history.old_status
                                    ? `${statusLabels[history.old_status]} → ${statusLabels[history.new_status]}`
                                    : `Tiket dibuat — ${statusLabels[history.new_status]}`}
                            </p>
                            {history.note && (
                                <p className="mt-1 whitespace-pre-wrap break-words text-sm text-slate-600">
                                    {history.note}
                                </p>
                            )}
                            <p className="mt-2 text-xs text-slate-500">{ticketDate(history.created_at)} WIB</p>
                        </li>
                    ))}
                </ol>
            </section>
            {assignment_histories.length > 0 && (
                <section
                    aria-labelledby="assignment-history-title"
                    className="mt-6 rounded-xl border border-slate-200 bg-white p-6"
                >
                    <h2 id="assignment-history-title" className="font-semibold">
                        Riwayat penugasan
                    </h2>
                    <ol className="mt-5 flex flex-col gap-5">
                        {assignment_histories.map((history) => (
                            <li key={history.id} className="border-l-2 border-indigo-200 pl-4">
                                <p className="text-sm font-medium">Petugas: {history.assignee.name}</p>
                                <p className="mt-1 text-sm text-slate-600">
                                    Ditugaskan oleh: {history.assigned_by.name}
                                </p>
                                <p className="mt-2 text-xs text-slate-500">{ticketDate(history.created_at)} WIB</p>
                            </li>
                        ))}
                    </ol>
                </section>
            )}
        </AppLayout>
    );
}
