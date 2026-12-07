import { Form, Link } from '@inertiajs/react';
import { PriorityBadge, StatusBadge, priorityLabels, statusLabels, ticketDate } from '../../components/TicketMeta';
import type { TicketCategoryOption, TicketPriority, TicketStatus, TicketSummary } from '../../components/TicketMeta';
import AppLayout from '../../layouts/AppLayout';

interface Props {
    tickets: { data: TicketSummary[]; total: number; links: { url: string | null; label: string; active: boolean }[] };
    categories: TicketCategoryOption[];
    priorities: TicketPriority[];
    statuses: TicketStatus[];
    filters: {
        search: string;
        priority: TicketPriority | null;
        status: TicketStatus | null;
        category_id: number | null;
        sort: 'newest' | 'oldest';
    };
}

export default function Index({ tickets, categories, priorities, statuses, filters }: Props) {
    const filtered =
        !!filters.search ||
        !!filters.status ||
        !!filters.priority ||
        filters.category_id !== null ||
        filters.sort !== 'newest';
    const fieldClass =
        'mt-2 block w-full rounded-lg border border-slate-300 bg-white px-3 py-2 outline-none focus:ring-2 focus:ring-indigo-200';
    return (
        <AppLayout title="Tiket Saya">
            <div className="flex flex-wrap items-center justify-between gap-4">
                <div>
                    <h1 className="text-2xl font-semibold">Tiket Saya</h1>
                    <p className="mt-2 text-sm text-slate-600">
                        Pantau permintaan bantuan yang Anda buat. Total {tickets.total} tiket.
                    </p>
                </div>
                <Link
                    href="/tickets/create"
                    className="rounded-lg bg-indigo-600 px-4 py-2.5 text-sm font-semibold text-white hover:bg-indigo-700"
                >
                    Buat tiket
                </Link>
            </div>
            <Form
                key={JSON.stringify(filters)}
                action="/tickets"
                method="get"
                className="my-6 flex flex-wrap items-end gap-3"
            >
                {({ processing }) => (
                    <>
                        <div className="w-full sm:w-64">
                            <label htmlFor="search" className="text-sm font-medium">
                                Cari nomor atau judul
                            </label>
                            <input
                                id="search"
                                name="search"
                                type="search"
                                maxLength={200}
                                defaultValue={filters.search}
                                className={fieldClass}
                            />
                        </div>
                        <div>
                            <label htmlFor="status" className="text-sm font-medium">
                                Status
                            </label>
                            <select
                                id="status"
                                name="status"
                                defaultValue={filters.status ?? ''}
                                className={fieldClass}
                            >
                                <option value="">Semua status</option>
                                {statuses.map((status) => (
                                    <option key={status} value={status}>
                                        {statusLabels[status]}
                                    </option>
                                ))}
                            </select>
                        </div>
                        <div>
                            <label htmlFor="priority" className="text-sm font-medium">
                                Prioritas
                            </label>
                            <select
                                id="priority"
                                name="priority"
                                defaultValue={filters.priority ?? ''}
                                className={fieldClass}
                            >
                                <option value="">Semua prioritas</option>
                                {priorities.map((priority) => (
                                    <option key={priority} value={priority}>
                                        {priorityLabels[priority]}
                                    </option>
                                ))}
                            </select>
                        </div>
                        <div>
                            <label htmlFor="category_id" className="text-sm font-medium">
                                Kategori
                            </label>
                            <select
                                id="category_id"
                                name="category_id"
                                defaultValue={filters.category_id ?? ''}
                                className={fieldClass}
                            >
                                <option value="">Semua kategori</option>
                                {categories.map((category) => (
                                    <option key={category.id} value={category.id}>
                                        {category.name}
                                        {category.is_active ? '' : ' (nonaktif)'}
                                    </option>
                                ))}
                            </select>
                        </div>
                        <div>
                            <label htmlFor="sort" className="text-sm font-medium">
                                Urutan
                            </label>
                            <select id="sort" name="sort" defaultValue={filters.sort} className={fieldClass}>
                                <option value="newest">Terbaru</option>
                                <option value="oldest">Terlama</option>
                            </select>
                        </div>
                        <button
                            disabled={processing}
                            className="rounded-lg border border-slate-300 bg-white px-4 py-2 text-sm font-medium disabled:opacity-60"
                        >
                            Terapkan
                        </button>
                        {filtered && (
                            <Link href="/tickets" className="px-2 py-2 text-sm text-indigo-600">
                                Reset
                            </Link>
                        )}
                    </>
                )}
            </Form>
            <div className="overflow-x-auto rounded-xl border border-slate-200 bg-white">
                <table className="w-full text-left text-sm">
                    <thead className="border-b border-slate-200 bg-slate-50 text-slate-600">
                        <tr>
                            <th className="px-5 py-4 font-medium">Tiket</th>
                            <th className="px-5 py-4 font-medium">Kategori</th>
                            <th className="px-5 py-4 font-medium">Status</th>
                            <th className="px-5 py-4 font-medium">Prioritas</th>
                            <th className="px-5 py-4 font-medium">Dibuat (WIB)</th>
                        </tr>
                    </thead>
                    <tbody className="divide-y divide-slate-100">
                        {tickets.data.map((ticket) => (
                            <tr key={ticket.id}>
                                <td className="min-w-72 px-5 py-4">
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
                                <td className="px-5 py-4">{ticket.category.name}</td>
                                <td className="px-5 py-4">
                                    <StatusBadge status={ticket.status} />
                                </td>
                                <td className="px-5 py-4">
                                    <PriorityBadge priority={ticket.priority} />
                                </td>
                                <td className="whitespace-nowrap px-5 py-4 text-slate-500">
                                    {ticketDate(ticket.created_at)}
                                </td>
                            </tr>
                        ))}
                        {tickets.data.length === 0 && (
                            <tr>
                                <td colSpan={5} className="px-5 py-12 text-center text-slate-500">
                                    {filtered ? (
                                        'Tidak ada tiket yang cocok. Ubah filter atau reset pencarian.'
                                    ) : (
                                        <>
                                            <p>Belum ada tiket bantuan.</p>
                                            <Link
                                                href="/tickets/create"
                                                className="mt-2 inline-block font-medium text-indigo-600 hover:underline"
                                            >
                                                Buat tiket pertama Anda
                                            </Link>
                                        </>
                                    )}
                                </td>
                            </tr>
                        )}
                    </tbody>
                </table>
            </div>
            <nav aria-label="Halaman tiket" className="mt-6 flex flex-wrap gap-2">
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
