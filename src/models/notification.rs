use laravel::db::{self, col};
use laravel::model::model;
use laravel::time::Timestamp;

use super::User;

#[model]
pub struct Notification {
    pub id: u64,
    pub user_id: u64,
    pub ticket_id: u64,
    pub kind: String,
    pub title: String,
    pub body: String,
    #[default]
    pub is_internal: bool,
    pub read_at: Option<Timestamp>,
    pub created_at: Timestamp,
}

impl Notification {
    pub async fn visible_to(user: &User) -> laravel::Result<db::Builder> {
        let mut query = db::table("notifications")
            .join("tickets", col("tickets.id").eq(col("notifications.ticket_id")))
            .filter(col("notifications.user_id").eq(user.id));
        if !user.is_active {
            return Ok(query.filter(col("notifications.id").eq(0_u64)));
        }
        let supervisor = user.is_supervisor().await?;
        let support = user.is_it_support().await?;
        if !supervisor {
            let own = col("tickets.requester_id").eq(user.id);
            query = query.filter(if support {
                own | col("tickets.status").eq("open") | col("tickets.assignee_id").eq(user.id)
            } else {
                own
            });
        }
        query = query.filter(if supervisor || support {
            col("notifications.is_internal").eq(false) | col("tickets.requester_id").ne(user.id)
        } else {
            col("notifications.is_internal").eq(false)
        });
        Ok(query)
    }
}
