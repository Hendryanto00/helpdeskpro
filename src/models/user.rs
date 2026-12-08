use laravel::auth::{Authenticatable, RememberToken, policy};
use laravel::hash::PasswordHash;
use laravel::model::{BelongsToMany, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: u64,
    pub name: String,
    pub email: String,
    #[default]
    pub is_active: bool,
    #[belongs_to_many]
    pub roles: BelongsToMany<super::Role>,
    pub email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl User {
    pub async fn has_role(&self, slug: &str) -> laravel::Result<bool> {
        self.roles().query().filter(super::Role::slug.eq(slug)).exists().await
    }

    pub async fn is_administrator(&self) -> laravel::Result<bool> {
        self.has_role("administrator").await
    }

    pub async fn is_it_support(&self) -> laravel::Result<bool> {
        self.has_role("it_support").await
    }

    pub async fn is_supervisor(&self) -> laravel::Result<bool> {
        self.has_role("supervisor").await
    }

    pub async fn can_view_ticket_queue(&self) -> laravel::Result<bool> {
        Ok(self.is_active && (self.is_it_support().await? || self.is_supervisor().await?))
    }

    pub async fn can_manage_asset_masters(&self) -> laravel::Result<bool> {
        Ok(self.is_active && (self.is_administrator().await? || self.has_role("asset_manager").await?))
    }
}

pub struct UserPolicy;

#[policy]
impl UserPolicy {
    pub async fn manage(user: &User) -> laravel::Result<bool> {
        Ok(user.is_active && user.is_administrator().await?)
    }
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            name: fake.name(),
            email: fake.unique().email(),
            email_verified_at: laravel::now(),
            password: "password",
        })
    }

    pub fn unverified(self) -> Self {
        self.state(|user, _| user.email_verified_at(None::<Timestamp>))
    }

    pub fn inactive(self) -> Self {
        self.state(|user, _| user.is_active(false))
    }
}
