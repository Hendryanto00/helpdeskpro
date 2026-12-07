use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::models::{Role, Ticket, TicketPolicy, TicketStatus, User};

#[derive(Serialize)]
struct AssigneeOption {
    id: u64,
    name: String,
}

pub async fn index(actor: Authenticated<User>) -> laravel::Result<Page> {
    actor.authorize(TicketPolicy::work_queue, ()).await?;
    let tickets = Ticket::query()
        .filter(Ticket::status.eq(TicketStatus::Open))
        .with((Ticket::category, Ticket::requester))
        .order_by(Ticket::created_at.desc())
        .order_by(Ticket::id.desc())
        .paginate(15)
        .await?
        .with_query_string();
    let can_assign = actor.is_supervisor().await?;
    let can_claim = actor.is_it_support().await?;
    let assignees = if can_assign {
        let role = Role::query()
            .filter(Role::slug.eq("it_support"))
            .first()
            .await?
            .or_abort(500)?;
        role.users()
            .query()
            .filter(User::is_active.eq(true))
            .order_by(User::name)
            .order_by(User::id)
            .get()
            .await?
            .into_iter()
            .map(|user| AssigneeOption {
                id: user.id,
                name: user.name,
            })
            .collect()
    } else {
        Vec::new()
    };

    Ok(inertia::render(
        "tickets/Queue",
        props! { tickets, assignees, can_assign, can_claim },
    ))
}
