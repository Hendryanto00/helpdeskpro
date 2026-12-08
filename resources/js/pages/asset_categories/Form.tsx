import { Form, Link } from '@inertiajs/react';
import AppLayout from '../../layouts/AppLayout';
import type { AssetCategory } from '../../types/assets';

export default function CategoryForm({ category }: { category: AssetCategory | null }) {
    const title = category ? 'Edit kategori aset' : 'Tambah kategori aset';
    const inputClass =
        'mt-2 block w-full rounded-lg border border-slate-300 bg-white px-3 py-2.5 outline-none focus:border-indigo-500 focus:ring-2 focus:ring-indigo-200';
    return (
        <AppLayout title={title}>
            <Link href="/asset-categories" className="text-sm text-indigo-600 hover:underline">
                Kembali ke Kategori Aset
            </Link>
            <h1 className="mt-4 text-2xl font-semibold">{title}</h1>
            <p className="mt-2 text-sm text-slate-600">
                Kelompokkan inventaris, misalnya Laptop, Monitor, atau Perangkat Jaringan.
            </p>
            <Form
                key={category?.id ?? 'new'}
                action={category ? `/asset-categories/${category.id}` : '/asset-categories'}
                method={category ? 'put' : 'post'}
                className="mt-6 max-w-2xl rounded-xl border border-slate-200 bg-white p-6"
            >
                {({ errors, processing }) => (
                    <div className="flex flex-col gap-6">
                        <div>
                            <label htmlFor="name" className="text-sm font-medium">
                                Nama kategori
                            </label>
                            <input
                                id="name"
                                name="name"
                                required
                                maxLength={100}
                                defaultValue={category?.name ?? ''}
                                autoFocus
                                className={inputClass}
                                aria-invalid={!!errors.name}
                                aria-describedby="name-help name-error"
                            />
                            <p id="name-help" className="mt-2 text-sm text-slate-500">
                                Nama harus unik, maksimal 100 karakter.
                            </p>
                            {errors.name && (
                                <p id="name-error" role="alert" className="mt-2 text-sm text-red-700">
                                    {errors.name}
                                </p>
                            )}
                        </div>
                        <div>
                            <label htmlFor="description" className="text-sm font-medium">
                                Deskripsi (opsional)
                            </label>
                            <textarea
                                id="description"
                                name="description"
                                maxLength={2000}
                                rows={5}
                                defaultValue={category?.description ?? ''}
                                className={inputClass}
                                aria-invalid={!!errors.description}
                                aria-describedby="description-error"
                            />
                            {errors.description && (
                                <p id="description-error" role="alert" className="mt-2 text-sm text-red-700">
                                    {errors.description}
                                </p>
                            )}
                        </div>
                        <div>
                            <label className="flex items-center gap-3 text-sm font-medium">
                                <input
                                    type="checkbox"
                                    name="is_active"
                                    value="1"
                                    defaultChecked={category?.is_active ?? true}
                                    className="size-4 accent-indigo-600"
                                    aria-describedby="active-help"
                                />
                                Kategori aktif
                            </label>
                            <p id="active-help" className="mt-2 text-sm text-slate-500">
                                Kategori nonaktif tetap disimpan untuk menjaga histori aset.
                            </p>
                            {errors.is_active && (
                                <p role="alert" className="mt-2 text-sm text-red-700">
                                    {errors.is_active}
                                </p>
                            )}
                        </div>
                        <div className="flex items-center gap-4 border-t border-slate-100 pt-5">
                            <button
                                disabled={processing}
                                className="rounded-lg bg-indigo-600 px-5 py-2.5 text-sm font-semibold text-white hover:bg-indigo-700 disabled:opacity-60"
                            >
                                {processing ? 'Menyimpan...' : 'Simpan kategori'}
                            </button>
                            <Link href="/asset-categories" className="text-sm text-slate-600">
                                Batal
                            </Link>
                        </div>
                    </div>
                )}
            </Form>
        </AppLayout>
    );
}
