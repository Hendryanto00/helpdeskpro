use app::models::{ActivityLog, Role, User};
use laravel::model::create;
use laravel::testing::prelude::*;

async fn user_with_role(slug: &str) -> laravel::Result<User> {
    let user = User::factory().create().await?;
    let role = Role::query().filter(Role::slug.eq(slug)).first().await?.unwrap();
    user.roles().attach(&role).await?;
    Ok(user)
}

#[laravel::test]
async fn activity_log_access_is_limited_to_active_administrators(app: Application) -> laravel::Result<()> {
    app.get("/activity-logs").await.assert_redirect_to("/login");
    for slug in ["requester", "it_support", "supervisor", "asset_manager"] {
        let actor = user_with_role(slug).await?;
        app.get("/activity-logs").acting_as(&actor).await.assert_forbidden();
        app.get("/dashboard")
            .acting_as(&actor)
            .await
            .assert_ok()
            .assert_inertia()
            .equals("can_view_activity_logs", false);
    }
    let actor = user_with_role("administrator").await?;
    app.get("/activity-logs")
        .acting_as(&actor)
        .await
        .assert_ok()
        .assert_inertia()
        .component("activity_logs/Index")
        .equals("can_view_activity_logs", true)
        .equals("logs.total", 0);
    let inactive = User::factory().inactive().create().await?;
    app.get("/activity-logs")
        .acting_as(&inactive)
        .await
        .assert_redirect_to("/login");
    Ok(())
}

#[laravel::test]
async fn activity_log_filters_expose_actor_and_changes_without_user_secrets(app: Application) -> laravel::Result<()> {
    let admin = user_with_role("administrator").await?;
    let other = User::factory().create().await?;
    for (user_id, action, subject_type, subject_id) in [
        (admin.id, "ticket.status_changed", "ticket", 42_u64),
        (other.id, "ticket.status_changed", "ticket", 42),
        (admin.id, "asset.updated", "asset", 42),
        (admin.id, "ticket.created", "ticket", 43),
    ] {
        create!(ActivityLog {
            user_id: Some(user_id),
            action,
            subject_type,
            subject_id,
            properties: json!({"before": {"status": "open"}, "after": {"status": "assigned"}}),
            created_at: laravel::now(),
        })
        .await?;
    }
    app.get(format!(
        "/activity-logs?action=status_changed&subject_type=ticket&subject_id=42&user_id={}",
        admin.id
    ))
    .acting_as(&admin)
    .await
    .assert_ok()
    .assert_inertia()
    .equals("logs.total", 1)
    .equals("logs.data.0.actor_name", &admin.name)
    .equals("logs.data.0.user_id", admin.id)
    .equals("logs.data.0.subject_id", 42)
    .equals("logs.data.0.properties.before.status", "open")
    .equals("logs.data.0.properties.after.status", "assigned")
    .missing("logs.data.0.actor")
    .missing("logs.data.0.password")
    .missing("logs.data.0.email");
    app.get("/activity-logs?action=missing")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("logs.total", 0)
        .has_count("logs.data", 0);
    Ok(())
}

#[laravel::test]
async fn activity_logs_have_stable_pagination_handle_system_actors_and_are_read_only(
    app: Application,
) -> laravel::Result<()> {
    let admin = user_with_role("administrator").await?;
    app.freeze_time();
    let mut ids = Vec::new();
    for _ in 0..23 {
        let log = create!(ActivityLog {
            action: "ticket.created",
            subject_type: "ticket",
            subject_id: 1_u64,
            properties: json!({"ticket_number": "HD-test"}),
            created_at: laravel::now(),
        })
        .await?;
        ids.push(log.id);
    }
    ids.reverse();
    app.get("/activity-logs?action=ticket.created")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("logs.total", 23)
        .has_count("logs.data", 20)
        .equals("logs.data.0.id", ids[0])
        .equals("logs.data.0.actor_name", json!(null));
    app.get("/activity-logs?action=ticket.created&page=2")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("logs.data", 3)
        .equals("logs.data.0.id", ids[20])
        .equals("filters.action", "ticket.created");
    app.delete(format!("/activity-logs/{}", ids[0]))
        .acting_as(&admin)
        .await
        .assert_not_found();
    app.post("/activity-logs").acting_as(&admin).await.assert_status(405);
    app.assert_database_count("activity_logs", 23).await;
    Ok(())
}
