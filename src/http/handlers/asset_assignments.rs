use laravel::auth::Authenticated;
use laravel::prelude::*;
use laravel::time::civil::Date;

use crate::actions::asset_assignments;
use crate::http::handlers::assets;
use crate::models::{Asset, AssetPolicy, User};

#[laravel::input]
#[validate(authorize(AssetPolicy::manage))]
pub struct StoreAssignment {
    #[validate(required, exists(User::id))]
    user_id: u64,
    #[validate(required, today_or_before)]
    effective_date: Date,
    #[validate(max_length(2000))]
    notes: Option<String>,
}

pub async fn store(
    actor: Authenticated<User>,
    asset: Asset,
    Valid(input): Valid<StoreAssignment>,
) -> laravel::Result<Redirect> {
    actor.authorize(AssetPolicy::manage, ()).await?;
    asset_assignments::assign(asset.id, input.user_id, actor.id, input.effective_date, input.notes).await?;

    Ok(redirect!(assets::show, &asset).with("status", "Penanggung jawab aset berhasil diperbarui."))
}
