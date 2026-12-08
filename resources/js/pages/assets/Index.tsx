import { Form, Link } from '@inertiajs/react';
import { AssetStatusBadge, assetStatusLabels, conditionLabels } from '../../components/AssetMeta';
import Pagination from '../../components/Pagination';
import AppLayout from '../../layouts/AppLayout';
import type {
    Asset,
    AssetCategoryOption,
    AssetCondition,
    AssetStatus,
    AssetUserOption,
    LocationOption,
    Paginated,
} from '../../types/assets';

interface Props {
    assets: Paginated<Asset>;
    categories: AssetCategoryOption[];
    locations: LocationOption[];
    users: AssetUserOption[];
    conditions: AssetCondition[];
    statuses: AssetStatus[];
    can_manage: boolean;
    filters: {
        search: string;
        asset_category_id: number | null;
        location_id: number | null;
        condition: AssetCondition | null;
        status: AssetStatus | null;
        assigned_to: number | null;
        sort: 'newest' | 'oldest' | 'name' | 'code';
    };
}

export default function Index({
    assets,
    categories,
    locations,
    users,
    conditions,
    statuses,
    filters,
    can_manage,
}: Props) {
    const inputClass = 'mt-2 block w-full rounded-lg border border-slate-300 bg-white px-3 py-2';
    const filtered =
        !!filters.search ||
        filters.asset_category_id !== null ||
        filters.location_id !== null ||
        filters.condition !== null ||
        filters.status !== null ||
        filters.assigned_to !== null ||
        filters.sort !== 'newest';
    return (
        <AppLayout title="Data Aset">
            <div className="flex flex-wrap items-center justify-between gap-4">
                <div>
                    <h1 className="text-2xl font-semibold">Data Aset</h1>
                    <p className="mt-2 text-sm text-slate-600">
                        Inventaris perangkat TI. Total {assets.total} aset sesuai filter.
                    </p>
                </div>
                {can_manage && (
                    <Link
                        href="/assets/create"
                        className="rounded-lg bg-indigo-600 px-4 py-2.5 text-sm font-semibold text-white hover:bg-indigo-700"
                    >
                        Tambah aset
                    </Link>
                )}
            </div>
            <Form
                action="/assets"
                method="get"
                className="my-6 grid gap-4 rounded-xl border border-slate-200 bg-white p-5 sm:grid-cols-2 lg:grid-cols-4"
            >
                {({ processing }) => (
                    <>
                        <div className="sm:col-span-2">
                            <label htmlFor="search" className="text-sm font-medium">
                                Cari aset
                            </label>
                            <input
                                key={filters.search}
                                id="search"
                                name="search"
                                type="search"
                                maxLength={150}
                                defaultValue={filters.search}
                                placeholder="Kode, nama, atau serial number"
                                className={inputClass}
                            />
                        </div>
                        <div>
                            <label htmlFor="asset_category_id" className="text-sm font-medium">
                                Kategori
                            </label>
                            <select
                                key={String(filters.asset_category_id)}
                                id="asset_category_id"
                                name="asset_category_id"
                                defaultValue={filters.asset_category_id ?? ''}
                                className={inputClass}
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
                            <label htmlFor="location_id" className="text-sm font-medium">
                                Lokasi
                            </label>
                            <select
                                key={String(filters.location_id)}
                                id="location_id"
                                name="location_id"
                                defaultValue={filters.location_id ?? ''}
                                className={inputClass}
                            >
                                <option value="">Semua lokasi</option>
                                {locations.map((location) => (
                                    <option key={location.id} value={location.id}>
                                        {location.label}
                                        {location.is_active ? '' : ' (nonaktif)'}
                                    </option>
                                ))}
                            </select>
                        </div>
                        <div>
                            <label htmlFor="condition" className="text-sm font-medium">
                                Kondisi
                            </label>
                            <select
                                key={String(filters.condition)}
                                id="condition"
                                name="condition"
                                defaultValue={filters.condition ?? ''}
                                className={inputClass}
                            >
                                <option value="">Semua kondisi</option>
                                {conditions.map((condition) => (
                                    <option key={condition} value={condition}>
                                        {conditionLabels[condition]}
                                    </option>
                                ))}
                            </select>
                        </div>
                        <div>
                            <label htmlFor="status" className="text-sm font-medium">
                                Status
                            </label>
                            <select
                                key={String(filters.status)}
                                id="status"
                                name="status"
                                defaultValue={filters.status ?? ''}
                                className={inputClass}
                            >
                                <option value="">Semua nonarsip</option>
                                {statuses.map((status) => (
                                    <option key={status} value={status}>
                                        {assetStatusLabels[status]}
                                    </option>
                                ))}
                            </select>
                        </div>
                        <div>
                            <label htmlFor="assigned_to" className="text-sm font-medium">
                                Penanggung jawab
                            </label>
                            <select
                                key={String(filters.assigned_to)}
                                id="assigned_to"
                                name="assigned_to"
                                defaultValue={filters.assigned_to ?? ''}
                                className={inputClass}
                            >
                                <option value="">Semua pengguna</option>
                                {users.map((user) => (
                                    <option key={user.id} value={user.id}>
                                        {user.name}
                                        {user.is_active ? '' : ' (nonaktif)'}
                                    </option>
                                ))}
                            </select>
                        </div>
                        <div>
                            <label htmlFor="sort" className="text-sm font-medium">
                                Urutan
                            </label>
                            <select
                                key={filters.sort}
                                id="sort"
                                name="sort"
                                defaultValue={filters.sort}
                                className={inputClass}
                            >
                                <option value="newest">Terbaru</option>
                                <option value="oldest">Terlama</option>
                                <option value="name">Nama A–Z</option>
                                <option value="code">Kode A–Z</option>
                            </select>
                        </div>
                        <div className="flex items-end gap-3">
                            <button
                                disabled={processing}
                                className="rounded-lg border border-slate-300 px-4 py-2 text-sm disabled:opacity-60"
                            >
                                Terapkan
                            </button>
                            {filtered && (
                                <Link href="/assets" className="py-2 text-sm text-indigo-600">
                                    Reset
                                </Link>
                            )}
                        </div>
                    </>
                )}
            </Form>
            <div className="overflow-x-auto rounded-xl border border-slate-200 bg-white">
                <table className="w-full text-left text-sm">
                    <thead className="border-b border-slate-200 bg-slate-50 text-slate-600">
                        <tr>
                            {['Aset', 'Kategori', 'Lokasi', 'Penanggung jawab', 'Kondisi', 'Status', 'Tindakan'].map(
                                (label) => (
                                    <th key={label} className="px-5 py-4 font-medium">
                                        {label}
                                    </th>
                                ),
                            )}
                        </tr>
                    </thead>
                    <tbody className="divide-y divide-slate-100">
                        {assets.data.map((asset) => (
                            <tr key={asset.id}>
                                <td className="min-w-56 px-5 py-4">
                                    <Link
                                        href={`/assets/${asset.id}`}
                                        className="font-medium text-indigo-600 hover:underline"
                                    >
                                        {asset.name}
                                    </Link>
                                    <p className="mt-1 font-mono text-xs text-slate-500">{asset.asset_code}</p>
                                    <p className="mt-1 text-xs text-slate-500">
                                        S/N: {asset.serial_number ?? 'Belum dicatat'}
                                    </p>
                                </td>
                                <td className="px-5 py-4">{asset.asset_category?.name}</td>
                                <td className="min-w-44 px-5 py-4">
                                    {locations.find((location) => location.id === asset.location_id)?.label ??
                                        'Belum ditentukan'}
                                </td>
                                <td className="px-5 py-4">
                                    {asset.active_assignments?.[0]?.user?.name ?? 'Belum ditugaskan'}
                                </td>
                                <td className="px-5 py-4">{conditionLabels[asset.condition]}</td>
                                <td className="px-5 py-4">
                                    <AssetStatusBadge status={asset.status} />
                                </td>
                                <td className="px-5 py-4">
                                    <Link
                                        href={`/assets/${asset.id}`}
                                        aria-label={`Detail aset ${asset.asset_code}`}
                                        className="font-medium text-indigo-600 hover:underline"
                                    >
                                        Detail
                                    </Link>
                                </td>
                            </tr>
                        ))}
                        {assets.data.length === 0 && (
                            <tr>
                                <td colSpan={7} className="px-5 py-12 text-center text-slate-500">
                                    {filtered
                                        ? 'Tidak ada aset yang cocok. Ubah filter atau reset pencarian.'
                                        : 'Belum ada aset nonarsip. Tambahkan aset baru atau pilih status Arsip untuk melihat aset lama.'}
                                </td>
                            </tr>
                        )}
                    </tbody>
                </table>
            </div>
            <Pagination links={assets.links} label="Halaman data aset" />
        </AppLayout>
    );
}
