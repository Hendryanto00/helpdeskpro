import { Link, usePage } from '@inertiajs/react';
import AppLayout from '../layouts/AppLayout';
import Icon from '../components/Icon';
import { RoleCards, type AuthUser } from '../components/RoleGuide';

export default function Guide() {
    const { auth_user, can_manage_ticket_categories } = usePage<{
        auth_user: AuthUser;
        can_manage_ticket_categories: boolean;
    }>().props;
    return (
        <AppLayout title="Panduan & Peran">
            <p className="text-xs font-semibold uppercase tracking-widest text-indigo-600">Kenali ruang kerja Anda</p>
            <h1 className="mt-3 text-3xl font-semibold tracking-tight">Apa yang bisa saya lakukan?</h1>
            <p className="mt-3 max-w-3xl text-sm leading-7 text-slate-600">
                Menu di sidebar mengikuti role aktif Anda. Semua pengguna aktif dapat membuat tiket pribadi; role
                tambahan membuka fitur sesuai tugasnya. Hubungi Administrator jika akses belum sesuai tanggung jawab
                Anda.
            </p>
            <section className="mt-8" aria-labelledby="your-role-title">
                <h2 id="your-role-title" className="mb-4 text-lg font-semibold">
                    Peran aktif Anda
                </h2>
                <RoleCards roles={auth_user.roles} />
                <p className="mt-4 text-xs leading-6 text-slate-500">
                    Role dapat digabung. Administrator mengelola aplikasi, tetapi akses seluruh tiket tim tetap
                    memerlukan role Supervisor.
                </p>
            </section>
            <section className="mt-10 grid gap-6 lg:grid-cols-2">
                <article className="rounded-2xl border border-slate-200 bg-white p-6">
                    <h2 className="flex items-center gap-3 text-lg font-semibold">
                        <Icon name="ticket" className="size-5 text-indigo-600" />
                        Cara membuat laporan yang membantu
                    </h2>
                    <ol className="mt-5 space-y-4 text-sm leading-7 text-slate-600">
                        <li>
                            <strong className="text-slate-800">1. Pilih kategori yang paling sesuai.</strong> Baca
                            deskripsi kategori di form Buat Tiket. Keterangan tersebut disiapkan Administrator untuk
                            menjelaskan jenis kendala yang termasuk di dalamnya.
                        </li>
                        <li>
                            <strong className="text-slate-800">2. Jelaskan dampak dan gejalanya.</strong> Tulis kapan
                            masalah muncul, pesan kesalahan, dan langkah yang sudah dicoba. Pilih prioritas berdasarkan
                            dampaknya terhadap pekerjaan.
                        </li>
                        <li>
                            <strong className="text-slate-800">3. Tambahkan bukti bila perlu.</strong> Anda dapat
                            menyertakan hingga 3 file PNG, JPG, atau PDF, maksimal 5 MB per file. Kaitkan aset yang
                            sedang digunakan jika relevan.
                        </li>
                        <li>
                            <strong className="text-slate-800">4. Pantau dan balas pesan.</strong> Buka Tiket Saya atau
                            Notifikasi. Setelah petugas menyelesaikan kendala, konfirmasi penutupan atau buka kembali
                            dengan alasan jika masalah belum teratasi.
                        </li>
                    </ol>
                    <Link
                        href="/tickets/create"
                        className="mt-6 inline-flex items-center gap-2 rounded-xl bg-indigo-600 px-4 py-2.5 text-sm font-semibold text-white hover:bg-indigo-700"
                    >
                        Buat tiket bantuan
                        <Icon name="arrow" className="size-4" />
                    </Link>
                </article>
                <div className="space-y-5">
                    <article className="rounded-2xl border border-slate-200 bg-white p-6">
                        <h2 className="text-lg font-semibold">Memahami status tiket</h2>
                        <dl className="mt-5 space-y-4 text-sm">
                            {[
                                ['Open', 'Laporan sudah diterima dan menunggu petugas.'],
                                ['Assigned / In Progress', 'Petugas telah ditetapkan atau penanganan sedang berjalan.'],
                                ['Pending', 'Penanganan menunggu informasi atau tindakan lanjutan.'],
                                ['Resolved', 'Solusi telah diberikan; periksa hasilnya dan konfirmasi.'],
                                [
                                    'Closed / Reopened',
                                    'Laporan ditutup setelah konfirmasi, atau dibuka kembali karena masalah belum selesai.',
                                ],
                            ].map(([status, text]) => (
                                <div key={status}>
                                    <dt className="font-semibold text-slate-800">{status}</dt>
                                    <dd className="mt-1 leading-6 text-slate-600">{text}</dd>
                                </div>
                            ))}
                        </dl>
                    </article>
                    <article className="rounded-2xl border border-indigo-100 bg-indigo-50 p-6">
                        <h2 className="font-semibold text-indigo-900">Balasan publik atau catatan internal?</h2>
                        <p className="mt-3 text-sm leading-7 text-indigo-900/80">
                            Balasan publik dapat dibaca oleh pelapor dan petugas yang berwenang. Catatan internal khusus
                            koordinasi tim TI dan tidak ditampilkan kepada pelapor, termasuk jika pelapor memiliki role
                            internal tambahan.
                        </p>
                    </article>
                    {can_manage_ticket_categories && (
                        <article className="rounded-2xl border border-slate-200 bg-white p-6">
                            <h2 className="font-semibold">Bantu pelapor memilih kategori</h2>
                            <p className="mt-2 text-sm leading-7 text-slate-600">
                                Isi deskripsi kategori dengan cakupan masalah dan contoh singkat. Penjelasan ini tampil
                                saat kategori dipilih dan di detail tiket.
                            </p>
                            <Link
                                href="/ticket-categories"
                                className="mt-4 inline-block text-sm font-semibold text-indigo-700 hover:underline"
                            >
                                Kelola kategori tiket
                            </Link>
                        </article>
                    )}
                </div>
            </section>
            <details className="mt-10 rounded-2xl border border-slate-200 bg-white p-6">
                <summary className="cursor-pointer font-semibold text-slate-800">Lihat perbedaan semua role</summary>
                <div className="mt-6">
                    <RoleCards />
                </div>
            </details>
        </AppLayout>
    );
}
