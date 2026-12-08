import { Head, Link, usePage } from '@inertiajs/react';
import Brand from '../components/Brand';
import Icon from '../components/Icon';
import { RoleCards, type AuthUser } from '../components/RoleGuide';

export default function Welcome() {
    const { auth_user } = usePage<{ auth_user: AuthUser | null }>().props;
    const destination = auth_user ? '/dashboard' : '/login';
    return (
        <div className="min-h-screen bg-white text-slate-900">
            <Head title="Layanan TI & Inventaris | HelpDeskPro" />
            <header className="border-b border-slate-100">
                <nav
                    aria-label="Navigasi halaman utama"
                    className="mx-auto flex max-w-7xl items-center justify-between gap-4 px-6 py-4 sm:px-10"
                >
                    <Brand />
                    <div className="hidden items-center gap-8 text-sm font-medium text-slate-500 md:flex">
                        <a href="#layanan" className="hover:text-indigo-700">
                            Layanan
                        </a>
                        <a href="#cara-kerja" className="hover:text-indigo-700">
                            Cara kerja
                        </a>
                        <a href="#peran" className="hover:text-indigo-700">
                            Peran & akses
                        </a>
                    </div>
                    <Link
                        href={destination}
                        className="inline-flex items-center gap-2 rounded-xl bg-indigo-600 px-5 py-2.5 text-sm font-semibold text-white hover:bg-indigo-700"
                    >
                        {auth_user ? 'Buka dashboard' : 'Masuk akun'}
                        <Icon name="arrow" className="size-4" />
                    </Link>
                </nav>
            </header>
            <main>
                <section className="relative overflow-hidden border-b border-slate-100 bg-gradient-to-b from-indigo-50/70 to-white">
                    <div
                        aria-hidden="true"
                        className="pointer-events-none absolute -right-40 -top-48 size-[600px] rounded-full bg-indigo-100/70 blur-3xl"
                    />
                    <div className="relative mx-auto grid max-w-7xl items-center gap-14 px-6 py-16 sm:px-10 sm:py-24 lg:grid-cols-2 lg:gap-16">
                        <div>
                            <p className="inline-flex items-center gap-2 rounded-full border border-indigo-100 bg-white px-3 py-1.5 text-xs font-medium text-indigo-700">
                                <span className="size-1.5 rounded-full bg-indigo-500" />
                                Pusat bantuan TI internal
                            </p>
                            <h1 className="mt-7 max-w-xl text-4xl font-semibold leading-[1.13] tracking-tight sm:text-6xl">
                                Kendala TI tercatat.
                                <br />
                                <span className="text-indigo-600">Pekerjaan kembali lancar.</span>
                            </h1>
                            <p className="mt-6 max-w-lg text-base leading-8 text-slate-600">
                                Laporkan masalah, ikuti penanganannya, dan kelola perangkat kantor dalam satu ruang
                                kerja yang mudah dipahami.
                            </p>
                            <div className="mt-8 flex flex-wrap items-center gap-4">
                                <Link
                                    href={destination}
                                    className="inline-flex items-center gap-3 rounded-xl bg-indigo-600 px-6 py-3.5 text-sm font-semibold text-white shadow-lg shadow-indigo-200 hover:bg-indigo-700"
                                >
                                    {auth_user ? 'Masuk ke ruang kerja' : 'Mulai dari akun Anda'}
                                    <Icon name="arrow" className="size-4" />
                                </Link>
                                <a
                                    href="#cara-kerja"
                                    className="px-2 py-3 text-sm font-medium text-slate-600 hover:text-indigo-700"
                                >
                                    Lihat cara kerjanya
                                </a>
                            </div>
                            <p className="mt-5 text-xs leading-6 text-slate-500">
                                Gunakan akun dari Administrator TI. Tidak perlu membuat akun baru.
                            </p>
                        </div>
                        <div className="relative mx-auto w-full max-w-lg lg:ml-auto">
                            <div
                                className="absolute -inset-4 -rotate-3 rounded-[2rem] border border-indigo-100 bg-indigo-100/50"
                                aria-hidden="true"
                            />
                            <div className="relative overflow-hidden rounded-2xl border border-slate-200 bg-white shadow-xl shadow-indigo-900/5">
                                <div className="flex items-center justify-between border-b border-slate-100 bg-slate-50 px-6 py-4">
                                    <div className="flex items-center gap-2">
                                        <span className="size-2 rounded-full bg-slate-300" />
                                        <span className="size-2 rounded-full bg-slate-300" />
                                        <span className="size-2 rounded-full bg-slate-300" />
                                    </div>
                                    <span className="text-[10px] font-medium uppercase tracking-widest text-slate-400">
                                        Ilustrasi alur layanan
                                    </span>
                                </div>
                                <div className="p-6 sm:p-8">
                                    <div className="flex items-start justify-between gap-4">
                                        <div>
                                            <p className="text-[10px] font-semibold uppercase tracking-[0.16em] text-indigo-600">
                                                Dari laporan sampai tuntas
                                            </p>
                                            <p className="mt-3 text-xl font-semibold">Ada kendala dengan perangkat?</p>
                                        </div>
                                        <span className="rounded-xl bg-indigo-50 p-3 text-indigo-600">
                                            <Icon name="ticket" className="size-6" />
                                        </span>
                                    </div>
                                    <div className="mt-7 space-y-0">
                                        {[
                                            {
                                                label: 'Ceritakan masalahnya',
                                                text: 'Pilih kategori dan sertakan bukti.',
                                                icon: 'ticket' as const,
                                            },
                                            {
                                                label: 'Tim TI mulai menangani',
                                                text: 'Petugas dan perkembangan tercatat.',
                                                icon: 'users' as const,
                                            },
                                            {
                                                label: 'Pantau sampai selesai',
                                                text: 'Balas pesan dan konfirmasi hasilnya.',
                                                icon: 'check' as const,
                                            },
                                        ].map((step, index) => (
                                            <div key={step.label} className="relative flex gap-4 pb-7 last:pb-0">
                                                {index < 2 && (
                                                    <span
                                                        aria-hidden="true"
                                                        className="absolute bottom-0 left-[19px] top-10 w-px bg-indigo-100"
                                                    />
                                                )}
                                                <span
                                                    className={`z-10 grid size-10 shrink-0 place-items-center rounded-full ${index === 2 ? 'bg-emerald-50 text-emerald-600' : 'bg-indigo-50 text-indigo-600'}`}
                                                >
                                                    <Icon name={step.icon} className="size-[18px]" />
                                                </span>
                                                <div className="pt-0.5">
                                                    <p className="text-sm font-semibold">{step.label}</p>
                                                    <p className="mt-1 text-xs leading-5 text-slate-500">{step.text}</p>
                                                </div>
                                            </div>
                                        ))}
                                    </div>
                                    <div className="mt-7 flex items-center gap-3 rounded-xl bg-slate-50 p-4">
                                        <Icon name="shield" className="size-5 shrink-0 text-indigo-600" />
                                        <p className="text-xs leading-5 text-slate-500">
                                            Setiap pengguna mendapat menu dan akses sesuai perannya.
                                        </p>
                                    </div>
                                </div>
                            </div>
                        </div>
                    </div>
                </section>
                <section id="layanan" className="mx-auto max-w-7xl scroll-mt-8 px-6 py-16 sm:px-10 sm:py-20">
                    <p className="text-xs font-semibold uppercase tracking-[0.18em] text-indigo-600">
                        Satu tempat, lebih terarah
                    </p>
                    <h2 className="mt-3 text-3xl font-semibold tracking-tight">
                        Bantuan dan inventaris saling terhubung.
                    </h2>
                    <div className="mt-9 grid gap-5 md:grid-cols-3">
                        {[
                            {
                                icon: 'ticket' as const,
                                title: 'Laporan yang jelas',
                                text: 'Kategori beserta penjelasannya membantu Anda memilih jenis masalah. Tambahkan detail dan lampiran agar tim TI lebih mudah memahami kendala.',
                            },
                            {
                                icon: 'bell' as const,
                                title: 'Perkembangan yang terlihat',
                                text: 'Pantau status, petugas, dan percakapan pada tiket. Notifikasi memberi tahu perubahan yang relevan tanpa perlu mencari informasi di banyak tempat.',
                            },
                            {
                                icon: 'asset' as const,
                                title: 'Perangkat yang tercatat',
                                text: 'Hubungkan kendala dengan aset yang digunakan. Tim berwenang dapat menelusuri kondisi, lokasi, penanggung jawab, dan histori perangkat.',
                            },
                        ].map((feature) => (
                            <article key={feature.title} className="rounded-2xl border border-slate-200 bg-white p-7">
                                <span className="inline-flex rounded-xl bg-indigo-50 p-3 text-indigo-600">
                                    <Icon name={feature.icon} className="size-6" />
                                </span>
                                <h3 className="mt-5 text-lg font-semibold">{feature.title}</h3>
                                <p className="mt-3 text-sm leading-7 text-slate-600">{feature.text}</p>
                            </article>
                        ))}
                    </div>
                </section>
                <section id="cara-kerja" className="scroll-mt-8 border-y border-slate-100 bg-slate-50">
                    <div className="mx-auto max-w-7xl px-6 py-16 sm:px-10">
                        <div className="grid gap-10 lg:grid-cols-[1fr_2fr]">
                            <div>
                                <p className="text-xs font-semibold uppercase tracking-[0.18em] text-indigo-600">
                                    Mulai dengan mudah
                                </p>
                                <h2 className="mt-3 text-3xl font-semibold tracking-tight">
                                    Tiga langkah untuk mendapatkan bantuan.
                                </h2>
                            </div>
                            <ol className="grid gap-7 sm:grid-cols-3">
                                {[
                                    [
                                        'Masuk ke akun',
                                        'Gunakan akun kantor yang telah disiapkan Administrator. Menu akan mengikuti role Anda.',
                                    ],
                                    [
                                        'Buat tiket',
                                        'Pilih kategori, baca keterangannya, lalu jelaskan masalah dan dampaknya pada pekerjaan.',
                                    ],
                                    [
                                        'Ikuti perkembangannya',
                                        'Buka Tiket Saya, balas pertanyaan petugas, dan konfirmasi setelah kendala teratasi.',
                                    ],
                                ].map(([title, text], index) => (
                                    <li key={title}>
                                        <span className="text-sm font-semibold text-indigo-400">0{index + 1}</span>
                                        <h3 className="mt-3 font-semibold">{title}</h3>
                                        <p className="mt-3 text-sm leading-7 text-slate-600">{text}</p>
                                    </li>
                                ))}
                            </ol>
                        </div>
                    </div>
                </section>
                <section id="peran" className="mx-auto max-w-7xl scroll-mt-8 px-6 py-16 sm:px-10 sm:py-20">
                    <p className="text-xs font-semibold uppercase tracking-[0.18em] text-indigo-600">
                        Kenali ruang kerja Anda
                    </p>
                    <h2 className="mt-3 text-3xl font-semibold tracking-tight">Peran berbeda, tugas lebih jelas.</h2>
                    <p className="mb-9 mt-4 max-w-2xl text-sm leading-7 text-slate-600">
                        Semua pengguna aktif dapat membuat tiket pribadi. Fitur tambahan mengikuti role yang diberikan;
                        satu akun dapat memiliki lebih dari satu role.
                    </p>
                    <RoleCards />
                    <p className="mt-5 text-xs leading-6 text-slate-500">
                        Administrator dan Asset Manager tidak otomatis mendapat akses seluruh tiket. Akses penanganan
                        tim memerlukan role IT Support atau Supervisor.
                    </p>
                </section>
                <section className="mx-auto max-w-7xl px-6 pb-16 sm:px-10">
                    <div className="flex flex-wrap items-center justify-between gap-6 rounded-3xl bg-slate-900 px-8 py-10 text-white sm:px-12">
                        <div>
                            <h2 className="text-2xl font-semibold">Mulai dari satu laporan yang jelas.</h2>
                            <p className="mt-3 text-sm text-slate-300">
                                Buka ruang kerja Anda dan temukan bantuan yang dibutuhkan.
                            </p>
                        </div>
                        <Link
                            href={destination}
                            className="inline-flex items-center gap-3 rounded-xl bg-white px-6 py-3 text-sm font-semibold text-slate-900 hover:bg-indigo-50"
                        >
                            {auth_user ? 'Buka dashboard' : 'Masuk ke HelpDeskPro'}
                            <Icon name="arrow" className="size-4" />
                        </Link>
                    </div>
                </section>
            </main>
            <footer className="border-t border-slate-100">
                <div className="mx-auto flex max-w-7xl flex-wrap items-center justify-between gap-4 px-6 py-7 text-xs text-slate-500 sm:px-10">
                    <span>HelpDeskPro · Layanan TI & inventaris internal</span>
                    <span>Butuh akun? Hubungi Administrator TI organisasi Anda.</span>
                </div>
            </footer>
        </div>
    );
}
