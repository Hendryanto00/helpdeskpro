import { Form, Link } from '@inertiajs/react';
import Pagination from '../../components/Pagination';
import AppLayout from '../../layouts/AppLayout';
import type { Location, LocationOption, Paginated } from '../../types/assets';

interface Props {
    locations: Paginated<Location>;
    parents: LocationOption[];
    search: string;
    is_active: boolean | null;
    parent_id: number | null;
}

export default function Index({ locations, parents, search, is_active, parent_id }: Props) {
    const filtered = !!search || is_active !== null || parent_id !== null;
    return (
        <AppLayout title="Lokasi">
            <div className="flex flex-wrap items-center justify-between gap-4">
                <div>
                    <h1 className="text-2xl font-semibold">Lokasi</h1>
                    <p className="mt-2 text-sm text-slate-600">
                        Kelola penempatan inventaris berdasarkan gedung, lantai, atau ruangan. Total {locations.total}{' '}
                        lokasi.
                    </p>
                </div>
                <Link
                    href="/locations/create"
                    className="rounded-lg bg-indigo-600 px-4 py-2.5 text-sm font-semibold text-white hover:bg-indigo-700"
                >
                    Tambah lokasi
                </Link>
            </div>
            <Form action="/locations" method="get" className="my-6 flex flex-wrap items-end gap-3">
                {({ processing }) => (
                    <>
                        <div className="w-full max-w-sm">
                            <label htmlFor="search" className="text-sm font-medium">
                                Cari lokasi
                            </label>
                            <input
                                key={search}
                                id="search"
                                name="search"
                                type="search"
                                maxLength={100}
                                defaultValue={search}
                                placeholder="Nama lokasi"
                                className="mt-2 block w-full rounded-lg border border-slate-300 bg-white px-3 py-2"
                            />
                        </div>
                        <div>
                            <label htmlFor="is_active" className="text-sm font-medium">
                                Status
                            </label>
                            <select
                                key={String(is_active)}
                                id="is_active"
                                name="is_active"
                                defaultValue={is_active === null ? '' : String(is_active)}
                                className="mt-2 block rounded-lg border border-slate-300 bg-white px-3 py-2"
                            >
                                <option value="">Semua status</option>
                                <option value="true">Aktif</option>
                                <option value="false">Nonaktif</option>
                            </select>
                        </div>
                        <div className="w-full sm:w-64">
                            <label htmlFor="parent_id" className="text-sm font-medium">
                                Lokasi induk
                            </label>
                            <select
                                key={String(parent_id)}
                                id="parent_id"
                                name="parent_id"
                                defaultValue={parent_id ?? ''}
                                className="mt-2 block w-full rounded-lg border border-slate-300 bg-white px-3 py-2"
                            >
                                <option value="">Semua induk</option>
                                <option value="0">Tanpa induk</option>
                                {parents.map((parent) => (
                                    <option key={parent.id} value={parent.id}>
                                        {parent.label}
                                        {parent.is_active ? '' : ' (nonaktif)'}
                                    </option>
                                ))}
                            </select>
                        </div>
                        <button
                            disabled={processing}
                            className="rounded-lg border border-slate-300 bg-white px-4 py-2 text-sm disabled:opacity-60"
                        >
                            Terapkan
                        </button>
                        {filtered && (
                            <Link href="/locations" className="px-2 py-2 text-sm text-indigo-600">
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
                            <th className="px-5 py-4 font-medium">Lokasi</th>
                            <th className="px-5 py-4 font-medium">Induk</th>
                            <th className="px-5 py-4 font-medium">Status</th>
                            <th className="px-5 py-4 font-medium">Tindakan</th>
                        </tr>
                    </thead>
                    <tbody className="divide-y divide-slate-100">
                        {locations.data.map((location) => (
                            <tr key={location.id}>
                                <td className="min-w-56 px-5 py-4">
                                    <p className="font-medium">{location.name}</p>
                                    <p className="mt-1 max-w-xl whitespace-pre-wrap break-words text-slate-500">
                                        {location.description || 'Belum ada deskripsi.'}
                                    </p>
                                </td>
                                <td className="px-5 py-4">
                                    {parents.find((parent) => parent.id === location.parent_id)?.label ??
                                        'Lokasi utama'}
                                </td>
                                <td className="px-5 py-4">
                                    <span
                                        className={
                                            location.is_active
                                                ? 'rounded-md bg-emerald-50 px-2 py-1 text-emerald-700'
                                                : 'rounded-md bg-slate-100 px-2 py-1 text-slate-600'
                                        }
                                    >
                                        {location.is_active ? 'Aktif' : 'Nonaktif'}
                                    </span>
                                </td>
                                <td className="px-5 py-4">
                                    <Link
                                        href={`/locations/${location.id}/edit`}
                                        aria-label={`Edit lokasi ${location.name}`}
                                        className="font-medium text-indigo-600 hover:underline"
                                    >
                                        Edit
                                    </Link>
                                </td>
                            </tr>
                        ))}
                        {locations.data.length === 0 && (
                            <tr>
                                <td colSpan={4} className="px-5 py-12 text-center text-slate-500">
                                    {filtered
                                        ? 'Tidak ada lokasi yang cocok. Ubah filter atau reset pencarian.'
                                        : 'Belum ada lokasi. Tambahkan lokasi pertama.'}
                                </td>
                            </tr>
                        )}
                    </tbody>
                </table>
            </div>
            <Pagination links={locations.links} label="Halaman lokasi" />
        </AppLayout>
    );
}
