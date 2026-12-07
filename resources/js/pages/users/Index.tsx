import { Form, Link } from '@inertiajs/react';
import type { UserAccount } from '../../components/UserForm';
import AppLayout from '../../layouts/AppLayout';

interface Props {
    search: string;
    users: { data: UserAccount[]; total: number; links: { url: string | null; label: string; active: boolean }[] };
}

export default function Index({ users, search }: Props) {
    return (
        <AppLayout title="Pengguna">
            <div className="flex flex-wrap items-center justify-between gap-4">
                <div>
                    <h1 className="text-2xl font-semibold">Pengguna</h1>
                    <p className="mt-2 text-sm text-slate-600">
                        Kelola akun dan hak akses tim. Total {users.total} pengguna.
                    </p>
                </div>
                <Link
                    href="/users/create"
                    className="rounded-lg bg-indigo-600 px-4 py-2.5 text-sm font-semibold text-white hover:bg-indigo-700"
                >
                    Tambah pengguna
                </Link>
            </div>
            <Form action="/users" method="get" className="my-6 flex flex-wrap items-end gap-3">
                {({ processing }) => (
                    <>
                        <div className="w-full max-w-sm">
                            <label htmlFor="search" className="text-sm font-medium">
                                Cari nama atau email
                            </label>
                            <input
                                id="search"
                                name="search"
                                defaultValue={search}
                                maxLength={150}
                                type="search"
                                className="mt-2 w-full rounded-lg border border-slate-300 bg-white px-3 py-2 outline-none focus:ring-2 focus:ring-indigo-200"
                            />
                        </div>
                        <button
                            disabled={processing}
                            className="rounded-lg border border-slate-300 bg-white px-4 py-2 text-sm font-medium disabled:opacity-60"
                        >
                            Cari
                        </button>
                        {search && (
                            <Link href="/users" className="px-2 py-2 text-sm text-indigo-600">
                                Reset
                            </Link>
                        )}
                    </>
                )}
            </Form>
            <div className="overflow-x-auto rounded-xl border border-slate-200 bg-white">
                <table className="w-full text-left text-sm">
                    <thead className="border-b border-slate-200 bg-slate-50 text-slate-600">
                        <tr>
                            <th className="px-5 py-4 font-medium">Pengguna</th>
                            <th className="px-5 py-4 font-medium">Role</th>
                            <th className="px-5 py-4 font-medium">Status</th>
                            <th className="px-5 py-4 font-medium">Tindakan</th>
                        </tr>
                    </thead>
                    <tbody className="divide-y divide-slate-100">
                        {users.data.map((user) => (
                            <tr key={user.id}>
                                <td className="px-5 py-4">
                                    <p className="font-medium">{user.name}</p>
                                    <p className="mt-1 text-slate-500">{user.email}</p>
                                </td>
                                <td className="px-5 py-4">
                                    <div className="flex flex-wrap gap-2">
                                        {user.roles?.map((role) => (
                                            <span
                                                key={role.id}
                                                className="rounded-md bg-indigo-50 px-2 py-1 text-xs text-indigo-700"
                                            >
                                                {role.name}
                                            </span>
                                        ))}
                                    </div>
                                </td>
                                <td className="px-5 py-4">
                                    <span className={user.is_active ? 'text-emerald-700' : 'text-slate-500'}>
                                        {user.is_active ? 'Aktif' : 'Nonaktif'}
                                    </span>
                                </td>
                                <td className="px-5 py-4">
                                    <Link
                                        href={`/users/${user.id}/edit`}
                                        aria-label={`Edit ${user.name}`}
                                        className="font-medium text-indigo-600 hover:underline"
                                    >
                                        Edit
                                    </Link>
                                </td>
                            </tr>
                        ))}
                        {users.data.length === 0 && (
                            <tr>
                                <td colSpan={4} className="px-5 py-12 text-center text-slate-500">
                                    {search ? 'Tidak ada pengguna yang cocok dengan pencarian.' : 'Belum ada pengguna.'}
                                </td>
                            </tr>
                        )}
                    </tbody>
                </table>
            </div>
            <nav aria-label="Halaman pengguna" className="mt-6 flex flex-wrap gap-2">
                {users.links.map((link, index) => {
                    const label = link.label
                        .replace('&laquo; Previous', 'Sebelumnya')
                        .replace('Next &raquo;', 'Berikutnya');
                    return link.url ? (
                        <Link
                            key={index}
                            href={link.url}
                            aria-current={link.active ? 'page' : undefined}
                            className={`rounded-lg border px-3 py-2 text-sm ${link.active ? 'border-indigo-600 bg-indigo-600 text-white' : 'border-slate-300 bg-white text-slate-700 hover:bg-slate-100'}`}
                        >
                            {label}
                        </Link>
                    ) : (
                        <span key={index} className="px-3 py-2 text-sm text-slate-400">
                            {label}
                        </span>
                    );
                })}
            </nav>
        </AppLayout>
    );
}
