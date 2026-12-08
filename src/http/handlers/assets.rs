use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::{Timestamp, civil::Date};
use laravel::validation::invalid;
use serde::{Deserialize, Serialize};

use crate::actions::assets as asset_changes;
use crate::http::handlers::locations;
use crate::models::{
    Asset, AssetAssignment, AssetCategory, AssetCondition, AssetHistory, AssetPolicy, AssetStatus, User,
};

#[derive(Clone, Copy, Debug, Deserialize, Serialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Sort {
    Newest,
    Oldest,
    Name,
    Code,
}

#[laravel::query]
pub struct Filters {
    #[validate(max_length(150))]
    search: Option<String>,
    asset_category_id: Option<u64>,
    location_id: Option<u64>,
    condition: Option<AssetCondition>,
    status: Option<AssetStatus>,
    assigned_to: Option<u64>,
    sort: Option<Sort>,
}

#[laravel::input(fills = Asset)]
#[validate(authorize(AssetPolicy::manage))]
pub struct StoreAsset {
    #[validate(required, max_length(50), unique(Asset::asset_code))]
    asset_code: String,
    #[validate(required, max_length(150))]
    name: String,
    #[validate(required, exists(AssetCategory::id))]
    asset_category_id: u64,
    #[validate(max_length(100))]
    brand: Option<String>,
    #[validate(max_length(100))]
    model: Option<String>,
    #[validate(max_length(150))]
    serial_number: Option<String>,
    purchase_date: Option<Date>,
    warranty_until: Option<Date>,
    condition: AssetCondition,
    status: AssetStatus,
    #[validate(exists(crate::models::Location::id))]
    location_id: Option<u64>,
    #[validate(max_length(10000))]
    notes: Option<String>,
}

#[laravel::input(fills = Asset)]
#[validate(authorize(AssetPolicy::manage))]
pub struct UpdateAsset {
    #[validate(required, max_length(50), unique(Asset::asset_code, ignore = route("asset")))]
    asset_code: String,
    #[validate(required, max_length(150))]
    name: String,
    #[validate(required, exists(AssetCategory::id))]
    asset_category_id: u64,
    #[validate(max_length(100))]
    brand: Option<String>,
    #[validate(max_length(100))]
    model: Option<String>,
    #[validate(max_length(150))]
    serial_number: Option<String>,
    purchase_date: Option<Date>,
    warranty_until: Option<Date>,
    condition: AssetCondition,
    status: AssetStatus,
    #[validate(exists(crate::models::Location::id))]
    location_id: Option<u64>,
    #[validate(max_length(10000))]
    notes: Option<String>,
    #[fill(skip)]
    #[validate(max_length(2000))]
    change_note: Option<String>,
}

#[derive(Serialize)]
struct CategoryOption {
    id: u64,
    name: String,
    is_active: bool,
}

#[derive(Serialize)]
struct HistoryData {
    id: u64,
    event_type: String,
    old_value: Option<serde_json::Value>,
    new_value: Option<serde_json::Value>,
    notes: Option<String>,
    actor_name: Option<String>,
    created_at: Timestamp,
}

#[derive(Serialize)]
struct UserOption {
    id: u64,
    name: String,
    email: String,
    is_active: bool,
}

#[derive(Serialize)]
struct AssignmentData {
    id: u64,
    user_id: u64,
    user_name: String,
    assigned_by_name: String,
    assigned_at: Timestamp,
    returned_at: Option<Timestamp>,
    notes: Option<String>,
}

