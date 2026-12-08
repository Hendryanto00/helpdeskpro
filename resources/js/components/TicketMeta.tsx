export type TicketPriority = 'low' | 'medium' | 'high' | 'urgent';
export type TicketStatus = 'open' | 'assigned' | 'in_progress' | 'pending' | 'resolved' | 'closed' | 'reopened';

export interface TicketCategoryOption {
    id: number;
    name: string;
    is_active: boolean;
    description: string | null;
}
export interface TicketSummary {
    id: number;
    ticket_number: string;
    subject: string;
    status: TicketStatus;
    priority: TicketPriority;
    created_at: string;
    category: TicketCategoryOption;
}

export const priorityLabels: Record<TicketPriority, string> = {
    low: 'Low',
    medium: 'Medium',
    high: 'High',
    urgent: 'Urgent',
};
export const statusLabels: Record<TicketStatus, string> = {
    open: 'Open',
    assigned: 'Assigned',
    in_progress: 'In Progress',
    pending: 'Pending',
    resolved: 'Resolved',
    closed: 'Closed',
    reopened: 'Reopened',
};

export function ticketDate(value: string) {
    return new Intl.DateTimeFormat('id-ID', {
        dateStyle: 'medium',
        timeStyle: 'short',
        timeZone: 'Asia/Jakarta',
    }).format(new Date(value));
}

export function StatusBadge({ status }: { status: TicketStatus }) {
    return (
        <span className="inline-block whitespace-nowrap rounded-md bg-indigo-50 px-2 py-1 text-xs font-medium text-indigo-700">
            {statusLabels[status]}
        </span>
    );
}

export function PriorityBadge({ priority }: { priority: TicketPriority }) {
    const colors = {
        low: 'bg-slate-100 text-slate-700',
        medium: 'bg-sky-50 text-sky-800',
        high: 'bg-amber-50 text-amber-800',
        urgent: 'bg-red-50 text-red-800',
    };
    return (
        <span className={`inline-block rounded-md px-2 py-1 text-xs font-medium ${colors[priority]}`}>
            {priorityLabels[priority]}
        </span>
    );
}
