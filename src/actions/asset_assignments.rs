use laravel::db;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::invalid;

use crate::actions::assets as asset_changes;
use crate::models::{Asset, AssetAssignment, AssetStatus, User};

pub async fn assign(
    asset_id: u64,
    user_id: u64,
    actor_id: u64,
    effective_date: Date,
    notes: Option<String>,
) -> laravel::Result<()> {
    let assigned_at = effective_date.at(0, 0, 0, 0).in_tz("UTC")?.timestamp();

    db::transaction(async |_| {
        let mut asset = Asset::query()
            .filter(Asset::id.eq(asset_id))
            .lock_for_update()
            .first()
            .await?
            .or_abort(404)?;
        let mut previous = AssetAssignment::query()
            .filter(AssetAssignment::asset_id.eq(asset_id))
            .filter(AssetAssignment::returned_at.is_null())
            .lock_for_update()
            .first()
            .await?;
        let event_type = match (asset.status, previous.as_ref()) {
            (AssetStatus::Available, None) => "assigned",
            (AssetStatus::Assigned, Some(_)) => "reassigned",
            (AssetStatus::Available, Some(_)) | (AssetStatus::Assigned, None) => {
                return Err(laravel::abort(409));
            }
            _ => return Err(laravel::abort(409)),
        };

        let user = User::query()
            .filter(User::id.eq(user_id))
            .lock_for_update()
            .first()
            .await?
            .or_abort(404)?;
        if !user.is_active {
            invalid!(user_id => "Pilih pengguna yang aktif.");
        }
        if previous
            .as_ref()
            .is_some_and(|assignment| assignment.user_id == user_id)
        {
            invalid!(user_id => "Pilih pengguna yang berbeda dari penanggung jawab saat ini.");
        }

        let before = previous.as_ref().map(assignment_value);
        let now = laravel::now().timestamp();
        if let Some(previous) = &mut previous {
            update!(previous { returned_at: Some(now) }).await?;
        }
        let assignment = create!(AssetAssignment {
            asset_id,
            user_id,
            assigned_by: actor_id,
            assigned_at,
            notes: notes.clone(),
        })
        .await?;
        update!(asset {
            status: AssetStatus::Assigned
        })
        .await?;
        asset_changes::record_values(
            actor_id,
            asset_id,
            event_type,
            before,
            Some(assignment_value(&assignment)),
            notes.as_deref(),
        )
        .await
    })
    .await
}

pub async fn return_asset(asset_id: u64, actor_id: u64, notes: Option<String>) -> laravel::Result<()> {
    db::transaction(async |_| {
        let mut asset = Asset::query()
            .filter(Asset::id.eq(asset_id))
            .lock_for_update()
            .first()
            .await?
            .or_abort(404)?;
        if asset.status != AssetStatus::Assigned {
            return Err(laravel::abort(409));
        }

        let mut assignment = AssetAssignment::query()
            .filter(AssetAssignment::asset_id.eq(asset_id))
            .filter(AssetAssignment::returned_at.is_null())
            .lock_for_update()
            .first()
            .await?
            .ok_or_else(|| laravel::abort(409))?;
        let before = assignment_value(&assignment);
        let now = laravel::now().timestamp();
        update!(assignment { returned_at: Some(now) }).await?;
        update!(asset {
            status: AssetStatus::Available
        })
        .await?;
        asset_changes::record_values(
            actor_id,
            asset_id,
            "returned",
            Some(before),
            Some(assignment_value(&assignment)),
            notes.as_deref(),
        )
        .await
    })
    .await
}

fn assignment_value(assignment: &AssetAssignment) -> serde_json::Value {
    serde_json::json!({
        "id": assignment.id,
        "user_id": assignment.user_id,
        "assigned_by": assignment.assigned_by,
        "assigned_at": assignment.assigned_at,
        "returned_at": assignment.returned_at,
        "notes": assignment.notes,
    })
}
