import AppLayout from '../layouts/AppLayout';

export default function Dashboard({ name }: { name: string }) {
    return (
        <AppLayout title="Beranda">
            <h1 className="text-2xl font-semibold">Selamat datang, {name}</h1>
            <p className="mt-3 text-slate-600">Fitur tiket dan inventaris aset akan tersedia pada tahap berikutnya.</p>
        </AppLayout>
    );
}
