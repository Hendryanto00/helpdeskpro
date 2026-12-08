use laravel::auth::Authenticated;
use laravel::prelude::*;

use crate::actions::ticket_statuses;
use crate::http::handlers::tickets;
use crate::models::{Ticket, TicketStatus, User};

#[laravel::input]
#[validate(authenticated)]
pub struct StoreStatus {
    expected_status: TicketStatus,
    status: TicketStatus,
    #[validate(max_length(10000))]
    note: Option<String>,
}

pub async fn store(
    actor: Authenticated<User>,
    ticket: Ticket,
    Valid(input): Valid<StoreStatus>,
) -> laravel::Result<Redirect> {
    ticket_statuses::transition(ticket.id, &actor, input.expected_status, input.status, input.note).await?;
    Ok(redirect!(tickets::show, &ticket).with("status", "Status tiket berhasil diperbarui."))
}