pub async fn index(actor: Authenticated<User>, Query(filters): Query<Filters>) -> laravel::Result<Page> {
    actor.authorize(AssetPolicy::view_any, ()).await?;
    let mut query = Asset::query().with((
        Asset::asset_category,
        Asset::location,
        Asset::active_assignments.with(AssetAssignment::user),
    ));
    if let Some(search) = &filters.search {
        query = query.filter(
            Asset::asset_code.contains(search) | Asset::name.contains(search) | Asset::serial_number.contains(search),
        );
    }
    if let Some(category_id) = filters.asset_category_id {
        query = query.filter(Asset::asset_category_id.eq(category_id));
    }
    if let Some(location_id) = filters.location_id {
        query = query.filter(Asset::location_id.eq(Some(location_id)));
    }
    if let Some(condition) = filters.condition {
        query = query.filter(Asset::condition.eq(condition));
    }
    if let Some(user_id) = filters.assigned_to {
        query = query.has_where(Asset::active_assignments, AssetAssignment::user_id.eq(user_id));
    }
    query = if let Some(status) = filters.status {
        query.filter(Asset::status.eq(status))
    } else {
        query.filter(Asset::status.ne(AssetStatus::Archived))
    };
    let sort = filters.sort.unwrap_or(Sort::Newest);
    query = match sort {
        Sort::Newest => query.order_by(Asset::created_at.desc()).order_by(Asset::id.desc()),
        Sort::Oldest => query.order_by(Asset::created_at).order_by(Asset::id),
        Sort::Name => query.order_by(Asset::name).order_by(Asset::id),
        Sort::Code => query.order_by(Asset::asset_code).order_by(Asset::id),
    };
    let assets = query.paginate(15).await?.with_query_string();
    let categories = category_options(None, false).await?;
    let locations = locations::parent_options(None).await?;
    let users = user_options(false).await?;
    let can_manage = actor.can(AssetPolicy::manage, ()).await?;
    Ok(inertia::render(
        "assets/Index",
        props! {
            assets, categories, locations, users, can_manage, conditions => AssetCondition::ALL, statuses => AssetStatus::ALL,
            filters => props! { search => filters.search.unwrap_or_default(), asset_category_id => filters.asset_category_id,
                location_id => filters.location_id, condition => filters.condition, status => filters.status,
                assigned_to => filters.assigned_to, sort }
        },
    ))
}

pub async fn create(actor: Authenticated<User>) -> laravel::Result<Page> {
    actor.authorize(AssetPolicy::manage, ()).await?;
    let categories = category_options(None, true).await?;
    let locations: Vec<_> = locations::parent_options(None)
        .await?
        .into_iter()
        .filter(|location| location.is_active)
        .collect();
    Ok(inertia::render(
        "assets/Form",
        props! {
            asset => None::<Asset>, categories, locations, conditions => AssetCondition::ALL, statuses => AssetStatus::MANUAL
        },
    ))
}

pub async fn edit(actor: Authenticated<User>, asset: Asset) -> laravel::Result<Page> {
    actor.authorize(AssetPolicy::manage, ()).await?;
    ensure_editable(&asset)?;
    let categories = category_options(Some(asset.asset_category_id), true).await?;
    let locations: Vec<_> = locations::parent_options(None)
        .await?
        .into_iter()
        .filter(|location| location.is_active || Some(location.id) == asset.location_id)
        .collect();
    Ok(inertia::render(
        "assets/Form",
        props! { asset, categories, locations,
        conditions => AssetCondition::ALL, statuses => AssetStatus::MANUAL },
    ))
}

pub async fn store(actor: Authenticated<User>, Valid(input): Valid<StoreAsset>) -> laravel::Result<Redirect> {
    validate_details(input.status, input.purchase_date, input.warranty_until)?;
    let asset = db::transaction(async |_| {
        asset_changes::validate_masters(input.asset_category_id, input.location_id, None).await?;
        let asset = create!(Asset { ..input }).await?;
        asset_changes::record(actor.id, &asset, "created", serde_json::Value::Null, None).await?;
        Ok(asset)
    })
    .await?;
    Ok(redirect!(show, &asset).with("status", "Aset berhasil dibuat."))
}

pub async fn update(
    actor: Authenticated<User>,
    asset: Asset,
    Valid(input): Valid<UpdateAsset>,
) -> laravel::Result<Redirect> {
    validate_details(input.status, input.purchase_date, input.warranty_until)?;
    db::transaction(async |_| {
        let mut asset = Asset::query()
            .filter(Asset::id.eq(asset.id))
            .lock_for_update()
            .first()
            .await?
            .or_abort(404)?;
        ensure_editable(&asset)?;
        asset_changes::validate_masters(input.asset_category_id, input.location_id, Some(&asset)).await?;
        let before = serde_json::to_value(&asset)?;
        update!(asset { ..&input }).await?;
        asset_changes::record(actor.id, &asset, "updated", before, input.change_note.as_deref()).await?;
        Ok(())
    })
    .await?;
    Ok(redirect!(show, &asset).with("status", "Aset berhasil diperbarui."))
}

