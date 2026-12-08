import { Form, Link } from '@inertiajs/react';
import { assetDate, AssetStatusBadge, conditionLabels } from '../../components/AssetMeta';
import Pagination from '../../components/Pagination';
import AppLayout from '../../layouts/AppLayout';
import type { Asset, AssetUserOption, LocationOption, Paginated } from '../../types/assets';

interface AssetHistoryEntry {
    id: number;
    event_type: string;
    old_value: Record<string, unknown> | null;
    new_value: Record<string, unknown> | null;
    notes: string | null;
    actor_name: string | null;
    created_at: string;
}

interface AssignmentEntry {
    id: number;
    user_id: number;
    user_name: string;
    assigned_by_name: string;
    assigned_at: string;
    returned_at: string | null;
    notes: string | null;
}

interface Props {
    asset: Asset;
    histories: Paginated<AssetHistoryEntry>;
    assignment_histories: Paginated<AssignmentEntry>;
    current_assignment: AssignmentEntry | null;
    can_manage: boolean;
    locations: LocationOption[];
    users: AssetUserOption[];
    effective_date: string;
}

const historyLabels: Record<string, string> = {
    created: 'Aset dibuat',
    updated: 'Data aset diperbarui',
    archived: 'Aset diarsipkan',
};

function historyDate(value: string) {
    return new Intl.DateTimeFormat('id-ID', {
        dateStyle: 'medium',
        timeStyle: 'short',
        timeZone: 'Asia/Jakarta',
    }).format(new Date(value));
}

function assignmentDate(value: string) {
    return new Intl.DateTimeFormat('id-ID', {
        dateStyle: 'medium',
        timeZone: 'Asia/Jakarta',
    }).format(new Date(value));
}

