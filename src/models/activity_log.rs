use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use super::User;

#[model]
pub struct ActivityLog {
    pub id: u64,
    pub user_id: Option<u64>,
    pub action: String,
    pub subject_type: String,
    pub subject_id: u64,
    pub properties: serde_json::Value,
    pub created_at: Timestamp,
    #[belongs_to(foreign_key = "user_id")]
    pub actor: BelongsTo<Option<User>>,
}
