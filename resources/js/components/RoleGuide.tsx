import { Link, usePage } from '@inertiajs/react';
import Icon, { type IconName } from './Icon';

export type RoleSlug = 'requester' | 'it_support' | 'supervisor' | 'administrator' | 'asset_manager';
export type AuthUser = { id: number; name: string; roles: string[] };
export const roleGuides: {
    slug: RoleSlug;
    label: string;
    shortLabel: string;
    icon: IconName;
    description: string;
    features: string[];
}[] = [
    {
        slug: 'requester',
        label: 'Employee / Pelapor',
        shortLabel: 'Pelapor',
        icon: 'ticket',
        description: 'Laporkan kendala dan ikuti perkembangannya sampai tuntas.',
        features: [
            'Buat dan pantau tiket milik sendiri.',
            'Kirim balasan publik dan lampiran pendukung.',
            'Hubungkan tiket dengan aset yang sedang digunakan.',
            'Konfirmasi penyelesaian atau buka kembali tiket.',
        ],
    },
    {
        slug: 'it_support',
        label: 'IT Support',
        shortLabel: 'IT Support',
        icon: 'asset',
        description: 'Ambil tiket dari antrean dan tangani pekerjaan yang ditugaskan.',
        features: [
            'Lihat antrean Open dan ambil tiket untuk ditangani.',
            'Mulai, tunda, lanjutkan, dan selesaikan tiket yang ditugaskan.',
            'Tambahkan catatan internal pada tiket yang berwenang diakses.',
            'Lihat inventaris aset untuk membantu penanganan.',
        ],
    },
    {
        slug: 'supervisor',
        label: 'Supervisor',
        shortLabel: 'Supervisor',
        icon: 'users',
        description: 'Koordinasikan tim dan pantau perkembangan seluruh tiket.',
        features: [
            'Lihat seluruh tiket dan ringkasan pekerjaan tim.',
            'Tetapkan petugas IT Support aktif pada tiket Open.',
            'Mulai penanganan, konfirmasi penutupan, atau buka kembali tiket.',
            'Lihat data aset serta percakapan internal sesuai izin.',
        ],
    },
    {
        slug: 'administrator',
        label: 'Administrator',
        shortLabel: 'Administrator',
        icon: 'shield',
        description: 'Siapkan akun, master data, dan tata kelola aplikasi.',
        features: [
            'Kelola akun, role, dan status aktif pengguna.',
            'Kelola kategori tiket beserta penjelasannya.',
            'Kelola inventaris, kategori aset, dan lokasi.',
            'Telusuri audit aktivitas aplikasi.',
        ],
    },
    {
        slug: 'asset_manager',
        label: 'Asset Manager',
        shortLabel: 'Asset Manager',
        icon: 'folder',
        description: 'Jaga inventaris, penempatan, dan penanggung jawab aset tetap tercatat.',
        features: [
            'Tambah, ubah, cari, dan arsipkan data aset.',
            'Kelola kategori aset dan susunan lokasi.',
            'Tetapkan, ganti, atau kembalikan penanggung jawab aset.',
            'Lihat histori aset dan ringkasan inventaris.',
        ],
    },
];

export function RoleCards({ roles }: { roles?: string[] }) {
    const guides = roles ? roleGuides.filter((role) => roles.includes(role.slug)) : roleGuides;
    return (
        <div className="grid gap-4 sm:grid-cols-2 xl:grid-cols-3">
            {guides.map((role) => (
                <article key={role.slug} className="rounded-2xl border border-slate-200 bg-white p-6">
                    <span className="inline-flex rounded-xl bg-indigo-50 p-3 text-indigo-700">
                        <Icon name={role.icon} className="size-5" />
                    </span>
                    <h3 className="mt-4 font-semibold text-slate-900">{role.label}</h3>
                    <p className="mt-2 text-sm leading-6 text-slate-600">{role.description}</p>
                    <ul className="mt-5 space-y-3">
                        {role.features.map((feature) => (
                            <li key={feature} className="flex gap-2 text-sm leading-6 text-slate-600">
                                <Icon name="check" className="mt-1 size-4 shrink-0 text-indigo-600" />
                                {feature}
                            </li>
                        ))}
                    </ul>
                </article>
            ))}
        </div>
    );
}

export function YourRole() {
    const { auth_user } = usePage<{ auth_user: AuthUser }>().props;
    const guides = roleGuides.filter((role) => auth_user.roles.includes(role.slug));
    return (
        <section
            className="mt-6 flex flex-wrap items-center justify-between gap-4 rounded-xl border border-indigo-100 bg-indigo-50/70 px-5 py-4"
            aria-label="Panduan peran Anda"
        >
            <div>
                <p className="text-xs font-semibold uppercase tracking-wider text-indigo-700">Ruang kerja Anda</p>
                <p className="mt-1 text-sm font-medium text-slate-800">
                    {guides.map((role) => role.label).join(' · ') || 'Employee / Pelapor'}
                </p>
                <p className="mt-1 max-w-2xl text-sm leading-6 text-slate-600">
                    {guides.length === 1
                        ? guides[0].description
                        : 'Anda dapat membuat tiket pribadi. Menu tambahan mengikuti gabungan role yang diberikan Administrator.'}
                </p>
            </div>
            <Link
                href="/guide"
                className="inline-flex items-center gap-2 text-sm font-semibold text-indigo-700 hover:underline"
            >
                Kenali fitur Anda
                <Icon name="arrow" className="size-4" />
            </Link>
        </section>
    );
}
