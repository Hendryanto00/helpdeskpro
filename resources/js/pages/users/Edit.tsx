import UserForm from '../../components/UserForm';
import type { Role, UserAccount } from '../../components/UserForm';
import AppLayout from '../../layouts/AppLayout';

export default function Edit({
    user,
    roles,
    role_ids,
    is_self,
}: {
    user: UserAccount;
    roles: Role[];
    role_ids: number[];
    is_self: boolean;
}) {
    return (
        <AppLayout title="Edit pengguna">
            <h1 className="text-2xl font-semibold">Edit pengguna</h1>
            <p className="mt-2 text-sm text-slate-600">
                Perbarui identitas, role, dan status akun. Password tetap sama.
            </p>
            <UserForm key={user.id} user={user} roles={roles} roleIds={role_ids} isSelf={is_self} />
        </AppLayout>
    );
}
