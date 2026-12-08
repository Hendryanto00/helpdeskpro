import { Form, Link } from '@inertiajs/react';
import { useState } from 'react';

export interface TicketCategory {
    id: number;
    name: string;
    description: string | null;
    is_active: boolean;
}

export default function TicketCategoryForm({ category }: { category?: TicketCategory }) {
    const [active, setActive] = useState(category?.is_active ?? true);
    const inputClass =
        'mt-2 block w-full rounded-lg border border-slate-300 px-3 py-2.5 outline-none focus:border-indigo-500 focus:ring-2 focus:ring-indigo-200';
    return (
        <Form
            action={category ? `/ticket-categories/${category.id}` : '/ticket-categories'}
            method={category ? 'put' : 'post'}
            onBefore={() =>
                !category?.is_active ||
                active ||
                window.confirm('Nonaktifkan kategori ini? Data kategori tetap disimpan untuk menjaga histori.')
            }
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
                            defaultValue={category?.name}
                            required
                            maxLength={100}
                            autoFocus
                            className={inputClass}
                            aria-invalid={!!errors.name}
                            aria-describedby="name-help name-error"
                        />
                        <p id="name-help" className="mt-2 text-sm text-slate-500">
                            Contoh: Hardware, Software, Jaringan, atau Akun. Nama kategori harus unik.
                        </p>
                        {errors.name && (
                            <p id="name-error" role="alert" className="mt-2 text-sm text-red-700">
                                {errors.name}
                            </p>
                        )}
                    </div>
                    <div>
                        <label htmlFor="description" className="text-sm font-medium">
                            Deskripsi <span className="font-normal text-slate-500">(opsional)</span>
                        </label>
                        <textarea
                            id="description"
                            name="description"
                            defaultValue={category?.description ?? ''}
                            maxLength={2000}
                            rows={5}
                            className={inputClass}
                            aria-invalid={!!errors.description}
                            aria-describedby="description-help description-error"
                        />
                        <p id="description-help" className="mt-2 text-sm text-slate-500">
                            Jelaskan cakupan masalah dan contoh singkat. Keterangan ini ditampilkan kepada pelapor saat
                            memilih kategori dan membaca detail tiket. Maksimal 2.000 karakter.
                        </p>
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
                                checked={active}
                                onChange={(event) => setActive(event.target.checked)}
                                className="size-4 accent-indigo-600"
                                aria-describedby="active-help"
                            />
                            Kategori aktif
                        </label>
                        <p id="active-help" className="mt-2 text-sm text-slate-500">
                            Kategori nonaktif tetap disimpan agar histori tiket tidak hilang.
                        </p>
                        {errors.is_active && (
                            <p role="alert" className="mt-2 text-sm text-red-700">
                                {errors.is_active}
                            </p>
                        )}
                    </div>
                    <div className="flex flex-wrap items-center gap-4 border-t border-slate-100 pt-5">
                        <button
                            type="submit"
                            disabled={processing}
                            className="rounded-lg bg-indigo-600 px-5 py-2.5 text-sm font-semibold text-white hover:bg-indigo-700 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-indigo-600 disabled:opacity-60"
                        >
                            {processing ? 'Menyimpan...' : 'Simpan kategori'}
                        </button>
                        <Link
                            href="/ticket-categories"
                            className="text-sm font-medium text-slate-600 hover:text-slate-900"
                        >
                            Batal
                        </Link>
                    </div>
                </div>
            )}
        </Form>
    );
}
