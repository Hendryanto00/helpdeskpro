use app::models::{CommentVisibility, Role, Ticket, TicketCategory, TicketComment, TicketPriority, TicketStatus, User};
use laravel::model::{create, update};
use laravel::testing::prelude::*;

async fn user_with_role(slug: &str) -> laravel::Result<User> {
    let user = User::factory().create().await?;
    let role = Role::query().filter(Role::slug.eq(slug)).first().await?.unwrap();
    user.roles().attach(&role).await?;
    Ok(user)
}

async fn ticket_for(requester: &User, support: &User) -> laravel::Result<Ticket> {
    let category = TicketCategory::factory().create().await?;
    create!(Ticket {
        ticket_number: format!("HD-{}", laravel::str::ulid()),
        requester_id: requester.id,
        assignee_id: Some(support.id),
        category_id: category.id,
        subject: "Gangguan jaringan",
        description: "Tidak dapat terhubung.",
        priority: TicketPriority::Medium,
        status: TicketStatus::Assigned,
    })
    .await
}

#[laravel::test]
async fn authorized_users_reply_with_session_identity_and_audit(app: Application) -> laravel::Result<()> {
    let support = user_with_role("it_support").await?;
    let supervisor = user_with_role("supervisor").await?;
    let requester = User::factory().create().await?;
    let ticket = ticket_for(&requester, &support).await?;
    for actor in [&requester, &support, &supervisor] {
        app.post(format!("/tickets/{}/comments", ticket.id))
            .acting_as(actor)
            .json(
                json!({"body": "Balasan <script>alert(1)</script>", "visibility": "public",
                "user_id": supervisor.id, "ticket_id": 999999, "status": "closed"}),
            )
            .await
            .assert_redirect_to(format!("/tickets/{}", ticket.id));
        app.assert_database_has("ticket_comments", json!({
            "ticket_id": ticket.id, "user_id": actor.id, "body": "Balasan <script>alert(1)</script>", "visibility": "public"
        })).await;
        app.assert_database_has("activity_logs", json!({
            "user_id": actor.id, "action": "ticket.comment_created", "subject_type": "ticket", "subject_id": ticket.id
        })).await;
    }
    app.get(format!("/tickets/{}", ticket.id))
        .acting_as(&requester)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("comments.data", 3)
        .equals("comments.data.0.author_name", &supervisor.name)
        .equals("comments.data.0.body", "Balasan <script>alert(1)</script>")
        .equals("can_use_internal_notes", false);
    assert_eq!(Ticket::find_or_fail(ticket.id).await?.status, TicketStatus::Assigned);
    app.assert_database_count("activity_logs", 3).await;
    Ok(())
}

#[laravel::test]
async fn internal_notes_are_filtered_before_pagination_for_requester(app: Application) -> laravel::Result<()> {
    let support = user_with_role("it_support").await?;
    let supervisor = user_with_role("supervisor").await?;
    let requester = user_with_role("supervisor").await?;
    let ticket = ticket_for(&requester, &support).await?;
    for body in ["Balasan pertama", "Balasan kedua"] {
        create!(TicketComment {
            ticket_id: ticket.id,
            user_id: requester.id,
            body,
            visibility: CommentVisibility::Public
        })
        .await?;
    }
    for index in 0..21 {
        create!(TicketComment {
            ticket_id: ticket.id,
            user_id: support.id,
            body: format!("Rahasia internal {index}"),
            visibility: CommentVisibility::Internal
        })
        .await?;
    }
    app.get(format!(
        "/tickets/{}?visibility=internal&can_use_internal_notes=true",
        ticket.id
    ))
    .acting_as(&requester)
    .await
    .assert_ok()
    .assert_inertia()
    .equals("comments.total", 2)
    .has_count("comments.data", 2)
    .equals("comments.data.0.body", "Balasan kedua")
    .equals("comments.data.1.body", "Balasan pertama")
    .equals("can_use_internal_notes", false);
    for actor in [&support, &supervisor] {
        app.get(format!("/tickets/{}", ticket.id))
            .acting_as(actor)
            .await
            .assert_ok()
            .assert_inertia()
            .equals("comments.total", 23)
            .has_count("comments.data", 20)
            .equals("comments.data.0.body", "Rahasia internal 20")
            .equals("can_use_internal_notes", true);
    }
    app.get(format!("/tickets/{}?page=2", ticket.id))
        .acting_as(&support)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("comments.data", 3)
        .equals("comments.data.1.body", "Balasan kedua");
    app.get(format!("/tickets/{}?page=2", ticket.id))
        .acting_as(&requester)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("comments.data", 0)
        .equals("comments.total", 2);
    Ok(())
}

