use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::models::{TicketCategory, TicketCategoryPolicy, User};

#[laravel::query]
pub struct Filters {
    #[validate(max_length(100))]
    search: Option<String>,
    is_active: Option<bool>,
}

#[laravel::input(fills = TicketCategory)]
#[validate(authorize(TicketCategoryPolicy::manage))]
pub struct StoreCategory {
    #[validate(required, max_length(100), unique(TicketCategory::name))]
    name: String,
    #[validate(max_length(2000))]
    description: Option<String>,
    #[serde(default)]
    is_active: bool,
}

#[laravel::input(fills = TicketCategory)]
#[validate(authorize(TicketCategoryPolicy::manage))]
pub struct UpdateCategory {
    #[validate(required, max_length(100), unique(TicketCategory::name, ignore = route("ticket_category")))]
    name: String,
    #[validate(max_length(2000))]
    description: Option<String>,
    #[serde(default)]
    is_active: bool,
}

pub async fn index(actor: Authenticated<User>, Query(filters): Query<Filters>) -> laravel::Result<Page> {
    actor.authorize(TicketCategoryPolicy::manage, ()).await?;
    let mut query = TicketCategory::query();
    if let Some(search) = &filters.search {
        query = query.filter(TicketCategory::name.contains(search));
    }
    if let Some(active) = filters.is_active {
        query = query.filter(TicketCategory::is_active.eq(active));
    }
    let categories = query
        .order_by(TicketCategory::name)
        .order_by(TicketCategory::id)
        .paginate(15)
        .await?
        .with_query_string();

    Ok(inertia::render(
        "ticket_categories/Index",
        props! {
            categories, search => filters.search.unwrap_or_default(), is_active => filters.is_active
        },
    ))
}

pub async fn create(actor: Authenticated<User>) -> laravel::Result<Page> {
    actor.authorize(TicketCategoryPolicy::manage, ()).await?;
    Ok(inertia::render("ticket_categories/Create", props! {}))
}

pub async fn edit(actor: Authenticated<User>, category: TicketCategory) -> laravel::Result<Page> {
    actor.authorize(TicketCategoryPolicy::manage, ()).await?;
    Ok(inertia::render("ticket_categories/Edit", props! { category }))
}

pub async fn store(actor: Authenticated<User>, Valid(input): Valid<StoreCategory>) -> laravel::Result<Redirect> {
    db::transaction(async |_| {
        let category = create!(TicketCategory { ..input }).await?;
        audit(actor.id, &category, "ticket_category.created", serde_json::Value::Null).await?;
        Ok(())
    })
    .await?;

    Ok(redirect!(index).with("status", "Kategori tiket berhasil dibuat."))
}

pub async fn update(
    actor: Authenticated<User>,
    category: TicketCategory,
    Valid(input): Valid<UpdateCategory>,
) -> laravel::Result<Redirect> {
    db::transaction(async |_| {
        let mut category = TicketCategory::query()
            .filter(TicketCategory::id.eq(category.id))
            .lock_for_update()
            .first()
            .await?
            .or_abort(404)?;
        let before = serde_json::to_value(&category)?;
        update!(category { ..input }).await?;
        audit(actor.id, &category, "ticket_category.updated", before).await?;
        Ok(())
    })
    .await?;

    Ok(redirect!(index).with("status", "Kategori tiket berhasil diperbarui."))
}

async fn audit(actor: u64, category: &TicketCategory, action: &str, before: serde_json::Value) -> laravel::Result<()> {
    let subject_id = category.id;
    let properties = serde_json::json!({ "before": before, "after": category });
    let now = laravel::now().timestamp();
    db::query!(
        "INSERT INTO activity_logs (user_id, action, subject_type, subject_id, properties, created_at)
        VALUES ({actor}, {action}, 'ticket_category', {subject_id}, {properties}, {now})"
    )
    .insert()
    .await?;
    Ok(())
}
