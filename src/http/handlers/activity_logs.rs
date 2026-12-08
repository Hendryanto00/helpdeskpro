use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::models::{ActivityLog, Role, User, UserPolicy};

#[laravel::query]
pub struct Filters {
    #[validate(max_length(100))]
    action: Option<String>,
    #[validate(max_length(100))]
    subject_type: Option<String>,
    user_id: Option<u64>,
    subject_id: Option<u64>,
}

#[derive(Serialize)]
struct LogData {
    id: u64,
    user_id: Option<u64>,
    actor_name: Option<String>,
    action: String,
    subject_type: String,
    subject_id: u64,
    properties: serde_json::Value,
    created_at: Timestamp,
}

pub async fn index(actor: Authenticated<User>, Query(filters): Query<Filters>) -> laravel::Result<Page> {
    actor.authorize(UserPolicy::manage, ()).await?;
    let role_names: std::collections::BTreeMap<u64, String> = Role::query()
        .get()
        .await?
        .into_iter()
        .map(|role| (role.id, role.name))
        .collect();
    let mut query = ActivityLog::query().with(ActivityLog::actor);
    if let Some(action) = &filters.action {
        query = query.filter(ActivityLog::action.contains(action));
    }
    if let Some(subject_type) = &filters.subject_type {
        query = query.filter(ActivityLog::subject_type.eq(subject_type));
    }
    if let Some(user_id) = filters.user_id {
        query = query.filter(ActivityLog::user_id.eq(Some(user_id)));
    }
    if let Some(subject_id) = filters.subject_id {
        query = query.filter(ActivityLog::subject_id.eq(subject_id));
    }
    let logs = query
        .order_by(ActivityLog::created_at.desc())
        .order_by(ActivityLog::id.desc())
        .paginate(20)
        .await?
        .map(|log| LogData {
            id: log.id,
            user_id: log.user_id,
            actor_name: log.actor.as_ref().map(|user| user.name.clone()),
            action: log.action,
            subject_type: log.subject_type,
            subject_id: log.subject_id,
            properties: log.properties,
            created_at: log.created_at,
        })
        .with_query_string();
    Ok(inertia::render(
        "activity_logs/Index",
        props! {
            logs, role_names, filters => props! { action => filters.action.unwrap_or_default(),
                subject_type => filters.subject_type.unwrap_or_default(), user_id => filters.user_id, subject_id => filters.subject_id }
        },
    ))
}
