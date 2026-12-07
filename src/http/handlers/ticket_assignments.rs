use laravel::auth::Authenticated;
use laravel::prelude::*;

use crate::actions::ticket_assignments;
use crate::http::handlers::tickets;
use crate::models::{Ticket, TicketPolicy, User};

#[laravel::input]
#[validate(authorize(TicketPolicy::assign))]
pub struct StoreAssignment {
    #[validate(required, exists(User::id))]
    assignee_id: u64,
}

pub async fn store(
    actor: Authenticated<User>,
    ticket: Ticket,
    Valid(input): Valid<StoreAssignment>,
) -> laravel::Result<Redirect> {
    actor.authorize(TicketPolicy::assign, ()).await?;
    ticket_assignments::assign(ticket.id, input.assignee_id, actor.id).await?;

    Ok(redirect!(tickets::show, &ticket).with("status", "Tiket berhasil ditugaskan."))
}