pub async fn show(actor: Authenticated<User>, asset: Asset) -> laravel::Result<Page> {
    actor.authorize(AssetPolicy::view, &asset).await?;
    let asset = Asset::query()
        .filter(Asset::id.eq(asset.id))
        .with((Asset::asset_category, Asset::location))
        .first()
        .await?
        .or_abort(404)?;
    let current_assignment = AssetAssignment::query()
        .filter(AssetAssignment::asset_id.eq(asset.id))
        .filter(AssetAssignment::returned_at.is_null())
        .with((AssetAssignment::user, AssetAssignment::assigner))
        .first()
        .await?
        .map(assignment_data);
    let assignment_histories = AssetAssignment::query()
        .filter(AssetAssignment::asset_id.eq(asset.id))
        .with((AssetAssignment::user, AssetAssignment::assigner))
        .order_by(AssetAssignment::assigned_at.desc())
        .order_by(AssetAssignment::id.desc())
        .paginate(20)
        .await?
        .map(assignment_data)
        .with_query_string();
    let histories = AssetHistory::query()
        .filter(AssetHistory::asset_id.eq(asset.id))
        .with(AssetHistory::actor)
        .order_by(AssetHistory::id.desc())
        .paginate(20)
        .await?
        .map(|history| HistoryData {
            id: history.id,
            actor_name: history.actor.as_ref().map(|user| user.name.clone()),
            event_type: history.event_type,
            old_value: history.old_value,
            new_value: history.new_value,
            notes: history.notes,
            created_at: history.created_at,
        })
        .with_query_string();
    let can_manage = actor.can(AssetPolicy::manage, ()).await?;
    let categories = category_options(None, false).await?;
    let locations = locations::parent_options(None).await?;
    let users = user_options(true).await?;
    Ok(inertia::render(
        "assets/Show",
        props! {
            asset, histories, assignment_histories, current_assignment, can_manage, categories, locations, users,
            effective_date => laravel::time::today().to_string()
        },
    ))
}

fn validate_details(
    status: AssetStatus,
    purchase_date: Option<Date>,
    warranty_until: Option<Date>,
) -> laravel::Result<()> {
    if !AssetStatus::MANUAL.contains(&status) {
        invalid!(status => "Status yang dapat dipilih adalah Tersedia atau Pemeliharaan. Gunakan tindakan khusus untuk penugasan atau arsip.");
    }
    if let (Some(purchase), Some(warranty)) = (purchase_date, warranty_until)
        && warranty < purchase
    {
        invalid!(warranty_until => "Tanggal akhir garansi tidak boleh sebelum tanggal pembelian.");
    }
    Ok(())
}

fn ensure_editable(asset: &Asset) -> laravel::Result<()> {
    if !AssetStatus::MANUAL.contains(&asset.status) {
        return Err(laravel::abort(409));
    }
    Ok(())
}

async fn category_options(current: Option<u64>, active_only: bool) -> laravel::Result<Vec<CategoryOption>> {
    let mut query = AssetCategory::query();
    if active_only {
        query = if let Some(id) = current {
            query.filter(AssetCategory::is_active.eq(true) | AssetCategory::id.eq(id))
        } else {
            query.filter(AssetCategory::is_active.eq(true))
        };
    }
    Ok(query
        .order_by(AssetCategory::name)
        .order_by(AssetCategory::id)
        .get()
        .await?
        .into_iter()
        .map(|category| CategoryOption {
            id: category.id,
            name: category.name,
            is_active: category.is_active,
        })
        .collect())
}

async fn user_options(active_only: bool) -> laravel::Result<Vec<UserOption>> {
    let query = if active_only {
        User::query().filter(User::is_active.eq(true))
    } else {
        User::query()
    };
    Ok(query
        .order_by(User::name)
        .order_by(User::id)
        .get()
        .await?
        .into_iter()
        .map(|user| UserOption {
            id: user.id,
            name: user.name,
            email: user.email,
            is_active: user.is_active,
        })
        .collect())
}

fn assignment_data(assignment: AssetAssignment) -> AssignmentData {
    AssignmentData {
        id: assignment.id,
        user_id: assignment.user.id,
        user_name: assignment.user.name.clone(),
        assigned_by_name: assignment.assigner.name.clone(),
        assigned_at: assignment.assigned_at,
        returned_at: assignment.returned_at,
        notes: assignment.notes,
    }
}
