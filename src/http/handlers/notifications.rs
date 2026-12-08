use laravel::auth::Authenticated;
use laravel::db::{self, col};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::models::{Notification, TicketPolicy, User};

#[laravel::query]
pub struct Filters {
    unread: Option<bool>,
}

#[derive(db::FromRow, Serialize)]
struct NotificationData {
    id: u64,
    ticket_id: u64,
    kind: String,
    title: String,
    body: String,
    read_at: Option<Timestamp>,
    created_at: Timestamp,
}

pub async fn index(actor: Authenticated<User>, Query(filters): Query<Filters>) -> laravel::Result<Page> {
    actor.authorize(TicketPolicy::create, ()).await?;
    let mut query = Notification::visible_to(&actor).await?;
    if filters.unread == Some(true) {
        query = query.filter(col("notifications.read_at").is_null());
    }
    let notifications = query
        .select([
            "notifications.id",
            "notifications.ticket_id",
            "notifications.kind",
            "notifications.title",
            "notifications.body",
            "notifications.read_at",
            "notifications.created_at",
        ])
        .order_by(col("notifications.created_at").desc())
        .order_by(col("notifications.id").desc())
        .paginate::<NotificationData>(20)
        .await?
        .with_query_string();
    Ok(inertia::render(
        "notifications/Index",
        props! { notifications, unread => filters.unread == Some(true) },
    ))
}

pub async fn update(actor: Authenticated<User>, notification: Notification) -> laravel::Result<Redirect> {
    actor.authorize(TicketPolicy::create, ()).await?;
    Notification::visible_to(&actor)
        .await?
        .filter(col("notifications.id").eq(notification.id))
        .select(["notifications.id"])
        .first::<u64>()
        .await?
        .or_abort(404)?;
    let id = notification.id;
    let user_id = actor.id;
    let now = laravel::now().timestamp();
    db::query!("UPDATE notifications SET read_at = {now} WHERE id = {id} AND user_id = {user_id} AND read_at IS NULL")
        .update()
        .await?;
    Ok(redirect!(index).with("status", "Notifikasi ditandai sudah dibaca."))
}
