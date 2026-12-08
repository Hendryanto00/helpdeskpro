use app::models::{Role, Ticket, TicketAttachment, TicketCategory, TicketComment, TicketPriority, TicketStatus, User};
use laravel::http::client::Attachment;
use laravel::model::create;
use laravel::storage;
use laravel::stream::StreamExt;
use laravel::testing::prelude::*;

async fn user_with_role(slug: &str) -> laravel::Result<User> {
    let user = User::factory().create().await?;
    let role = Role::query().filter(Role::slug.eq(slug)).first().await?.unwrap();
    user.roles().attach(&role).await?;
    Ok(user)
}

async fn assigned_ticket(requester: &User, support: &User) -> laravel::Result<Ticket> {
    let category = TicketCategory::factory().create().await?;
    create!(Ticket {
        ticket_number: format!("HD-{}", laravel::str::ulid()),
        requester_id: requester.id,
        assignee_id: Some(support.id),
        category_id: category.id,
        subject: "Gangguan perangkat",
        description: "Lihat lampiran.",
        priority: TicketPriority::Medium,
        status: TicketStatus::Assigned,
    })
    .await
}

#[laravel::test]
async fn ticket_uploads_use_private_random_paths_and_authorized_downloads(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("ticket_attachments")?;
    let requester = User::factory().create().await?;
    let outsider = User::factory().create().await?;
    let category = TicketCategory::factory().create().await?;
    let category_id = category.id.to_string();
    app.post("/tickets")
        .acting_as(&requester)
        .form([
            ("subject", "Layar bermasalah"),
            ("description", "Terlampir bukti."),
            ("category_id", category_id.as_str()),
            ("priority", "high"),
            ("uploaded_by", "999999"),
        ])
        .attach("attachments[]", Attachment::fake_image("bukti.png", 10, 10))
        .attach(
            "attachments[]",
            Attachment::from_data(b"%PDF-1.7\nDokumen\n%%EOF".to_vec(), "laporan.pdf"),
        )
        .await
        .assert_redirect();
    let ticket = Ticket::query().first().await?.unwrap();
    let attachments = TicketAttachment::query().order_by(TicketAttachment::id).get().await?;
    assert_eq!(attachments.len(), 2);
    for attachment in &attachments {
        assert_eq!(attachment.ticket_id, ticket.id);
        assert_eq!(attachment.uploaded_by, requester.id);
        assert!(attachment.comment_id.is_none());
        assert!(attachment.size_bytes > 0);
        assert!(attachment.storage_path.starts_with(&format!("tickets/{}/", ticket.id)));
        assert!(!attachment.storage_path.ends_with(&attachment.original_name));
        disk.assert_exists(&attachment.storage_path).await;
        app.get(format!("/ticket-attachments/{}", attachment.id))
            .acting_as(&requester)
            .await
            .assert_ok()
            .assert_download(&attachment.original_name)
            .assert_header("content-type", &attachment.mime_type)
            .assert_header("cache-control", "private, no-store")
            .assert_header("x-content-type-options", "nosniff");
        app.get(format!("/ticket-attachments/{}", attachment.id))
            .acting_as(&outsider)
            .await
            .assert_not_found();
        app.get(format!("/ticket-attachments/{}", attachment.id))
            .await
            .assert_redirect_to("/login");
        app.get(format!("/storage/{}", attachment.storage_path))
            .acting_as(&requester)
            .await
            .assert_not_found();
    }
    disk.assert_contents(&attachments[1].storage_path, b"%PDF-1.7\nDokumen\n%%EOF")
        .await;
    app.get(format!("/tickets/{}", ticket.id))
        .acting_as(&requester)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("attachments", 2)
        .equals("attachments.0.original_name", "bukti.png");
    app.assert_database_count("ticket_status_histories", 1).await;
    app.assert_database_count("activity_logs", 1).await;
    Ok(())
}

#[laravel::test]
async fn public_and_internal_comment_attachments_follow_comment_permissions(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("ticket_attachments")?;
    let support = user_with_role("it_support").await?;
    let supervisor = user_with_role("supervisor").await?;
    let requester = user_with_role("supervisor").await?;
    let ticket = assigned_ticket(&requester, &support).await?;
    for (visibility, name) in [("public", "public.png"), ("internal", "internal.png")] {
        app.post(format!("/tickets/{}/comments", ticket.id))
            .acting_as(&support)
            .form([("body", "Bukti pemeriksaan"), ("visibility", visibility)])
            .attach("attachments[]", Attachment::fake_image(name, 10, 10))
            .await
            .assert_redirect();
    }
    let attachments = TicketAttachment::query().order_by(TicketAttachment::id).get().await?;
    assert_eq!(attachments.len(), 2);
    for attachment in &attachments {
        assert!(attachment.comment_id.is_some());
        assert_eq!(attachment.uploaded_by, support.id);
        disk.assert_exists(&attachment.storage_path).await;
        for actor in [&support, &supervisor] {
            app.get(format!("/ticket-attachments/{}", attachment.id))
                .acting_as(actor)
                .await
                .assert_ok()
                .assert_download(&attachment.original_name);
        }
    }
    app.get(format!("/ticket-attachments/{}", attachments[0].id))
        .acting_as(&requester)
        .await
        .assert_ok();
    app.get(format!("/ticket-attachments/{}", attachments[1].id))
        .acting_as(&requester)
        .await
        .assert_not_found();
    app.get(format!("/tickets/{}", ticket.id))
        .acting_as(&requester)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("attachments", 0)
        .has_count("comments.data", 1)
        .equals("comments.data.0.attachments.0.original_name", "public.png");
    app.get(format!("/tickets/{}", ticket.id))
        .acting_as(&support)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("comments.data", 2)
        .equals("comments.data.0.attachments.0.original_name", "internal.png");
    Ok(())
}

