import { useState } from 'react';
import { Form, Link, usePage } from '@inertiajs/react';
import { assetStatusLabels } from '../../components/AssetMeta';
import { AttachmentInput } from '../../components/TicketAttachments';
import { priorityLabels } from '../../components/TicketMeta';
import type { TicketCategoryOption, TicketPriority } from '../../components/TicketMeta';
import type { AssetStatus } from '../../types/assets';
import AppLayout from '../../layouts/AppLayout';

interface Props {
    categories: TicketCategoryOption[];
    priorities: TicketPriority[];
    assets: { id: number; asset_code: string; name: string; status: AssetStatus }[];
    can_select_any_assets: boolean;
}

export default function Create({ categories, priorities, assets, can_select_any_assets }: Props) {
    const { can_manage_ticket_categories } = usePage<{ can_manage_ticket_categories: boolean }>().props;
    const [categoryId, setCategoryId] = useState('');
    const selectedCategory = categories.find((category) => String(category.id) === categoryId);
    const inputClass =
        'mt-2 block w-full rounded-lg border border-slate-300 bg-white px-3 py-2.5 outline-none focus:border-indigo-500 focus:ring-2 focus:ring-indigo-200';
    return (
        <AppLayout title="Buat tiket">
            <Link href="/tickets" className="text-sm font-medium text-indigo-600 hover:underline">
                Kembali ke Tiket Saya
            </Link>
            <h1 className="mt-4 text-2xl font-semibold">Buat tiket bantuan</h1>
            <p className="mt-2 text-sm text-slate-600">Ceritakan kendala Anda agar tim TI dapat menanganinya.</p>
            {categories.length === 0 ? (
                <div
                    role="status"
                    className="mt-6 max-w-2xl rounded-xl border border-amber-200 bg-amber-50 p-6 text-amber-900"
                >
                    <h2 className="font-semibold">Belum ada kategori aktif</h2>
                    <p className="mt-2 text-sm">
                        Kategori diperlukan untuk membuat tiket. Hubungi administrator agar kategori disiapkan.
                    </p>
                    {can_manage_ticket_categories && (
                        <Link
                            href="/ticket-categories/create"
                            className="mt-4 inline-block text-sm font-semibold underline"
                        >
                            Tambah kategori tiket
                        </Link>
                    )}
                </div>
            ) : (
                <Form
                    action="/tickets"
                    method="post"
                    encType="multipart/form-data"
                    className="mt-6 max-w-3xl rounded-2xl border border-slate-200 bg-white p-6 sm:p-8"
                >
                    {({ errors, processing }) => (
                        <div className="flex flex-col gap-6">
                            <div>
                                <label htmlFor="subject" className="text-sm font-medium">
                                    Judul masalah
                                </label>
                                <input
                                    id="subject"
                                    name="subject"
                                    required
                                    maxLength={200}
                                    autoFocus
                                    placeholder="Contoh: Laptop tidak bisa terhubung ke Wi-Fi"
                                    className={inputClass}
                                    aria-invalid={!!errors.subject}
                                    aria-describedby={errors.subject ? 'subject-error' : undefined}
                                />
                                {errors.subject && (
                                    <p id="subject-error" role="alert" className="mt-2 text-sm text-red-700">
                                        {errors.subject}
                                    </p>
                                )}
                            </div>
                            <div>
                                <label htmlFor="category_id" className="text-sm font-medium">
                                    Kategori
                                </label>
                                <select
                                    id="category_id"
                                    name="category_id"
                                    value={categoryId}
                                    onChange={(event) => setCategoryId(event.target.value)}
                                    required
                                    className={inputClass}
                                    aria-invalid={!!errors.category_id}
                                    aria-describedby={
                                        errors.category_id ? 'category-help category-error' : 'category-help'
                                    }
                                >
                                    <option value="" disabled>
                                        Pilih kategori masalah
                                    </option>
                                    {categories.map((category) => (
                                        <option key={category.id} value={category.id}>
                                            {category.name}
                                        </option>
                                    ))}
                                </select>
                                <div
                                    id="category-help"
                                    aria-live="polite"
                                    className="mt-3 rounded-xl border border-indigo-100 bg-indigo-50/70 p-4 text-sm leading-6"
                                >
                                    {selectedCategory ? (
                                        <>
                                            <p className="font-semibold text-indigo-900">
                                                Tentang kategori {selectedCategory.name}
                                            </p>
                                            <p className="mt-1 whitespace-pre-line text-slate-600">
                                                {selectedCategory.description?.trim() ||
                                                    'Administrator belum menambahkan keterangan untuk kategori ini. Pilih jika namanya paling sesuai dengan kendala Anda, lalu jelaskan detailnya pada deskripsi masalah.'}
                                            </p>
                                        </>
                                    ) : (
                                        <p className="text-slate-600">
                                            Pilih kategori untuk membaca cakupan masalahnya. Keterangan kategori
                                            membantu Anda mengarahkan laporan ke jenis kendala yang sesuai.
                                        </p>
                                    )}
                                </div>
                                {errors.category_id && (
                                    <p id="category-error" role="alert" className="mt-2 text-sm text-red-700">
                                        {errors.category_id}
                                    </p>
                                )}
                            </div>
                            <div>
                                <label htmlFor="priority" className="text-sm font-medium">
                                    Prioritas
                                </label>
                                <select
                                    id="priority"
                                    name="priority"
                                    defaultValue="medium"
                                    required
                                    className={inputClass}
                                    aria-invalid={!!errors.priority}
                                    aria-describedby="priority-help"
                                >
                                    {priorities.map((priority) => (
                                        <option key={priority} value={priority}>
                                            {priorityLabels[priority]}
                                        </option>
                                    ))}
                                </select>
                                <p id="priority-help" className="mt-2 text-sm text-slate-500">
                                    Pilih sesuai dampaknya terhadap pekerjaan. Urgent untuk kendala yang sangat
                                    mendesak.
                                </p>
                                {errors.priority && (
                                    <p role="alert" className="mt-2 text-sm text-red-700">
                                        {errors.priority}
                                    </p>
                                )}
                            </div>
                            <div>
                                <label htmlFor="asset_id" className="text-sm font-medium">
                                    Aset terkait (opsional)
                                </label>
                                <select
                                    id="asset_id"
                                    name="asset_id"
                                    defaultValue=""
                                    className={inputClass}
                                    aria-invalid={!!errors.asset_id}
                                    aria-describedby={errors.asset_id ? 'asset-error' : 'asset-help'}
                                >
                                    <option value="">Tidak terkait aset</option>
                                    {assets.map((asset) => (
                                        <option key={asset.id} value={asset.id}>
                                            {asset.asset_code} — {asset.name} ({assetStatusLabels[asset.status]})
                                        </option>
                                    ))}
                                </select>
                                <p id="asset-help" className="mt-2 text-sm text-slate-500">
                                    {can_select_any_assets
                                        ? 'Staf internal dapat memilih aset nonarsip.'
                                        : 'Anda hanya dapat memilih aset nonarsip yang sedang ditugaskan kepada Anda.'}
                                </p>
                                {assets.length === 0 && (
                                    <p className="mt-2 text-sm text-slate-500">
                                        Tidak ada aset nonarsip yang dapat dipilih.
                                    </p>
                                )}
                                {errors.asset_id && (
                                    <p id="asset-error" role="alert" className="mt-2 text-sm text-red-700">
                                        {errors.asset_id}
                                    </p>
                                )}
                            </div>
                            <div>
                                <label htmlFor="description" className="text-sm font-medium">
                                    Deskripsi masalah
                                </label>
                                <textarea
                                    id="description"
                                    name="description"
                                    required
                                    maxLength={10000}
                                    rows={8}
                                    placeholder="Jelaskan apa yang terjadi, kapan mulai terjadi, dan langkah yang sudah dicoba."
                                    className={inputClass}
                                    aria-invalid={!!errors.description}
                                    aria-describedby="description-help"
                                />
                                <p id="description-help" className="mt-2 text-sm text-slate-500">
                                    Maksimal 10.000 karakter.
                                </p>
                                {errors.description && (
                                    <p role="alert" className="mt-2 text-sm text-red-700">
                                        {errors.description}
                                    </p>
                                )}
                            </div>
                            <AttachmentInput id="ticket-attachments" errors={errors} />
                            <div className="flex items-center gap-4 border-t border-slate-100 pt-5">
                                <button
                                    type="submit"
                                    disabled={processing}
                                    className="rounded-lg bg-indigo-600 px-5 py-2.5 text-sm font-semibold text-white hover:bg-indigo-700 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-indigo-600 disabled:opacity-60"
                                >
                                    {processing ? 'Mengirim...' : 'Kirim tiket'}
                                </button>
                                <Link href="/tickets" className="text-sm font-medium text-slate-600">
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
