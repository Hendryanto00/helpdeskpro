import { assetStatusLabels, conditionLabels } from "./AssetMeta";
import { priorityLabels, statusLabels, ticketDate } from "./TicketMeta";

export const auditActions: Record<string, string> = {
    "user.created": "Pengguna ditambahkan",
    "user.updated": "Data pengguna diperbarui",
    "ticket.created": "Tiket dibuat",
    "ticket.assigned": "Petugas tiket ditetapkan",
    "ticket.status_changed": "Status tiket berubah",
    "ticket.comment_created": "Pesan tiket ditambahkan",
    "ticket_category.created": "Kategori tiket ditambahkan",
    "ticket_category.updated": "Kategori tiket diperbarui",
    "asset.created": "Aset ditambahkan",
    "asset.updated": "Data aset diperbarui",
    "asset.archived": "Aset diarsipkan",
    "asset.assigned": "Aset ditugaskan",
    "asset.reassigned": "Penanggung jawab aset diganti",
    "asset.returned": "Aset dikembalikan",
    "asset_category.created": "Kategori aset ditambahkan",
    "asset_category.updated": "Kategori aset diperbarui",
    "location.created": "Lokasi ditambahkan",
    "location.updated": "Lokasi diperbarui",
};
const labels: Record<string, string> = {
    name: "Nama",
    email: "Email",
    is_active: "Status akun / kategori",
    role_ids: "Role",
    id: "ID",
    description: "Deskripsi",
    status: "Status",
    old_status: "Status sebelumnya",
    new_status: "Status terbaru",
    priority: "Prioritas",
    visibility: "Jenis pesan",
    ticket_number: "Nomor tiket",
    subject: "Judul",
    asset_code: "Kode aset",
    brand: "Merek",
    model: "Model",
    serial_number: "Nomor seri",
    condition: "Kondisi",
    notes: "Catatan",
    note: "Catatan",
    purchase_date: "Tanggal pembelian",
    warranty_until: "Garansi sampai",
    created_at: "Waktu dibuat",
    updated_at: "Waktu diperbarui",
    assigned_at: "Waktu penugasan",
    returned_at: "Waktu pengembalian",
    closed_at: "Waktu ditutup",
    resolved_at: "Waktu diselesaikan",
    user_id: "ID pengguna",
    requester_id: "ID pelapor",
    assignee_id: "ID petugas",
    assigned_by: "ID pemberi tugas",
    assigned_by_id: "ID pemberi tugas",
    category_id: "ID kategori tiket",
    asset_category_id: "ID kategori aset",
    location_id: "ID lokasi",
    parent_id: "ID lokasi induk",
    asset_id: "ID aset",
    ticket_id: "ID tiket",
    comment_id: "ID pesan",
};
const record = (value: unknown): value is Record<string, unknown> =>
    typeof value === "object" && value !== null && !Array.isArray(value);
const label = (key: string) =>
    labels[key] ??
    key.replaceAll("_", " ").replace(/^./, (letter) => letter.toUpperCase());
type Row = { key: string; label: string; value: string };

function rows(
    value: unknown,
    roleNames: Record<string, string>,
    subject: string,
    path = "",
    prefix = "",
): Row[] {
    if (!record(value)) return [];
    return Object.entries(value).flatMap(([field, entry]): Row[] => {
        const key = path ? `${path}.${field}` : field;
        const title = prefix ? `${prefix} / ${label(field)}` : label(field);
        if (record(entry)) return rows(entry, roleNames, subject, key, title);
        if (Array.isArray(entry) && entry.some(record)) {
            return entry.flatMap((item, index) =>
                rows({ [String(index + 1)]: item }, roleNames, subject, key, title),
            );
        }
        const text = (item: unknown): string => {
            if (item === null || item === undefined || item === "")
                return "Belum diisi";
            if (typeof item === "boolean")
                return field === "is_active"
                    ? item
                        ? "Aktif"
                        : "Nonaktif"
                    : item
                        ? "Ya"
                        : "Tidak";
            if (field === "role_ids")
                return (
                    roleNames[String(item)] ?? `Role #${String(item)} (tidak tersedia)`
                );
            if (typeof item === "string") {
                const options: Record<string, string> =
                    field === "condition"
                        ? conditionLabels
                        : field === "priority"
                            ? priorityLabels
                            : field === "visibility"
                                ? { public: "Balasan publik", internal: "Catatan internal" }
                                : field.includes("status")
                                    ? subject === "asset"
                                        ? assetStatusLabels
                                        : statusLabels
                                    : {};
                if (options[item]) return options[item];
                if (field.endsWith("_at") && Number.isFinite(Date.parse(item)))
                    return `${ticketDate(item)} WIB`;
                if (
                    ["purchase_date", "warranty_until"].includes(field) &&
                    Number.isFinite(Date.parse(item))
                )
                    return new Intl.DateTimeFormat("id-ID", {
                        dateStyle: "long",
                        timeZone: "Asia/Jakarta",
                    }).format(new Date(item));
            }
            return String(item);
        };
        return [
            {
                key,
                label: title,
                value: Array.isArray(entry)
                    ? entry.length
                        ? entry.map(text).join(", ")
                        : "Tidak ada"
                    : text(entry),
            },
        ];
    });
}

