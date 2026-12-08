use laravel::auth::Authenticated;
use laravel::prelude::*;

use crate::actions::asset_assignments;
use crate::http::handlers::assets;
use crate::models::{Asset, AssetPolicy, User};

#[laravel::input]
#[validate(authorize(AssetPolicy::manage))]
pub struct StoreReturn {
    #[validate(max_length(2000))]
    notes: Option<String>,
}

pub async fn store(
    actor: Authenticated<User>,
    asset: Asset,
    Valid(input): Valid<StoreReturn>,
) -> laravel::Result<Redirect> {
    actor.authorize(AssetPolicy::manage, ()).await?;
    asset_assignments::return_asset(asset.id, actor.id, input.notes).await?;

    Ok(redirect!(assets::show, &asset).with("status", "Aset berhasil dikembalikan."))
}
