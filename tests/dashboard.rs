use app::models::{
    Asset, AssetCategory, AssetCondition, AssetStatus, Role, Ticket, TicketCategory, TicketPriority, TicketStatus, User,
};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;

async fn user_with_role(slug: &str) -> laravel::Result<User> {
    let user = User::factory().create().await?;
    let role = Role::query().filter(Role::slug.eq(slug)).first().await?.unwrap();
    user.roles().attach(&role).await?;
    Ok(user)
}

async fn ticket(user: &User, status: TicketStatus, assignee: Option<u64>, at: &str) -> laravel::Result<Ticket> {
    let category = TicketCategory::factory().create().await?;
    create!(Ticket {
        ticket_number: format!("HD-{}", laravel::str::ulid()),
        requester_id: user.id,
        assignee_id: assignee,
        category_id: category.id,
        subject: "Gangguan jaringan",
        description: "Deskripsi privat yang tidak diperlukan dashboard.",
        priority: TicketPriority::Urgent,
        status,
        created_at: at.parse::<Timestamp>()?,
    })
    .await
}

#[laravel::test]
async fn dashboard_requester_only_receives_own_ticket_aggregates_and_lists(app: Application) -> laravel::Result<()> {
    let actor = User::factory().create().await?;
    let other = User::factory().create().await?;
    let own = ticket(&actor, TicketStatus::Pending, None, "2026-12-08T03:00:00Z").await?;
    ticket(&other, TicketStatus::Open, None, "2026-12-08T04:00:00Z").await?;
    app.get("/dashboard")
        .acting_as(&actor)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Dashboard")
        .equals("ticket_scope", "own")
        .equals("tickets.total", 1)
        .equals("tickets.by_status", json!({"pending": 1}))
        .equals("tickets.by_priority", json!({"urgent": 1}))
        .has_count("tickets.recent", 1)
        .equals("tickets.recent.0.id", own.id)
        .missing("tickets.recent.0.description")
        .missing("tickets.recent.0.requester_id")
        .has_count("tickets.attention", 1)
        .equals("assets", json!(null));
    Ok(())
}

#[laravel::test]
async fn dashboard_support_scope_matches_ticket_visibility_and_excludes_completed_attention(
    app: Application,
) -> laravel::Result<()> {
    let actor = user_with_role("it_support").await?;
    let other = User::factory().create().await?;
    ticket(&actor, TicketStatus::Pending, None, "2026-12-08T01:00:00Z").await?;
    ticket(&other, TicketStatus::Open, None, "2026-12-08T02:00:00Z").await?;
    ticket(&other, TicketStatus::InProgress, Some(actor.id), "2026-12-08T03:00:00Z").await?;
    ticket(&other, TicketStatus::Closed, Some(actor.id), "2026-12-08T04:00:00Z").await?;
    ticket(&other, TicketStatus::Pending, Some(other.id), "2026-12-08T05:00:00Z").await?;
    app.get("/dashboard")
        .acting_as(&actor)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("ticket_scope", "support")
        .equals("tickets.total", 4)
        .equals(
            "tickets.by_status",
            json!({"pending": 1, "open": 1, "in_progress": 1, "closed": 1}),
        )
        .has_count("tickets.recent", 4)
        .has_count("tickets.attention", 3)
        .equals("assets.total", 0);
    Ok(())
}

#[laravel::test]
async fn dashboard_supervisor_sees_all_tickets_with_bounded_stable_recent_lists(
    app: Application,
) -> laravel::Result<()> {
    let actor = user_with_role("supervisor").await?;
    let other = User::factory().create().await?;
    let mut ids = Vec::new();
    for _ in 0..7 {
        ids.push(
            ticket(&other, TicketStatus::Open, None, "2026-12-08T03:00:00Z")
                .await?
                .id,
        );
    }
    ids.reverse();
    app.get("/dashboard")
        .acting_as(&actor)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("ticket_scope", "all")
        .equals("tickets.total", 7)
        .has_count("tickets.recent", 5)
        .equals("tickets.recent.0.id", ids[0])
        .equals("tickets.recent.4.id", ids[4])
        .has_count("tickets.attention", 5);
    Ok(())
}

