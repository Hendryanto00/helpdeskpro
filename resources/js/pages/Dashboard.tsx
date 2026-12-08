import { YourRole } from '../components/RoleGuide';
import { Form, Link } from '@inertiajs/react';
import AppLayout from '../layouts/AppLayout';
import {
    PriorityBadge,
    StatusBadge,
    priorityLabels,
    statusLabels,
    ticketDate,
    type TicketPriority,
    type TicketStatus,
} from '../components/TicketMeta';
import { assetStatusLabels, conditionLabels } from '../components/AssetMeta';

type Counts = Record<string, number>;
type RecentTicket = {
    id: number;
    ticket_number: string;
    subject: string;
    status: TicketStatus;
    priority: TicketPriority;
    created_at: string;
};
type Props = {
    name: string;
    ticket_scope: 'own' | 'support' | 'all';
    filters: { start_date: string | null; end_date: string | null };
    tickets: {
        total: number;
        by_status: Counts;
        by_priority: Counts;
        recent: RecentTicket[];
        attention: RecentTicket[];
    };
    assets: {
        total: number;
        by_status: Counts;
        by_condition: Counts;
        by_category: Counts;
    } | null;
};

const scopeLabels = {
    own: 'Tiket milik Anda',
    support: 'Tiket milik Anda, antrean Open, dan tiket yang ditugaskan kepada Anda',
    all: 'Seluruh tiket tim',
};
const number = (value: number) => value.toLocaleString('id-ID');

function Breakdown({ title, counts, labels }: { title: string; counts: Counts; labels?: Record<string, string> }) {
    const entries = Object.entries(labels ?? counts);
    const total = Object.values(counts).reduce((sum, count) => sum + count, 0);
    return (
        <section className="rounded-xl border border-slate-200 bg-white p-5">
            <h3 className="font-semibold">{title}</h3>
            {entries.length === 0 ? (
                <p className="mt-4 text-sm text-slate-500">Belum ada data pada periode ini.</p>
            ) : (
                <dl className="mt-4 space-y-4">
                    {entries.map(([key, label]) => {
                        const count = counts[key] ?? 0;
                        return (
                            <div key={key}>
                                <div className="flex items-center justify-between gap-4 text-sm">
                                    <dt>{labels ? label : key}</dt>
                                    <dd className="font-semibold tabular-nums">{number(count)}</dd>
                                </div>
                                <div
                                    aria-hidden="true"
                                    className="mt-2 h-1.5 overflow-hidden rounded-full bg-slate-100"
                                >
                                    <div
                                        className="h-full rounded-full bg-indigo-500"
                                        style={{ width: `${total ? (count / total) * 100 : 0}%` }}
                                    />
                                </div>
                            </div>
                        );
                    })}
                </dl>
            )}
        </section>
    );
}

function TicketList({ title, tickets, empty }: { title: string; tickets: RecentTicket[]; empty: string }) {
    return (
        <section className="rounded-xl border border-slate-200 bg-white p-5">
            <h3 className="font-semibold">{title}</h3>
            {tickets.length === 0 ? (
                <p className="mt-4 text-sm text-slate-500">{empty}</p>
            ) : (
                <ul className="mt-2 divide-y divide-slate-100">
                    {tickets.map((ticket) => (
                        <li key={ticket.id} className="py-4">
                            <Link
                                href={`/tickets/${ticket.id}`}
                                className="font-medium text-indigo-700 hover:underline"
                            >
                                <span className="block text-xs">{ticket.ticket_number}</span>
                                <span className="mt-1 block break-words">{ticket.subject}</span>
                            </Link>
                            <div className="mt-2 flex flex-wrap items-center gap-2">
                                <StatusBadge status={ticket.status} />
                                <PriorityBadge priority={ticket.priority} />
                                <time dateTime={ticket.created_at} className="text-xs text-slate-500">
                                    {ticketDate(ticket.created_at)} WIB
                                </time>
                            </div>
                        </li>
                    ))}
                </ul>
            )}
        </section>
    );
}

