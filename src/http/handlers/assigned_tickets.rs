use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::{Ticket, TicketPolicy, TicketStatus, User};

pub async fn index(actor: Authenticated<User>) -> laravel::Result<Page> {
    actor.authorize(TicketPolicy::work_queue, ()).await?;
    let mut query = Ticket::query()
        .filter(
            Ticket::status.eq(TicketStatus::Assigned)
                | Ticket::status.eq(TicketStatus::InProgress)
                | Ticket::status.eq(TicketStatus::Pending)
                | Ticket::status.eq(TicketStatus::Resolved)
                | Ticket::status.eq(TicketStatus::Reopened),
        )
        .with((Ticket::category, Ticket::requester, Ticket::assignee));
    if !actor.is_supervisor().await? {
        query = query.filter(Ticket::assignee_id.eq(Some(actor.id)));
    }
    let tickets = query
        .order_by(Ticket::updated_at.desc())
        .order_by(Ticket::id.desc())
        .paginate(15)
        .await?
        .with_query_string();

    Ok(inertia::render("tickets/Assigned", props! { tickets }))
}
