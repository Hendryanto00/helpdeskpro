use app::models::{Role, Ticket, TicketCategory, TicketPriority, TicketStatus, User};
use laravel::model::{create, update};
use laravel::testing::prelude::*;

async fn user_with_role(slug: &str) -> laravel::Result<User> {
    let user = User::factory().create().await?;
    let role = Role::query().filter(Role::slug.eq(slug)).first().await?.unwrap();
    user.roles().attach(&role).await?;
    Ok(user)
}

async fn ticket_for(requester: &User, support: &User, status: TicketStatus) -> laravel::Result<Ticket> {
    let category = TicketCategory::factory().create().await?;
    create!(Ticket {
        ticket_number: format!("HD-{}", laravel::str::ulid()),
        requester_id: requester.id,
        assignee_id: Some(support.id),
        category_id: category.id,
        subject: "Gangguan jaringan",
        description: "Tidak bisa terhubung ke internet.",
        priority: TicketPriority::High,
        status,
    })
    .await
}

#[laravel::test]
async fn assignee_handles_ticket_through_pending_and_resolution(app: Application) -> laravel::Result<()> {
    app.freeze_second();
    let support = user_with_role("it_support").await?;
    let requester = User::factory().create().await?;
    let ticket = ticket_for(&requester, &support, TicketStatus::Assigned).await?;
    let endpoint = format!("/tickets/{}/statuses", ticket.id);
    for (old, new, note) in [
        ("assigned", "in_progress", "Mulai pemeriksaan."),
        ("in_progress", "pending", "Mohon konfirmasi lokasi perangkat."),
        ("pending", "in_progress", "Informasi sudah diterima."),
        ("in_progress", "resolved", "Konfigurasi jaringan diperbaiki."),
    ] {
        app.post(&endpoint)
            .acting_as(&support)
            .form([("expected_status", old), ("status", new), ("note", note)])
            .await
            .assert_redirect_to(format!("/tickets/{}", ticket.id));
        app.assert_database_has(
            "ticket_status_histories",
            json!({
                "ticket_id": ticket.id, "changed_by": support.id,
                "old_status": old, "new_status": new, "note": note
            }),
        )
        .await;
        app.assert_database_has(
            "activity_logs",
            json!({
                "user_id": support.id, "subject_id": ticket.id, "action": "ticket.status_changed"
            }),
        )
        .await;
    }
    let resolved = Ticket::find_or_fail(ticket.id).await?;
    assert_eq!(resolved.status, TicketStatus::Resolved);
    assert_eq!(resolved.resolved_at, Some(laravel::now().timestamp()));
    assert!(resolved.closed_at.is_none());
    assert_eq!(resolved.assignee_id, Some(support.id));
    app.assert_database_count("ticket_status_histories", 4).await;
    app.assert_database_count("activity_logs", 4).await;
    app.get(format!("/tickets/{}", ticket.id))
        .acting_as(&requester)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("transitions", 0)
        .equals("histories.3.note", "Konfigurasi jaringan diperbaiki.");
    app.get("/tickets/assigned")
        .acting_as(&support)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("tickets.data", 1)
        .equals("tickets.data.0.status", "resolved");
    Ok(())
}

