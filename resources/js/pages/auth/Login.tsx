import { Form, Head, Link } from '@inertiajs/react';
import Brand from '../../components/Brand';
import Icon from '../../components/Icon';

export default function Login() {
    return (
        <div className="grid min-h-screen bg-white text-slate-900 lg:grid-cols-2">
            <Head title="Masuk | HelpDeskPro" />
            <aside className="relative hidden flex-col justify-between overflow-hidden bg-slate-950 p-12 text-white lg:flex xl:p-16">
                <div
                    aria-hidden="true"
                    className="absolute -right-24 top-32 size-96 rounded-full bg-indigo-600/25 blur-3xl"
                />
                <Link href="/" className="relative inline-flex items-center gap-3 text-lg font-semibold">
                    <span className="rounded-xl bg-indigo-500/20 p-2.5 text-indigo-300">
                        <Icon name="ticket" className="size-6" />
                    </span>
                    HelpDeskPro
                </Link>
                <div className="relative max-w-lg">
                    <p className="text-xs font-medium uppercase tracking-[0.2em] text-indigo-300">
                        Satu ruang kerja untuk layanan TI
                    </p>
                    <h2 className="mt-6 text-4xl font-semibold leading-tight tracking-tight xl:text-5xl">
                        Setiap laporan punya arah.
                        <br />
                        <span className="text-indigo-300">Setiap perangkat punya catatan.</span>
                    </h2>
                    <p className="mt-6 text-sm leading-8 text-slate-400">
                        Dari kendala pertama sampai konfirmasi penyelesaian, temukan informasi yang Anda butuhkan di
                        satu tempat.
                    </p>
                    <div className="mt-10 grid gap-4">
                        {[
                            'Laporan dan percakapan tercatat dalam tiket',
                            'Menu sesuai role dan tanggung jawab Anda',
                            'Inventaris terhubung dengan kebutuhan bantuan',
                        ].map((text) => (
                            <p key={text} className="flex items-center gap-3 text-sm text-slate-300">
                                <Icon name="check" className="size-4 text-indigo-300" />
                                {text}
                            </p>
                        ))}
                    </div>
                </div>
                <p className="relative text-xs text-slate-500">HelpDeskPro · Layanan internal organisasi</p>
            </aside>
            <main className="flex min-h-screen flex-col px-6 py-7 sm:px-12">
                <div className="flex items-center justify-between gap-4">
                    <div className="lg:hidden">
                        <Brand />
                    </div>
                    <Link href="/" className="ml-auto text-xs font-medium text-slate-500 hover:text-indigo-700">
                        Kembali ke halaman utama
                    </Link>
                </div>
                <div className="mx-auto flex w-full max-w-sm flex-1 flex-col justify-center py-12">
                    <span className="inline-flex size-12 items-center justify-center rounded-2xl bg-indigo-50 text-indigo-600">
                        <Icon name="shield" className="size-6" />
                    </span>
                    <h1 className="mt-6 text-3xl font-semibold tracking-tight">Selamat datang kembali.</h1>
                    <p className="mt-3 text-sm leading-7 text-slate-500">
                        Masuk menggunakan akun dari Administrator TI. Ruang kerja akan menyesuaikan peran Anda.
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
                                        Email kantor
                                    </label>
                                    <input
                                        id="email"
                                        name="email"
                                        type="email"
                                        autoComplete="username"
                                        placeholder="nama@perusahaan.com"
                                        required
                                        maxLength={190}
                                        autoFocus
                                        aria-invalid={!!errors.email}
                                        aria-describedby={errors.email ? 'email-error' : undefined}
                                        className="mt-2 block w-full rounded-xl border border-slate-300 bg-white px-4 py-3 text-sm outline-none focus:border-indigo-500 focus:ring-2 focus:ring-indigo-100"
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
                                        placeholder="Masukkan password Anda"
                                        required
                                        aria-invalid={!!errors.password}
                                        aria-describedby={errors.password ? 'password-error' : undefined}
                                        className="mt-2 block w-full rounded-xl border border-slate-300 bg-white px-4 py-3 text-sm outline-none focus:border-indigo-500 focus:ring-2 focus:ring-indigo-100"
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
                                    className="mt-1 flex items-center justify-center gap-3 rounded-xl bg-indigo-600 px-4 py-3.5 text-sm font-semibold text-white hover:bg-indigo-700 disabled:opacity-60"
                                >
                                    {processing ? 'Memproses...' : 'Masuk ke ruang kerja'}
                                    <Icon name="arrow" className="size-4" />
                                </button>
                            </>
                        )}
                    </Form>
                    <p className="mt-7 rounded-xl bg-slate-50 p-4 text-xs leading-6 text-slate-500">
                        Belum memiliki akun atau lupa password? Hubungi Administrator TI untuk bantuan akses.
                    </p>
                </div>
                <p className="text-center text-[11px] text-slate-400">
                    Akses layanan dan data sesuai kewenangan akun Anda.
                </p>
            </main>
        </div>
    );
}
