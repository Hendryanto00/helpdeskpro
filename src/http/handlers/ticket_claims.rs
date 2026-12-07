use laravel::auth::Authenticated;
use laravel::prelude::*;

use crate::actions::ticket_assignments;
use crate::http::handlers::tickets;
use crate::models::{Ticket, TicketPolicy, User};

pub async fn store(actor: Authenticated<User>, ticket: Ticket) -> laravel::Result<Redirect> {
    actor.authorize(TicketPolicy::claim, ()).await?;
    ticket_assignments::assign(ticket.id, actor.id, actor.id).await?;

    Ok(redirect!(tickets::show, &ticket).with("status", "Tiket berhasil diambil."))
}
