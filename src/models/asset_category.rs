use laravel::auth::policy;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use super::User;

#[model]
pub struct AssetCategory {
    pub id: u64,
    pub name: String,
    pub description: Option<String>,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

pub struct AssetCategoryPolicy;

#[policy]
impl AssetCategoryPolicy {
    pub async fn manage(user: &User) -> laravel::Result<bool> {
        user.can_manage_asset_masters().await
    }
}

#[factory(AssetCategory)]
pub struct AssetCategoryFactory;

impl AssetCategoryFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<AssetCategory> {
        create!(AssetCategory {
            name: fake.unique().name()
        })
    }

    pub fn inactive(self) -> Self {
        self.state(|category, _| category.is_active(false))
    }
}
