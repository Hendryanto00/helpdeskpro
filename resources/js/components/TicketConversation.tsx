import { Form, Link } from '@inertiajs/react';
import { ticketDate } from './TicketMeta';
import { AttachmentInput, AttachmentList } from './TicketAttachments';
import type { TicketAttachment } from './TicketAttachments';

interface Comment {
    id: number;
    body: string;
    visibility: 'public' | 'internal';
    author_name: string;
    created_at: string;
    attachments: TicketAttachment[];
}

export interface ConversationProps {
    ticketId: number;
    canUseInternalNotes: boolean;
    comments: {
        data: Comment[];
        total: number;
        links: { url: string | null; label: string; active: boolean }[];
    };
}

export default function TicketConversation({ ticketId, canUseInternalNotes, comments }: ConversationProps) {
    const visibilities = canUseInternalNotes ? (['public', 'internal'] as const) : (['public'] as const);
    return (
        <section aria-labelledby="conversation-title" className="mt-6 rounded-xl border border-slate-200 bg-white p-6">
            <h2 id="conversation-title" className="font-semibold">
                Percakapan tiket
            </h2>
            <div className="mt-4 grid gap-4 md:grid-cols-2">
                {visibilities.map((visibility) => (
                    <Form
                        key={visibility}
                        action={`/tickets/${ticketId}/comments`}
                        method="post"
                        encType="multipart/form-data"
                        resetOnSuccess
                        className={`flex flex-col gap-3 rounded-lg border p-4 ${visibility === 'internal' ? 'border-amber-300 bg-amber-50' : 'border-slate-200'}`}
                    >
                        {({ processing, errors }) => (
                            <>
                                <input type="hidden" name="visibility" value={visibility} />
                                <label htmlFor={`comment-${visibility}`} className="text-sm font-medium">
                                    {visibility === 'internal' ? 'Catatan internal' : 'Balasan publik'}
                                </label>
                                <p id={`comment-help-${visibility}`} className="text-xs text-slate-600">
                                    {visibility === 'internal'
                                        ? 'Hanya tim internal berwenang yang dapat membaca. Tidak terlihat oleh pelapor.'
                                        : 'Dapat dibaca pelapor dan tim internal berwenang.'}
                                </p>
                                <textarea
                                    id={`comment-${visibility}`}
                                    name="body"
                                    required
                                    maxLength={10000}
                                    rows={4}
                                    aria-invalid={!!errors.body}
                                    aria-describedby={`comment-help-${visibility}${errors.body ? ` comment-error-${visibility}` : ''}`}
                                    className="rounded-lg border border-slate-300 bg-white px-3 py-2 text-sm"
                                />
                                {errors.body && (
                                    <p id={`comment-error-${visibility}`} role="alert" className="text-sm text-red-600">
                                        {errors.body}
                                    </p>
                                )}
                                {errors.visibility && (
                                    <p role="alert" className="text-sm text-red-600">
                                        {errors.visibility}
                                    </p>
                                )}
                                <AttachmentInput id={`comment-attachments-${visibility}`} errors={errors} />
                                <button
                                    disabled={processing}
                                    className="rounded-lg bg-indigo-600 px-4 py-2 text-sm font-medium text-white disabled:opacity-60"
                                >
                                    {visibility === 'internal' ? 'Simpan catatan internal' : 'Kirim balasan publik'}
                                </button>
                            </>
                        )}
                    </Form>
                ))}
            </div>
            <p className="mt-6 text-sm text-slate-500">
                {comments.total} pesan. Pesan terbaru ditampilkan lebih dahulu.
            </p>
            <ol className="mt-4 flex flex-col gap-4">
                {comments.data.map((comment) => (
                    <li
                        key={comment.id}
                        className={`rounded-lg border p-4 ${comment.visibility === 'internal' ? 'border-amber-300 bg-amber-50' : 'border-slate-200'}`}
                    >
                        <div className="flex flex-wrap items-center gap-2 text-sm">
                            <span className="font-medium">{comment.author_name}</span>
                            <span className="rounded bg-slate-100 px-2 py-1 text-xs">
                                {comment.visibility === 'internal' ? 'Catatan internal' : 'Balasan publik'}
                            </span>
                            <span className="text-xs text-slate-500">{ticketDate(comment.created_at)} WIB</span>
                        </div>
                        <p className="mt-3 whitespace-pre-wrap break-words text-sm leading-7 text-slate-700">
                            {comment.body}
                        </p>
                        <AttachmentList attachments={comment.attachments} />
                    </li>
                ))}
            </ol>
            {comments.data.length === 0 && (
                <p className="py-8 text-center text-sm text-slate-500">Belum ada pesan yang dapat ditampilkan.</p>
            )}
            {comments.links.length > 3 && (
                <nav aria-label="Halaman percakapan tiket" className="mt-5 flex flex-wrap gap-2">
                    {comments.links.map((link, index) => {
                        const label = link.label
                            .replace('&laquo; Previous', 'Sebelumnya')
                            .replace('Next &raquo;', 'Berikutnya');
                        return link.url ? (
                            <Link
                                key={index}
                                href={link.url}
                                preserveScroll
                                aria-current={link.active ? 'page' : undefined}
                                className={`rounded-lg border px-3 py-2 text-sm ${link.active ? 'border-indigo-600 bg-indigo-600 text-white' : 'border-slate-300 text-slate-700'}`}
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
            )}
        </section>
    );
}
