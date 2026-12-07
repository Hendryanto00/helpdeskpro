import UserForm from '../../components/UserForm';
import type { Role } from '../../components/UserForm';
import AppLayout from '../../layouts/AppLayout';

export default function Create({ roles }: { roles: Role[] }) {
    return (
        <AppLayout title="Tambah pengguna">
            <h1 className="text-2xl font-semibold">Tambah pengguna</h1>
            <p className="mt-2 text-sm text-slate-600">Buat akun dan tentukan aksesnya ke HelpDeskPro.</p>
            <UserForm roles={roles} />
        </AppLayout>
    );
}
