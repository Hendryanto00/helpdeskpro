use laravel::auth::Authenticated;
use laravel::db;
use laravel::http::UploadedFile;
use laravel::model::create;
use laravel::prelude::*;

use crate::actions::{ticket_attachments, ticket_notifications};
use crate::http::handlers::tickets;
use crate::models::{CommentVisibility, Ticket, TicketComment, TicketPolicy, User};

#[laravel::input(fills = TicketComment)]
#[validate(authorize(TicketPolicy::view, route("ticket")))]
pub struct StoreComment {
    #[validate(required, max_length(10000))]
    body: String,
    visibility: CommentVisibility,
    #[fill(skip)]
    #[serde(default)]
    #[validate(
        max_items(3),
        mimes("png", "jpg", "pdf"),
        extensions("png", "jpg", "jpeg", "pdf"),
        max_kilobytes(5120)
    )]
    attachments: Vec<UploadedFile>,
}

pub async fn store(
    actor: Authenticated<User>,
    ticket: Ticket,
    Valid(input): Valid<StoreComment>,
) -> laravel::Result<Redirect> {
    let mut stored_paths = Vec::new();
    let result = db::transaction(async |_| {
        let ticket = Ticket::query()
            .filter(Ticket::id.eq(ticket.id))
            .lock_for_update()
            .first()
            .await?
            .or_abort(404)?;
        actor.authorize(TicketPolicy::view, &ticket).await?;
        if input.visibility == CommentVisibility::Internal {
            actor.authorize(TicketPolicy::internal_notes, &ticket).await?;
        }
        let visibility = input.visibility;
        let comment = create!(TicketComment {
            ticket_id: ticket.id,
            user_id: actor.id,
            ..&input
        })
        .await?;
        ticket_attachments::store(
            &input.attachments,
            ticket.id,
            Some(comment.id),
            actor.id,
            &mut stored_paths,
        )
        .await?;
        let actor_id = actor.id;
        let ticket_id = ticket.id;
        let now = laravel::now().timestamp();
        let properties = serde_json::json!({ "comment_id": comment.id, "visibility": visibility });
        db::query!(
            "INSERT INTO activity_logs (user_id, action, subject_type, subject_id, properties, created_at)
            VALUES ({actor_id}, 'ticket.comment_created', 'ticket', {ticket_id}, {properties}, {now})"
        )
        .insert()
        .await?;
        let internal = visibility == CommentVisibility::Internal;
        ticket_notifications::record(
            &ticket,
            actor.id,
            if internal {
                "ticket.internal_note"
            } else {
                "ticket.public_reply"
            },
            if internal {
                "Catatan internal baru ditambahkan pada tiket."
            } else {
                "Balasan publik baru ditambahkan pada tiket."
            },
            internal,
        )
        .await?;
        Ok(())
    })
    .await;
    if result.is_err() {
        ticket_attachments::remove_files(&stored_paths).await;
    }
    result?;
    Ok(redirect!(tickets::show, &ticket).with("status", "Pesan berhasil ditambahkan."))
}
