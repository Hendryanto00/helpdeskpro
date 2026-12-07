import TicketCategoryForm from '../../components/TicketCategoryForm';
import AppLayout from '../../layouts/AppLayout';

export default function Create() {
    return (
        <AppLayout title="Tambah kategori tiket">
            <h1 className="text-2xl font-semibold">Tambah kategori tiket</h1>
            <p className="mt-2 text-sm text-slate-600">
                Kelompokkan jenis masalah agar permintaan bantuan lebih mudah ditangani.
            </p>
            <TicketCategoryForm />
        </AppLayout>
    );
}
