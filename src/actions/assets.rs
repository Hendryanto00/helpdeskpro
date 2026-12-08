use laravel::db;
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::models::{Asset, AssetCategory, AssetHistory, Location};

pub async fn validate_masters(
    category_id: u64,
    location_id: Option<u64>,
    current: Option<&Asset>,
) -> laravel::Result<()> {
    let category = AssetCategory::query()
        .filter(AssetCategory::id.eq(category_id))
        .shared_lock()
        .first()
        .await?
        .or_abort(404)?;
    if !category.is_active && current.is_none_or(|asset| asset.asset_category_id != category_id) {
        invalid!(asset_category_id => "Pilih kategori aset yang aktif.");
    }
    if let Some(location_id) = location_id {
        let location = Location::query()
            .filter(Location::id.eq(location_id))
            .shared_lock()
            .first()
            .await?
            .or_abort(404)?;
        if !location.is_active && current.is_none_or(|asset| asset.location_id != Some(location_id)) {
            invalid!(location_id => "Pilih lokasi yang aktif.");
        }
    }
    Ok(())
}

pub async fn record(
    actor_id: u64,
    asset: &Asset,
    event_type: &str,
    before: serde_json::Value,
    notes: Option<&str>,
) -> laravel::Result<()> {
    let after = serde_json::to_value(asset)?;
    let before = if before.is_null() { None } else { Some(before) };
    record_values(actor_id, asset.id, event_type, before, Some(after), notes).await
}

pub async fn record_values(
    actor_id: u64,
    asset_id: u64,
    event_type: &str,
    before: Option<serde_json::Value>,
    after: Option<serde_json::Value>,
    notes: Option<&str>,
) -> laravel::Result<()> {
    let now = laravel::now().timestamp();
    create!(AssetHistory {
        asset_id,
        changed_by: Some(actor_id),
        event_type,
        old_value: before.clone(),
        new_value: after.clone(),
        notes: notes.map(str::to_owned),
        created_at: now,
    })
    .await?;
    let subject_id = asset_id;
    let action = format!("asset.{event_type}");
    let properties = serde_json::json!({ "before": before, "after": after, "notes": notes });
    db::query!(
        "INSERT INTO activity_logs (user_id, action, subject_type, subject_id, properties, created_at)
        VALUES ({actor_id}, {action}, 'asset', {subject_id}, {properties}, {now})"
    )
    .insert()
    .await?;
    Ok(())
}