#[laravel::test]
async fn invalid_uploads_reject_the_entire_ticket_or_reply(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("ticket_attachments")?;
    let support = user_with_role("it_support").await?;
    let requester = User::factory().create().await?;
    let ticket = assigned_ticket(&requester, &support).await?;
    let category_id = ticket.category_id.to_string();
    let mut oversized = b"%PDF-1.7\n".to_vec();
    oversized.resize(5120 * 1024 + 1, b'0');
    let mut invalid_extension = Attachment::fake_image("image.png", 10, 10);
    invalid_extension.file_name = "image.exe".to_owned();
    for file in [
        Attachment::from_data(b"<?php echo 'bad';".to_vec(), "image.png").mime("image/png"),
        Attachment::from_data(b"<svg onload='alert(1)'/>".to_vec(), "image.svg"),
        invalid_extension,
        Attachment::from_data(oversized, "large.pdf"),
    ] {
        app.post("/tickets")
            .acting_as(&requester)
            .form([
                ("subject", "Test"),
                ("description", "Bukti"),
                ("category_id", category_id.as_str()),
                ("priority", "medium"),
            ])
            .attach("attachments[]", Attachment::fake_image("valid.png", 5, 5))
            .attach("attachments[]", file.clone())
            .await
            .assert_invalid(&["attachments"]);
        app.post(format!("/tickets/{}/comments", ticket.id))
            .acting_as(&requester)
            .form([("body", "Bukti"), ("visibility", "public")])
            .attach("attachments[]", Attachment::fake_image("valid.png", 5, 5))
            .attach("attachments[]", file)
            .await
            .assert_invalid(&["attachments"]);
    }
    app.assert_database_count("tickets", 1).await;
    app.assert_database_count("ticket_comments", 0).await;
    app.assert_database_count("ticket_attachments", 0).await;
    app.assert_database_count("ticket_status_histories", 0).await;
    app.assert_database_count("activity_logs", 0).await;
    assert!(disk.all_files("").next().await.is_none());
    Ok(())
}

#[laravel::test]
async fn upload_count_limit_rejects_all_files_without_partial_data(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("ticket_attachments")?;
    let support = user_with_role("it_support").await?;
    let requester = User::factory().create().await?;
    let ticket = assigned_ticket(&requester, &support).await?;
    let mut request = app
        .post(format!("/tickets/{}/comments", ticket.id))
        .acting_as(&requester)
        .form([("body", "Bukti"), ("visibility", "public")]);
    for index in 0..4 {
        request = request.attach(
            "attachments[]",
            Attachment::fake_image(format!("bukti{index}.png"), 5, 5),
        );
    }
    request.await.assert_invalid(&["attachments"]);
    app.assert_database_count("ticket_comments", 0).await;
    app.assert_database_count("ticket_attachments", 0).await;
    assert!(disk.all_files("").next().await.is_none());
    Ok(())
}

#[laravel::test]
async fn unauthorized_uploads_write_no_files_and_missing_files_return_404(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("ticket_attachments")?;
    let support = user_with_role("it_support").await?;
    let requester = User::factory().create().await?;
    let outsider = User::factory().create().await?;
    let ticket = assigned_ticket(&requester, &support).await?;
    let endpoint = format!("/tickets/{}/comments", ticket.id);
    app.post(&endpoint)
        .acting_as(&requester)
        .form([("body", "Bukti"), ("visibility", "internal")])
        .attach("attachments[]", Attachment::fake_image("bukti.png", 5, 5))
        .await
        .assert_forbidden();
    app.post(&endpoint)
        .acting_as(&outsider)
        .form([("body", "Bukti"), ("visibility", "public")])
        .attach("attachments[]", Attachment::fake_image("bukti.png", 5, 5))
        .await
        .assert_not_found();
    assert!(disk.all_files("").next().await.is_none());
    app.assert_database_count("ticket_comments", 0).await;
    app.assert_database_count("ticket_attachments", 0).await;
    app.post(&endpoint)
        .acting_as(&requester)
        .form([("body", "Bukti"), ("visibility", "public")])
        .attach("attachments[]", Attachment::fake_image("bukti.png", 5, 5))
        .await
        .assert_redirect();
    let attachment = TicketAttachment::query().first().await?.unwrap();
    disk.delete(&attachment.storage_path).await?;
    app.get(format!("/ticket-attachments/{}", attachment.id))
        .acting_as(&requester)
        .await
        .assert_not_found();
    assert_eq!(TicketComment::query().count().await?, 1);
    Ok(())
}

#[laravel::test]
async fn storage_failure_rolls_back_comment_and_metadata(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("ticket_attachments")?;
    let support = user_with_role("it_support").await?;
    let requester = User::factory().create().await?;
    let ticket = assigned_ticket(&requester, &support).await?;
    let blocked_directory = format!("tickets/{}", ticket.id);
    disk.put(&blocked_directory, "not a directory").await?;
    app.post(format!("/tickets/{}/comments", ticket.id))
        .acting_as(&requester)
        .form([("body", "Bukti"), ("visibility", "public")])
        .attach("attachments[]", Attachment::fake_image("bukti.png", 5, 5))
        .await
        .assert_status(500);
    app.assert_database_count("ticket_comments", 0).await;
    app.assert_database_count("ticket_attachments", 0).await;
    app.assert_database_count("activity_logs", 0).await;
    app.assert_database_count("notifications", 0).await;
    disk.assert_contents(&blocked_directory, "not a directory").await;
    Ok(())
}
