import { Form, Link } from '@inertiajs/react';

export interface Role {
    id: number;
    slug: string;
    name: string;
}
export interface UserAccount {
    id: number;
    name: string;
    email: string;
    is_active: boolean;
    roles?: Role[];
}

export default function UserForm({
    roles,
    user,
    roleIds,
    isSelf = false,
}: {
    roles: Role[];
    user?: UserAccount;
    roleIds?: number[];
    isSelf?: boolean;
}) {
    const selected = roleIds ?? roles.filter((role) => role.slug === 'requester').map((role) => role.id);
    const inputClass =
        'mt-2 block w-full rounded-lg border border-slate-300 px-3 py-2.5 outline-none focus:border-indigo-500 focus:ring-2 focus:ring-indigo-200';
    return (
        <Form
            action={user ? `/users/${user.id}` : '/users'}
            method={user ? 'put' : 'post'}
            resetOnError={['password']}
            className="mt-6 max-w-2xl rounded-xl border border-slate-200 bg-white p-6"
        >
            {({ errors, processing }) => (
                <div className="flex flex-col gap-6">
                    <div>
                        <label htmlFor="name" className="text-sm font-medium">
                            Nama lengkap
                        </label>
                        <input
                            id="name"
                            name="name"
                            defaultValue={user?.name}
                            required
                            maxLength={150}
                            autoComplete="name"
                            className={inputClass}
                            aria-invalid={!!errors.name}
                            aria-describedby={errors.name ? 'name-error' : undefined}
                        />
                        {errors.name && (
                            <p id="name-error" role="alert" className="mt-2 text-sm text-red-700">
                                {errors.name}
                            </p>
                        )}
                    </div>
                    <div>
                        <label htmlFor="email" className="text-sm font-medium">
                            Email
                        </label>
                        <input
                            id="email"
                            name="email"
                            type="email"
                            defaultValue={user?.email}
                            required
                            maxLength={190}
                            autoComplete="email"
                            className={inputClass}
                            aria-invalid={!!errors.email}
                            aria-describedby={errors.email ? 'email-error' : undefined}
                        />
                        {errors.email && (
                            <p id="email-error" role="alert" className="mt-2 text-sm text-red-700">
                                {errors.email}
                            </p>
                        )}
                    </div>
                    {!user && (
                        <div>
                            <label htmlFor="password" className="text-sm font-medium">
                                Password awal
                            </label>
                            <input
                                id="password"
                                name="password"
                                type="password"
                                required
                                minLength={12}
                                autoComplete="new-password"
                                className={inputClass}
                                aria-invalid={!!errors.password}
                            />
                            <p className="mt-2 text-sm text-slate-500">
                                Minimal 12 karakter. Sampaikan melalui kanal pribadi.
                            </p>
                            {errors.password && (
                                <p role="alert" className="mt-2 text-sm text-red-700">
                                    {errors.password}
                                </p>
                            )}
                        </div>
                    )}
                    <fieldset>
                        <legend className="text-sm font-medium">Role pengguna</legend>
                        <p className="mt-1 text-sm text-slate-500">
                            Pilih minimal satu role. Satu akun dapat memiliki beberapa role.
                        </p>
                        <div className="mt-3 flex flex-col gap-3">
                            {roles.map((role) => {
                                const locked = isSelf && role.slug === 'administrator';
                                return (
                                    <label key={role.id} className="flex items-center gap-3 text-sm">
                                        {locked && <input type="hidden" name="role_ids[]" value={role.id} />}
                                        <input
                                            type="checkbox"
                                            name="role_ids[]"
                                            value={role.id}
                                            defaultChecked={selected.includes(role.id)}
                                            disabled={locked}
                                            className="size-4 accent-indigo-600"
                                        />
                                        {role.name}
                                    </label>
                                );
                            })}
                        </div>
                        {Object.entries(errors)
                            .filter(([key]) => key === 'role_ids' || key.startsWith('role_ids.'))
                            .map(([key, message]) => (
                                <p key={key} role="alert" className="mt-2 text-sm text-red-700">
                                    {message}
                                </p>
                            ))}
                    </fieldset>
                    <div>
                        {isSelf && <input type="hidden" name="is_active" value="1" />}
                        <label className="flex items-center gap-3 text-sm font-medium">
                            <input
                                type="checkbox"
                                name="is_active"
                                value="1"
                                defaultChecked={user?.is_active ?? true}
                                disabled={isSelf}
                                className="size-4 accent-indigo-600"
                            />
                            Akun aktif
                        </label>
                        <p className="mt-2 text-sm text-slate-500">
                            {isSelf
                                ? 'Akun dan role Administrator sendiri harus tetap aktif.'
                                : 'Akun nonaktif tidak dapat login dan kehilangan akses sesi yang sedang berjalan.'}
                        </p>
                        {errors.is_active && (
                            <p role="alert" className="mt-2 text-sm text-red-700">
                                {errors.is_active}
                            </p>
                        )}
                    </div>
                    <div className="flex items-center gap-4 border-t border-slate-100 pt-5">
                        <button
                            disabled={processing}
                            type="submit"
                            className="rounded-lg bg-indigo-600 px-5 py-2.5 text-sm font-semibold text-white hover:bg-indigo-700 disabled:opacity-60"
                        >
                            {processing ? 'Menyimpan...' : 'Simpan pengguna'}
                        </button>
                        <Link href="/users" className="text-sm font-medium text-slate-600">
                            Batal
                        </Link>
                    </div>
                </div>
            )}
        </Form>
    );
}