#[laravel::test]
async fn only_assignee_or_supervisor_can_start_work(app: Application) -> laravel::Result<()> {
    let support = user_with_role("it_support").await?;
    let other = user_with_role("it_support").await?;
    let supervisor = user_with_role("supervisor").await?;
    let admin = user_with_role("administrator").await?;
    let requester = User::factory().create().await?;
    let ticket = ticket_for(&requester, &support, TicketStatus::Assigned).await?;
    let endpoint = format!("/tickets/{}/statuses", ticket.id);
    app.post(&endpoint).await.assert_redirect_to("/login");
    for actor in [&other, &admin] {
        app.post(&endpoint)
            .acting_as(actor)
            .json(json!({"expected_status": "assigned", "status": "in_progress"}))
            .await
            .assert_not_found();
    }
    app.post(&endpoint)
        .acting_as(&requester)
        .json(json!({"expected_status": "assigned", "status": "in_progress"}))
        .await
        .assert_forbidden();
    app.assert_database_count("ticket_status_histories", 0).await;
    app.get(format!("/tickets/{}", ticket.id))
        .acting_as(&supervisor)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("transitions.0", "in_progress");
    app.post(&endpoint)
        .acting_as(&supervisor)
        .json(json!({"expected_status": "assigned", "status": "in_progress"}))
        .await
        .assert_redirect();
    app.post(&endpoint)
        .acting_as(&supervisor)
        .json(json!({"expected_status": "in_progress", "status": "resolved", "note": "Solusi"}))
        .await
        .assert_invalid(&["status"]);
    app.assert_database_count("ticket_status_histories", 1).await;
    assert_eq!(Ticket::find_or_fail(ticket.id).await?.status, TicketStatus::InProgress);
    Ok(())
}

#[laravel::test]
async fn invalid_and_stale_transitions_do_not_write_partial_data(app: Application) -> laravel::Result<()> {
    let support = user_with_role("it_support").await?;
    let requester = User::factory().create().await?;
    for (old, target) in [
        ("open", "resolved"),
        ("assigned", "resolved"),
        ("in_progress", "closed"),
        ("pending", "resolved"),
        ("resolved", "in_progress"),
        ("closed", "in_progress"),
    ] {
        let status = serde_json::from_value(json!(old))?;
        let ticket = ticket_for(&requester, &support, status).await?;
        app.post(format!("/tickets/{}/statuses", ticket.id))
            .acting_as(&support)
            .json(json!({"expected_status": old, "status": target, "note": "Catatan"}))
            .await
            .assert_invalid(&["status"]);
        assert_eq!(Ticket::find_or_fail(ticket.id).await?.status, status);
    }
    let ticket = ticket_for(&requester, &support, TicketStatus::InProgress).await?;
    let endpoint = format!("/tickets/{}/statuses", ticket.id);
    app.post(&endpoint)
        .acting_as(&support)
        .json(json!({"expected_status": "assigned", "status": "in_progress"}))
        .await
        .assert_invalid(&["status"]);
    for target in ["pending", "resolved"] {
        for note in [None, Some("   ".to_owned()), Some("x".repeat(10001))] {
            app.post(&endpoint)
                .acting_as(&support)
                .json(json!({"expected_status": "in_progress", "status": target, "note": note}))
                .await
                .assert_invalid(&["note"]);
        }
    }
    app.post(&endpoint)
        .acting_as(&support)
        .json(json!({"expected_status": "in_progress", "status": "unknown"}))
        .await
        .assert_invalid(&["status"]);
    app.assert_database_count("ticket_status_histories", 0).await;
    app.assert_database_count("activity_logs", 0).await;
    let unchanged = Ticket::find_or_fail(ticket.id).await?;
    assert_eq!(unchanged.status, TicketStatus::InProgress);
    assert!(unchanged.resolved_at.is_none());
    Ok(())
}

#[laravel::test]
async fn inactive_assignee_cannot_change_ticket_status(app: Application) -> laravel::Result<()> {
    let mut support = user_with_role("it_support").await?;
    let requester = User::factory().create().await?;
    let ticket = ticket_for(&requester, &support, TicketStatus::Assigned).await?;
    update!(support { is_active: false }).await?;
    app.post(format!("/tickets/{}/statuses", ticket.id))
        .acting_as(&support)
        .json(json!({"expected_status": "assigned", "status": "in_progress"}))
        .await
        .assert_redirect_to("/login");
    app.assert_database_count("ticket_status_histories", 0).await;
    assert_eq!(Ticket::find_or_fail(ticket.id).await?.status, TicketStatus::Assigned);
    Ok(())
}
