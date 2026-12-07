use laravel::model::{BelongsToMany, model};

use super::User;

#[model]
pub struct Role {
    pub id: u64,
    pub slug: String,
    pub name: String,
    #[belongs_to_many]
    pub users: BelongsToMany<User>,
}
