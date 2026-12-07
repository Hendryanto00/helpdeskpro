import { Form, Head } from '@inertiajs/react';

export default function Dashboard({ name }: { name: string }) {
    return (
        <div className="min-h-screen bg-slate-50 text-slate-900">
            <Head title="Beranda — HelpDeskPro" />
            <header className="border-b border-slate-200 bg-white">
                <div className="mx-auto flex max-w-5xl items-center justify-between gap-4 px-6 py-4">
                    <span className="font-semibold text-indigo-600">HelpDeskPro</span>
                    <Form action="/logout" method="post">
                        {({ processing }) => (
                            <button
                                disabled={processing}
                                className="rounded-lg border border-slate-300 px-4 py-2 text-sm font-medium hover:bg-slate-50 focus-visible:outline-2 focus-visible:outline-indigo-600 disabled:opacity-60"
                            >
                                {processing ? 'Memproses...' : 'Keluar'}
                            </button>
                        )}
                    </Form>
                </div>
            </header>
            <main className="mx-auto max-w-5xl px-6 py-12">
                <h1 className="text-2xl font-semibold">Selamat datang, {name}</h1>
                <p className="mt-3 text-slate-600">
                    Anda berhasil masuk. Fitur tiket dan inventaris aset akan tersedia pada tahap berikutnya.
                </p>
            </main>
        </div>
    );
}