export default function Dashboard({ name, ticket_scope, filters, tickets, assets }: Props) {
    return (
        <AppLayout title="Dashboard dan Laporan">
            <div className="flex flex-wrap items-start justify-between gap-4">
                <div>
                    <h1 className="text-2xl font-semibold">Dashboard dan Laporan</h1>
                    <p className="mt-2 text-slate-600">Selamat datang, {name}.</p>
                </div>
                <Link
                    href="/tickets/create"
                    className="rounded-lg bg-indigo-600 px-5 py-2.5 text-sm font-semibold text-white hover:bg-indigo-700"
                >
                    Buat tiket
                </Link>
            </div>

            <YourRole />

            <section aria-labelledby="period-title" className="mt-6 rounded-xl border border-slate-200 bg-white p-5">
                <h2 id="period-title" className="font-semibold">
                    Periode laporan
                </h2>
                <p id="period-help" className="mt-2 text-sm text-slate-600">
                    Filter berdasarkan tanggal pembuatan tiket dan pencatatan aset dalam WIB, termasuk tanggal akhir.
                    Status dan kondisi mengikuti data saat ini. Kosongkan tanggal untuk menampilkan seluruh periode.
                </p>
                <Form action="/dashboard" method="get" options={{ preserveScroll: true }}>
                    {({ errors, processing }) => (
                        <div className="mt-4 flex flex-wrap items-start gap-4">
                            <div>
                                <label htmlFor="start-date" className="block text-sm font-medium">
                                    Tanggal awal
                                </label>
                                <input
                                    id="start-date"
                                    name="start_date"
                                    type="date"
                                    min="0001-01-01"
                                    max="9998-12-31"
                                    defaultValue={filters.start_date ?? ''}
                                    aria-describedby={errors.start_date ? 'start-error' : 'period-help'}
                                    aria-invalid={!!errors.start_date}
                                    className="mt-1 rounded-lg border border-slate-300 px-3 py-2"
                                />
                                {errors.start_date && (
                                    <p id="start-error" role="alert" className="mt-1 text-sm text-red-700">
                                        {errors.start_date}
                                    </p>
                                )}
                            </div>
                            <div>
                                <label htmlFor="end-date" className="block text-sm font-medium">
                                    Tanggal akhir
                                </label>
                                <input
                                    id="end-date"
                                    name="end_date"
                                    type="date"
                                    min="0001-01-01"
                                    max="9998-12-31"
                                    defaultValue={filters.end_date ?? ''}
                                    aria-describedby={errors.end_date ? 'end-error' : 'period-help'}
                                    aria-invalid={!!errors.end_date}
                                    className="mt-1 rounded-lg border border-slate-300 px-3 py-2"
                                />
                                {errors.end_date && (
                                    <p id="end-error" role="alert" className="mt-1 text-sm text-red-700">
                                        {errors.end_date}
                                    </p>
                                )}
                            </div>
                            <button
                                disabled={processing}
                                className="mt-6 rounded-lg bg-indigo-600 px-4 py-2 text-sm font-semibold text-white hover:bg-indigo-700 disabled:opacity-60"
                            >
                                {processing ? 'Memuat...' : 'Terapkan'}
                            </button>
                            <Link
                                href="/dashboard"
                                className="mt-6 rounded-lg border border-slate-300 px-4 py-2 text-sm"
                            >
                                Reset
                            </Link>
                        </div>
                    )}
                </Form>
                <p className="mt-4 text-sm font-medium text-slate-700" aria-live="polite">
                    Periode aktif: {filters.start_date || 'Sejak awal'} sampai {filters.end_date || 'sekarang'} (WIB)
                </p>
            </section>

            <section aria-labelledby="ticket-title" className="mt-8">
                <h2 id="ticket-title" className="text-xl font-semibold">
                    Ringkasan tiket
                </h2>
                <p className="mt-2 text-sm text-slate-600">{scopeLabels[ticket_scope]}.</p>
                <div className="mt-4 rounded-xl bg-indigo-700 p-5 text-white">
                    <p className="text-sm">Total tiket dalam cakupan Anda</p>
                    <p className="mt-1 text-3xl font-semibold tabular-nums">{number(tickets.total)}</p>
                    {tickets.total === 0 && <p className="mt-2 text-sm">Belum ada tiket pada periode ini.</p>}
                </div>
                <div className="mt-4 grid gap-4 md:grid-cols-2">
                    <Breakdown title="Berdasarkan status" counts={tickets.by_status} labels={statusLabels} />
                    <Breakdown title="Berdasarkan prioritas" counts={tickets.by_priority} labels={priorityLabels} />
                    <TicketList
                        title="5 tiket terbaru"
                        tickets={tickets.recent}
                        empty="Belum ada tiket pada periode ini."
                    />
                    <TicketList
                        title="Perlu perhatian"
                        tickets={tickets.attention}
                        empty="Tidak ada tiket High/Urgent yang belum selesai pada periode ini."
                    />
                </div>
                <p className="mt-3 text-xs text-slate-500">
                    Perlu perhatian: maksimal 5 tiket High/Urgent terbaru dengan status selain Resolved dan Closed.
                </p>
            </section>

            {assets && (
                <section aria-labelledby="asset-title" className="mt-8">
                    <div className="flex flex-wrap items-center justify-between gap-3">
                        <h2 id="asset-title" className="text-xl font-semibold">
                            Ringkasan aset
                        </h2>
                        <Link href="/assets" className="text-sm font-medium text-indigo-700 hover:underline">
                            Lihat data aset
                        </Link>
                    </div>
                    <div className="mt-4 rounded-xl border border-slate-200 bg-white p-5">
                        <p className="text-sm text-slate-600">Total aset dicatat pada periode ini, termasuk arsip</p>
                        <p className="mt-1 text-3xl font-semibold tabular-nums">{number(assets.total)}</p>
                    </div>
                    <div className="mt-4 grid gap-4 md:grid-cols-3">
                        <Breakdown title="Status aset" counts={assets.by_status} labels={assetStatusLabels} />
                        <Breakdown title="Kondisi aset" counts={assets.by_condition} labels={conditionLabels} />
                        <Breakdown title="Kategori aset" counts={assets.by_category} />
                    </div>
                </section>
            )}
        </AppLayout>
    );
}
