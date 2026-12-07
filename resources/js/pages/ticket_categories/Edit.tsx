import TicketCategoryForm from '../../components/TicketCategoryForm';
import type { TicketCategory } from '../../components/TicketCategoryForm';
import AppLayout from '../../layouts/AppLayout';

export default function Edit({ category }: { category: TicketCategory }) {
    return (
        <AppLayout title="Edit kategori tiket">
            <h1 className="text-2xl font-semibold">Edit kategori tiket</h1>
            <p className="mt-2 text-sm text-slate-600">Perbarui nama, deskripsi, dan status kategori.</p>
            <TicketCategoryForm key={category.id} category={category} />
        </AppLayout>
    );
}
