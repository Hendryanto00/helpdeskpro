use laravel::auth::policy;
use laravel::model::{BelongsTo, HasMany, model};
use laravel::prelude::Enum;
use laravel::time::{Timestamp, civil::Date};
use serde::{Deserialize, Serialize};

use super::{AssetCategory, Location, User};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum AssetCondition {
    Good,
    Fair,
    Damaged,
    Retired,
}

impl AssetCondition {
    pub const ALL: [Self; 4] = [Self::Good, Self::Fair, Self::Damaged, Self::Retired];
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum AssetStatus {
    Available,
    Assigned,
    Maintenance,
    Archived,
}

impl AssetStatus {
    pub const ALL: [Self; 4] = [Self::Available, Self::Assigned, Self::Maintenance, Self::Archived];
    pub const MANUAL: [Self; 2] = [Self::Available, Self::Maintenance];
}

#[model]
pub struct Asset {
    pub id: u64,
    pub asset_code: String,
    pub asset_category_id: u64,
    pub name: String,
    pub brand: Option<String>,
    pub model: Option<String>,
    pub serial_number: Option<String>,
    pub purchase_date: Option<Date>,
    pub warranty_until: Option<Date>,
    #[default]
    pub condition: AssetCondition,
    #[default]
    pub status: AssetStatus,
    pub location_id: Option<u64>,
    pub notes: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    #[belongs_to]
    pub asset_category: BelongsTo<AssetCategory>,
    #[belongs_to]
    pub location: BelongsTo<Option<Location>>,
    #[has_many(filter = AssetAssignment::returned_at.is_null())]
    pub active_assignments: HasMany<AssetAssignment>,
}

#[model]
pub struct AssetHistory {
    pub id: u64,
    pub asset_id: u64,
    pub changed_by: Option<u64>,
    pub event_type: String,
    pub old_value: Option<serde_json::Value>,
    pub new_value: Option<serde_json::Value>,
    pub notes: Option<String>,
    pub created_at: Timestamp,
    #[belongs_to(foreign_key = "changed_by")]
    pub actor: BelongsTo<Option<User>>,
}

#[model]
pub struct AssetAssignment {
    pub id: u64,
    pub asset_id: u64,
    pub user_id: u64,
    pub assigned_by: u64,
    pub assigned_at: Timestamp,
    pub returned_at: Option<Timestamp>,
    pub notes: Option<String>,
    #[belongs_to]
    pub asset: BelongsTo<Asset>,
    #[belongs_to(foreign_key = "user_id")]
    pub user: BelongsTo<User>,
    #[belongs_to(foreign_key = "assigned_by")]
    pub assigner: BelongsTo<User>,
}

pub struct AssetPolicy;

#[policy]
impl AssetPolicy {
    pub async fn view_any(user: &User) -> laravel::Result<bool> {
        Ok(user.can_manage_asset_masters().await? || user.can_view_ticket_queue().await?)
    }

    pub async fn view(user: &User, _asset: &Asset) -> laravel::Result<bool> {
        Ok(user.can_manage_asset_masters().await? || user.can_view_ticket_queue().await?)
    }

    pub async fn manage(user: &User) -> laravel::Result<bool> {
        user.can_manage_asset_masters().await
    }
}
