use app::models::{Notification, Role, Ticket, TicketCategory, TicketPriority, TicketStatus, User};
use laravel::model::{create, update};
use laravel::testing::prelude::*;

async fn user_with_role(slug: &str) -> laravel::Result<User> {
    let user = User::factory().create().await?;
    let role = Role::query().filter(Role::slug.eq(slug)).first().await?.unwrap();
    user.roles().attach(&role).await?;
    Ok(user)
}

async fn ticket_for(requester: &User, assignee: Option<u64>) -> laravel::Result<Ticket> {
    let category = TicketCategory::factory().create().await?;
    create!(Ticket {
        ticket_number: format!("HD-{}", laravel::str::ulid()),
        requester_id: requester.id,
        assignee_id: assignee,
        category_id: category.id,
        subject: "Gangguan jaringan",
        description: "Isi privat tidak disalin ke notifikasi.",
        priority: TicketPriority::High,
        status: if assignee.is_some() {
            TicketStatus::Assigned
        } else {
            TicketStatus::Open
        },
    })
    .await
}

async fn notification(user: &User, ticket: &Ticket, internal: bool) -> laravel::Result<Notification> {
    create!(Notification {
        user_id: user.id,
        ticket_id: ticket.id,
        kind: if internal {
            "ticket.internal_note"
        } else {
            "ticket.public_reply"
        },
        title: format!("Tiket {}", ticket.ticket_number),
        body: "Perkembangan tiket.",
        is_internal: internal,
        created_at: laravel::now(),
    })
    .await
}

#[laravel::test]
async fn ticket_creation_notifies_active_queue_staff_once_and_excludes_actor(app: Application) -> laravel::Result<()> {
    let actor = user_with_role("supervisor").await?;
    let support = user_with_role("it_support").await?;
    let supervisor = user_with_role("supervisor").await?;
    let second_role = Role::query()
        .filter(Role::slug.eq("it_support"))
        .first()
        .await?
        .unwrap();
    supervisor.roles().attach(&second_role).await?;
    let mut inactive = user_with_role("it_support").await?;
    update!(inactive { is_active: false }).await?;
    let unrelated = User::factory().create().await?;
    let category = TicketCategory::factory().create().await?;
    app.post("/tickets")
        .acting_as(&actor)
        .json(json!({
            "subject": "Tiket baru", "description": "Rahasia pelapor", "category_id": category.id, "priority": "high"
        }))
        .await
        .assert_redirect();
    app.assert_database_count("notifications", 2).await;
    for user in [&support, &supervisor] {
        app.assert_database_has(
            "notifications",
            json!({"user_id": user.id, "kind": "ticket.created", "read_at": null}),
        )
        .await;
    }
    for user in [&actor, &inactive, &unrelated] {
        app.assert_database_missing("notifications", json!({"user_id": user.id}))
            .await;
    }
    app.get("/notifications")
        .acting_as(&support)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("unread_notifications", 1)
        .equals("notifications.total", 1)
        .missing("notifications.data.0.user_id")
        .missing("notifications.data.0.description");
    Ok(())
}

#[laravel::test]
async fn assignment_and_status_changes_notify_requester_assignee_and_supervisor(
    app: Application,
) -> laravel::Result<()> {
    let requester = User::factory().create().await?;
    let support = user_with_role("it_support").await?;
    let supervisor = user_with_role("supervisor").await?;
    let ticket = ticket_for(&requester, None).await?;
    app.post(format!("/tickets/{}/assignments", ticket.id))
        .acting_as(&supervisor)
        .json(json!({"assignee_id": support.id}))
        .await
        .assert_redirect();
    for user in [&requester, &support] {
        app.assert_database_has(
            "notifications",
            json!({"user_id": user.id, "kind": "ticket.assigned", "ticket_id": ticket.id}),
        )
        .await;
    }
    app.post(format!("/tickets/{}/statuses", ticket.id))
        .acting_as(&support)
        .json(json!({"expected_status": "assigned", "status": "in_progress"}))
        .await
        .assert_redirect();
    for user in [&requester, &supervisor] {
        app.assert_database_has(
            "notifications",
            json!({"user_id": user.id, "kind": "ticket.status_changed", "ticket_id": ticket.id}),
        )
        .await;
    }
    app.assert_database_missing(
        "notifications",
        json!({"user_id": support.id, "kind": "ticket.status_changed"}),
    )
    .await;
    app.assert_database_count("notifications", 4).await;
    Ok(())
}

