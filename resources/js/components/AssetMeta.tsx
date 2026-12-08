import type { AssetCondition, AssetStatus } from '../types/assets';

export const conditionLabels: Record<AssetCondition, string> = {
    good: 'Baik',
    fair: 'Cukup',
    damaged: 'Rusak',
    retired: 'Tidak digunakan',
};
export const assetStatusLabels: Record<AssetStatus, string> = {
    available: 'Tersedia',
    assigned: 'Ditugaskan',
    maintenance: 'Pemeliharaan',
    archived: 'Arsip',
};

export function AssetStatusBadge({ status }: { status: AssetStatus }) {
    return (
        <span
            className={`rounded-md px-2 py-1 text-xs font-medium ${status === 'archived' ? 'bg-slate-100 text-slate-600' : 'bg-indigo-50 text-indigo-700'}`}
        >
            {assetStatusLabels[status]}
        </span>
    );
}

export function assetDate(value: string | null) {
    return value
        ? new Intl.DateTimeFormat('id-ID', { dateStyle: 'medium', timeZone: 'Asia/Jakarta' }).format(new Date(value))
        : 'Belum dicatat';
}
