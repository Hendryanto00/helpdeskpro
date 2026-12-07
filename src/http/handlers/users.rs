use laravel::auth::Authenticated;
use laravel::db;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::models::{Role, User, UserPolicy};

#[laravel::query]
pub struct Filters {
    #[validate(max_length(150))]
    search: Option<String>,
}

#[laravel::input]
#[validate(authorize(UserPolicy::manage))]
pub struct StoreUser {
    #[validate(required, max_length(150))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(190), unique(User::email))]
    email: String,
    #[validate(required, min_length(12))]
    password: Password,
    #[serde(default)]
    is_active: bool,
    #[validate(bail, min_items(1), max_items(5), distinct, each(exists(Role::id)))]
    role_ids: Vec<u64>,
}

#[laravel::input]
#[validate(authorize(UserPolicy::manage))]
pub struct UpdateUser {
    #[validate(required, max_length(150))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(190), unique(User::email, ignore = route("user")))]
    email: String,
    #[serde(default)]
    is_active: bool,
    #[validate(bail, min_items(1), max_items(5), distinct, each(exists(Role::id)))]
    role_ids: Vec<u64>,
}

pub async fn index(actor: Authenticated<User>, Query(filters): Query<Filters>) -> laravel::Result<Page> {
    actor.authorize(UserPolicy::manage, ()).await?;
    let mut query = User::query().with(User::roles);
    if let Some(search) = &filters.search {
        query = query.filter(User::name.contains(search) | User::email.contains(search));
    }
    let users = query.order_by(User::id.desc()).paginate(15).await?.with_query_string();
    Ok(inertia::render(
        "users/Index",
        props! { users, search => filters.search.unwrap_or_default() },
    ))
}

pub async fn create(actor: Authenticated<User>) -> laravel::Result<Page> {
    actor.authorize(UserPolicy::manage, ()).await?;
    let roles = Role::query().order_by(Role::id).get().await?;
    Ok(inertia::render("users/Create", props! { roles }))
}

pub async fn edit(actor: Authenticated<User>, user: User) -> laravel::Result<Page> {
    actor.authorize(UserPolicy::manage, ()).await?;
    let assigned_roles = user.roles().get().await?;
    let role_ids: Vec<u64> = assigned_roles.iter().map(|role| role.id).collect();
    let roles = Role::query().order_by(Role::id).get().await?;
    Ok(inertia::render(
        "users/Edit",
        props! { user, roles, role_ids, is_self => actor.id == user.id },
    ))
}

pub async fn store(actor: Authenticated<User>, Valid(input): Valid<StoreUser>) -> laravel::Result<Redirect> {
    db::transaction(async |_| {
        lock_administrator(actor.id).await?;
        let user = create!(User {
            name: input.name,
            email: input.email,
            password: input.password,
            is_active: input.is_active,
        })
        .await?;
        user.roles().sync(&input.role_ids).await?;
        audit(
            actor.id,
            &user,
            "user.created",
            serde_json::Value::Null,
            &input.role_ids,
        )
        .await?;
        Ok(())
    })
    .await?;
    Ok(redirect!(index).with("status", "Pengguna berhasil dibuat."))
}

pub async fn update(
    actor: Authenticated<User>,
    user: User,
    Valid(input): Valid<UpdateUser>,
) -> laravel::Result<Redirect> {
    db::transaction(async |_| {
        let admin_role = lock_administrator(actor.id).await?;
        if actor.id == user.id && (!input.is_active || !input.role_ids.contains(&admin_role.id)) {
            invalid!(role_ids => "Anda tidak dapat menonaktifkan akun sendiri atau melepas role Administrator sendiri.");
        }
        let mut user = User::query().filter(User::id.eq(user.id)).lock_for_update().first().await?.or_abort(404)?;
        let old_roles: Vec<u64> = user.roles().get().await?.iter().map(|role| role.id).collect();
        let before = serde_json::json!({ "name": user.name, "email": user.email, "is_active": user.is_active, "role_ids": old_roles });
        let email_changed = user.email != input.email;
        update!(user { name: input.name, email: input.email, is_active: input.is_active }).await?;
        if email_changed {
            update!(user { email_verified_at: None::<laravel::time::Timestamp> }).await?;
        }
        user.roles().sync(&input.role_ids).await?;
        audit(actor.id, &user, "user.updated", before, &input.role_ids).await?;
        Ok(())
    }).await?;
    Ok(redirect!(index).with("status", "Pengguna berhasil diperbarui."))
}

async fn lock_administrator(actor_id: u64) -> laravel::Result<Role> {
    let role = Role::query()
        .filter(Role::slug.eq("administrator"))
        .lock_for_update()
        .first()
        .await?
        .or_abort(403)?;
    let actor = User::find_or_fail(actor_id).await?;
    actor.authorize(UserPolicy::manage, ()).await?;
    Ok(role)
}

async fn audit(
    actor: u64,
    user: &User,
    action: &str,
    before: serde_json::Value,
    role_ids: &[u64],
) -> laravel::Result<()> {
    let subject_id = user.id;
    let properties = serde_json::json!({ "before": before, "after": {
        "name": user.name, "email": user.email, "is_active": user.is_active, "role_ids": role_ids
    }});
    let now = laravel::now().timestamp();
    db::query!(
        "INSERT INTO activity_logs (user_id, action, subject_type, subject_id, properties, created_at)
        VALUES ({actor}, {action}, 'user', {subject_id}, {properties}, {now})"
    )
    .insert()
    .await?;
    Ok(())
}
