use std::collections::BTreeMap;

use laravel::auth::Authenticated;
use laravel::db::{self, col};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::{Timestamp, civil::Date};
use laravel::validation::invalid;
use serde::Serialize;

use crate::models::{AssetPolicy, TicketPolicy, User};

#[laravel::query]
pub struct Filters {
    start_date: Option<String>,
    end_date: Option<String>,
}

#[derive(db::FromRow, Serialize)]
struct RecentTicket {
    id: u64,
    ticket_number: String,
    subject: String,
    status: String,
    priority: String,
    created_at: Timestamp,
}

#[derive(Serialize)]
struct AssetSummary {
    total: u64,
    by_status: BTreeMap<String, u64>,
    by_condition: BTreeMap<String, u64>,
    by_category: BTreeMap<String, u64>,
}

#[laravel::auth::page(home)]
pub async fn show(actor: Authenticated<User>, Query(filters): Query<Filters>) -> laravel::Result<Page> {
    actor.authorize(TicketPolicy::create, ()).await?;
    let start = date_boundary(filters.start_date.as_deref(), false)?;
    let end = date_boundary(filters.end_date.as_deref(), true)?;
    if let (Some(start), Some(end)) = (start, end)
        && start >= end
    {
        invalid!(end_date => "Tanggal akhir harus sama dengan atau setelah tanggal awal.");
    }

    let is_supervisor = actor.is_supervisor().await?;
    let is_support = actor.is_it_support().await?;
    let mut tickets = db::table("tickets");
    if !is_supervisor {
        let own = col("requester_id").eq(actor.id);
        tickets = tickets.filter(if is_support {
            own | col("status").eq("open") | col("assignee_id").eq(actor.id)
        } else {
            own
        });
    }
    tickets = in_period(tickets, "created_at", start, end);
    let by_status = counts(tickets.clone(), "status").await?;
    let by_priority = counts(tickets.clone(), "priority").await?;
    let total: u64 = by_status.values().sum();
    let recent = ticket_list(tickets.clone()).await?;
    let attention = ticket_list(
        tickets.filter(col("priority").is_in(["high", "urgent"]) & !col("status").is_in(["resolved", "closed"])),
    )
    .await?;

    let assets = if actor.can(AssetPolicy::view_any, ()).await? {
        let query = in_period(db::table("assets"), "assets.created_at", start, end);
        let by_status = counts(query.clone(), "status").await?;
        let by_condition = counts(query.clone(), "condition").await?;
        let by_category = counts(
            query.join(
                "asset_categories",
                col("asset_categories.id").eq(col("assets.asset_category_id")),
            ),
            "asset_categories.name",
        )
        .await?;
        Some(AssetSummary {
            total: by_status.values().sum(),
            by_status,
            by_condition,
            by_category,
        })
    } else {
        None
    };

    Ok(inertia::render(
        "Dashboard",
        props! {
            name => &actor.name, filters => props! { start_date => filters.start_date, end_date => filters.end_date },
            ticket_scope => if is_supervisor { "all" } else if is_support { "support" } else { "own" },
            tickets => props! { total, by_status, by_priority, recent, attention }, assets
        },
    ))
}

fn date_boundary(value: Option<&str>, exclusive_end: bool) -> laravel::Result<Option<Timestamp>> {
    let Some(value) = value.filter(|value| !value.is_empty()) else {
        return Ok(None);
    };
    let parsed = value
        .parse::<Date>()
        .ok()
        .filter(|date| value.len() == 10 && date.year() >= 1 && date.year() <= 9998);
    let Some(date) = parsed else {
        if exclusive_end {
            invalid!(end_date => "Masukkan tanggal akhir yang valid (YYYY-MM-DD).");
        }
        invalid!(start_date => "Masukkan tanggal awal yang valid (YYYY-MM-DD).");
    };
    let date = if exclusive_end { date.tomorrow()? } else { date };
    Ok(Some(date.at(0, 0, 0, 0).in_tz("Asia/Jakarta")?.timestamp()))
}

fn in_period(query: db::Builder, column: &str, start: Option<Timestamp>, end: Option<Timestamp>) -> db::Builder {
    query
        .when_some(start, |query, start| query.filter(col(column).ge(start)))
        .when_some(end, |query, end| query.filter(col(column).lt(end)))
}

async fn counts(query: db::Builder, column: &str) -> laravel::Result<BTreeMap<String, u64>> {
    Ok(query
        .select((col(column), col("*").count().alias("total")))
        .group_by([col(column)])
        .get::<(String, u64)>()
        .await?
        .into_iter()
        .collect())
}

async fn ticket_list(query: db::Builder) -> laravel::Result<Vec<RecentTicket>> {
    query
        .select(["id", "ticket_number", "subject", "status", "priority", "created_at"])
        .order_by(col("created_at").desc())
        .order_by(col("id").desc())
        .limit(5)
        .get()
        .await
}
