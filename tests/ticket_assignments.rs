use app::models::{
    Role, Ticket, TicketAssignmentHistory, TicketCategory, TicketPriority, TicketStatus, TicketStatusHistory, User,
};
use laravel::model::create;
use laravel::testing::prelude::*;

async fn user_with_role(slug: &str) -> laravel::Result<User> {
    let user = User::factory().create().await?;
    let role = Role::query().filter(Role::slug.eq(slug)).first().await?.unwrap();
    user.roles().attach(&role).await?;
    Ok(user)
}

async fn open_ticket(requester: &User, category: &TicketCategory) -> laravel::Result<Ticket> {
    create!(Ticket {
        ticket_number: format!("HD-{}", laravel::str::ulid()),
        requester_id: requester.id,
        category_id: category.id,
        subject: "Laptop tidak tersambung",
        description: "Wi-Fi tidak dapat digunakan.",
        priority: TicketPriority::High,
    })
    .await
}

#[laravel::test]
async fn queue_and_assigned_lists_are_scoped_to_internal_roles(app: Application) -> laravel::Result<()> {
    let support = user_with_role("it_support").await?;
    let other_support = user_with_role("it_support").await?;
    let supervisor = user_with_role("supervisor").await?;
    let requester = User::factory().create().await?;
    let category = TicketCategory::factory().create().await?;
    open_ticket(&requester, &category).await?;
    create!(Ticket {
        ticket_number: format!("HD-{}", laravel::str::ulid()),
        requester_id: requester.id,
        assignee_id: Some(support.id),
        category_id: category.id,
        subject: "Tiket petugas satu",
        description: "Masalah perangkat.",
        priority: TicketPriority::Medium,
        status: TicketStatus::Assigned,
    })
    .await?;
    let other_assigned_ticket = create!(Ticket {
        ticket_number: format!("HD-{}", laravel::str::ulid()),
        requester_id: requester.id,
        assignee_id: Some(other_support.id),
        category_id: category.id,
        subject: "Tiket petugas dua",
        description: "Masalah perangkat.",
        priority: TicketPriority::Low,
        status: TicketStatus::Assigned,
    })
    .await?;

    for actor in [&support, &supervisor] {
        app.get("/tickets/queue")
            .acting_as(actor)
            .await
            .assert_ok()
            .assert_inertia()
            .component("tickets/Queue")
            .has_count("tickets.data", 1);
    }
    app.get("/tickets/queue")
        .acting_as(&supervisor)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("assignees", 2);
    app.get("/tickets/assigned")
        .acting_as(&support)
        .await
        .assert_ok()
        .assert_inertia()
        .component("tickets/Assigned")
        .has_count("tickets.data", 1)
        .equals("tickets.data.0.assignee_id", support.id);
    app.get("/tickets/assigned")
        .acting_as(&supervisor)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("tickets.data", 2);
    app.get(format!("/tickets/{}", other_assigned_ticket.id))
        .acting_as(&support)
        .await
        .assert_not_found();
    app.get("/tickets/queue").acting_as(&requester).await.assert_forbidden();
    app.get("/tickets/assigned")
        .acting_as(&requester)
        .await
        .assert_forbidden();
    app.get("/tickets/queue").await.assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn supervisors_assign_active_it_support_and_record_assignment_history(app: Application) -> laravel::Result<()> {
    let supervisor = user_with_role("supervisor").await?;
    let support = user_with_role("it_support").await?;
    let requester = User::factory().create().await?;
    let category = TicketCategory::factory().create().await?;
    let ticket = open_ticket(&requester, &category).await?;

    app.post(format!("/tickets/{}/assignments", ticket.id))
        .acting_as(&supervisor)
        .json(json!({ "assignee_id": support.id }))
        .await
        .assert_redirect_to(format!("/tickets/{}", ticket.id));

    let assigned = Ticket::find_or_fail(ticket.id).await?;
    assert_eq!(assigned.status, TicketStatus::Assigned);
    assert_eq!(assigned.assignee_id, Some(support.id));
    app.assert_database_has(
        "ticket_status_histories",
        json!({
            "ticket_id": ticket.id,
            "changed_by": supervisor.id,
            "old_status": "open",
            "new_status": "assigned"
        }),
    )
    .await;
    app.assert_database_has(
        "ticket_assignment_histories",
        json!({
            "ticket_id": ticket.id,
            "assignee_id": support.id,
            "assigned_by_id": supervisor.id
        }),
    )
    .await;
    app.assert_database_has(
        "activity_logs",
        json!({
            "user_id": supervisor.id,
            "action": "ticket.assigned",
            "subject_type": "ticket",
            "subject_id": ticket.id
        }),
    )
    .await;
    let assignment_history = TicketAssignmentHistory::query()
        .filter(TicketAssignmentHistory::ticket_id.eq(ticket.id))
        .first()
        .await?
        .unwrap();
    let status_history = TicketStatusHistory::query()
        .filter(TicketStatusHistory::ticket_id.eq(ticket.id))
        .filter(TicketStatusHistory::new_status.eq(TicketStatus::Assigned))
        .first()
        .await?
        .unwrap();
    assert_eq!(assignment_history.created_at, status_history.created_at);
    app.get(format!("/tickets/{}", ticket.id))
        .acting_as(&support)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("requester_name", &requester.name)
        .equals("assignment_histories.0.assignee.name", &support.name)
        .equals("assignment_histories.0.assigned_by.name", &supervisor.name)
        .has_count("assignment_histories", 1);

    let unqualified = User::factory().create().await?;
    let another_ticket = open_ticket(&requester, &category).await?;
    app.post(format!("/tickets/{}/assignments", another_ticket.id))
        .acting_as(&supervisor)
        .json(json!({ "assignee_id": unqualified.id }))
        .await
        .assert_invalid(&["assignee_id"]);
    assert_eq!(
        Ticket::find_or_fail(another_ticket.id).await?.status,
        TicketStatus::Open
    );
    app.assert_database_count("ticket_assignment_histories", 1).await;

    Ok(())
}

#[laravel::test]
async fn it_support_can_claim_open_tickets_but_other_roles_cannot(app: Application) -> laravel::Result<()> {
    let support = user_with_role("it_support").await?;
    let supervisor = user_with_role("supervisor").await?;
    let requester = User::factory().create().await?;
    let category = TicketCategory::factory().create().await?;
    let ticket = open_ticket(&requester, &category).await?;

    app.post(format!("/tickets/{}/assignments", ticket.id))
        .acting_as(&support)
        .json(json!({ "assignee_id": support.id }))
        .await
        .assert_forbidden();
    app.post(format!("/tickets/{}/claim", ticket.id))
        .acting_as(&requester)
        .await
        .assert_forbidden();
    app.post(format!("/tickets/{}/claim", ticket.id))
        .acting_as(&supervisor)
        .await
        .assert_forbidden();
    app.post(format!("/tickets/{}/claim", ticket.id))
        .acting_as(&support)
        .await
        .assert_redirect_to(format!("/tickets/{}", ticket.id));

    let claimed = Ticket::find_or_fail(ticket.id).await?;
    assert_eq!(claimed.status, TicketStatus::Assigned);
    assert_eq!(claimed.assignee_id, Some(support.id));
    app.assert_database_has(
        "ticket_assignment_histories",
        json!({
            "ticket_id": ticket.id,
            "assignee_id": support.id,
            "assigned_by_id": support.id
        }),
    )
    .await;
    app.assert_database_has(
        "activity_logs",
        json!({
            "user_id": support.id,
            "action": "ticket.assigned",
            "subject_id": ticket.id
        }),
    )
    .await;

    Ok(())
}
