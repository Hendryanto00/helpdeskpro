use laravel::model::{BelongsTo, HasMany, model};
use laravel::prelude::Enum;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use super::{TicketAttachment, User};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum CommentVisibility {
    Public,
    Internal,
}

#[model]
pub struct TicketComment {
    pub id: u64,
    pub ticket_id: u64,
    pub user_id: u64,
    pub body: String,
    pub visibility: CommentVisibility,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    #[belongs_to]
    pub user: BelongsTo<User>,
    #[has_many(foreign_key = "comment_id")]
    pub attachments: HasMany<TicketAttachment>,
}
