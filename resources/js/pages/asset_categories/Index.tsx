import { Form, Link } from '@inertiajs/react';
import Pagination from '../../components/Pagination';
import AppLayout from '../../layouts/AppLayout';
import type { AssetCategory, Paginated } from '../../types/assets';

interface Props {
    categories: Paginated<AssetCategory>;
    search: string;
    is_active: boolean | null;
}

export default function Index({ categories, search, is_active }: Props) {
    const filtered = !!search || is_active !== null;
    return (
        <AppLayout title="Kategori Aset">
            <div className="flex flex-wrap items-center justify-between gap-4">
                <div>
                    <h1 className="text-2xl font-semibold">Kategori Aset</h1>
                    <p className="mt-2 text-sm text-slate-600">
                        Kelola kelompok inventaris. Total {categories.total} kategori.
                    </p>
                </div>
                <Link
                    href="/asset-categories/create"
                    className="rounded-lg bg-indigo-600 px-4 py-2.5 text-sm font-semibold text-white hover:bg-indigo-700"
                >
                    Tambah kategori
                </Link>
            </div>
            <Form action="/asset-categories" method="get" className="my-6 flex flex-wrap items-end gap-3">
                {({ processing }) => (
                    <>
                        <div className="w-full max-w-sm">
                            <label htmlFor="search" className="text-sm font-medium">
                                Cari kategori
                            </label>
                            <input
                                key={search}
                                id="search"
                                name="search"
                                type="search"
                                maxLength={100}
                                defaultValue={search}
                                placeholder="Nama kategori"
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
                        <button
                            disabled={processing}
                            className="rounded-lg border border-slate-300 bg-white px-4 py-2 text-sm disabled:opacity-60"
                        >
                            Terapkan
                        </button>
                        {filtered && (
                            <Link href="/asset-categories" className="px-2 py-2 text-sm text-indigo-600">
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
                            <th className="px-5 py-4 font-medium">Kategori</th>
                            <th className="px-5 py-4 font-medium">Status</th>
                            <th className="px-5 py-4 font-medium">Tindakan</th>
                        </tr>
                    </thead>
                    <tbody className="divide-y divide-slate-100">
                        {categories.data.map((category) => (
                            <tr key={category.id}>
                                <td className="min-w-56 px-5 py-4">
                                    <p className="font-medium">{category.name}</p>
                                    <p className="mt-1 max-w-2xl whitespace-pre-wrap break-words text-slate-500">
                                        {category.description || 'Belum ada deskripsi.'}
                                    </p>
                                </td>
                                <td className="px-5 py-4">
                                    <span
                                        className={
                                            category.is_active
                                                ? 'rounded-md bg-emerald-50 px-2 py-1 text-emerald-700'
                                                : 'rounded-md bg-slate-100 px-2 py-1 text-slate-600'
                                        }
                                    >
                                        {category.is_active ? 'Aktif' : 'Nonaktif'}
                                    </span>
                                </td>
                                <td className="px-5 py-4">
                                    <Link
                                        href={`/asset-categories/${category.id}/edit`}
                                        aria-label={`Edit kategori ${category.name}`}
                                        className="font-medium text-indigo-600 hover:underline"
                                    >
                                        Edit
                                    </Link>
                                </td>
                            </tr>
                        ))}
                        {categories.data.length === 0 && (
                            <tr>
                                <td colSpan={3} className="px-5 py-12 text-center text-slate-500">
                                    {filtered
                                        ? 'Tidak ada kategori yang cocok. Ubah filter atau reset pencarian.'
                                        : 'Belum ada kategori aset. Tambahkan kategori pertama.'}
                                </td>
                            </tr>
                        )}
                    </tbody>
                </table>
            </div>
            <Pagination links={categories.links} label="Halaman kategori aset" />
        </AppLayout>
    );
}
