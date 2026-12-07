use laravel::auth::policy;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use super::User;

#[model]
pub struct TicketCategory {
    pub id: u64,
    pub name: String,
    pub description: Option<String>,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

pub struct TicketCategoryPolicy;

#[policy]
impl TicketCategoryPolicy {
    pub async fn manage(user: &User) -> laravel::Result<bool> {
        Ok(user.is_active && user.is_administrator().await?)
    }
}

#[factory(TicketCategory)]
pub struct TicketCategoryFactory;

impl TicketCategoryFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<TicketCategory> {
        create!(TicketCategory {
            name: fake.unique().name()
        })
    }

    pub fn inactive(self) -> Self {
        self.state(|category, _| category.is_active(false))
    }
}
