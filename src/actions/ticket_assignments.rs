use laravel::db;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::models::{Ticket, TicketAssignmentHistory, TicketStatus, TicketStatusHistory, User};

pub async fn assign(ticket_id: u64, assignee_id: u64, actor_id: u64) -> laravel::Result<()> {
    db::transaction(async |_| {
        let mut ticket = Ticket::query()
            .filter(Ticket::id.eq(ticket_id))
            .lock_for_update()
            .first()
            .await?
            .or_abort(404)?;
        if ticket.status != TicketStatus::Open {
            return Err(laravel::abort(409));
        }

        let assignee = User::query()
            .filter(User::id.eq(assignee_id))
            .lock_for_update()
            .first()
            .await?
            .or_abort(404)?;
        if !assignee.is_active || !assignee.is_it_support().await? {
            invalid!(assignee_id => "Pilih petugas IT Support yang aktif.");
        }

        update!(ticket {
            assignee_id: Some(assignee.id),
            status: TicketStatus::Assigned,
        })
        .await?;

        let now = laravel::now().timestamp();
        create!(TicketStatusHistory {
            ticket_id,
            changed_by: Some(actor_id),
            old_status: Some(TicketStatus::Open),
            new_status: TicketStatus::Assigned,
            note: format!("Ditugaskan kepada {}.", assignee.name),
            created_at: now,
        })
        .await?;
        create!(TicketAssignmentHistory {
            ticket_id,
            assignee_id: assignee.id,
            assigned_by_id: actor_id,
            created_at: now,
        })
        .await?;
        let properties = serde_json::json!({ "assignee_id": assignee.id });
        db::query!(
            "INSERT INTO activity_logs (user_id, action, subject_type, subject_id, properties, created_at)
            VALUES ({actor_id}, 'ticket.assigned', 'ticket', {ticket_id}, {properties}, {now})"
        )
        .insert()
        .await?;

        super::ticket_notifications::record(
            &ticket,
            actor_id,
            "ticket.assigned",
            "Petugas penanggung jawab tiket telah ditetapkan.",
            false,
        )
        .await?;
        Ok(())
    })
    .await
}
