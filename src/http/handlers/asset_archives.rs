use laravel::auth::Authenticated;
use laravel::db;
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::actions::assets as asset_changes;
use crate::http::handlers::assets;
use crate::models::{Asset, AssetPolicy, AssetStatus, User};

#[laravel::input]
#[validate(authorize(AssetPolicy::manage))]
pub struct StoreArchive {
    #[validate(required, max_length(2000))]
    reason: String,
}

pub async fn store(
    actor: Authenticated<User>,
    asset: Asset,
    Valid(input): Valid<StoreArchive>,
) -> laravel::Result<Redirect> {
    db::transaction(async |_| {
        let mut asset = Asset::query()
            .filter(Asset::id.eq(asset.id))
            .lock_for_update()
            .first()
            .await?
            .or_abort(404)?;
        if asset.status == AssetStatus::Archived {
            return Ok(());
        }
        if asset.status == AssetStatus::Assigned {
            invalid!(reason => "Kembalikan penugasan aset sebelum mengarsipkannya.");
        }
        let before = serde_json::to_value(&asset)?;
        update!(asset {
            status: AssetStatus::Archived
        })
        .await?;
        asset_changes::record(actor.id, &asset, "archived", before, Some(&input.reason)).await?;
        Ok(())
    })
    .await?;
    Ok(redirect!(assets::show, &asset).with("status", "Aset berhasil diarsipkan."))
}
