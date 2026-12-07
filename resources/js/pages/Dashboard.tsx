import AppLayout from '../layouts/AppLayout';
import { Link } from '@inertiajs/react';

export default function Dashboard({ name }: { name: string }) {
    return (
        <AppLayout title="Beranda">
            <h1 className="text-2xl font-semibold">Selamat datang, {name}</h1>
            <p className="mt-3 text-slate-600">
                Butuh bantuan TI? Buat tiket dan pantau permintaan Anda dari satu tempat.
            </p>
            <div className="mt-6 flex flex-wrap gap-3">
                <Link
                    href="/tickets/create"
                    className="rounded-lg bg-indigo-600 px-5 py-2.5 text-sm font-semibold text-white hover:bg-indigo-700"
                >
                    Buat tiket
                </Link>
                <Link
                    href="/tickets"
                    className="rounded-lg border border-slate-300 bg-white px-5 py-2.5 text-sm font-medium"
                >
                    Lihat Tiket Saya
                </Link>
            </div>
        </AppLayout>
    );
}