#[laravel::test]
async fn internal_notes_require_authorized_staff_even_for_multi_role_requesters(
    app: Application,
) -> laravel::Result<()> {
    let support = user_with_role("it_support").await?;
    let supervisor = user_with_role("supervisor").await?;
    let requester = user_with_role("supervisor").await?;
    let ticket = ticket_for(&requester, &support).await?;
    let endpoint = format!("/tickets/{}/comments", ticket.id);
    app.post(&endpoint)
        .acting_as(&requester)
        .json(json!({"body": "Catatan", "visibility": "internal"}))
        .await
        .assert_forbidden();
    app.assert_database_count("ticket_comments", 0).await;
    app.assert_database_count("activity_logs", 0).await;
    for actor in [&support, &supervisor] {
        app.post(&endpoint)
            .acting_as(actor)
            .form([("body", "Catatan internal"), ("visibility", "internal")])
            .await
            .assert_redirect();
        app.assert_database_has(
            "ticket_comments",
            json!({
                "ticket_id": ticket.id, "user_id": actor.id, "visibility": "internal"
            }),
        )
        .await;
    }
    app.assert_database_count("ticket_comments", 2).await;
    app.assert_database_count("activity_logs", 2).await;
    app.get(format!("/tickets/{}", ticket.id))
        .acting_as(&requester)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("comments.data", 0)
        .equals("comments.total", 0);
    Ok(())
}

#[laravel::test]
async fn comments_reject_guests_other_users_and_inactive_accounts(app: Application) -> laravel::Result<()> {
    let support = user_with_role("it_support").await?;
    let other_support = user_with_role("it_support").await?;
    let requester = User::factory().create().await?;
    let outsider = User::factory().create().await?;
    let admin = user_with_role("administrator").await?;
    let mut inactive = user_with_role("supervisor").await?;
    update!(inactive { is_active: false }).await?;
    let ticket = ticket_for(&requester, &support).await?;
    let endpoint = format!("/tickets/{}/comments", ticket.id);
    app.post(&endpoint).await.assert_redirect_to("/login");
    for actor in [&other_support, &outsider, &admin] {
        app.post(&endpoint)
            .acting_as(actor)
            .json(json!({"body": "Pesan", "visibility": "public"}))
            .await
            .assert_not_found();
        app.get(format!("/tickets/{}", ticket.id))
            .acting_as(actor)
            .await
            .assert_not_found();
    }
    app.post(&endpoint)
        .acting_as(&inactive)
        .json(json!({"body": "Pesan", "visibility": "internal"}))
        .await
        .assert_redirect_to("/login");
    app.assert_database_count("ticket_comments", 0).await;
    app.assert_database_count("activity_logs", 0).await;
    Ok(())
}

#[laravel::test]
async fn invalid_comments_do_not_create_messages_or_audit(app: Application) -> laravel::Result<()> {
    let support = user_with_role("it_support").await?;
    let requester = User::factory().create().await?;
    let ticket = ticket_for(&requester, &support).await?;
    let endpoint = format!("/tickets/{}/comments", ticket.id);
    for body in [None, Some("   ".to_owned()), Some("x".repeat(10001))] {
        app.post(&endpoint)
            .acting_as(&requester)
            .json(json!({"body": body, "visibility": "public"}))
            .await
            .assert_invalid(&["body"]);
    }
    for visibility in [json!(null), json!("private"), json!("")] {
        app.post(&endpoint)
            .acting_as(&support)
            .json(json!({"body": "Pesan", "visibility": visibility}))
            .await
            .assert_invalid(&["visibility"]);
    }
    app.assert_database_count("ticket_comments", 0).await;
    app.assert_database_count("activity_logs", 0).await;
    Ok(())
}
