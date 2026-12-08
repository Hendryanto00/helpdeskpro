use std::collections::HashSet;

use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;
use serde::Serialize;

use crate::models::{Location, LocationPolicy, User};

#[laravel::query]
pub struct Filters {
    #[validate(max_length(100))]
    search: Option<String>,
    is_active: Option<bool>,
    parent_id: Option<u64>,
}

#[laravel::input(fills = Location)]
#[validate(authorize(LocationPolicy::manage))]
pub struct LocationInput {
    #[validate(required, max_length(100))]
    name: String,
    #[validate(max_length(2000))]
    description: Option<String>,
    #[validate(exists(Location::id))]
    parent_id: Option<u64>,
    #[serde(default)]
    is_active: bool,
}

#[derive(Serialize)]
pub(crate) struct ParentOption {
    pub id: u64,
    pub label: String,
    pub is_active: bool,
}

pub async fn index(actor: Authenticated<User>, Query(filters): Query<Filters>) -> laravel::Result<Page> {
    actor.authorize(LocationPolicy::manage, ()).await?;
    let mut query = Location::query().with(Location::parent);
    if let Some(search) = &filters.search {
        query = query.filter(Location::name.contains(search));
    }
    if let Some(active) = filters.is_active {
        query = query.filter(Location::is_active.eq(active));
    }
    if let Some(parent_id) = filters.parent_id {
        query = if parent_id == 0 {
            query.filter(Location::parent_id.is_null())
        } else {
            query.filter(Location::parent_id.eq(Some(parent_id)))
        };
    }
    let locations = query
        .order_by(Location::name)
        .order_by(Location::id)
        .paginate(15)
        .await?
        .with_query_string();
    let parents = parent_options(None).await?;
    Ok(inertia::render(
        "locations/Index",
        props! {
            locations, parents, search => filters.search.unwrap_or_default(), is_active => filters.is_active,
            parent_id => filters.parent_id
        },
    ))
}

pub async fn create(actor: Authenticated<User>) -> laravel::Result<Page> {
    actor.authorize(LocationPolicy::manage, ()).await?;
    let parents = parent_options(None).await?;
    Ok(inertia::render(
        "locations/Form",
        props! { location => None::<Location>, parents },
    ))
}

pub async fn edit(actor: Authenticated<User>, location: Location) -> laravel::Result<Page> {
    actor.authorize(LocationPolicy::manage, ()).await?;
    let parents = parent_options(Some(location.id)).await?;
    Ok(inertia::render("locations/Form", props! { location, parents }))
}

pub async fn store(actor: Authenticated<User>, Valid(input): Valid<LocationInput>) -> laravel::Result<Redirect> {
    db::transaction(async |_| {
        let hierarchy = Location::query().order_by(Location::id).lock_for_update().get().await?;
        validate_hierarchy(&hierarchy, None, input.parent_id, input.is_active)?;
        let location = create!(Location { ..input }).await?;
        audit(actor.id, &location, "location.created", serde_json::Value::Null).await?;
        Ok(())
    })
    .await?;
    Ok(redirect!(index).with("status", "Lokasi berhasil dibuat."))
}

pub async fn update(
    actor: Authenticated<User>,
    location: Location,
    Valid(input): Valid<LocationInput>,
) -> laravel::Result<Redirect> {
    db::transaction(async |_| {
        // Serialize hierarchy edits so concurrent moves cannot create a cycle...
        let hierarchy = Location::query().order_by(Location::id).lock_for_update().get().await?;
        let mut location = hierarchy
            .iter()
            .find(|item| item.id == location.id)
            .cloned()
            .or_abort(404)?;
        validate_hierarchy(&hierarchy, Some(location.id), input.parent_id, input.is_active)?;
        let before = serde_json::to_value(&location)?;
        update!(location { ..input }).await?;
        audit(actor.id, &location, "location.updated", before).await?;
        Ok(())
    })
    .await?;
    Ok(redirect!(index).with("status", "Lokasi berhasil diperbarui."))
}

fn validate_hierarchy(
    locations: &[Location],
    location_id: Option<u64>,
    parent_id: Option<u64>,
    is_active: bool,
) -> laravel::Result<()> {
    if let Some(id) = location_id {
        if is_descendant(locations, parent_id, id) {
            invalid!(parent_id => "Induk lokasi tidak boleh dirinya sendiri atau turunannya.");
        }
        if !is_active
            && locations
                .iter()
                .any(|location| location.parent_id == Some(id) && location.is_active)
        {
            invalid!(is_active => "Nonaktifkan atau pindahkan seluruh lokasi anak yang aktif terlebih dahulu.");
        }
    }
    if let Some(parent_id) = parent_id {
        let Some(parent) = locations.iter().find(|location| location.id == parent_id) else {
            invalid!(parent_id => "Lokasi induk tidak tersedia.");
        };
        if is_active && !parent.is_active {
            invalid!(parent_id => "Lokasi aktif harus berada di bawah induk yang aktif.");
        }
    }
    Ok(())
}

fn is_descendant(locations: &[Location], mut candidate: Option<u64>, ancestor_id: u64) -> bool {
    let mut visited = HashSet::new();
    while let Some(id) = candidate {
        if id == ancestor_id || !visited.insert(id) {
            return true;
        }
        candidate = locations
            .iter()
            .find(|location| location.id == id)
            .and_then(|location| location.parent_id);
    }
    false
}

pub(crate) async fn parent_options(exclude: Option<u64>) -> laravel::Result<Vec<ParentOption>> {
    let locations = Location::query()
        .order_by(Location::name)
        .order_by(Location::id)
        .get()
        .await?;
    Ok(locations
        .iter()
        .filter(|location| exclude.is_none_or(|id| !is_descendant(&locations, Some(location.id), id)))
        .map(|location| {
            let mut names = vec![location.name.clone()];
            let mut parent_id = location.parent_id;
            let mut visited = HashSet::from([location.id]);
            while let Some(parent) = locations.iter().find(|item| Some(item.id) == parent_id) {
                if !visited.insert(parent.id) {
                    break;
                }
                names.push(parent.name.clone());
                parent_id = parent.parent_id;
            }
            names.reverse();
            ParentOption {
                id: location.id,
                label: names.join(" / "),
                is_active: location.is_active,
            }
        })
        .collect())
}

async fn audit(actor: u64, location: &Location, action: &str, before: serde_json::Value) -> laravel::Result<()> {
    let subject_id = location.id;
    let properties = serde_json::json!({ "before": before, "after": location });
    let now = laravel::now().timestamp();
    db::query!(
        "INSERT INTO activity_logs (user_id, action, subject_type, subject_id, properties, created_at)
        VALUES ({actor}, {action}, 'location', {subject_id}, {properties}, {now})"
    )
    .insert()
    .await?;
    Ok(())
}
