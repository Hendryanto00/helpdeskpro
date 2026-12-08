use laravel::db;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::models::{Ticket, TicketPolicy, TicketStatus, TicketStatusHistory, User};

pub async fn transition(
    ticket_id: u64,
    actor: &User,
    expected_status: TicketStatus,
    status: TicketStatus,
    note: Option<String>,
) -> laravel::Result<()> {
    db::transaction(async |_| {
        let mut ticket = Ticket::query()
            .filter(Ticket::id.eq(ticket_id))
            .lock_for_update()
            .first()
            .await?
            .or_abort(404)?;
        actor.authorize(TicketPolicy::view, &ticket).await?;
        actor.authorize(TicketPolicy::change_status, &ticket).await?;
        if ticket.status != expected_status {
            invalid!(status => "Status tiket sudah berubah. Muat ulang halaman sebelum mencoba lagi.");
        }
        if !ticket.status_transitions(actor).await?.contains(&status) {
            invalid!(status => "Perubahan status ini tidak diizinkan.");
        }
        if matches!(
            status,
            TicketStatus::Pending | TicketStatus::Resolved | TicketStatus::Reopened
        ) && note.as_ref().is_none_or(|note| note.trim().is_empty())
        {
            invalid!(note => "Isi alasan Pending, solusi penyelesaian, atau alasan membuka kembali tiket.");
        }

        let now = laravel::now().timestamp();
        let resolved_at = if status == TicketStatus::Resolved {
            Some(now)
        } else if status == TicketStatus::Reopened {
            None
        } else {
            ticket.resolved_at
        };
        let closed_at = if status == TicketStatus::Closed {
            Some(now)
        } else if status == TicketStatus::Reopened {
            None
        } else {
            ticket.closed_at
        };
        update!(ticket {
            status,
            resolved_at,
            closed_at
        })
        .await?;
        create!(TicketStatusHistory {
            ticket_id,
            changed_by: Some(actor.id),
            old_status: Some(expected_status),
            new_status: status,
            note,
            created_at: now,
        })
        .await?;
        let actor_id = actor.id;
        let properties = serde_json::json!({ "old_status": expected_status, "new_status": status });
        db::query!(
            "INSERT INTO activity_logs (user_id, action, subject_type, subject_id, properties, created_at)
            VALUES ({actor_id}, 'ticket.status_changed', 'ticket', {ticket_id}, {properties}, {now})"
        )
        .insert()
        .await?;
        super::ticket_notifications::record(
            &ticket,
            actor.id,
            "ticket.status_changed",
            "Status tiket telah diperbarui. Buka tiket untuk melihat perkembangannya.",
            false,
        )
        .await?;
        Ok(())
    })
    .await
}
