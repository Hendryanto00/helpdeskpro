import { Form, Link } from '@inertiajs/react';
import AppLayout from '../../layouts/AppLayout';
import type { Location, LocationOption } from '../../types/assets';

export default function LocationForm({ location, parents }: { location: Location | null; parents: LocationOption[] }) {
    const title = location ? 'Edit lokasi' : 'Tambah lokasi';
    const inputClass =
        'mt-2 block w-full rounded-lg border border-slate-300 bg-white px-3 py-2.5 outline-none focus:border-indigo-500 focus:ring-2 focus:ring-indigo-200';
    return (
        <AppLayout title={title}>
            <Link href="/locations" className="text-sm text-indigo-600 hover:underline">
                Kembali ke Lokasi
            </Link>
            <h1 className="mt-4 text-2xl font-semibold">{title}</h1>
            <p className="mt-2 text-sm text-slate-600">
                Susun lokasi bertingkat, misalnya Gedung Utama / Lantai 1 / Ruang TI.
            </p>
            <Form
                key={location?.id ?? 'new'}
                action={location ? `/locations/${location.id}` : '/locations'}
                method={location ? 'put' : 'post'}
                className="mt-6 max-w-2xl rounded-xl border border-slate-200 bg-white p-6"
            >
                {({ errors, processing }) => (
                    <div className="flex flex-col gap-6">
                        <div>
                            <label htmlFor="name" className="text-sm font-medium">
                                Nama lokasi
                            </label>
                            <input
                                id="name"
                                name="name"
                                required
                                maxLength={100}
                                defaultValue={location?.name ?? ''}
                                autoFocus
                                className={inputClass}
                                aria-invalid={!!errors.name}
                                aria-describedby="name-error"
                            />
                            {errors.name && (
                                <p id="name-error" role="alert" className="mt-2 text-sm text-red-700">
                                    {errors.name}
                                </p>
                            )}
                        </div>
                        <div>
                            <label htmlFor="parent_id" className="text-sm font-medium">
                                Lokasi induk (opsional)
                            </label>
                            <select
                                id="parent_id"
                                name="parent_id"
                                defaultValue={location?.parent_id ?? ''}
                                className={inputClass}
                                aria-invalid={!!errors.parent_id}
                                aria-describedby="parent-help parent-error"
                            >
                                <option value="">Tanpa induk — lokasi utama</option>
                                {parents.map((parent) => (
                                    <option key={parent.id} value={parent.id}>
                                        {parent.label}
                                        {parent.is_active ? '' : ' (nonaktif)'}
                                    </option>
                                ))}
                            </select>
                            <p id="parent-help" className="mt-2 text-sm text-slate-500">
                                Lokasi aktif memerlukan induk aktif. Lokasi ini dan turunannya tidak dapat dipilih
                                sebagai induk.
                            </p>
                            {errors.parent_id && (
                                <p id="parent-error" role="alert" className="mt-2 text-sm text-red-700">
                                    {errors.parent_id}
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
                                rows={5}
                                maxLength={2000}
                                defaultValue={location?.description ?? ''}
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
                                    defaultChecked={location?.is_active ?? true}
                                    className="size-4 accent-indigo-600"
                                    aria-describedby="active-help"
                                />
                                Lokasi aktif
                            </label>
                            <p id="active-help" className="mt-2 text-sm text-slate-500">
                                Lokasi nonaktif tetap disimpan. Sebelum menonaktifkan induk, nonaktifkan atau pindahkan
                                seluruh anak yang aktif.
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
                                {processing ? 'Menyimpan...' : 'Simpan lokasi'}
                            </button>
                            <Link href="/locations" className="text-sm text-slate-600">
                                Batal
                            </Link>
                        </div>
                    </div>
                )}
            </Form>
        </AppLayout>
    );
}
