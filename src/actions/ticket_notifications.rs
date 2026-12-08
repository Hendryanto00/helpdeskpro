use laravel::db::{self, col};
use laravel::model::create;

use crate::models::{Notification, Ticket, TicketStatus, User};

pub async fn record(ticket: &Ticket, actor_id: u64, kind: &str, body: &str, internal: bool) -> laravel::Result<()> {
    let supervisors = col("users.id").is_in(role_members("supervisor"));
    let support = col("users.id").is_in(role_members("it_support"));
    let assigned_support = support.clone() & User::id.eq(ticket.assignee_id.unwrap_or(0));
    let mut audience = supervisors | assigned_support;
    if !internal {
        audience |= User::id.eq(ticket.requester_id);
        if kind == "ticket.created" && ticket.status == TicketStatus::Open {
            audience |= support;
        }
    }
    let mut query = User::query()
        .filter(User::is_active.eq(true))
        .filter(User::id.ne(actor_id))
        .filter(audience);
    if internal {
        query = query.filter(User::id.ne(ticket.requester_id));
    }
    let recipients = query.get().await?;
    for recipient in recipients {
        create!(Notification {
            user_id: recipient.id,
            ticket_id: ticket.id,
            kind,
            title: format!("Tiket {}", ticket.ticket_number),
            body,
            is_internal: internal,
            created_at: laravel::now(),
        })
        .await?;
    }
    Ok(())
}

fn role_members(slug: &str) -> db::Builder {
    db::table("role_user")
        .join("roles", col("roles.id").eq(col("role_user.role_id")))
        .filter(col("roles.slug").eq(slug))
        .select(["role_user.user_id"])
}
