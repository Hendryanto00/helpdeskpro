use laravel::auth::policy;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use super::User;

#[model]
pub struct Location {
    pub id: u64,
    pub name: String,
    pub parent_id: Option<u64>,
    pub description: Option<String>,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    #[belongs_to]
    pub parent: BelongsTo<Option<Location>>,
}

pub struct LocationPolicy;

#[policy]
impl LocationPolicy {
    pub async fn manage(user: &User) -> laravel::Result<bool> {
        user.can_manage_asset_masters().await
    }
}

#[factory(Location)]
pub struct LocationFactory;

impl LocationFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Location> {
        create!(Location { name: fake.name() })
    }

    pub fn inactive(self) -> Self {
        self.state(|location, _| location.is_active(false))
    }
}