export default function AuditChanges({
    properties,
    roleNames,
    subject,
}: {
    properties: unknown;
    roleNames: Record<string, string>;
    subject: string;
}) {
    if (!record(properties) || Object.keys(properties).length === 0)
        return (
            <p className="mt-3 text-sm text-slate-500">Tidak ada rincian tambahan.</p>
        );
    const snapshots = "before" in properties || "after" in properties;
    const before = rows(properties.before, roleNames, subject);
    const after = rows(properties.after, roleNames, subject);
    const changes = [
        ...new Set([
            ...before.map((row) => row.key),
            ...after.map((row) => row.key),
        ]),
    ].map((key) => {
        const previous = before.find((row) => row.key === key);
        const next = after.find((row) => row.key === key);
        return {
            key,
            label: next?.label ?? previous?.label,
            before: previous?.value ?? "Belum ada",
            after: next?.value ?? "Tidak ada",
            changed: previous?.value !== next?.value,
        };
    });
    const details = rows(
        Object.fromEntries(
            Object.entries(properties).filter(
                ([key]) => !["before", "after"].includes(key),
            ),
        ),
        roleNames,
        subject,
    );
    return (
        <div className="mt-4 space-y-4">
            {snapshots && (
                <>
                    {properties.before == null && (
                        <p className="text-sm text-slate-500">Data baru ditambahkan.</p>
                    )}
                    {changes.length > 0 ? (
                        <div className="overflow-hidden rounded-xl border border-slate-200">
                            <div className="hidden grid-cols-[1fr_1fr_1fr] gap-4 bg-slate-50 px-4 py-3 text-xs font-semibold text-slate-600 sm:grid">
                                <span>Informasi</span>
                                <span>Sebelum</span>
                                <span>Sesudah</span>
                            </div>
                            <dl className="divide-y divide-slate-100">
                                {changes.map((change) => (
                                    <div
                                        key={change.key}
                                        className={`grid min-w-0 gap-2 px-4 py-4 sm:grid-cols-[1fr_1fr_1fr] sm:gap-4 ${change.changed ? "bg-indigo-50/40" : ""}`}
                                    >
                                        <dt className="text-sm font-medium text-slate-700">
                                            {change.label}
                                        </dt>
                                        <dd className="min-w-0 whitespace-pre-wrap warp-break-words text-sm text-slate-500">
                                            <span className="mb-1 block text-xs font-medium text-slate-400 sm:hidden">
                                                Sebelum
                                            </span>
                                            {change.before}
                                        </dd>
                                        <dd className="min-w-0 whitespace-pre-wrap warp-break-words text-sm text-slate-900">
                                            <span className="mb-1 block text-xs font-medium text-slate-400 sm:hidden">
                                                Sesudah
                                            </span>
                                            {change.after}
                                        </dd>
                                    </div>
                                ))}
                            </dl>
                        </div>
                    ) : (
                        <p className="text-sm text-slate-500">
                            Tidak ada perubahan data yang dicatat.
                        </p>
                    )}
                </>
            )}
            {details.length > 0 && (
                <dl className="divide-y divide-slate-100 rounded-xl border border-slate-200 bg-slate-50/50 px-4">
                    {details.map((detail) => (
                        <div
                            key={detail.key}
                            className="grid gap-1 py-3 text-sm sm:grid-cols-[1fr_2fr] sm:gap-4"
                        >
                            <dt className="font-medium text-slate-600">{detail.label}</dt>
                            <dd className="min-w-0 whitespace-pre-wrap warp-break-words text-slate-900">
                                {detail.value}
                            </dd>
                        </div>
                    ))}
                </dl>
            )}
        </div>
    );
}
