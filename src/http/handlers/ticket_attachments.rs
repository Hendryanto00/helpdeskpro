use laravel::auth::Authenticated;
use laravel::http::IntoResponse;
use laravel::prelude::*;
use laravel::storage;

use crate::models::{CommentVisibility, Ticket, TicketAttachment, TicketComment, TicketPolicy, User};

pub async fn show(actor: Authenticated<User>, attachment: TicketAttachment) -> laravel::Result<impl IntoResponse> {
    let ticket = Ticket::find_or_fail(attachment.ticket_id).await?;
    actor.authorize(TicketPolicy::view, &ticket).await?;
    if let Some(comment_id) = attachment.comment_id {
        let comment = TicketComment::find_or_fail(comment_id).await?;
        if comment.ticket_id != ticket.id
            || (comment.visibility == CommentVisibility::Internal
                && !actor.can(TicketPolicy::internal_notes, &ticket).await?)
        {
            return Err(laravel::abort(404));
        }
    }
    let download = storage::disk("ticket_attachments")?
        .download(&attachment.storage_path)?
        .name(attachment.original_name)
        .content_type(attachment.mime_type);
    Ok((
        [
            ("cache-control", "private, no-store"),
            ("x-content-type-options", "nosniff"),
        ],
        download,
    ))
}