export default function Show({
    asset,
    histories,
    assignment_histories,
    current_assignment,
    can_manage,
    locations,
    users,
    effective_date,
}: Props) {
    const editable = asset.status === 'available' || asset.status === 'maintenance';
    const location = locations.find((option) => option.id === asset.location_id);

    return (
        <AppLayout title={`Aset ${asset.asset_code}`}>
            <Link href="/assets" className="text-sm font-medium text-indigo-600 hover:underline">
                Kembali ke Data Aset
            </Link>
            <div className="mt-5 flex flex-wrap items-start justify-between gap-4">
                <div>
                    <p className="font-mono text-sm text-slate-500">{asset.asset_code}</p>
                    <h1 className="mt-2 break-words text-2xl font-semibold">{asset.name}</h1>
                    <div className="mt-4 flex flex-wrap items-center gap-2">
                        <AssetStatusBadge status={asset.status} />
                        <span className="rounded-md bg-slate-100 px-2 py-1 text-xs font-medium text-slate-700">
                            {conditionLabels[asset.condition]}
                        </span>
                    </div>
                </div>
                {can_manage && editable && (
                    <Link
                        href={`/assets/${asset.id}/edit`}
                        className="rounded-lg border border-slate-300 bg-white px-4 py-2 text-sm font-medium hover:bg-slate-50"
                    >
                        Edit aset
                    </Link>
                )}
            </div>

            <div className="mt-6 grid gap-6 lg:grid-cols-3">
                <section
                    aria-labelledby="asset-details-title"
                    className="rounded-xl border border-slate-200 bg-white p-6 lg:col-span-2"
                >
                    <h2 id="asset-details-title" className="font-semibold">
                        Detail aset
                    </h2>
                    <dl className="mt-5 grid gap-5 text-sm sm:grid-cols-2">
                        <div>
                            <dt className="text-slate-500">Kategori</dt>
                            <dd className="mt-1 font-medium">{asset.asset_category?.name ?? 'Tidak diketahui'}</dd>
                        </div>
                        <div>
                            <dt className="text-slate-500">Lokasi</dt>
                            <dd className="mt-1 font-medium">
                                {location?.label ?? asset.location?.name ?? 'Belum ditentukan'}
                            </dd>
                        </div>
                        <div>
                            <dt className="text-slate-500">Merek / model</dt>
                            <dd className="mt-1 font-medium">
                                {[asset.brand, asset.model].filter(Boolean).join(' ') || 'Belum dicatat'}
                            </dd>
                        </div>
                        <div>
                            <dt className="text-slate-500">Serial number</dt>
                            <dd className="mt-1 font-medium">{asset.serial_number ?? 'Belum dicatat'}</dd>
                        </div>
                        <div>
                            <dt className="text-slate-500">Tanggal pembelian</dt>
                            <dd className="mt-1 font-medium">{assetDate(asset.purchase_date)}</dd>
                        </div>
                        <div>
                            <dt className="text-slate-500">Garansi berakhir</dt>
                            <dd className="mt-1 font-medium">{assetDate(asset.warranty_until)}</dd>
                        </div>
                        <div className="sm:col-span-2">
                            <dt className="text-slate-500">Catatan</dt>
                            <dd className="mt-1 whitespace-pre-wrap break-words font-medium">
                                {asset.notes ?? 'Tidak ada catatan.'}
                            </dd>
                        </div>
                    </dl>
                </section>

                {can_manage && (
                    <section
                        aria-labelledby="archive-title"
                        className="rounded-xl border border-slate-200 bg-white p-6"
                    >
                        <h2 id="archive-title" className="font-semibold">
                            Arsip aset
                        </h2>
                        {asset.status === 'archived' ? (
                            <p className="mt-3 text-sm text-slate-600">
                                Aset ini sudah diarsipkan dan tidak tersedia untuk transaksi baru.
                            </p>
                        ) : asset.status === 'assigned' ? (
                            <p className="mt-3 text-sm text-slate-600">
                                Kembalikan penugasan aset sebelum mengarsipkannya.
                            </p>
                        ) : (
                            <Form
                                action={`/assets/${asset.id}/archive`}
                                method="post"
                                onSubmit={(event) => {
                                    if (!window.confirm(`Arsipkan aset ${asset.asset_code}?`)) {
                                        event.preventDefault();
                                    }
                                }}
                                className="mt-3 flex flex-col gap-3"
                            >
                                {({ errors, processing }) => (
                                    <>
                                        <label htmlFor="archive-reason" className="text-sm text-slate-600">
                                            Alasan pengarsipan (wajib)
                                        </label>
                                        <textarea
                                            id="archive-reason"
                                            name="reason"
                                            required
                                            maxLength={2000}
                                            rows={4}
                                            aria-invalid={!!errors.reason}
                                            aria-describedby={errors.reason ? 'archive-reason-error' : undefined}
                                            className="rounded-lg border border-slate-300 px-3 py-2 text-sm"
                                        />
                                        {errors.reason && (
                                            <p id="archive-reason-error" role="alert" className="text-sm text-red-700">
                                                {errors.reason}
                                            </p>
                                        )}
                                        <button
                                            disabled={processing}
                                            className="rounded-lg bg-red-700 px-4 py-2 text-sm font-medium text-white hover:bg-red-800 disabled:opacity-60"
                                        >
                                            {processing ? 'Mengarsipkan...' : 'Arsipkan aset'}
                                        </button>
                                    </>
                                )}
                            </Form>
                        )}
                    </section>
                )}
            </div>

            {can_manage && (
                <section
                    aria-labelledby="assignment-title"
                    className="mt-6 rounded-xl border border-slate-200 bg-white p-6"
                >
                    <h2 id="assignment-title" className="font-semibold">
                        Penanggung jawab
                    </h2>
                    {current_assignment ? (
                        <p className="mt-3 text-sm text-slate-700">
                            Ditugaskan kepada <span className="font-medium">{current_assignment.user_name}</span>{' '}
                            efektif {assignmentDate(current_assignment.assigned_at)} oleh{' '}
                            {current_assignment.assigned_by_name}.
                        </p>
                    ) : (
                        <p className="mt-3 text-sm text-slate-600">Belum ada penanggung jawab aktif.</p>
                    )}
                    {asset.status === 'available' || asset.status === 'assigned' ? (
                        <Form
                            action={`/assets/${asset.id}/assignments`}
                            method="post"
                            className="mt-4 grid gap-4 rounded-lg border border-slate-200 p-4 md:grid-cols-2"
                        >
                            {({ errors, processing }) => (
                                <>
                                    <div>
                                        <label htmlFor="assignment-user" className="text-sm font-medium">
                                            {asset.status === 'assigned' ? 'Penanggung jawab baru' : 'Pilih pengguna'}
                                        </label>
                                        <select
                                            id="assignment-user"
                                            name="user_id"
                                            required
                                            defaultValue=""
                                            className="mt-2 block w-full rounded-lg border border-slate-300 bg-white px-3 py-2 text-sm"
                                            aria-invalid={!!errors.user_id}
                                            aria-describedby={errors.user_id ? 'assignment-user-error' : undefined}
                                        >
                                            <option value="" disabled>
                                                Pilih pengguna aktif
                                            </option>
                                            {users.map((user) => (
                                                <option key={user.id} value={user.id}>
                                                    {user.name} — {user.email}
                                                </option>
                                            ))}
                                        </select>
                                        {errors.user_id && (
                                            <p
                                                id="assignment-user-error"
                                                role="alert"
                                                className="mt-2 text-sm text-red-700"
                                            >
                                                {errors.user_id}
                                            </p>
                                        )}
                                    </div>
                                    <div>
                                        <label htmlFor="assignment-effective-date" className="text-sm font-medium">
                                            Tanggal efektif
                                        </label>
                                        <input
                                            id="assignment-effective-date"
                                            name="effective_date"
                                            type="date"
                                            required
                                            max={effective_date}
                                            defaultValue={effective_date}
                                            className="mt-2 block w-full rounded-lg border border-slate-300 bg-white px-3 py-2 text-sm"
                                            aria-invalid={!!errors.effective_date}
                                            aria-describedby={
                                                errors.effective_date ? 'assignment-effective-date-error' : undefined
                                            }
                                        />
                                        {errors.effective_date && (
                                            <p
                                                id="assignment-effective-date-error"
                                                role="alert"
                                                className="mt-2 text-sm text-red-700"
                                            >
                                                {errors.effective_date}
                                            </p>
                                        )}
                                    </div>
                                    <div>
                                        <label htmlFor="assignment-notes" className="text-sm font-medium">
                                            Catatan penugasan (opsional)
                                        </label>
                                        <textarea
                                            id="assignment-notes"
                                            name="notes"
                                            maxLength={2000}
                                            rows={2}
                                            className="mt-2 block w-full rounded-lg border border-slate-300 px-3 py-2 text-sm"
                                            aria-invalid={!!errors.notes}
                                        />
                                        {errors.notes && (
                                            <p role="alert" className="mt-2 text-sm text-red-700">
                                                {errors.notes}
                                            </p>
                                        )}
                                    </div>
                                    <button
                                        disabled={processing}
                                        className="rounded-lg bg-indigo-600 px-4 py-2 text-sm font-medium text-white disabled:opacity-60 md:col-span-2 md:justify-self-start"
                                    >
                                        {processing
                                            ? 'Menyimpan...'
                                            : asset.status === 'assigned'
                                              ? 'Ganti penanggung jawab'
                                              : 'Tugaskan aset'}
                                    </button>
                                </>
                            )}
                        </Form>
                    ) : asset.status === 'maintenance' ? (
                        <p className="mt-3 text-sm text-slate-600">
                            Aset dalam pemeliharaan. Ubah statusnya menjadi Tersedia sebelum menugaskannya.
                        </p>
                    ) : null}
                    {asset.status === 'assigned' && (
                        <Form
                            action={`/assets/${asset.id}/returns`}
                            method="post"
                            className="mt-4 flex flex-col gap-3 rounded-lg border border-slate-200 p-4"
                        >
                            {({ errors, processing }) => (
                                <>
                                    <label htmlFor="return-notes" className="text-sm font-medium">
                                        Catatan pengembalian (opsional)
                                    </label>
                                    <textarea
                                        id="return-notes"
                                        name="notes"
                                        maxLength={2000}
                                        rows={2}
                                        className="rounded-lg border border-slate-300 px-3 py-2 text-sm"
                                        aria-invalid={!!errors.notes}
                                    />
                                    {errors.notes && (
                                        <p role="alert" className="text-sm text-red-700">
                                            {errors.notes}
                                        </p>
                                    )}
                                    <button
                                        disabled={processing}
                                        className="self-start rounded-lg border border-slate-300 px-4 py-2 text-sm font-medium disabled:opacity-60"
                                    >
                                        {processing ? 'Memproses...' : 'Catat pengembalian'}
                                    </button>
                                </>
                            )}
                        </Form>
                    )}
                    <div className="mt-6 border-t border-slate-100 pt-5">
                        <h3 className="font-medium">Riwayat penempatan</h3>
                        {assignment_histories.data.length === 0 ? (
                            <p className="mt-3 text-sm text-slate-600">Belum ada riwayat penempatan.</p>
                        ) : (
                            <ol className="mt-4 flex flex-col gap-4">
                                {assignment_histories.data.map((assignment) => (
                                    <li key={assignment.id} className="border-l-2 border-indigo-200 pl-4">
                                        <p className="text-sm font-medium">{assignment.user_name}</p>
                                        <p className="mt-1 text-sm text-slate-600">
                                            Efektif {assignmentDate(assignment.assigned_at)}; dicatat oleh{' '}
                                            {assignment.assigned_by_name}
                                        </p>
                                        {assignment.returned_at && (
                                            <p className="mt-1 text-sm text-slate-600">
                                                Dikembalikan {historyDate(assignment.returned_at)}
                                            </p>
                                        )}
                                        {assignment.notes && (
                                            <p className="mt-1 whitespace-pre-wrap text-sm text-slate-600">
                                                {assignment.notes}
                                            </p>
                                        )}
                                    </li>
                                ))}
                            </ol>
                        )}
                        <Pagination links={assignment_histories.links} label="Halaman riwayat penempatan aset" />
                    </div>
                </section>
            )}

            <section aria-labelledby="history-title" className="mt-6 rounded-xl border border-slate-200 bg-white p-6">
                <h2 id="history-title" className="font-semibold">
                    Riwayat aset
                </h2>
                {histories.data.length === 0 ? (
                    <p className="mt-4 text-sm text-slate-600">Belum ada riwayat perubahan.</p>
                ) : (
                    <ol className="mt-5 flex flex-col gap-5">
                        {histories.data.map((history) => (
                            <li key={history.id} className="border-l-2 border-indigo-200 pl-4">
                                <p className="text-sm font-medium">
                                    {historyLabels[history.event_type] ?? history.event_type}
                                </p>
                                <p className="mt-1 text-sm text-slate-600">
                                    {history.actor_name ?? 'Pengguna tidak diketahui'} ·{' '}
                                    {historyDate(history.created_at)}
                                </p>
                                {history.notes && (
                                    <p className="mt-2 whitespace-pre-wrap break-words text-sm text-slate-700">
                                        {history.notes}
                                    </p>
                                )}
                                {(history.old_value || history.new_value) && (
                                    <details className="mt-3 text-sm">
                                        <summary className="cursor-pointer font-medium text-indigo-700">
                                            Lihat nilai sebelum dan sesudah
                                        </summary>
                                        <div className="mt-3 grid gap-3 md:grid-cols-2">
                                            {history.old_value && (
                                                <div>
                                                    <h3 className="font-medium">Sebelum</h3>
                                                    <pre className="mt-1 overflow-x-auto rounded-lg bg-slate-50 p-3 text-xs">
                                                        {JSON.stringify(history.old_value, null, 2)}
                                                    </pre>
                                                </div>
                                            )}
                                            {history.new_value && (
                                                <div>
                                                    <h3 className="font-medium">Sesudah</h3>
                                                    <pre className="mt-1 overflow-x-auto rounded-lg bg-slate-50 p-3 text-xs">
                                                        {JSON.stringify(history.new_value, null, 2)}
                                                    </pre>
                                                </div>
                                            )}
                                        </div>
                                    </details>
                                )}
                            </li>
                        ))}
                    </ol>
                )}
                <Pagination links={histories.links} label="Halaman riwayat aset" />
            </section>
        </AppLayout>
    );
}
