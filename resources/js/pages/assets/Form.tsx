import { Form, Link } from '@inertiajs/react';
import { assetStatusLabels, conditionLabels } from '../../components/AssetMeta';
import AppLayout from '../../layouts/AppLayout';
import type { Asset, AssetCategoryOption, AssetCondition, AssetStatus, LocationOption } from '../../types/assets';

interface Props {
    asset: Asset | null;
    categories: AssetCategoryOption[];
    locations: LocationOption[];
    conditions: AssetCondition[];
    statuses: AssetStatus[];
}

const identityFields = [
    { name: 'asset_code', label: 'Kode aset', max: 50, required: true },
    { name: 'name', label: 'Nama aset', max: 150, required: true },
    { name: 'brand', label: 'Merek', max: 100, required: false },
    { name: 'model', label: 'Model', max: 100, required: false },
    { name: 'serial_number', label: 'Serial number', max: 150, required: false },
] as const;

export default function AssetForm({ asset, categories, locations, conditions, statuses }: Props) {
    const title = asset ? 'Edit aset' : 'Tambah aset';
    const inputClass =
        'mt-2 block w-full rounded-lg border border-slate-300 bg-white px-3 py-2.5 outline-none focus:border-indigo-500 focus:ring-2 focus:ring-indigo-200';
    return (
        <AppLayout title={title}>
            <Link href={asset ? `/assets/${asset.id}` : '/assets'} className="text-sm text-indigo-600 hover:underline">
                Kembali ke {asset ? 'Detail Aset' : 'Data Aset'}
            </Link>
            <h1 className="mt-4 text-2xl font-semibold">{title}</h1>
            {categories.length === 0 ? (
                <div role="status" className="mt-6 rounded-xl border border-amber-200 bg-amber-50 p-6 text-amber-900">
                    <p>Belum ada kategori aset aktif. Siapkan kategori terlebih dahulu.</p>
                    <Link href="/asset-categories/create" className="mt-3 inline-block text-sm font-medium underline">
                        Tambah kategori aset
                    </Link>
                </div>
            ) : (
                <Form
                    key={asset?.id ?? 'new'}
                    action={asset ? `/assets/${asset.id}` : '/assets'}
                    method={asset ? 'put' : 'post'}
                    className="mt-6 max-w-4xl rounded-xl border border-slate-200 bg-white p-6"
                >
                    {({ errors, processing }) => (
                        <div className="flex flex-col gap-7">
                            <fieldset className="grid gap-5 md:grid-cols-2">
                                <legend className="mb-4 font-semibold">Identitas</legend>
                                {identityFields.map((field) => (
                                    <div key={field.name}>
                                        <label htmlFor={field.name} className="text-sm font-medium">
                                            {field.label}
                                            {field.required ? '' : ' (opsional)'}
                                        </label>
                                        <input
                                            id={field.name}
                                            name={field.name}
                                            required={field.required}
                                            maxLength={field.max}
                                            defaultValue={asset?.[field.name] ?? ''}
                                            className={inputClass}
                                            aria-invalid={!!errors[field.name]}
                                            aria-describedby={errors[field.name] ? `${field.name}-error` : undefined}
                                        />
                                        {errors[field.name] && (
                                            <p
                                                id={`${field.name}-error`}
                                                role="alert"
                                                className="mt-2 text-sm text-red-700"
                                            >
                                                {errors[field.name]}
                                            </p>
                                        )}
                                    </div>
                                ))}
                                <div>
                                    <label htmlFor="asset_category_id" className="text-sm font-medium">
                                        Kategori aset
                                    </label>
                                    <select
                                        id="asset_category_id"
                                        name="asset_category_id"
                                        required
                                        defaultValue={asset?.asset_category_id ?? ''}
                                        className={inputClass}
                                        aria-invalid={!!errors.asset_category_id}
                                        aria-describedby={errors.asset_category_id ? 'category-error' : undefined}
                                    >
                                        <option value="" disabled>
                                            Pilih kategori
                                        </option>
                                        {categories.map((category) => (
                                            <option key={category.id} value={category.id}>
                                                {category.name}
                                                {category.is_active ? '' : ' (nonaktif, pilihan lama)'}
                                            </option>
                                        ))}
                                    </select>
                                    {errors.asset_category_id && (
                                        <p id="category-error" role="alert" className="mt-2 text-sm text-red-700">
                                            {errors.asset_category_id}
                                        </p>
                                    )}
                                </div>
                            </fieldset>
                            <fieldset className="grid gap-5 border-t border-slate-100 pt-5 md:grid-cols-2">
                                <legend className="font-semibold">Pembelian dan garansi</legend>
                                {(
                                    [
                                        { name: 'purchase_date', label: 'Tanggal pembelian' },
                                        { name: 'warranty_until', label: 'Garansi berakhir' },
                                    ] as const
                                ).map((field) => (
                                    <div key={field.name}>
                                        <label htmlFor={field.name} className="text-sm font-medium">
                                            {field.label} (opsional)
                                        </label>
                                        <input
                                            id={field.name}
                                            name={field.name}
                                            type="date"
                                            defaultValue={asset?.[field.name] ?? ''}
                                            className={inputClass}
                                            aria-invalid={!!errors[field.name]}
                                            aria-describedby={errors[field.name] ? `${field.name}-error` : undefined}
                                        />
                                        {errors[field.name] && (
                                            <p
                                                id={`${field.name}-error`}
                                                role="alert"
                                                className="mt-2 text-sm text-red-700"
                                            >
                                                {errors[field.name]}
                                            </p>
                                        )}
                                    </div>
                                ))}
                            </fieldset>
                            <fieldset className="grid gap-5 border-t border-slate-100 pt-5 md:grid-cols-2">
                                <legend className="font-semibold">Operasional</legend>
                                <div>
                                    <label htmlFor="condition" className="text-sm font-medium">
                                        Kondisi
                                    </label>
                                    <select
                                        id="condition"
                                        name="condition"
                                        defaultValue={asset?.condition ?? 'good'}
                                        className={inputClass}
                                        aria-invalid={!!errors.condition}
                                    >
                                        {conditions.map((condition) => (
                                            <option key={condition} value={condition}>
                                                {conditionLabels[condition]}
                                            </option>
                                        ))}
                                    </select>
                                    {errors.condition && (
                                        <p role="alert" className="mt-2 text-sm text-red-700">
                                            {errors.condition}
                                        </p>
                                    )}
                                </div>
                                <div>
                                    <label htmlFor="status" className="text-sm font-medium">
                                        Status
                                    </label>
                                    <select
                                        id="status"
                                        name="status"
                                        defaultValue={asset?.status ?? 'available'}
                                        className={inputClass}
                                        aria-invalid={!!errors.status}
                                    >
                                        {statuses.map((status) => (
                                            <option key={status} value={status}>
                                                {assetStatusLabels[status]}
                                            </option>
                                        ))}
                                    </select>
                                    {errors.status && (
                                        <p role="alert" className="mt-2 text-sm text-red-700">
                                            {errors.status}
                                        </p>
                                    )}
                                </div>
                                <div className="md:col-span-2">
                                    <label htmlFor="location_id" className="text-sm font-medium">
                                        Lokasi (opsional)
                                    </label>
                                    <select
                                        id="location_id"
                                        name="location_id"
                                        defaultValue={asset?.location_id ?? ''}
                                        className={inputClass}
                                        aria-invalid={!!errors.location_id}
                                    >
                                        <option value="">Belum ditentukan</option>
                                        {locations.map((location) => (
                                            <option key={location.id} value={location.id}>
                                                {location.label}
                                                {location.is_active ? '' : ' (nonaktif, pilihan lama)'}
                                            </option>
                                        ))}
                                    </select>
                                    {errors.location_id && (
                                        <p role="alert" className="mt-2 text-sm text-red-700">
                                            {errors.location_id}
                                        </p>
                                    )}
                                </div>
                                <div className="md:col-span-2">
                                    <label htmlFor="notes" className="text-sm font-medium">
                                        Catatan aset (opsional)
                                    </label>
                                    <textarea
                                        id="notes"
                                        name="notes"
                                        maxLength={10000}
                                        rows={4}
                                        defaultValue={asset?.notes ?? ''}
                                        className={inputClass}
                                        aria-invalid={!!errors.notes}
                                    />
                                    {errors.notes && (
                                        <p role="alert" className="mt-2 text-sm text-red-700">
                                            {errors.notes}
                                        </p>
                                    )}
                                </div>
                                {asset && (
                                    <div className="md:col-span-2">
                                        <label htmlFor="change_note" className="text-sm font-medium">
                                            Catatan perubahan (opsional)
                                        </label>
                                        <textarea
                                            id="change_note"
                                            name="change_note"
                                            maxLength={2000}
                                            rows={3}
                                            className={inputClass}
                                            aria-invalid={!!errors.change_note}
                                        />
                                        <p className="mt-2 text-xs text-slate-500">
                                            Jelaskan alasan perubahan untuk riwayat aset.
                                        </p>
                                        {errors.change_note && (
                                            <p role="alert" className="mt-2 text-sm text-red-700">
                                                {errors.change_note}
                                            </p>
                                        )}
                                    </div>
                                )}
                            </fieldset>
                            <div className="flex items-center gap-4 border-t border-slate-100 pt-5">
                                <button
                                    disabled={processing}
                                    className="rounded-lg bg-indigo-600 px-5 py-2.5 text-sm font-semibold text-white hover:bg-indigo-700 disabled:opacity-60"
                                >
                                    {processing ? 'Menyimpan...' : 'Simpan aset'}
                                </button>
                                <Link
                                    href={asset ? `/assets/${asset.id}` : '/assets'}
                                    className="text-sm text-slate-600"
                                >
                                    Batal
                                </Link>
                            </div>
                        </div>
                    )}
                </Form>
            )}
        </AppLayout>
    );
}
