use app::models::{Role, Ticket, TicketCategory, TicketPriority, TicketStatus, User};
use laravel::model::{create, update};
use laravel::testing::prelude::*;

async fn ticket_for(user: &User, category: &TicketCategory, subject: &str) -> laravel::Result<Ticket> {
    create!(Ticket {
        ticket_number: format!("HD-{}", laravel::str::ulid()),
        requester_id: user.id,
        category_id: category.id,
        subject,
        description: "Koneksi perangkat bermasalah.",
        priority: TicketPriority::High,
    })
    .await
}

#[laravel::test]
async fn guests_cannot_access_or_create_tickets(app: Application) {
    app.get("/tickets").await.assert_redirect_to("/login");
    app.get("/tickets/create").await.assert_redirect_to("/login");
    app.get("/tickets/123").await.assert_redirect_to("/login");
    app.post("/tickets").json(json!({})).await.assert_unauthorized();
}

#[laravel::test]
async fn ticket_creation_uses_session_identity_and_records_history_and_audit(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;
    let category = TicketCategory::factory().create().await?;
    for _ in 0..2 {
        app.post("/tickets")
            .acting_as(&user)
            .json(json!({
                "subject": "Laptop tidak tersambung", "description": "Wi-Fi tidak dapat digunakan.",
                "category_id": category.id, "priority": "urgent", "requester_id": other.id,
                "assignee_id": other.id, "status": "closed", "ticket_number": "FORGED"
            }))
            .await
            .assert_redirect();
    }
    let tickets = Ticket::query()
        .filter(Ticket::requester_id.eq(user.id))
        .order_by(Ticket::id)
        .get()
        .await?;
    assert_eq!(tickets.len(), 2);
    assert_ne!(tickets[0].ticket_number, tickets[1].ticket_number);
    for ticket in &tickets {
        assert!(ticket.ticket_number.starts_with("HD-"));
        assert_eq!(ticket.ticket_number.len(), 29);
        assert_eq!(ticket.priority, TicketPriority::Urgent);
        assert_eq!(ticket.status, TicketStatus::Open);
        assert!(ticket.assignee_id.is_none());
        app.assert_database_has(
            "ticket_status_histories",
            json!({ "ticket_id": ticket.id, "changed_by": user.id, "old_status": null, "new_status": "open" }),
        )
        .await;
        app.assert_database_has("activity_logs", json!({ "user_id": user.id, "subject_type": "ticket", "subject_id": ticket.id, "action": "ticket.created" })).await;
        app.get(format!("/tickets/{}", ticket.id))
            .acting_as(&user)
            .await
            .assert_ok()
            .assert_inertia()
            .component("tickets/Show")
            .equals("ticket.subject", "Laptop tidak tersambung")
            .has_count("histories", 1);
    }
    Ok(())
}

#[laravel::test]
async fn ticket_form_only_offers_active_categories_and_rejects_invalid_input(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    app.get("/tickets/create")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("categories", 0);
    let active = TicketCategory::factory().create().await?;
    let inactive = TicketCategory::factory().inactive().create().await?;
    app.get("/tickets/create")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("tickets/Create")
        .has_count("categories", 1)
        .equals("categories.0.id", active.id);
    app.post("/tickets")
        .acting_as(&user)
        .json(json!({
            "subject": "", "description": "", "category_id": inactive.id, "priority": "unknown"
        }))
        .await
        .assert_invalid(&["subject", "description", "category_id", "priority"]);
    app.post("/tickets")
        .acting_as(&user)
        .json(json!({
            "subject": "x".repeat(201), "description": "x".repeat(10001), "category_id": active.id, "priority": "medium"
        }))
        .await
        .assert_invalid(&["subject", "description"]);
    app.post("/tickets")
        .acting_as(&user)
        .json(json!({
            "subject": "Valid", "description": "Valid", "category_id": 0, "priority": "medium"
        }))
        .await
        .assert_invalid(&["category_id"]);
    app.assert_database_count("tickets", 0).await;
    app.assert_database_count("ticket_status_histories", 0).await;
    app.assert_database_count("activity_logs", 0).await;
    Ok(())
}

#[laravel::test]
async fn users_cannot_read_other_users_tickets_even_with_an_admin_role(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let other = User::factory().create().await?;
    let role = Role::query()
        .filter(Role::slug.eq("administrator"))
        .first()
        .await?
        .unwrap();
    other.roles().attach(&role).await?;
    let category = TicketCategory::factory().create().await?;
    let ticket = ticket_for(&owner, &category, "Masalah pribadi").await?;
    app.get(format!("/tickets/{}", ticket.id))
        .acting_as(&other)
        .await
        .assert_not_found();
    app.get(format!("/tickets?requester_id={}", owner.id))
        .acting_as(&other)
        .await
        .assert_ok()
        .assert_inertia()
        .component("tickets/Index")
        .has_count("tickets.data", 0);
    Ok(())
}

#[laravel::test]
async fn ticket_search_filters_pagination_and_sort_stay_scoped_to_owner(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;
    let category = TicketCategory::factory().create().await?;
    let mut first_id = None;
    for index in 0..16 {
        let ticket = ticket_for(&user, &category, &format!("Jaringan {index:02}")).await?;
        first_id.get_or_insert(ticket.id);
    }
    ticket_for(&other, &category, "Jaringan milik orang lain").await?;
    let response = app
        .get(format!(
            "/tickets?search=Jaringan&status=open&priority=high&category_id={}&sort=oldest&page=2",
            category.id
        ))
        .acting_as(&user)
        .await;
    response
        .assert_ok()
        .assert_inertia()
        .equals("tickets.total", 16)
        .has_count("tickets.data", 1)
        .equals("filters.sort", "oldest")
        .satisfies("tickets.links", |links: Vec<serde_json::Value>| {
            links.iter().any(|link| {
                link["url"]
                    .as_str()
                    .is_some_and(|url| url.contains("search=Jaringan") && url.contains("priority=high"))
            })
        });
    app.get("/tickets?sort=oldest")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("tickets.data.0.id", first_id.unwrap());
    app.get("/tickets?priority=low")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("tickets.data", 0);
    app.get("/tickets?search=NoMatch")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("tickets.data", 0);
    Ok(())
}

#[laravel::test]
async fn deactivated_category_does_not_hide_existing_tickets(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let mut category = TicketCategory::factory().create().await?;
    let ticket = ticket_for(&user, &category, "Perangkat bermasalah").await?;
    update!(category { is_active: false }).await?;
    app.get(format!("/tickets/{}", ticket.id))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("category.is_active", false);
    app.get("/tickets")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("tickets.total", 1);
    app.post("/tickets")
        .acting_as(&user)
        .json(
            json!({ "subject": "Baru", "description": "Masalah baru", "category_id": category.id, "priority": "low" }),
        )
        .await
        .assert_invalid(&["category_id"]);
    let inactive = User::factory().inactive().create().await?;
    app.post("/tickets")
        .acting_as(&inactive)
        .form([("subject", "Blocked")])
        .await
        .assert_redirect_to("/login");
    app.assert_database_count("tickets", 1).await;
    Ok(())
}
