export interface TicketAttachment {
    id: number;
    original_name: string;
    mime_type: string;
    size_bytes: number;
}

export function AttachmentInput({ id, errors }: { id: string; errors: Record<string, string> }) {
    const messages = Object.entries(errors)
        .filter(([key]) => key === 'attachments' || key.startsWith('attachments.'))
        .map(([, value]) => value);
    return (
        <div>
            <label htmlFor={id} className="text-sm font-medium">
                Lampiran (opsional)
            </label>
            <input
                id={id}
                type="file"
                name="attachments[]"
                multiple
                accept=".png,.jpg,.jpeg,.pdf"
                onChange={(event) => {
                    event.currentTarget.setCustomValidity(
                        (event.currentTarget.files?.length ?? 0) > 3 ? 'Pilih maksimal 3 file.' : '',
                    );
                }}
                aria-invalid={messages.length > 0}
                aria-describedby={`${id}-help${messages.length > 0 ? ` ${id}-errors` : ''}`}
                className="mt-2 block w-full rounded-lg border border-slate-300 bg-white p-2 text-sm file:mr-3 file:rounded file:border-0 file:bg-slate-100 file:px-3 file:py-2"
            />
            <p id={`${id}-help`} className="mt-2 text-xs text-slate-500">
                PNG, JPG, atau PDF. Maksimal 3 file, masing-masing 5 MB.
            </p>
            {messages.length > 0 && (
                <p id={`${id}-errors`} role="alert" className="mt-2 text-sm text-red-600">
                    {[...new Set(messages)].join(' ')}
                </p>
            )}
        </div>
    );
}

export function AttachmentList({ attachments }: { attachments: TicketAttachment[] }) {
    if (attachments.length === 0) return null;
    return (
        <ul aria-label="Lampiran" className="mt-3 flex flex-col gap-2">
            {attachments.map((attachment) => (
                <li key={attachment.id} className="flex flex-wrap items-center gap-2 text-sm">
                    <a
                        href={`/ticket-attachments/${attachment.id}`}
                        download
                        className="break-all font-medium text-indigo-600 underline hover:text-indigo-800"
                    >
                        {attachment.original_name}
                    </a>
                    <span className="text-xs text-slate-500">
                        ({Math.max(1, Math.ceil(attachment.size_bytes / 1024))} KB)
                    </span>
                </li>
            ))}
        </ul>
    );
}
