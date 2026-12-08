import { Form, Link } from '@inertiajs/react';
import AppLayout from '../../layouts/AppLayout';
import Pagination from '../../components/Pagination';
import AuditChanges, { auditActions } from '../../components/AuditChanges';
import { ticketDate } from '../../components/TicketMeta';
import type { Paginated } from '../../types/assets';

type ActivityLog = {
    id: number;
    user_id: number | null;
    actor_name: string | null;
    action: string;
    subject_type: string;
    subject_id: number;
    properties: unknown;
    created_at: string;
};
type Filters = { action: string; subject_type: string; user_id: number | null; subject_id: number | null };
const subjects: Record<string, string> = {
    ticket: 'Tiket',
    user: 'Pengguna',
    asset: 'Aset',
    ticket_category: 'Kategori tiket',
    asset_category: 'Kategori aset',
    location: 'Lokasi',
};

export default function Index({
    logs,
    filters,
    role_names,
}: {
    logs: Paginated<ActivityLog>;
    filters: Filters;
    role_names: Record<string, string>;
}) {
    return (
        <AppLayout title="Audit Aktivitas">
            <h1 className="text-2xl font-semibold">Audit Aktivitas</h1>
            <p className="mt-2 text-sm text-slate-600">
                Telusuri aktor, waktu, objek, dan rincian perubahan. Catatan audit hanya dapat dibaca.
            </p>
            <Form action="/activity-logs" method="get" options={{ preserveScroll: true }}>
                {({ processing }) => (
                    <div className="mt-6 flex flex-wrap items-end gap-4 rounded-xl border border-slate-200 bg-white p-5">
                        <div>
                            <label htmlFor="audit-action" className="block text-sm font-medium">
                                Aksi
                            </label>
                            <input
                                id="audit-action"
                                name="action"
                                defaultValue={filters.action}
                                maxLength={100}
                                placeholder="Cari aksi, misalnya ticket.created"
                                className="mt-1 w-full rounded-lg border border-slate-300 px-3 py-2"
                            />
                        </div>
                        <div>
                            <label htmlFor="audit-subject" className="block text-sm font-medium">
                                Jenis objek
                            </label>
                            <select
                                id="audit-subject"
                                name="subject_type"
                                defaultValue={filters.subject_type}
                                className="mt-1 w-full rounded-lg border border-slate-300 px-3 py-2"
                            >
                                <option value="">Semua objek</option>
                                {Object.entries(subjects).map(([key, label]) => (
                                    <option key={key} value={key}>
                                        {label}
                                    </option>
                                ))}
                            </select>
                        </div>
                        <div>
                            <label htmlFor="audit-user" className="block text-sm font-medium">
                                ID aktor
                            </label>
                            <input
                                id="audit-user"
                                name="user_id"
                                type="number"
                                min="1"
                                step="1"
                                defaultValue={filters.user_id ?? ''}
                                className="mt-1 w-32 rounded-lg border border-slate-300 px-3 py-2"
                            />
                        </div>
                        <div>
                            <label htmlFor="audit-id" className="block text-sm font-medium">
                                ID objek
                            </label>
                            <input
                                id="audit-id"
                                name="subject_id"
                                type="number"
                                min="1"
                                step="1"
                                defaultValue={filters.subject_id ?? ''}
                                className="mt-1 w-32 rounded-lg border border-slate-300 px-3 py-2"
                            />
                        </div>
                        <button
                            disabled={processing}
                            className="rounded-lg bg-indigo-600 px-4 py-2 text-sm font-semibold text-white disabled:opacity-60"
                        >
                            {processing ? 'Memuat...' : 'Terapkan'}
                        </button>
                        <Link href="/activity-logs" className="rounded-lg border border-slate-300 px-4 py-2 text-sm">
                            Reset
                        </Link>
                    </div>
                )}
            </Form>
            <p className="mt-4 text-sm text-slate-600">{logs.total.toLocaleString('id-ID')} aktivitas ditemukan</p>
            {logs.data.length === 0 ? (
                <p className="mt-4 rounded-xl border border-slate-200 bg-white p-8 text-center text-slate-600">
                    Tidak ada aktivitas yang sesuai filter.
                </p>
            ) : (
                <ul className="mt-4 space-y-3">
                    {logs.data.map((log) => (
                        <li key={log.id} className="min-w-0 rounded-xl border border-slate-200 bg-white p-5">
                            <div className="flex flex-wrap items-start justify-between gap-3">
                                <h2 className="wrap-break-words font-semibold">
                                    {auditActions[log.action] ?? log.action.replaceAll('_', ' ').replaceAll('.', ' / ')}
                                </h2>
                                <time dateTime={log.created_at} className="text-xs text-slate-500">
                                    {ticketDate(log.created_at)} WIB
                                </time>
                            </div>
                            <dl className="mt-3 flex flex-wrap gap-x-6 gap-y-2 text-sm">
                                <div>
                                    <dt className="inline text-slate-500">Aktor: </dt>
                                    <dd className="inline">
                                        {log.actor_name ?? 'Sistem / pengguna dihapus'}
                                        {log.user_id !== null ? ` (#${log.user_id})` : ''}
                                    </dd>
                                </div>
                                <div>
                                    <dt className="inline text-slate-500">Objek: </dt>
                                    <dd className="inline">
                                        {subjects[log.subject_type] ?? log.subject_type} #{log.subject_id}
                                    </dd>
                                </div>
                                <div>
                                    <dt className="inline text-slate-500">ID log: </dt>
                                    <dd className="inline">{log.id}</dd>
                                </div>
                            </dl>
                            <details className="mt-4">
                                <summary className="cursor-pointer text-sm font-medium text-indigo-700">
                                    Rincian perubahan
                                </summary>
                                <AuditChanges
                                    properties={log.properties}
                                    roleNames={role_names}
                                    subject={log.subject_type}
                                />
                            </details>
                        </li>
                    ))}
                </ul>
            )}
            <Pagination links={logs.links} label="Halaman audit aktivitas" />
        </AppLayout>
    );
}