#[laravel::test]
async fn internal_comment_notifications_exclude_multi_role_requester_and_never_copy_message(
    app: Application,
) -> laravel::Result<()> {
    let requester = user_with_role("supervisor").await?;
    let support = user_with_role("it_support").await?;
    let supervisor = user_with_role("supervisor").await?;
    let ticket = ticket_for(&requester, Some(support.id)).await?;
    app.post(format!("/tickets/{}/comments", ticket.id))
        .acting_as(&support)
        .json(json!({"body": "RAHASIA INTERNAL", "visibility": "internal"}))
        .await
        .assert_redirect();
    app.assert_database_count("notifications", 1).await;
    app.assert_database_has(
        "notifications",
        json!({"user_id": supervisor.id, "kind": "ticket.internal_note", "is_internal": true}),
    )
    .await;
    app.assert_database_missing("notifications", json!({"user_id": requester.id}))
        .await;
    let stored = Notification::query().first().await?.unwrap();
    assert!(!stored.body.contains("RAHASIA"));
    app.post(format!("/tickets/{}/comments", ticket.id))
        .acting_as(&requester)
        .json(json!({"body": "Balasan publik", "visibility": "public"}))
        .await
        .assert_redirect();
    for user in [&support, &supervisor] {
        app.assert_database_has(
            "notifications",
            json!({"user_id": user.id, "kind": "ticket.public_reply", "is_internal": false}),
        )
        .await;
    }
    Ok(())
}

#[laravel::test]
async fn notifications_recheck_ticket_and_internal_access_before_count_pagination_or_mark_read(
    app: Application,
) -> laravel::Result<()> {
    let requester = user_with_role("supervisor").await?;
    let support = user_with_role("it_support").await?;
    let other = user_with_role("it_support").await?;
    let mut ticket = ticket_for(&requester, Some(support.id)).await?;
    let hidden_internal = notification(&requester, &ticket, true).await?;
    for _ in 0..22 {
        notification(&requester, &ticket, true).await?;
    }
    let public = notification(&requester, &ticket, false).await?;
    app.get("/notifications?unread=true")
        .acting_as(&requester)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("notifications.total", 1)
        .has_count("notifications.data", 1)
        .equals("notifications.data.0.id", public.id)
        .equals("unread_notifications", 1);
    app.put(format!("/notifications/{}", hidden_internal.id))
        .acting_as(&requester)
        .await
        .assert_not_found();
    let stale = notification(&support, &ticket, true).await?;
    update!(ticket {
        assignee_id: Some(other.id)
    })
    .await?;
    app.get("/notifications")
        .acting_as(&support)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("notifications.total", 0)
        .equals("unread_notifications", 0);
    app.put(format!("/notifications/{}", stale.id))
        .acting_as(&support)
        .await
        .assert_not_found();
    update!(ticket {
        assignee_id: Some(support.id)
    })
    .await?;
    support.roles().sync(&[] as &[u64]).await?;
    app.get("/notifications")
        .acting_as(&support)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("notifications.total", 0);
    Ok(())
}

#[laravel::test]
async fn notification_read_is_owner_only_idempotent_and_updates_unread_count(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let other = User::factory().create().await?;
    let ticket = ticket_for(&owner, None).await?;
    let stored = notification(&owner, &ticket, false).await?;
    app.get("/notifications").await.assert_redirect_to("/login");
    app.put(format!("/notifications/{}", stored.id))
        .await
        .assert_redirect_to("/login");
    app.put(format!("/notifications/{}", stored.id))
        .acting_as(&other)
        .await
        .assert_not_found();
    app.put(format!("/notifications/{}", stored.id))
        .acting_as(&owner)
        .await
        .assert_redirect_to("/notifications");
    let first = Notification::find_or_fail(stored.id).await?.read_at;
    assert!(first.is_some());
    app.travel(1.hours());
    app.put(format!("/notifications/{}", stored.id))
        .acting_as(&owner)
        .await
        .assert_redirect_to("/notifications");
    assert_eq!(Notification::find_or_fail(stored.id).await?.read_at, first);
    app.get("/notifications?unread=true")
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("notifications.total", 0)
        .equals("unread_notifications", 0);
    app.get("/notifications")
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("notifications.total", 1);
    Ok(())
}

#[laravel::test]
async fn notification_pagination_is_stable_and_preserves_unread_filter(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let ticket = ticket_for(&user, None).await?;
    app.freeze_time();
    let mut ids = Vec::new();
    for _ in 0..23 {
        ids.push(notification(&user, &ticket, false).await?.id);
    }
    ids.reverse();
    app.get("/notifications?unread=true")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("notifications.total", 23)
        .has_count("notifications.data", 20)
        .equals("notifications.data.0.id", ids[0])
        .equals("notifications.data.19.id", ids[19]);
    app.get("/notifications?unread=true&page=2")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("unread", true)
        .has_count("notifications.data", 3)
        .equals("notifications.data.0.id", ids[20]);
    Ok(())
}

#[laravel::test]
async fn failed_ticket_changes_do_not_create_notifications(app: Application) -> laravel::Result<()> {
    let requester = User::factory().create().await?;
    let support = user_with_role("it_support").await?;
    let ticket = ticket_for(&requester, Some(support.id)).await?;
    app.post(format!("/tickets/{}/statuses", ticket.id))
        .acting_as(&support)
        .json(json!({"expected_status": "assigned", "status": "resolved", "note": "Tidak valid"}))
        .await
        .assert_invalid(&["status"]);
    app.post(format!("/tickets/{}/comments", ticket.id))
        .acting_as(&support)
        .json(json!({"body": "", "visibility": "public"}))
        .await
        .assert_invalid(&["body"]);
    app.assert_database_count("notifications", 0).await;
    Ok(())
}
