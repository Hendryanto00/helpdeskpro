import { Form, Head } from '@inertiajs/react';

export default function Login() {
    return (
        <main className="flex min-h-screen items-center justify-center bg-slate-50 px-6 py-12 text-slate-900">
            <Head title="Masuk — HelpDeskPro" />
            <div className="w-full max-w-md rounded-2xl border border-slate-200 bg-white p-8 shadow-sm">
                <p className="text-sm font-semibold tracking-wide text-indigo-600">HelpDeskPro</p>
                <h1 className="mt-4 text-2xl font-semibold">Masuk ke akun Anda</h1>
                <p className="mt-2 text-sm text-slate-600">
                    Gunakan akun yang diberikan administrator untuk mengakses layanan TI.
                </p>
                <Form
                    action="/login"
                    method="post"
                    resetOnError={['password']}
                    resetOnSuccess={['password']}
                    className="mt-8 flex flex-col gap-5"
                >
                    {({ errors, processing }) => (
                        <>
                            <div>
                                <label htmlFor="email" className="text-sm font-medium">
                                    Email
                                </label>
                                <input
                                    id="email"
                                    name="email"
                                    type="email"
                                    autoComplete="username"
                                    required
                                    maxLength={190}
                                    autoFocus
                                    aria-invalid={!!errors.email}
                                    aria-describedby={errors.email ? 'email-error' : undefined}
                                    className="mt-2 block w-full rounded-lg border border-slate-300 px-3 py-2.5 outline-none focus:border-indigo-500 focus:ring-2 focus:ring-indigo-200"
                                />
                                {errors.email && (
                                    <p id="email-error" role="alert" className="mt-2 text-sm text-red-700">
                                        {errors.email}
                                    </p>
                                )}
                            </div>
                            <div>
                                <label htmlFor="password" className="text-sm font-medium">
                                    Password
                                </label>
                                <input
                                    id="password"
                                    name="password"
                                    type="password"
                                    autoComplete="current-password"
                                    required
                                    aria-invalid={!!errors.password}
                                    aria-describedby={errors.password ? 'password-error' : undefined}
                                    className="mt-2 block w-full rounded-lg border border-slate-300 px-3 py-2.5 outline-none focus:border-indigo-500 focus:ring-2 focus:ring-indigo-200"
                                />
                                {errors.password && (
                                    <p id="password-error" role="alert" className="mt-2 text-sm text-red-700">
                                        {errors.password}
                                    </p>
                                )}
                            </div>
                            <button
                                type="submit"
                                disabled={processing}
                                className="rounded-lg bg-indigo-600 px-4 py-3 text-sm font-semibold text-white hover:bg-indigo-700 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-indigo-600 disabled:opacity-60"
                            >
                                {processing ? 'Memproses...' : 'Masuk'}
                            </button>
                        </>
                    )}
                </Form>
                <p className="mt-6 text-sm text-slate-500">
                    Belum memiliki akun atau lupa password? Hubungi administrator TI.
                </p>
            </div>
        </main>
    );
}