#[laravel::test]
async fn dashboard_asset_summary_requires_asset_access_and_counts_archived_assets(
    app: Application,
) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    ticket(&owner, TicketStatus::Open, None, "2026-12-08T03:00:00Z").await?;
    let category = create!(AssetCategory { name: "Laptop" }).await?;
    for (code, status, condition) in [
        ("RPT-01", AssetStatus::Available, AssetCondition::Good),
        ("RPT-02", AssetStatus::Archived, AssetCondition::Retired),
    ] {
        create!(Asset {
            asset_code: code,
            asset_category_id: category.id,
            name: "Laptop kantor",
            status,
            condition,
        })
        .await?;
    }
    for slug in ["asset_manager", "administrator", "supervisor", "it_support"] {
        let actor = user_with_role(slug).await?;
        let page = app.get("/dashboard").acting_as(&actor).await;
        let page = page.assert_ok().assert_inertia();
        page.equals("assets.total", 2)
            .equals("assets.by_status", json!({"available": 1, "archived": 1}))
            .equals("assets.by_condition", json!({"good": 1, "retired": 1}))
            .equals("assets.by_category", json!({"Laptop": 2}));
        if slug == "administrator" || slug == "asset_manager" {
            page.equals("tickets.total", 0).equals("ticket_scope", "own");
        }
    }
    Ok(())
}

#[laravel::test]
async fn dashboard_period_uses_inclusive_wib_dates_for_all_aggregates_and_lists(
    app: Application,
) -> laravel::Result<()> {
    let actor = user_with_role("supervisor").await?;
    let category = create!(AssetCategory { name: "Perangkat" }).await?;
    for (index, at) in [
        "2026-12-07T16:59:59Z",
        "2026-12-07T17:00:00Z",
        "2026-12-08T16:59:59Z",
        "2026-12-08T17:00:00Z",
    ]
    .into_iter()
    .enumerate()
    {
        ticket(&actor, TicketStatus::Open, None, at).await?;
        create!(Asset {
            asset_code: format!("RPT-DATE-{index}"),
            asset_category_id: category.id,
            name: "Perangkat kantor",
            created_at: at.parse::<Timestamp>()?,
        })
        .await?;
    }
    for (query, expected) in [
        ("start_date=2026-12-08&end_date=2026-12-08", 2),
        ("start_date=2026-12-08", 3),
        ("end_date=2026-12-08", 3),
        ("start_date=&end_date=", 4),
        ("start_date=2027-01-01&end_date=2027-01-02", 0),
    ] {
        app.get(format!("/dashboard?{query}"))
            .acting_as(&actor)
            .await
            .assert_ok()
            .assert_inertia()
            .equals("tickets.total", expected)
            .has_count("tickets.recent", expected)
            .has_count("tickets.attention", expected)
            .equals("assets.total", expected);
    }
    Ok(())
}

#[laravel::test]
async fn dashboard_rejects_invalid_periods_instead_of_ignoring_them(app: Application) -> laravel::Result<()> {
    let actor = User::factory().create().await?;
    for (query, field) in [
        ("start_date=not-a-date", "start_date"),
        ("start_date=2026-02-30", "start_date"),
        ("end_date=2026-13-01", "end_date"),
        ("start_date=2026-12-09&end_date=2026-12-08", "end_date"),
        ("end_date=9999-12-31", "end_date"),
    ] {
        app.get(format!("/dashboard?{query}"))
            .acting_as(&actor)
            .from("/dashboard")
            .await
            .assert_redirect_to("/dashboard")
            .assert_invalid(&[field]);
    }
    Ok(())
}
