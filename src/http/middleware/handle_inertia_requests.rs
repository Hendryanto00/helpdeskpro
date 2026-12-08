use laravel::inertia::{self, Props, props};
use laravel::prelude::*;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    fn configure(&self, config: inertia::Config) -> inertia::Config {
        config.encrypt_history(true)
    }

    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<crate::models::User> = request.user().await?;
        let can_manage_users = if let Some(user) = &user {
            user.is_active && user.is_administrator().await?
        } else {
            false
        };
        let can_view_ticket_queue = if let Some(user) = &user {
            user.can_view_ticket_queue().await?
        } else {
            false
        };
        let can_manage_asset_masters = if let Some(user) = &user {
            user.can_manage_asset_masters().await?
        } else {
            false
        };
        let unread_notifications = if let Some(user) = &user {
            crate::models::Notification::visible_to(user)
                .await?
                .filter(laravel::db::col("notifications.read_at").is_null())
                .count()
                .await?
        } else {
            0
        };
        Ok(props! {
            unread_notifications,
            can_view_activity_logs => can_manage_users,
            can_manage_users,
            can_manage_ticket_categories => can_manage_users,
            can_view_ticket_queue,
            can_manage_asset_masters,
            can_view_assets => can_manage_asset_masters || can_view_ticket_queue,
            name => laravel::config().app.name.clone(),
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}
